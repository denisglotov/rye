//! GPU Material and GLSL Shaders for realistic rye ears, awn bristles, and swaying field lighting.

use macroquad::prelude::*;

pub const RYE_VERTEX_SHADER: &str = include_str!("shaders/rye.vert.glsl");
pub const RYE_FRAGMENT_SHADER: &str = include_str!("shaders/rye.frag.glsl");

pub struct RyeMaterial {
    pub material: Option<Material>,
}

impl Default for RyeMaterial {
    fn default() -> Self {
        Self::new()
    }
}

impl RyeMaterial {
    pub fn new() -> Self {
        let mat_result = load_material(
            ShaderSource::Glsl {
                vertex: RYE_VERTEX_SHADER,
                fragment: RYE_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("WindTime", UniformType::Float1),
                    UniformDesc::new("WindSpeed", UniformType::Float1),
                    UniformDesc::new("WindGust", UniformType::Float1),
                    UniformDesc::new("NumImpulses", UniformType::Int1),
                    UniformDesc::new("BrushImpulse0", UniformType::Float4),
                    UniformDesc::new("BrushImpulse1", UniformType::Float4),
                    UniformDesc::new("BrushImpulse2", UniformType::Float4),
                    UniformDesc::new("BrushImpulse3", UniformType::Float4),
                    UniformDesc::new("BrushImpulse4", UniformType::Float4),
                    UniformDesc::new("BrushImpulse5", UniformType::Float4),
                    UniformDesc::new("BrushImpulse6", UniformType::Float4),
                    UniformDesc::new("BrushImpulse7", UniformType::Float4),
                    UniformDesc::new("StalkTint", UniformType::Float4),
                    UniformDesc::new("StalkTipTint", UniformType::Float4),
                    UniformDesc::new("SunColor", UniformType::Float4),
                    UniformDesc::new("LightIntensity", UniformType::Float1),
                    UniformDesc::new("HorizonY", UniformType::Float1),
                    UniformDesc::new("FieldHeight", UniformType::Float1),
                    UniformDesc::new("ScreenWidth", UniformType::Float1),
                ],
                ..Default::default()
            },
        );

        if let Err(ref e) = mat_result {
            println!("SHADER COMPILATION ERROR: {}", e);
        }

        Self {
            material: mat_result.ok(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_uniforms(
        &self,
        time: f32,
        wind_time: f32,
        wind_speed: f32,
        wind_gust: f32,
        impulses: &[(f32, f32, f32, f32)], // (x, y, radius, force)
        stalk_tint: Color,
        stalk_tip_tint: Color,
        sun_color: Color,
        light_intensity: f32,
        horizon_y: f32,
        field_height: f32,
        screen_width: f32,
    ) {
        if let Some(ref mat) = self.material {
            mat.set_uniform("Time", time);
            mat.set_uniform("WindTime", wind_time);
            mat.set_uniform("WindSpeed", wind_speed);
            mat.set_uniform("WindGust", wind_gust);
            mat.set_uniform("HorizonY", horizon_y);
            mat.set_uniform("FieldHeight", field_height);
            mat.set_uniform("ScreenWidth", screen_width);

            let num_impulses = impulses.len().min(8);
            mat.set_uniform("NumImpulses", num_impulses as i32);

            for i in 0..8 {
                let imp = if i < impulses.len() {
                    impulses[i]
                } else {
                    (0.0, 0.0, 0.0, 0.0)
                };
                let imp_vec = vec4(imp.0, imp.1, imp.2, imp.3);

                match i {
                    0 => mat.set_uniform("BrushImpulse0", imp_vec),
                    1 => mat.set_uniform("BrushImpulse1", imp_vec),
                    2 => mat.set_uniform("BrushImpulse2", imp_vec),
                    3 => mat.set_uniform("BrushImpulse3", imp_vec),
                    4 => mat.set_uniform("BrushImpulse4", imp_vec),
                    5 => mat.set_uniform("BrushImpulse5", imp_vec),
                    6 => mat.set_uniform("BrushImpulse6", imp_vec),
                    7 => mat.set_uniform("BrushImpulse7", imp_vec),
                    _ => {}
                }
            }

            mat.set_uniform(
                "StalkTint",
                vec4(stalk_tint.r, stalk_tint.g, stalk_tint.b, stalk_tint.a),
            );
            mat.set_uniform(
                "StalkTipTint",
                vec4(
                    stalk_tip_tint.r,
                    stalk_tip_tint.g,
                    stalk_tip_tint.b,
                    stalk_tip_tint.a,
                ),
            );
            mat.set_uniform(
                "SunColor",
                vec4(sun_color.r, sun_color.g, sun_color.b, sun_color.a),
            );
            mat.set_uniform("LightIntensity", light_intensity);
        }
    }
}
