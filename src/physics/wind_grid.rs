//! Spatial wind calculation combining ambient meteorological wind and user touch brush perturbations.

use crate::environment::weather::WindState;
use crate::physics::touch_brush::TouchBrush;

pub struct WindGrid;

impl WindGrid {
    /// Computes total horizontal deflection (pixels) for a stalk at (base_x, base_y, z_depth, height).
    pub fn compute_stalk_deflection(
        wind: &WindState,
        brush: &TouchBrush,
        base_x: f32,
        base_y: f32,
        z_depth: f32,
        stalk_height: f32,
        phase_offset: f32,
    ) -> f32 {
        let ambient_wave = wind.compute_wave_at(base_x, z_depth, phase_offset);
        let tip_y = base_y - stalk_height;
        let touch_force = brush.sample_perturbation_at(base_x, tip_y);

        // Ambient wave creates elastic sway (scaled by stalk height)
        let ambient_displacement = ambient_wave * (stalk_height * 0.18);
        let touch_displacement = touch_force * (stalk_height * 0.25);

        ambient_displacement + touch_displacement
    }
}
