//! The few colours and text styles `rate.rs` asks for.

use eframe::egui::{self, Color32};

/// Colours `rate.rs` asks for.
pub struct Palette {
    pub muted: Color32,
}

pub fn palette(_ctx: &egui::Context) -> Palette {
    Palette { muted: Color32::from_rgb(150, 150, 165) }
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
