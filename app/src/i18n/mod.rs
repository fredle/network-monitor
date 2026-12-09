//! The app's text in every supported language. The language follows Windows'
//! display language unless the user picks one in Settings > General.
//!
//! Placeholders are written `{name}` and filled with [`fill`]. Phrases with a
//! count are worded so they read correctly for any number, because several of
//! these languages have more than two plural forms.
//!
//! Right-to-left and complex-script languages (Arabic, Hebrew, Hindi, Thai)
//! are left out: egui cannot shape them.

use serde::{Deserialize, Serialize};

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod nl;
mod pl;
mod pt;
mod ru;
mod tr;
mod zh_hans;
mod zh_hant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    En,
    De,
    Fr,
    Es,
    It,
    Pt,
    Nl,
    Pl,
    Tr,
    Ru,
    Ja,
    Ko,
    ZhHans,
    ZhHant,
}

impl Lang {
    pub const ALL: [Lang; 14] = [
        Lang::En,
        Lang::De,
        Lang::Fr,
        Lang::Es,
        Lang::It,
        Lang::Pt,
        Lang::Nl,
        Lang::Pl,
        Lang::Tr,
        Lang::Ru,
        Lang::Ja,
        Lang::Ko,
        Lang::ZhHans,
        Lang::ZhHant,
    ];

    /// The code `rate.rs` uses to pick its words.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::It => "it",
            Lang::Pt => "pt",
            Lang::Nl => "nl",
            Lang::Pl => "pl",
            Lang::Tr => "tr",
            Lang::Ru => "ru",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::ZhHans => "zh-Hans",
            Lang::ZhHant => "zh-Hant",
        }
    }

    /// Name for the language picker. East Asian names are in English because
    /// their glyphs are only loaded once that language is in use.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::It => "Italiano",
            Lang::Pt => "Português",
            Lang::Nl => "Nederlands",
            Lang::Pl => "Polski",
            Lang::Tr => "Türkçe",
            Lang::Ru => "Русский",
            Lang::Ja => "Japanese",
            Lang::Ko => "Korean",
            Lang::ZhHans => "Chinese (Simplified)",
            Lang::ZhHant => "Chinese (Traditional)",
        }
    }

    /// Windows font files that cover this language, best first, each with
    /// how far to shift its glyphs down (as a fraction of the font size) so
    /// they share a baseline with the Latin font. Empty means egui's
    /// built-in fonts are enough.
    pub fn system_fonts(self) -> &'static [(&'static str, f32)] {
        match self {
            Lang::Ja => &[("YuGothM.ttc", 0.34), ("meiryo.ttc", 0.34), ("msgothic.ttc", 0.16)],
            Lang::Ko => &[("malgun.ttf", 0.16), ("gulim.ttc", 0.16)],
            Lang::ZhHans => &[("msyh.ttc", 0.10), ("simsun.ttc", 0.16)],
            Lang::ZhHant => &[("msjh.ttc", 0.10), ("mingliu.ttc", 0.16)],
            _ => &[],
        }
    }

    /// Maps a Windows locale name such as `pt-BR` or `zh-Hant-TW`.
    pub fn from_locale(locale: &str) -> Lang {
        let lower = locale.to_ascii_lowercase();
        let mut parts = lower.split(['-', '_']);
        let language = parts.next().unwrap_or("");
        let rest: Vec<&str> = parts.collect();
        match language {
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "es" => Lang::Es,
            "it" => Lang::It,
            "pt" => Lang::Pt,
            "nl" => Lang::Nl,
            "pl" => Lang::Pl,
            "tr" => Lang::Tr,
            "ru" => Lang::Ru,
            "ja" => Lang::Ja,
            "ko" => Lang::Ko,
            "zh" => {
                if rest.iter().any(|p| ["hant", "tw", "hk", "mo"].contains(p)) {
                    Lang::ZhHant
                } else {
                    Lang::ZhHans
                }
            }
            _ => Lang::En,
        }
    }

    /// The language Windows is displayed in.
    pub fn system() -> Lang {
        use windows::Win32::Globalization::GetUserDefaultLocaleName;
        let mut buffer = [0u16; 85];
        let len = unsafe { GetUserDefaultLocaleName(&mut buffer) };
        if len <= 1 {
            return Lang::En;
        }
        Lang::from_locale(&String::from_utf16_lossy(&buffer[..len as usize - 1]))
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &en::EN,
            Lang::De => &de::DE,
            Lang::Fr => &fr::FR,
            Lang::Es => &es::ES,
            Lang::It => &it::IT,
            Lang::Pt => &pt::PT,
            Lang::Nl => &nl::NL,
            Lang::Pl => &pl::PL,
            Lang::Tr => &tr::TR,
            Lang::Ru => &ru::RU,
            Lang::Ja => &ja::JA,
            Lang::Ko => &ko::KO,
            Lang::ZhHans => &zh_hans::ZH_HANS,
            Lang::ZhHant => &zh_hant::ZH_HANT,
        }
    }
}

