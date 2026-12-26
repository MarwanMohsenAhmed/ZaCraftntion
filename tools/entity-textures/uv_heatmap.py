#!/usr/bin/env python3
"""UV heat-map template generator for ZaCraftntion mob textures.

Generates:
  1. `<mob>_uv_heatmap.png`       - High-resolution annotated UV atlas heat map
                                    (every mob part face colored + labeled).
  2. `<mob>_uv_heatmap_raw.png`   - Native 1:1 pixel UV atlas with flat face colors.
  3. `<mob>_<part>_grid.png`      - One 6-face (3x2) grid heat-map reference PNG per
                                    part for Nano Banana in Flow.
  4. `<mob>_uv_layout.json`       - Machine-readable UV & grid layout consumed by
                                    `assemble_uv.py`.

Usage:
  python3 tools/entity-textures/uv_heatmap.py --mob villager --out-dir docs/assets/entity-textures/villager
"""

from __future__ import annotations

import argparse
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Dict, List, Tuple

from PIL import Image, ImageDraw, ImageFont

# Six standard faces per cuboid part in deterministic order.
FACE_ORDER: Tuple[str, ...] = ("FRONT", "BACK", "LEFT", "RIGHT", "TOP", "BOTTOM")

# High-contrast, distinct RGBA colors per face role so image-generation models
# (e.g. Nano Banana in Flow) can unambiguously separate every face.
FACE_COLORS: Dict[str, Tuple[int, int, int, int]] = {
    "FRONT": (220, 48, 48, 255),    # Red
    "BACK": (48, 108, 224, 255),    # Blue
    "LEFT": (46, 178, 86, 255),     # Green
    "RIGHT": (236, 140, 32, 255),   # Orange
    "TOP": (232, 212, 44, 255),     # Yellow
    "BOTTOM": (162, 62, 214, 255),  # Purple
}

FACE_COLOR_NAMES: Dict[str, str] = {
    "FRONT": "RED",
    "BACK": "BLUE",
    "LEFT": "GREEN",
    "RIGHT": "ORANGE",
    "TOP": "YELLOW",
    "BOTTOM": "PURPLE",
}

# 3x2 grid layout for per-part reference sheets (one image per part).
GRID_COLS = 3
GRID_ROWS = 2
GRID_CELL_W = 320
GRID_CELL_H = 320
GRID_PAD = 24
GRID_HEADER_H = 56
GRID_CELL_TITLE_H = 34
GRID_FRAME_BORDER = 4


@dataclass(frozen=True)
class PartBox:
    """One cuboid mob part using Minecraft-compatible box-net UV coordinates."""

    name: str
    u: int
    v: int
    w: int  # width (X)
    h: int  # height (Y)
    d: int  # depth (Z)
    description: str

    def face_rects(self) -> Dict[str, Tuple[int, int, int, int]]:
        """Returns `{face: (x, y, width, height)}` in native UV atlas pixels."""
        u, v, w, h, d = self.u, self.v, self.w, self.h, self.d
        return {
            "TOP": (u + d, v, w, d),
            "BOTTOM": (u + d + w, v, w, d),
            "RIGHT": (u, v + d, d, h),
            "FRONT": (u + d, v + d, w, h),
            "LEFT": (u + d + w, v + d, d, h),
            "BACK": (u + d + w + d, v + d, w, h),
        }


@dataclass(frozen=True)
class MobUvSpec:
    """Complete UV atlas specification for one mob."""

    mob_key: str
    atlas_w: int
    atlas_h: int
    parts: Tuple[PartBox, ...]


