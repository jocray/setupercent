mod icons;
mod tabs;
mod theme;

use crate::config::{AppConfig, Language, is_autostart_enabled, tr};
use crate::system::battery::DeviceInfo;
use crate::system::{TrayAction, TrayManager};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontFamily, FontId, Layout, Margin, RichText, Stroke,
    StrokeKind, Vec2,
};
use icons::{github_icon, github_mark_image};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use tabs::Doc;
use theme::{
    COLOR_ACCENT, COLOR_BG, COLOR_CARD_BG, COLOR_CARD_BG_ACTIVE, COLOR_CARD_BG_HOVER, COLOR_TEXT,
    COLOR_TEXT_MUTED, COLOR_TRACK, bold_font, footer_link,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Settings,
    About,
}

pub struct SetupercentApp {
    devices: Arc<Mutex<Vec<DeviceInfo>>>,
    config: Arc<Mutex<AppConfig>>,
    refresh_tx: Sender<()>,
    tray: TrayManager,
    last_percent: Option<u8>,
    last_tooltip: Option<String>,
    last_lang: Language,
    autostart_enabled: bool,
    hide_on_start: bool,
    active_tab: Tab,
    active_doc: Option<Doc>,
    app_icon: Option<egui::TextureHandle>,
    github_icon: egui::TextureHandle,
}

impl SetupercentApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        devices: Arc<Mutex<Vec<DeviceInfo>>>,
        config: Arc<Mutex<AppConfig>>,
        refresh_tx: Sender<()>,
        start_minimized: bool,
    ) -> Self {
        Self::setup_custom_font(&cc.egui_ctx);
        Self::setup_visuals(&cc.egui_ctx);
        let lang = config.lock().unwrap().language;
        let tray = TrayManager::new(lang).expect("Failed to initialize the tray icon");
        if start_minimized {
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        let app_icon =
            image::load_from_memory(include_bytes!("../../assets/images/setupercent_icon.png"))
                .ok()
                .map(|img| {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    cc.egui_ctx.load_texture(
                        "setupercent_app_icon",
                        color_image,
                        egui::TextureOptions::LINEAR,
                    )
                });
        let github_icon = cc.egui_ctx.load_texture(
            "github_mark",
            github_mark_image(64),
            egui::TextureOptions::LINEAR,
        );
        Self {
            devices,
            config,
            refresh_tx,
            tray,
            last_percent: None,
            last_tooltip: None,
            last_lang: lang,
            autostart_enabled: is_autostart_enabled(),
            hide_on_start: start_minimized,
            active_tab: Tab::Home,
            active_doc: None,
            app_icon,
            github_icon,
        }
    }

    fn setup_custom_font(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "jocray_regular".to_owned(),
            egui::FontData::from_static(include_bytes!("../../assets/fonts/JOCRAY-Regular.ttf"))
                .into(),
        );
        fonts.font_data.insert(
            "jocray_bold".to_owned(),
            egui::FontData::from_static(include_bytes!("../../assets/fonts/JOCRAY-Bold.ttf")).into(),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "jocray_regular".to_owned());
        let fallbacks = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        let bold_family = fonts
            .families
            .entry(FontFamily::Name("bold".into()))
            .or_default();
        bold_family.insert(0, "jocray_bold".to_owned());
        bold_family.extend(fallbacks);
        ctx.set_fonts(fonts);
    }

    fn setup_visuals(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = COLOR_BG;
        visuals.window_fill = COLOR_BG;
        visuals.extreme_bg_color = Color32::from_rgb(0x15, 0x15, 0x15);
        visuals.faint_bg_color = Color32::from_rgb(0x1f, 0x1f, 0x1f);
        visuals.override_text_color = Some(COLOR_TEXT);
        visuals.selection.bg_fill = COLOR_ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, COLOR_TEXT);
        visuals.hyperlink_color = COLOR_ACCENT;
        visuals.window_corner_radius = CornerRadius::same(10);
        let wr = CornerRadius::same(6);
        visuals.widgets.inactive.bg_fill = COLOR_TRACK;
        visuals.widgets.inactive.weak_bg_fill = COLOR_TRACK;
        visuals.widgets.inactive.corner_radius = wr;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x40, 0x40, 0x40);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x40, 0x40, 0x40);
        visuals.widgets.hovered.corner_radius = wr;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, COLOR_ACCENT);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
        visuals.widgets.active.bg_fill = COLOR_ACCENT;
        visuals.widgets.active.weak_bg_fill = COLOR_ACCENT;
        visuals.widgets.active.corner_radius = wr;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
        visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
        visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, COLOR_TEXT);
        ctx.set_visuals(visuals);
    }

    fn sync_tray_icon(&mut self, current_devices: &[DeviceInfo]) {
        let config = self.config.lock().unwrap();
        let t = tr(config.language);
        let selected: Vec<&DeviceInfo> = current_devices
            .iter()
            .filter(|dev| config.enabled_device_ids.contains(&dev.id))
            .collect();
        let current_percent = selected.iter().map(|dev| dev.battery_percent).min();
        let tooltip = if selected.is_empty() {
            t.no_selection_tooltip.to_string()
        } else {
            let entries: Vec<String> = selected
                .iter()
                .map(|dev| {
                    let name: &str = if dev.name.is_empty() {
                        t.no_device_name
                    } else {
                        dev.name.as_str()
                    };
                    format!("{name}: {}%", dev.battery_percent)
                })
                .collect();
            format!("setupercent — {}", entries.join(", "))
        };
        drop(config);
        if self.last_percent != current_percent {
            self.tray.update_icon(current_percent);
            self.last_percent = current_percent;
        }
        if self.last_tooltip.as_deref() != Some(tooltip.as_str()) {
            self.tray.update_tooltip(&tooltip);
            self.last_tooltip = Some(tooltip);
        }
    }

    fn draw_tab_button(&mut self, ui: &mut egui::Ui, tab: Tab, label: &str) {
        let active = self.active_tab == tab;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), egui::Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        let bg = if active {
            COLOR_CARD_BG_ACTIVE
        } else if response.hovered() {
            COLOR_CARD_BG_HOVER
        } else {
            COLOR_CARD_BG
        };
        let rounding = CornerRadius::same(8);
        ui.painter().rect_filled(rect, rounding, bg);
        if active {
            ui.painter().rect_stroke(
                rect,
                rounding,
                Stroke::new(1.0, COLOR_ACCENT),
                StrokeKind::Inside,
            );
        }
        let font = if active {
            bold_font(13.0)
        } else {
            FontId::proportional(13.0)
        };
        let color = if active || response.hovered() {
            COLOR_TEXT
        } else {
            COLOR_TEXT_MUTED
        };
        ui.painter().text(
            egui::pos2(rect.left() + 12.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            color,
        );
        if response.clicked() {
            self.active_tab = tab;
            self.active_doc = None;
        }
    }
}

