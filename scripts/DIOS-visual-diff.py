#!/usr/bin/env python3
"""DIOS visual side-by-side diff runner for Pixel 7 Pro Android 17 parity (P6).

Compares 12 stock Pixel 17 reference screenshots (1440x3120 RGBA PNG) against
dios-desktop QHD+ renders, computes luminance and correlation metrics, writes
side-by-side PNGs and 3 contact sheets, and inspects motion_reference.mp4
using only the Python stdlib MP4 box parser.
"""

from __future__ import annotations

import argparse
import math
import os
import struct
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

from PIL import Image, ImageDraw, ImageFont

EXPECTED_SIZE = (1440, 3120)
CORR_SIZE = (90, 195)

# (index_prefix, ref_stem, render_stem, label)
PAIRS: List[Tuple[str, str, str, str]] = [
    ("01", "01_lockscreen", "p2_lockscreen_shelf_dark", "Lockscreen (Dark)"),
    ("02", "02_homescreen", "p3_homescreen_dark", "Homescreen (Dark)"),
    ("03", "03_app_drawer", "p3_app_drawer_dark", "App Drawer (Dark)"),
    ("04", "04_folder_open", "p3_folder_open", "Folder Open"),
    ("05", "05_qs_collapsed", "p1_qs_collapsed_dark", "QS Collapsed (Dark)"),
    ("06", "06_qs_expanded", "p1_qs_expanded_dark", "QS Expanded (Dark)"),
    ("07", "07_recents", "p3_recents", "Recents Overview"),
    ("08", "08_volume_hud", "p4_volume_hud_dark", "Volume HUD (Dark)"),
    ("09", "09_power_menu", "p4_power_menu_dark", "Power Menu (Dark)"),
    ("10", "10_settings_main", "p5_settings_main_dark", "Settings Main (Dark)"),
    ("11", "11_settings_sub", "p5_settings_display_dark", "Settings Sub (Dark)"),
    ("12", "12_light_mode", "p1_qs_expanded_light", "QS Expanded (Light)"),
]


def load_font(size: int) -> ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size=size)
            except OSError:
                pass
    return ImageFont.load_default()


def mean_luma(img: Image.Image) -> float:
    gray = img.convert("L")
    hist = gray.histogram()
    total = sum(hist)
    if total == 0:
        return 0.0
    return sum(i * count for i, count in enumerate(hist)) / float(total)


def luma_std(img: Image.Image, mean_val: float) -> float:
    gray = img.convert("L")
    hist = gray.histogram()
    total = sum(hist)
    if total == 0:
        return 0.0
    var = sum(((i - mean_val) ** 2) * count for i, count in enumerate(hist)) / float(total)
    return math.sqrt(var)


def polarity(luma: float) -> str:
    return "light" if luma >= 128.0 else "dark"


def _pixels_l(img: Image.Image) -> List[int]:
    gray = img.convert("L").resize(CORR_SIZE, Image.Resampling.BILINEAR)
    if hasattr(gray, "get_flattened_data"):
        return list(gray.get_flattened_data())
    return list(gray.getdata())


def normalized_corr(img_a: Image.Image, img_b: Image.Image) -> float:
    a = _pixels_l(img_a)
    b = _pixels_l(img_b)
    n = len(a)
    if n == 0:
        return 0.0
    ma = sum(a) / n
    mb = sum(b) / n
    num = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    den_a = sum((x - ma) ** 2 for x in a)
    den_b = sum((y - mb) ** 2 for y in b)
    denom = math.sqrt(den_a * den_b)
    if denom == 0.0:
        return 0.0
    return num / denom


def _iter_boxes(data: bytes, start: int, end: int):
    pos = start
    while pos + 8 <= end:
        size, box_type = struct.unpack_from(">I4s", data, pos)
        header = 8
        if size == 1:
            if pos + 16 > end:
                break
            size = struct.unpack_from(">Q", data, pos + 8)[0]
            header = 16
        elif size == 0:
            size = end - pos
        if size < header or pos + size > end:
            break
        yield box_type.decode("latin1"), pos + header, pos + size
        pos += size


