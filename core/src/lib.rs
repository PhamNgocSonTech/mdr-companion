//! mdr-core — Sony MDR protocol over Bluetooth RFCOMM.
//!
//! Supports Windows (WinRT). Other platforms stubbed; add later.

pub mod frame;
pub mod now_playing;

pub use now_playing::NowPlaying;

#[cfg(windows)]
pub mod bt;

#[cfg(windows)]
pub mod battery;

#[cfg(windows)]
pub use battery::{BatteryReport, Side, read_battery, read_battery_on};

#[cfg(windows)]
pub use bt::{Device, Session, MDR_V1, MDR_V2, last_now_playing};
