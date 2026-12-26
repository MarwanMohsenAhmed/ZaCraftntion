#!/usr/bin/env python3
"""Pillow UV assembler for ZaCraftntion entity textures.

Crops each of the 6 faces (`FRONT`, `BACK`, `LEFT`, `RIGHT`, `TOP`, `BOTTOM`)
from generated per-part 6-face grid PNGs (e.g. produced by Nano Banana in Flow
using the heat-map grid references) and blits them into a single Minecraft-layout
RGBA UV atlas PNG ready for `pack.toml` `[entities]`.

Usage:
  python3 tools/entity-textures/assemble_uv.py \\
    --layout docs/assets/entity-textures/villager/villager_uv_layout.json \\
    --parts-dir path/to/generated_part_grids \\
    --out entities/villager.png
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Dict, Optional, Tuple

from PIL import Image

RESAMPLE_MODES = {
    "nearest": Image.Resampling.NEAREST,
    "box": Image.Resampling.BOX,
    "lanczos": Image.Resampling.LANCZOS,
    "bilinear": Image.Resampling.BILINEAR,
}


def _resolve_part_image(
    part_name: str,
    default_filename: str,
    parts_dir: Optional[Path],
    explicit_parts: Dict[str, Path],
) -> Optional[Path]:
    if part_name in explicit_parts:
        return explicit_parts[part_name]
    if parts_dir is None:
        return None
    for candidate in (
        parts_dir / default_filename,
        parts_dir / f"{part_name}.png",
        parts_dir / f"{part_name}_grid.png",
    ):
        if candidate.is_file():
            return candidate
    return None


def _scale_rect(
    rect: Tuple[int, int, int, int],
    ref_size: Tuple[int, int],
    actual_size: Tuple[int, int],
    inset_px: int,
) -> Tuple[int, int, int, int]:
    """Scales a reference crop rectangle to match the generated sheet's actual resolution."""
    rx, ry, rw, rh = rect
    sx = actual_size[0] / ref_size[0]
    sy = actual_size[1] / ref_size[1]
    x0 = int(round(rx * sx)) + inset_px
    y0 = int(round(ry * sy)) + inset_px
    x1 = int(round((rx + rw) * sx)) - inset_px
    y1 = int(round((ry + rh) * sy)) - inset_px
    x0 = max(0, min(x0, actual_size[0] - 1))
    y0 = max(0, min(y0, actual_size[1] - 1))
    x1 = max(x0 + 1, min(x1, actual_size[0]))
    y1 = max(y0 + 1, min(y1, actual_size[1]))
    return (x0, y0, x1, y1)


def assemble_uv_sheet(
    layout_path: Path,
    out_path: Path,
    parts_dir: Optional[Path] = None,
    explicit_parts: Optional[Dict[str, Path]] = None,
    resample: str = "box",
    inset_px: int = 2,
    base_uv: Optional[Path] = None,
) -> Tuple[Image.Image, int]:
    """Assembles per-part 6-face grid sheets into one UV atlas PNG.

    Returns `(assembled_image, assembled_part_count)`.
    """
    layout = json.loads(layout_path.read_text(encoding="utf-8"))
    atlas_w, atlas_h = layout["atlas_size"]
    if base_uv is not None:
        canvas = Image.open(base_uv).convert("RGBA")
        if canvas.size != (atlas_w, atlas_h):
            raise ValueError(
                f"Base UV size {canvas.size} does not match layout atlas_size {(atlas_w, atlas_h)}"
            )
    else:
        canvas = Image.new("RGBA", (atlas_w, atlas_h), (0, 0, 0, 0))

    resample_filter = RESAMPLE_MODES[resample]
    explicit_map = explicit_parts or {}
    assembled_parts = 0

    for part_name, part_info in layout["parts"].items():
        img_path = _resolve_part_image(
            part_name,
            part_info["grid_image"],
            parts_dir,
            explicit_map,
        )
        if img_path is None:
            continue

        sheet = Image.open(img_path).convert("RGBA")
        ref_w, ref_h = part_info["grid_size"]
        uv_faces = part_info["uv_faces"]
        grid_faces = part_info["grid_faces"]

        for face_name, (uv_x, uv_y, uv_w, uv_h) in uv_faces.items():
            grid_rect = tuple(grid_faces[face_name])
            crop_box = _scale_rect(grid_rect, (ref_w, ref_h), sheet.size, inset_px=inset_px)
            cropped = sheet.crop(crop_box)
            resized = cropped.resize((uv_w, uv_h), resample=resample_filter)
            canvas.paste(resized, (uv_x, uv_y))

        assembled_parts += 1

    if assembled_parts == 0:
        raise FileNotFoundError(
            "No part grid PNGs were found. Pass --parts-dir or --part name=path."
        )

    out_path.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out_path)
    return canvas, assembled_parts


def main() -> None:
    parser = argparse.ArgumentParser(description="Assemble 6-face part grids into a ZaCraftntion UV PNG.")
    parser.add_argument("--layout", type=Path, required=True, help="Path to `<mob>_uv_layout.json`.")
    parser.add_argument("--parts-dir", type=Path, default=None, help="Directory with per-part 6-face grid PNGs.")
    parser.add_argument(
        "--part",
        action="append",
        default=[],
        help="Explicit part override `part_name=path/to/sheet.png` (repeatable).",
    )
    parser.add_argument("--out", type=Path, required=True, help="Output RGBA UV PNG path.")
    parser.add_argument(
        "--resample",
        choices=sorted(RESAMPLE_MODES),
        default="box",
        help="Pillow resampling filter when downscaling cropped faces to UV texels.",
    )
    parser.add_argument(
        "--inset-px",
        type=int,
        default=2,
        help="Pixels to trim inward from each grid face border to avoid frame bleed.",
    )
    parser.add_argument("--base-uv", type=Path, default=None, help="Optional existing UV PNG to patch in place.")
    args = parser.parse_args()

    explicit_parts: Dict[str, Path] = {}
    for entry in args.part:
        if "=" not in entry:
            raise SystemExit(f"Invalid --part '{entry}': expected name=path")
        name, raw_path = entry.split("=", 1)
        explicit_parts[name.strip()] = Path(raw_path.strip())

    img, count = assemble_uv_sheet(
        layout_path=args.layout,
        out_path=args.out,
        parts_dir=args.parts_dir,
        explicit_parts=explicit_parts,
        resample=args.resample,
        inset_px=args.inset_px,
        base_uv=args.base_uv,
    )
    print(f"Assembled {count} part(s) into {args.out} ({img.width}x{img.height} RGBA)")


if __name__ == "__main__":
    main()
