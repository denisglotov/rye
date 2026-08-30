//! GPU Material and GLSL Shaders for realistic rye ears, awn bristles, and swaying field lighting.

use macroquad::prelude::*;

pub const RYE_VERTEX_SHADER: &str = r#"#version 100
precision highp float;

attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec4 v_color;
varying highp vec2 uv;
varying highp vec3 v_pos;
varying highp float v_part_type;
varying highp float v_z_depth;
varying highp float v_norm_x;
varying highp float v_norm_y;

uniform mat4 Model;
uniform mat4 Projection;

// Wind Physics Uniforms
uniform float WindTime;
uniform float WindSpeed;
uniform float WindGust;

// Brush Physics Uniforms (Up to 8 impulses)
uniform int NumImpulses;
uniform vec4 BrushImpulse0;
uniform vec4 BrushImpulse1;
uniform vec4 BrushImpulse2;
uniform vec4 BrushImpulse3;
uniform vec4 BrushImpulse4;
uniform vec4 BrushImpulse5;
uniform vec4 BrushImpulse6;
uniform vec4 BrushImpulse7;

vec4 get_impulse(int i) {
    if (i == 0) return BrushImpulse0;
    if (i == 1) return BrushImpulse1;
    if (i == 2) return BrushImpulse2;
    if (i == 3) return BrushImpulse3;
    if (i == 4) return BrushImpulse4;
    if (i == 5) return BrushImpulse5;
    if (i == 6) return BrushImpulse6;
    return BrushImpulse7;
}

// Layout Uniforms
uniform float HorizonY;
uniform float FieldHeight;
uniform float ScreenWidth;

void main() {
    float norm_base_x = position.x;
    float y_offset = position.y;
    float z_depth = position.z;
    
    // Scale normalized x to screen width, mapping -1000 to +3000 (roughly 0.0 to 2000.0)
    // Wait, earlier I passed `absolute_base_x = (norm_x * 2.0 - 0.5) * 2000.0`.
    // Let's just use it as `base_x`! Wait, no, the camera pans? No, the camera is static.
    // Actually, I can just use `position.x` as absolute base_x!
    // But if ScreenWidth changes, the absolute coordinates will just be fixed and won't stretch.
    // If we want it to stretch with ScreenWidth, we should pass `norm_x`!
    // Let's assume `position.x` is `norm_x`.
    // Wait, in `field_mesh.rs` I passed `absolute_base_x = (norm_x * 2.0 - 0.5) * 2000.0`.
    // Let's just stick to absolute X! It means the field doesn't stretch, it just reveals more when resizing. That's perfectly fine and natural!
    // But `base_y` MUST stretch because it depends on `HorizonY` and `FieldHeight` which depend on `sh`.
    
    float base_x = (norm_base_x * 1.5 - 0.25) * ScreenWidth;
    float base_y = HorizonY + 8.0 + pow(max(z_depth, 0.0001), 1.18) * (FieldHeight + 15.0) + y_offset;
    
    float local_x = texcoord.x;
    float local_y = texcoord.y;
    
    // Decode attributes from color0 (which miniquad passes as 0.0 - 255.0 unnormalized)
    vec4 norm_color = color0 / 255.0;

    float base_curvature = (norm_color.r * 2.0 - 1.0) * 0.15;
    float phase_offset = norm_color.g * 6.2831853;
    float stalk_height = norm_color.b * 150.0;
    
    // Decode part type and norm_x
    // color0.a is passed in steps of 10/255:
    // 0.0: Stem Left, 10: Stem Right, 20: Ear Left, 30: Ear Right, 40: Ear Tip, 50: Awn
    float a_val = norm_color.a * 255.0;
    float part_type = 0.0;
    float norm_x = 0.0;
    
    if (a_val < 5.0) { part_type = 0.0; norm_x = -1.0; }       // Stem L
    else if (a_val < 15.0) { part_type = 0.0; norm_x = 1.0; }  // Stem R
    else if (a_val < 25.0) { part_type = 1.0; norm_x = -1.0; } // Ear L
    else if (a_val < 35.0) { part_type = 1.0; norm_x = 1.0; }  // Ear R
    else if (a_val < 45.0) { part_type = 1.0; norm_x = 0.0; }  // Ear Tip
    else { part_type = 2.0; norm_x = 0.0; }                    // Awn
    
    // 1. Calculate Ambient Wind Wave
    float freq1 = 0.005;
    float freq2 = 0.012;
    float phase1 = base_x * freq1 + WindTime * WindSpeed * 0.8 + z_depth * 2.0;
    float phase2 = base_x * freq2 - WindTime * WindSpeed * 0.5 + phase_offset;
    float wave1 = sin(phase1) * 0.6;
    float wave2 = cos(phase2) * 0.4;
    float gust = pow(sin(WindTime * 0.2 + base_x * 0.001), 2.0) * WindGust;
    
    float ambient_deflection = (wave1 + wave2) * (0.8 + gust) * WindSpeed * (stalk_height * 0.18);
    
    // 2. Calculate Touch Brush Perturbations
    float touch_deflection = 0.0;
    float tip_y = base_y - stalk_height;
    
    // t represents normalized height for bending curves
    float t = clamp(local_y / stalk_height, 0.0, 1.0);
    
    for (int i = 0; i < 8; i++) {
        // WebGL 1.0 requires constant loop bounds, we use a break inside
        if (i >= NumImpulses) break;
        vec4 imp = get_impulse(i);
        float dx = base_x - imp.x;
        float dy = tip_y - imp.y;
        float dist = sqrt(dx*dx + dy*dy);
        if (dist < imp.z) {
            float falloff = 1.0 - (dist / imp.z);
            touch_deflection += imp.w * falloff * (stalk_height * 0.25);
        }
    }
    
    float total_deflection = ambient_deflection + touch_deflection;
    
    // 3. Bending Physics (Branchless for GLSL compatibility)
    float safe_height = max(stalk_height, 1.0);
    float current_y = min(local_y, safe_height);
    float excess_y = max(0.0, local_y - safe_height);
    
    t = current_y / safe_height;
    float t_pow = pow(max(t, 0.0001), 1.8);
    
    float spine_dx = (base_curvature + total_deflection * 0.01) * (safe_height * t * 0.5) + total_deflection * t_pow;
    float spine_dy = -current_y;
    
    float tip_angle = atan(total_deflection, safe_height);
    
    float dx = spine_dx + sin(tip_angle) * excess_y;
    float dy = spine_dy - cos(tip_angle) * excess_y;
    
    float stem_angle = atan(total_deflection * t_pow, current_y + 0.001);
    float is_extension = step(0.01, excess_y);
    float angle = mix(stem_angle, tip_angle, is_extension);
    
    float nx = cos(angle);
    float ny = sin(angle);
    
    // Apply width offsets along the rotated normal
    vec2 final_pos = vec2(base_x + dx + local_x * nx, base_y + dy + local_x * ny);
    
    // Z must stay 0.0 to survive strict 2D Orthographic clipping
    gl_Position = Projection * Model * vec4(final_pos, 0.0, 1.0);
    
    uv = texcoord;
    v_pos = vec3(base_x, base_y, z_depth);
    v_part_type = part_type;
    v_z_depth = z_depth;
    v_norm_x = norm_x;
    v_norm_y = t;
}
"#;

