//! Particle simulation for drifting rye seeds, pollen, and glowing night fireflies.

use crate::config::MAX_PARTICLES;
use crate::environment::time_of_day::AtmosphereData;
use crate::environment::weather::WindState;
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleType {
    Seed,
    Firefly,
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub alpha: f32,
    pub phase: f32,
    pub ptype: ParticleType,
    pub life: f32,
    pub max_life: f32,
}

pub struct ParticleSystem {
    particles: Vec<Particle>,
    spawn_timer: f32,
}

impl Default for ParticleSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleSystem {
    pub fn new() -> Self {
        let mut sys = Self {
            particles: Vec::with_capacity(MAX_PARTICLES),
            spawn_timer: 0.0,
        };

        // Pre-populate with random particles
        for _ in 0..MAX_PARTICLES / 2 {
            sys.spawn_particle(800.0, 600.0, 300.0, 0.0);
        }
        sys
    }

    fn spawn_particle(&mut self, sw: f32, sh: f32, horizon_y: f32, firefly_prob: f32) {
        if self.particles.len() >= MAX_PARTICLES {
            return;
        }

        let is_firefly = rand::gen_range(0.0, 1.0) < firefly_prob;
        let y_min = horizon_y - 80.0;
        let y_max = sh - 40.0;

        let ptype = if is_firefly {
            ParticleType::Firefly
        } else {
            ParticleType::Seed
        };

        let max_life = if is_firefly {
            rand::gen_range(6.0, 12.0)
        } else {
            rand::gen_range(4.0, 9.0)
        };

        self.particles.push(Particle {
            x: rand::gen_range(-20.0, sw),
            y: rand::gen_range(y_min, y_max),
            vx: if is_firefly {
                rand::gen_range(-15.0, 25.0)
            } else {
                rand::gen_range(40.0, 100.0)
            },
            vy: if is_firefly {
                rand::gen_range(-15.0, 15.0)
            } else {
                rand::gen_range(-20.0, 15.0)
            },
            size: if is_firefly {
                rand::gen_range(2.0, 3.5)
            } else {
                rand::gen_range(1.5, 3.0)
            },
            alpha: rand::gen_range(0.6, 0.95),
            phase: rand::gen_range(0.0, std::f32::consts::TAU),
            ptype,
            life: 0.0,
            max_life,
        });
    }

    pub fn update(
        &mut self,
        dt: f32,
        wind: &WindState,
        atmo: &AtmosphereData,
        sw: f32,
        sh: f32,
        horizon_y: f32,
    ) {
        self.spawn_timer += dt;
        if self.spawn_timer > 0.08 {
            self.spawn_timer = 0.0;
            self.spawn_particle(sw, sh, horizon_y, atmo.firefly_probability);
        }

        let wind_speed = wind.user_speed_setting * (0.8 + wind.current_gust * 0.4);

        self.particles.retain_mut(|p| {
            p.life += dt;
            if p.life >= p.max_life {
                return false;
            }

            p.phase += dt * 2.0;

            match p.ptype {
                ParticleType::Seed => {
                    // Drifts with wind and floats gently up and down
                    p.x += (p.vx * wind_speed + (p.phase * 0.8).cos() * 12.0) * dt;
                    p.y += (p.vy + (p.phase * 1.5).sin() * 18.0) * dt;
                }
                ParticleType::Firefly => {
                    // Hovering organic wander
                    p.x += ((p.phase * 1.2).sin() * 22.0 + wind_speed * 10.0) * dt;
                    p.y += ((p.phase * 0.9).cos() * 18.0 - 4.0) * dt;
                }
            }

            // Keep within visible bounds
            p.x < sw + 40.0 && p.y > horizon_y - 120.0 && p.y < sh + 40.0
        });
    }

    pub fn active_count(&self) -> usize {
        self.particles.len()
    }

    pub fn render(&self, atmo: &AtmosphereData, time: f32) {
        for p in &self.particles {
            let life_progress = p.life / p.max_life;
            let fade = (1.0 - (life_progress * 2.0 - 1.0).powi(2)).clamp(0.0, 1.0);

            match p.ptype {
                ParticleType::Seed => {
                    let col = Color::new(
                        atmo.stalk_tip_tint.r,
                        atmo.stalk_tip_tint.g,
                        atmo.stalk_tip_tint.b,
                        p.alpha * fade * 0.65,
                    );
                    draw_circle(p.x, p.y, p.size, col);
                    // Tiny whisker tail
                    draw_line(
                        p.x,
                        p.y,
                        p.x - p.size * 2.2,
                        p.y + p.size * 0.8,
                        1.0,
                        Color::new(col.r, col.g, col.b, col.a * 0.5),
                    );
                }
                ParticleType::Firefly => {
                    let glow_pulse = ((time * 3.5 + p.phase).sin() * 0.5 + 0.5).powi(2);
                    let col =
                        Color::new(0.75, 1.0, 0.45, p.alpha * fade * (0.4 + 0.6 * glow_pulse));

                    // Soft outer glow
                    draw_circle(
                        p.x,
                        p.y,
                        p.size * 2.8,
                        Color::new(col.r, col.g, col.b, col.a * 0.3),
                    );
                    // Core point
                    draw_circle(p.x, p.y, p.size * 1.1, col);
                }
            }
        }
    }
}
