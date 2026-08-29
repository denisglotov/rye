//! GPU Material and GLSL Shaders for realistic rye ears, awn bristles, and swaying field lighting.

use macroquad::prelude::*;

pub const RYE_VERTEX_SHADER: &str = r#"#version 100
precision lowp float;

attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

pub const RYE_FRAGMENT_SHADER: &str = r#"#version 100
precision lowp float;

varying lowp vec4 color;
varying lowp vec2 uv;

uniform sampler2D Texture;
uniform float Time;
uniform vec4 StalkTint;
uniform vec4 StalkTipTint;
uniform vec4 SunColor;
uniform vec2 SunPos;
uniform float LightIntensity;

void main() {
    // Base color from vertex interpolation (stem vs ear)
    vec4 base_col = color;

    // Procedural rye kernel texture modulation
    // uv.y represents vertical position along the stalk/ear (0.0 = base, 1.0 = tip)
    // uv.x represents horizontal cross-section (-1.0 to 1.0)
    float kernel_ridges = sin(uv.y * 38.0) * 0.12;
    float edge_darkening = 1.0 - pow(abs(uv.x), 2.5) * 0.35;

    // Whisker / awn bristle shimmer
    float awn_shimmer = sin(uv.x * 24.0 + uv.y * 18.0 + Time * 2.5) * 0.08;

    // Sun rim lighting & translucency
    float sun_rim = max(0.0, 1.0 - abs(uv.x)) * (0.8 + 0.4 * sin(Time + uv.y * 5.0));
    vec4 rim_glow = SunColor * (sun_rim * 0.25 * LightIntensity);

    vec3 final_rgb = (base_col.rgb + kernel_ridges + awn_shimmer) * edge_darkening + rim_glow.rgb;
    gl_FragColor = vec4(final_rgb, base_col.a);
}
"#;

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
        let mat = load_material(
            ShaderSource::Glsl {
                vertex: RYE_VERTEX_SHADER,
                fragment: RYE_FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("StalkTint", UniformType::Float4),
                    UniformDesc::new("StalkTipTint", UniformType::Float4),
                    UniformDesc::new("SunColor", UniformType::Float4),
                    UniformDesc::new("SunPos", UniformType::Float2),
                    UniformDesc::new("LightIntensity", UniformType::Float1),
                ],
                ..Default::default()
            },
        );

        Self { material: mat.ok() }
    }

    pub fn apply_uniforms(
        &self,
        time: f32,
        stalk_tint: Color,
        stalk_tip_tint: Color,
        sun_color: Color,
        sun_pos: Vec2,
        light_intensity: f32,
    ) {
        if let Some(ref mat) = self.material {
            mat.set_uniform("Time", time);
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
            mat.set_uniform("SunPos", sun_pos);
            mat.set_uniform("LightIntensity", light_intensity);
        }
    }
}
