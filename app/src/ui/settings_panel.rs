//! The Settings tab. Every tunable in `Settings` is editable here; changes are
//! held as a draft until "Save", then sent to the daemon, which validates,
//! persists and applies them live.

use super::{update_text, Data};
use crate::i18n::{Lang, Strings};
use crate::model::Request;
use crate::settings::Settings;
use eframe::egui::{self, Color32, DragValue, RichText, TextEdit};

#[derive(Default)]
pub struct State {
    draft: Settings,
    loaded: bool,
    saved_flash: Option<std::time::Instant>,
    /// Screenshot mode: scroll the form to the Roaming section.
    pub show_roaming: bool,
}

impl State {
    /// First sync from the daemon (or a reconnect) replaces any draft.
    pub fn sync_from(&mut self, s: &Settings) {
        self.draft = s.clone();
        self.loaded = true;
    }

    /// The daemon confirmed a save; adopt its (possibly clamped) values.
    pub fn applied(&mut self, s: &Settings) {
        self.draft = s.clone();
        self.loaded = true;
        self.saved_flash = Some(std::time::Instant::now());
    }

    pub fn show(&mut self, ui: &mut egui::Ui, data: &Data, t: &Strings) -> Option<Request> {
        if !self.loaded {
            ui.add_space(20.0);
            ui.label(t.waiting_monitor);
            return None;
        }
        let mut request = None;
        let dirty = self.draft != data.settings;

        // Buttons live in a bottom bar so they stay visible while the form scrolls.
        egui::Panel::bottom("settings_buttons").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(dirty, egui::Button::new(RichText::new(t.save).strong())).clicked() {
                    request = Some(Request::SetSettings(Box::new(self.draft.clone())));
                }
                if ui.add_enabled(dirty, egui::Button::new(t.revert)).clicked() {
                    self.draft = data.settings.clone();
                }
                if ui.button(t.reset_defaults).clicked() {
                    self.draft = Settings {
                        start_with_windows: self.draft.start_with_windows,
                        language: self.draft.language,
                        ..Settings::default()
                    };
                }
                if dirty {
                    ui.colored_label(Color32::from_rgb(230, 160, 40), t.unsaved);
                } else if self.saved_flash.map_or(false, |t| t.elapsed().as_secs() < 4) {
                    ui.colored_label(Color32::from_rgb(90, 200, 120), t.saved);
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
                }
            });
            ui.add_space(4.0);
        });

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let d = &mut self.draft;
            section(ui, t.sec_ping, |ui| {
                row(ui, t.target, |ui| {
                    ui.add(TextEdit::singleline(&mut d.target).desired_width(220.0))
                });
                row(ui, t.ping_every, |ui| ms(ui, &mut d.ping_interval_ms, 250..=60_000, 250.0));
                row(ui, t.timeout, |ui| ms(ui, &mut d.ping_timeout_ms, 200..=10_000, 100.0));
                row(ui, t.warn_latency, |ui| ms(ui, &mut d.high_latency_ms, 10..=10_000, 10.0));
                row(ui, t.warn_signal, |ui| dbm(ui, &mut d.weak_signal_dbm));
            });
            section(ui, t.sec_wifi, |ui| {
                row(ui, t.refresh_link, |ui| ms(ui, &mut d.wifi_refresh_ms, 1000..=60_000, 250.0));
                row(ui, t.scan_every, |ui| ms(ui, &mut d.scan_interval_ms, 5000..=600_000, 1000.0));
            });
            let auto = d.auto_roam;
            if self.show_roaming {
                ui.scroll_to_cursor_animation(Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
            }
            section(ui, t.sec_roaming, |ui| {
                row(ui, t.auto_roaming, |ui| {
                    ui.checkbox(&mut d.auto_roam, t.auto_roaming_cb)
                });
                row_if(ui, auto, t.only_below, |ui| dbm(ui, &mut d.min_rssi_to_consider));
                row_if(ui, auto, t.stronger_by, |ui| {
                    ui.add(DragValue::new(&mut d.roam_threshold_db).range(3..=40).suffix(" dB"))
                });
                row_if(ui, auto, t.target_min, |ui| dbm(ui, &mut d.min_target_rssi));
                row_if(ui, auto, t.confirm_scans, |ui| {
                    ui.add(DragValue::new(&mut d.roam_confirmations).range(1..=10))
                });
                row_if(ui, auto, t.cooldown, |ui| {
                    ui.add(DragValue::new(&mut d.roam_cooldown_s).range(30..=3600).suffix(t.unit_s))
                });
                row_if(ui, auto, t.max_roams, |ui| {
                    ui.add(DragValue::new(&mut d.max_roams_per_hour).range(1..=60))
                });
                row_if(ui, auto, t.ssid_override, |ui| {
                    ui.add(TextEdit::singleline(&mut d.ssid_override).hint_text(t.ssid_hint).desired_width(220.0))
                });
            });
            note(ui, t.note_roaming);
            let watch = d.watch_driver_events;
            section(ui, t.sec_driver, |ui| {
                row(ui, t.watch_log, |ui| {
                    ui.checkbox(&mut d.watch_driver_events, t.watch_cb)
                });
                row_if(ui, watch, t.providers, |ui| {
                    ui.add(TextEdit::singleline(&mut d.driver_providers).desired_width(320.0))
                });
                row_if(ui, watch, t.check_every, |ui| ms(ui, &mut d.event_interval_ms, 10_000..=3_600_000, 1000.0));
            });
            note(ui, t.note_driver);
            section(ui, t.sec_history, |ui| {
                row(ui, t.chart_window, |ui| {
                    ui.add(DragValue::new(&mut d.history_minutes).range(1..=240).suffix(t.unit_min))
                });
                row(ui, t.max_samples, |ui| {
                    ui.add(DragValue::new(&mut d.history_max_samples).range(60..=50_000).speed(10.0))
                });
                row(ui, t.keep_logs, |ui| {
                    ui.add(DragValue::new(&mut d.log_retention_days).range(1..=365).suffix(t.unit_days))
                });
            });
            section(ui, t.sec_general, |ui| {
                row(ui, t.language, |ui| {
                    let current = d.language.map_or(t.language_auto, Lang::name);
                    egui::ComboBox::from_id_salt("language").selected_text(current).show_ui(ui, |ui| {
                        ui.selectable_value(&mut d.language, None, t.language_auto);
                        for lang in Lang::ALL {
                            ui.selectable_value(&mut d.language, Some(lang), lang.name());
                        }
                    })
                    .response
                });
                row(ui, t.notifications, |ui| {
                    ui.checkbox(&mut d.notifications, t.notifications_cb)
                });
                row(ui, t.startup, |ui| {
                    ui.checkbox(&mut d.start_with_windows, t.startup_cb)
                });
            });
            let upd = d.auto_update;
            section(ui, t.sec_updates, |ui| {
                row(ui, t.check_auto, |ui| {
                    ui.checkbox(&mut d.auto_update, t.check_auto_cb)
                });
                row_if(ui, upd, t.install_auto, |ui| {
                    ui.checkbox(&mut d.auto_install_updates, t.install_auto_cb)
                });
                row_if(ui, upd, t.check_every, |ui| {
                    ui.add(DragValue::new(&mut d.update_interval_hours).range(1..=168).suffix(t.unit_h))
                });
                row(ui, t.update_source, |ui| {
                    ui.add(
                        TextEdit::singleline(&mut d.update_source)
                            .hint_text(t.source_hint)
                            .desired_width(320.0),
                    )
                });
            });
            note(ui, &update_text(&data.snap.update, t));
            ui.add_space(8.0);
        });
        request
    }
}

