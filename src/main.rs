#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod battery;
mod config;
mod notifier;
mod tray;

use app::SetupercentApp;
use battery::{DeviceInfo, fetch_connected_devices};
use config::AppConfig;
use eframe::egui;
use notifier::LowBatteryNotifier;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn spawn_battery_worker(
    devices: Arc<Mutex<Vec<DeviceInfo>>>,
    config: Arc<Mutex<AppConfig>>,
    refresh_rx: Receiver<()>,
    mut notifier: LowBatteryNotifier,
) {
    thread::spawn(move || {
        let mut last_fetch = Instant::now();
        loop {
            let interval = {
                let cfg = config.lock().unwrap();
                Duration::from_secs(u64::from(cfg.poll_interval_minutes) * 60)
            };
            let timeout = interval
                .saturating_sub(last_fetch.elapsed())
                .min(Duration::from_secs(1));
            match refresh_rx.recv_timeout(timeout) {
                Ok(()) => {}
                Err(RecvTimeoutError::Timeout) => {
                    if last_fetch.elapsed() < interval {
                        continue;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
            while refresh_rx.try_recv().is_ok() {}
            let updated = fetch_connected_devices();
            let (enabled_ids, notifications_enabled, language) = {
                let cfg = config.lock().unwrap();
                (
                    cfg.enabled_device_ids.clone(),
                    cfg.notifications_enabled,
                    cfg.language,
                )
            };
            notifier.process(&updated, &enabled_ids, notifications_enabled, language);
            if let Ok(mut lock) = devices.lock() {
                *lock = updated;
            }
            last_fetch = Instant::now();
        }
    });
}

fn main() -> eframe::Result<()> {
    let start_minimized = std::env::args().skip(1).any(|arg| arg == "--minimized");
    if config::is_autostart_enabled() {
        let _ = config::set_autostart(true);
    }
    let config = Arc::new(Mutex::new(AppConfig::load()));
    let initial_devices = fetch_connected_devices();
    let mut notifier = LowBatteryNotifier::new();
    notifier.seed(&initial_devices);
    let devices: Arc<Mutex<Vec<DeviceInfo>>> = Arc::new(Mutex::new(initial_devices));
    let (refresh_tx, refresh_rx) = mpsc::channel::<()>();
    spawn_battery_worker(
        Arc::clone(&devices),
        Arc::clone(&config),
        refresh_rx,
        notifier,
    );
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([560.0, 380.0])
        .with_min_inner_size([560.0, 380.0])
        .with_resizable(false)
        .with_visible(!start_minimized);
    if let Ok(img) =
        image::load_from_memory(include_bytes!("../assets/images/setupercent_icon.png"))
    {
        let rgba_img = img.to_rgba8();
        let (width, height) = rgba_img.dimensions();
        viewport = viewport.with_icon(egui::IconData {
            rgba: rgba_img.into_raw(),
            width,
            height,
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "setupercent",
        options,
        Box::new(move |cc| {
            Ok(Box::new(SetupercentApp::new(
                cc,
                devices,
                config,
                refresh_tx,
                start_minimized,
            )))
        }),
    )
}
