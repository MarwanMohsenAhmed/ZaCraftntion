//! Articulated multi-box mob models with procedural animation (walk limb swing,
//! wing flap, head look yaw/pitch, baby proportions, and hurt-flash tint).

use crate::mobs::{MobArchetype, MobKind};

/// World-space axis-aligned colored box representing one articulated limb/part.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ModelBox {
    /// Minimum world corner `(x, y, z)`.
    pub min: [f32; 3],
    /// Maximum world corner `(x, y, z)`.
    pub max: [f32; 3],
    /// Linear RGBA color.
    pub color: [f32; 4],
}

fn push_part(
    out: &mut Vec<ModelBox>,
    origin: [f32; 3],
    offset: [f32; 3],
    half_extents: [f32; 3],
    color: [f32; 4],
) {
    let cx = origin[0] + offset[0];
    let cy = origin[1] + offset[1];
    let cz = origin[2] + offset[2];
    out.push(ModelBox {
        min: [
            cx - half_extents[0],
            cy - half_extents[1],
            cz - half_extents[2],
        ],
        max: [
            cx + half_extents[0],
            cy + half_extents[1],
            cz + half_extents[2],
        ],
        color,
    });
}

fn rot_xz(lx: f32, lz: f32, yaw: f32) -> (f32, f32) {
    let (s, c) = yaw.sin_cos();
    (lx * c + lz * s, -lx * s + lz * c)
}

