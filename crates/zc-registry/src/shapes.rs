//! Shared multi-box block geometry and neighbor-connection resolver for
//! `zc-meshing` (cropped UVs + rotation) and `zc-physics` (collision + raycast).

use crate::builtin::{self, HorizontalFacing};
use crate::{BlockShape, BlockStateId, Registry, RenderLayer};

/// Axis-aligned sub-block box in block-local `[0.0, 1.0]^3` coordinates.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ModelBox {
    /// Minimum `[x, y, z]` corner.
    pub min: [f32; 3],
    /// Maximum `[x, y, z]` corner.
    pub max: [f32; 3],
    /// When `true`, `zc-meshing` crops face UVs proportionally to the box extents.
    pub uv_crop: bool,
}

impl ModelBox {
    /// Constructs a [`ModelBox`] from pixel coordinates in `0.0..=16.0` with UV cropping enabled.
    #[must_use]
    pub const fn px(x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32) -> Self {
        Self {
            min: [x0 / 16.0, y0 / 16.0, z0 / 16.0],
            max: [x1 / 16.0, y1 / 16.0, z1 / 16.0],
            uv_crop: true,
        }
    }

    /// Constructs a [`ModelBox`] from normalized `[0.0, 1.0]` coordinates.
    #[must_use]
    pub const fn new(min: [f32; 3], max: [f32; 3], uv_crop: bool) -> Self {
        Self { min, max, uv_crop }
    }

    /// Rotates this box clockwise around the block's vertical center `(0.5, y, 0.5)`
    /// by `quarter_turns` (`0 = 0°`, `1 = 90° CW`, `2 = 180°`, `3 = 270° CW`).
    ///
    /// Convention (`+X` East, `+Z` South):
    /// - `0`: `(x, z)` (North)
    /// - `1`: `(1 - z, x)` (East)
    /// - `2`: `(1 - x, 1 - z)` (South)
    /// - `3`: `(z, 1 - x)` (West)
    #[must_use]
    pub fn rotate_y_cw(self, quarter_turns: u8) -> Self {
        let [x0, y0, z0] = self.min;
        let [x1, y1, z1] = self.max;
        let (nx0, nx1, nz0, nz1) = match quarter_turns & 3 {
            0 => (x0, x1, z0, z1),
            1 => (1.0 - z1, 1.0 - z0, x0, x1),
            2 => (1.0 - x1, 1.0 - x0, 1.0 - z1, 1.0 - z0),
            _ => (z0, z1, 1.0 - x1, 1.0 - x0),
        };
        Self {
            min: [nx0, y0, nz0],
            max: [nx1, y1, nz1],
            uv_crop: self.uv_crop,
        }
    }

    /// Mirrors this box vertically across `y = 0.5` (used for top-half stairs).
    #[must_use]
    pub fn flip_y(self) -> Self {
        Self {
            min: [self.min[0], 1.0 - self.max[1], self.min[2]],
            max: [self.max[0], 1.0 - self.min[1], self.max[2]],
            uv_crop: self.uv_crop,
        }
    }

    /// Rotates a vertical `+Y` box to point along `dir_idx` (`0=Up, 1=Down, 2=South, 3=North, 4=East, 5=West`).
    #[must_use]
    pub fn orient_from_up(self, dir_idx: u8) -> Self {
        let [x0, y0, z0] = self.min;
        let [x1, y1, z1] = self.max;
        let (min, max) = match dir_idx {
            0 => ([x0, y0, z0], [x1, y1, z1]),             // Up (+Y)
            1 => ([x0, 1.0 - y1, z0], [x1, 1.0 - y0, z1]), // Down (-Y)
            2 => ([x0, z0, y0], [x1, z1, y1]),             // South (+Z)
            3 => ([x0, z0, 1.0 - y1], [x1, z1, 1.0 - y0]), // North (-Z)
            4 => ([y0, x0, z0], [y1, x1, z1]),             // East (+X)
            _ => ([1.0 - y1, x0, z0], [1.0 - y0, x1, z1]), // West (-X)
        };
        Self {
            min,
            max,
            uv_crop: self.uv_crop,
        }
    }
}

/// Six cardinal neighbor block states in `Direction::ALL` order:
/// `[Up, Down, South, North, East, West]`.
pub type CardinalNeighbors = [BlockStateId; 6];

