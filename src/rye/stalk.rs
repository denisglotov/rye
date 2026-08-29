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
        let height_scale = 0.5 + 0.5 * z_depth;
        let base_height = (140.0 + rand_val1 * 130.0) * height_scale;
        let ear_len = (32.0 + rand_val2 * 32.0) * (0.6 + 0.4 * z_depth);
        let ear_w = (5.0 + rand_val3 * 6.0) * (0.6 + 0.4 * z_depth);
        let ear_ang = (rand_val1 - 0.5) * 0.35;
        let base_curv = (rand_val2 - 0.5) * 0.15;
        let phase = rand_val3 * std::f32::consts::TAU;
        let awn_len = (18.0 + rand_val1 * 22.0) * (0.5 + 0.5 * z_depth);
        let awn_cnt = (6.0 + rand_val2 * 6.0) as usize;
        let color_jit = (rand_val3 - 0.5) * 0.12;

        Self {
            norm_x,
            y_offset: (rand_val1 - 0.5) * 20.0,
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
