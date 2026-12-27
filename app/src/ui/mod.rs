//! The window process. Launched on demand by the tray daemon (`--ui status|settings|popup`),
//! connects to the daemon over the named pipe, and exits when its window closes,
//! so none of this (OpenGL context, fonts, textures) sits in memory while idle.

mod chart;
mod scenes;
mod settings_panel;

use crate::i18n::{self, fill, Lang, Strings};
use crate::ipc::{self, Connection};
use crate::model::{Message, Request, Sample, Snapshot, UpdateStatus};
use crate::paths::APP_TITLE;
use crate::settings::Settings;
use crate::shots::Shots;
use eframe::egui::{self, Color32, RichText, ViewportCommand};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetCursorPos, GetWindowRect, SetForegroundWindow, ShowWindow, SW_RESTORE};

const POPUP_SIZE: [f32; 2] = [400.0, 240.0];
const WINDOW_SIZE: [f32; 2] = [760.0, 600.0];
const RECONNECT_EVERY: Duration = Duration::from_secs(2);
/// The app's Microsoft Store ID, for the "Rate it on the Store" line (src/rate.rs).
const STORE_ID: &str = "XPFLZXVNF5WMVM";
/// Answered pings in a row (about two minutes at the default rate) that count as a good moment.
const GOOD_RUN: usize = 120;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Status,
    Settings,
    Popup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Status,
    Settings,
    About,
}

pub fn run(kind: &str, anchor: Option<(i32, i32)>) -> i32 {
    let kind = match kind {
        "settings" => Kind::Settings,
        "popup" => Kind::Popup,
        _ => Kind::Status,
    };

    // One full window per user: a second request just brings the first to the front.
    let _guard = if kind != Kind::Popup {
        match single_instance_or_focus() {
            Some(h) => Some(h),
            None => return 0,
        }
    } else {
        None
    };

    let icon = egui::IconData { rgba: crate::icon::app_rgba(64), width: 64, height: 64 };
    let mut vp = egui::ViewportBuilder::default().with_icon(icon).with_title(APP_TITLE);
    vp = match kind {
        Kind::Popup => {
            let pos = place_popup(anchor.unwrap_or((0, 0)), POPUP_SIZE);
            vp.with_title("Network Monitor popup")
                .with_inner_size(POPUP_SIZE)
                .with_position(pos)
                .with_decorations(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_resizable(false)
        }
        _ => vp.with_inner_size(WINDOW_SIZE).with_min_inner_size([520.0, 420.0]),
    };
    let opts = eframe::NativeOptions { viewport: vp, centered: kind != Kind::Popup, ..Default::default() };
    let tab = if kind == Kind::Settings { Tab::Settings } else { Tab::Status };

    let result = eframe::run_native(
        APP_TITLE,
        opts,
        Box::new(move |cc| {
            dark_theme(&cc.egui_ctx);
            Ok(Box::new(UiApp::new(kind, tab, cc.egui_ctx.clone(), anchor.unwrap_or((0, 0)))))
        }),
    );
    if result.is_err() { 1 } else { 0 }
}

/// Screenshot mode (`--shots`): the main window showing made-up scenes.
pub fn run_shots(shots: Shots, lang: Lang) -> i32 {
    let icon = egui::IconData { rgba: crate::icon::app_rgba(64), width: 64, height: 64 };
    let vp = egui::ViewportBuilder::default()
        .with_icon(icon)
        .with_title(APP_TITLE)
        .with_inner_size(WINDOW_SIZE);
    let opts = eframe::NativeOptions { viewport: vp, centered: true, ..Default::default() };
    let result = eframe::run_native(
        APP_TITLE,
        opts,
        Box::new(move |cc| {
            dark_theme(&cc.egui_ctx);
            let mut app = UiApp::new(Kind::Status, Tab::Status, cc.egui_ctx.clone(), (0, 0));
            app.lang = lang;
            app.shots = Some(shots);
            Ok(Box::new(app))
        }),
    );
    if result.is_err() { 1 } else { 0 }
}

/// Always dark, regardless of the system theme: the chart is designed for it.
fn dark_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals.panel_fill = Color32::from_rgb(24, 24, 28);
        style.visuals.window_fill = Color32::from_rgb(24, 24, 28);
    });
}

