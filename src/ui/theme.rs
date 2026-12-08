use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Vec2,
};

pub(crate) const COLOR_BG: Color32 = Color32::from_rgb(0x1b, 0x1b, 0x1b);
pub(crate) const COLOR_TEXT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
pub(crate) const COLOR_ACCENT: Color32 = Color32::from_rgb(0x46, 0x6e, 0xce);
pub(crate) const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);
pub(crate) const COLOR_CARD_BG: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
pub(crate) const COLOR_CARD_BG_HOVER: Color32 = Color32::from_rgb(0x2c, 0x2c, 0x2c);
pub(crate) const COLOR_CARD_BG_ACTIVE: Color32 = Color32::from_rgb(0x28, 0x33, 0x4d);
pub(crate) const COLOR_DANGER: Color32 = Color32::from_rgb(0xeb, 0x57, 0x57);
pub(crate) const COLOR_OK: Color32 = Color32::from_rgb(0x6f, 0xcf, 0x97);
pub(crate) const COLOR_TRACK: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);

pub(crate) fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub(crate) fn version_badge(ui: &mut egui::Ui) {
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(0x46, 0x6e, 0xce, 55))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .font(bold_font(11.0))
                    .color(COLOR_ACCENT),
            );
        });
}

pub(crate) fn draw_toggle(ui: &mut egui::Ui, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), egui::Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let track_color = if on { COLOR_ACCENT } else { COLOR_TRACK };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(11), track_color);
    let knob_x = if on {
        rect.right() - 11.0
    } else {
        rect.left() + 11.0
    };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 8.0, COLOR_TEXT);
    response
}

pub(crate) fn footer_link(ui: &mut egui::Ui, text: &str, active: bool) -> bool {
    let font = FontId::proportional(11.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), COLOR_TEXT_MUTED);
    let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let color = if active || response.hovered() {
        COLOR_ACCENT
    } else {
        COLOR_TEXT_MUTED
    };
    ui.painter().text(
        rect.left_center(),
        egui::Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
    response.clicked()
}