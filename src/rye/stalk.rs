//! Rye stalk definition and parametric properties.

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
    pub color_jitter: f32,
}

impl RyeStalk {
    pub fn new_random(
        norm_x: f32,
        z_depth: f32,
        rand_val1: f32,
        rand_val2: f32,
        rand_val3: f32,
    ) -> Self {
        // Foreground stalks are larger and closer to bottom
        let height_scale = 0.45 + 0.55 * z_depth;
        let base_height = (32.0 + rand_val1 * 48.0) * height_scale;
        let ear_len = (6.4 + rand_val2 * 6.4) * (0.5 + 0.5 * z_depth);
        let ear_w = (1.0 + rand_val3 * 1.4) * (0.5 + 0.5 * z_depth);
        let ear_ang = (rand_val1 - 0.5) * 0.35;
        let base_curv = (rand_val2 - 0.5) * 0.15;
        let phase = rand_val3 * std::f32::consts::TAU;
        let awn_len = (3.6 + rand_val1 * 4.4) * (0.5 + 0.5 * z_depth);
        let awn_cnt = if z_depth < 0.4 {
            2 + (rand_val2 * 2.0) as usize
        } else {
            3 + (rand_val2 * 3.0) as usize
        };
        let color_jit = (rand_val3 - 0.5) * 0.12;

        Self {
            norm_x,
            y_offset: (rand_val1 - 0.5) * 12.0,
            z_depth,
            height: base_height,
            ear_length: ear_len,
            ear_width: ear_w,
            ear_angle: ear_ang,
            base_curvature: base_curv,
            phase_offset: phase,
            awn_length: awn_len,
            awn_count: awn_cnt,
            color_jitter: color_jit,
        }
    }
}