/// Returns a guard handle if we are the only UI window; otherwise focuses the
/// existing one and returns None.
fn single_instance_or_focus() -> Option<windows::Win32::Foundation::HANDLE> {
    unsafe {
        let h = CreateMutexW(None, true, &HSTRING::from("Local\\NetworkMonitor.UI.Window")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(w) = FindWindowW(None, &HSTRING::from(APP_TITLE)) {
                let _ = ShowWindow(w, SW_RESTORE);
                let _ = SetForegroundWindow(w);
            }
            return None;
        }
        Some(h)
    }
}

/// Place the popup next to the tray icon inside the monitor's work area.
fn place_popup(anchor: (i32, i32), size_logical: [f32; 2]) -> egui::Pos2 {
    unsafe {
        let pt = POINT { x: anchor.0, y: anchor.1 };
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let scale = dx as f32 / 96.0;
        if !GetMonitorInfoW(mon, &mut info).as_bool() {
            return egui::pos2(100.0, 100.0);
        }
        let work = info.rcWork;
        let (w, h) = (size_logical[0] * scale, size_logical[1] * scale);
        let margin = 8.0 * scale;
        let x = (anchor.0 as f32 - w / 2.0).clamp(work.left as f32 + margin, (work.right as f32 - w - margin).max(work.left as f32));
        let mid = (work.top + work.bottom) as f32 / 2.0;
        let y = if anchor.1 as f32 > mid { work.bottom as f32 - h - margin } else { work.top as f32 + margin };
        egui::pos2(x / scale, y / scale)
    }
}

impl Data {
    /// Nothing is known about Wi-Fi until the daemon has answered.
    fn connected_or_shot(&self, shot: bool) -> bool {
        self.connected || shot
    }
}

pub(crate) struct Data {
    pub connected: bool,
    pub settings: Settings,
    pub history: VecDeque<Sample>,
    pub snap: Snapshot,
    pub notice: Option<(String, Instant)>,
}

struct UiApp {
    kind: Kind,
    tab: Tab,
    ctx: egui::Context,
    conn: Option<Connection>,
    next_connect: Instant,
    data: Data,
    panel: settings_panel::State,
    anchor: (i32, i32),
    outside_since: Option<Instant>,
    opened_at: Instant,
    lang: Lang,
    fonts_for: Option<Lang>,
    /// The "Rate it on the Store" line (src/rate.rs).
    rate: crate::rate::RatePrompt,
    /// The "What would make this better?" link and box (src/feedback.rs).
    feedback: crate::feedback::Feedback,
    /// Screenshot mode: nothing is connected, saved or sent.
    shots: Option<Shots>,
}

impl UiApp {
    fn new(kind: Kind, tab: Tab, ctx: egui::Context, anchor: (i32, i32)) -> Self {
        Self {
            kind,
            tab,
            ctx,
            conn: None,
            next_connect: Instant::now(),
            data: Data {
                connected: false,
                settings: Settings::default(),
                history: VecDeque::new(),
                snap: Snapshot::default(),
                notice: None,
            },
            panel: settings_panel::State::default(),
            anchor,
            outside_since: None,
            opened_at: Instant::now(),
            // Until the daemon answers, go by the saved choice (or Windows' language).
            lang: i18n::effective(Settings::load(&crate::paths::settings_file()).language),
            fonts_for: None,
            rate: Default::default(),
            feedback: Default::default(),
            shots: None,
        }
    }