pub const RYE_FRAGMENT_SHADER: &str = r#"#version 100
precision highp float;

varying highp vec2 uv;
varying highp vec3 v_pos;
varying highp float v_part_type;
varying highp float v_z_depth;
varying highp float v_norm_x;
varying highp float v_norm_y;

uniform float Time;
uniform vec4 StalkTint;
uniform vec4 StalkTipTint;
uniform vec4 SunColor;
uniform float LightIntensity;

float rand(vec2 co){
    return fract(sin(dot(co.xy ,vec2(12.9898,78.233))) * 43758.5453);
}

void main() {
    float r = rand(v_pos.xz);
    float hr = (r * 0.1) - 0.05;
    float hg = (fract(r * 1.5) * 0.1) - 0.05;
    float hb = (fract(r * 2.5) * 0.1) - 0.05;
    
    vec3 base_color = clamp(StalkTint.rgb + vec3(hr, hg, hb), 0.02, 0.95);
    vec3 tip_color = clamp(StalkTipTint.rgb + vec3(hr*1.4, hg*1.2, hb*0.8), 0.05, 0.98);
    
    vec3 final_rgb = base_color;
    float alpha = 1.0;
    
    if (v_part_type < 0.5) {
        // Stem
        if (v_norm_y < 0.3) {
            final_rgb = mix(base_color * 0.35, base_color, v_norm_y / 0.3);
        } else {
            final_rgb = mix(base_color, tip_color, (v_norm_y - 0.3) / 0.7);
        }
    } else if (v_part_type < 1.5) {
        // Ear
        final_rgb = tip_color;
        float kernel_ridges = sin(uv.y * 1.5) * 0.12;
        float edge_darkening = 1.0 - pow(max(abs(v_norm_x), 0.0001), 2.5) * 0.35;
        final_rgb = (final_rgb + kernel_ridges) * edge_darkening;
    } else {
        // Awn bristles
        final_rgb = tip_color * 1.1;
        alpha = 0.8 * (0.5 + 0.5 * v_z_depth);
    }
    
    // Sun rim lighting & translucency
    float sun_rim = max(0.0, 1.0 - abs(v_norm_x)) * (0.8 + 0.4 * sin(Time + uv.y * 0.2));
    vec3 rim_glow = SunColor.rgb * (sun_rim * 0.25 * LightIntensity);
    
    final_rgb += rim_glow;
    
    gl_FragColor = vec4(final_rgb, alpha);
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
