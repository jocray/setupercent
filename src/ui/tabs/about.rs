use crate::config::Translations;
use crate::ui::SetupercentApp;
use crate::ui::theme::{
    COLOR_CARD_BG, COLOR_TEXT, COLOR_TEXT_MUTED, bold_font, version_badge,
};
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Vec2};

impl SetupercentApp {
    pub(crate) fn ui_about(&self, ui: &mut egui::Ui, t: &Translations) {
        ui.horizontal(|ui| {
            if let Some(icon) = &self.app_icon {
                ui.image((icon.id(), Vec2::splat(48.0)));
                ui.add_space(4.0);
            }
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("setupercent")
                        .font(bold_font(20.0))
                        .color(COLOR_TEXT),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t.about_version)
                            .size(11.0)
                            .color(COLOR_TEXT_MUTED),
                    );
                    version_badge(ui);
                });
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new(t.about_description)
                .size(12.5)
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t.about_license)
                            .size(12.0)
                            .color(COLOR_TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("MIT").font(bold_font(12.0)).color(COLOR_TEXT));
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t.about_author)
                            .size(12.0)
                            .color(COLOR_TEXT_MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("JOCRAY Lab")
                                .font(bold_font(12.0))
                                .color(COLOR_TEXT),
                        );
                    });
                });
            });
    }
}