    /// A good moment for the Store line: the window is open, Wi-Fi is up and the
    /// last two minutes of pings were all answered. Any drop or notice hides it.
    fn rate_moments(&mut self) {
        let d = &self.data;
        if !d.connected {
            return;
        }
        let recent: Vec<_> = d.history.iter().rev().take(GOOD_RUN).collect();
        let dropped = recent.iter().any(|s| s.ms.is_none()) || d.notice.is_some();
        if dropped {
            self.rate.bad_moment();
        } else if recent.len() >= GOOD_RUN && d.snap.wifi.is_some() && !d.snap.reroaming {
            let version = env!("CARGO_PKG_VERSION");
            if self.rate.good_moment(&mut self.data.settings.rate, version, STORE_ID) {
                self.save_rate();
            }
        }
    }

    /// Persist the rate state through the daemon, which owns settings.json.
    fn save_rate(&self) {
        self.send(Request::SetSettings(Box::new(self.data.settings.clone())));
    }

    fn send(&self, req: Request) {
        if let Some(c) = &self.conn {
            let _ = c.requests.send(req);
        }
    }

    fn pump(&mut self) {
        if self.conn.is_none() && Instant::now() >= self.next_connect {
            self.next_connect = Instant::now() + RECONNECT_EVERY;
            let ctx = self.ctx.clone();
            if let Ok(c) = ipc::connect(move || ctx.request_repaint()) {
                let _ = c.requests.send(Request::Subscribe);
                self.conn = Some(c);
            }
        }
        let mut lost = false;
        if let Some(c) = &self.conn {
            loop {
                match c.messages.try_recv() {
                    Ok(m) => apply_message(&mut self.data, &mut self.panel, m),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        lost = true;
                        break;
                    }
                }
            }
        }
        if lost {
            self.conn = None;
            self.data.connected = false;
            self.next_connect = Instant::now() + RECONNECT_EVERY;
        }
        if let Some((_, at)) = &self.data.notice {
            if at.elapsed() > Duration::from_secs(8) {
                self.data.notice = None;
            }
        }
    }
}

fn apply_message(d: &mut Data, panel: &mut settings_panel::State, m: Message) {
    match m {
        Message::Hello { settings, history, snapshot } => {
            d.connected = true;
            d.settings = *settings;
            d.history = history.into();
            d.snap = *snapshot;
            panel.sync_from(&d.settings);
        }
        Message::Tick { sample, snapshot } => {
            d.history.push_back(sample);
            let cutoff = sample.t - d.settings.history_minutes as i64 * 60_000;
            while d.history.front().map_or(false, |s| s.t < cutoff) {
                d.history.pop_front();
            }
            while d.history.len() > d.settings.history_max_samples as usize {
                d.history.pop_front();
            }
            d.snap = *snapshot;
        }
        Message::State(s) => d.snap = *s,
        Message::SettingsApplied(s) => {
            d.settings = *s;
            panel.applied(&d.settings);
        }
        Message::Notice(text) => d.notice = Some((text, Instant::now())),
    }
}

