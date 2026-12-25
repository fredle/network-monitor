//! The few colours and text styles `rate.rs` and `feedback.rs` ask for.
//! The windows are always dark.

use eframe::egui::{self, Color32};

/// Colours `rate.rs` and `feedback.rs` ask for.
#[derive(Clone, Copy)]
pub struct Palette {
    pub text: Color32,
    pub muted: Color32,
    pub card: Color32,
    pub control: Color32,
    pub border: Color32,
    pub track: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub error: Color32,
}

pub fn palette(_ctx: &egui::Context) -> Palette {
    Palette {
        text: Color32::from_rgb(230, 230, 238),
        muted: Color32::from_rgb(150, 150, 165),
        card: Color32::from_rgb(32, 32, 38),
        control: Color32::from_rgb(44, 44, 52),
        border: Color32::from_rgb(64, 64, 76),
        track: Color32::from_rgb(52, 52, 62),
        accent: Color32::from_rgb(110, 170, 255),
        on_accent: Color32::from_rgb(12, 20, 36),
        error: Color32::from_rgb(235, 110, 100),
    }
}

/// The raised surface of the feedback box.
pub fn card(p: Palette) -> egui::Frame {
    egui::Frame::NONE.fill(p.card).stroke(egui::Stroke::new(1.0, p.border)).corner_radius(12)
}

/// egui's built-in fonts have no semibold face.
pub fn semibold() -> egui::FontFamily {
    egui::FontFamily::Proportional
}

/// Small text size for quiet lines.
pub fn small() -> egui::FontId {
    egui::FontId::proportional(11.0)
}

/// A frameless accent-coloured text link.
pub fn link(ui: &mut egui::Ui, text: &str, font: egui::FontId) -> egui::Response {
    ui.add(egui::Button::new(egui::RichText::new(text).font(font).color(Color32::from_rgb(110, 170, 255))).frame(false))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
