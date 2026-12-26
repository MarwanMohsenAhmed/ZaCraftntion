# Villager Entity Texture — Nano Banana (Flow) Prompt Pack

This workflow generates a clean, seamless **64×64 RGBA Villager UV texture** for ZaCraftntion using **one Nano Banana image per mob part** in Flow, with each part's **6-face (3×2) heat-map grid PNG** attached as the reference image.

## Global Rules (Attach Reference Image Every Time)

1. Generate **one image per part** (6 images total: `head`, `nose`, `body`, `robe`, `arms`, `leg`).
2. Upload the matching `villager_<part>_grid.png` from `docs/assets/entity-textures/villager/` as the **Reference Image** in Flow.
3. Keep the exact **3×2 six-face grid layout** and **aspect ratios** of the reference heat map:
   - **RED** (`top-left`) = `FRONT`
   - **BLUE** (`top-center`) = `BACK`
   - **GREEN** (`top-right`) = `LEFT`
   - **ORANGE** (`bottom-left`) = `RIGHT`
   - **YELLOW** (`bottom-center`) = `TOP`
   - **PURPLE** (`bottom-right`) = `BOTTOM`
4. Keep every face **flat orthographic unlit albedo** (no 3D perspective, no drop shadows, no specular highlights, no vignette), oriented **upright** matching the `^` arrow in each cell, and **replace the colored heat-map interiors completely** with crisp voxel/pixel-art texture (no text, arrows, or heat-map colors left inside the painted face rectangles).

---

## Part 1 — Head (`8×10×8 px`)
- **Reference image:** `villager_head_grid.png`
- **Save output as:** `generated/villager_head_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout, proportions, and face positions, paint a crisp voxel pixel-art Minecraft-style villager head texture in flat orthographic unlit albedo (no 3D perspective, no baked lighting, no text or arrows inside the painted rectangles). Keep the exact 3x2 grid alignment and dark frame outside each rectangle, replacing every colored box interior with matching seamless pixel art:
> - RED box (FRONT, 8x10 px): warm tanned villager face with thick brown unibrow across the upper brow, bright emerald-green pixel eyes with white sclera beneath the brow, subtle cheek shading, and calm closed mouth near the bottom edge (leave center nose area cleanly shaded for the separate 3D nose attachment).
> - BLUE box (BACK, 8x10 px): smooth bald back of the villager head in matching warm tan skin tones with subtle pixel grain and neck shadow at the bottom row.
> - GREEN box (LEFT, 8x10 px): left side profile of the villager head matching the front brow height and skin palette seamlessly at the vertical edges.
> - ORANGE box (RIGHT, 8x10 px): right side profile mirroring the left side seamlessly at the vertical edges.
> - YELLOW box (TOP, 8x8 px): bald crown of the villager head in warm tan skin with gentle pixel variation matching all four side top edges.
> - PURPLE box (BOTTOM, 8x8 px): underside of the chin and neck in slightly darker warm tan.

---

## Part 2 — Nose (`2×4×2 px`)
- **Reference image:** `villager_nose_grid.png`
- **Save output as:** `generated/villager_nose_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout and proportions, paint a crisp voxel pixel-art villager nose texture in flat orthographic unlit albedo (no 3D perspective, no text or arrows inside the rectangles), matching the warm tanned skin palette of the villager head:
> - RED box (FRONT, 2x4 px): vertical bridge and rounded tip of the villager nose with subtle warm highlight on the center pixels.
> - BLUE box (BACK, 2x4 px): shaded warm tan skin where the nose meets the face.
> - GREEN box (LEFT, 2x4 px): left side of the nose with soft nostril shading near the bottom.
> - ORANGE box (RIGHT, 2x4 px): right side of the nose mirroring the left side.
> - YELLOW box (TOP, 2x2 px): top bridge of the nose in warm tan.
> - PURPLE box (BOTTOM, 2x2 px): underside of the nose tip with subtle darker nostril pixels.

---

