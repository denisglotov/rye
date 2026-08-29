use super::*;

#[test]
fn test_all_locales_load_and_validate() {
    let locales = get_locales_list();
    assert_eq!(locales.len(), 8);

    for loc in locales {
        assert!(!loc.locale.is_empty());
        assert!(!loc.language_name.is_empty());
        assert!(!loc.app_title.is_empty());
        assert!(!loc.tagline.is_empty());

        // Presets
        assert!(!loc.presets.sunset.is_empty());
        assert!(!loc.presets.night.is_empty());
        assert!(!loc.presets.dawn.is_empty());
        assert!(!loc.presets.afternoon.is_empty());

        // HUD
        assert!(!loc.hud.time_of_day.is_empty());
        assert!(!loc.hud.wind_speed.is_empty());
        assert!(!loc.hud.sound.is_empty());
        assert!(!loc.hud.sound_on.is_empty());
        assert!(!loc.hud.sound_off.is_empty());
        assert!(!loc.hud.language.is_empty());
        assert!(!loc.hud.zen_mode.is_empty());
        assert!(!loc.hud.zen_hint.is_empty());
        assert!(!loc.hud.about.is_empty());

        // About Modal
        assert!(!loc.about_modal.title.is_empty());
        assert!(!loc.about_modal.description.is_empty());
        assert!(!loc.about_modal.close.is_empty());
    }
}

#[test]
fn test_locale_normalization_and_resolution() {
    assert_eq!(resolve_locale("ru-RU").locale, "ru-RU");
    assert_eq!(resolve_locale("ru_RU").locale, "ru-RU");
    assert_eq!(resolve_locale("ru+RU").locale, "ru-RU");
    assert_eq!(resolve_locale("RU").locale, "ru-RU");
    assert_eq!(resolve_locale("ru_KZ").locale, "ru-RU");

    assert_eq!(resolve_locale("es-ES").locale, "es-ES");
    assert_eq!(resolve_locale("es_MX").locale, "es-ES");
    assert_eq!(resolve_locale("es").locale, "es-ES");

    assert_eq!(resolve_locale("de-DE").locale, "de-DE");
    assert_eq!(resolve_locale("de_AT").locale, "de-DE");
    assert_eq!(resolve_locale("de").locale, "de-DE");

    assert_eq!(resolve_locale("fr-FR").locale, "fr-FR");
    assert_eq!(resolve_locale("fr_CA").locale, "fr-FR");
    assert_eq!(resolve_locale("fr").locale, "fr-FR");

    assert_eq!(resolve_locale("ja-JP").locale, "ja-JP");
    assert_eq!(resolve_locale("ja_JP").locale, "ja-JP");
    assert_eq!(resolve_locale("ja").locale, "ja-JP");
    assert_eq!(resolve_locale("jp").locale, "ja-JP");
    assert_eq!(resolve_locale("jp-JP").locale, "ja-JP");

    assert_eq!(resolve_locale("zh-CN").locale, "zh-CN");
    assert_eq!(resolve_locale("zh_CN").locale, "zh-CN");
    assert_eq!(resolve_locale("zh").locale, "zh-CN");
    assert_eq!(resolve_locale("cn").locale, "zh-CN");
    assert_eq!(resolve_locale("zh-hans").locale, "zh-CN");

    assert_eq!(resolve_locale("ko-KR").locale, "ko-KR");
    assert_eq!(resolve_locale("ko_KR").locale, "ko-KR");
    assert_eq!(resolve_locale("ko").locale, "ko-KR");
    assert_eq!(resolve_locale("kr").locale, "ko-KR");

    assert_eq!(resolve_locale("en-US").locale, "en-US");
    assert_eq!(resolve_locale("en_GB").locale, "en-US");
    assert_eq!(resolve_locale("en").locale, "en-US");

    // Unknown locale falls back to en-US
    assert_eq!(resolve_locale("it-IT").locale, "en-US");
    assert_eq!(resolve_locale("unknown").locale, "en-US");
}