impl eframe::App for SetupercentApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.hide_on_start {
            self.hide_on_start = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        match self.tray.poll_events() {
            TrayAction::ShowWindow => {
                let _ = self.refresh_tx.send(());
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            TrayAction::Refresh => {
                let _ = self.refresh_tx.send(());
            }
            TrayAction::Quit => {
                std::process::exit(0);
            }
            TrayAction::None => {}
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        let current_devices = self.devices.lock().unwrap().clone();
        self.sync_tray_icon(&current_devices);
        let t = tr(self.config.lock().unwrap().language);
        egui::Panel::bottom("footer")
            .frame(
                egui::Frame::new()
                    .fill(COLOR_BG)
                    .inner_margin(Margin::symmetric(14, 8)),
            )
            .show(ui, |ui| {
                let (line, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .rect_filled(line, CornerRadius::ZERO, COLOR_TRACK);
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    if footer_link(ui, t.footer_license, self.active_doc == Some(Doc::License)) {
                        self.active_doc = Some(Doc::License);
                    }
                    if footer_link(ui, t.footer_security, self.active_doc == Some(Doc::Security)) {
                        self.active_doc = Some(Doc::Security);
                    }
                    if footer_link(
                        ui,
                        t.footer_contributing,
                        self.active_doc == Some(Doc::Contributing),
                    ) {
                        self.active_doc = Some(Doc::Contributing);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        github_icon(ui, &self.github_icon, 18.0);
                    });
                });
            });
        egui::Panel::left("nav")
            .exact_size(150.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(COLOR_BG)
                    .inner_margin(Margin::symmetric(10, 12)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                self.draw_tab_button(ui, Tab::Home, t.tab_home);
                self.draw_tab_button(ui, Tab::Settings, t.tab_settings);
                self.draw_tab_button(ui, Tab::About, t.tab_about);
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(COLOR_BG)
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                if let Some(doc) = self.active_doc {
                    self.ui_doc(ui, doc, t);
                    return;
                }
                ui.label(
                    RichText::new("setupercent")
                        .font(bold_font(20.0))
                        .color(COLOR_TEXT),
                );
                ui.add_space(14.0);
                match self.active_tab {
                    Tab::Home => self.ui_home(ui, &current_devices, t),
                    Tab::Settings => self.ui_settings(ui, t),
                    Tab::About => self.ui_about(ui, t),
                }
            });
        let current_lang = self.config.lock().unwrap().language;
        if current_lang != self.last_lang {
            let t = tr(current_lang);
            self.tray
                .set_language(t.tray_open, t.tray_refresh, t.tray_quit);
            self.last_lang = current_lang;
            self.last_tooltip = None;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}