#!/usr/bin/env python3
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
"""Unit & integration tests for scripts/package-release.py."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
import zipfile
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PrivateFormat, NoEncryption, PublicFormat

SCRIPTS_DIR = Path(__file__).resolve().parent
DIOS_ROOT = SCRIPTS_DIR.parent
PACKAGER = SCRIPTS_DIR / "package-release.py"
DEVICES_TOML = DIOS_ROOT / "devices.toml"
SCHEMA_JSON = DIOS_ROOT.parent / "DIOS-Releases" / "catalog" / "schema.json"
AURA_ROOT = DIOS_ROOT.parent / "AURA"


def run_packager(*args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
    res = subprocess.run(
        [sys.executable, str(PACKAGER), *args],
        capture_output=True,
        text=True,
        check=False,
    )
    if check and res.returncode != 0:
        raise AssertionError(
            f"package-release.py failed ({res.returncode}):\n"
            f"STDOUT:\n{res.stdout}\nSTDERR:\n{res.stderr}"
        )
    return res


def find_aura_host_bin() -> Path | None:
    for rel in ("target/debug/aura", "target/release/aura"):
        cand = AURA_ROOT / rel
        if cand.is_file() and os.access(cand, os.X_OK):
            probe = subprocess.run([str(cand), "dios"], capture_output=True, text=True, check=False)
            if "merge-offline" in (probe.stdout + probe.stderr).lower():
                return cand
    return None


def make_synthetic_gapps_zip(out_zip: Path, priv: Ed25519PrivateKey) -> str:
    chunk_data = b"synthetic-aura-gapps-chunk-payload-" * 32
    chunk_sha = hashlib.sha256(chunk_data).hexdigest()
    chunk_name = "core_gms.tar.zst"
    catalog = (
        "schema_version = 1\n"
        "api_level = 37\n"
        'release_tag = "api37-test"\n'
        'base_url = "https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA-GApps/releases/latest/download"\n'
        "\n"
        "[[chunks]]\n"
        'id = "core_gms"\n'
        f'filename = "{chunk_name}"\n'
        f"size_bytes = {len(chunk_data)}\n"
        "unpacked_mb = 12\n"
        f'sha256 = "{chunk_sha}"\n'
        "required = true\n"
    ).encode("utf-8")
    sig_hex = priv.sign(catalog).hex()
    pub_hex = priv.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw).hex()
    with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_STORED) as zf:
        zf.writestr("catalog-api37.toml", catalog)
        zf.writestr("catalog-api37.toml.sig", sig_hex + "\n")
        zf.writestr(chunk_name, chunk_data)
    return pub_hex


class PackageReleaseTests(unittest.TestCase):
    def test_keygen_refuses_inside_git_worktree(self) -> None:
        bad_path = DIOS_ROOT / "should-never-exist.key"
        res = run_packager("keygen", "--out", str(bad_path), check=False)
        self.assertNotEqual(res.returncode, 0)
        self.assertFalse(bad_path.exists())
        self.assertIn("Git worktree", res.stderr)

    def test_chunk_split_zstd_roundtrip_sign_verify_and_tamper_reject(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            key = tmp / "release.key"
            pub = tmp / "release.pub"
            run_packager("keygen", "--out", str(key), "--pub-out", str(pub))
            self.assertEqual(oct(key.stat().st_mode & 0o777), "0o600")

            # Use pseudo-random bytes so compressed size reliably forces >= 2 chunks at 200 KB cap.
            payload = tmp / "payload.bin"
            orig_bytes = os.urandom(520_000)
            payload.write_bytes(orig_bytes)

            rec = tmp / "recovery.img"
            rec_bytes = b"ANDROID!" + os.urandom(4096)
            rec.write_bytes(rec_bytes)

            out_dir = tmp / "out"
            gapps_pub = "ab" * 32
            run_packager(
                "package",
                "--devices-toml",
                str(DEVICES_TOML),
                "--device",
                "myron",
                "--input",
                str(payload),
                "--recovery-img",
                str(rec),
                "--output-dir",
                str(out_dir),
                "--version",
                "17.0-20261229-TEST",
                "--release-tag",
                "myron-20261229-test",
                "--max-chunk-bytes",
                "200000",
                "--signing-key",
                str(key),
                "--gapps-pubkey",
                gapps_pub,
            )

            summary = json.loads((out_dir / "release-summary.json").read_text(encoding="utf-8"))
            chunks = summary["device_entry"]["latest"]["chunks"]
            self.assertGreaterEqual(len(chunks), 2)
            joined = bytearray()
            for ch in chunks:
                self.assertLessEqual(ch["size_bytes"], 200_000)
                data = (out_dir / ch["name"]).read_bytes()
                self.assertEqual(len(data), ch["size_bytes"])
                self.assertEqual(hashlib.sha256(data).hexdigest(), ch["sha256"])
                joined.extend(data)

            # Zstd roundtrip matches original bytes bit-for-bit.
            zstd_bin = shutil.which("zstd")
            self.assertIsNotNone(zstd_bin)
            joined_path = tmp / "joined.zst"
            joined_path.write_bytes(joined)
            dec = subprocess.run([zstd_bin, "-d", "-c", str(joined_path)], capture_output=True, check=True)
            self.assertEqual(dec.stdout, orig_bytes)

            # Recovery asset SHA-256 matches.
            self.assertEqual(
                summary["device_entry"]["latest"]["recovery_sha256"],
                hashlib.sha256(rec_bytes).hexdigest(),
            )

            # Manifest parses as expected Schema v2.
            m_path = out_dir / "dios-myron-manifest.toml"
            m_sig = out_dir / "dios-myron-manifest.toml.sig"
            m_obj = tomllib.loads(m_path.read_text(encoding="utf-8"))
            self.assertEqual(m_obj["schema_version"], 2)
            self.assertEqual(m_obj["ui_mode"], "installer-only")
            self.assertEqual(m_obj["package_kind"], "dios_rom")
            self.assertEqual(m_obj["compat"]["allowed_devices"], ["myron"])
            self.assertEqual(m_obj["addons"]["gapps"]["mode"], "dynamic_online")

            # Init + update devices-index.json and verify with schema.json.
            idx = tmp / "devices-index.json"
            idx_sig = tmp / "devices-index.json.sig"
            schema_arg = ["--schema", str(SCHEMA_JSON)] if SCHEMA_JSON.is_file() else []
            run_packager(
                "update-index",
                "--index",
                str(idx),
                "--sig",
                str(idx_sig),
                *schema_arg,
                "--init-devices-toml",
                str(DEVICES_TOML),
                "--signing-key",
                str(key),
            )
            init_data = json.loads(idx.read_text(encoding="utf-8"))
            self.assertFalse(init_data["devices"]["myron"]["has_native_build"])
            self.assertIsNone(init_data["devices"]["myron"]["latest"])

            run_packager(
                "update-index",
                "--index",
                str(idx),
                "--sig",
                str(idx_sig),
                *schema_arg,
                "--summary",
                str(out_dir / "release-summary.json"),
                "--signing-key",
                str(key),
            )
            run_packager(
                "verify",
                "--index",
                str(idx),
                "--sig",
                str(idx_sig),
                *schema_arg,
                "--pubkey-file",
                str(pub),
                "--manifest",
                str(m_path),
                "--manifest-sig",
                str(m_sig),
            )

            # Tampered index must fail verification.
            tampered_idx = tmp / "tampered.json"
            raw = bytearray(idx.read_bytes())
            raw[20] ^= 0x01
            tampered_idx.write_bytes(raw)
            bad = run_packager(
                "verify",
                "--index",
                str(tampered_idx),
                "--sig",
                str(idx_sig),
                "--pubkey-file",
                str(pub),
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)

            # Wrong domain (raw signature without DIOS-DEVICES-INDEX-V1\0) must fail.
            priv_seed = bytes.fromhex(key.read_text(encoding="ascii").strip())
            priv = Ed25519PrivateKey.from_private_bytes(priv_seed)
            wrong_sig = tmp / "wrong-domain.sig"
            wrong_sig.write_text(priv.sign(idx.read_bytes()).hex() + "\n", encoding="ascii")
            bad_dom = run_packager(
                "verify",
                "--index",
                str(idx),
                "--sig",
                str(wrong_sig),
                "--pubkey-file",
                str(pub),
                check=False,
            )
            self.assertNotEqual(bad_dom.returncode, 0)

    def test_offline_gapps_merge_roundtrip_and_excluded_from_publish_assets(self) -> None:
        aura_bin = find_aura_host_bin()
        if aura_bin is None:
            self.skipTest("host aura binary with `aura dios merge-offline` not built")

        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            key = tmp / "release.key"
            run_packager("keygen", "--out", str(key))

            gapps_priv = Ed25519PrivateKey.generate()
            gapps_zip = tmp / "AURA-GApps-Offline-API37-test.zip"
            gapps_pub = make_synthetic_gapps_zip(gapps_zip, gapps_priv)

            payload = tmp / "payload.bin"
            payload.write_bytes(b"DIOS-test-payload-" * 2048)
            rec = tmp / "recovery.img"
            rec.write_bytes(b"ANDROID!" + b"\x00" * 1024)
            out_dir = tmp / "out"

            run_packager(
                "package",
                "--devices-toml",
                str(DEVICES_TOML),
                "--device",
                "myron",
                "--input",
                str(payload),
                "--recovery-img",
                str(rec),
                "--output-dir",
                str(out_dir),
                "--version",
                "17.0-20261229-OFFLINE-TEST",
                "--release-tag",
                "myron-offline-test",
                "--signing-key",
                str(key),
                "--gapps-pubkey",
                gapps_pub,
                "--with-offline-gapps",
                str(gapps_zip),
                "--aura-bin",
                str(aura_bin),
            )

            summary = json.loads((out_dir / "release-summary.json").read_text(encoding="utf-8"))
            for asset in summary["publish_assets"]:
                self.assertNotIn("offline", asset.lower())

            offline_path = Path(summary["local_offline_bundle"])
            self.assertTrue(offline_path.is_file())
            with zipfile.ZipFile(offline_path, "r") as zf:
                names = set(zf.namelist())
                self.assertIn("dios-myron-manifest.toml", names)
                self.assertIn("addons/aura-gapps/core_gms.tar.zst", names)
                merged_manifest = tomllib.loads(zf.read("dios-myron-manifest.toml").decode("utf-8"))
                self.assertEqual(merged_manifest["addons"]["gapps"]["mode"], "embedded_offline")


if __name__ == "__main__":
    unittest.main()
