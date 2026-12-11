<div align="center">
  <img src="assets/README/setupercent_banner.png" alt="setupercent Banner" width="100%" />

  <h1>setupercent</h1>

  <p><strong>A Windows system-tray utility that keeps the battery level of your wireless mice, headphones, and keyboards right where you need it.</strong></p>

  <p>
    <a href="https://github.com/jocray/setupercent/releases/latest"><strong>Download Latest Release</strong></a> ·
    <a href="README_ru.md">Русская версия</a> ·
    <a href="CHANGELOG.md">Changelog</a>
  </p>

  <p>
    <img src="https://img.shields.io/badge/version-0.1.3-7C6DF2?style=flat-square" alt="Version 0.1.3" />
    <img src="https://img.shields.io/badge/license-MIT-3FB950?style=flat-square" alt="MIT License" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-1E90D6?style=flat-square" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/by-JOCRAY%20Lab-171717?style=flat-square" alt="JOCRAY Lab" />
  </p>
</div>

## Why setupercent?

Wireless mice die at the worst possible moment. Headphones run out mid-call. Keyboards disconnect while you're typing. Windows only shows battery levels for these devices in Bluetooth settings — and even then, not always and not for everything.

setupercent fixes that: it puts the battery percentage right in the system tray and keeps it up to date in the background. One glance at the taskbar and you know when it's time to charge.

## What You Can Do

- **Battery in the tray** — the number lives right on the icon, always visible, no extra clicks.
- **Works with any wireless device** that reports battery to the system: mice, headphones, keyboards, gamepads.
- **Multiple devices** — pick the ones you care about from a list. The tray icon shows the lowest battery among the selected devices, and hovering it lists every selected device with its percentage.
- **Low-battery alerts** — native Windows notifications at 15%, 10% and 5%. Each threshold fires once per discharge cycle and resets after the device charges above 15%. Toggle them on or off in Settings.
- **Refresh now** — force an immediate battery update from the tray icon's context menu, no waiting for the next interval.
- **Launch at Windows startup** — an optional toggle in Settings starts setupercent minimized in the tray when Windows boots (a per-user registry Run entry, no admin rights needed).
- **Clean sidebar navigation** — switch effortlessly between Home, Settings, and About tabs.
- **Built-in documents** — License and Contributing open right inside the window with a back button and scrollable text.
- **Configurable interval** — from 1 to 60 minutes, so the system isn't polled needlessly.
- **Runs quietly** — the window hides to the tray when closed, nothing floats on top of your other windows.
- **English and Russian** — switch languages with one click in the Settings tab.
- **Lightweight** — about 2 MB, no frameworks, no WebView, barely uses any memory.

## Interface & Workflow

<p align="center">
  <img src="assets/README/docs/preview_main.png" width="480" alt="Main window">
</p>
<p align="center"><em>A device is selected — its battery shows up in the tray</em></p>

<p align="center">
  <img src="assets/README/docs/preview_multi.png" width="480" alt="Multiple devices">
</p>
<p align="center"><em>Track several devices at once — the tray shows the lowest battery among them</em></p>

<p align="center">
  <img src="assets/README/docs/preview_hover.png" width="480" alt="Hover highlight">
</p>
<p align="center"><em>Cards highlight on hover, so you always see what you're about to pick</em></p>

<p align="center">
  <img src="assets/README/docs/preview_empty.png" width="480" alt="No devices found">
</p>
<p align="center"><em>No compatible devices yet — the Home tab tells you right away</em></p>

<p align="center">
  <img src="assets/README/docs/preview_settings.png" width="480" alt="Settings tab">
</p>
<p align="center"><em>Refresh interval, low-battery alerts, startup options and interface language in Settings</em></p>

<p align="center">
  <img src="assets/README/docs/preview_about.png" width="480" alt="About tab">
</p>
<p align="center"><em>Version, license and credits on the About tab</em></p>

<p align="center">
  <img src="assets/README/docs/preview_doc.png" width="480" alt="Built-in document viewer">
</p>
<p align="center"><em>License and Contributing open inside the app — no browser needed</em></p>

## How to Use

1. Launch `setupercent.exe` — the window opens right away, the tray icon appears.
2. Tick the devices you want to keep an eye on in the Home tab.
3. Open Settings to set a refresh interval (e.g. 5 minutes), toggle low-battery alerts, enable launch at Windows startup and choose your language.
4. Close the window. It tucks into the tray, and the battery percentage keeps updating in the background.
5. To bring the window back, click the tray icon. Its context menu also offers “Refresh now” for an instant battery update and “Quit” to exit.

## Installation

Grab the latest version from the [Releases](https://github.com/jocray/setupercent/releases) page and run it — no installation needed. Settings are saved automatically without creating any extra files next to the `.exe`: on NTFS they live in an alternate data stream of the executable itself, and on drives without ADS support (FAT32/exFAT) they fall back to `%APPDATA%\setupercent`.

### Requirements

- Windows 10 or 11 (x64)
- A device that reports its battery level through the standard Windows interface (most modern Bluetooth mice, headphones, and keyboards)

## Under the Hood & Local Development

The project is open — source, build instructions, and the full version history live in the [GitHub repository](https://github.com/jocray/setupercent). The README previews are generated by `generate_previews.py` (Pillow). Found a bug or have an idea? Open an issue.

## License

Released under the [MIT License](LICENSE) · Created by JOCRAY Lab.