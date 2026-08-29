//! Audio subsystem managing ambient soundscapes, nature ambiance, and rustle triggers.

pub mod procedural;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    Click = 0,
    RustleSoft = 1,
    RustleGust = 2,
    Chime = 3,
    DawnBirds = 4,
    NightCrickets = 5,
}

pub struct AudioManager {
    pub sound_enabled: bool,
    pub master_volume: f32,
    pub wind_volume: f32,
    last_rustle_time: f32,
    last_ambience_time: f32,
}

impl Default for AudioManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioManager {
    pub fn new() -> Self {
        Self {
            sound_enabled: true,
            master_volume: 0.8,
            wind_volume: 0.35,
            last_rustle_time: 0.0,
            last_ambience_time: 0.0,
        }
    }

    pub fn toggle_sound(&mut self) {
        self.sound_enabled = !self.sound_enabled;
        self.update_wind_volume(if self.sound_enabled {
            self.wind_volume
        } else {
            0.0
        });
    }

    pub fn play(&mut self, sfx: SoundEffect, volume: f32) {
        if !self.sound_enabled {
            return;
        }
        let eff_vol = (volume * self.master_volume).clamp(0.0, 1.0);

        #[cfg(target_arch = "wasm32")]
        {
            #[link(wasm_import_module = "env")]
            extern "C" {
                fn rye_play_sound(sound_id: i32, volume: f32);
            }
            unsafe {
                rye_play_sound(sfx as i32, eff_vol);
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (sfx, eff_vol);
            // Native audio playback can be hooked here or via procedural synthesis
        }
    }

    pub fn update_wind_volume(&mut self, target_vol: f32) {
        self.wind_volume = target_vol;
        let eff_vol = if self.sound_enabled {
            (self.wind_volume * self.master_volume).clamp(0.0, 1.0)
        } else {
            0.0
        };

        #[cfg(target_arch = "wasm32")]
        {
            #[link(wasm_import_module = "env")]
            extern "C" {
                fn rye_set_wind_volume(vol: f32);
            }
            unsafe {
                rye_set_wind_volume(eff_vol);
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = eff_vol;
        }
    }

    /// Trigger rustle audio when wind or touch moves rye stalks vigorously.
    pub fn trigger_rustle(&mut self, intensity: f32, current_time: f32) {
        if !self.sound_enabled || current_time - self.last_rustle_time < 0.18 {
            return;
        }
        self.last_rustle_time = current_time;
        if intensity > 0.6 {
            self.play(SoundEffect::RustleGust, intensity * 0.9);
        } else {
            self.play(SoundEffect::RustleSoft, (intensity * 1.2).min(0.8));
        }
    }

    /// Trigger ambient background sounds depending on time of day.
    pub fn update_ambience(&mut self, time_of_day_progress: f32, current_time: f32) {
        if !self.sound_enabled || current_time - self.last_ambience_time < 8.0 {
            return;
        }

        // 0.0 = Dawn, 0.25 = Afternoon, 0.5 = Sunset, 0.75 = Night
        let is_dawn = (0.9..=1.0).contains(&time_of_day_progress)
            || (0.0..=0.15).contains(&time_of_day_progress);
        let is_night = (0.65..=0.9).contains(&time_of_day_progress);

        if is_dawn {
            self.last_ambience_time = current_time;
            self.play(SoundEffect::DawnBirds, 0.45);
        } else if is_night {
            self.last_ambience_time = current_time;
            self.play(SoundEffect::NightCrickets, 0.5);
        }
    }
}
