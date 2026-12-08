use crate::config::{Translations, tr};
use crate::system::battery::DeviceInfo;
use crate::ui::SetupercentApp;
use crate::ui::theme::{
    COLOR_ACCENT, COLOR_CARD_BG, COLOR_CARD_BG_ACTIVE, COLOR_CARD_BG_HOVER, COLOR_DANGER,
    COLOR_OK, COLOR_TEXT, COLOR_TEXT_MUTED, bold_font,
};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, RichText, Stroke, StrokeKind, Vec2,
};

impl SetupercentApp {
    pub(crate) fn ui_home(
        &mut self,
        ui: &mut egui::Ui,
        devices: &[DeviceInfo],
        t: &Translations,
    ) {
        ui.label(
            RichText::new(t.devices_section)
                .font(bold_font(10.5))
                .color(COLOR_TEXT_MUTED),
        );
        ui.add_space(8.0);
        if devices.is_empty() {
            egui::Frame::new()
                .fill(COLOR_CARD_BG)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 12))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(
                        RichText::new(t.no_devices)
                            .color(COLOR_TEXT_MUTED)
                            .size(12.0),
                    );
                });
        } else {
            egui::ScrollArea::vertical()
                .max_height(ui.available_height())
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for dev in devices {
                        self.draw_device_card(ui, dev);
                        ui.add_space(6.0);
                    }
                });
        }
    }

    fn draw_device_card(&mut self, ui: &mut egui::Ui, dev: &DeviceInfo) {
        let (mut is_enabled, lang) = {
            let cfg = self.config.lock().unwrap();
            (cfg.enabled_device_ids.contains(&dev.id), cfg.language)
        };
        let t = tr(lang);
        let row_height = 44.0;
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), row_height),
            egui::Sense::click(),
        );
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        let hovered = response.hovered();
        let bg = if is_enabled {
            COLOR_CARD_BG_ACTIVE
        } else if hovered {
            COLOR_CARD_BG_HOVER
        } else {
            COLOR_CARD_BG
        };
        let rounding = CornerRadius::same(8);
        ui.painter().rect_filled(rect, rounding, bg);
        if is_enabled {
            ui.painter().rect_stroke(
                rect,
                rounding,
                Stroke::new(1.0, COLOR_ACCENT),
                StrokeKind::Inside,
            );
        }
        let inner = rect.shrink2(Vec2::new(12.0, 0.0));
        let center_y = inner.center().y;
        let circle_center = egui::pos2(inner.left() + 7.0, center_y);
        if is_enabled {
            ui.painter().circle_filled(circle_center, 6.0, COLOR_ACCENT);
            ui.painter()
                .circle_filled(circle_center, 2.0, Color32::from_rgb(0xff, 0xff, 0xff));
        } else {
            ui.painter()
                .circle_stroke(circle_center, 6.0, Stroke::new(1.5, COLOR_TEXT_MUTED));
        }
        let display_name: &str = if dev.name.is_empty() {
            t.no_device_name
        } else {
            dev.name.as_str()
        };
        ui.painter().text(
            egui::pos2(inner.left() + 24.0, center_y),
            egui::Align2::LEFT_CENTER,
            display_name,
            FontId::proportional(13.0),
            COLOR_TEXT,
        );
        let pct_color = if dev.battery_percent <= 20 {
            COLOR_DANGER
        } else {
            COLOR_OK
        };
        let pct_text = format!("{}%", dev.battery_percent);
        let pct_galley = ui
            .painter()
            .layout_no_wrap(pct_text.clone(), bold_font(13.0), pct_color);
        let pct_width = pct_galley.size().x;
        let bar_width = 44.0;
        let bar_height = 6.0;
        let bar_right = inner.right() - pct_width - 10.0;
        let bar_rect = egui::Rect::from_min_size(
            egui::pos2(bar_right - bar_width, center_y - bar_height / 2.0),
            Vec2::new(bar_width, bar_height),
        );
        ui.painter().rect_filled(
            bar_rect,
            CornerRadius::same(3),
            Color32::from_rgb(0x38, 0x38, 0x38),
        );
        let fill_ratio = f32::from(dev.battery_percent.min(100)) / 100.0;
        let fill_rect =
            egui::Rect::from_min_size(bar_rect.min, Vec2::new(bar_width * fill_ratio, bar_height));
        ui.painter()
            .rect_filled(fill_rect, CornerRadius::same(3), pct_color);
        ui.painter().text(
            egui::pos2(inner.right(), center_y),
            egui::Align2::RIGHT_CENTER,
            pct_text,
            bold_font(13.0),
            pct_color,
        );
        if response.clicked() {
            is_enabled = !is_enabled;
            let mut cfg = self.config.lock().unwrap();
            if is_enabled {
                cfg.enabled_device_ids.insert(dev.id.clone());
            } else {
                cfg.enabled_device_ids.remove(&dev.id);
            }
            cfg.save();
        }
    }
}