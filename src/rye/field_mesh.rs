//! Field geometry generation and rendering pipeline.

use crate::config::{RYE_LAYERS, STALKS_PER_LAYER};
use crate::environment::time_of_day::AtmosphereData;
use crate::environment::weather::WindState;
use crate::physics::touch_brush::TouchBrush;
use crate::physics::wind_grid::WindGrid;
use crate::rye::shader::RyeMaterial;
use crate::rye::stalk::RyeStalk;
use macroquad::prelude::*;

pub struct RyeField {
    pub stalks: Vec<RyeStalk>,
    pub material: RyeMaterial,
}

impl Default for RyeField {
    fn default() -> Self {
        Self::new()
    }
}

pub struct FieldRenderContext<'a> {
    pub wind: &'a WindState,
    pub brush: &'a TouchBrush,
    pub atmo: &'a AtmosphereData,
    pub time: f32,
    pub sw: f32,
    pub sh: f32,
    pub horizon_y: f32,
}

impl RyeField {
    pub fn new() -> Self {
        let mut stalks = Vec::with_capacity(RYE_LAYERS * STALKS_PER_LAYER);
        let mut seed: u32 = 987654321;
        let mut next_rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f32) / (u32::MAX as f32)
        };

        for layer in 0..RYE_LAYERS {
            let z_min = layer as f32 / RYE_LAYERS as f32;
            let z_max = (layer + 1) as f32 / RYE_LAYERS as f32;

            for i in 0..STALKS_PER_LAYER {
                let base_norm_x = (i as f32 + next_rand() * 0.9) / STALKS_PER_LAYER as f32;
                let z = z_min + next_rand() * (z_max - z_min);
                stalks.push(RyeStalk::new_random(
                    base_norm_x,
                    z,
                    next_rand(),
                    next_rand(),
                    next_rand(),
                ));
            }
        }

        // Sort back-to-front for proper depth layering
        stalks.sort_by(|a, b| a.z_depth.partial_cmp(&b.z_depth).unwrap());

        Self {
            stalks,
            material: RyeMaterial::new(),
        }
    }

    pub fn render(&self, ctx: &FieldRenderContext) {
        // 1. Draw distant dense field base mass (from horizon down to bottom)
        self.render_distant_field_mass(ctx.atmo, ctx.sw, ctx.sh, ctx.horizon_y);

        // 2. Set GPU Material uniforms
        self.material.apply_uniforms(
            ctx.time,
            ctx.atmo.stalk_tint,
            ctx.atmo.stalk_tip_tint,
            ctx.atmo.sun_moon_color,
            ctx.atmo.sun_moon_pos,
            ctx.atmo.light_intensity,
        );

        if let Some(ref mat) = self.material.material {
            gl_use_material(mat);
        }

        // 3. Render individual rye stalks and ears
        let field_height = ctx.sh - ctx.horizon_y;
        for stalk in &self.stalks {
            let base_x = stalk.norm_x * ctx.sw;
            // Map z_depth smoothly across the field from just below horizon to screen bottom
            let base_y = ctx.horizon_y
                + 8.0
                + (stalk.z_depth.powf(1.18)) * (field_height + 15.0)
                + stalk.y_offset;

            let deflection = WindGrid::compute_stalk_deflection(
                ctx.wind,
                ctx.brush,
                base_x,
                base_y,
                stalk.z_depth,
                stalk.height,
                stalk.phase_offset,
            );

            self.render_single_stalk(stalk, base_x, base_y, deflection, ctx.atmo);
        }

        if self.material.material.is_some() {
            gl_use_default_material();
        }
    }

    fn render_distant_field_mass(&self, atmo: &AtmosphereData, sw: f32, sh: f32, horizon_y: f32) {
        // Multi-stop ground gradient simulating depth perspective
        let ground_steps = 14;
        let ground_h = sh - horizon_y;
        let step_h = ground_h / ground_steps as f32;

        let base_col = atmo.stalk_tint;
        let deep_col = Color::new(base_col.r * 0.40, base_col.g * 0.40, base_col.b * 0.40, 1.0);

        for i in 0..ground_steps {
            let t0 = i as f32 / ground_steps as f32;
            let t1 = (i + 1) as f32 / ground_steps as f32;

            let c0 = lerp_color(base_col, deep_col, t0);
            let c1 = lerp_color(base_col, deep_col, t1);

            let y0 = horizon_y + i as f32 * step_h;

            draw_gradient_rect(0.0, y0, sw, step_h, c0, c1);
        }
    }

    fn render_single_stalk(
        &self,
        stalk: &RyeStalk,
        bx: f32,
        by: f32,
        deflection: f32,
        atmo: &AtmosphereData,
    ) {
        let segments = if stalk.z_depth < 0.35 {
            2
        } else if stalk.z_depth < 0.75 {
            3
        } else {
            4
        };
        let seg_len = stalk.height / segments as f32;
        let stem_thickness = (0.9 + 1.1 * stalk.z_depth).max(0.8) * 1.6;

        let mut pts = [Vec2::ZERO; 8];
        pts[0] = vec2(bx, by);

        for (i, pt) in pts.iter_mut().enumerate().take(segments + 1).skip(1) {
            let t = i as f32 / segments as f32;
            // Quadratic bend curve: displacement ~ t^1.8
            let dx = (stalk.base_curvature + deflection * 0.01) * (stalk.height * t * 0.5)
                + deflection * t.powf(1.8);
            let dy = -seg_len * (i as f32);
            *pt = vec2(bx + dx, by + dy);
        }

        let tip_pt = pts[segments];
        let prev_pt = pts[segments - 1];
        let stalk_dir = (tip_pt - prev_pt).normalize_or_zero();
        let stalk_normal = vec2(-stalk_dir.y, stalk_dir.x);

        let stalk_base_r = (atmo.stalk_tint.r + stalk.hue_jitter_r).clamp(0.02, 0.95);
        let stalk_base_g = (atmo.stalk_tint.g + stalk.hue_jitter_g).clamp(0.02, 0.95);
        let stalk_base_b = (atmo.stalk_tint.b + stalk.hue_jitter_b).clamp(0.02, 0.95);
        let stalk_col = Color::new(stalk_base_r, stalk_base_g, stalk_base_b, 0.95);

        let root_col = Color::new(
            stalk_base_r * 0.35,
            stalk_base_g * 0.35,
            stalk_base_b * 0.35,
            0.98,
        );

        let ear_r = (atmo.stalk_tip_tint.r + stalk.hue_jitter_r * 1.4).clamp(0.05, 0.98);
        let ear_g = (atmo.stalk_tip_tint.g + stalk.hue_jitter_g * 1.2).clamp(0.05, 0.98);
        let ear_b = (atmo.stalk_tip_tint.b + stalk.hue_jitter_b * 0.8).clamp(0.02, 0.90);
        let ear_col = Color::new(ear_r, ear_g, ear_b, 1.0);

        // 1. Draw stem ribbon with root soil gradient
        for i in 0..segments {
            let p0 = pts[i];
            let p1 = pts[i + 1];
            let t = i as f32 / segments as f32;
            let thick = stem_thickness * (1.0 - t * 0.20);
            let col = if t < 0.3 {
                lerp_color(root_col, stalk_col, t / 0.3)
            } else {
                lerp_color(stalk_col, ear_col, (t - 0.3) / 0.7)
            };

            draw_line(p0.x, p0.y, p1.x, p1.y, thick, col);
        }

        // 2. Draw Rye Ear head (tapered diamond shape along stalk_dir)
        let ear_half_len = stalk.ear_length * 0.5;
        let ear_center = tip_pt + stalk_dir * ear_half_len;
        let ear_tip = tip_pt + stalk_dir * stalk.ear_length;
        let ear_w = stalk.ear_width * 0.5;

        let ear_left = ear_center + stalk_normal * ear_w;
        let ear_right = ear_center - stalk_normal * ear_w;

        // Ear hull triangles
        draw_triangle(tip_pt, ear_left, ear_tip, ear_col);
        draw_triangle(tip_pt, ear_right, ear_tip, ear_col);

        // 3. Draw Awns (whisker bristles) extending from ear kernels
        let awn_col = Color::new(
            (ear_r * (1.05 + 0.05 * stalk.sheen_reflectivity)).clamp(0.05, 1.0),
            (ear_g * (1.05 + 0.05 * stalk.sheen_reflectivity)).clamp(0.05, 1.0),
            (ear_b * (1.0 + 0.05 * stalk.sheen_reflectivity)).clamp(0.02, 0.95),
            0.80 * (0.5 + 0.5 * stalk.z_depth),
        );

        let awn_thick = (0.7 + 0.5 * stalk.z_depth).max(0.6);
        for j in 0..stalk.awn_count {
            let frac = (j as f32 + 0.5) / stalk.awn_count as f32;
            let kernel_pos = tip_pt + stalk_dir * (stalk.ear_length * frac);
            let side_sign = if j % 2 == 0 { 1.0 } else { -1.0 };

            // Awns splay outward and angle forward along stalk direction
            let awn_dir = (stalk_dir * 1.4 + stalk_normal * (side_sign * 0.9)).normalize();
            let awn_tip = kernel_pos + awn_dir * stalk.awn_length;

            draw_line(
                kernel_pos.x,
                kernel_pos.y,
                awn_tip.x,
                awn_tip.y,
                awn_thick,
                awn_col,
            );
        }
    }
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn draw_gradient_rect(x: f32, y: f32, w: f32, h: f32, top_col: Color, bot_col: Color) {
    draw_triangle(vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), top_col);
    draw_triangle(vec2(x, y), vec2(x + w, y + h), vec2(x, y + h), bot_col);
}