impl eframe::App for UiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(scene) = self.shots.as_mut().and_then(|s| s.drive(&ctx, scenes::COUNT)) {
            self.show_scene(scene);
        }
        if self.shots.is_none() {
            self.pump();
        }
        if self.shots.is_none() && self.data.connected {
            self.lang = i18n::effective(self.data.settings.language);
        }
        if self.fonts_for != Some(self.lang) {
            install_fonts(&ctx, self.lang);
            self.fonts_for = Some(self.lang);
        }
        let t = self.lang.strings();
        // Repaint at least once a second so the clock and "reconnecting" state stay live.
        ctx.request_repaint_after(Duration::from_millis(1000));

        if self.kind == Kind::Popup {
            self.popup_ui(ui, &ctx, t);
            return;
        }

        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [(Tab::Status, t.tab_status), (Tab::Settings, t.tab_settings), (Tab::About, t.tab_about)] {
                    if ui.selectable_label(self.tab == tab, RichText::new(label).size(15.0)).clicked() {
                        self.tab = tab;
                    }
                }
                if !self.data.connected {
                    ui.colored_label(Color32::from_rgb(230, 160, 40), t.connecting);
                }
            });
        });

        self.feedback.set_texts(self.lang.feedback_texts());
        egui::Panel::bottom("footer").show(ui, |ui| {
            ui.add_space(3.0);
            self.feedback.link(ui);
            ui.add_space(3.0);
        });

        if self.shots.is_none() {
            self.rate_moments();
        }
        if self.rate.visible() && !self.data.settings.rate.closed {
            egui::Panel::bottom("rate").show(ui, |ui| {
                ui.add_space(3.0);
                let (lang, state) = (self.lang.code(), &mut self.data.settings.rate);
                if self.rate.show(ui, state, STORE_ID, Some(lang), false) {
                    self.save_rate();
                }
                ui.add_space(3.0);
            });
        }

        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Status => self.status_ui(ui, t),
            Tab::Settings => {
                if let Some(req) = self.panel.show(ui, &self.data, t) {
                    self.send(req);
                }
            }
            Tab::About => self.about_ui(ui, t),
        });
        if let Some((text, _)) = &self.data.notice {
            egui::Panel::bottom("notice").show(ui, |ui| {
                ui.colored_label(Color32::from_rgb(230, 160, 40), text);
            });
        }
        self.feedback.show(&ctx, env!("CARGO_PKG_VERSION"), self.shots.is_some());
    }
}

