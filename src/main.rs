//! Rye - A Zen Field Simulation in Rust & Macroquad.

pub mod audio;
pub mod config;
pub mod environment;
pub mod i18n;
pub mod physics;
pub mod rye;
pub mod ui;

use audio::{AudioManager, SoundEffect};
use config::{DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH};
use environment::{sample_atmosphere, SkyRenderer, TimePreset, WindState};
use i18n::detector::detect_locale_tag;
use i18n::{resolve_locale, LocaleStrings};
use macroquad::prelude::*;
use physics::{ParticleSystem, TouchBrush};
use rye::RyeField;
use ui::HudManager;

fn window_conf() -> Conf {
    Conf {
        window_title: "Rye".to_string(),
        window_width: DEFAULT_WINDOW_WIDTH,
        window_height: DEFAULT_WINDOW_HEIGHT,
        high_dpi: true,
        fullscreen: false,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Detect system / browser / command-line locale
    let detected_tag = detect_locale_tag();
    let mut current_locale: &'static LocaleStrings = resolve_locale(&detected_tag);

    // Initialize simulation subsystems
    let sky = SkyRenderer::new();
    let field = RyeField::new();
    let mut wind = WindState::new();
    let mut brush = TouchBrush::new();
    let mut particles = ParticleSystem::new();
    let mut hud = HudManager::new();
    let mut audio = AudioManager::new();

    // Default to Golden Sunset for immediate visual warmth
    let mut time_progress: f32 = TimePreset::Sunset.to_progress();
    let mut target_time_progress: f32 = time_progress;

    let mut show_debug = false;
    let mut last_click_time: f32 = 0.0;

    loop {
        let dt = get_frame_time().clamp(0.001, 0.05);
        let current_time = get_time() as f32;
        let sw = screen_width();
        let sh = screen_height();
        let horizon_y = sh * 0.48;

        // Smooth time of day transition towards target
        let diff = (target_time_progress - time_progress).rem_euclid(1.0);
        let shortest_step = if diff > 0.5 { diff - 1.0 } else { diff };
        time_progress = (time_progress + shortest_step * (dt * 3.5).min(1.0)).rem_euclid(1.0);

        // Continuous subtle atmospheric progression
        target_time_progress = (target_time_progress + dt * 0.002).rem_euclid(1.0);

        let atmo = sample_atmosphere(time_progress);

        // Input & Wind Brush processing
        let (mx, my) = mouse_position();
        let is_pointer_active = is_mouse_button_down(MouseButton::Left)
            && !hud.about_modal.is_open
            && !hud.language_picker_open
            && (hud.fade_alpha < 0.2 || my < sh - 100.0);

        if let Some(swipe_speed) = brush.update(dt, is_pointer_active, vec2(mx, my)) {
            audio.trigger_rustle(swipe_speed, current_time);
        }

        // Keyboard shortcuts
        if is_key_pressed(KeyCode::Z) {
            hud.zen_mode = !hud.zen_mode;
        }
        if is_key_pressed(KeyCode::M) {
            audio.toggle_sound();
        }
        if is_key_pressed(KeyCode::Key1) {
            target_time_progress = TimePreset::Dawn.to_progress();
        }
        if is_key_pressed(KeyCode::Key2) {
            target_time_progress = TimePreset::Afternoon.to_progress();
        }
        if is_key_pressed(KeyCode::Key3) {
            target_time_progress = TimePreset::Sunset.to_progress();
        }
        if is_key_pressed(KeyCode::Key4) {
            target_time_progress = TimePreset::Night.to_progress();
        }
        if is_key_pressed(KeyCode::Space) {
            audio.play(SoundEffect::Chime, 0.7);
        }

        // Update physics, weather, and audio
        wind.update(dt);
        particles.update(dt, &wind, &atmo, sw, sh, horizon_y);
        audio.update_ambience(time_progress, current_time);
        hud.update(dt, sw, sh);

        // Clear screen with sky top color
        clear_background(atmo.sky_top);

        // 1. Sky & Celestial Lighting
        sky.render(&atmo, current_time, sw, sh, horizon_y);

        // 2. Swaying Rye Field (GPU Shader Pipeline)
        field.render(&rye::FieldRenderContext {
            wind: &wind,
            brush: &brush,
            atmo: &atmo,
            time: current_time,
            sw,
            sh,
            horizon_y,
        });

        // 3. Particle System (Floating Seeds / Fireflies)
        particles.render(&atmo, current_time);

        // 4. Zen HUD Overlay
        let actions = hud.render(
            current_locale,
            time_progress,
            wind.user_speed_setting,
            audio.sound_enabled,
            sw,
            sh,
        );

        // Handle HUD Action Responses
        if let Some(target_t) = actions.new_time_progress {
            target_time_progress = target_t;
            audio.play(SoundEffect::Click, 0.3);
        }
        if let Some(new_spd) = actions.new_wind_speed {
            wind.set_speed(new_spd);
            audio.update_wind_volume(0.2 + new_spd * 0.2);
        }
        if actions.toggle_audio {
            audio.toggle_sound();
            audio.play(SoundEffect::Click, 0.4);
        }
        if let Some(new_loc) = actions.new_locale {
            current_locale = new_loc;
            audio.play(SoundEffect::Click, 0.4);
        }
        if actions.toggle_zen {
            audio.play(SoundEffect::Chime, 0.5);
        }

        let double_clicked = if is_mouse_button_pressed(MouseButton::Left) {
            let clicked = (current_time - last_click_time) < 0.3;
            last_click_time = current_time;
            clicked
        } else {
            false
        };

        if is_key_pressed(KeyCode::F3) || double_clicked {
            show_debug = !show_debug;
            if show_debug {
                macroquad::telemetry::enable();
            } else {
                macroquad::telemetry::disable();
            }
        }

        if show_debug {
            #[cfg(any(target_os = "android", target_os = "ios"))]
            let scale = 2.0;
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let scale = 1.0;

            let mut y = 10.0 * scale;
            let info = unsafe { macroquad::window::get_internal_gl().quad_context.info() };
            let texts = [
                format!(
                    "FPS: {} ({} ms)",
                    get_fps(),
                    (get_frame_time() * 1000.0).round()
                ),
                format!("GPU: {}", info.gl_version_string),
                format!("Backend: {:?}", info.backend),
                format!("Draw Calls: {}", macroquad::telemetry::drawcalls().len()),
                format!("Particles: {}", particles.active_count()),
            ];

            let font_size = 16.0 * scale;
            let line_height = 20.0 * scale;
            let box_w = 260.0 * scale;
            let box_h = (line_height * texts.len() as f32) + (10.0 * scale);
            let pad_x = 10.0 * scale;

            draw_rectangle(
                sw - box_w - pad_x,
                5.0 * scale,
                box_w,
                box_h,
                Color::new(0.0, 0.0, 0.0, 0.5),
            );

            for t in texts.iter() {
                draw_text(
                    t,
                    sw - box_w - pad_x + 10.0 * scale,
                    y + font_size * 0.85,
                    font_size,
                    WHITE,
                );
                y += line_height;
            }
        }

        next_frame().await;
    }
}
