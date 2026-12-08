#[cfg(windows)]
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, WIN32_ERROR};
#[cfg(windows)]
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
#[cfg(windows)]
use windows::core::{PCWSTR, w};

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