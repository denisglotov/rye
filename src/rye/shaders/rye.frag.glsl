#version 100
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