def parse_mp4_info(mp4_path: Path) -> Optional[Dict[str, object]]:
    if not mp4_path.is_file():
        return None
    data = mp4_path.read_bytes()
    info: Dict[str, object] = {
        "duration_s": None,
        "frames": 0,
        "width": None,
        "height": None,
        "effective_fps": None,
    }

    def walk(start: int, end: int, track_ctx: Optional[Dict[str, object]] = None):
        containers = {"moov", "trak", "mdia", "minf", "stbl"}
        for btype, pstart, pend in _iter_boxes(data, start, end):
            payload = data[pstart:pend]
            if btype == "mvhd" and len(payload) >= 20:
                version = payload[0]
                if version == 0 and len(payload) >= 20:
                    timescale, duration = struct.unpack_from(">II", payload, 12)
                    if timescale > 0:
                        info["duration_s"] = duration / float(timescale)
                elif version == 1 and len(payload) >= 32:
                    timescale, duration = struct.unpack_from(">IQ", payload, 20)
                    if timescale > 0:
                        info["duration_s"] = duration / float(timescale)
            elif btype == "trak":
                ctx: Dict[str, object] = {"handler": None, "frames": 0, "duration_s": None, "w": None, "h": None}
                walk(pstart, pend, ctx)
                if ctx.get("handler") == "vide" or (ctx.get("w") and ctx.get("h")):
                    if int(ctx["frames"]) > int(info["frames"]):
                        info["frames"] = ctx["frames"]
                        info["width"] = ctx["w"]
                        info["height"] = ctx["h"]
                        if ctx["duration_s"]:
                            info["duration_s"] = ctx["duration_s"]
            elif btype == "hdlr" and track_ctx is not None and len(payload) >= 12:
                track_ctx["handler"] = payload[8:12].decode("latin1")
            elif btype == "tkhd" and track_ctx is not None:
                version = payload[0]
                if version == 0 and len(payload) >= 84:
                    w, h = struct.unpack_from(">II", payload, 76)
                    track_ctx["w"] = w // 65536
                    track_ctx["h"] = h // 65536
                elif version == 1 and len(payload) >= 96:
                    w, h = struct.unpack_from(">II", payload, 88)
                    track_ctx["w"] = w // 65536
                    track_ctx["h"] = h // 65536
            elif btype == "mdhd" and track_ctx is not None and len(payload) >= 20:
                version = payload[0]
                if version == 0 and len(payload) >= 20:
                    timescale, duration = struct.unpack_from(">II", payload, 12)
                    if timescale > 0:
                        track_ctx["duration_s"] = duration / float(timescale)
                elif version == 1 and len(payload) >= 32:
                    timescale, duration = struct.unpack_from(">IQ", payload, 20)
                    if timescale > 0:
                        track_ctx["duration_s"] = duration / float(timescale)
            elif btype == "stts" and track_ctx is not None and len(payload) >= 8:
                entry_count = struct.unpack_from(">I", payload, 4)[0]
                total_samples = 0
                offset = 8
                for _ in range(entry_count):
                    if offset + 8 > len(payload):
                        break
                    sample_count, _sample_delta = struct.unpack_from(">II", payload, offset)
                    total_samples += sample_count
                    offset += 8
                track_ctx["frames"] = total_samples
            elif btype in containers:
                walk(pstart, pend, track_ctx)

    walk(0, len(data))
    dur = info.get("duration_s")
    frames = int(info.get("frames") or 0)
    if isinstance(dur, float) and dur > 0 and frames > 0:
        info["effective_fps"] = frames / dur
    return info


def make_sbs_image(
    ref_img: Image.Image,
    dios_img: Image.Image,
    title: str,
    stats_line: str,
    tile_size: Tuple[int, int] = (540, 1170),
) -> Image.Image:
    tw, th = tile_size
    pad = 16
    header_h = 68
    canvas_w = tw * 2 + pad * 3
    canvas_h = th + header_h + pad * 2
    canvas = Image.new("RGB", (canvas_w, canvas_h), (18, 18, 22))
    draw = ImageDraw.Draw(canvas)
    title_font = load_font(24)
    sub_font = load_font(16)

    draw.text((pad, 10), f"{title}   |   REF (Pixel 17) vs DIOS", fill=(240, 240, 245), font=title_font)
    draw.text((pad, 40), stats_line, fill=(178, 188, 206), font=sub_font)

    ref_resized = ref_img.convert("RGB").resize(tile_size, Image.Resampling.LANCZOS)
    dios_resized = dios_img.convert("RGB").resize(tile_size, Image.Resampling.LANCZOS)
    canvas.paste(ref_resized, (pad, header_h))
    canvas.paste(dios_resized, (pad * 2 + tw, header_h))

    draw.rectangle([pad, header_h, pad + tw - 1, header_h + th - 1], outline=(72, 78, 92), width=1)
    draw.rectangle([pad * 2 + tw, header_h, pad * 2 + tw * 2 - 1, header_h + th - 1], outline=(72, 130, 220), width=1)
    return canvas


def make_contact_sheet(sbs_images: List[Image.Image], out_path: Path) -> None:
    if not sbs_images:
        return
    # 2x2 grid of side-by-side panels
    pw, ph = sbs_images[0].size
    scale = 0.65
    sw, sh = int(pw * scale), int(ph * scale)
    pad = 14
    sheet = Image.new("RGB", (sw * 2 + pad * 3, sh * 2 + pad * 3), (10, 10, 14))
    for i, img in enumerate(sbs_images[:4]):
        r, c = divmod(i, 2)
        resized = img.resize((sw, sh), Image.Resampling.LANCZOS)
        sheet.paste(resized, (pad + c * (sw + pad), pad + r * (sh + pad)))
    sheet.save(out_path, "PNG")


