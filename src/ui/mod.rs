//! Zen HUD overlay, auto-fade controller, and user interface.

pub mod controls;
pub mod font;
pub mod modal;

use crate::config::UI_INACTIVITY_FADE_SECONDS;
use crate::environment::time_of_day::TimePreset;
use crate::i18n::{get_locales_list, LocaleStrings};
use crate::ui::controls::{get_preset_label, ControlsRenderer};
use crate::ui::font::FontManager;
use crate::ui::modal::AboutModal;
use macroquad::prelude::*;

pub struct HudManager {
    pub font: FontManager,
    pub about_modal: AboutModal,
    pub zen_mode: bool,
    pub language_picker_open: bool,
    pub inactivity_timer: f32,
    pub fade_alpha: f32,
    last_mouse_pos: Vec2,
}

impl Default for HudManager {
    fn default() -> Self {
        Self::new()
    }
}

pub struct HudActions {
    pub new_preset: Option<TimePreset>,
    pub new_time_progress: Option<f32>,
    pub new_wind_speed: Option<f32>,
    pub toggle_audio: bool,
    pub new_locale: Option<&'static LocaleStrings>,
    pub toggle_zen: bool,
}

impl HudManager {
    pub fn new() -> Self {
        Self {
            font: FontManager::new(),
            about_modal: AboutModal::new(),
            zen_mode: false,
            language_picker_open: false,
            inactivity_timer: 0.0,
            fade_alpha: 1.0,
            last_mouse_pos: vec2(0.0, 0.0),
        }
    }

    pub fn update(&mut self, dt: f32, sw: f32, sh: f32) {
        let (mx, my) = mouse_position();
        let cur_mouse = vec2(mx, my);

        let mouse_moved = (cur_mouse - self.last_mouse_pos).length() > 2.0;
        let mouse_down = is_mouse_button_down(MouseButton::Left);
        let key_pressed = get_last_key_pressed().is_some();

        if mouse_moved || mouse_down || key_pressed {
            self.inactivity_timer = 0.0;
            self.last_mouse_pos = cur_mouse;
        } else {
            self.inactivity_timer += dt;
        }

        self.about_modal.update(dt);

        // Compute target HUD alpha
        let target_alpha = if self.about_modal.is_open || self.language_picker_open {
            1.0
        } else if self.zen_mode || self.inactivity_timer > UI_INACTIVITY_FADE_SECONDS {
            0.0
        } else {
            1.0
        };

        let fade_speed = if target_alpha > self.fade_alpha {
            12.0
        } else {
            3.5
        };
        self.fade_alpha += (target_alpha - self.fade_alpha) * (dt * fade_speed).min(1.0);
        let _ = (sw, sh);
    }

