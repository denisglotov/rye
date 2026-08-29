//! Touch / cursor wind brush interaction system.

use macroquad::prelude::*;

#[derive(Debug, Clone, Copy)]
pub struct WindImpulse {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub intensity: f32,
    pub max_life: f32,
    pub life: f32,
}

impl WindImpulse {
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, radius: f32, intensity: f32) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            radius,
            intensity,
            max_life: 0.8,
            life: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        self.life += dt;
        self.x += self.vx * dt * 0.5;
        self.y += self.vy * dt * 0.5;
        self.radius += dt * 30.0;
        self.life < self.max_life
    }

    pub fn sample_force_at(&self, px: f32, py: f32) -> f32 {
        let dx = px - self.x;
        let dy = py - self.y;
        let dist_sq = dx * dx + dy * dy;
        let r_sq = self.radius * self.radius;

        if dist_sq >= r_sq {
            return 0.0;
        }

        let dist = dist_sq.sqrt();
        let falloff = 1.0 - (dist / self.radius);
        let time_falloff = 1.0 - (self.life / self.max_life);

        // Positive force pushes stalks in velocity direction
        let dir_sign = if self.vx.abs() > 5.0 {
            self.vx.signum()
        } else {
            1.0
        };
        dir_sign * self.intensity * falloff * time_falloff
    }
}

pub struct TouchBrush {
    pub last_pos: Option<Vec2>,
    pub impulses: Vec<WindImpulse>,
}

impl Default for TouchBrush {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchBrush {
    pub fn new() -> Self {
        Self {
            last_pos: None,
            impulses: Vec::with_capacity(32),
        }
    }

    pub fn update(&mut self, dt: f32, is_active: bool, current_pos: Vec2) -> Option<f32> {
        let mut max_swipe_speed = None;

        if is_active {
            if let Some(prev) = self.last_pos {
                let delta = current_pos - prev;
                let dist = delta.length();
                let speed = dist / dt.max(0.001);

                if dist > 4.0 {
                    max_swipe_speed = Some((speed / 500.0).clamp(0.2, 1.5));
                    let intensity = (speed / 300.0).clamp(0.3, 2.0);

                    if self.impulses.len() >= 32 {
                        self.impulses.remove(0);
                    }

                    self.impulses.push(WindImpulse::new(
                        current_pos.x,
                        current_pos.y,
                        delta.x / dt.max(0.001),
                        delta.y / dt.max(0.001),
                        60.0 + intensity * 20.0,
                        intensity * 1.4,
                    ));
                }
            }
            self.last_pos = Some(current_pos);
        } else {
            self.last_pos = None;
        }

        // Retain active impulses
        self.impulses.retain_mut(|imp| imp.update(dt));
        max_swipe_speed
    }

    pub fn sample_perturbation_at(&self, px: f32, py: f32) -> f32 {
        self.impulses
            .iter()
            .map(|imp| imp.sample_force_at(px, py))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wind_impulse_lifecycle() {
        let mut imp = WindImpulse::new(100.0, 100.0, 50.0, 0.0, 40.0, 1.0);
        assert!(imp.sample_force_at(100.0, 100.0) > 0.0);
        assert_eq!(imp.sample_force_at(200.0, 200.0), 0.0);

        // Advance past lifetime
        assert!(!imp.update(1.0));
    }

    #[test]
    fn test_touch_brush_swiping() {
        let mut brush = TouchBrush::new();
        assert!(brush.impulses.is_empty());

        brush.update(0.016, true, vec2(100.0, 100.0));
        let speed = brush.update(0.016, true, vec2(130.0, 100.0));
        assert!(speed.is_some());
        assert_eq!(brush.impulses.len(), 1);

        let force = brush.sample_perturbation_at(125.0, 100.0);
        assert!(force > 0.0);
    }
}
