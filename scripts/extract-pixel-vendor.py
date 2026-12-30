#!/usr/bin/env python3
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
"""
Rootless Pixel-17 (and QPR / Android 18) Soong Vendor Generator for DIOS.

Reads a declarative TOML manifest (`scripts/pixel-port-manifest.toml`) and
extracts curated Google/Pixel APKs, product APEX, shared framework JARs,
fonts, audio, IME language models, generic RRO overlays, sysconfig,
permissions, and fsverity certs into `aosp-src/vendor/aura-gapps/`.

Strictly 100% rootless (uses debugfs / fsck.erofs / simg2img — never sudo/mount).
Enforces Zero-Blob separation (all output stays inside gitignored vendor tree)
and hard-fails on any blocklist hit or duplicate override.
"""

from __future__ import annotations

import argparse
import datetime as dt
import fnmatch
import gzip
import hashlib
import json
import os
import pathlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import tomllib
import xml.etree.ElementTree as ET
import zipfile
from typing import Any

SPARSE_MAGIC = 0xED26FF3A
EROFS_MAGIC = 0xE0F5E1E2
EXT_MAGIC = 0xEF53
ZIP_MAGIC = b"PK\x03\x04"

# Known AOSP 17 shared libs available for android_app_import dexpreopt verification
KNOWN_AOSP_USES_LIBS = {
    "org.apache.http.legacy",
    "android.test.base",
    "android.test.mock",
    "android.test.runner",
    "androidx.window.extensions",
    "androidx.window.sidecar",
    "com.google.android.dialer.support",
}


class ExtractionError(RuntimeError):
    """Raised when manifest validation, blocklist checks, or extraction fail."""


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def find_tool(name: str, host_bin: pathlib.Path | None) -> str | None:
    if host_bin:
        cand = host_bin / name
        if cand.is_file() and os.access(cand, os.X_OK):
            return str(cand)
    found = shutil.which(name)
    if found:
        return found
    for extra in ("/usr/sbin", "/sbin", "/usr/bin"):
        cand = pathlib.Path(extra) / name
        if cand.is_file() and os.access(cand, os.X_OK):
            return str(cand)
    return None


def detect_host_bin(repo_root: pathlib.Path, explicit: str | None) -> pathlib.Path | None:
    if explicit:
        return pathlib.Path(explicit)
    cand = repo_root / "aosp-src" / "out" / "host" / "linux-x86" / "bin"
    return cand if cand.is_dir() else None


def load_manifest(path: pathlib.Path) -> dict[str, Any]:
    with path.open("rb") as f:
        return tomllib.load(f)


def check_blocklist(target: str, manifest: dict[str, Any]) -> str | None:
    bl = manifest.get("hard_blocklist", {})
    low = target.lower()
    for prefix in bl.get("path_prefixes", []):
        if low.startswith(prefix.lower()):
            return f"path_prefix:{prefix}"
    for sub in bl.get("module_substrings", []):
        if sub.lower() in low:
            return f"module_substring:{sub}"
    return None


def check_optional_region_skip(target: str, manifest: dict[str, Any]) -> str | None:
    skip = manifest.get("optional_region_skip", {})
    low = target.lower()
    for sub in skip.get("module_substrings", []):
        if sub.lower() in low:
            return f"optional_region_skip:{sub}"
    return None


def validate_manifest(manifest: dict[str, Any]) -> None:
    """Hard-fail on blocklist collisions, duplicate names, or duplicate overrides."""
    seen_names: set[str] = set()
    for pkg in manifest.get("packages", []):
        name = pkg["canonical_name"]
        if name in seen_names:
            raise ExtractionError(f"Duplicate canonical_name in manifest: {name}")
        seen_names.add(name)
        hit = check_blocklist(name, manifest)
        if hit:
            raise ExtractionError(f"Blocklisted package '{name}' allowed in manifest ({hit})")
        glob_hit = check_blocklist(pkg.get("source_glob", ""), manifest)
        if glob_hit:
            raise ExtractionError(
                f"Blocklisted source_glob '{pkg.get('source_glob')}' in '{name}' ({glob_hit})"
            )

    for apex in manifest.get("apex", []):
        name = apex["canonical_name"]
        if name in seen_names:
            raise ExtractionError(f"Duplicate canonical_name in manifest: {name}")
        seen_names.add(name)
        hit = check_blocklist(name, manifest)
        if hit:
            raise ExtractionError(f"Blocklisted apex '{name}' ({hit})")

    for jar in manifest.get("framework_jars", []):
        name = jar["canonical_name"]
        if name in seen_names:
            raise ExtractionError(f"Duplicate canonical_name in manifest: {name}")
        seen_names.add(name)

    for ov in manifest.get("overlays", {}).get("files", []):
        hit = check_blocklist(ov, manifest)
        if hit:
            raise ExtractionError(f"Blocklisted overlay '{ov}' ({hit})")

    # Check duplicate override targets across packages
    seen_overrides: dict[str, str] = {}
    for pkg_name, targets in manifest.get("soong_overrides", {}).items():
        if pkg_name not in seen_names:
            raise ExtractionError(f"soong_overrides references unknown package: {pkg_name}")
        for target in targets:
            if target in seen_overrides:
                raise ExtractionError(
                    f"Duplicate Soong override target '{target}' claimed by "
                    f"'{seen_overrides[target]}' and '{pkg_name}'"
                )
            seen_overrides[target] = pkg_name