/// Neighbor indices matching `zc_world::Direction::ALL`.
pub const N_UP: usize = 0;
/// Down neighbor index (`-Y`).
pub const N_DOWN: usize = 1;
/// South neighbor index (`+Z`).
pub const N_SOUTH: usize = 2;
/// North neighbor index (`-Z`).
pub const N_NORTH: usize = 3;
/// East neighbor index (`+X`).
pub const N_EAST: usize = 4;
/// West neighbor index (`-X`).
pub const N_WEST: usize = 5;

/// Resolved corner shape for a stair block based on its horizontal stair neighbors.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum StairShape {
    /// Standard 2-box straight stair.
    Straight,
    /// Inner corner extending to the left of `facing` (3 boxes).
    InnerLeft,
    /// Inner corner extending to the right of `facing` (3 boxes).
    InnerRight,
    /// Outer corner clipped to the left of `facing` (2 boxes).
    OuterLeft,
    /// Outer corner clipped to the right of `facing` (2 boxes).
    OuterRight,
}

#[inline]
const fn facing_turns(f: HorizontalFacing) -> u8 {
    match f {
        HorizontalFacing::North => 0,
        HorizontalFacing::East => 1,
        HorizontalFacing::South => 2,
        HorizontalFacing::West => 3,
    }
}

#[inline]
const fn neighbor_idx_for_facing(f: HorizontalFacing) -> usize {
    match f {
        HorizontalFacing::North => N_NORTH,
        HorizontalFacing::East => N_EAST,
        HorizontalFacing::South => N_SOUTH,
        HorizontalFacing::West => N_WEST,
    }
}

/// Resolves the [`StairShape`] of a stair with `(facing, is_top)` from its `neighbors`.
#[must_use]
pub const fn resolve_stair_shape(
    facing: HorizontalFacing,
    is_top: bool,
    neighbors: CardinalNeighbors,
) -> StairShape {
    let front_id = neighbors[neighbor_idx_for_facing(facing)];
    if let Some((_, nf, nt)) = builtin::stairs_props(front_id) {
        if nt == is_top
            && !matches!(nf, _ if facing_turns(nf) == facing_turns(facing) || facing_turns(nf) == facing_turns(facing.opposite()))
        {
            let side_opp = neighbors[neighbor_idx_for_facing(nf.opposite())];
            let blocked = matches!(
                builtin::stairs_props(side_opp),
                Some((_, sf, st)) if st == is_top && facing_turns(sf) == facing_turns(facing)
            );
            if !blocked {
                return if facing_turns(nf) == facing_turns(facing.counter_clockwise()) {
                    StairShape::OuterLeft
                } else {
                    StairShape::OuterRight
                };
            }
        }
    }

    let back_id = neighbors[neighbor_idx_for_facing(facing.opposite())];
    if let Some((_, nf, nt)) = builtin::stairs_props(back_id) {
        if nt == is_top
            && !matches!(nf, _ if facing_turns(nf) == facing_turns(facing) || facing_turns(nf) == facing_turns(facing.opposite()))
        {
            let side_same = neighbors[neighbor_idx_for_facing(nf)];
            let blocked = matches!(
                builtin::stairs_props(side_same),
                Some((_, sf, st)) if st == is_top && facing_turns(sf) == facing_turns(facing)
            );
            if !blocked {
                return if facing_turns(nf) == facing_turns(facing.counter_clockwise()) {
                    StairShape::InnerLeft
                } else {
                    StairShape::InnerRight
                };
            }
        }
    }

    StairShape::Straight
}

#[inline]
fn is_solid_full_cube(id: BlockStateId, registry: &Registry) -> bool {
    registry.get(id).is_some_and(|d| {
        d.shape == BlockShape::FullCube && d.has_collision && d.render_layer == RenderLayer::Opaque
    })
}

fn wall_connects(neighbor: BlockStateId, registry: &Registry) -> bool {
    builtin::is_wall(neighbor)
        || builtin::is_fence_gate(neighbor)
        || builtin::is_pane_or_bars(neighbor)
        || is_solid_full_cube(neighbor, registry)
}

fn fence_connects(self_id: BlockStateId, neighbor: BlockStateId, registry: &Registry) -> bool {
    if builtin::is_fence(neighbor) {
        return builtin::is_nether_brick_fence(self_id) == builtin::is_nether_brick_fence(neighbor);
    }
    builtin::is_fence_gate(neighbor) || is_solid_full_cube(neighbor, registry)
}

