//! Field geometry generation and rendering pipeline.

use crate::config::{RYE_LAYERS, STALKS_PER_LAYER};
use crate::environment::time_of_day::AtmosphereData;
use crate::environment::weather::WindState;
use crate::physics::touch_brush::TouchBrush;
use crate::rye::shader::RyeMaterial;
use macroquad::prelude::*;

pub struct RyeField {
    pub meshes: Vec<Mesh>,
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
        let mut seed: u32 = 987654321;
        let mut next_rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f32) / (u32::MAX as f32)
        };

        let mut meshes = Vec::with_capacity(RYE_LAYERS);

        for layer in 0..RYE_LAYERS {
            let z_min = layer as f32 / RYE_LAYERS as f32;
            let z_max = (layer + 1) as f32 / RYE_LAYERS as f32;

            // We generate the geometry of all stalks in this layer
            // and pack them into a static mesh.

            // To ensure depth sorting, we pre-generate stalks and sort them by Z before pushing to mesh
            let mut layer_stalks = Vec::with_capacity(STALKS_PER_LAYER);
            for i in 0..STALKS_PER_LAYER {
                let base_norm_x = (i as f32 + next_rand() * 0.9) / STALKS_PER_LAYER as f32;
                let z = z_min + next_rand() * (z_max - z_min);
                layer_stalks.push((base_norm_x, z, next_rand(), next_rand(), next_rand()));
            }

            layer_stalks.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

            // Macroquad's internal geometry buffer max size is 10,000 vertices.
            // We chunk stalks into batches of 70 to stay safely below 5k indices.
            for stalk_chunk in layer_stalks.chunks(70) {
                let mut vertices = Vec::new();
                let mut indices = Vec::new();

                for &(norm_x, z_depth, rand1, rand2, rand3) in stalk_chunk {
                    // Determine layout
                    let height_scale = 0.40 + 0.60 * z_depth.powf(1.2);
                    let base_height = (55.0 + rand1 * 65.0) * height_scale;
                    let ear_len = (12.0 + rand2 * 10.0) * (0.55 + 0.45 * z_depth);
                    let ear_w = (2.2 + rand3 * 1.8) * (0.60 + 0.40 * z_depth) * 1.4;
                    let base_curv = (rand2 - 0.5) * 0.15;
                    let phase = rand3; // 0.0 to 1.0 (multiplied by TAU in shader)

                    let awn_len = (7.0 + rand1 * 7.0) * (0.50 + 0.50 * z_depth);
                    let awn_cnt = if z_depth < 0.25 {
                        0
                    } else if z_depth < 0.5 {
                        2 + (rand2 * 2.0) as usize
                    } else {
                        4 + (rand2 * 3.0) as usize
                    };

                    let stem_thickness = (0.9 + 1.1 * z_depth).max(0.8) * 1.6;

                    // Base coords
                    let y_offset = (rand1 - 0.5) * 14.0;

                    let color_attr = |curvature: f32, phase: f32, height: f32, part: u8| -> Color {
                        Color::new(
                            (curvature / 0.15 + 1.0) * 0.5,
                            phase,
                            height / 150.0,
                            (part as f32) / 255.0,
                        )
                    };

                    let base_col = color_attr(base_curv, phase, base_height, 0);

                    let start_idx = vertices.len() as u16;

                    // 1. Stem (3 segments)
                    let segments = 3;
                    let seg_len = base_height / segments as f32;

                    for i in 0..=segments {
                        let local_y = i as f32 * seg_len;

                        let mut col_l = base_col;
                        let mut col_r = base_col;
                        col_l.a = 0.0 / 255.0; // Stem Left
                        col_r.a = 10.0 / 255.0; // Stem Right

                        let half_w =
                            stem_thickness * 0.5 * (1.0 - (i as f32 / segments as f32) * 0.2);

                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(-half_w, local_y),
                            color: col_l.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });

                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(half_w, local_y),
                            color: col_r.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });

                        if i > 0 {
                            let cur_row = start_idx + (i as u16) * 2;
                            let prev_row = cur_row - 2;
                            indices.push(prev_row);
                            indices.push(cur_row);
                            indices.push(prev_row + 1);
                            indices.push(prev_row + 1);
                            indices.push(cur_row);
                            indices.push(cur_row + 1);
                        }
                    }

                    let ear_start_idx = vertices.len() as u16;
                    let ear_base_y = base_height;

                    // 2. Ear
                    let mut col_ear_l = base_col;
                    col_ear_l.a = 20.0 / 255.0;
                    let mut col_ear_r = base_col;
                    col_ear_r.a = 30.0 / 255.0;
                    let mut col_ear_tip = base_col;
                    col_ear_tip.a = 40.0 / 255.0;

                    vertices.push(Vertex {
                        position: vec3(norm_x, y_offset, z_depth),
                        uv: vec2(0.0, ear_base_y),
                        color: col_ear_tip.into(),
                        normal: vec4(0., 0., 1., 0.), // center line
                    });
                    vertices.push(Vertex {
                        position: vec3(norm_x, y_offset, z_depth),
                        uv: vec2(-ear_w * 0.5, ear_base_y + ear_len * 0.5),
                        color: col_ear_l.into(),
                        normal: vec4(0., 0., 1., 0.),
                    });
                    vertices.push(Vertex {
                        position: vec3(norm_x, y_offset, z_depth),
                        uv: vec2(ear_w * 0.5, ear_base_y + ear_len * 0.5),
                        color: col_ear_r.into(),
                        normal: vec4(0., 0., 1., 0.),
                    });
                    vertices.push(Vertex {
                        position: vec3(norm_x, y_offset, z_depth),
                        uv: vec2(0.0, ear_base_y + ear_len),
                        color: col_ear_tip.into(),
                        normal: vec4(0., 0., 1., 0.),
                    });

                    indices.push(ear_start_idx);
                    indices.push(ear_start_idx + 1);
                    indices.push(ear_start_idx + 3);
                    indices.push(ear_start_idx);
                    indices.push(ear_start_idx + 3);
                    indices.push(ear_start_idx + 2);

                    // 3. Awns
                    let awn_thick = (0.7 + 0.5 * z_depth).max(0.6);
                    let mut col_awn = base_col;
                    col_awn.a = 50.0 / 255.0;

                    for j in 0..awn_cnt {
                        let frac = (j as f32 + 0.5) / awn_cnt as f32;
                        let local_kernel_y = ear_base_y + ear_len * frac;
                        let side_sign = if j % 2 == 0 { 1.0 } else { -1.0 };
                        let awn_idx = vertices.len() as u16;

                        let offset_x = side_sign * 0.9 * awn_len;
                        let offset_y = 1.4 * awn_len;

                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(side_sign * ear_w * 0.3, local_kernel_y),
                            color: col_awn.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });
                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(side_sign * ear_w * 0.3 + awn_thick, local_kernel_y),
                            color: col_awn.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });
                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(
                                side_sign * ear_w * 0.3 + offset_x,
                                local_kernel_y + offset_y,
                            ),
                            color: col_awn.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });
                        vertices.push(Vertex {
                            position: vec3(norm_x, y_offset, z_depth),
                            uv: vec2(
                                side_sign * ear_w * 0.3 + offset_x + awn_thick,
                                local_kernel_y + offset_y,
                            ),
                            color: col_awn.into(),
                            normal: vec4(0., 0., 1., 0.),
                        });

                        indices.push(awn_idx);
                        indices.push(awn_idx + 2);
                        indices.push(awn_idx + 1);
                        indices.push(awn_idx + 1);
                        indices.push(awn_idx + 2);
                        indices.push(awn_idx + 3);
                    }
                }

                meshes.push(Mesh {
                    vertices,
                    indices,
                    texture: None,
                });
            }
        }

        Self {
            meshes,
            material: RyeMaterial::new(),
        }
    }

    pub fn render(&self, ctx: &FieldRenderContext) {
        // 1. Draw distant field gradient
        self.render_distant_field_mass(ctx.atmo, ctx.sw, ctx.sh, ctx.horizon_y);

        // 2. Set GPU Material uniforms

        let mut impulses = Vec::new();
        for imp in &ctx.brush.impulses {
            impulses.push((
                imp.x,
                imp.y,
                imp.radius,
                imp.intensity
                    * (1.0 - imp.life / imp.max_life)
                    * (if imp.vx.abs() > 5.0 {
                        imp.vx.signum()
                    } else {
                        1.0
                    }),
            ));
        }

        self.material.apply_uniforms(
            ctx.time,
            ctx.wind.time_elapsed,
            ctx.wind.user_speed_setting,
            ctx.wind.current_gust,
            &impulses,
            ctx.atmo.stalk_tint,
            ctx.atmo.stalk_tip_tint,
            ctx.atmo.sun_moon_color,
            ctx.atmo.light_intensity,
            ctx.horizon_y,
            ctx.sh - ctx.horizon_y,
            ctx.sw,
        );

        if let Some(ref mat) = self.material.material {
            gl_use_material(mat);
        }

        for mesh in &self.meshes {
            draw_mesh(mesh);
        }

        if self.material.material.is_some() {
            gl_use_default_material();
        }
    }

    fn render_distant_field_mass(&self, atmo: &AtmosphereData, sw: f32, sh: f32, horizon_y: f32) {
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
