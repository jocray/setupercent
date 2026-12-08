pub mod battery;
pub mod notifier;
pub mod tray;

pub use battery::{DeviceInfo, fetch_connected_devices};
pub use notifier::LowBatteryNotifier;
pub use tray::{TrayAction, TrayManager};