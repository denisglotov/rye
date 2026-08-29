//! Time of day state, presets, and atmospheric color interpolation.

use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimePreset {
    Dawn,
    Afternoon,
    Sunset,
    Night,
}

impl TimePreset {
    pub const ALL: [TimePreset; 4] = [
        TimePreset::Dawn,
        TimePreset::Afternoon,
        TimePreset::Sunset,
        TimePreset::Night,
    ];

    pub fn to_progress(self) -> f32 {
        match self {
            TimePreset::Dawn => 0.0,
            TimePreset::Afternoon => 0.25,
            TimePreset::Sunset => 0.5,
            TimePreset::Night => 0.75,
        }
    }

    pub fn from_progress(progress: f32) -> Self {
        let norm = progress.rem_euclid(1.0);
        if norm < 0.125 || norm >= 0.875 {
            TimePreset::Dawn
        } else if norm < 0.375 {
            TimePreset::Afternoon
        } else if norm < 0.625 {
            TimePreset::Sunset
        } else {
            TimePreset::Night
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AtmosphereData {
    pub sky_top: Color,
    pub sky_bottom: Color,
    pub sun_moon_color: Color,
    pub sun_moon_pos: Vec2,
    pub sun_glow_color: Color,
    pub sun_glow_radius: f32,
    pub light_intensity: f32,
    pub stalk_tint: Color,
    pub stalk_tip_tint: Color,
    pub haze_color: Color,
    pub star_visibility: f32,
    pub firefly_probability: f32,
    pub is_night: bool,
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Atmospheric parameters for Dawn (progress = 0.0)
fn get_dawn_atmosphere() -> AtmosphereData {
    AtmosphereData {
        sky_top: Color::new(0.22, 0.32, 0.52, 1.0),
        sky_bottom: Color::new(0.92, 0.64, 0.52, 1.0),
        sun_moon_color: Color::new(1.0, 0.85, 0.65, 1.0),
        sun_moon_pos: vec2(0.25, 0.62),
        sun_glow_color: Color::new(1.0, 0.70, 0.45, 0.35),
        sun_glow_radius: 140.0,
        light_intensity: 0.85,
        stalk_tint: Color::new(0.38, 0.30, 0.16, 1.0),
        stalk_tip_tint: Color::new(0.88, 0.60, 0.20, 1.0),
        haze_color: Color::new(0.85, 0.68, 0.60, 0.40),
        star_visibility: 0.05,
        firefly_probability: 0.0,
        is_night: false,
    }
}

/// Atmospheric parameters for Afternoon (progress = 0.25)
fn get_afternoon_atmosphere() -> AtmosphereData {
    AtmosphereData {
        sky_top: Color::new(0.18, 0.48, 0.85, 1.0),
        sky_bottom: Color::new(0.68, 0.84, 0.96, 1.0),
        sun_moon_color: Color::new(1.0, 0.98, 0.85, 1.0),
        sun_moon_pos: vec2(0.50, 0.25),
        sun_glow_color: Color::new(1.0, 0.95, 0.75, 0.40),
        sun_glow_radius: 180.0,
        light_intensity: 1.0,
        stalk_tint: Color::new(0.42, 0.42, 0.16, 1.0),
        stalk_tip_tint: Color::new(0.90, 0.66, 0.15, 1.0),
        haze_color: Color::new(0.72, 0.85, 0.95, 0.25),
        star_visibility: 0.0,
        firefly_probability: 0.0,
        is_night: false,
    }
}

/// Atmospheric parameters for Golden Sunset (progress = 0.5)
fn get_sunset_atmosphere() -> AtmosphereData {
    AtmosphereData {
        sky_top: Color::new(0.20, 0.16, 0.42, 1.0),
        sky_bottom: Color::new(0.96, 0.48, 0.22, 1.0),
        sun_moon_color: Color::new(1.0, 0.58, 0.25, 1.0),
        sun_moon_pos: vec2(0.75, 0.58),
        sun_glow_color: Color::new(1.0, 0.45, 0.15, 0.50),
        sun_glow_radius: 220.0,
        light_intensity: 0.90,
        stalk_tint: Color::new(0.46, 0.22, 0.10, 1.0),
        stalk_tip_tint: Color::new(0.95, 0.50, 0.10, 1.0),
        haze_color: Color::new(0.95, 0.45, 0.25, 0.45),
        star_visibility: 0.10,
        firefly_probability: 0.15,
        is_night: false,
    }
}

/// Atmospheric parameters for Starlit Night (progress = 0.75)
fn get_night_atmosphere() -> AtmosphereData {
    AtmosphereData {
        sky_top: Color::new(0.04, 0.06, 0.15, 1.0),
        sky_bottom: Color::new(0.08, 0.14, 0.28, 1.0),
        sun_moon_color: Color::new(0.85, 0.92, 1.0, 1.0),
        sun_moon_pos: vec2(0.70, 0.28),
        sun_glow_color: Color::new(0.60, 0.75, 1.0, 0.25),
        sun_glow_radius: 120.0,
        light_intensity: 0.45,
        stalk_tint: Color::new(0.08, 0.12, 0.20, 1.0),
        stalk_tip_tint: Color::new(0.24, 0.38, 0.55, 1.0),
        haze_color: Color::new(0.06, 0.10, 0.20, 0.60),
        star_visibility: 1.0,
        firefly_probability: 0.95,
        is_night: true,
    }
}

/// Computes the blended atmosphere data at any arbitrary progress point `[0.0, 1.0)`.
pub fn sample_atmosphere(progress: f32) -> AtmosphereData {
    let p = progress.rem_euclid(1.0);

    let (from, to, t) = if p < 0.25 {
        (get_dawn_atmosphere(), get_afternoon_atmosphere(), p / 0.25)
    } else if p < 0.50 {
        (
            get_afternoon_atmosphere(),
            get_sunset_atmosphere(),
            (p - 0.25) / 0.25,
        )
    } else if p < 0.75 {
        (
            get_sunset_atmosphere(),
            get_night_atmosphere(),
            (p - 0.50) / 0.25,
        )
    } else {
        (
            get_night_atmosphere(),
            get_dawn_atmosphere(),
            (p - 0.75) / 0.25,
        )
    };

    // Smoothstep easing for natural color transitions
    let smooth_t = t * t * (3.0 - 2.0 * t);

    AtmosphereData {
        sky_top: lerp_color(from.sky_top, to.sky_top, smooth_t),
        sky_bottom: lerp_color(from.sky_bottom, to.sky_bottom, smooth_t),
        sun_moon_color: lerp_color(from.sun_moon_color, to.sun_moon_color, smooth_t),
        sun_moon_pos: lerp_vec2(from.sun_moon_pos, to.sun_moon_pos, smooth_t),
        sun_glow_color: lerp_color(from.sun_glow_color, to.sun_glow_color, smooth_t),
        sun_glow_radius: lerp_f32(from.sun_glow_radius, to.sun_glow_radius, smooth_t),
        light_intensity: lerp_f32(from.light_intensity, to.light_intensity, smooth_t),
        stalk_tint: lerp_color(from.stalk_tint, to.stalk_tint, smooth_t),
        stalk_tip_tint: lerp_color(from.stalk_tip_tint, to.stalk_tip_tint, smooth_t),
        haze_color: lerp_color(from.haze_color, to.haze_color, smooth_t),
        star_visibility: lerp_f32(from.star_visibility, to.star_visibility, smooth_t),
        firefly_probability: lerp_f32(from.firefly_probability, to.firefly_probability, smooth_t),
        is_night: (0.62..=0.88).contains(&p),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_presets_roundtrip() {
        for preset in TimePreset::ALL {
            let prog = preset.to_progress();
            let recovered = TimePreset::from_progress(prog);
            assert_eq!(preset, recovered);
        }
    }

    #[test]
    fn test_atmosphere_sampling_bounds() {
        for step in 0..100 {
            let p = step as f32 / 100.0;
            let atmo = sample_atmosphere(p);
            assert!(atmo.light_intensity > 0.0 && atmo.light_intensity <= 1.0);
            assert!(atmo.star_visibility >= 0.0 && atmo.star_visibility <= 1.0);
            assert!(atmo.firefly_probability >= 0.0 && atmo.firefly_probability <= 1.0);
            assert!(atmo.sun_moon_pos.x >= 0.0 && atmo.sun_moon_pos.x <= 1.0);
            assert!(atmo.sun_moon_pos.y >= 0.0 && atmo.sun_moon_pos.y <= 1.0);
        }
    }
}