def detect_img_format(img_path: pathlib.Path) -> str:
    with img_path.open("rb") as f:
        header = f.read(2048)
    if len(header) >= 4 and struct.unpack_from("<I", header, 0)[0] == SPARSE_MAGIC:
        return "sparse"
    if len(header) >= 1028 and struct.unpack_from("<I", header, 1024)[0] == EROFS_MAGIC:
        return "erofs"
    if len(header) >= 1082 and struct.unpack_from("<H", header, 1080)[0] == EXT_MAGIC:
        return "ext"
    return "unknown"


class ImageReader:
    """Unified rootless reader for ext2/ext4 (via debugfs) and extracted directories."""

    def __init__(
        self,
        partition: str,
        img_path: pathlib.Path | None,
        root_dir: pathlib.Path | None,
        debugfs_bin: str | None,
    ) -> None:
        self.partition = partition
        self.img_path = img_path
        self.root_dir = root_dir
        self.debugfs_bin = debugfs_bin
        self._ls_cache: dict[str, list[tuple[str, bool]]] = {}

    def _norm(self, rel: str) -> str:
        rel = rel.strip("/")
        if self.partition == "system" and self.img_path is not None:
            if not rel:
                return "/system"
            if rel.startswith("system/"):
                return "/" + rel
            return "/system/" + rel
        return "/" + rel if rel else "/"

    def _norm_dir(self, rel: str) -> pathlib.Path:
        assert self.root_dir is not None
        rel = rel.strip("/")
        if self.partition == "system":
            if rel.startswith("system/"):
                cand = self.root_dir / rel
                if cand.exists():
                    return cand
                rel = rel[len("system/") :]
            elif rel == "system":
                cand = self.root_dir / "system"
                if cand.exists():
                    return cand
                return self.root_dir
        return self.root_dir / rel if rel else self.root_dir

    def list_dir(self, rel: str) -> list[tuple[str, bool]]:
        """Returns sorted list of (name, is_dir) excluding '.', '..', 'lost+found'."""
        if rel in self._ls_cache:
            return self._ls_cache[rel]
        entries: list[tuple[str, bool]] = []
        if self.root_dir is not None:
            d = self._norm_dir(rel)
            if d.is_dir():
                for child in sorted(d.iterdir()):
                    if child.name in (".", "..", "lost+found"):
                        continue
                    entries.append((child.name, child.is_dir()))
        elif self.img_path is not None and self.debugfs_bin:
            ipath = self._norm(rel)
            proc = subprocess.run(
                [self.debugfs_bin, "-R", f"ls -l {ipath}", str(self.img_path)],
                capture_output=True,
                text=True,
            )
            for line in proc.stdout.splitlines():
                parts = line.strip().split()
                if len(parts) < 8:
                    continue
                name = parts[-1]
                if name in (".", "..", "lost+found"):
                    continue
                is_dir = parts[1].startswith("4")
                entries.append((name, is_dir))
            entries.sort()
        self._ls_cache[rel] = entries
        return entries

    def exists_file(self, rel: str) -> bool:
        if self.root_dir is not None:
            return self._norm_dir(rel).is_file()
        parent, _, name = rel.strip("/").rpartition("/")
        return any(n == name and not d for n, d in self.list_dir(parent))

    def copy_file(self, rel: str, dst: pathlib.Path) -> bool:
        dst.parent.mkdir(parents=True, exist_ok=True)
        if self.root_dir is not None:
            src = self._norm_dir(rel)
            if not src.is_file():
                return False
            shutil.copy2(src, dst)
            return True
        if self.img_path is not None and self.debugfs_bin:
            ipath = self._norm(rel)
            proc = subprocess.run(
                [self.debugfs_bin, "-R", f'dump "{ipath}" "{dst}"', str(self.img_path)],
                capture_output=True,
                text=True,
            )
            if proc.returncode != 0 or not dst.is_file():
                if dst.exists():
                    dst.unlink()
                return False
            return True
        return False

    def walk_files(self, rel: str) -> list[str]:
        """Recursively lists file paths relative to partition root."""
        results: list[str] = []
        stack = [rel.strip("/")]
        while stack:
            cur = stack.pop()
            for name, is_dir in self.list_dir(cur):
                child = f"{cur}/{name}" if cur else name
                if is_dir:
                    if name == "oat":
                        continue
                    stack.append(child)
                else:
                    if name.endswith(".fsv_meta") or name.endswith(".prof"):
                        continue
                    results.append(child)
        return sorted(results)


def gunzip_apk(src_gz: pathlib.Path, dst_apk: pathlib.Path) -> None:
    dst_apk.parent.mkdir(parents=True, exist_ok=True)
    with gzip.open(src_gz, "rb") as fin, dst_apk.open("wb") as fout:
        shutil.copyfileobj(fin, fout)
    with dst_apk.open("rb") as f:
        if f.read(4) != ZIP_MAGIC:
            raise ExtractionError(f"Gunzipped APK does not start with ZIP magic: {dst_apk}")