## Part 3 — Body (`8×12×6 px`)
- **Reference image:** `villager_body_grid.png`
- **Save output as:** `generated/villager_body_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout and proportions, paint a crisp voxel pixel-art villager tunic torso texture in flat orthographic unlit albedo (no 3D perspective, no text or arrows inside the rectangles):
> - RED box (FRONT, 8x12 px): rustic woven dark-brown wool tunic with a V-collar neckline showing a hint of beige undershirt at the top center, vertical stitched seams, and a thick dark leather waist belt with a muted brass buckle near the lower third.
> - BLUE box (BACK, 8x12 px): woven dark-brown wool tunic back with continuous leather belt strap across the lower third.
> - GREEN box (LEFT, 6x12 px): left torso side in woven dark-brown wool with belt strap wrapping seamlessly from front to back.
> - ORANGE box (RIGHT, 6x12 px): right torso side mirroring the left side seamlessly.
> - YELLOW box (TOP, 8x6 px): shoulders and collar neckline in dark-brown wool with beige collar trim at center.
> - PURPLE box (BOTTOM, 8x6 px): lower hem underside in deep brown wool.

---

## Part 4 — Robe Overlay (`8×20×6 px`)
- **Reference image:** `villager_robe_grid.png`
- **Save output as:** `generated/villager_robe_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout and proportions, paint a crisp voxel pixel-art full-length villager robe coat texture in flat orthographic unlit albedo (no 3D perspective, no text or arrows inside the rectangles):
> - RED box (FRONT, 8x20 px): long earthy chestnut-brown woven robe with an open collar lapel, subtle vertical cloth folds, waist sash, and a darker embroidered hem band along the bottom two pixel rows.
> - BLUE box (BACK, 8x20 px): full-length chestnut-brown woven robe back with soft vertical drapery shading and matching darker bottom hem band.
> - GREEN box (LEFT, 6x20 px): left robe side panel connecting front and back waist sash and bottom hem seamlessly.
> - ORANGE box (RIGHT, 6x20 px): right robe side panel mirroring the left side seamlessly.
> - YELLOW box (TOP, 8x6 px): top shoulder mantle in chestnut-brown woven fabric.
> - PURPLE box (BOTTOM, 8x6 px): dark brown inner hem underside.

---

## Part 5 — Arms (`4×8×4 px`)
- **Reference image:** `villager_arms_grid.png`
- **Save output as:** `generated/villager_arms_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout and proportions, paint a crisp voxel pixel-art folded villager sleeve/arm texture in flat orthographic unlit albedo (no 3D perspective, no text or arrows inside the rectangles):
> - RED box (FRONT, 4x8 px): chestnut-brown woven wool sleeve with folded cuff trim in darker brown near the wrist end.
> - BLUE box (BACK, 4x8 px): matching woven sleeve back with dark-brown cuff band.
> - GREEN box (LEFT, 4x8 px): outer sleeve side with subtle woven cloth texture and cuff band wrapping seamlessly.
> - ORANGE box (RIGHT, 4x8 px): inner sleeve side with slightly deeper cloth shading and matching cuff band.
> - YELLOW box (TOP, 4x4 px): upper shoulder cap in chestnut-brown woven wool.
> - PURPLE box (BOTTOM, 4x4 px): dark recessed sleeve opening with warm tan wrist hint at center.

---

## Part 6 — Leg (`4×12×4 px`)
- **Reference image:** `villager_leg_grid.png`
- **Save output as:** `generated/villager_leg_grid.png`

**Prompt:**
> Using the attached 3x2 six-face UV heat-map reference image strictly for layout and proportions, paint a crisp voxel pixel-art villager leg and boot texture in flat orthographic unlit albedo (no 3D perspective, no text or arrows inside the rectangles):
> - RED box (FRONT, 4x12 px): dark taupe/charcoal wool trousers for the upper 8 rows transitioning cleanly into rugged dark-brown leather boots with toe seam for the bottom 4 rows.
> - BLUE box (BACK, 4x12 px): matching dark wool trousers above and dark-brown leather boot heel below.
> - GREEN box (LEFT, 4x12 px): left leg profile with seamless trouser-to-boot transition at row 8.
> - ORANGE box (RIGHT, 4x12 px): right leg profile mirroring the left side seamlessly.
> - YELLOW box (TOP, 4x4 px): upper trouser hip cross-section in dark taupe wool.
> - PURPLE box (BOTTOM, 4x4 px): dark weathered leather boot sole.

---

## Assembling the Final 64×64 UV PNG

Place the 6 generated PNGs into a folder (e.g. `generated/`) named `villager_<part>_grid.png` (or `<part>.png`) and run:

```bash
python3 tools/entity-textures/assemble_uv.py \
  --layout docs/assets/entity-textures/villager/villager_uv_layout.json \
  --parts-dir generated/ \
  --out my-pack/entities/villager.png \
  --resample box \
  --inset-px 4
```

Then register the texture inside your resource pack's `pack.toml`:

```toml
[entities]
villager = "entities/villager.png"
```
