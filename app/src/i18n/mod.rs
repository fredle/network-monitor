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

    /// The "What would make this better?" box in this language (src/feedback.rs).
    pub fn feedback_texts(self) -> crate::feedback::Texts {
        use crate::feedback::Texts;
        match self {
            Lang::En => Texts::ENGLISH,
            Lang::De => Texts {
                link: "Was würde die App besser machen?",
                title: "Was würde die App besser machen?",
                intro: "Fehlt etwas, ist etwas unklar oder störend? Sagen Sie es dem Entwickler. Gesendet werden nur Ihre Nachricht, Name und Version der App und „Windows“, nie Ihr Name oder Ihre E-Mail-Adresse.",
                hint: "Besser wäre es, wenn ...",
                send: "Senden",
                sending: "Wird gesendet ...",
                cancel: "Abbrechen",
                close: "Schließen",
                thanks: "Vielen Dank. Jede Nachricht wird gelesen.",
                failed: "Senden fehlgeschlagen. Prüfen Sie Ihre Verbindung und versuchen Sie es erneut.",
            },
            Lang::Fr => Texts {
                link: "Qu'est-ce qui rendrait l'application meilleure ?",
                title: "Qu'est-ce qui rendrait l'application meilleure ?",
                intro: "Quelque chose manque, est déroutant ou agaçant ? Dites-le au développeur. Seuls votre message, le nom et la version de l'application et « Windows » sont envoyés, jamais votre nom ni votre adresse e-mail.",
                hint: "Ce serait mieux si...",
                send: "Envoyer",
                sending: "Envoi...",
                cancel: "Annuler",
                close: "Fermer",
                thanks: "Merci. Chaque message est lu.",
                failed: "Échec de l'envoi. Vérifiez votre connexion et réessayez.",
            },
            Lang::Es => Texts {
                link: "¿Qué haría mejor esta aplicación?",
                title: "¿Qué haría mejor esta aplicación?",
                intro: "¿Falta algo, hay algo confuso o molesto? Cuénteselo al desarrollador. Solo se envían su mensaje, el nombre y la versión de la aplicación y «Windows», nunca su nombre ni su correo electrónico.",
                hint: "Sería mejor si...",
                send: "Enviar",
                sending: "Enviando...",
                cancel: "Cancelar",
                close: "Cerrar",
                thanks: "Gracias. Se leen todos los mensajes.",
                failed: "No se pudo enviar. Compruebe su conexión e inténtelo de nuevo.",
            },
            Lang::It => Texts {
                link: "Cosa renderebbe l'app migliore?",
                title: "Cosa renderebbe l'app migliore?",
                intro: "Manca qualcosa, c'è qualcosa di poco chiaro o fastidioso? Lo dica allo sviluppatore. Vengono inviati solo il messaggio, il nome e la versione dell'app e «Windows», mai il nome o l'indirizzo email.",
                hint: "Sarebbe meglio se...",
                send: "Invia",
                sending: "Invio in corso...",
                cancel: "Annulla",
                close: "Chiudi",
                thanks: "Grazie. Ogni messaggio viene letto.",
                failed: "Invio non riuscito. Controlli la connessione e riprovi.",
            },
            Lang::Pt => Texts {
                link: "O que tornaria o aplicativo melhor?",
                title: "O que tornaria o aplicativo melhor?",
                intro: "Falta algo, algo está confuso ou incomoda? Conte ao desenvolvedor. Só são enviados a sua mensagem, o nome e a versão do aplicativo e «Windows», nunca o seu nome ou e-mail.",
                hint: "Seria melhor se...",
                send: "Enviar",
                sending: "Enviando...",
                cancel: "Cancelar",
                close: "Fechar",
                thanks: "Obrigado. Todas as mensagens são lidas.",
                failed: "Não foi possível enviar. Verifique a sua conexão e tente novamente.",
            },
            Lang::Nl => Texts {
                link: "Wat zou de app beter maken?",
                title: "Wat zou de app beter maken?",
                intro: "Mist er iets, is iets onduidelijk of irritant? Laat het de ontwikkelaar weten. Alleen uw bericht, de naam en versie van de app en “Windows” worden verzonden, nooit uw naam of e-mailadres.",
                hint: "Het zou beter zijn als...",
                send: "Verzenden",
                sending: "Bezig met verzenden...",
                cancel: "Annuleren",
                close: "Sluiten",
                thanks: "Bedankt. Elk bericht wordt gelezen.",
                failed: "Verzenden mislukt. Controleer uw verbinding en probeer het opnieuw.",
            },
            Lang::Pl => Texts {
                link: "Co ulepszyłoby tę aplikację?",
                title: "Co ulepszyłoby tę aplikację?",
                intro: "Czegoś brakuje, coś jest niejasne lub irytujące? Napisz o tym twórcy aplikacji. Wysyłane są tylko wiadomość, nazwa i wersja aplikacji oraz „Windows”, nigdy imię, nazwisko ani adres e-mail.",
                hint: "Byłoby lepiej, gdyby...",
                send: "Wyślij",
                sending: "Wysyłanie...",
                cancel: "Anuluj",
                close: "Zamknij",
                thanks: "Dziękujemy. Czytamy każdą wiadomość.",
                failed: "Nie udało się wysłać. Sprawdź połączenie i spróbuj ponownie.",
            },
            Lang::Tr => Texts {
                link: "Bu uygulamayı ne daha iyi yapar?",
                title: "Bu uygulamayı ne daha iyi yapar?",
                intro: "Eksik, kafa karıştırıcı ya da can sıkıcı bir şey mi var? Geliştiriciye yazın. Yalnızca notunuz, uygulamanın adı ve sürümü ile “Windows” gönderilir; adınız veya e-posta adresiniz asla gönderilmez.",
                hint: "Şöyle olsa daha iyi olurdu...",
                send: "Gönder",
                sending: "Gönderiliyor...",
                cancel: "İptal",
                close: "Kapat",
                thanks: "Teşekkürler. Her not okunur.",
                failed: "Gönderilemedi. Bağlantınızı kontrol edip yeniden deneyin.",
            },
            Lang::Ru => Texts {
                link: "Что сделало бы приложение лучше?",
                title: "Что сделало бы приложение лучше?",
                intro: "Чего-то не хватает, что-то непонятно или раздражает? Напишите разработчику. Отправляются только ваше сообщение, название и версия приложения и «Windows», но никогда ваше имя или адрес электронной почты.",
                hint: "Было бы лучше, если бы...",
                send: "Отправить",
                sending: "Отправка...",
                cancel: "Отмена",
                close: "Закрыть",
                thanks: "Спасибо. Мы читаем каждое сообщение.",
                failed: "Не удалось отправить. Проверьте подключение и попробуйте ещё раз.",
            },
            Lang::Ja => Texts {
                link: "このアプリをもっと良くするには？",
                title: "このアプリをもっと良くするには？",
                intro: "足りない機能、わかりにくい点、気になる点はありませんか？開発者にお知らせください。送信されるのはメッセージ、アプリの名前とバージョン、「Windows」だけで、名前やメールアドレスは送信されません。",
                hint: "こうなるともっと良い…",
                send: "送信",
                sending: "送信中…",
                cancel: "キャンセル",
                close: "閉じる",
                thanks: "ありがとうございます。すべてのメッセージに目を通しています。",
                failed: "送信できませんでした。接続を確認して、もう一度お試しください。",
            },
            Lang::Ko => Texts {
                link: "이 앱을 더 좋게 만들려면?",
                title: "이 앱을 더 좋게 만들려면?",
                intro: "부족한 점, 헷갈리는 점, 불편한 점이 있나요? 개발자에게 알려 주세요. 메시지, 앱 이름과 버전, “Windows”만 전송되며, 이름이나 이메일 주소는 전송되지 않습니다.",
                hint: "이렇게 되면 더 좋겠어요...",
                send: "보내기",
                sending: "보내는 중...",
                cancel: "취소",
                close: "닫기",
                thanks: "감사합니다. 모든 메시지를 읽고 있습니다.",
                failed: "보내지 못했습니다. 연결을 확인하고 다시 시도해 주세요.",
            },
            Lang::ZhHans => Texts {
                link: "怎样能让这个应用更好？",
                title: "怎样能让这个应用更好？",
                intro: "有缺少的功能、令人困惑或烦人的地方吗？请告诉开发者。只会发送您的留言、应用名称和版本以及“Windows”，绝不会发送您的姓名或电子邮件地址。",
                hint: "如果……会更好",
                send: "发送",
                sending: "正在发送…",
                cancel: "取消",
                close: "关闭",
                thanks: "谢谢。每条留言都会被阅读。",
                failed: "发送失败。请检查网络连接后重试。",
            },
            Lang::ZhHant => Texts {
                link: "怎樣能讓這個應用程式更好？",
                title: "怎樣能讓這個應用程式更好？",
                intro: "有缺少的功能、令人困惑或惱人的地方嗎？請告訴開發者。只會傳送您的留言、應用程式名稱和版本以及「Windows」，絕不會傳送您的姓名或電子郵件地址。",
                hint: "如果……會更好",
                send: "傳送",
                sending: "正在傳送…",
                cancel: "取消",
                close: "關閉",
                thanks: "謝謝。每則留言都會被閱讀。",
                failed: "傳送失敗。請檢查網路連線後再試一次。",
            },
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
    // The one-word verdict (status tab, tray)
    health_good,
    health_slow,
    health_weak,
    health_lost,
    no_wifi_watch,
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
    fn every_language_has_its_own_feedback_words() {
        let mut links = std::collections::HashSet::new();
        for lang in Lang::ALL {
            links.insert(lang.feedback_texts().link);
        }
        assert_eq!(links.len(), Lang::ALL.len());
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