/// Builds articulated animated box parts for `kind` at `feet` with procedural
/// `walk_phase` limb swing and `head_yaw` / `head_pitch` look offsets.
#[must_use]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn build_mob_model_boxes(
    kind: MobKind,
    feet: [f32; 3],
    body_yaw: f32,
    head_yaw: f32,
    head_pitch: f32,
    walk_phase: f32,
    is_baby: bool,
    hurt_flash: bool,
) -> Vec<ModelBox> {
    let def = kind.def();
    let scale = if is_baby { 0.5_f32 } else { 1.0_f32 };
    let head_scale = if is_baby { 0.75_f32 } else { 1.0_f32 };
    let w = (def.width as f32) * scale;
    let h = (def.height as f32) * scale;
    let half_w = (w * 0.5).max(0.12);

    let primary = if hurt_flash {
        [1.0, 0.25, 0.25, 1.0]
    } else {
        def.primary_color
    };
    let secondary = if hurt_flash {
        [1.0, 0.35, 0.35, 1.0]
    } else {
        def.secondary_color
    };
    let limb_color = [
        (primary[0] * 0.82).min(1.0),
        (primary[1] * 0.82).min(1.0),
        (primary[2] * 0.82).min(1.0),
        primary[3],
    ];

    let swing = walk_phase.sin() * (h * 0.14).min(0.28);
    let look_yaw = body_yaw + head_yaw;
    let (lx, lz) = rot_xz(0.0, -half_w * 0.55, look_yaw);
    let pitch_y = -head_pitch.sin() * (h * 0.06);

    let mut boxes = Vec::with_capacity(8);

    match def.archetype {
        MobArchetype::Quadruped | MobArchetype::Equine => {
            let leg_h = h * 0.42;
            let body_h = h * 0.42;
            let body_y = leg_h + body_h * 0.5;
            push_part(
                &mut boxes,
                feet,
                [0.0, body_y, 0.0],
                [half_w * 0.85, body_h * 0.5, half_w * 1.05],
                primary,
            );
            let head_r = half_w * 0.55 * head_scale;
            let (hx, hz) = rot_xz(0.0, -half_w * 1.15, look_yaw);
            push_part(
                &mut boxes,
                feet,
                [hx, leg_h + body_h * 0.85 + pitch_y, hz],
                [head_r, head_r, head_r],
                secondary,
            );
            let leg_r = (half_w * 0.24).max(0.06);
            for (ox, oz, s) in [
                (-half_w * 0.5, -half_w * 0.65, swing),
                (half_w * 0.5, -half_w * 0.65, -swing),
                (-half_w * 0.5, half_w * 0.65, -swing),
                (half_w * 0.5, half_w * 0.65, swing),
            ] {
                let (rx, rz) = rot_xz(ox, oz + s, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, leg_h * 0.5, rz],
                    [leg_r, leg_h * 0.5, leg_r],
                    limb_color,
                );
            }
        }
        MobArchetype::Humanoid
        | MobArchetype::Villager
        | MobArchetype::Enderman
        | MobArchetype::Golem
        | MobArchetype::Warden => {
            let leg_h = h * 0.38;
            let torso_h = h * 0.36;
            let head_h = h * 0.26 * head_scale;
            let arm_r = (half_w * 0.28).max(0.08);
            push_part(
                &mut boxes,
                feet,
                [0.0, leg_h + torso_h * 0.5, 0.0],
                [half_w * 0.72, torso_h * 0.5, half_w * 0.45],
                primary,
            );
            push_part(
                &mut boxes,
                feet,
                [
                    lx * 0.35,
                    leg_h + torso_h + head_h * 0.5 + pitch_y,
                    lz * 0.35,
                ],
                [head_h * 0.48, head_h * 0.5, head_h * 0.48],
                secondary,
            );
            for (side, s) in [(-1.0_f32, swing), (1.0_f32, -swing)] {
                let (rx, rz) = rot_xz(side * half_w * 0.36, s, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, leg_h * 0.5, rz],
                    [arm_r, leg_h * 0.5, arm_r],
                    limb_color,
                );
            }
            for (side, s) in [(-1.0_f32, -swing), (1.0_f32, swing)] {
                let (rx, rz) = rot_xz(side * (half_w * 0.72 + arm_r), s * 0.8, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, leg_h + torso_h * 0.52, rz],
                    [arm_r, torso_h * 0.48, arm_r],
                    limb_color,
                );
            }
        }
        MobArchetype::Creeper => {
            let leg_h = h * 0.26;
            let torso_h = h * 0.46;
            let head_h = h * 0.28 * head_scale;
            push_part(
                &mut boxes,
                feet,
                [0.0, leg_h + torso_h * 0.5, 0.0],
                [half_w * 0.65, torso_h * 0.5, half_w * 0.45],
                primary,
            );
            push_part(
                &mut boxes,
                feet,
                [lx * 0.3, leg_h + torso_h + head_h * 0.5 + pitch_y, lz * 0.3],
                [head_h * 0.5, head_h * 0.5, head_h * 0.5],
                secondary,
            );
            let leg_r = (half_w * 0.28).max(0.08);
            for (ox, oz, s) in [
                (-half_w * 0.35, -half_w * 0.4, swing),
                (half_w * 0.35, -half_w * 0.4, -swing),
                (-half_w * 0.35, half_w * 0.4, -swing),
                (half_w * 0.35, half_w * 0.4, swing),
            ] {
                let (rx, rz) = rot_xz(ox, oz + s, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, leg_h * 0.5, rz],
                    [leg_r, leg_h * 0.5, leg_r],
                    limb_color,
                );
            }
        }
        MobArchetype::Spider => {
            let body_y = h * 0.5;
            push_part(
                &mut boxes,
                feet,
                [0.0, body_y, 0.0],
                [half_w * 0.55, h * 0.35, half_w * 0.65],
                primary,
            );
            let (hx, hz) = rot_xz(0.0, -half_w * 0.72, look_yaw);
            push_part(
                &mut boxes,
                feet,
                [hx, body_y + pitch_y, hz],
                [half_w * 0.32, h * 0.3, half_w * 0.32],
                secondary,
            );
            for (side, s) in [(-1.0_f32, swing), (1.0_f32, -swing)] {
                let (rx, rz) = rot_xz(side * half_w * 0.85, s * 0.6, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, h * 0.25, rz],
                    [half_w * 0.35, h * 0.22, half_w * 0.55],
                    limb_color,
                );
            }
        }
        MobArchetype::Winged | MobArchetype::Bee | MobArchetype::Dragon => {
            let flap = walk_phase.sin() * (h * 0.22).min(0.45);
            let body_y = h * 0.55;
            push_part(
                &mut boxes,
                feet,
                [0.0, body_y, 0.0],
                [half_w * 0.55, h * 0.28, half_w * 0.75],
                primary,
            );
            let (hx, hz) = rot_xz(0.0, -half_w * 0.85, look_yaw);
            push_part(
                &mut boxes,
                feet,
                [hx, body_y + h * 0.1 + pitch_y, hz],
                [
                    half_w * 0.35 * head_scale,
                    h * 0.22 * head_scale,
                    half_w * 0.35 * head_scale,
                ],
                secondary,
            );
            for side in [-1.0_f32, 1.0_f32] {
                let (wx, wz) = rot_xz(side * half_w * 0.95, 0.0, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [wx, body_y + flap, wz],
                    [half_w * 0.55, (h * 0.08).max(0.04), half_w * 0.45],
                    limb_color,
                );
            }
        }
        MobArchetype::Wither => {
            push_part(
                &mut boxes,
                feet,
                [0.0, h * 0.45, 0.0],
                [half_w * 0.45, h * 0.35, half_w * 0.35],
                primary,
            );
            for ox in [-half_w * 0.9, 0.0, half_w * 0.9] {
                let (hx, hz) = rot_xz(ox, -half_w * 0.2, look_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [hx, h * 0.82 + pitch_y, hz],
                    [half_w * 0.42, h * 0.14, half_w * 0.42],
                    secondary,
                );
            }
        }
        MobArchetype::Ghast | MobArchetype::Squid => {
            let cube_h = h * 0.65;
            push_part(
                &mut boxes,
                feet,
                [0.0, h - cube_h * 0.5, 0.0],
                [half_w, cube_h * 0.5, half_w],
                primary,
            );
            let tent_h = h * 0.35;
            for (ox, oz, s) in [
                (-half_w * 0.45, -half_w * 0.45, swing),
                (half_w * 0.45, -half_w * 0.45, -swing),
                (-half_w * 0.45, half_w * 0.45, -swing),
                (half_w * 0.45, half_w * 0.45, swing),
            ] {
                let (rx, rz) = rot_xz(ox, oz + s, body_yaw);
                push_part(
                    &mut boxes,
                    feet,
                    [rx, tent_h * 0.5, rz],
                    [half_w * 0.14, tent_h * 0.5, half_w * 0.14],
                    secondary,
                );
            }
        }
        MobArchetype::Slime | MobArchetype::Shulker => {
            push_part(
                &mut boxes,
                feet,
                [0.0, h * 0.5, 0.0],
                [half_w, h * 0.5, half_w],
                primary,
            );
            push_part(
                &mut boxes,
                feet,
                [lx * 0.2, h * 0.5, lz * 0.2],
                [half_w * 0.62, h * 0.31, half_w * 0.62],
                secondary,
            );
        }
        MobArchetype::Aquatic | MobArchetype::Elemental => {
            push_part(
                &mut boxes,
                feet,
                [0.0, h * 0.5, 0.0],
                [half_w * 0.65, h * 0.45, half_w * 0.85],
                primary,
            );
            let (tx, tz) = rot_xz(swing * 0.7, half_w * 0.95, body_yaw);
            push_part(
                &mut boxes,
                feet,
                [tx, h * 0.5, tz],
                [half_w * 0.22, h * 0.35, half_w * 0.35],
                secondary,
            );
        }
    }

    boxes
}
