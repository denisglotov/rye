//! About / Zen Information Modal dialog.

use crate::i18n::LocaleStrings;
use crate::ui::font::FontManager;
use macroquad::prelude::*;

pub struct AboutModal {
    pub is_open: bool,
    anim_progress: f32,
}

impl Default for AboutModal {
    fn default() -> Self {
        Self::new()
    }
}

impl AboutModal {
    pub fn new() -> Self {
        Self {
            is_open: false,
            anim_progress: 0.0,
        }
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn update(&mut self, dt: f32) {
        let target = if self.is_open { 1.0 } else { 0.0 };
        self.anim_progress += (target - self.anim_progress) * (dt * 12.0).min(1.0);
    }

    pub fn render(&mut self, font: &FontManager, locale: &LocaleStrings, sw: f32, sh: f32) -> bool {
        if self.anim_progress < 0.01 {
            return false;
        }

        let alpha = self.anim_progress;
        let mut clicked_close = false;

        // 1. Semi-transparent backdrop
        let backdrop_col = Color::new(0.02, 0.04, 0.08, alpha * 0.75);
        draw_rectangle(0.0, 0.0, sw, sh, backdrop_col);

        // Click outside closes modal
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let modal_w = (sw * 0.85).clamp(300.0, 480.0);
            let modal_h = 280.0;
            let modal_x = (sw - modal_w) * 0.5;
            let modal_y = (sh - modal_h) * 0.5;

            if mx < modal_x || mx > modal_x + modal_w || my < modal_y || my > modal_y + modal_h {
                self.is_open = false;
                clicked_close = true;
            }
        }

        // 2. Modal card
        let modal_w = (sw * 0.85).clamp(300.0, 480.0);
        let modal_h = 280.0;
        let modal_x = (sw - modal_w) * 0.5;
        let modal_y = (sh - modal_h) * 0.5 + (1.0 - alpha) * 20.0;

        // Shadow & Card background
        let card_bg = Color::new(0.10, 0.13, 0.18, alpha * 0.95);
        let border_col = Color::new(0.85, 0.70, 0.40, alpha * 0.5);

        draw_rectangle(modal_x, modal_y, modal_w, modal_h, card_bg);
        draw_rectangle_lines(modal_x, modal_y, modal_w, modal_h, 1.5, border_col);

        // Title
        let title_col = Color::new(1.0, 0.90, 0.65, alpha);
        font.draw_text_centered(
            &locale.about_modal.title,
            modal_x + modal_w * 0.5,
            modal_y + 40.0,
            24.0,
            title_col,
        );

        // Tagline / Description
        let desc_col = Color::new(0.85, 0.88, 0.92, alpha * 0.9);
        self.draw_wrapped_text(
            font,
            &locale.about_modal.description,
            Rect::new(modal_x + 24.0, modal_y + 80.0, modal_w - 48.0, 0.0),
            16.0,
            desc_col,
        );

        // Close Button
        let btn_w = 120.0;
        let btn_h = 38.0;
        let btn_x = modal_x + (modal_w - btn_w) * 0.5;
        let btn_y = modal_y + modal_h - 56.0;

        let (mx, my) = mouse_position();
        let is_hover = mx >= btn_x && mx <= btn_x + btn_w && my >= btn_y && my <= btn_y + btn_h;

        let btn_bg = if is_hover {
            Color::new(0.85, 0.65, 0.30, alpha * 0.85)
        } else {
            Color::new(0.70, 0.52, 0.25, alpha * 0.65)
        };

        draw_rectangle(btn_x, btn_y, btn_w, btn_h, btn_bg);
        draw_rectangle_lines(
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            1.2,
            Color::new(1.0, 0.85, 0.55, alpha * 0.8),
        );

        let btn_text_col = Color::new(1.0, 1.0, 1.0, alpha);
        font.draw_text_centered(
            &locale.about_modal.close,
            btn_x + btn_w * 0.5,
            btn_y + btn_h * 0.5,
            16.0,
            btn_text_col,
        );

        if is_hover && is_mouse_button_pressed(MouseButton::Left) {
            self.is_open = false;
            clicked_close = true;
        }

        clicked_close
    }

    fn draw_wrapped_text(
        &self,
        font: &FontManager,
        text: &str,
        bounds: Rect,
        font_size: f32,
        color: Color,
    ) {
        let mut cur_y = bounds.y;
        let line_height = font_size * 1.45;
        let max_width = bounds.w;
        let x = bounds.x;

        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            // For languages without space-separated words (CJK), wrap by character width
            let mut line = String::new();
            for ch in text.chars() {
                line.push(ch);
                if font.measure(&line, font_size).width > max_width {
                    line.pop();
                    font.draw_text_left(&line, x, cur_y, font_size, color);
                    cur_y += line_height;
                    line.clear();
                    line.push(ch);
                }
            }
            if !line.is_empty() {
                font.draw_text_left(&line, x, cur_y, font_size, color);
            }
            return;
        }

        let mut current_line = String::new();
        for word in words {
            let test_line = if current_line.is_empty() {
                word.to_string()
            } else {
                format!("{} {}", current_line, word)
            };

            if font.measure(&test_line, font_size).width > max_width {
                font.draw_text_left(&current_line, x, cur_y, font_size, color);
                cur_y += line_height;
                current_line = word.to_string();
            } else {
                current_line = test_line;
            }
        }

        if !current_line.is_empty() {
            font.draw_text_left(&current_line, x, cur_y, font_size, color);
        }
    }
}