impl UiApp {
    fn popup_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, t: &Strings) {
        if self.opened_at.elapsed() > Duration::from_millis(300) && !self.cursor_near_popup() {
            let since = *self.outside_since.get_or_insert_with(Instant::now);
            if since.elapsed() > Duration::from_millis(700) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        } else {
            self.outside_since = None;
        }
        // Only poll the cursor while open; hover-out has no input event for us.
        ctx.request_repaint_after(Duration::from_millis(100));
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        let mut clicked = false;
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(Color32::from_rgb(24, 24, 28))).show(ui, |ui| {
            let open = ui.interact(ui.max_rect(), ui.id().with("open"), egui::Sense::click());
            // Screen readers: the whole popup is one button.
            let line = summary_line(&self.data.snap, t);
            open.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &line));
            clicked = open.clicked();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(summary_line(&self.data.snap, t)).monospace());
            });
            ui.add_space(2.0);
            self.data.history.make_contiguous();
            let (samples, _) = self.data.history.as_slices();
            let size = ui.available_size();
            chart::draw(ui, size, samples, self.data.settings.high_latency_ms * 3 / 4, t);
        });
        if clicked {
            // Ask the daemon to show the main window, then dismiss the mini window.
            self.send(Request::ShowWindow("status".into()));
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// True while the cursor is over the popup or still near the tray icon it came from.
    fn cursor_near_popup(&self) -> bool {
        unsafe {
            let mut c = POINT::default();
            if GetCursorPos(&mut c).is_err() {
                return true;
            }
            let (ax, ay) = self.anchor;
            if (c.x - ax).abs() < 32 && (c.y - ay).abs() < 32 {
                return true;
            }
            match FindWindowW(None, &HSTRING::from("Network Monitor popup")) {
                Ok(w) => {
                    let mut r = RECT::default();
                    GetWindowRect(w, &mut r).is_ok()
                        && c.x >= r.left && c.x <= r.right && c.y >= r.top && c.y <= r.bottom
                }
                Err(_) => true,
            }
        }
    }

    fn status_ui(&mut self, ui: &mut egui::Ui, t: &Strings) {
        let snap = self.data.snap.clone();
        let w = snap.wifi.clone();
        ui.add_space(6.0);
        let health = snap.health(&self.data.settings);
        let [r, g, b] = crate::icon::status_color(health).map(|c| (c * 255.0) as u8);
        ui.label(RichText::new(snap.verdict(&self.data.settings, t)).size(18.0).strong().color(Color32::from_rgb(r, g, b)));
        if w.is_none() && self.data.connected_or_shot(self.shots.is_some()) {
            ui.label(t.no_wifi_watch);
        }
        ui.add_space(4.0);
        let dash = || "-".to_string();
        // Two halves that share the width: a long label or adapter name is cut
        // short (hover shows it) instead of pushing the chart off the window.
        let left = [
            ("SSID", w.as_ref().map_or_else(dash, |w| w.ssid.clone())),
            (t.l_band_channel, w.as_ref().map_or_else(dash, |w| format!("{} / {}", w.band, w.channel))),
            (t.l_rate, w.as_ref().map_or_else(dash, |w| format!("{}/{} Mbps", w.rx_mbps, w.tx_mbps))),
            (t.l_ping, ping_text(&snap, t)),
            (t.l_driver_events, snap.driver_events.to_string()),
        ];
        let right = [
            ("BSSID", w.as_ref().map_or_else(dash, |w| w.bssid.clone())),
            (t.l_signal, w.as_ref().map_or_else(dash, |w| format!("{}%  ({} dBm)", w.signal_pct, w.rssi))),
            (t.l_adapter, snap.adapter.clone().unwrap_or_else(dash)),
            (t.l_drops, format!("{} / {}", snap.drops, snap.total)),
            (t.l_roams_links, format!("{} / {}", snap.roams, snap.link_loss)),
        ];
        ui.columns(2, |columns| {
            for (i, (ui, rows)) in columns.iter_mut().zip([left, right]).enumerate() {
                let half = ui.available_width();
                egui::Grid::new(("status", i)).num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                    for (k, v) in rows {
                        let key = RichText::new(k).color(Color32::from_rgb(150, 150, 165));
                        let name = ui.scope(|ui| {
                            ui.set_max_width(half * 0.6);
                            ui.add(egui::Label::new(key).truncate())
                        });
                        ui.add(egui::Label::new(RichText::new(v).monospace()).truncate()).labelled_by(name.inner.id);
                        ui.end_row();
                    }
                });
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(!snap.reroaming && snap.wifi.is_some(), egui::Button::new(t.force_reroam)).clicked() {
                self.send(Request::Reroam);
            }
            if ui.button(t.open_log).clicked() {
                self.send(Request::OpenLogFolder);
            }
        });
        ui.add_space(8.0);
        self.data.history.make_contiguous();
        let (samples, _) = self.data.history.as_slices();
        let size = ui.available_size();
        chart::draw(ui, size, samples, self.data.settings.high_latency_ms * 3 / 4, t);
    }

    fn about_ui(&mut self, ui: &mut egui::Ui, t: &Strings) {
        ui.add_space(8.0);
        ui.heading(APP_TITLE);
        ui.label(fill(t.version, &[("v", &self.data.snap.version)]));
        ui.add_space(10.0);
        ui.label(RichText::new(t.updates).strong());
        ui.label(update_text(&self.data.snap.update, t));
        ui.horizontal(|ui| {
            let idle = !matches!(
                self.data.snap.update,
                UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::ManagedByStore
            );
            if let UpdateStatus::Ready(_) = self.data.snap.update {
                if ui.button(t.restart_update).clicked() {
                    self.send(Request::ApplyUpdate);
                }
            } else if ui.add_enabled(idle, egui::Button::new(t.check_updates)).clicked() {
                self.send(Request::CheckUpdate);
            }
        });
        ui.add_space(10.0);
        ui.label(RichText::new(t.data).strong());
        // Screenshots must not show this PC's user name.
        ui.label(match self.shots {
            Some(_) => r"C:\Users\Alex\AppData\Local\NetworkMonitor\Data".to_owned(),
            None => crate::paths::data_dir().display().to_string(),
        });
        ui.add_space(14.0);
        if ui.button(t.quit_app).clicked() {
            self.send(Request::Quit);
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

pub(crate) fn update_text(u: &UpdateStatus, t: &Strings) -> String {
    match u {
        UpdateStatus::Unavailable => t.upd_unavailable.into(),
        UpdateStatus::ManagedByStore => t.upd_store.into(),
        UpdateStatus::Idle => t.upd_idle.into(),
        UpdateStatus::Checking => t.upd_checking.into(),
        UpdateStatus::UpToDate => t.upd_latest.into(),
        UpdateStatus::Downloading(p) => fill(t.upd_downloading, &[("p", &p.to_string())]),
        UpdateStatus::Ready(v) => fill(t.upd_ready, &[("v", v)]),
        UpdateStatus::Failed(e) => fill(t.upd_failed, &[("e", e)]),
        UpdateStatus::NeedsInstall => t.upd_portable.into(),
        UpdateStatus::NoSource => t.upd_no_source.into(),
    }
}

fn ping_text(snap: &Snapshot, t: &Strings) -> String {
    match (snap.have_ping, snap.last_ping_ms) {
        (false, _) => "...".into(),
        (true, None) => t.drop_word.into(),
        (true, Some(ms)) => format!("{ms} ms"),
    }
}

fn summary_line(snap: &Snapshot, t: &Strings) -> String {
    let (ssid, sig, ch) = match &snap.wifi {
        Some(w) => (w.ssid.clone(), format!("{}% {}dBm", w.signal_pct, w.rssi), format!("ch{}", w.channel)),
        None => (t.no_wifi.into(), String::new(), String::new()),
    };
    format!("{}  {}  {}  {}", ping_text(snap, t), ssid, sig, ch)
}

/// Windows' own fonts for the East Asian languages, behind egui's built-in
/// ones (which cover Latin, Cyrillic and symbols). Windows' language is
/// included so SSIDs and adapter names in the user's script show too.
fn install_fonts(ctx: &egui::Context, lang: Lang) {
    let fonts_dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into())).join("Fonts");
    let mut fonts = egui::FontDefinitions::default();
    for l in [lang, Lang::system()] {
        // The shift puts mixed text ("3枚", "ch36") on one baseline: some of
        // these fonts sit higher on the line than the Latin font.
        for (file, shift) in l.system_fonts() {
            if fonts.font_data.contains_key(*file) {
                break;
            }
            let Ok(bytes) = std::fs::read(fonts_dir.join(file)) else { continue };
            let data = egui::FontData::from_owned(bytes).tweak(egui::FontTweak { y_offset_factor: *shift, ..Default::default() });
            fonts.font_data.insert((*file).to_owned(), std::sync::Arc::new(data));
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.entry(family).or_default().push((*file).to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_handles_missing_wifi() {
        let s = Snapshot { have_ping: true, last_ping_ms: None, ..Snapshot::default() };
        assert!(summary_line(&s, Lang::En.strings()).starts_with("DROP  no Wi-Fi"));
    }

    #[test]
    fn hello_then_tick_builds_history_and_trims_to_window() {
        let mut d = Data {
            connected: false,
            settings: Settings { history_minutes: 1, ..Settings::default() },
            history: VecDeque::new(),
            snap: Snapshot::default(),
            notice: None,
        };
        let mut p = settings_panel::State::default();
        let hello_settings = d.settings.clone();
        apply_message(
            &mut d,
            &mut p,
            Message::Hello {
                settings: Box::new(hello_settings),
                history: vec![Sample { t: 0, ms: Some(1) }],
                snapshot: Box::new(Snapshot::default()),
            },
        );
        assert!(d.connected);
        apply_message(&mut d, &mut p, Message::Tick { sample: Sample { t: 120_000, ms: Some(2) }, snapshot: Box::new(Snapshot::default()) });
        assert_eq!(d.history.len(), 1, "the 2-minute-old sample falls outside a 1-minute window");
        assert_eq!(d.history[0].t, 120_000);
    }
}