# Built-in mob UV layouts (standard Minecraft Java 64x64 / 64x32 box nets).
MOB_UV_SPECS: Dict[str, MobUvSpec] = {
    "villager": MobUvSpec(
        mob_key="villager",
        atlas_w=64,
        atlas_h=64,
        parts=(
            PartBox(
                name="head",
                u=0,
                v=0,
                w=8,
                h=10,
                d=8,
                description="Tall villager head with furrowed brow, green eyes, and bald crown",
            ),
            PartBox(
                name="nose",
                u=24,
                v=0,
                w=2,
                h=4,
                d=2,
                description="Iconic protruding villager nose matching warm skin tone",
            ),
            PartBox(
                name="body",
                u=16,
                v=20,
                w=8,
                h=12,
                d=6,
                description="Upper villager tunic and belted torso",
            ),
            PartBox(
                name="robe",
                u=0,
                v=38,
                w=8,
                h=20,
                d=6,
                description="Full-length woven brown villager robe overlay",
            ),
            PartBox(
                name="arms",
                u=44,
                v=22,
                w=4,
                h=8,
                d=4,
                description="Folded villager sleeves/arms with dark cuffs",
            ),
            PartBox(
                name="leg",
                u=0,
                v=22,
                w=4,
                h=12,
                d=4,
                description="Villager trouser leg and leather boot",
            ),
        ),
    ),
    "humanoid": MobUvSpec(
        mob_key="humanoid",
        atlas_w=64,
        atlas_h=64,
        parts=(
            PartBox("head", 0, 0, 8, 8, 8, "Humanoid head cube"),
            PartBox("body", 16, 16, 8, 12, 4, "Humanoid torso"),
            PartBox("right_arm", 40, 16, 4, 12, 4, "Humanoid right arm"),
            PartBox("left_arm", 32, 48, 4, 12, 4, "Humanoid left arm"),
            PartBox("right_leg", 0, 16, 4, 12, 4, "Humanoid right leg"),
            PartBox("left_leg", 16, 48, 4, 12, 4, "Humanoid left leg"),
        ),
    ),
    "quadruped": MobUvSpec(
        mob_key="quadruped",
        atlas_w=64,
        atlas_h=32,
        parts=(
            PartBox("head", 0, 0, 8, 8, 8, "Quadruped head"),
            PartBox("body", 28, 8, 10, 16, 8, "Quadruped torso"),
            PartBox("leg", 0, 16, 4, 12, 4, "Quadruped leg"),
        ),
    ),
    "creeper": MobUvSpec(
        mob_key="creeper",
        atlas_w=64,
        atlas_h=32,
        parts=(
            PartBox("head", 0, 0, 8, 8, 8, "Creeper head with dark face"),
            PartBox("body", 16, 16, 8, 12, 4, "Creeper tall mottled torso"),
            PartBox("leg", 0, 16, 4, 6, 4, "Creeper short foot"),
        ),
    ),
}


def _load_font(size: int) -> ImageFont.ImageFont:
    for candidate in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf",
    ):
        if Path(candidate).is_file():
            return ImageFont.truetype(candidate, size=size)
    return ImageFont.load_default()


def _darken(rgba: Tuple[int, int, int, int], factor: float = 0.62) -> Tuple[int, int, int, int]:
    return (
        int(rgba[0] * factor),
        int(rgba[1] * factor),
        int(rgba[2] * factor),
        rgba[3],
    )


