use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
#[cfg(windows)]
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
#[cfg(windows)]
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
#[cfg(windows)]
use windows::core::{PCWSTR, w};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ru,
}

pub struct Translations {
    pub devices_section: &'static str,
    pub interval_section: &'static str,
    pub interval: &'static str,
    pub min_unit: &'static str,
    pub no_devices: &'static str,
    pub no_selection_tooltip: &'static str,
    pub no_device_name: &'static str,
    pub tray_open: &'static str,
    pub tray_refresh: &'static str,
    pub tray_quit: &'static str,
    pub tab_home: &'static str,
    pub tab_settings: &'static str,
    pub tab_about: &'static str,
    pub language_section: &'static str,
    pub language_label: &'static str,
    pub notifications_section: &'static str,
    pub notifications_label: &'static str,
    pub notifications_hint: &'static str,
    pub startup_section: &'static str,
    pub startup_label: &'static str,
    pub startup_hint: &'static str,
    pub toast_title: &'static str,
    pub toast_below: &'static str,
    pub doc_back: &'static str,
    pub about_description: &'static str,
    pub about_version: &'static str,
    pub about_license: &'static str,
    pub about_author: &'static str,
    pub footer_license: &'static str,
    pub footer_security: &'static str,
    pub footer_contributing: &'static str,
}

pub const EN: Translations = Translations {
    devices_section: "DEVICES",
    interval_section: "UPDATE INTERVAL",
    interval: "Interval",
    min_unit: "min",
    no_devices: "No wireless devices with battery sensor found",
    no_selection_tooltip: "setupercent — no selected devices",
    no_device_name: "Unknown device",
    tray_open: "Open setupercent",
    tray_refresh: "Refresh now",
    tray_quit: "Quit",
    tab_home: "Home",
    tab_settings: "Settings",
    tab_about: "About",
    language_section: "LANGUAGE",
    language_label: "Language",
    notifications_section: "NOTIFICATIONS",
    notifications_label: "Low battery alerts",
    notifications_hint: "Notify at 15%, 10% and 5%",
    startup_section: "STARTUP",
    startup_label: "Launch at Windows startup",
    startup_hint: "Start minimized in the system tray",
    toast_title: "Low battery",
    toast_below: "Battery is at {}% or lower",
    doc_back: "← Back",
    about_description: "A lightweight Windows system-tray utility that shows the battery level of your wireless mice, headphones and keyboards right on the tray icon.",
    about_version: "Version",
    about_license: "License",
    about_author: "Author",
    footer_license: "License",
    footer_security: "Security",
    footer_contributing: "Contributing",
};

pub const RU: Translations = Translations {
    devices_section: "УСТРОЙСТВА",
    interval_section: "ИНТЕРВАЛ ОБНОВЛЕНИЯ",
    interval: "Интервал",
    min_unit: "мин",
    no_devices: "Беспроводные устройства с датчиком заряда не найдены",
    no_selection_tooltip: "setupercent — нет выбранных устройств",
    no_device_name: "Неизвестное устройство",
    tray_open: "Открыть setupercent",
    tray_refresh: "Обновить сейчас",
    tray_quit: "Выход",
    tab_home: "Главная",
    tab_settings: "Настройки",
    tab_about: "О проекте",
    language_section: "ЯЗЫК",
    language_label: "Язык",
    notifications_section: "УВЕДОМЛЕНИЯ",
    notifications_label: "Уведомления о низком заряде",
    notifications_hint: "Оповещать при 15%, 10% и 5%",
    startup_section: "АВТОЗАПУСК",
    startup_label: "Запускать вместе с Windows",
    startup_hint: "Запуск в фоновом режиме в трее",
    toast_title: "Низкий заряд",
    toast_below: "Заряд {}% или ниже",
    doc_back: "← Назад",
    about_description: "Лёгкая утилита для системного трея Windows: показывает уровень заряда беспроводных мышей, наушников и клавиатур прямо на иконке в трее.",
    about_version: "Версия",
    about_license: "Лицензия",
    about_author: "Автор",
    footer_license: "Лицензия",
    footer_security: "Безопасность",
    footer_contributing: "Участие",
};