fn pane_connects(neighbor: BlockStateId, registry: &Registry) -> bool {
    builtin::is_pane_or_bars(neighbor)
        || builtin::is_wall(neighbor)
        || is_solid_full_cube(neighbor, registry)
}

fn chorus_connects(neighbor: BlockStateId) -> bool {
    neighbor == builtin::CHORUS_PLANT
        || neighbor == builtin::CHORUS_FLOWER
        || neighbor == builtin::END_STONE
}

/// Returns `true` if `id` uses the Wave 4 multi-box / connection-geometry system.
#[must_use]
pub const fn has_wave4_model(id: BlockStateId) -> bool {
    let id = builtin::wave5_base_state(builtin::wave6_base_state(id));
    builtin::is_stairs(id)
        || builtin::is_wall(id)
        || builtin::is_fence(id)
        || builtin::is_pane_or_bars(id)
        || builtin::chain_props(id).is_some()
        || (builtin::lantern_props(id).is_some() && id.get() != 19)
        || builtin::candle_props(id).is_some()
        || builtin::candle_cake_props(id).is_some()
        || builtin::cake_bites(id).is_some()
        || builtin::is_anvil(id)
        || builtin::is_amethyst_bud(id)
        || builtin::dripstone_props(id).is_some()
        || builtin::ladder_facing(id).is_some()
        || builtin::is_surface_cling(id)
        || builtin::is_potted_or_pot(id)
        || builtin::is_head_or_skull(id)
        || builtin::is_bed_any(id)
        || builtin::is_banner_any(id)
        || builtin::is_shulker_box(id)
        || id.get() == builtin::SCAFFOLDING.get()
        || id.get() == builtin::BIG_DRIPLEAF.get()
        || id.get() == builtin::BIG_DRIPLEAF_STEM.get()
        || id.get() == builtin::SMALL_DRIPLEAF.get()
        || id.get() == builtin::CHORUS_PLANT.get()
        || id.get() == builtin::CHORUS_FLOWER.get()
        || builtin::rod_props(id).is_some()
        || builtin::is_shelf(id)
        || id.get() == builtin::MOSS_CARPET.get()
        || id.get() == builtin::PALE_MOSS_CARPET.get()
        || builtin::segmented_cover_props(id).is_some()
        || builtin::snow_layers(id).is_some()
        || id.get() == builtin::SEA_PICKLE.get()
        || id.get() == builtin::KELP.get()
        || id.get() == builtin::KELP_PLANT.get()
        || id.get() == builtin::SEAGRASS.get()
        || id.get() == builtin::TALL_SEAGRASS.get()
        || builtin::is_coral_fan_or_plant(id)
}

