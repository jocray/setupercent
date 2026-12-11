# Changelog

All notable changes to **setupercent** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.3] - 2026-12-10

### Added

- **Instant refresh when opening from the tray:** clicking the tray icon (or choosing “Open setupercent”) now sends an immediate refresh signal to the background worker, so the device list and battery percentages are up to date the moment the window appears — no waiting for the next scheduled poll.

### Changed

- **Smarter tray icon rendering:** the tray icon bitmap is now redrawn only when the displayed percentage actually changes (`last_percent` is tracked separately from `last_tooltip`). Switching the interface language updates only the tooltip text and the tray menu items, without re-rasterizing the icon.
- **Internal restructuring:** the codebase is split into `config` (settings, autostart, i18n), `system` (battery, notifier, tray) and `ui` (theme, icons, tabs) modules. No behavior changes beyond the fixes above — just a cleaner layout that is easier to maintain and extend.

### Fixed

- **Reliable tray startup with Windows:** tray icon creation now retries up to 5 times with a 400 ms pause between attempts. On a cold boot, when `explorer.exe` has not brought the system tray up yet, setupercent waits and retries instead of crashing with a panic — autostart via the registry Run entry is now dependable.

## [0.1.2] - 2026-12-04

### Added

- **Launch at Windows Startup:** a new STARTUP block in Settings registers setupercent under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with the `--minimized` flag, so the app starts quietly in the system tray together with Windows. The registry entry is refreshed automatically on launch if the `.exe` has been moved. Available in English and Russian.
- **Refresh Now:** a new “Refresh now” item in the tray icon's context menu triggers an immediate battery poll in the background worker — the device list, notifications and the tray icon update without blocking the UI.

### Changed

- **Lowest Battery in the Tray:** when several devices are selected, the tray icon now shows the lowest battery percentage among the connected ones, so the device that needs charging first is always visible. The tooltip lists every selected device with its current charge.