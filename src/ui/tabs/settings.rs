use crate::config::{Language, Translations, set_autostart};
use crate::ui::SetupercentApp;
use crate::ui::theme::{
    COLOR_ACCENT, COLOR_BG, COLOR_CARD_BG, COLOR_TEXT, COLOR_TEXT_MUTED, bold_font, draw_toggle,
};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke};

impl SetupercentApp {
    pub(crate) fn ui_settings(&mut self, ui: &mut egui::Ui, t: &Translations) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.ui_settings_content(ui, t);
            });
    }

    fn ui_settings_content(&mut self, ui: &mut egui::Ui, t: &Translations) {
        ui.label(
            RichText::new(t.interval_section)
                .font(bold_font(10.5))
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(8.0);
        let mut cfg = self.config.lock().unwrap();
        let mut interval_changed = false;
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t.interval).color(COLOR_TEXT).size(12.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} {}", cfg.poll_interval_minutes, t.min_unit))
                                .font(bold_font(12.0))
                                .color(COLOR_ACCENT),
                        );
                    });
                });
                ui.add_space(6.0);
                ui.scope(|ui| {
                    ui.visuals_mut().widgets.inactive.bg_fill = Color32::from_rgb(0xdd, 0xdd, 0xdd);
                    ui.visuals_mut().widgets.inactive.fg_stroke = Stroke::new(1.0, COLOR_BG);
                    ui.visuals_mut().widgets.hovered.bg_fill = COLOR_ACCENT;
                    ui.visuals_mut().widgets.hovered.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
                    ui.visuals_mut().widgets.active.bg_fill = COLOR_ACCENT;
                    ui.visuals_mut().widgets.active.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
                    ui.spacing_mut().slider_width = ui.available_width();
                    ui.spacing_mut().slider_rail_height = 4.0;
                    let slider =
                        egui::Slider::new(&mut cfg.poll_interval_minutes, 1..=60).show_value(false);
                    if ui.add(slider).changed() {
                        interval_changed = true;
                    }
                });
            });
        if interval_changed {
            cfg.save();
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(t.notifications_section)
                .font(bold_font(10.5))
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(8.0);
        let mut notifications_toggled = false;
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(t.notifications_label)
                                .color(COLOR_TEXT)
                                .size(12.0),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(t.notifications_hint)
                                .color(COLOR_TEXT_MUTED)
                                .size(10.5),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if draw_toggle(ui, cfg.notifications_enabled).clicked() {
                            notifications_toggled = true;
                        }
                    });
                });
            });
        if notifications_toggled {
            cfg.notifications_enabled = !cfg.notifications_enabled;
            cfg.save();
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(t.startup_section)
                .font(bold_font(10.5))
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(8.0);
        let autostart_on = self.autostart_enabled;
        let mut autostart_toggled = false;
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t.startup_label).color(COLOR_TEXT).size(12.0));
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(t.startup_hint)
                                .color(COLOR_TEXT_MUTED)
                                .size(10.5),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if draw_toggle(ui, autostart_on).clicked() {
                            autostart_toggled = true;
                        }
                    });
                });
            });
        if autostart_toggled {
            let target = !self.autostart_enabled;
            if set_autostart(target).is_ok() {
                self.autostart_enabled = target;
            }
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(t.language_section)
                .font(bold_font(10.5))
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(8.0);
        let lang = cfg.language;
        let mut new_lang: Option<Language> = None;
        egui::Frame::new()
            .fill(COLOR_CARD_BG)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t.language_label).color(COLOR_TEXT).size(12.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().button_padding = egui::vec2(10.0, 4.0);
                        if ui
                            .selectable_label(
                                lang == Language::Ru,
                                RichText::new("RU").font(bold_font(11.0)),
                            )
                            .clicked()
                        {
                            new_lang = Some(Language::Ru);
                        }
                        if ui
                            .selectable_label(
                                lang == Language::En,
                                RichText::new("EN").font(bold_font(11.0)),
                            )
                            .clicked()
                        {
                            new_lang = Some(Language::En);
                        }
                    });
                });
            });
        if let Some(l) = new_lang
            && l != lang
        {
            cfg.language = l;
            cfg.save();
        }
    }
}