pub fn tr(lang: Language) -> &'static Translations {
    match lang {
        Language::En => &EN,
        Language::Ru => &RU,
    }
}

fn default_notifications_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub enabled_device_ids: HashSet<String>,
    pub poll_interval_minutes: u32,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_notifications_enabled")]
    pub notifications_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled_device_ids: HashSet::new(),
            poll_interval_minutes: 5,
            language: Language::default(),
            notifications_enabled: true,
        }
    }
}

impl AppConfig {
    fn ads_path() -> Option<String> {
        std::env::current_exe()
            .ok()
            .map(|path| format!("{}:config", path.display()))
    }

    fn fallback_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|appdata| {
            PathBuf::from(appdata)
                .join("setupercent")
                .join("config.json")
        })
    }

    fn legacy_path() -> Option<PathBuf> {
        std::env::current_exe().ok().map(|mut path| {
            path.set_file_name("setupercent.json");
            path
        })
    }

    fn parse(content: &str) -> Option<Self> {
        let mut cfg = serde_json::from_str::<AppConfig>(content).ok()?;
        cfg.poll_interval_minutes = cfg.poll_interval_minutes.clamp(1, 60);
        Some(cfg)
    }

    pub fn load() -> Self {
        if let Some(path) = Self::ads_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            return cfg;
        }
        if let Some(path) = Self::fallback_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            return cfg;
        }
        if let Some(path) = Self::legacy_path()
            && let Ok(content) = fs::read_to_string(&path)
            && let Some(cfg) = Self::parse(&content)
        {
            cfg.save();
            let _ = fs::remove_file(&path);
            return cfg;
        }
        Self::default()
    }

    pub fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        if let Some(path) = Self::ads_path()
            && fs::write(&path, &json).is_ok()
        {
            return;
        }
        if let Some(path) = Self::fallback_path()
            && let Some(parent) = path.parent()
            && fs::create_dir_all(parent).is_ok()
        {
            let _ = fs::write(path, json);
        }
    }
}

#[cfg(windows)]
const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
#[cfg(windows)]
const AUTOSTART_VALUE: PCWSTR = w!("setupercent");

#[cfg(windows)]
fn win32_result(status: WIN32_ERROR) -> Result<(), String> {
    status.ok().map_err(|err| err.to_string())
}

#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_SUBKEY,
            AUTOSTART_VALUE,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
        .is_ok()
    }
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    if enabled {
        enable_autostart()
    } else {
        disable_autostart()
    }
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<(), String> {
    Err("Autostart is only supported on Windows".to_string())
}

#[cfg(windows)]
fn enable_autostart() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let command = format!("\"{}\" --minimized", exe.display());
    let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(
            wide.as_ptr().cast::<u8>(),
            wide.len() * std::mem::size_of::<u16>(),
        )
    };
    let mut key = HKEY::default();
    unsafe {
        win32_result(RegCreateKeyExW(
            HKEY_CURRENT_USER,
            RUN_SUBKEY,
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        ))?;
        let result = win32_result(RegSetValueExW(
            key,
            AUTOSTART_VALUE,
            None,
            REG_SZ,
            Some(bytes),
        ));
        let _ = RegCloseKey(key);
        result
    }
}

#[cfg(windows)]
fn disable_autostart() -> Result<(), String> {
    let mut key = HKEY::default();
    unsafe {
        let status = RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, None, KEY_SET_VALUE, &mut key);
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        win32_result(status)?;
        let status = RegDeleteValueW(key, AUTOSTART_VALUE);
        let _ = RegCloseKey(key);
        if status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            win32_result(status)
        }
    }
}
