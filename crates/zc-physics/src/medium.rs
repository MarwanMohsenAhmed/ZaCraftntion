//! Fluid medium queries (`Air`, `Water`, `Lava`) for points and AABBs.

use zc_registry::{builtin, BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, World};

use crate::math::{floor_to_i32, Aabb, Vec3, CONTACT_EPS};

/// Fluid medium at a world point or dominant medium for an AABB.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Medium {
    /// No fluid; ordinary air (also unloaded space).
    #[default]
    Air,
    /// Water block overlap.
    Water,
    /// Lava block overlap (dominant over water).
    Lava,
}

/// Fluid overlap flags reported by [`query_aabb_medium`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MediumOverlap {
    /// `true` if the AABB strictly overlaps at least one water block.
    pub in_water: bool,
    /// `true` if the AABB strictly overlaps at least one lava block.
    pub in_lava: bool,
}

impl MediumOverlap {
    /// Returns `true` if overlapping either water or lava.
    #[inline]
    #[must_use]
    pub const fn is_in_fluid(self) -> bool {
        self.in_water || self.in_lava
    }

    /// Returns the dominant medium (`Lava` takes precedence over `Water`, then `Air`).
    #[inline]
    #[must_use]
    pub const fn dominant(self) -> Medium {
        if self.in_lava {
            Medium::Lava
        } else if self.in_water {
            Medium::Water
        } else {
            Medium::Air
        }
    }
}

/// Classifies a single `BlockStateId` into its fluid `Medium`.
#[inline]
fn classify_block_medium(id: BlockStateId, registry: &Registry) -> Medium {
    let Some(def) = registry.get(id) else {
        return Medium::Air;
    };
    if !matches!(def.render_layer, RenderLayer::Fluid) {
        return Medium::Air;
    }
    // Builtin fluid identity (source + flowing levels) is authoritative;
    // custom-registry fluids fall back to the key convention.
    match builtin::fluid_kind(id) {
        Some(builtin::FluidKind::Lava) => Medium::Lava,
        None if def.key == "zc:lava" => Medium::Lava,
        Some(builtin::FluidKind::Water) | None => Medium::Water,
    }
}

/// Surface height of a fluid cell in local `[0, 1]` block coordinates:
/// `14/16 * level/8` where `level = builtin::fluid_level(id).unwrap_or(8)`
/// (source level 8 = `14/16 = 0.875`).
#[inline]
fn fluid_surface_height(id: BlockStateId) -> f64 {
    let level = builtin::fluid_level(id).unwrap_or(8);
    (14.0 / 16.0) * (f64::from(level) / 8.0)
}

/// Queries the fluid medium at a single world-space `point`.
///
/// A point counts as inside fluid only when its fractional Y coordinate inside
/// the cell is strictly below the fluid's level surface height (`14/16 * level/8`).
/// Unloaded chunks, out-of-bounds `y`, and non-finite points return `Medium::Air`.
#[must_use]
pub fn query_point_medium(world: &World, registry: &Registry, point: Vec3) -> Medium {
    if !point.is_finite() {
        return Medium::Air;
    }
    let pos = point.block_pos();
    if !pos.is_in_bounds() || !world.contains_chunk(pos.chunk_pos()) {
        return Medium::Air;
    }
    let id = world.get_block(pos);
    let medium = classify_block_medium(id, registry);
    if medium == Medium::Air {
        return Medium::Air;
    }
    let local_y = point.y - f64::from(pos.y);
    if local_y < fluid_surface_height(id) {
        medium
    } else {
        Medium::Air
    }
}

/// Queries which fluids an `Aabb` strictly overlaps against each fluid cell's
/// level-scaled box `[cell_min, cell_min + (1, surface, 1)]` (inset by
/// [`CONTACT_EPS`] so standing flush on top of a fluid surface does not report
/// submersion).
///
/// Unloaded chunks and out-of-bounds `y` contribute no fluid overlap.
#[must_use]
pub fn query_aabb_medium(world: &World, registry: &Registry, aabb: Aabb) -> MediumOverlap {
    let mut overlap = MediumOverlap::default();
    if !aabb.is_finite()
        || aabb.min.x > aabb.max.x
        || aabb.min.y > aabb.max.y
        || aabb.min.z > aabb.max.z
    {
        return overlap;
    }
    let min_x = floor_to_i32(aabb.min.x + CONTACT_EPS);
    let max_x = floor_to_i32(aabb.max.x - CONTACT_EPS);
    let min_y = floor_to_i32(aabb.min.y + CONTACT_EPS);
    let max_y = floor_to_i32(aabb.max.y - CONTACT_EPS);
    let min_z = floor_to_i32(aabb.min.z + CONTACT_EPS);
    let max_z = floor_to_i32(aabb.max.z - CONTACT_EPS);

    if min_x > max_x || min_y > max_y || min_z > max_z {
        return overlap;
    }

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                let pos = BlockPos::new(x, y, z);
                if !pos.is_in_bounds() || !world.contains_chunk(pos.chunk_pos()) {
                    continue;
                }
                let id = world.get_block(pos);
                let medium = classify_block_medium(id, registry);
                if medium == Medium::Air {
                    continue;
                }
                let surface = fluid_surface_height(id);
                let fluid_box = Aabb::new(
                    Vec3::new(f64::from(x), f64::from(y), f64::from(z)),
                    Vec3::new(
                        f64::from(x) + 1.0,
                        f64::from(y) + surface,
                        f64::from(z) + 1.0,
                    ),
                );
                if !fluid_box.intersects_with_eps(aabb, CONTACT_EPS) {
                    continue;
                }
                match medium {
                    Medium::Air => {}
                    Medium::Water => overlap.in_water = true,
                    Medium::Lava => overlap.in_lava = true,
                }
                if overlap.in_water && overlap.in_lava {
                    return overlap;
                }
            }
        }
    }
    overlap
}
