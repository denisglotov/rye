//! Internationalization (i18n) module supporting 8 languages.

pub mod detector;
#[cfg(test)]
mod tests;

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PresetsStrings {
    pub sunset: String,
    pub night: String,
    pub dawn: String,
    pub afternoon: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HudStrings {
    pub time_of_day: String,
    pub wind_speed: String,
    pub sound: String,
    pub sound_on: String,
    pub sound_off: String,
    pub language: String,
    pub zen_mode: String,
    pub zen_hint: String,
    pub about: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AboutModalStrings {
    pub title: String,
    pub description: String,
    pub close: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LocaleStrings {
    pub locale: String,
    pub language_name: String,
    pub app_title: String,
    pub tagline: String,
    pub presets: PresetsStrings,
    pub hud: HudStrings,
    pub about_modal: AboutModalStrings,
}

pub const LOCALES_RAW_JSON: &[&str] = &[
    include_str!("../../assets/locales/en-US.json"),
    include_str!("../../assets/locales/fr-FR.json"),
    include_str!("../../assets/locales/de-DE.json"),
    include_str!("../../assets/locales/es-ES.json"),
    include_str!("../../assets/locales/ru-RU.json"),
    include_str!("../../assets/locales/ja-JP.json"),
    include_str!("../../assets/locales/ko-KR.json"),
    include_str!("../../assets/locales/zh-CN.json"),
];

static LOCALES: OnceLock<Vec<LocaleStrings>> = OnceLock::new();

fn load_all_locales() -> Vec<LocaleStrings> {
    LOCALES_RAW_JSON
        .iter()
        .map(|raw| serde_json::from_str(raw).expect("Failed to deserialize embedded locale JSON"))
        .collect()
}

/// Returns the slice of all embedded locale translations.
pub fn get_locales_list() -> &'static [LocaleStrings] {
    LOCALES.get_or_init(load_all_locales).as_slice()
}

/// Normalizes locale tags with various separators ('-', '_', '+') to lowercased hyphenated format.
/// e.g. "pt_BR", "pt+BR", "PT-BR" -> "pt-br"
pub fn normalize_locale_tag(tag: &str) -> String {
    tag.trim().replace(['_', '+'], "-").to_ascii_lowercase()
}

/// Resolves a requested locale tag against available translations.
/// 1. Exact normalized match (e.g. "ru-ru" matches "ru-RU", "ja-jp" matches "ja-JP")
/// 2. Shorthand alias match (e.g. "jp" -> "ja", "cn" -> "zh", "kr" -> "ko")
/// 3. Language prefix match (e.g. "ru" or "ru-kz" matches "ru-RU", "ja" matches "ja-JP", "zh-hans" matches "zh-CN")
/// 4. Fallback to default English ("en-US")
pub fn resolve_locale(tag: &str) -> &'static LocaleStrings {
    let locales = get_locales_list();
    let norm = normalize_locale_tag(tag);
    let raw_prefix = norm.split('-').next().unwrap_or("");
    let base_lang = match raw_prefix {
        "jp" => "ja",
        "cn" => "zh",
        "kr" => "ko",
        other => other,
    };

    locales
        .iter()
        .find(|l| normalize_locale_tag(&l.locale) == norm)
        .or_else(|| {
            (!base_lang.is_empty()).then(|| {
                locales.iter().find(|l| {
                    normalize_locale_tag(&l.locale)
                        .split('-')
                        .next()
                        .is_some_and(|prefix| prefix == base_lang)
                })
            })?
        })
        .unwrap_or(&locales[0])
}
