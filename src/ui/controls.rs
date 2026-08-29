//! Interactive UI control widgets: buttons, sliders, and preset tabs.

use crate::environment::time_of_day::TimePreset;
use crate::i18n::LocaleStrings;
use crate::ui::font::FontManager;
use macroquad::prelude::*;

pub struct ControlsRenderer;

impl ControlsRenderer {
    /// Renders a preset pill button, returning true if clicked.
    pub fn draw_preset_button(
        font: &FontManager,
        label: &str,
        bounds: Rect,
        is_active: bool,
        alpha: f32,
    ) -> bool {
        let (mx, my) = mouse_position();
        let is_hover = bounds.contains(vec2(mx, my));

        let bg_col = if is_active {
            Color::new(0.88, 0.68, 0.28, alpha * 0.85)
        } else if is_hover {
            Color::new(0.35, 0.40, 0.50, alpha * 0.70)
        } else {
            Color::new(0.18, 0.22, 0.30, alpha * 0.55)
        };

        let border_col = if is_active {
            Color::new(1.0, 0.88, 0.55, alpha * 0.95)
        } else {
            Color::new(0.45, 0.52, 0.65, alpha * 0.40)
        };

        draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, bg_col);
        draw_rectangle_lines(bounds.x, bounds.y, bounds.w, bounds.h, 1.2, border_col);

        let text_col = if is_active {
            Color::new(0.08, 0.08, 0.12, alpha * 0.95)
        } else {
            Color::new(0.90, 0.94, 0.98, alpha * 0.85)
        };

        font.draw_text_centered(
            label,
            bounds.x + bounds.w * 0.5,
            bounds.y + bounds.h * 0.5,
            14.0,
            text_col,
        );