    pub fn render(
        &mut self,
        locale: &'static LocaleStrings,
        current_time_progress: f32,
        current_wind_speed: f32,
        sound_enabled: bool,
        sw: f32,
        sh: f32,
    ) -> HudActions {
        let mut actions = HudActions {
            new_preset: None,
            new_time_progress: None,
            new_wind_speed: None,
            toggle_audio: false,
            new_locale: None,
            toggle_zen: false,
        };

        // Render About Modal if active
        if self.about_modal.render(&self.font, locale, sw, sh) {
            return actions;
        }

        if self.fade_alpha < 0.02 {
            // Render minimal zen touch hint when in zen mode and user taps
            if self.zen_mode && self.inactivity_timer < 2.0 {
                let hint_alpha = (1.0 - self.inactivity_timer / 2.0).clamp(0.0, 1.0) * 0.6;
                self.font.draw_text_centered(
                    &locale.hud.zen_hint,
                    sw * 0.5,
                    sh - 30.0,
                    13.0,
                    Color::new(1.0, 1.0, 1.0, hint_alpha),
                );
            }
            return actions;
        }

        let alpha = self.fade_alpha;

        // 1. Top Header (App title & Tagline)
        let header_y = 24.0;
        let title_col = Color::new(1.0, 0.92, 0.70, alpha * 0.95);
        let tagline_col = Color::new(0.85, 0.88, 0.95, alpha * 0.70);

        self.font
            .draw_text_left(&locale.app_title, 24.0, header_y + 14.0, 22.0, title_col);
        self.font
            .draw_text_left(&locale.tagline, 24.0, header_y + 36.0, 13.0, tagline_col);

        // 2. Bottom Control Dock
        let dock_w = (sw - 40.0).clamp(320.0, 780.0);
        let dock_h = 72.0;
        let dock_x = (sw - dock_w) * 0.5;
        let dock_y = sh - dock_h - 18.0;

        // Dock background plate
        let dock_bg = Color::new(0.08, 0.11, 0.16, alpha * 0.82);
        let dock_border = Color::new(0.85, 0.70, 0.40, alpha * 0.45);
        draw_rectangle(dock_x, dock_y, dock_w, dock_h, dock_bg);
        draw_rectangle_lines(dock_x, dock_y, dock_w, dock_h, 1.2, dock_border);

        // Layout child controls inside dock
        let current_preset = TimePreset::from_progress(current_time_progress);

        // Section A: Presets (Dawn, Afternoon, Sunset, Night)
        let preset_btn_w = ((dock_w * 0.42) / 4.0 - 4.0).clamp(52.0, 80.0);
        let preset_btn_h = 32.0;
        let preset_start_x = dock_x + 10.0;
        let preset_y = dock_y + (dock_h - preset_btn_h) * 0.5;

        for (i, &preset) in TimePreset::ALL.iter().enumerate() {
            let px = preset_start_x + i as f32 * (preset_btn_w + 4.0);
            let is_act = preset == current_preset;
            let label = get_preset_label(preset, locale);

            if ControlsRenderer::draw_preset_button(
                &self.font,
                label,
                Rect::new(px, preset_y, preset_btn_w, preset_btn_h),
                is_act,
                alpha,
            ) {
                actions.new_preset = Some(preset);
                actions.new_time_progress = Some(preset.to_progress());
            }
        }

        // Section B: Wind Slider
        let slider_x = preset_start_x + 4.0 * (preset_btn_w + 4.0) + 12.0;
        let slider_w = (dock_w * 0.28).clamp(80.0, 160.0);
        let slider_h = 44.0;
        let slider_y = dock_y + (dock_h - slider_h) * 0.5;

        let (new_spd, changed_spd) = ControlsRenderer::draw_slider(
            &self.font,
            &locale.hud.wind_speed,
            current_wind_speed,
            (0.2, 2.5),
            Rect::new(slider_x, slider_y, slider_w, slider_h),
            alpha,
        );
        if changed_spd {
            actions.new_wind_speed = Some(new_spd);
        }

        // Section C: Action Buttons (Audio, Language, Zen, Info)
        let action_btn_w = 40.0;
        let action_btn_h = 32.0;
        let action_spacing = 6.0;
        let right_actions_x = dock_x + dock_w - (action_btn_w * 4.0 + action_spacing * 3.0 + 10.0);
        let action_y = dock_y + (dock_h - action_btn_h) * 0.5;

        // 1. Audio Toggle
        let audio_label = if sound_enabled { "🔊" } else { "🔇" };
        if ControlsRenderer::draw_action_button(
            &self.font,
            audio_label,
            Rect::new(right_actions_x, action_y, action_btn_w, action_btn_h),
            alpha,
        ) {
            actions.toggle_audio = true;
        }

        // 2. Language Picker Toggle
        let lang_x = right_actions_x + action_btn_w + action_spacing;
        let lang_code = locale
            .locale
            .split('-')
            .next()
            .unwrap_or("EN")
            .to_uppercase();
        if ControlsRenderer::draw_action_button(
            &self.font,
            &lang_code,
            Rect::new(lang_x, action_y, action_btn_w, action_btn_h),
            alpha,
        ) {
            self.language_picker_open = !self.language_picker_open;
        }

        // Render Language Picker popup if open
        if self.language_picker_open {
            let all_locs = get_locales_list();
            if let Some(chosen_loc) = ControlsRenderer::draw_language_picker(
                &self.font,
                locale,
                all_locs,
                Rect::new(lang_x - 40.0, dock_y, 120.0, 0.0),
                alpha,
            ) {
                actions.new_locale = Some(chosen_loc);
                self.language_picker_open = false;
            }
        }

        // 3. Zen Mode Toggle
        let zen_x = lang_x + action_btn_w + action_spacing;
        if ControlsRenderer::draw_action_button(
            &self.font,
            "☯",
            Rect::new(zen_x, action_y, action_btn_w, action_btn_h),
            alpha,
        ) {
            self.zen_mode = !self.zen_mode;
            actions.toggle_zen = true;
        }

        // 4. About Info Modal Toggle
        let info_x = zen_x + action_btn_w + action_spacing;
        if ControlsRenderer::draw_action_button(
            &self.font,
            "ℹ",
            Rect::new(info_x, action_y, action_btn_w, action_btn_h),
            alpha,
        ) {
            self.about_modal.toggle();
        }

        actions
    }
}
