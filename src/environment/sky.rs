//! Sky rendering with dynamic gradients, celestial bodies, and atmospheric haze.

use crate::environment::time_of_day::AtmosphereData;
use macroquad::prelude::*;

pub struct SkyRenderer {
    stars: Vec<Star>,
}

#[derive(Debug, Clone, Copy)]
struct Star {
    x: f32, // Normalized 0..1
    y: f32, // Normalized 0..0.6
    size: f32,
    brightness: f32,
    twinkle_speed: f32,
    twinkle_phase: f32,
}

impl Default for SkyRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyRenderer {
    pub fn new() -> Self {
        let mut stars = Vec::with_capacity(120);
        let mut seed: u32 = 1234567;
        let mut next_rand = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f32) / (u32::MAX as f32)
        };

        for _ in 0..120 {
            stars.push(Star {
                x: next_rand(),
                y: next_rand() * 0.55,
                size: 1.0 + next_rand() * 1.5,
                brightness: 0.4 + next_rand() * 0.6,
                twinkle_speed: 1.5 + next_rand() * 3.5,
                twinkle_phase: next_rand() * std::f32::consts::TAU,
            });
        }

        Self { stars }
    }

    pub fn render(&self, atmo: &AtmosphereData, time: f32, sw: f32, _sh: f32, horizon_y: f32) {
        // 1. Sky gradient background (from y=0 to horizon_y + 40px)
        let gradient_steps = 16;
        let step_h = horizon_y / gradient_steps as f32;

        for i in 0..gradient_steps {
            let t0 = i as f32 / gradient_steps as f32;
            let t1 = (i + 1) as f32 / gradient_steps as f32;

            let c0 = lerp_color(atmo.sky_top, atmo.sky_bottom, t0);
            let c1 = lerp_color(atmo.sky_top, atmo.sky_bottom, t1);

            let y0 = i as f32 * step_h;
            draw_gradient_rect(0.0, y0, sw, step_h, c0, c1);
        }

        // 2. Stars rendering during dusk/night
        if atmo.star_visibility > 0.01 {
            for star in &self.stars {
                let sx = star.x * sw;
                let sy = star.y * horizon_y;
                let twinkle =
                    ((time * star.twinkle_speed + star.twinkle_phase).sin() * 0.5 + 0.5).powi(2);
                let alpha = atmo.star_visibility * star.brightness * (0.6 + 0.4 * twinkle);

                if alpha > 0.05 {
                    let col = Color::new(0.9, 0.95, 1.0, alpha);
                    draw_circle(sx, sy, star.size, col);
                }
            }
        }

        // 3. Sun / Moon celestial body
        let cx = atmo.sun_moon_pos.x * sw;
        let cy = atmo.sun_moon_pos.y * horizon_y;

        // Outer atmospheric glow / corona
        if atmo.sun_glow_radius > 0.0 {
            for r_ratio in [1.0, 0.65, 0.35] {
                let r = atmo.sun_glow_radius * r_ratio;
                let mut glow_col = atmo.sun_glow_color;
                glow_col.a *= 0.35 / r_ratio;
                draw_circle(cx, cy, r, glow_col);
            }
        }

        // Celestial core disk
        if atmo.is_night {
            // Moon with subtle crescent/disk shape
            draw_circle(cx, cy, 24.0, atmo.sun_moon_color);
            // Crater / subtle shadow
            let shadow_col = Color::new(
                atmo.sky_top.r * 0.8,
                atmo.sky_top.g * 0.8,
                atmo.sky_top.b * 0.8,
                0.85,
            );
            draw_circle(cx + 8.0, cy - 4.0, 20.0, shadow_col);
        } else {
            // Sun disk
            draw_circle(cx, cy, 28.0, atmo.sun_moon_color);
        }

        // 4. Atmospheric horizon haze overlay
        let haze_h = 60.0;
        let haze_top_y = horizon_y - haze_h;
        let mut haze_transparent = atmo.haze_color;
        haze_transparent.a = 0.0;

        draw_gradient_rect(
            0.0,
            haze_top_y,
            sw,
            haze_h + 20.0,
            haze_transparent,
            atmo.haze_color,
        );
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