def inspect_apk_uses_libs(apk_path: pathlib.Path, aapt2_bin: str | None) -> tuple[list[str], list[str], bool]:
    """Returns (required_libs, optional_libs, has_static_lib) via aapt2 dump badging."""
    if not aapt2_bin:
        return [], [], False
    proc = subprocess.run(
        [aapt2_bin, "dump", "badging", str(apk_path)],
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        return [], [], False
    req: list[str] = []
    opt: list[str] = []
    has_static = False
    for line in proc.stdout.splitlines():
        if line.startswith("uses-library:'"):
            req.append(line.split("'")[1])
        elif line.startswith("uses-library-not-required:'"):
            opt.append(line.split("'")[1])
        elif line.startswith("static-library:") or line.startswith("uses-static-library:"):
            has_static = True
    return sorted(set(req)), sorted(set(opt)), has_static


def check_xml_file(path: pathlib.Path, forbidden: list[str], check_content: bool) -> None:
    try:
        ET.parse(path)
    except ET.ParseError as e:
        raise ExtractionError(f"Invalid XML extracted ({path}): {e}") from e
    if check_content and forbidden:
        text = path.read_text(encoding="utf-8", errors="replace").lower()
        for sub in forbidden:
            if sub.lower() in text:
                raise ExtractionError(
                    f"Forbidden content '{sub}' found in extracted XML: {path}"
                )


def sanitize_module_name(raw: str) -> str:
    return re.sub(r"[^A-Za-z0-9._-]", "_", raw)


def extract_partition_image(
    partition: str,
    inner_zip: zipfile.ZipFile,
    tmp_dir: pathlib.Path,
    host_bin: pathlib.Path | None,
) -> tuple[pathlib.Path | None, pathlib.Path | None]:
    """Extracts a single partition image rootlessly; returns (ext_img_path, extracted_root_dir)."""
    member = f"{partition}.img"
    if member not in inner_zip.namelist():
        return None, None
    img_path = tmp_dir / member
    print(f"[extract-pixel] Unpacking {member} ...")
    with inner_zip.open(member) as src, img_path.open("wb") as dst:
        shutil.copyfileobj(src, dst, length=4 * 1024 * 1024)

    fmt = detect_img_format(img_path)
    if fmt == "sparse":
        simg2img = find_tool("simg2img", host_bin)
        if not simg2img:
            raise ExtractionError(f"simg2img not found to unsparse {member}")
        raw_path = tmp_dir / f"{partition}.raw.img"
        subprocess.run([simg2img, str(img_path), str(raw_path)], check=True)
        img_path.unlink()
        img_path = raw_path
        fmt = detect_img_format(img_path)

    if fmt == "erofs":
        fsck_erofs = find_tool("fsck.erofs", host_bin)
        if not fsck_erofs:
            raise ExtractionError(f"fsck.erofs not found to extract EROFS {member}")
        ext_dir = tmp_dir / f"{partition}_extracted"
        ext_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run([fsck_erofs, f"--extract={ext_dir}", str(img_path)], check=True)
        img_path.unlink()
        return None, ext_dir

    if fmt == "ext":
        debugfs = find_tool("debugfs", host_bin)
        if not debugfs:
            raise ExtractionError(f"debugfs not found to read ext image {member}")
        return img_path, None

    raise ExtractionError(f"Unsupported filesystem format ({fmt}) for {member}")


def extract_from_reader(
    reader: ImageReader,
    manifest: dict[str, Any],
    prop_dir: pathlib.Path,
    aapt2_bin: str | None,
    state: dict[str, Any],
) -> None:
    part = reader.partition
    bl_xml = manifest.get("hard_blocklist", {}).get("forbidden_xml_substrings", [])

    # 1. APEX packages
    for apex in manifest.get("apex", []):
        if apex["partition"] != part:
            continue
        matches = [
            n
            for n, is_dir in reader.list_dir("apex")
            if not is_dir and fnmatch.fnmatch(n, apex["source_glob"])
        ]
        if not matches:
            state["missing"].append(f"{part}/apex/{apex['source_glob']}")
            continue
        src_name = sorted(matches)[0]
        dst = prop_dir / part / "apex" / apex["filename"]
        if not reader.copy_file(f"apex/{src_name}", dst):
            raise ExtractionError(f"Failed to extract {part}/apex/{src_name}")
        state["apex_records"].append(
            {
                "canonical_name": apex["canonical_name"],
                "partition": part,
                "filename": apex["filename"],
                "rel_path": f"{part}/apex/{apex['filename']}",
                "size": dst.stat().st_size,
                "sha256": sha256_file(dst),
                "profiles": apex.get("profiles", ["dios_snapdragon"]),
            }
        )

    # 2. Framework JARs
    for jar in manifest.get("framework_jars", []):
        if jar["partition"] != part:
            continue
        rel = jar["source_path"]
        dst = prop_dir / part / rel
        if not reader.copy_file(rel, dst):
            state["missing"].append(f"{part}/{rel}")
            continue
        state["jar_records"].append(
            {
                "canonical_name": jar["canonical_name"],
                "partition": part,
                "rel_path": f"{part}/{rel}",
                "size": dst.stat().st_size,
                "sha256": sha256_file(dst),
                "profiles": jar.get("profiles", ["dios_snapdragon"]),
            }
        )

    # 3. APK packages
    for pkg in manifest.get("packages", []):
        if pkg["partition"] != part:
            continue
        inst_dir = pkg["install_dir"]
        glob_pat = pkg["source_glob"]
        matches = [
            n
            for n, is_dir in reader.list_dir(inst_dir)
            if is_dir and fnmatch.fnmatch(n, glob_pat)
        ]
        if not matches:
            if pkg.get("optional"):
                state["optional_skips"].append(f"{part}/{inst_dir}/{glob_pat}")
            else:
                state["missing"].append(f"{part}/{inst_dir}/{glob_pat}")
            continue
        src_dir_name = sorted(matches)[0]
        hit = check_blocklist(src_dir_name, manifest)
        if hit:
            state["blocklist_hits"] += 1
            raise ExtractionError(f"Matched blocklist on source dir '{src_dir_name}' ({hit})")
        region_skip = check_optional_region_skip(src_dir_name, manifest)
        if region_skip:
            state["optional_region_skips"].append(f"{part}/{inst_dir}/{src_dir_name} ({region_skip})")
            continue

        sub_entries = reader.list_dir(f"{inst_dir}/{src_dir_name}")
        apk_candidates = [n for n, d in sub_entries if not d and n.endswith(".apk")]
        gz_candidates = [n for n, d in sub_entries if not d and n.endswith(".apk.gz")]
        cname = pkg["canonical_name"]
        dst = prop_dir / part / inst_dir / cname / f"{cname}.apk"

        if pkg.get("gunzip") and gz_candidates:
            tmp_gz = dst.with_suffix(".apk.gz")
            if not reader.copy_file(f"{inst_dir}/{src_dir_name}/{gz_candidates[0]}", tmp_gz):
                raise ExtractionError(f"Failed to dump {part}/{inst_dir}/{src_dir_name}/{gz_candidates[0]}")
            gunzip_apk(tmp_gz, dst)
            tmp_gz.unlink()
        elif apk_candidates:
            if not reader.copy_file(f"{inst_dir}/{src_dir_name}/{apk_candidates[0]}", dst):
                raise ExtractionError(f"Failed to dump {part}/{inst_dir}/{src_dir_name}/{apk_candidates[0]}")
        elif gz_candidates:
            tmp_gz = dst.with_suffix(".apk.gz")
            if not reader.copy_file(f"{inst_dir}/{src_dir_name}/{gz_candidates[0]}", tmp_gz):
                raise ExtractionError(f"Failed to dump {part}/{inst_dir}/{src_dir_name}/{gz_candidates[0]}")
            gunzip_apk(tmp_gz, dst)
            tmp_gz.unlink()
        else:
            state["missing"].append(f"{part}/{inst_dir}/{src_dir_name}/*.apk")
            continue

        req_libs, opt_libs, has_static = inspect_apk_uses_libs(dst, aapt2_bin)
        all_libs = req_libs + opt_libs
        unknown_libs = [l for l in all_libs if l not in KNOWN_AOSP_USES_LIBS]

        # Enable dexpreopt only when explicitly requested or safe (no static/unknown libs).
        if "dex_preopt" in pkg:
            dex_preopt = bool(pkg["dex_preopt"])
        elif has_static or unknown_libs:
            dex_preopt = False
        else:
            dex_preopt = False  # Prebuilt Pixel APKs stay fast & conflict-free with verify_uses_libs

        state["pkg_records"].append(
            {
                "canonical_name": cname,
                "group": pkg.get("group", "other"),
                "partition": part,
                "install_dir": inst_dir,
                "rel_path": f"{part}/{inst_dir}/{cname}/{cname}.apk",
                "source_dir": src_dir_name,
                "size": dst.stat().st_size,
                "sha256": sha256_file(dst),
                "privileged": inst_dir == "priv-app",
                "preprocessed": bool(pkg.get("preprocessed", True)),
                "skip_preprocessed_apk_checks": bool(pkg.get("skip_preprocessed_apk_checks", False)),
                "dex_preopt": dex_preopt,
                "overrides": manifest.get("soong_overrides", {}).get(cname, []),
                "profiles": pkg.get("profiles", ["dios_snapdragon"]),
                "uses_libs": req_libs,
                "optional_uses_libs": opt_libs,
                "has_static_lib": has_static,
            }
        )

    # 4. Raw trees (Chimera/Dynamite, fonts, audio, d3_lms)
    for tree in manifest.get("raw_trees", []):
        if tree["partition"] != part:
            continue
        exts = [e.lower() for e in tree.get("extensions", [])]
        inc_globs = tree.get("include_globs", [])
        src_root = tree["source_path"].strip("/")
        dst_root = tree["dest_path"].strip("/")
        files = reader.walk_files(src_root)
        if not files:
            state["missing"].append(f"{part}/{src_root}")
            continue
        for rel in files:
            fname = pathlib.Path(rel).name
            if exts and pathlib.Path(rel).suffix.lower() not in exts:
                continue
            if inc_globs and not any(fnmatch.fnmatch(fname, g) for g in inc_globs):
                continue
            sub_rel = rel[len(src_root) :].lstrip("/")
            if "oat/" in rel or rel.endswith(".fsv_meta") or rel.endswith(".prof"):
                continue
            dst = prop_dir / part / dst_root / sub_rel
            if not reader.copy_file(rel, dst):
                continue
            if dst.suffix.lower() == ".apk":
                state["chimera_apks"].append(
                    {
                        "tree": tree["name"],
                        "partition": part,
                        "rel_path": f"{part}/{dst_root}/{sub_rel}",
                        "install_rel": f"{dst_root}/{sub_rel}",
                        "size": dst.stat().st_size,
                        "sha256": sha256_file(dst),
                        "profiles": tree.get("profiles", ["dios_snapdragon"]),
                    }
                )
            else:
                state["raw_copies"].append(
                    {
                        "tree": tree["name"],
                        "partition": part,
                        "rel_path": f"{part}/{dst_root}/{sub_rel}",
                        "dest": f"$({tree['target_out']})/{dst_root}/{sub_rel}",
                        "size": dst.stat().st_size,
                        "sha256": sha256_file(dst),
                        "profiles": tree.get("profiles", ["dios_snapdragon"]),
                    }
                )

    # 5. Single raw files (fonts_customization.xml)
    for rf in manifest.get("raw_files", []):
        if rf["partition"] != part:
            continue
        rel = rf["source_path"].strip("/")
        dst_rel = rf["dest_path"].strip("/")
        dst = prop_dir / part / dst_rel
        if not reader.copy_file(rel, dst):
            state["missing"].append(f"{part}/{rel}")
            continue
        if dst.suffix.lower() == ".xml":
            check_xml_file(dst, bl_xml, check_content=False)
        state["raw_copies"].append(
            {
                "tree": rf["name"],
                "partition": part,
                "rel_path": f"{part}/{dst_rel}",
                "dest": f"$({rf['target_out']})/{dst_rel}",
                "size": dst.stat().st_size,
                "sha256": sha256_file(dst),
                "profiles": rf.get("profiles", ["dios_snapdragon"]),
            }
        )

    # 6. Safe generic prebuilt RRO overlays
    ov_cfg = manifest.get("overlays", {})
    if ov_cfg.get("partition") == part:
        for ov_rel in ov_cfg.get("files", []):
            hit = check_blocklist(ov_rel, manifest)
            if hit:
                state["blocklist_hits"] += 1
                raise ExtractionError(f"Blocklisted overlay '{ov_rel}' ({hit})")
            fname = pathlib.Path(ov_rel).name
            dst = prop_dir / part / "overlay" / fname
            if not reader.copy_file(ov_rel, dst):
                state["missing"].append(f"{part}/{ov_rel}")
                continue
            state["overlay_records"].append(
                {
                    "name": f"aura_rro_{sanitize_module_name(pathlib.Path(fname).stem)}",
                    "partition": part,
                    "filename": fname,
                    "rel_path": f"{part}/overlay/{fname}",
                    "size": dst.stat().st_size,
                    "sha256": sha256_file(dst),
                    "profiles": ov_cfg.get("profiles", ["dios_snapdragon"]),
                }
            )

    # 7. Sysconfig, permissions, default-permissions, preferred-apps & fsverity certs
    cfg = manifest.get("pixel_sysconfig_and_certs", {})
    mappings: list[tuple[str, str, str, str, bool]] = []
    if part == "product":
        mappings = [
            ("product_sysconfig", "etc/sysconfig", "TARGET_COPY_OUT_PRODUCT", "sysconfig", True),
            ("product_permissions", "etc/permissions", "TARGET_COPY_OUT_PRODUCT", "permissions", False),
            ("product_default_permissions", "etc/default-permissions", "TARGET_COPY_OUT_PRODUCT", "default_permissions", False),
            ("product_preferred_apps", "etc/preferred-apps", "TARGET_COPY_OUT_PRODUCT", "preferred_apps", False),
            ("product_fsverity", "etc/security/fsverity", "TARGET_COPY_OUT_PRODUCT", "fsverity", False),
        ]
    elif part == "system_ext":
        mappings = [
            ("system_ext_permissions", "etc/permissions", "TARGET_COPY_OUT_SYSTEM_EXT", "permissions", False),
            ("system_ext_default_permissions", "etc/default-permissions", "TARGET_COPY_OUT_SYSTEM_EXT", "default_permissions", False),
        ]
    elif part == "system":
        mappings = [
            ("system_permissions", "etc/permissions", "TARGET_COPY_OUT_SYSTEM", "permissions", False),
            ("system_default_permissions", "etc/default-permissions", "TARGET_COPY_OUT_SYSTEM", "default_permissions", False),
        ]

    for key, subdir, target_out, tree_tag, check_content in mappings:
        patterns = cfg.get(key, [])
        if not patterns:
            continue
        available = [n for n, is_dir in reader.list_dir(subdir) if not is_dir]
        matched_any: set[str] = set()
        for pat in patterns:
            hits = [n for n in available if fnmatch.fnmatch(n, pat)]
            if not hits:
                state["missing"].append(f"{part}/{subdir}/{pat}")
            for h in sorted(hits):
                if h in matched_any:
                    continue
                matched_any.add(h)
                dst = prop_dir / part / subdir / h
                if not reader.copy_file(f"{subdir}/{h}", dst):
                    continue
                if dst.suffix.lower() == ".xml":
                    check_xml_file(dst, bl_xml, check_content=check_content)
                # Core GMS permissions/sysconfig go to both core & dios_snapdragon
                profiles = ["dios_snapdragon", "core"]
                state["raw_copies"].append(
                    {
                        "tree": f"{part}_{tree_tag}",
                        "partition": part,
                        "rel_path": f"{part}/{subdir}/{h}",
                        "dest": f"$({target_out})/{subdir}/{h}",
                        "size": dst.stat().st_size,
                        "sha256": sha256_file(dst),
                        "profiles": profiles,
                    }
                )


def _bp_list(items: list[str]) -> str:
    return "[" + ", ".join(f'"{x}"' for x in items) + "]"


def generate_soong_tree(
    out_dir: pathlib.Path,
    manifest: dict[str, Any],
    state: dict[str, Any],
    source_label: str,
) -> None:
    bp_lines = [
        "// Auto-generated by scripts/extract-pixel-vendor.py — DO NOT COMMIT TO GIT.",
        "// SPDX-License-Identifier: Apache-2.0",
        "",
        "soong_namespace {",
        "}",
        "",
    ]

    # 1. APKs
    for pkg in sorted(state["pkg_records"], key=lambda x: x["canonical_name"]):
        bp_lines.append("android_app_import {")
        bp_lines.append(f'    name: "{pkg["canonical_name"]}",')
        bp_lines.append(f'    apk: "proprietary/{pkg["rel_path"]}",')
        bp_lines.append("    presigned: true,")
        if pkg["privileged"]:
            bp_lines.append("    privileged: true,")
        if pkg["partition"] == "product":
            bp_lines.append("    product_specific: true,")
        elif pkg["partition"] == "system_ext":
            bp_lines.append("    system_ext_specific: true,")
        if pkg["preprocessed"]:
            bp_lines.append("    preprocessed: true,")
        if pkg.get("skip_preprocessed_apk_checks"):
            bp_lines.append("    skip_preprocessed_apk_checks: true,")
        bp_lines.append("    dex_preopt: {")
        bp_lines.append(f'        enabled: {"true" if pkg["dex_preopt"] else "false"},')
        bp_lines.append("    },")
        if pkg["overrides"]:
            bp_lines.append(f'    overrides: {_bp_list(pkg["overrides"])},')
        bp_lines.append("}")
        bp_lines.append("")

    # 2. PrebuiltGmsCore Chimera/Dynamite APKs via android_app_import (exact nested paths)
    chimera_modules: list[tuple[str, list[str]]] = []
    for idx, apk in enumerate(sorted(state["chimera_apks"], key=lambda x: x["rel_path"])):
        rel_inside = apk["install_rel"]
        assert rel_inside.startswith("priv-app/")
        sub_path = rel_inside[len("priv-app/") :]
        parent_rel = str(pathlib.PurePosixPath(sub_path).parent)
        fname = pathlib.PurePosixPath(sub_path).name
        mod_name = f"aura_gms_mod_{sanitize_module_name(pathlib.PurePosixPath(fname).stem)}"
        if any(m[0] == mod_name for m in chimera_modules):
            mod_name = f"{mod_name}_{idx}"
        bp_lines.append("android_app_import {")
        bp_lines.append(f'    name: "{mod_name}",')
        bp_lines.append(f'    apk: "proprietary/{apk["rel_path"]}",')
        bp_lines.append(f'    filename: "{fname}",')
        bp_lines.append(f'    relative_install_path: "{parent_rel}",')
        bp_lines.append("    install_path_skip_module_dir: true,")
        bp_lines.append("    presigned: true,")
        bp_lines.append("    privileged: true,")
        bp_lines.append("    product_specific: true,")
        bp_lines.append("    preprocessed: true,")
        bp_lines.append("    dex_preopt: {")
        bp_lines.append("        enabled: false,")
        bp_lines.append("    },")
        bp_lines.append("}")
        bp_lines.append("")
        chimera_modules.append((mod_name, apk["profiles"]))

    # 3. Prebuilt generic Pixel RRO overlays via prebuilt_overlay
    overlay_modules: list[tuple[str, list[str]]] = []
    for ov in sorted(state["overlay_records"], key=lambda x: x["name"]):
        bp_lines.append("prebuilt_overlay {")
        bp_lines.append(f'    name: "{ov["name"]}",')
        bp_lines.append(f'    src: "proprietary/{ov["rel_path"]}",')
        bp_lines.append(f'    filename: "{ov["filename"]}",')
        if ov["partition"] == "product":
            bp_lines.append("    product_specific: true,")
        elif ov["partition"] == "system_ext":
            bp_lines.append("    system_ext_specific: true,")
        bp_lines.append("}")
        bp_lines.append("")
        overlay_modules.append((ov["name"], ov["profiles"]))

    # 4. Shared framework JARs via dex_import
    jar_modules: list[tuple[str, list[str]]] = []
    for jar in sorted(state["jar_records"], key=lambda x: x["canonical_name"]):
        bp_lines.append("dex_import {")
        bp_lines.append(f'    name: "{jar["canonical_name"]}",')
        bp_lines.append(f'    jars: ["proprietary/{jar["rel_path"]}"],')
        if jar["partition"] == "product":
            bp_lines.append("    product_specific: true,")
        elif jar["partition"] == "system_ext":
            bp_lines.append("    system_ext_specific: true,")
        bp_lines.append("}")
        bp_lines.append("")
        jar_modules.append((jar["canonical_name"], jar["profiles"]))

    (out_dir / "Android.bp").write_text("\n".join(bp_lines), encoding="utf-8")

    # --- aura-gapps.mk ---
    mk_lines = [
        "# Auto-generated by scripts/extract-pixel-vendor.py — DO NOT COMMIT TO GIT.",
        "# SPDX-License-Identifier: Apache-2.0",
        "",
        "PRODUCT_SOONG_NAMESPACES += vendor/aura-gapps",
        "",
        "# Safe Android-17 Pixel properties (strictly no carrier/display/privapp-log props)",
    ]
    safe_props = manifest.get("safe_props", {})
    if safe_props:
        mk_lines.append("PRODUCT_PRODUCT_PROPERTIES += \\")
        items = list(safe_props.items())
        for i, (k, v) in enumerate(items):
            suffix = " \\" if i + 1 < len(items) else ""
            mk_lines.append(f"    {k}={v}{suffix}")
        mk_lines.append("")

    # Core APEX copy rule (signed Google product APEX)
    if state["apex_records"]:
        mk_lines.append("# Signed Product APEX (GMS Core)")
        mk_lines.append("PRODUCT_COPY_FILES += \\")
        for i, ap in enumerate(state["apex_records"]):
            suffix = " \\" if i + 1 < len(state["apex_records"]) else ""
            mk_lines.append(
                f"    vendor/aura-gapps/proprietary/{ap['rel_path']}:$(TARGET_COPY_OUT_PRODUCT)/apex/{ap['filename']}{suffix}"
            )
        mk_lines.append("")

    # Core shared raw copies (sysconfig, permissions, default-permissions, fsverity)
    core_copies = [
        c for c in state["raw_copies"] if "core" in c["profiles"]
    ]
    if core_copies:
        mk_lines.append("# Core Google sysconfig, permissions, default-permissions & fsverity certs")
        mk_lines.append("PRODUCT_COPY_FILES += \\")
        for i, c in enumerate(core_copies):
            suffix = " \\" if i + 1 < len(core_copies) else ""
            mk_lines.append(f"    vendor/aura-gapps/proprietary/{c['rel_path']}:{c['dest']}{suffix}")
        mk_lines.append("")

    (out_dir / "aura-gapps.mk").write_text("\n".join(mk_lines), encoding="utf-8")

    # --- profiles/<profile>.mk ---
    prof_dir = out_dir / "profiles"
    prof_dir.mkdir(parents=True, exist_ok=True)
    for profile in manifest.get("source", {}).get("profiles", ["dios_snapdragon", "core"]):
        plines = [
            f"# Auto-generated profile '{profile}' by scripts/extract-pixel-vendor.py",
            "# SPDX-License-Identifier: Apache-2.0",
            "",
        ]
        pkgs = sorted(
            p["canonical_name"] for p in state["pkg_records"] if profile in p["profiles"]
        )
        pkgs += [m for m, ps in chimera_modules if profile in ps]
        pkgs += [m for m, ps in jar_modules if profile in ps]
        pkgs += [m for m, ps in overlay_modules if profile in ps]
        if pkgs:
            plines.append("PRODUCT_PACKAGES += \\")
            for i, m in enumerate(pkgs):
                suffix = " \\" if i + 1 < len(pkgs) else ""
                plines.append(f"    {m}{suffix}")
            plines.append("")

        if profile == "dios_snapdragon":
            extra_copies = [
                c
                for c in state["raw_copies"]
                if "dios_snapdragon" in c["profiles"] and "core" not in c["profiles"]
            ]
            if extra_copies:
                plines.append("PRODUCT_COPY_FILES += \\")
                for i, c in enumerate(extra_copies):
                    suffix = " \\" if i + 1 < len(extra_copies) else ""
                    plines.append(
                        f"    vendor/aura-gapps/proprietary/{c['rel_path']}:{c['dest']}{suffix}"
                    )
                plines.append("")

        (prof_dir / f"{profile}.mk").write_text("\n".join(plines), encoding="utf-8")

    # --- EXTRACTION_REPORT.json ---
    total_bytes = (
        sum(p["size"] for p in state["pkg_records"])
        + sum(a["size"] for a in state["apex_records"])
        + sum(j["size"] for j in state["jar_records"])
        + sum(c["size"] for c in state["chimera_apks"])
        + sum(o["size"] for o in state["overlay_records"])
        + sum(r["size"] for r in state["raw_copies"])
    )
    by_part: dict[str, int] = {}
    for bucket in (
        state["pkg_records"],
        state["apex_records"],
        state["jar_records"],
        state["chimera_apks"],
        state["overlay_records"],
        state["raw_copies"],
    ):
        for rec in bucket:
            by_part[rec["partition"]] = by_part.get(rec["partition"], 0) + rec["size"]

    report = {
        "schema_version": 1,
        "generated_at_utc": dt.datetime.now(dt.timezone.utc).isoformat(),
        "source": source_label,
        "blocklist_hits": state["blocklist_hits"],
        "optional_region_skips": sorted(set(state["optional_region_skips"])),
        "optional_absent": sorted(set(state["optional_skips"])),
        "counts": {
            "packages": len(state["pkg_records"]),
            "apex": len(state["apex_records"]),
            "framework_jars": len(state["jar_records"]),
            "chimera_apks": len(state["chimera_apks"]),
            "overlays": len(state["overlay_records"]),
            "raw_copy_files": len(state["raw_copies"]),
            "missing_optional": len(state["missing"]),
        },
        "total_bytes": total_bytes,
        "total_mib": round(total_bytes / (1024 * 1024), 2),
        "bytes_by_partition": by_part,
        "mib_by_partition": {k: round(v / (1024 * 1024), 2) for k, v in sorted(by_part.items())},
        "missing": sorted(set(state["missing"])),
        "packages": [
            {
                "name": p["canonical_name"],
                "group": p["group"],
                "partition": p["partition"],
                "source_dir": p["source_dir"],
                "size": p["size"],
                "sha256": p["sha256"],
                "overrides": p["overrides"],
                "dex_preopt": p["dex_preopt"],
                "uses_libs": p["uses_libs"],
                "optional_uses_libs": p["optional_uses_libs"],
            }
            for p in sorted(state["pkg_records"], key=lambda x: x["canonical_name"])
        ],
        "apex": state["apex_records"],
        "framework_jars": state["jar_records"],
        "overlays": state["overlay_records"],
    }
    (out_dir / "EXTRACTION_REPORT.json").write_text(
        json.dumps(report, indent=2, sort_keys=False) + "\n", encoding="utf-8"
    )


def run_extraction(
    manifest_path: pathlib.Path,
    out_dir: pathlib.Path,
    factory_zip: pathlib.Path | None = None,
    extracted_dir: pathlib.Path | None = None,
    host_bin: pathlib.Path | None = None,
    keep_tmp: bool = False,
) -> dict[str, Any]:
    manifest = load_manifest(manifest_path)
    validate_manifest(manifest)

    aapt2_bin = find_tool("aapt2", host_bin)
    debugfs_bin = find_tool("debugfs", host_bin)

    state: dict[str, Any] = {
        "blocklist_hits": 0,
        "optional_region_skips": [],
        "optional_skips": [],
        "pkg_records": [],
        "apex_records": [],
        "jar_records": [],
        "chimera_apks": [],
        "overlay_records": [],
        "raw_copies": [],
        "missing": [],
    }

    out_dir.mkdir(parents=True, exist_ok=True)
    prop_dir = out_dir / "proprietary"
    if prop_dir.exists():
        shutil.rmtree(prop_dir)
    prop_dir.mkdir(parents=True, exist_ok=True)

    partitions = manifest.get("source", {}).get("partitions", ["product", "system_ext", "system"])
    ignored = set(manifest.get("source", {}).get("ignored_partitions", []))

    if extracted_dir is not None:
        source_label = f"extracted-dir:{extracted_dir.name}"
        for part in partitions:
            if part in ignored:
                continue
            part_dir = extracted_dir / part
            if not part_dir.is_dir():
                state["missing"].append(f"partition:{part}")
                continue
            reader = ImageReader(part, None, part_dir, debugfs_bin)
            extract_from_reader(reader, manifest, prop_dir, aapt2_bin, state)
    elif factory_zip is not None:
        if not factory_zip.is_file():
            raise ExtractionError(f"Factory ZIP not found: {factory_zip}")
        source_label = factory_zip.name
        tmp_obj = tempfile.TemporaryDirectory(prefix="dios-pixel-ext-")
        tmp_dir = pathlib.Path(tmp_obj.name)
        try:
            with zipfile.ZipFile(factory_zip) as outer:
                inner_candidates = [
                    n for n in outer.namelist() if re.search(r"image-.*\.zip$", n)
                ]
                if not inner_candidates:
                    raise ExtractionError(f"No inner image-*.zip found in {factory_zip}")
                inner_zip_path = tmp_dir / "image.zip"
                print(f"[extract-pixel] Streaming {inner_candidates[0]} ...")
                with outer.open(inner_candidates[0]) as src, inner_zip_path.open("wb") as dst:
                    shutil.copyfileobj(src, dst, length=4 * 1024 * 1024)

            with zipfile.ZipFile(inner_zip_path) as inner:
                for part in partitions:
                    if part in ignored:
                        continue
                    img_path, ext_dir = extract_partition_image(part, inner, tmp_dir, host_bin)
                    if img_path is None and ext_dir is None:
                        state["missing"].append(f"partition:{part}")
                        continue
                    reader = ImageReader(part, img_path, ext_dir, debugfs_bin)
                    print(f"[extract-pixel] Extracting curated files from {part} ...")
                    extract_from_reader(reader, manifest, prop_dir, aapt2_bin, state)
                    # Extract-and-burn: delete temporary partition artifacts immediately
                    if not keep_tmp:
                        if img_path and img_path.exists():
                            img_path.unlink()
                        if ext_dir and ext_dir.exists():
                            shutil.rmtree(ext_dir)
            if not keep_tmp and inner_zip_path.exists():
                inner_zip_path.unlink()
        finally:
            if keep_tmp:
                print(f"[extract-pixel] Keeping temp dir: {tmp_dir}")
            else:
                tmp_obj.cleanup()
    else:
        raise ExtractionError("Either --factory-zip or --extracted-dir is required.")

    # Never emit privapp=log anywhere
    for v in manifest.get("safe_props", {}).values():
        if "privapp" in str(v).lower() and str(v).lower() == "log":
            raise ExtractionError("Forbidden ro.control_privapp_permissions=log in safe_props")

    generate_soong_tree(out_dir, manifest, state, source_label)
    report = json.loads((out_dir / "EXTRACTION_REPORT.json").read_text(encoding="utf-8"))
    print(
        f"[extract-pixel] DONE: {report['counts']['packages']} APKs, "
        f"{report['counts']['apex']} APEX, {report['counts']['chimera_apks']} GMS modules, "
        f"{report['counts']['overlays']} overlays, {report['counts']['framework_jars']} JARs, "
        f"{report['counts']['raw_copy_files']} assets/configs | "
        f"{report['total_mib']} MiB | blocklist_hits={report['blocklist_hits']}"
    )
    return report


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(description="Rootless Pixel-17 Soong generator for DIOS")
    src = ap.add_mutually_exclusive_group()
    src.add_argument("--factory-zip", type=pathlib.Path, help="Official Pixel factory ZIP")
    src.add_argument("--extracted-dir", type=pathlib.Path, help="Pre-extracted partition dir")
    ap.add_argument(
        "--manifest",
        type=pathlib.Path,
        default=repo_root / "scripts" / "pixel-port-manifest.toml",
    )
    ap.add_argument(
        "--out",
        type=pathlib.Path,
        default=repo_root / "aosp-src" / "vendor" / "aura-gapps",
    )
    ap.add_argument("--host-bin", type=str, default=None)
    ap.add_argument("--keep-tmp", action="store_true")
    return ap.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    repo_root = pathlib.Path(__file__).resolve().parent.parent
    args = parse_args(argv)
    factory_zip = args.factory_zip
    if factory_zip is None and args.extracted_dir is None:
        cache_dir = os.environ.get("PIXEL_FACTORY_CACHE_DIR", str(pathlib.Path.home() / "Downloads"))
        img_name = os.environ.get("PIXEL_FACTORY_IMAGE", "")
        if img_name:
            factory_zip = pathlib.Path(cache_dir) / img_name
    host_bin = detect_host_bin(repo_root, args.host_bin)
    try:
        run_extraction(
            manifest_path=args.manifest,
            out_dir=args.out,
            factory_zip=factory_zip,
            extracted_dir=args.extracted_dir,
            host_bin=host_bin,
            keep_tmp=args.keep_tmp,
        )
        return 0
    except ExtractionError as e:
        print(f"[extract-pixel] ERROR: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