def _draw_up_arrow(draw: ImageDraw.ImageDraw, cx: int, cy: int, size: int, color: Tuple[int, int, int, int]) -> None:
    """Draws a crisp upward orientation arrow so face orientation is unambiguous."""
    tip = (cx, cy - size)
    left = (cx - size // 2, cy)
    right = (cx + size // 2, cy)
    draw.polygon([tip, left, right], fill=color)
    stem_w = max(2, size // 5)
    draw.rectangle([cx - stem_w, cy, cx + stem_w, cy + size], fill=color)


def render_raw_uv_heatmap(spec: MobUvSpec) -> Image.Image:
    """Creates a native 1:1 UV atlas image filled with exact face heat-map colors."""
    img = Image.new("RGBA", (spec.atlas_w, spec.atlas_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    for part in spec.parts:
        for face, (fx, fy, fw, fh) in part.face_rects().items():
            draw.rectangle([fx, fy, fx + fw - 1, fy + fh - 1], fill=FACE_COLORS[face])
    return img


def render_annotated_uv_heatmap(spec: MobUvSpec, scale: int = 12) -> Image.Image:
    """Creates a high-res annotated UV atlas heat-map PNG with legend & labels."""
    header_h = 64
    legend_h = 56
    atlas_px_w = spec.atlas_w * scale
    atlas_px_h = spec.atlas_h * scale
    canvas_w = atlas_px_w
    canvas_h = header_h + atlas_px_h + legend_h

    img = Image.new("RGBA", (canvas_w, canvas_h), (24, 26, 32, 255))
    draw = ImageDraw.Draw(img)
    font_title = _load_font(20)
    font_small = _load_font(12)
    font_tiny = _load_font(10)

    # Header bar
    draw.rectangle([0, 0, canvas_w, header_h - 1], fill=(16, 18, 24, 255))
    draw.text(
        (16, 12),
        f"ZaCraftntion UV Heat Map: {spec.mob_key.upper()} ({spec.atlas_w}x{spec.atlas_h} px)",
        fill=(240, 244, 250, 255),
        font=font_title,
    )
    draw.text(
        (16, 38),
        "Each mob part face is color-coded and labeled with UV origin + pixel dimensions",
        fill=(170, 180, 196, 255),
        font=font_small,
    )

    # Subtle background checker for unused UV space
    for gy in range(spec.atlas_h):
        for gx in range(spec.atlas_w):
            bg = (34, 37, 45, 255) if (gx + gy) % 2 == 0 else (28, 31, 38, 255)
            x0 = gx * scale
            y0 = header_h + gy * scale
            draw.rectangle([x0, y0, x0 + scale - 1, y0 + scale - 1], fill=bg)

    # Draw every part's 6 faces
    for part in spec.parts:
        for face, (fx, fy, fw, fh) in part.face_rects().items():
            color = FACE_COLORS[face]
            border = _darken(color, 0.45)
            x0 = fx * scale
            y0 = header_h + fy * scale
            x1 = (fx + fw) * scale - 1
            y1 = header_h + (fy + fh) * scale - 1
            draw.rectangle([x0, y0, x1, y1], fill=color, outline=border, width=2)

            # Fine 1-texel grid lines inside each face
            grid_col = _darken(color, 0.80)
            for tx in range(1, fw):
                px = (fx + tx) * scale
                draw.line([(px, y0 + 2), (px, y1 - 2)], fill=grid_col, width=1)
            for ty in range(1, fh):
                py = header_h + (fy + ty) * scale
                draw.line([(x0 + 2, py), (x1 - 2, py)], fill=grid_col, width=1)

            # Centered label (part + face + size)
            cx = (x0 + x1) // 2
            cy = (y0 + y1) // 2
            label_lines = (
                [part.name.upper(), face[0] if fw <= 2 else face, f"{fw}x{fh}"]
                if fh * scale >= 44 and fw * scale >= 36
                else [f"{part.name[0].upper()}:{face[0]}"]
            )
            text_col = (18, 18, 22, 255) if face in ("TOP", "RIGHT", "LEFT") else (250, 250, 255, 255)
            line_h = 12
            start_y = cy - (len(label_lines) * line_h) // 2
            for idx, line in enumerate(label_lines):
                bbox = draw.textbbox((0, 0), line, font=font_tiny)
                tw = bbox[2] - bbox[0]
                draw.text((cx - tw // 2, start_y + idx * line_h), line, fill=text_col, font=font_tiny)

    # Bottom legend bar
    ly = header_h + atlas_px_h
    draw.rectangle([0, ly, canvas_w, canvas_h - 1], fill=(16, 18, 24, 255))
    slot_w = canvas_w // len(FACE_ORDER)
    for idx, face in enumerate(FACE_ORDER):
        sx = idx * slot_w + 8
        sy = ly + 18
        draw.rectangle([sx, sy, sx + 16, sy + 16], fill=FACE_COLORS[face], outline=(255, 255, 255, 255))
        draw.text(
            (sx + 20, sy + 2),
            f"{face} ({FACE_COLOR_NAMES[face]})",
            fill=(235, 240, 248, 255),
            font=font_tiny,
        )

    return img


def render_part_six_face_grid(spec: MobUvSpec, part: PartBox) -> Tuple[Image.Image, Dict[str, Tuple[int, int, int, int]]]:
    """Creates one 3x2 six-face grid heat-map reference image for a single mob part.

    Returns `(image, content_rects)` where `content_rects[face]` is `(x, y, w, h)`
    of the colored face region inside the grid image (used directly by `assemble_uv.py`).
    """
    canvas_w = GRID_PAD + GRID_COLS * (GRID_CELL_W + GRID_PAD)
    canvas_h = GRID_HEADER_H + GRID_PAD + GRID_ROWS * (GRID_CELL_H + GRID_PAD)
    img = Image.new("RGBA", (canvas_w, canvas_h), (24, 26, 32, 255))
    draw = ImageDraw.Draw(img)

    font_title = _load_font(22)
    font_cell = _load_font(16)
    font_sub = _load_font(13)

    # Top title bar
    draw.rectangle([0, 0, canvas_w, GRID_HEADER_H - 1], fill=(14, 16, 22, 255))
    draw.text(
        (GRID_PAD, 14),
        f"{spec.mob_key.upper()} — PART: {part.name.upper()} ({part.w}x{part.h}x{part.d} px) | 6-FACE GRID REFERENCE",
        fill=(242, 246, 252, 255),
        font=font_title,
    )

    face_rects = part.face_rects()
    content_rects: Dict[str, Tuple[int, int, int, int]] = {}

    inner_max_w = GRID_CELL_W - 24
    inner_max_h = GRID_CELL_H - GRID_CELL_TITLE_H - 20

    for idx, face in enumerate(FACE_ORDER):
        col = idx % GRID_COLS
        row = idx // GRID_COLS
        cell_x = GRID_PAD + col * (GRID_CELL_W + GRID_PAD)
        cell_y = GRID_HEADER_H + GRID_PAD + row * (GRID_CELL_H + GRID_PAD)

        # Cell card container
        draw.rectangle(
            [cell_x, cell_y, cell_x + GRID_CELL_W - 1, cell_y + GRID_CELL_H - 1],
            fill=(36, 40, 48, 255),
            outline=(90, 98, 114, 255),
            width=2,
        )

        _, _, fw, fh = face_rects[face]
        title_text = f"{face}  [{fw}x{fh}px]  ({FACE_COLOR_NAMES[face]})"
        draw.text((cell_x + 12, cell_y + 8), title_text, fill=(238, 242, 248, 255), font=font_cell)

        # Aspect-accurate colored face box centered inside the cell
        scale = min(inner_max_w / fw, inner_max_h / fh)
        box_w = max(8, int(round(fw * scale)))
        box_h = max(8, int(round(fh * scale)))
        bx = cell_x + (GRID_CELL_W - box_w) // 2
        by = cell_y + GRID_CELL_TITLE_H + (inner_max_h - box_h) // 2 + 4

        color = FACE_COLORS[face]
        border = _darken(color, 0.45)
        draw.rectangle(
            [bx - GRID_FRAME_BORDER, by - GRID_FRAME_BORDER, bx + box_w + GRID_FRAME_BORDER - 1, by + box_h + GRID_FRAME_BORDER - 1],
            fill=border,
        )
        draw.rectangle([bx, by, bx + box_w - 1, by + box_h - 1], fill=color)

        # Pixel grid overlay matching exact native texels (fw x fh)
        grid_col = _darken(color, 0.78)
        for tx in range(1, fw):
            px = bx + int(round(tx * box_w / fw))
            draw.line([(px, by), (px, by + box_h - 1)], fill=grid_col, width=1)
        for ty in range(1, fh):
            py = by + int(round(ty * box_h / fh))
            draw.line([(bx, py), (bx + box_w - 1, py)], fill=grid_col, width=1)

        # Orientation arrow & centered tag inside face
        text_col = (20, 20, 24, 255) if face in ("TOP", "RIGHT", "LEFT") else (250, 250, 255, 255)
        cx = bx + box_w // 2
        cy = by + box_h // 2
        arrow_sz = max(8, min(18, min(box_w, box_h) // 6))
        _draw_up_arrow(draw, cx, cy - arrow_sz, arrow_sz, text_col)
        tag = f"{part.name.upper()} {face}"
        tb = draw.textbbox((0, 0), tag, font=font_sub)
        tw = tb[2] - tb[0]
        if tw <= box_w - 8:
            draw.text((cx - tw // 2, cy + arrow_sz + 4), tag, fill=text_col, font=font_sub)

        content_rects[face] = (bx, by, box_w, box_h)

    return img, content_rects


def generate_mob_templates(mob_key: str, out_dir: Path, scale: int = 12) -> Path:
    """Generates full UV heat map, per-part 6-face grids, and layout JSON."""
    if mob_key not in MOB_UV_SPECS:
        available = ", ".join(sorted(MOB_UV_SPECS))
        raise ValueError(f"Unknown mob '{mob_key}'. Available: {available}")

    spec = MOB_UV_SPECS[mob_key]
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. Annotated high-res UV atlas heat map
    heatmap_path = out_dir / f"{mob_key}_uv_heatmap.png"
    render_annotated_uv_heatmap(spec, scale=scale).save(heatmap_path)

    # 2. Native 1:1 pixel UV heat map
    raw_path = out_dir / f"{mob_key}_uv_heatmap_raw.png"
    render_raw_uv_heatmap(spec).save(raw_path)

    # 3. Per-part 6-face grid PNGs + machine-readable layout JSON
    layout_parts: Dict[str, dict] = {}
    for part in spec.parts:
        grid_img, content_rects = render_part_six_face_grid(spec, part)
        grid_filename = f"{mob_key}_{part.name}_grid.png"
        grid_img.save(out_dir / grid_filename)
        layout_parts[part.name] = {
            "description": part.description,
            "box": {"u": part.u, "v": part.v, "w": part.w, "h": part.h, "d": part.d},
            "grid_image": grid_filename,
            "grid_size": [grid_img.width, grid_img.height],
            "uv_faces": {f: list(r) for f, r in part.face_rects().items()},
            "grid_faces": {f: list(r) for f, r in content_rects.items()},
        }

    layout = {
        "schema_version": 1,
        "mob_key": spec.mob_key,
        "atlas_size": [spec.atlas_w, spec.atlas_h],
        "face_order": list(FACE_ORDER),
        "face_colors": {f: list(FACE_COLORS[f]) for f in FACE_ORDER},
        "parts": layout_parts,
    }
    layout_path = out_dir / f"{mob_key}_uv_layout.json"
    layout_path.write_text(json.dumps(layout, indent=2) + "\n", encoding="utf-8")
    return layout_path


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate UV heat-map templates for ZaCraftntion mobs.")
    parser.add_argument("--mob", default="villager", choices=sorted(MOB_UV_SPECS), help="Mob UV spec to generate.")
    parser.add_argument("--out-dir", type=Path, required=True, help="Output directory for PNGs and layout JSON.")
    parser.add_argument("--scale", type=int, default=12, help="Pixel scale factor for annotated UV atlas PNG.")
    args = parser.parse_args()

    layout_path = generate_mob_templates(args.mob, args.out_dir, scale=args.scale)
    print(f"Generated UV heat-map templates and layout at {layout_path}")


if __name__ == "__main__":
    main()