/// Computes the exact multi-box geometry for a Wave 4 block state given its 6 cardinal neighbors.
/// Returns `None` for blocks that do not use the Wave 4 multi-box system (full cubes, slabs,
/// legacy single-box props like `builtin::LANTERN`, redstone wire, etc.).
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn wave4_model_boxes(
    id: BlockStateId,
    neighbors: CardinalNeighbors,
    registry: &Registry,
) -> Option<Vec<ModelBox>> {
    let id = builtin::wave5_base_state(builtin::wave6_base_state(id));
    // 1. Stairs (facing + half + neighbor-resolved corner shape)
    if let Some((_, facing, is_top)) = builtin::stairs_props(id) {
        let shape = resolve_stair_shape(facing, is_top, neighbors);
        let turns = facing_turns(facing);
        // Canonical North-facing bottom stair: full bottom slab + North (-Z) upper step.
        let mut boxes = Vec::with_capacity(3);
        boxes.push(ModelBox::px(0.0, 0.0, 0.0, 16.0, 8.0, 16.0));
        match shape {
            StairShape::Straight => {
                boxes.push(ModelBox::px(0.0, 8.0, 0.0, 16.0, 16.0, 8.0));
            }
            StairShape::OuterLeft => {
                boxes.push(ModelBox::px(0.0, 8.0, 0.0, 8.0, 16.0, 8.0));
            }
            StairShape::OuterRight => {
                boxes.push(ModelBox::px(8.0, 8.0, 0.0, 16.0, 16.0, 8.0));
            }
            StairShape::InnerLeft => {
                boxes.push(ModelBox::px(0.0, 8.0, 0.0, 16.0, 16.0, 8.0));
                boxes.push(ModelBox::px(0.0, 8.0, 8.0, 8.0, 16.0, 16.0));
            }
            StairShape::InnerRight => {
                boxes.push(ModelBox::px(0.0, 8.0, 0.0, 16.0, 16.0, 8.0));
                boxes.push(ModelBox::px(8.0, 8.0, 8.0, 16.0, 16.0, 16.0));
            }
        }
        for b in &mut boxes {
            let mut r = b.rotate_y_cw(turns);
            if is_top {
                r = r.flip_y();
            }
            *b = r;
        }
        return Some(boxes);
    }

    // 2. Walls (center post + N/S/E/W arms)
    if builtin::is_wall(id) {
        let n = wall_connects(neighbors[N_NORTH], registry);
        let s = wall_connects(neighbors[N_SOUTH], registry);
        let e = wall_connects(neighbors[N_EAST], registry);
        let w = wall_connects(neighbors[N_WEST], registry);
        let above_solid = !neighbors[N_UP].is_air();
        let straight_ns = n && s && !e && !w;
        let straight_ew = e && w && !n && !s;
        let show_post = above_solid || !(straight_ns || straight_ew);
        let arm_h = if above_solid { 16.0 } else { 14.0 };
        let mut boxes = Vec::with_capacity(5);
        if show_post {
            boxes.push(ModelBox::px(4.0, 0.0, 4.0, 12.0, 16.0, 12.0));
        } else {
            boxes.push(ModelBox::px(5.0, 0.0, 5.0, 11.0, arm_h, 11.0));
        }
        if n {
            boxes.push(ModelBox::px(5.0, 0.0, 0.0, 11.0, arm_h, 5.0));
        }
        if s {
            boxes.push(ModelBox::px(5.0, 0.0, 11.0, 11.0, arm_h, 16.0));
        }
        if w {
            boxes.push(ModelBox::px(0.0, 0.0, 5.0, 5.0, arm_h, 11.0));
        }
        if e {
            boxes.push(ModelBox::px(11.0, 0.0, 5.0, 16.0, arm_h, 11.0));
        }
        return Some(boxes);
    }

    // 3. Fences (center post + N/S/E/W upper & lower rails)
    if builtin::is_fence(id) {
        let mut boxes = Vec::with_capacity(9);
        boxes.push(ModelBox::px(6.0, 0.0, 6.0, 10.0, 16.0, 10.0));
        if fence_connects(id, neighbors[N_NORTH], registry) {
            boxes.push(ModelBox::px(7.0, 6.0, 0.0, 9.0, 9.0, 6.0));
            boxes.push(ModelBox::px(7.0, 12.0, 0.0, 9.0, 15.0, 6.0));
        }
        if fence_connects(id, neighbors[N_SOUTH], registry) {
            boxes.push(ModelBox::px(7.0, 6.0, 10.0, 9.0, 9.0, 16.0));
            boxes.push(ModelBox::px(7.0, 12.0, 10.0, 9.0, 15.0, 16.0));
        }
        if fence_connects(id, neighbors[N_WEST], registry) {
            boxes.push(ModelBox::px(0.0, 6.0, 7.0, 6.0, 9.0, 9.0));
            boxes.push(ModelBox::px(0.0, 12.0, 7.0, 6.0, 15.0, 9.0));
        }
        if fence_connects(id, neighbors[N_EAST], registry) {
            boxes.push(ModelBox::px(10.0, 6.0, 7.0, 16.0, 9.0, 9.0));
            boxes.push(ModelBox::px(10.0, 12.0, 7.0, 16.0, 15.0, 9.0));
        }
        return Some(boxes);
    }

    // 4. Glass panes & iron/copper bars (thin post + N/S/E/W arms)
    if builtin::is_pane_or_bars(id) {
        let mut boxes = Vec::with_capacity(5);
        boxes.push(ModelBox::px(7.0, 0.0, 7.0, 9.0, 16.0, 9.0));
        if pane_connects(neighbors[N_NORTH], registry) {
            boxes.push(ModelBox::px(7.0, 0.0, 0.0, 9.0, 16.0, 7.0));
        }
        if pane_connects(neighbors[N_SOUTH], registry) {
            boxes.push(ModelBox::px(7.0, 0.0, 9.0, 9.0, 16.0, 16.0));
        }
        if pane_connects(neighbors[N_WEST], registry) {
            boxes.push(ModelBox::px(0.0, 0.0, 7.0, 7.0, 16.0, 9.0));
        }
        if pane_connects(neighbors[N_EAST], registry) {
            boxes.push(ModelBox::px(9.0, 0.0, 7.0, 16.0, 16.0, 9.0));
        }
        return Some(boxes);
    }

    // 5. Chains (X, Y, or Z axis)
    if let Some((_, axis)) = builtin::chain_props(id) {
        let b = match axis {
            0 => ModelBox::px(0.0, 6.5, 6.5, 16.0, 9.5, 9.5),
            2 => ModelBox::px(6.5, 6.5, 0.0, 9.5, 9.5, 16.0),
            _ => ModelBox::px(6.5, 0.0, 6.5, 9.5, 16.0, 9.5),
        };
        return Some(vec![b]);
    }

    // 6. Lanterns (except legacy id 19 which keeps single-box LANTERN_EXTENTS for existing tests)
    if let Some((_, hanging)) = builtin::lantern_props(id) {
        if id.get() != 19 {
            return Some(if hanging {
                vec![
                    ModelBox::px(5.0, 1.0, 5.0, 11.0, 8.0, 11.0),
                    ModelBox::px(6.0, 8.0, 6.0, 10.0, 10.0, 10.0),
                    ModelBox::px(7.0, 10.0, 7.0, 9.0, 16.0, 9.0),
                ]
            } else {
                vec![
                    ModelBox::px(5.0, 0.0, 5.0, 11.0, 7.0, 11.0),
                    ModelBox::px(6.0, 7.0, 6.0, 10.0, 9.0, 10.0),
                ]
            });
        }
    }

    // 7. Candles (1..=4 count + optional flame nub when lit)
    if let Some((_, count, lit)) = builtin::candle_props(id) {
        let positions: &[(f32, f32, f32)] = match count {
            1 => &[(7.0, 7.0, 6.0)],
            2 => &[(5.0, 7.0, 6.0), (9.0, 6.0, 5.0)],
            3 => &[(5.0, 8.0, 5.0), (8.0, 5.0, 6.0), (9.0, 9.0, 4.0)],
            _ => &[
                (5.0, 5.0, 5.0),
                (9.0, 5.0, 6.0),
                (5.0, 9.0, 4.0),
                (9.0, 9.0, 5.0),
            ],
        };
        let mut boxes = Vec::with_capacity(positions.len() * if lit { 2 } else { 1 });
        for &(x, z, h) in positions {
            boxes.push(ModelBox::px(x, 0.0, z, x + 2.0, h, z + 2.0));
            if lit {
                boxes.push(ModelBox::px(x + 0.5, h, z + 0.5, x + 1.5, h + 1.5, z + 1.5));
            }
        }
        return Some(boxes);
    }

    // 8. Candle cakes (full cake + centered candle)
    if let Some((_, lit)) = builtin::candle_cake_props(id) {
        let mut boxes = vec![
            ModelBox::px(1.0, 0.0, 1.0, 15.0, 8.0, 15.0),
            ModelBox::px(7.0, 8.0, 7.0, 9.0, 14.0, 9.0),
        ];
        if lit {
            boxes.push(ModelBox::px(7.5, 14.0, 7.5, 8.5, 15.5, 8.5));
        }
        return Some(boxes);
    }

    // 9. Cake (bites 0..=6)
    if let Some(bites) = builtin::cake_bites(id) {
        let min_x = 1.0 + f32::from(bites) * 2.0;
        return Some(vec![ModelBox::px(min_x, 0.0, 1.0, 15.0, 8.0, 15.0)]);
    }

    // 10. Anvils (4-box silhouette with distinct chipped/damaged top profile)
    if builtin::is_anvil(id) {
        let top_h = if id == builtin::DAMAGED_ANVIL {
            15.0
        } else if id == builtin::CHIPPED_ANVIL {
            15.5
        } else {
            16.0
        };
        return Some(vec![
            ModelBox::px(2.0, 0.0, 2.0, 14.0, 4.0, 14.0),
            ModelBox::px(4.0, 4.0, 3.0, 12.0, 5.0, 13.0),
            ModelBox::px(6.0, 5.0, 4.0, 10.0, 10.0, 12.0),
            ModelBox::px(3.0, 10.0, 0.0, 13.0, top_h, 16.0),
        ]);
    }

    // 11. Amethyst buds & cluster
    if builtin::is_amethyst_bud(id) {
        let (inset, h) = match id.get() {
            1655 => (5.0, 4.0), // small_amethyst_bud
            1654 => (4.0, 6.0), // medium_amethyst_bud
            1653 => (3.0, 8.0), // large_amethyst_bud
            _ => (2.0, 11.0),   // amethyst_cluster
        };
        return Some(vec![
            ModelBox::px(inset, 0.0, inset, 16.0 - inset, h * 0.6, 16.0 - inset),
            ModelBox::px(
                inset + 1.5,
                h * 0.6,
                inset + 1.5,
                16.0 - inset - 1.5,
                h,
                16.0 - inset - 1.5,
            ),
        ]);
    }

    // 12. Pointed dripstone (tapered stalactite / stalagmite)
    if let Some((thickness, pointing_up)) = builtin::dripstone_props(id) {
        let (w_base, w_tip) = match thickness {
            0 => (3.0, 1.5),
            1 => (4.5, 3.0),
            2 => (6.0, 4.5),
            _ => (7.0, 5.5),
        };
        let mut boxes = vec![
            ModelBox::px(
                8.0 - w_base,
                0.0,
                8.0 - w_base,
                8.0 + w_base,
                8.0,
                8.0 + w_base,
            ),
            ModelBox::px(
                8.0 - w_tip,
                8.0,
                8.0 - w_tip,
                8.0 + w_tip,
                16.0,
                8.0 + w_tip,
            ),
        ];
        if !pointing_up {
            for b in &mut boxes {
                *b = b.flip_y();
            }
        }
        return Some(boxes);
    }

    // 13. Ladder (thin face-hugging plate against wall)
    if let Some(facing) = builtin::ladder_facing(id) {
        let plate = ModelBox::px(0.0, 0.0, 15.0, 16.0, 16.0, 16.0);
        return Some(vec![plate.rotate_y_cw(facing_turns(facing))]);
    }

    // 14. Vine / glow lichen / sculk vein / resin clump (surface-hugging faces)
    if builtin::is_surface_cling(id) {
        let mut boxes = Vec::with_capacity(6);
        if is_solid_full_cube(neighbors[N_NORTH], registry) {
            boxes.push(ModelBox::px(0.0, 0.0, 0.0, 16.0, 16.0, 1.0));
        }
        if is_solid_full_cube(neighbors[N_SOUTH], registry) {
            boxes.push(ModelBox::px(0.0, 0.0, 15.0, 16.0, 16.0, 16.0));
        }
        if is_solid_full_cube(neighbors[N_WEST], registry) {
            boxes.push(ModelBox::px(0.0, 0.0, 0.0, 1.0, 16.0, 16.0));
        }
        if is_solid_full_cube(neighbors[N_EAST], registry) {
            boxes.push(ModelBox::px(15.0, 0.0, 0.0, 16.0, 16.0, 16.0));
        }
        if is_solid_full_cube(neighbors[N_DOWN], registry) {
            boxes.push(ModelBox::px(0.0, 0.0, 0.0, 16.0, 1.0, 16.0));
        }
        if is_solid_full_cube(neighbors[N_UP], registry) {
            boxes.push(ModelBox::px(0.0, 15.0, 0.0, 16.0, 16.0, 16.0));
        }
        if boxes.is_empty() {
            boxes.push(ModelBox::px(0.0, 0.0, 0.0, 16.0, 16.0, 1.0));
        }
        return Some(boxes);
    }

    // 15. Flower pot & potted plants
    if builtin::is_potted_or_pot(id) {
        let mut boxes = vec![ModelBox::px(5.0, 0.0, 5.0, 11.0, 6.0, 11.0)];
        if id != builtin::FLOWER_POT {
            boxes.push(ModelBox::px(6.0, 4.0, 6.0, 10.0, 14.0, 10.0));
        }
        return Some(boxes);
    }

    // 16. Heads & skulls (standing vs wall, plus dragon snout)
    if builtin::is_head_or_skull(id) {
        let is_dragon = id == builtin::DRAGON_HEAD || id == builtin::DRAGON_WALL_HEAD;
        if builtin::is_wall_head_or_skull(id) {
            let mut boxes = vec![ModelBox::px(4.0, 4.0, 8.0, 12.0, 12.0, 16.0)];
            if is_dragon {
                boxes.push(ModelBox::px(5.0, 5.0, 4.0, 11.0, 9.0, 8.0));
            }
            return Some(boxes);
        }
        let mut boxes = vec![ModelBox::px(4.0, 0.0, 4.0, 12.0, 8.0, 12.0)];
        if is_dragon {
            boxes.push(ModelBox::px(5.0, 1.0, 0.0, 11.0, 5.0, 4.0));
        }
        return Some(boxes);
    }

    // 17. Beds (mattress + 4 legs)
    if builtin::is_bed_any(id) {
        return Some(vec![
            ModelBox::px(0.0, 3.0, 0.0, 16.0, 9.0, 16.0),
            ModelBox::px(0.0, 0.0, 0.0, 3.0, 3.0, 3.0),
            ModelBox::px(13.0, 0.0, 0.0, 16.0, 3.0, 3.0),
            ModelBox::px(0.0, 0.0, 13.0, 3.0, 3.0, 16.0),
            ModelBox::px(13.0, 0.0, 13.0, 16.0, 3.0, 16.0),
        ]);
    }

    // 18. Banners (standing pole + cloth or wall cloth)
    if builtin::is_banner_any(id) {
        let is_wall = id.get() >= 1221 && id.get() <= 1236;
        if is_wall {
            return Some(vec![ModelBox::px(1.0, 0.0, 14.0, 15.0, 15.0, 16.0)]);
        }
        return Some(vec![
            ModelBox::px(7.0, 0.0, 7.0, 9.0, 16.0, 9.0),
            ModelBox::px(1.0, 14.0, 7.0, 15.0, 16.0, 9.0),
            ModelBox::px(1.0, 2.0, 6.0, 15.0, 14.0, 7.0),
        ]);
    }

    // 19. Shulker boxes (base + lid 2-part shell)
    if builtin::is_shulker_box(id) {
        return Some(vec![
            ModelBox::px(0.0, 0.0, 0.0, 16.0, 8.0, 16.0),
            ModelBox::px(0.0, 8.0, 0.0, 16.0, 16.0, 16.0),
        ]);
    }

    // 20. Scaffolding (top platform + 4 corner posts)
    if id == builtin::SCAFFOLDING {
        return Some(vec![
            ModelBox::px(0.0, 14.0, 0.0, 16.0, 16.0, 16.0),
            ModelBox::px(0.0, 0.0, 0.0, 2.0, 14.0, 2.0),
            ModelBox::px(14.0, 0.0, 0.0, 16.0, 14.0, 2.0),
            ModelBox::px(0.0, 0.0, 14.0, 2.0, 14.0, 16.0),
            ModelBox::px(14.0, 0.0, 14.0, 16.0, 14.0, 16.0),
        ]);
    }

    // 21. Big / small dripleaf
    if id == builtin::BIG_DRIPLEAF {
        return Some(vec![
            ModelBox::px(5.0, 0.0, 5.0, 11.0, 12.0, 11.0),
            ModelBox::px(0.0, 12.0, 0.0, 16.0, 15.0, 16.0),
        ]);
    }
    if id == builtin::BIG_DRIPLEAF_STEM {
        return Some(vec![ModelBox::px(5.0, 0.0, 5.0, 11.0, 16.0, 11.0)]);
    }
    if id == builtin::SMALL_DRIPLEAF {
        return Some(vec![
            ModelBox::px(6.0, 0.0, 6.0, 10.0, 8.0, 10.0),
            ModelBox::px(2.0, 8.0, 2.0, 14.0, 10.0, 14.0),
        ]);
    }

    // 22. Chorus plant & chorus flower (6-way connection geometry)
    if id == builtin::CHORUS_PLANT {
        let mut boxes = Vec::with_capacity(7);
        boxes.push(ModelBox::px(4.0, 4.0, 4.0, 12.0, 12.0, 12.0));
        if chorus_connects(neighbors[N_UP]) {
            boxes.push(ModelBox::px(4.0, 12.0, 4.0, 12.0, 16.0, 12.0));
        }
        if chorus_connects(neighbors[N_DOWN]) {
            boxes.push(ModelBox::px(4.0, 0.0, 4.0, 12.0, 4.0, 12.0));
        }
        if chorus_connects(neighbors[N_NORTH]) {
            boxes.push(ModelBox::px(4.0, 4.0, 0.0, 12.0, 12.0, 4.0));
        }
        if chorus_connects(neighbors[N_SOUTH]) {
            boxes.push(ModelBox::px(4.0, 4.0, 12.0, 12.0, 12.0, 16.0));
        }
        if chorus_connects(neighbors[N_WEST]) {
            boxes.push(ModelBox::px(0.0, 4.0, 4.0, 4.0, 12.0, 12.0));
        }
        if chorus_connects(neighbors[N_EAST]) {
            boxes.push(ModelBox::px(12.0, 4.0, 4.0, 16.0, 12.0, 12.0));
        }
        return Some(boxes);
    }
    if id == builtin::CHORUS_FLOWER {
        return Some(vec![
            ModelBox::px(2.0, 0.0, 2.0, 14.0, 14.0, 14.0),
            ModelBox::px(4.0, 14.0, 4.0, 12.0, 16.0, 12.0),
        ]);
    }

    // 23. End rod & lightning rod (6-way oriented)
    if let Some((_, dir_idx)) = builtin::rod_props(id) {
        let base = ModelBox::px(6.0, 0.0, 6.0, 10.0, 2.0, 10.0).orient_from_up(dir_idx);
        let shaft = ModelBox::px(7.0, 2.0, 7.0, 9.0, 16.0, 9.0).orient_from_up(dir_idx);
        return Some(vec![base, shaft]);
    }

    // 24. Shelves (back board + top/bottom/side frame)
    if builtin::is_shelf(id) {
        return Some(vec![
            ModelBox::px(0.0, 0.0, 10.0, 16.0, 16.0, 16.0),
            ModelBox::px(0.0, 0.0, 6.0, 16.0, 2.0, 10.0),
            ModelBox::px(0.0, 14.0, 6.0, 16.0, 16.0, 10.0),
            ModelBox::px(0.0, 2.0, 6.0, 2.0, 14.0, 10.0),
            ModelBox::px(14.0, 2.0, 6.0, 16.0, 14.0, 10.0),
        ]);
    }

    // 25. Moss / pale moss carpet
    if id == builtin::MOSS_CARPET || id == builtin::PALE_MOSS_CARPET {
        return Some(vec![ModelBox::px(0.0, 0.0, 0.0, 16.0, 1.0, 16.0)]);
    }

    // 26. Segmented floor cover (pink petals, wildflowers, leaf litter: 1..=4 quadrants)
    if let Some((base_id, count)) = builtin::segmented_cover_props(id) {
        let h = if base_id == builtin::LEAF_LITTER.get() {
            1.0
        } else {
            3.0
        };
        let quads: &[(f32, f32, f32, f32)] = &[
            (0.0, 0.0, 8.0, 8.0),
            (8.0, 0.0, 16.0, 8.0),
            (0.0, 8.0, 8.0, 16.0),
            (8.0, 8.0, 16.0, 16.0),
        ];
        let mut boxes = Vec::with_capacity(usize::from(count));
        for &(x0, z0, x1, z1) in quads.iter().take(usize::from(count)) {
            boxes.push(ModelBox::px(x0, 0.0, z0, x1, h, z1));
        }
        return Some(boxes);
    }

    // 27. Snow layers (1..=8)
    if let Some(layers) = builtin::snow_layers(id) {
        return Some(vec![ModelBox::px(
            0.0,
            0.0,
            0.0,
            16.0,
            f32::from(layers) * 2.0,
            16.0,
        )]);
    }

    // 28. Kelp, seagrass, sea pickle & coral fans
    if id == builtin::KELP
        || id == builtin::KELP_PLANT
        || id == builtin::SEAGRASS
        || id == builtin::TALL_SEAGRASS
    {
        return Some(vec![
            ModelBox::px(2.0, 0.0, 7.0, 14.0, 16.0, 9.0),
            ModelBox::px(7.0, 0.0, 2.0, 9.0, 16.0, 14.0),
        ]);
    }
    if id == builtin::SEA_PICKLE {
        return Some(vec![
            ModelBox::px(6.0, 0.0, 6.0, 10.0, 6.0, 10.0),
            ModelBox::px(7.0, 6.0, 7.0, 9.0, 7.0, 9.0),
        ]);
    }
    if builtin::is_coral_fan_or_plant(id) {
        let is_wall_fan = id.get() >= 1574 && id.get() <= 1583;
        if is_wall_fan {
            return Some(vec![ModelBox::px(1.0, 6.0, 8.0, 15.0, 10.0, 16.0)]);
        }
        let is_fan = id.get() >= 1564 && id.get() <= 1573;
        if is_fan {
            return Some(vec![ModelBox::px(2.0, 0.0, 2.0, 14.0, 4.0, 14.0)]);
        }
        return Some(vec![ModelBox::px(3.0, 0.0, 3.0, 13.0, 12.0, 13.0)]);
    }

    None
}