def main() -> int:
    home = Path.home()
    parser = argparse.ArgumentParser(description="DIOS vs Pixel 17 visual side-by-side diff runner")
    parser.add_argument("--ref-dir", type=Path, default=home / "DIOS/refs/pixel17-dump/screenshots")
    parser.add_argument("--render-dir", type=Path, default=Path("/tmp/dios-p5-qhd"))
    parser.add_argument("--out-dir", type=Path, default=Path("/tmp/dios-p6-diff"))
    parser.add_argument("--motion-mp4", type=Path, default=home / "DIOS/refs/pixel17-dump/recordings/motion_reference.mp4")
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)

    rows: List[str] = [
        "| # | Pair | Size (Ref / DIOS) | L_ref | L_dios | ΔL | Polarity | Corr (90×195) | Status |",
        "|---:|---|---|---:|---:|---:|---|---:|---|",
    ]
    sbs_cache: List[Image.Image] = []
    failed = False

    for idx, ref_stem, render_stem, label in PAIRS:
        ref_path = args.ref_dir / f"{ref_stem}.png"
        render_path = args.render_dir / f"{render_stem}.png"

        if not ref_path.is_file() or not render_path.is_file():
            missing = []
            if not ref_path.is_file():
                missing.append(f"ref:{ref_path.name}")
            if not render_path.is_file():
                missing.append(f"dios:{render_path.name}")
            rows.append(f"| {idx} | {label} (`{ref_stem}` ↔ `{render_stem}`) | — | — | — | — | — | — | FAIL (missing {','.join(missing)}) |")
            failed = True
            continue

        with Image.open(ref_path) as ref_im_raw, Image.open(render_path) as dios_im_raw:
            ref_im = ref_im_raw.convert("RGBA")
            dios_im = dios_im_raw.convert("RGBA")

        ref_size = ref_im.size
        dios_size = dios_im.size
        size_ok = ref_size == EXPECTED_SIZE and dios_size == EXPECTED_SIZE

        l_ref = mean_luma(ref_im)
        l_dios = mean_luma(dios_im)
        std_ref = luma_std(ref_im, l_ref)
        std_dios = luma_std(dios_im, l_dios)
        non_blank = std_ref > 1.0 and std_dios > 1.0

        delta_l = l_dios - l_ref
        pol_ref = polarity(l_ref)
        pol_dios = polarity(l_dios)
        pol_ok = pol_ref == pol_dios
        corr = normalized_corr(ref_im, dios_im)

        status = "PASS"
        reasons: List[str] = []
        if not size_ok:
            reasons.append("size")
        if not non_blank:
            reasons.append("blank")
        if not pol_ok:
            reasons.append("polarity")
        if reasons:
            status = f"FAIL ({','.join(reasons)})"
            failed = True

        stats = (
            f"L_ref={l_ref:.1f} ({pol_ref})  L_dios={l_dios:.1f} ({pol_dios})  "
            f"ΔL={delta_l:+.1f}  corr={corr:.3f}  size={dios_size[0]}x{dios_size[1]}"
        )
        sbs = make_sbs_image(ref_im, dios_im, f"{idx} {label}", stats)
        sbs.save(args.out_dir / f"{idx}_sbs.png", "PNG")
        sbs_cache.append(sbs)

        rows.append(
            f"| {idx} | {label} (`{ref_stem}` ↔ `{render_stem}`) "
            f"| {ref_size[0]}×{ref_size[1]} / {dios_size[0]}×{dios_size[1]} "
            f"| {l_ref:.1f} | {l_dios:.1f} | {delta_l:+.1f} "
            f"| {pol_ref}/{pol_dios} | {corr:.3f} | {status} |"
        )

    sheet_specs = [
        (0, 4, args.out_dir / "sheet_01_04.png"),
        (4, 8, args.out_dir / "sheet_05_08.png"),
        (8, 12, args.out_dir / "sheet_09_12.png"),
    ]
    for start, end, sheet_path in sheet_specs:
        if len(sbs_cache) >= end:
            make_contact_sheet(sbs_cache[start:end], sheet_path)

    print("\n".join(rows))

    mp4_info = parse_mp4_info(args.motion_mp4)
    if mp4_info is not None:
        dur = mp4_info.get("duration_s")
        frames = mp4_info.get("frames")
        fps = mp4_info.get("effective_fps")
        w, h = mp4_info.get("width"), mp4_info.get("height")
        dur_str = f"{dur:.2f}s" if isinstance(dur, float) else "n/a"
        fps_str = f"{fps:.2f}" if isinstance(fps, float) else "n/a"
        print(f"\nMotion reference ({args.motion_mp4.name}): {w}×{h}, duration={dur_str}, frames={frames}, effective_fps={fps_str}")
    else:
        print(f"\nMotion reference: missing ({args.motion_mp4})")

    print(f"Outputs saved to: {args.out_dir}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
