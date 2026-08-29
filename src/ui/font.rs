//! TrueType font loading and text layout helper.

use macroquad::prelude::*;

pub const EMBEDDED_FONT_DATA: &[u8] = include_bytes!("../../assets/fonts/game_font.ttf");

pub struct FontManager {
    pub font: Option<Font>,
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

impl FontManager {
    pub fn new() -> Self {
        let font = load_ttf_font_from_bytes(EMBEDDED_FONT_DATA).ok();
        Self { font }
    }

    pub fn draw_text_centered(&self, text: &str, x: f32, y: f32, font_size: f32, color: Color) {
        let params = TextParams {
            font: self.font.as_ref(),
            font_size: font_size as u16,
            color,
            ..Default::default()
        };

        let dims = measure_text(text, self.font.as_ref(), font_size as u16, 1.0);
        draw_text_ex(text, x - dims.width * 0.5, y + dims.height * 0.35, params);
    }

    pub fn draw_text_left(&self, text: &str, x: f32, y: f32, font_size: f32, color: Color) {
        let params = TextParams {
            font: self.font.as_ref(),
            font_size: font_size as u16,
            color,
            ..Default::default()
        };
        draw_text_ex(text, x, y, params);
    }

    pub fn measure(&self, text: &str, font_size: f32) -> TextDimensions {
        measure_text(text, self.font.as_ref(), font_size as u16, 1.0)
    }
}
