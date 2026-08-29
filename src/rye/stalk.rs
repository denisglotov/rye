//! Rye stalk definition and parametric properties with organic color heterogeneity.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StalkMaturity {
    GoldenAmber, // Classic ripe golden rye (warm honey)
    SunlitStraw, // Sun-bleached pale wheat / golden straw
    DeepCopper,  // Rich reddish-amber russet
    GreenGold,   // Subtle olive / fresh green-gold undertone
}

#[derive(Debug, Clone, Copy)]
pub struct RyeStalk {
    pub norm_x: f32, // 0.0 .. 1.0
    pub y_offset: f32,
    pub z_depth: f32, // 0.0 (far) .. 1.0 (foreground)
    pub height: f32,
    pub ear_length: f32,
    pub ear_width: f32,
    pub ear_angle: f32,
    pub base_curvature: f32,
    pub phase_offset: f32,
    pub awn_length: f32,
    pub awn_count: usize,
    pub maturity: StalkMaturity,
    pub hue_jitter_r: f32,
    pub hue_jitter_g: f32,
    pub hue_jitter_b: f32,
    pub sheen_reflectivity: f32,
}

impl RyeStalk {
    pub fn new_random(
        norm_x: f32,
        z_depth: f32,
        rand_val1: f32,
        rand_val2: f32,
        rand_val3: f32,
    ) -> Self {
        // Natural depth scaling from horizon to foreground
        let height_scale = 0.40 + 0.60 * z_depth.powf(1.2);
        let base_height = (55.0 + rand_val1 * 65.0) * height_scale;
        let ear_len = (12.0 + rand_val2 * 10.0) * (0.55 + 0.45 * z_depth);
        let ear_w = (2.2 + rand_val3 * 1.8) * (0.60 + 0.40 * z_depth) * 1.4;
        let ear_ang = (rand_val1 - 0.5) * 0.35;
        let base_curv = (rand_val2 - 0.5) * 0.15;
        let phase = rand_val3 * std::f32::consts::TAU;
        let awn_len = (7.0 + rand_val1 * 7.0) * (0.50 + 0.50 * z_depth);
        let awn_cnt = if z_depth < 0.25 {
            0 // Distant stalks don't need whiskers
        } else if z_depth < 0.5 {
            2 + (rand_val2 * 2.0) as usize
        } else {
            4 + (rand_val2 * 3.0) as usize
        };

        // Determine organic maturity archetype
        let maturity = if rand_val1 < 0.42 {
            StalkMaturity::GoldenAmber
        } else if rand_val1 < 0.72 {
            StalkMaturity::SunlitStraw
        } else if rand_val1 < 0.90 {
            StalkMaturity::DeepCopper
        } else {
            StalkMaturity::GreenGold
        };

        let (hr, hg, hb) = match maturity {
            StalkMaturity::GoldenAmber => (0.04, 0.01, -0.05),
            StalkMaturity::SunlitStraw => (0.06, 0.07, -0.02),
            StalkMaturity::DeepCopper => (0.10, -0.06, -0.08),
            StalkMaturity::GreenGold => (-0.06, 0.06, -0.03),
        };

        let micro_jitter = (rand_val3 - 0.5) * 0.04;
        let sheen = 0.85 + rand_val2 * 0.3;

        Self {
            norm_x,
            y_offset: (rand_val1 - 0.5) * 14.0,
            z_depth,
            height: base_height,
            ear_length: ear_len,
            ear_width: ear_w,
            ear_angle: ear_ang,
            base_curvature: base_curv,
            phase_offset: phase,
            awn_length: awn_len,
            awn_count: awn_cnt,
            maturity,
            hue_jitter_r: hr + micro_jitter,
            hue_jitter_g: hg + micro_jitter,
            hue_jitter_b: hb + micro_jitter,
            sheen_reflectivity: sheen,
        }
    }
}