/// The language in force: the user's pick, else Windows' display language.
pub fn effective(choice: Option<Lang>) -> Lang {
    choice.unwrap_or_else(Lang::system)
}

/// Fills `{key}` placeholders.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = template.to_owned();
    for (key, value) in values {
        text = text.replace(&format!("{{{key}}}"), value);
    }
    text
}

macro_rules! define_strings {
    ($($(#[$doc:meta])* $field:ident),* $(,)?) => {
        pub struct Strings {
            $($(#[$doc])* pub $field: &'static str,)*
        }

        impl Strings {
            /// Every text, for tests.
            #[cfg(test)]
            fn all(&self) -> Vec<&'static str> {
                vec![$(self.$field),*]
            }
        }
    };
}

define_strings! {
    // Tabs and status page
    tab_status,
    tab_settings,
    tab_about,
    connecting,
    l_band_channel,
    l_signal,
    l_rate,
    l_adapter,
    l_ping,
    l_drops,
    l_driver_events,
    l_roams_links,
    re_roaming,
    force_reroam,
    open_log,
    // About tab
    /// `{v}`
    version,
    updates,
    data,
    restart_update,
    check_updates,
    quit_app,
    // Update states
    upd_unavailable,
    upd_store,
    upd_idle,
    upd_checking,
    upd_latest,
    /// `{p}`
    upd_downloading,
    /// `{v}`
    upd_ready,
    /// `{e}`
    upd_failed,
    upd_portable,
    upd_no_source,
    // Ping and chart
    drop_word,
    no_wifi,
    starting_word,
    not_connected,
    collecting,
    /// `{min}` `{avg}` `{max}` `{drops}` `{total}`
    chart_hud,
    // Settings panel
    waiting_monitor,
    save,
    revert,
    reset_defaults,
    unsaved,
    saved,
    sec_ping,
    sec_wifi,
    sec_roaming,
    sec_driver,
    sec_history,
    sec_general,
    sec_updates,
    target,
    ping_every,
    timeout,
    warn_latency,
    warn_signal,
    refresh_link,
    scan_every,
    auto_roaming,
    auto_roaming_cb,
    only_below,
    stronger_by,
    target_min,
    confirm_scans,
    cooldown,
    max_roams,
    ssid_override,
    ssid_hint,
    note_roaming,
    watch_log,
    watch_cb,
    providers,
    check_every,
    note_driver,
    chart_window,
    max_samples,
    keep_logs,
    notifications,
    notifications_cb,
    startup,
    startup_cb,
    check_auto,
    check_auto_cb,
    install_auto,
    install_auto_cb,
    update_source,
    source_hint,
    language,
    language_auto,
    unit_min,
    unit_days,
    unit_h,
    unit_s,
    // Tray menu
    tray_show,
    tray_settings,
    tray_quit,
    /// `{v}`
    tray_restart_to,
    /// `{p}`
    tray_downloading,
    tray_store,
    // Notifications
    t_reroam,
    t_busy,
    /// `{n}`
    t_cooldown,
    t_no_wifi,
    t_failed,
    t_complete_title,
    /// `{bssid}` `{rssi}`
    t_complete,
    t_waiting,
    t_driver,
    /// `{n}` `{total}`
    t_driver_body,
    /// `{e}`
    t_startup_failed,
    t_startup_blocked,
    t_running,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<String> {
        let mut found: Vec<String> = text
            .match_indices('{')
            .filter_map(|(start, _)| {
                let end = text[start..].find('}')?;
                Some(text[start..start + end + 1].to_owned())
            })
            .collect();
        found.sort();
        found
    }

    #[test]
    fn every_language_keeps_the_english_placeholders_and_has_no_empty_text() {
        let english = en::EN.all();
        for lang in Lang::ALL {
            let texts = lang.strings().all();
            assert_eq!(texts.len(), english.len());
            for (index, text) in texts.iter().enumerate() {
                assert!(!text.trim().is_empty(), "{lang:?} text {index} is empty");
                assert_eq!(placeholders(text), placeholders(english[index]), "{lang:?} text {index}: {text}");
            }
        }
    }

    #[test]
    fn locales_map_to_languages() {
        for (locale, lang) in [
            ("en-GB", Lang::En),
            ("de-AT", Lang::De),
            ("pt-BR", Lang::Pt),
            ("zh-CN", Lang::ZhHans),
            ("zh-Hans-SG", Lang::ZhHans),
            ("zh-TW", Lang::ZhHant),
            ("zh-Hant-HK", Lang::ZhHant),
            ("ja-JP", Lang::Ja),
            ("ru-RU", Lang::Ru),
            ("sv-SE", Lang::En),
            ("", Lang::En),
        ] {
            assert_eq!(Lang::from_locale(locale), lang, "{locale}");
        }
    }

    #[test]
    fn fill_replaces_placeholders() {
        assert_eq!(fill("{a} and {b}", &[("a", "1"), ("b", "2")]), "1 and 2");
    }

    #[test]
    fn a_chosen_language_beats_the_system_one() {
        assert_eq!(effective(Some(Lang::Ja)), Lang::Ja);
    }
}
