//! Wind and weather dynamics simulation.

use crate::config::{BASE_WIND_SPEED_DEFAULT, MAX_WIND_SPEED, MIN_WIND_SPEED};

#[derive(Debug, Clone)]
pub struct WindState {
    pub user_speed_setting: f32,
    pub current_gust: f32,
    pub gust_phase: f32,
    pub time_elapsed: f32,
}

impl Default for WindState {
    fn default() -> Self {
        Self::new()
    }
}

impl WindState {
    pub fn new() -> Self {
        Self {
            user_speed_setting: BASE_WIND_SPEED_DEFAULT,
            current_gust: 0.0,
            gust_phase: 0.0,
            time_elapsed: 0.0,
        }
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.user_speed_setting = speed.clamp(MIN_WIND_SPEED, MAX_WIND_SPEED);
    }

    pub fn update(&mut self, dt: f32) {
        self.time_elapsed += dt;
        self.gust_phase += dt * (0.8 + self.user_speed_setting * 0.4);

        // Multi-frequency natural wind gust breathing
        let low_freq = (self.gust_phase * 0.35).sin();
        let mid_freq = (self.gust_phase * 0.85 + 1.2).sin() * 0.5;
        let high_freq = (self.gust_phase * 2.1 + 2.5).sin() * 0.25;

        // Bounded gust factor between 0.3 and 1.8
        let raw_gust = (low_freq + mid_freq + high_freq + 1.2) * 0.5;
        self.current_gust = raw_gust * self.user_speed_setting;
    }

    /// Computes the horizontal wind displacement wave at a given (x, z) field position.
    pub fn compute_wave_at(&self, x: f32, z_depth: f32, phase_offset: f32) -> f32 {
        let speed = self.user_speed_setting;
        let t = self.time_elapsed * speed;

        // Spatial wavelength parameters
        let wave1 = (x * 0.0035 - t * 2.2 + phase_offset).sin() * 0.65;
        let wave2 = (x * 0.0078 - t * 3.6 + z_depth * 2.0).sin() * 0.35;
        let micro = (t * 5.0 + phase_offset * 3.0).sin() * 0.12;

        let depth_damping = 0.65 + 0.35 * z_depth; // Foreground sways slightly more vigorously
        (wave1 + wave2 + micro) * (0.6 + self.current_gust * 0.5) * depth_damping
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wind_state_limits() {
        let mut wind = WindState::new();
        wind.set_speed(10.0);
        assert_eq!(wind.user_speed_setting, MAX_WIND_SPEED);
        wind.set_speed(0.01);
        assert_eq!(wind.user_speed_setting, MIN_WIND_SPEED);
    }

    #[test]
    fn test_wind_wave_bounds() {
        let mut wind = WindState::new();
        wind.update(1.0);
        let wave = wind.compute_wave_at(100.0, 0.5, 0.0);
        assert!(wave.abs() < 5.0);
    }
}
