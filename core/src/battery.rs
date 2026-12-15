//! High-level battery query for Sony MDR devices.

use crate::bt::{Device, Session, MDR_V2};
use crate::frame::Frame;
use anyhow::{Result, bail};
use serde::Serialize;
use std::time::Duration;

/// MDR V2 command bytes.
const CMD_GET_PROTOCOL_INFO: u8 = 0x00;
const CMD_POWER_GET_STATUS: u8 = 0x22;
const CMD_POWER_RET_STATUS: u8 = 0x23;
const INQUIRE_LEFT_RIGHT: u8 = 0x01;
const INQUIRE_CRADLE: u8 = 0x02;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Side {
    pub percent: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BatteryReport {
    pub device_name: String,
    pub left: Side,
    pub right: Side,
    pub case: Side,
}

/// Find a paired Sony device by name substring and read L/R + case battery.
///
/// Opens a fresh RFCOMM session each call. For an app that polls, prefer
/// `Session::open` once and reuse via the lower-level API.
pub fn read_battery(name_substring: &str) -> Result<BatteryReport> {
    let dev = Device::find(name_substring)?;
    let mut sess = Session::open(&dev, MDR_V2)?;
    read_battery_on(&mut sess)
}

/// Same as `read_battery` but reuses an open session.
pub fn read_battery_on(sess: &mut Session) -> Result<BatteryReport> {
    // Handshake — some devices silently drop queries without it.
    sess.request_and_drain(&[CMD_GET_PROTOCOL_INFO], 1200)?;

    let lr = sess.request(
        &[CMD_POWER_GET_STATUS, INQUIRE_LEFT_RIGHT],
        |f| is_battery(f, INQUIRE_LEFT_RIGHT),
        Duration::from_millis(2000),
    )?;
    let (left, right) = parse_lr(&lr)?;

    let cr = sess.request(
        &[CMD_POWER_GET_STATUS, INQUIRE_CRADLE],
        |f| is_battery(f, INQUIRE_CRADLE),
        Duration::from_millis(2000),
    )?;
    let case = parse_cradle(&cr)?;

    Ok(BatteryReport {
        device_name: sess.device_name.clone(),
        left,
        right,
        case,
    })
}

fn is_battery(f: &Frame, inquire: u8) -> bool {
    f.payload.first() == Some(&CMD_POWER_RET_STATUS)
        && f.payload.get(1) == Some(&inquire)
}

fn parse_lr(f: &Frame) -> Result<(Side, Side)> {
    if f.payload.len() < 6 {
        bail!("L/R payload too short: {:02x?}", f.payload);
    }
    Ok((
        Side {
            percent: f.payload[2],
            charging: f.payload[3] != 0,
        },
        Side {
            percent: f.payload[4],
            charging: f.payload[5] != 0,
        },
    ))
}

fn parse_cradle(f: &Frame) -> Result<Side> {
    if f.payload.len() < 4 {
        bail!("cradle payload too short: {:02x?}", f.payload);
    }
    Ok(Side {
        percent: f.payload[2],
        charging: f.payload[3] != 0,
    })
}
