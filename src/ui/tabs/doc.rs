use crate::config::Translations;
use crate::ui::SetupercentApp;
use crate::ui::theme::{
    COLOR_CARD_BG, COLOR_CARD_BG_HOVER, COLOR_TEXT, COLOR_TEXT_MUTED, bold_font,
};
use eframe::egui::{self, CornerRadius, Margin, RichText, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Doc {
    License,
    Security,
    Contributing,
}

impl Doc {
    fn title(self) -> &'static str {
        match self {
            Doc::License => "LICENSE",
            Doc::Security => "SECURITY.md",
            Doc::Contributing => "CONTRIBUTING.md",
        }
    }

    fn content(self) -> &'static str {
        match self {
            Doc::License => include_str!("../../../LICENSE"),
            Doc::Security => include_str!("../../../SECURITY.md"),
            Doc::Contributing => include_str!("../../../CONTRIBUTING.md"),
        }
    }
}

impl SetupercentApp {
    pub(crate) fn ui_doc(&mut self, ui: &mut egui::Ui, doc: Doc, t: &Translations) {
        let font = bold_font(12.0);
        let galley = ui
            .painter()
            .layout_no_wrap(t.doc_back.to_owned(), font.clone(), COLOR_TEXT);
        let button_size = galley.size() + Vec2::new(24.0, 12.0);
        let (rect, response) = ui.allocate_exact_size(button_size, egui::Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        let bg = if response.hovered() {
            COLOR_CARD_BG_HOVER
        } else {
            COLOR_CARD_BG
        };
        ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            t.doc_back,
            font,
            COLOR_TEXT,
        );
        if response.clicked() {
            self.active_doc = None;
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(doc.title())
                .font(bold_font(16.0))
                .color(COLOR_TEXT),
        );
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 12))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(ui.available_height())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(doc.content())
                                .size(11.5)
                                .color(COLOR_TEXT_MUTED),
                        );
                    });
            });
    }
}