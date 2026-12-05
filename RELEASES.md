## What's New in v0.1.2
Launch at Windows Startup: A new STARTUP block in Settings registers setupercent under HKCU\Software\Microsoft\Windows\CurrentVersion\Run with the `--minimized` flag, so the app starts quietly in the system tray together with Windows. The registry entry is refreshed automatically on launch if the .exe has been moved. Available in English and Russian.
Lowest Battery in the Tray: When several devices are selected, the tray icon now shows the lowest battery percentage among the connected ones, so the device that needs charging first is always visible. The tooltip lists every selected device with its current charge.
Refresh Now: A new "Refresh now" item in the tray icon's context menu triggers an immediate battery poll in the background worker — the device list, notifications and the tray icon update without blocking the UI.
Rebranding: JOCRAY Media is now JOCRAY Lab — updated in the About tab and the license.

## What's New in v1.1.1
GitHub Link Fixed: The GitHub icon in the footer now opens the repository in your default system browser via the `open` crate, so it works even though eframe is built without default features.
No More JSON Next to the EXE: Settings are stored in an NTFS alternate data stream of the executable (`setupercent.exe:config`), with an automatic fallback to `%APPDATA%\setupercent\config.json` on file systems without ADS support (FAT32/exFAT). An existing `setupercent.json` is migrated and removed automatically.
Low-Battery Notifications: Native Windows toast notifications at 15%, 10% and 5% for the devices you track. Each threshold fires once per discharge cycle and resets after the device charges above 15%. A new NOTIFICATIONS block in Settings adds a custom toggle switch (on by default, English and Russian).
In-App Documents: License, Security and Contributing now open inside the window with a back button, a document title and scrollable text — no browser required. The active footer link is highlighted.
Cleaner Header: The version badge was removed from the main header and is now shown only on the About tab.