        is_hover && is_mouse_button_pressed(MouseButton::Left)
    }

    /// Renders an icon/text button (e.g. sound toggle, language, info).
    pub fn draw_action_button(font: &FontManager, label: &str, bounds: Rect, alpha: f32) -> bool {
        let (mx, my) = mouse_position();
        let is_hover = bounds.contains(vec2(mx, my));

        let bg_col = if is_hover {
            Color::new(0.32, 0.38, 0.48, alpha * 0.75)
        } else {
            Color::new(0.18, 0.22, 0.30, alpha * 0.55)
        };

        let border_col = Color::new(0.45, 0.52, 0.65, alpha * 0.40);

        draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, bg_col);
        draw_rectangle_lines(bounds.x, bounds.y, bounds.w, bounds.h, 1.2, border_col);

        let text_col = Color::new(0.92, 0.95, 0.98, alpha * 0.90);
        font.draw_text_centered(
            label,
            bounds.x + bounds.w * 0.5,
            bounds.y + bounds.h * 0.5,
            14.0,
            text_col,
        );

        is_hover && is_mouse_button_pressed(MouseButton::Left)
    }

    /// Renders an interactive slider returning the updated value `[min, max]`.
    pub fn draw_slider(
        font: &FontManager,
        label: &str,
        val: f32,
        min_max: (f32, f32),
        bounds: Rect,
        alpha: f32,
    ) -> (f32, bool) {
        let (min, max) = min_max;
        let mut new_val = val;
        let mut changed = false;

        let track_h = 4.0;
        let track_y = bounds.y + bounds.h * 0.65;
        let track_w = bounds.w - 20.0;
        let track_x = bounds.x + 10.0;

        // Label above track
        let label_col = Color::new(0.85, 0.88, 0.95, alpha * 0.85);
        font.draw_text_left(label, bounds.x + 10.0, bounds.y + 14.0, 13.0, label_col);

        // Track bar
        draw_rectangle(
            track_x,
            track_y - track_h * 0.5,
            track_w,
            track_h,
            Color::new(0.20, 0.25, 0.35, alpha * 0.6),
        );

        // Active fill bar
        let norm_val = ((val - min) / (max - min)).clamp(0.0, 1.0);
        let active_w = track_w * norm_val;
        draw_rectangle(
            track_x,
            track_y - track_h * 0.5,
            active_w,
            track_h,
            Color::new(0.85, 0.65, 0.25, alpha * 0.8),
        );

        // Thumb handle
        let thumb_x = track_x + active_w;
        let thumb_r = 7.0;

        let (mx, my) = mouse_position();
        let is_over = mx >= track_x - 10.0
            && mx <= track_x + track_w + 10.0
            && my >= bounds.y
            && my <= bounds.y + bounds.h;

        if is_over && is_mouse_button_down(MouseButton::Left) {
            let drag_norm = ((mx - track_x) / track_w).clamp(0.0, 1.0);
            new_val = min + drag_norm * (max - min);
            changed = true;
        }

        let thumb_col = if is_over {
            Color::new(1.0, 0.88, 0.45, alpha * 0.95)
        } else {
            Color::new(0.92, 0.75, 0.32, alpha * 0.90)
        };

        draw_circle(thumb_x, track_y, thumb_r, thumb_col);
        draw_circle_lines(
            thumb_x,
            track_y,
            thumb_r,
            1.2,
            Color::new(1.0, 1.0, 1.0, alpha * 0.8),
        );

        (new_val, changed)
    }

    /// Renders language selection modal/dropdown when open.
    pub fn draw_language_picker(
        font: &FontManager,
        current_locale: &LocaleStrings,
        all_locales: &'static [LocaleStrings],
        bounds: Rect,
        alpha: f32,
    ) -> Option<&'static LocaleStrings> {
        let item_h = 32.0;
        let total_h = item_h * all_locales.len() as f32 + 8.0;
        let picker_y = bounds.y - total_h - 6.0;

        let bg_col = Color::new(0.10, 0.13, 0.18, alpha * 0.95);
        let border_col = Color::new(0.85, 0.70, 0.40, alpha * 0.6);

        draw_rectangle(bounds.x, picker_y, bounds.w, total_h, bg_col);
        draw_rectangle_lines(bounds.x, picker_y, bounds.w, total_h, 1.5, border_col);

        let (mx, my) = mouse_position();
        let mut selected = None;

        for (idx, loc) in all_locales.iter().enumerate() {
            let row_y = picker_y + 4.0 + idx as f32 * item_h;
            let is_hover =
                mx >= bounds.x && mx <= bounds.x + bounds.w && my >= row_y && my <= row_y + item_h;
            let is_current = loc.locale == current_locale.locale;

            if is_current {
                draw_rectangle(
                    bounds.x + 2.0,
                    row_y,
                    bounds.w - 4.0,
                    item_h,
                    Color::new(0.85, 0.65, 0.25, alpha * 0.3),
                );
            } else if is_hover {
                draw_rectangle(
                    bounds.x + 2.0,
                    row_y,
                    bounds.w - 4.0,
                    item_h,
                    Color::new(0.35, 0.40, 0.50, alpha * 0.4),
                );
            }

            let text_col = if is_current {
                Color::new(1.0, 0.88, 0.45, alpha)
            } else {
                Color::new(0.92, 0.95, 0.98, alpha * 0.9)
            };

            font.draw_text_centered(
                &loc.language_name,
                bounds.x + bounds.w * 0.5,
                row_y + item_h * 0.5,
                13.0,
                text_col,
            );

            if is_hover && is_mouse_button_pressed(MouseButton::Left) {
                selected = Some(loc);
            }
        }

        selected
    }
}

pub fn get_preset_label(preset: TimePreset, loc: &LocaleStrings) -> &str {
    match preset {
        TimePreset::Dawn => &loc.presets.dawn,
        TimePreset::Afternoon => &loc.presets.afternoon,
        TimePreset::Sunset => &loc.presets.sunset,
        TimePreset::Night => &loc.presets.night,
    }
}