fn section(ui: &mut egui::Ui, title: &str, rows: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(8.0);
    ui.label(RichText::new(title).strong().size(15.0));
    ui.separator();
    egui::Grid::new(title).num_columns(2).spacing([16.0, 6.0]).show(ui, rows);
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(text).weak().small());
}

/// The row's label names the control for screen readers.
fn row(ui: &mut egui::Ui, label: &str, widget: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    let name = ui.label(label);
    widget(ui).labelled_by(name.id);
    ui.end_row();
}

/// A row that is greyed out and inert unless `enabled`.
fn row_if(ui: &mut egui::Ui, enabled: bool, label: &str, widget: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    let name = ui.add_enabled_ui(enabled, |ui| ui.label(label)).inner;
    ui.add_enabled_ui(enabled, widget).inner.labelled_by(name.id);
    ui.end_row();
}

fn ms(ui: &mut egui::Ui, v: &mut u32, range: std::ops::RangeInclusive<u32>, speed: f64) -> egui::Response {
    ui.add(DragValue::new(v).range(range).speed(speed).suffix(" ms"))
}

fn dbm(ui: &mut egui::Ui, v: &mut i32) -> egui::Response {
    ui.add(DragValue::new(v).range(-100..=-30).suffix(" dBm"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applied_adopts_clamped_values_from_the_daemon() {
        let mut st = State::default();
        st.sync_from(&Settings::default());
        st.draft.ping_interval_ms = 1;
        let clamped = Settings { ping_interval_ms: 250, ..Settings::default() };
        st.applied(&clamped);
        assert_eq!(st.draft.ping_interval_ms, 250);
        assert!(st.saved_flash.is_some());
    }
}
