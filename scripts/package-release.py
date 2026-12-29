#!/usr/bin/env python3
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
"""DIOS-Releases chunk packager, Ed25519 domain-separated signer & index manager.

Guarantees 1:1 schema parity with `CRATES/aura-pkg/src/{device_compat,dios_manifest}.rs`:
  - `devices-index.json` + `.sig` signed over `b"DIOS-DEVICES-INDEX-V1\\0" + file_bytes`
  - `dios-{device}-manifest.toml` + `.sig` signed over `b"DIOS-MANIFEST-V1\\0" + file_bytes`
  - Chunks strictly <= 1.5 GiB (below GitHub's 2 GiB Release asset limit)
  - Offline GApps bundles are NEVER listed in `publish_assets` (no double hosting)
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path
from typing import Any

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import (
    Ed25519PrivateKey,
    Ed25519PublicKey,
)
from cryptography.hazmat.primitives.serialization import (
    Encoding,
    NoEncryption,
    PrivateFormat,
    PublicFormat,
)

INDEX_DOMAIN = b"DIOS-DEVICES-INDEX-V1\0"
MANIFEST_DOMAIN = b"DIOS-MANIFEST-V1\0"

DEFAULT_MAX_CHUNK_BYTES = 1_572_864_000  # 1.5 GiB (decimal-safe margin under 2 GiB)
GITHUB_ASSET_LIMIT_BYTES = 2_147_483_648  # 2 GiB hard GitHub limit
DEFAULT_SIGNING_KEY = Path.home() / ".config" / "dios" / "release-signing.key"
DEFAULT_GAPPS_REPO = "DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA-GApps"
HEX64_RE = re.compile(r"^[0-9a-fA-F]{64}$")
HEX128_RE = re.compile(r"^[0-9a-fA-F]{128}$")
SAFE_NAME_RE = re.compile(r"^[A-Za-z0-9._-]+$")


def die(msg: str, code: int = 1) -> None:
    sys.stderr.write(f"[package-release] ERROR: {msg}\n")
    sys.exit(code)


def info(msg: str) -> None:
    sys.stderr.write(f"[package-release] {msg}\n")


def rfc3339_now() -> str:
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def inside_git_worktree(path: Path) -> bool:
    cur = path.resolve(strict=False)
    for parent in [cur, *cur.parents]:
        if (parent / ".git").exists():
            return True
    return False


def validate_safe_filename(name: str, label: str = "filename") -> str:
    if not name or name in (".", "..") or "/" in name or "\\" in name or not SAFE_NAME_RE.match(name):
        die(f"Unsafe {label}: {name!r}")
    return name


def validate_hex64(val: str, label: str, allow_empty: bool = False) -> str:
    s = val.strip().lower()
    if allow_empty and not s:
        return ""
    if not HEX64_RE.match(s):
        die(f"Invalid {label}: expected 64 hex chars, got {len(s)} chars")
    return s


def load_private_key(key_path: Path) -> Ed25519PrivateKey:
    if not key_path.is_file():
        die(f"Ed25519 signing key not found: {key_path}")
    raw = key_path.read_text(encoding="ascii").strip()
    if len(raw) == 64 and HEX64_RE.match(raw):
        return Ed25519PrivateKey.from_private_bytes(bytes.fromhex(raw))
    try:
        key_bytes = key_path.read_bytes()
        from cryptography.hazmat.primitives.serialization import load_pem_private_key

        loaded = load_pem_private_key(key_bytes, password=None)
        if isinstance(loaded, Ed25519PrivateKey):
            return loaded
    except Exception:
        pass
    die(f"Unsupported Ed25519 private key format in {key_path} (expected 64-hex raw seed or PEM)")


def load_public_key_hex(pubkey_hex: str | None, pubkey_file: Path | None) -> str:
    if pubkey_hex is not None and pubkey_hex.strip():
        return validate_hex64(pubkey_hex, "pubkey-hex")
    if pubkey_file is not None:
        if not pubkey_file.is_file():
            die(f"Public key file not found: {pubkey_file}")
        return validate_hex64(pubkey_file.read_text(encoding="ascii"), f"pubkey file {pubkey_file}")
    die("Provide --pubkey-hex or --pubkey-file")


def pubkey_hex_from_private(priv: Ed25519PrivateKey) -> str:
    pub_raw = priv.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
    return pub_raw.hex()


def sign_domain(domain: bytes, payload: bytes, priv: Ed25519PrivateKey) -> str:
    return priv.sign(domain + payload).hex()


def verify_domain(domain: bytes, payload: bytes, pubkey_hex: str, sig_hex: str) -> None:
    pk_hex = validate_hex64(pubkey_hex, "public key")
    s_hex = sig_hex.strip().lower()
    if not HEX128_RE.match(s_hex):
        raise ValueError(f"Invalid Ed25519 signature hex length: {len(s_hex)} (expected 128)")
    pub = Ed25519PublicKey.from_public_bytes(bytes.fromhex(pk_hex))
    pub.verify(bytes.fromhex(s_hex), domain + payload)


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            buf = f.read(1024 * 1024)
            if not buf:
                break
            h.update(buf)
    return h.hexdigest()


def toml_escape(val: str) -> str:
    return val.replace("\\", "\\\\").replace('"', '\\"')


def toml_str_list(items: list[str]) -> str:
    return "[" + ", ".join(f'"{toml_escape(x)}"' for x in items) + "]"


def validate_index_schema(index_obj: dict[str, Any], schema_path: Path | None) -> None:
    if schema_path is None:
        return
    if not schema_path.is_file():
        die(f"Schema file not found: {schema_path}")
    try:
        import jsonschema  # type: ignore[import-untyped]
    except ImportError:
        die("Python package 'jsonschema' is required for --schema validation")
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    jsonschema.validate(instance=index_obj, schema=schema)


def enforce_asset_size_limits(index_obj: dict[str, Any]) -> None:
    for dev_id, entry in index_obj.get("devices", {}).items():
        latest = entry.get("latest")
        if latest is None:
            continue
        for ch in latest.get("chunks", []):
            sz = int(ch.get("size_bytes", 0))
            if sz <= 0 or sz >= GITHUB_ASSET_LIMIT_BYTES:
                die(
                    f"Device '{dev_id}' chunk '{ch.get('name')}' size {sz} bytes "
                    f"exceeds GitHub Release limit (< {GITHUB_ASSET_LIMIT_BYTES})"
                )


def load_devices_toml(path: Path) -> dict[str, Any]:
    if not path.is_file():
        die(f"devices.toml not found: {path}")
    with path.open("rb") as f:
        return tomllib.load(f)


def resolve_device_entry(devices_data: dict[str, Any], dev_id: str) -> dict[str, Any]:
    devices = devices_data.get("devices", {})
    if dev_id not in devices:
        die(f"Unknown device '{dev_id}' (available: {', '.join(sorted(devices))})")
    return devices[dev_id]


def render_dios_manifest_toml(
    *,
    version: str,
    android_api: int,
    allowed_devices: list[str],
    soc_platform: str,
    avb_lock_mode: str,
    supported_modes: list[str],
    default_gapps_profile: str,
    gapps_repo: str,
    gapps_pubkey_hex: str,
    chunks: list[dict[str, Any]],
) -> str:
    catalog_url = (
        f"https://github.com/{gapps_repo}/releases/latest/download/catalog-api{android_api}.toml"
    )
    catalog_sig_url = f"{catalog_url}.sig"
    sidecar_glob = f"AURA-GApps-Offline-API{android_api}-*.zip"

    lines = [
        "schema_version = 2",
        'ui_mode = "installer-only"',
        'package_kind = "dios_rom"',
        f'version = "{toml_escape(version)}"',
        f"android_api = {int(android_api)}",
        "",
        "[compat]",
        f"allowed_devices = {toml_str_list(allowed_devices)}",
        f'soc_platform = "{toml_escape(soc_platform)}"',
        f'avb_lock_mode = "{toml_escape(avb_lock_mode)}"',
        "",
        "[aura_su]",
        f"supported_modes = {toml_str_list(supported_modes)}",
        "auto_reattach = true",
        "anchor_partition_supported = true",
        "",
        "[addons.gapps]",
        'mode = "dynamic_online"',
        f'default_profile = "{toml_escape(default_gapps_profile)}"',
        f'catalog_url = "{toml_escape(catalog_url)}"',
        f'catalog_sig_url = "{toml_escape(catalog_sig_url)}"',
        f'public_key_hex = "{toml_escape(gapps_pubkey_hex)}"',
        'embedded_dir = "addons/aura-gapps"',
        f'sidecar_glob = "{toml_escape(sidecar_glob)}"',
    ]

    for ch in chunks:
        lines.extend(
            [
                "",
                "[[chunks]]",
                f'name = "{toml_escape(ch["name"])}"',
                f'partition = "{toml_escape(ch["partition"])}"',
                f'size_bytes = {int(ch["size_bytes"])}',
                f'sha256 = "{toml_escape(ch["sha256"])}"',
            ]
        )

    return "\n".join(lines) + "\n"


def stream_zstd_chunks(
    input_path: Path,
    output_dir: Path,
    device_id: str,
    max_chunk_bytes: int,
    partition: str = "payload",
    zstd_level: int = 3,
) -> tuple[list[dict[str, Any]], int]:
    """Compresses `input_path` with `zstd` and streams directly into <= max_chunk_bytes parts."""
    zstd_bin = shutil.which("zstd")
    if not zstd_bin:
        die("zstd binary is required for chunk compression")
    if max_chunk_bytes <= 0 or max_chunk_bytes >= GITHUB_ASSET_LIMIT_BYTES:
        die(f"--max-chunk-bytes must be in 1..{GITHUB_ASSET_LIMIT_BYTES - 1}, got {max_chunk_bytes}")

    # Remove stale parts for this device in output_dir.
    for old in output_dir.glob(f"dios-{device_id}-payload.part*.zst"):
        old.unlink()

    proc = subprocess.Popen(
        [zstd_bin, "-T0", f"-{zstd_level}", "-c", str(input_path)],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    assert proc.stdout is not None
    assert proc.stderr is not None

    chunks: list[dict[str, Any]] = []
    part_idx = 0
    written_in_part = 0
    total_bytes = 0
    part_file = None
    hasher = None
    part_name = ""
    part_path = None

    def open_next_part() -> None:
        nonlocal part_idx, written_in_part, part_file, hasher, part_name, part_path
        part_name = f"dios-{device_id}-payload.part{part_idx:02d}.zst"
        part_path = output_dir / part_name
        part_file = part_path.open("wb")
        hasher = hashlib.sha256()
        written_in_part = 0
        part_idx += 1

    def close_current_part() -> None:
        nonlocal part_file, hasher
        if part_file is None or hasher is None:
            return
        part_file.close()
        chunks.append(
            {
                "name": part_name,
                "partition": partition,
                "size_bytes": written_in_part,
                "sha256": hasher.hexdigest(),
            }
        )
        part_file = None
        hasher = None

    buf_size = 4 * 1024 * 1024
    try:
        while True:
            data = proc.stdout.read(buf_size)
            if not data:
                break
            offset = 0
            while offset < len(data):
                if part_file is None:
                    open_next_part()
                remaining = max_chunk_bytes - written_in_part
                piece = data[offset : offset + remaining]
                assert part_file is not None and hasher is not None
                part_file.write(piece)
                hasher.update(piece)
                written_in_part += len(piece)
                total_bytes += len(piece)
                offset += len(piece)
                if written_in_part >= max_chunk_bytes:
                    close_current_part()
    finally:
        close_current_part()
        stderr_out = proc.stderr.read().decode("utf-8", errors="replace")
        ret = proc.wait()
        if ret != 0:
            die(f"zstd compression failed (exit {ret}): {stderr_out.strip()}")

    if not chunks:
        die(f"zstd produced empty output for {input_path}")
    return chunks, total_bytes


def find_aura_binary(explicit: str | None) -> Path:
    if explicit:
        p = Path(explicit)
        if not p.is_file() or not os.access(p, os.X_OK):
            die(f"AURA binary not executable: {p}")
        return p
    script_dir = Path(__file__).resolve().parent
    aura_root = script_dir.parent.parent / "AURA"
    candidates = [
        aura_root / "target" / "debug" / "aura",
        aura_root / "target" / "release" / "aura",
    ]
    for cand in candidates:
        if cand.is_file() and os.access(cand, os.X_OK):
            probe = subprocess.run(
                [str(cand), "dios"],
                capture_output=True,
                text=True,
                check=False,
            )
            combined = (probe.stdout + probe.stderr).lower()
            if "merge-offline" in combined:
                return cand
    die(
        "Could not locate host `aura` binary supporting `aura dios merge-offline`. "
        "Pass --aura-bin /path/to/aura (or run `cargo build -p aura-cli` in ../AURA)."
    )


def create_minimal_dios_zip(
    out_zip: Path,
    manifest_path: Path,
    manifest_sig_path: Path,
    chunk_paths: list[Path],
    recovery_path: Path | None,
) -> None:
    """Wraps manifest + signature + payload chunks with ZIP_STORED (zero recompression)."""
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_STORED) as zf:
        zf.write(manifest_path, arcname=manifest_path.name)
        zf.write(manifest_sig_path, arcname=manifest_sig_path.name)
        for ch_path in chunk_paths:
            zf.write(ch_path, arcname=ch_path.name)
        if recovery_path is not None and recovery_path.is_file():
            zf.write(recovery_path, arcname=recovery_path.name)


def cmd_keygen(args: argparse.Namespace) -> None:
    out_key = Path(args.out).expanduser()
    if inside_git_worktree(out_key):
        die(f"Refusing to write private signing key inside a Git worktree: {out_key}")
    out_pub = Path(args.pub_out).expanduser() if args.pub_out else out_key.with_suffix(".pub")

    if out_key.exists() and not args.force:
        die(f"Signing key already exists: {out_key} (use --force to overwrite)")

    out_key.parent.mkdir(parents=True, exist_ok=True)
    os.chmod(out_key.parent, 0o700)

    priv = Ed25519PrivateKey.generate()
    seed_hex = priv.private_bytes(Encoding.Raw, PrivateFormat.Raw, NoEncryption()).hex()
    pub_hex = pubkey_hex_from_private(priv)

    fd = os.open(out_key, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w", encoding="ascii") as f:
        f.write(seed_hex + "\n")
    os.chmod(out_key, 0o600)

    out_pub.parent.mkdir(parents=True, exist_ok=True)
    out_pub.write_text(pub_hex + "\n", encoding="ascii")
    os.chmod(out_pub, 0o644)

    info(f"Generated Ed25519 signing key: {out_key} (0600)")
    info(f"Public key hex ({out_pub}): {pub_hex}")


def cmd_package(args: argparse.Namespace) -> None:
    devices_toml = Path(args.devices_toml)
    data = load_devices_toml(devices_toml)
    dev_id = args.device
    d = resolve_device_entry(data, dev_id)

    avb_lock_mode = str(d.get("avb_lock_mode", "none"))
    if avb_lock_mode not in ("orange-unlocked", "yellow-custom-key"):
        die(
            f"Device '{dev_id}' has avb_lock_mode={avb_lock_mode!r}; "
            "DIOS-Releases packaging requires 'orange-unlocked' or 'yellow-custom-key'."
        )

    allowed_devices = list(d.get("match_vendor_devices") or [dev_id])
    fastboot_products = list(d.get("fastboot_products") or [dev_id])
    soc_platform = str(d.get("soc_platform") or d.get("soc") or "").strip()
    android_api = int(d.get("android_api", 37))
    recovery_partition = str(d.get("recovery_partition", "recovery"))
    default_gapps_profile = str(d.get("default_gapps_profile", "profile_dios_snapdragon"))
    display_name = str(d.get("name", dev_id))
    gapps_repo = str(args.gapps_repo or DEFAULT_GAPPS_REPO)
    gapps_pubkey_hex = validate_hex64(args.gapps_pubkey or "", "gapps-pubkey", allow_empty=True)

    version = args.version or f"17.0-{dt.datetime.now(dt.timezone.utc).strftime('%Y%m%d')}-BETA"
    release_tag = args.release_tag or f"{dev_id}-{dt.datetime.now(dt.timezone.utc).strftime('%Y%m%d')}"
    out_dir = Path(args.output_dir)
    input_path = Path(args.input)
    recovery_img = Path(args.recovery_img) if args.recovery_img else None
    key_path = Path(args.signing_key or os.environ.get("DIOS_SIGNING_KEY") or DEFAULT_SIGNING_KEY).expanduser()
    max_chunk_bytes = int(args.max_chunk_bytes)

    supported_modes = ["vanilla", "aura_full"]
    if avb_lock_mode == "yellow-custom-key":
        supported_modes.append("aura_vault")

    manifest_name = f"dios-{dev_id}-manifest.toml"
    manifest_sig_name = f"{manifest_name}.sig"
    recovery_asset_name = f"aura-recovery-{dev_id}.img"

    if args.dry_run:
        plan = {
            "dry_run": True,
            "device": dev_id,
            "version": version,
            "release_tag": release_tag,
            "input": str(input_path),
            "recovery_img": str(recovery_img) if recovery_img else None,
            "output_dir": str(out_dir),
            "max_chunk_bytes": max_chunk_bytes,
            "signing_key": str(key_path),
            "manifest_asset": manifest_name,
            "manifest_sig_asset": manifest_sig_name,
            "recovery_asset": recovery_asset_name,
            "with_offline_gapps": args.with_offline_gapps,
        }
        print(json.dumps(plan, indent=2))
        return

    if not input_path.is_file():
        die(f"Input payload not found: {input_path}")
    if recovery_img is None or not recovery_img.is_file():
        die(f"Converted AURA recovery image not found: {recovery_img} (pass --recovery-img)")

    priv = load_private_key(key_path)
    out_dir.mkdir(parents=True, exist_ok=True)

    recovery_out = out_dir / recovery_asset_name
    if recovery_img.resolve() != recovery_out.resolve():
        shutil.copy2(recovery_img, recovery_out)
    recovery_size = recovery_out.stat().st_size
    if recovery_size <= 0 or recovery_size >= GITHUB_ASSET_LIMIT_BYTES:
        die(f"Recovery image size {recovery_size} bytes exceeds GitHub asset limit")
    recovery_sha256 = sha256_file(recovery_out)

    info(f"Compressing {input_path} into <= {max_chunk_bytes} B Zstd chunks...")
    manifest_chunks, total_bytes = stream_zstd_chunks(
        input_path=input_path,
        output_dir=out_dir,
        device_id=dev_id,
        max_chunk_bytes=max_chunk_bytes,
        partition="payload",
        zstd_level=int(args.zstd_level),
    )

    manifest_text = render_dios_manifest_toml(
        version=version,
        android_api=android_api,
        allowed_devices=allowed_devices,
        soc_platform=soc_platform,
        avb_lock_mode=avb_lock_mode,
        supported_modes=supported_modes,
        default_gapps_profile=default_gapps_profile,
        gapps_repo=gapps_repo,
        gapps_pubkey_hex=gapps_pubkey_hex,
        chunks=manifest_chunks,
    )
    manifest_bytes = manifest_text.encode("utf-8")
    manifest_path = out_dir / manifest_name
    manifest_path.write_bytes(manifest_bytes)

    manifest_sig_hex = sign_domain(MANIFEST_DOMAIN, manifest_bytes, priv)
    manifest_sig_path = out_dir / manifest_sig_name
    manifest_sig_path.write_text(manifest_sig_hex + "\n", encoding="ascii")

    index_chunks = [
        {
            "name": ch["name"],
            "size_bytes": ch["size_bytes"],
            "sha256": ch["sha256"],
        }
        for ch in manifest_chunks
    ]
    total_size_mb = (total_bytes + (1024 * 1024 - 1)) // (1024 * 1024)

    publish_assets = [
        recovery_asset_name,
        manifest_name,
        manifest_sig_name,
        *[ch["name"] for ch in manifest_chunks],
    ]

    offline_bundle_path: str | None = None
    if args.with_offline_gapps:
        gapps_zip = Path(args.with_offline_gapps)
        if not gapps_zip.is_file():
            die(f"Offline GApps ZIP not found: {gapps_zip}")
        aura_bin = find_aura_binary(args.aura_bin)
        minimal_zip = out_dir / f"DIOS-{dev_id}-{version}.aura.zip"
        offline_zip = out_dir / f"DIOS-{dev_id}-{version}-Offline.aura.zip"
        chunk_paths = [out_dir / ch["name"] for ch in manifest_chunks]
        info(f"Creating minimal wrapper ZIP for offline merge: {minimal_zip.name}")
        create_minimal_dios_zip(minimal_zip, manifest_path, manifest_sig_path, chunk_paths, recovery_out)
        cmd = [
            str(aura_bin),
            "dios",
            "merge-offline",
            "--dios",
            str(minimal_zip),
            "--gapps",
            str(gapps_zip),
            "--out",
            str(offline_zip),
        ]
        if args.offline_profile:
            cmd.extend(["--profile", args.offline_profile])
        if gapps_pubkey_hex:
            cmd.extend(["--pubkey", gapps_pubkey_hex])
        info(f"Merging 1-pass offline bundle via {aura_bin}...")
        res = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if res.returncode != 0:
            die(f"aura dios merge-offline failed: {res.stderr.strip() or res.stdout.strip()}")
        minimal_zip.unlink(missing_ok=True)
        offline_bundle_path = str(offline_zip)
        info(f"Created local 1-pass offline bundle (excluded from DIOS-Releases upload): {offline_zip}")

    summary = {
        "schema_version": 1,
        "generated_at": rfc3339_now(),
        "device_id": dev_id,
        "signer_pubkey_hex": pubkey_hex_from_private(priv),
        "gapps_upstream": {
            "repo": gapps_repo,
            "public_key_hex": gapps_pubkey_hex,
        },
        "device_entry": {
            "name": display_name,
            "match_vendor_devices": allowed_devices,
            "fastboot_products": fastboot_products,
            "soc_platform": soc_platform,
            "has_native_build": True,
            "android_api": android_api,
            "recovery_partition": recovery_partition,
            "avb_lock_mode": avb_lock_mode,
            "default_gapps_profile": default_gapps_profile,
            "latest": {
                "version": version,
                "release_tag": release_tag,
                "recovery_asset": recovery_asset_name,
                "recovery_sha256": recovery_sha256,
                "manifest_asset": manifest_name,
                "manifest_sig_asset": manifest_sig_name,
                "total_size_mb": total_size_mb,
                "chunks": index_chunks,
            },
        },
        "publish_assets": publish_assets,
        "local_offline_bundle": offline_bundle_path,
    }
    summary_path = out_dir / "release-summary.json"
    summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    info(
        f"Packaged DIOS release '{release_tag}' for '{dev_id}': "
        f"{len(manifest_chunks)} chunk(s), {total_size_mb} MiB -> {out_dir}"
    )


def build_initial_index_from_devices_toml(
    devices_toml: Path,
    gapps_repo: str,
    gapps_pubkey_hex: str,
) -> dict[str, Any]:
    data = load_devices_toml(devices_toml)
    entries: dict[str, Any] = {}
    for dev_id, d in sorted(data.get("devices", {}).items()):
        # Keep has_native_build=False until an actual signed release is published.
        entries[dev_id] = {
            "name": str(d.get("name", dev_id)),
            "match_vendor_devices": list(d.get("match_vendor_devices") or []),
            "fastboot_products": list(d.get("fastboot_products") or []),
            "soc_platform": str(d.get("soc_platform") or d.get("soc") or "generic"),
            "has_native_build": False,
            "android_api": int(d.get("android_api", 37)),
            "recovery_partition": str(d.get("recovery_partition", "recovery")),
            "avb_lock_mode": str(d.get("avb_lock_mode", "none")),
            "default_gapps_profile": str(d.get("default_gapps_profile", "vanilla")),
            "latest": None,
        }
    return {
        "schema_version": 1,
        "generated_at": rfc3339_now(),
        "gapps_upstream": {
            "repo": gapps_repo,
            "public_key_hex": gapps_pubkey_hex,
        },
        "devices": entries,
    }


def cmd_update_index(args: argparse.Namespace) -> None:
    index_path = Path(args.index)
    sig_path = Path(args.sig) if args.sig else Path(f"{index_path}.sig")
    schema_path = Path(args.schema) if args.schema else None
    key_path = Path(args.signing_key or os.environ.get("DIOS_SIGNING_KEY") or DEFAULT_SIGNING_KEY).expanduser()
    priv = load_private_key(key_path)

    gapps_repo = str(args.gapps_repo or DEFAULT_GAPPS_REPO)
    gapps_pubkey_hex = validate_hex64(args.gapps_pubkey or "", "gapps-pubkey", allow_empty=True)

    if args.init_devices_toml:
        index_obj = build_initial_index_from_devices_toml(
            Path(args.init_devices_toml),
            gapps_repo=gapps_repo,
            gapps_pubkey_hex=gapps_pubkey_hex,
        )
    else:
        if not index_path.is_file():
            die(f"Existing index not found: {index_path} (use --init-devices-toml to initialize)")
        index_obj = json.loads(index_path.read_text(encoding="utf-8"))
        if not args.summary:
            die("Provide --summary <release-summary.json> or --init-devices-toml <devices.toml>")
        summary = json.loads(Path(args.summary).read_text(encoding="utf-8"))
        dev_id = summary["device_id"]
        dev_entry = summary["device_entry"]
        # Ensure we never list offline bundles in the online catalog.
        latest = dev_entry.get("latest") or {}
        for ch in latest.get("chunks", []):
            if "offline" in ch.get("name", "").lower():
                die(f"Offline bundle chunk forbidden in devices-index.json: {ch.get('name')}")
        index_obj["schema_version"] = 1
        index_obj["generated_at"] = rfc3339_now()
        if summary.get("gapps_upstream"):
            if gapps_pubkey_hex:
                index_obj["gapps_upstream"] = {
                    "repo": summary["gapps_upstream"].get("repo", gapps_repo),
                    "public_key_hex": gapps_pubkey_hex,
                }
            elif summary["gapps_upstream"].get("public_key_hex"):
                index_obj["gapps_upstream"] = summary["gapps_upstream"]
        index_obj.setdefault("devices", {})[dev_id] = dev_entry

    enforce_asset_size_limits(index_obj)
    validate_index_schema(index_obj, schema_path)

    index_bytes = (json.dumps(index_obj, indent=2) + "\n").encode("utf-8")
    index_path.parent.mkdir(parents=True, exist_ok=True)
    index_path.write_bytes(index_bytes)

    sig_hex = sign_domain(INDEX_DOMAIN, index_bytes, priv)
    sig_path.write_text(sig_hex + "\n", encoding="ascii")
    info(f"Updated & signed {index_path} ({len(index_obj.get('devices', {}))} device(s))")


def cmd_verify(args: argparse.Namespace) -> None:
    pubkey_hex = load_public_key_hex(args.pubkey_hex, Path(args.pubkey_file) if args.pubkey_file else None)
    index_path = Path(args.index)
    sig_path = Path(args.sig) if args.sig else Path(f"{index_path}.sig")
    schema_path = Path(args.schema) if args.schema else None

    if not index_path.is_file():
        die(f"Index file not found: {index_path}")
    if not sig_path.is_file():
        die(f"Signature file not found: {sig_path}")

    index_bytes = index_path.read_bytes()
    sig_hex = sig_path.read_text(encoding="ascii").strip()
    try:
        verify_domain(INDEX_DOMAIN, index_bytes, pubkey_hex, sig_hex)
    except (InvalidSignature, ValueError) as exc:
        die(f"Index Ed25519 verification failed: {exc}")

    index_obj = json.loads(index_bytes.decode("utf-8"))
    if index_obj.get("schema_version") != 1:
        die(f"Unsupported devices-index schema_version: {index_obj.get('schema_version')!r}")
    validate_index_schema(index_obj, schema_path)
    enforce_asset_size_limits(index_obj)

    if args.manifest:
        m_path = Path(args.manifest)
        m_sig_path = Path(args.manifest_sig) if args.manifest_sig else Path(f"{m_path}.sig")
        if not m_path.is_file() or not m_sig_path.is_file():
            die(f"Manifest or signature missing: {m_path}, {m_sig_path}")
        m_bytes = m_path.read_bytes()
        m_sig_hex = m_sig_path.read_text(encoding="ascii").strip()
        try:
            verify_domain(MANIFEST_DOMAIN, m_bytes, pubkey_hex, m_sig_hex)
        except (InvalidSignature, ValueError) as exc:
            die(f"Manifest Ed25519 verification failed: {exc}")
        m_obj = tomllib.loads(m_bytes.decode("utf-8"))
        if m_obj.get("schema_version") != 2:
            die(f"Unsupported manifest schema_version: {m_obj.get('schema_version')!r}")
        if m_obj.get("ui_mode") != "installer-only" or m_obj.get("package_kind") != "dios_rom":
            die("Manifest ui_mode/package_kind mismatch")
        for ch in m_obj.get("chunks", []):
            sz = int(ch.get("size_bytes", 0))
            if sz <= 0 or sz >= GITHUB_ASSET_LIMIT_BYTES:
                die(f"Manifest chunk '{ch.get('name')}' size {sz} exceeds GitHub limit")
            validate_hex64(ch.get("sha256", ""), f"chunk {ch.get('name')} sha256")
            validate_safe_filename(ch.get("name", ""), "chunk name")

    info(f"VERIFIED: {index_path} (Ed25519 domain-separated, schema v1, chunks < 2 GiB)")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="DIOS-Releases packager & Ed25519 index tool")
    sub = parser.add_subparsers(dest="command", required=True)

    p_key = sub.add_parser("keygen", help="Generate Ed25519 release signing keypair outside Git")
    p_key.add_argument("--out", default=str(DEFAULT_SIGNING_KEY))
    p_key.add_argument("--pub-out", default=None)
    p_key.add_argument("--force", action="store_true")
    p_key.set_defaults(func=cmd_keygen)

    p_pkg = sub.add_parser("package", help="Chunk payload with Zstd and generate signed manifest")
    p_pkg.add_argument("--devices-toml", required=True)
    p_pkg.add_argument("--device", required=True)
    p_pkg.add_argument("--input", required=True)
    p_pkg.add_argument("--recovery-img", default=None)
    p_pkg.add_argument("--output-dir", required=True)
    p_pkg.add_argument("--version", default=None)
    p_pkg.add_argument("--release-tag", default=None)
    p_pkg.add_argument("--max-chunk-bytes", type=int, default=DEFAULT_MAX_CHUNK_BYTES)
    p_pkg.add_argument("--zstd-level", type=int, default=3)
    p_pkg.add_argument("--signing-key", default=None)
    p_pkg.add_argument("--gapps-repo", default=DEFAULT_GAPPS_REPO)
    p_pkg.add_argument("--gapps-pubkey", default="")
    p_pkg.add_argument("--with-offline-gapps", default=None)
    p_pkg.add_argument("--offline-profile", default=None)
    p_pkg.add_argument("--aura-bin", default=None)
    p_pkg.add_argument("--dry-run", action="store_true")
    p_pkg.set_defaults(func=cmd_package)

    p_idx = sub.add_parser("update-index", help="Initialize or update and sign devices-index.json")
    p_idx.add_argument("--index", required=True)
    p_idx.add_argument("--sig", default=None)
    p_idx.add_argument("--schema", default=None)
    p_idx.add_argument("--summary", default=None)
    p_idx.add_argument("--init-devices-toml", default=None)
    p_idx.add_argument("--signing-key", default=None)
    p_idx.add_argument("--gapps-repo", default=DEFAULT_GAPPS_REPO)
    p_idx.add_argument("--gapps-pubkey", default="")
    p_idx.set_defaults(func=cmd_update_index)

    p_ver = sub.add_parser("verify", help="Verify Ed25519 signature, schema & asset size bounds")
    p_ver.add_argument("--index", required=True)
    p_ver.add_argument("--sig", default=None)
    p_ver.add_argument("--schema", default=None)
    p_ver.add_argument("--pubkey-hex", default=None)
    p_ver.add_argument("--pubkey-file", default=None)
    p_ver.add_argument("--manifest", default=None)
    p_ver.add_argument("--manifest-sig", default=None)
    p_ver.set_defaults(func=cmd_verify)

    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