#[test]
fn test_parse_cli_locale() {
    assert_eq!(
        detector::parse_cli_locale(["--lang", "ru-RU"]),
        Some("ru-RU".to_string())
    );
    assert_eq!(
        detector::parse_cli_locale(["-l", "es-ES"]),
        Some("es-ES".to_string())
    );
    assert_eq!(
        detector::parse_cli_locale(["--lang=de-DE"]),
        Some("de-DE".to_string())
    );
    assert_eq!(
        detector::parse_cli_locale(["--lang=fr"]),
        Some("fr".to_string())
    );
    assert_eq!(
        detector::parse_cli_locale(["--other", "val", "-l", "pt+BR"]),
        Some("pt+BR".to_string())
    );
    assert_eq!(detector::parse_cli_locale(["--other", "val"]), None);
}

#[test]
fn test_font_covers_all_locales() {
    let font_bytes = include_bytes!("../../assets/fonts/game_font.ttf");
    assert!(font_bytes.len() > 12);

    let num_tables = u16::from_be_bytes([font_bytes[4], font_bytes[5]]) as usize;
    let mut cmap_offset = None;
    for i in 0..num_tables {
        let offset = 12 + i * 16;
        let tag = &font_bytes[offset..offset + 4];
        if tag == b"cmap" {
            let off = u32::from_be_bytes([
                font_bytes[offset + 8],
                font_bytes[offset + 9],
                font_bytes[offset + 10],
                font_bytes[offset + 11],
            ]) as usize;
            cmap_offset = Some(off);
            break;
        }
    }
    let cmap_offset = cmap_offset.expect("game_font.ttf must have cmap table");
    let num_subtables =
        u16::from_be_bytes([font_bytes[cmap_offset + 2], font_bytes[cmap_offset + 3]]) as usize;

    let mut supported_chars = std::collections::HashSet::new();
    for i in 0..num_subtables {
        let sub_rec = cmap_offset + 4 + i * 8;
        let sub_off = cmap_offset
            + u32::from_be_bytes([
                font_bytes[sub_rec + 4],
                font_bytes[sub_rec + 5],
                font_bytes[sub_rec + 6],
                font_bytes[sub_rec + 7],
            ]) as usize;
        let fmt = u16::from_be_bytes([font_bytes[sub_off], font_bytes[sub_off + 1]]);
        if fmt == 4 {
            let seg_count =
                u16::from_be_bytes([font_bytes[sub_off + 6], font_bytes[sub_off + 7]]) as usize / 2;
            let end_codes_start = sub_off + 14;
            let start_codes_start = end_codes_start + seg_count * 2 + 2;
            for s in 0..seg_count {
                let end_code = u16::from_be_bytes([
                    font_bytes[end_codes_start + s * 2],
                    font_bytes[end_codes_start + s * 2 + 1],
                ]);
                let start_code = u16::from_be_bytes([
                    font_bytes[start_codes_start + s * 2],
                    font_bytes[start_codes_start + s * 2 + 1],
                ]);
                if start_code == 0xFFFF {
                    break;
                }
                for c in start_code..=end_code {
                    if let Some(ch) = char::from_u32(c as u32) {
                        supported_chars.insert(ch);
                    }
                }
            }
        }
    }

    for loc in get_locales_list() {
        let check_str = |field_name: &str, s: &str| {
            for c in s.chars() {
                if c != ' ' && c != '\n' && c != '\t' {
                    assert!(
                        supported_chars.contains(&c),
                        "Character '{}' (U+{:04X}) in {} [{}] missing from game_font.ttf",
                        c,
                        c as u32,
                        loc.locale,
                        field_name
                    );
                }
            }
        };

        check_str("language_name", &loc.language_name);
        check_str("app_title", &loc.app_title);
        check_str("tagline", &loc.tagline);
        check_str("presets.sunset", &loc.presets.sunset);
        check_str("presets.night", &loc.presets.night);
        check_str("presets.dawn", &loc.presets.dawn);
        check_str("presets.afternoon", &loc.presets.afternoon);
        check_str("hud.time_of_day", &loc.hud.time_of_day);
        check_str("hud.wind_speed", &loc.hud.wind_speed);
        check_str("hud.sound", &loc.hud.sound);
        check_str("hud.sound_on", &loc.hud.sound_on);
        check_str("hud.sound_off", &loc.hud.sound_off);
        check_str("hud.language", &loc.hud.language);
        check_str("hud.zen_mode", &loc.hud.zen_mode);
        check_str("hud.zen_hint", &loc.hud.zen_hint);
        check_str("hud.about", &loc.hud.about);
        check_str("about_modal.title", &loc.about_modal.title);
        check_str("about_modal.description", &loc.about_modal.description);
        check_str("about_modal.close", &loc.about_modal.close);
    }
}
