// mdr-companion / spike-battery
//
// Goal: read L%, R%, case% + charging from Sony LinkBuds S via Bluetooth
// RFCOMM, using the MDR (Music Drive Recorder) protocol over Windows WinRT.
//
// Protocol reference: ../docs/MDR_PROTOCOL.md
//
// Flow:
//   1. Enumerate paired BT devices, find "LinkBuds S".
//   2. Open RFCOMM StreamSocket to MDR service UUID (V2).
//   3. Send CONNECT_GET_PROTOCOL_INFO (handshake required).
//   4. Send COMMON_GET_BATTERY_LEVEL(LEFT_RIGHT) → parse L/R + charging.
//   5. Send COMMON_GET_BATTERY_LEVEL(CRADLE)     → parse case + charging.
//   6. Print; exit.

use anyhow::{Context, Result, anyhow, bail};
use std::time::{Duration, Instant};
use windows::{
    Devices::{
        Bluetooth::{BluetoothDevice, Rfcomm::RfcommServiceId},
        Enumeration::DeviceInformation,
    },
    Networking::Sockets::{SocketProtectionLevel, StreamSocket},
    Storage::Streams::{DataReader, DataWriter, InputStreamOptions},
    core::GUID,
};

mod frame;
use frame::{Frame, pack, unpack};

// Sony MDR service UUIDs
const MDR_V2: &str = "956C7B26-D49A-4BA8-B03F-B17D393CB6E2";

// MDR command bytes (first byte of frame payload).
// V2 protocol (used by LinkBuds S) reorganized the command space:
// 0x10 in V1 was COMMON_GET_BATTERY_LEVEL; in V2 it's COMMON_GET_CAPABILITY.
// Battery queries live under POWER_* category now.
const CMD_GET_PROTOCOL_INFO: u8 = 0x00;
const CMD_POWER_GET_STATUS: u8 = 0x22;
const CMD_POWER_RET_STATUS: u8 = 0x23;

// PowerInquiredType (second byte of GET/RET payload).
const INQUIRE_LEFT_RIGHT: u8 = 0x01;
const INQUIRE_CRADLE: u8 = 0x02;

// MDR frame data_type.
const DATA_MDR: u8 = 0x0c; // app → device, expects ACK + response
const ACK: u8 = 0x01; // either direction, no payload

fn main() -> Result<()> {
    println!("mdr-companion / spike-battery");
    println!("searching paired Bluetooth devices...");

    let dev = find_linkbuds()?;
    let name = dev.Name()?.to_string();
    println!("found: {name}");

    println!("opening RFCOMM to MDR v2 service...");
    let socket = connect_rfcomm(&dev)?;
    println!("connected");

    let mut seq: u8 = 0;

    println!("\n[1/3] handshake: CONNECT_GET_PROTOCOL_INFO");
    send(&socket, DATA_MDR, seq, &[CMD_GET_PROTOCOL_INFO])?;
    seq ^= 1;
    drain_for(&socket, Duration::from_millis(1500), |_| false).ok();
    println!("      (handshake drained)");

    println!("\n[2/3] POWER_GET_STATUS(LEFT_RIGHT_BATTERY)");
    send(
        &socket,
        DATA_MDR,
        seq,
        &[CMD_POWER_GET_STATUS, INQUIRE_LEFT_RIGHT],
    )?;
    seq ^= 1;
    let f = drain_for(&socket, Duration::from_millis(2500), |f| {
        f.payload.first() == Some(&CMD_POWER_RET_STATUS)
            && f.payload.get(1) == Some(&INQUIRE_LEFT_RIGHT)
    })?
    .ok_or_else(|| anyhow!("no L/R battery response"))?;

    if f.payload.len() < 6 {
        bail!("L/R battery payload too short: {:02x?}", f.payload);
    }
    let l_pct = f.payload[2];
    let l_chg = f.payload[3] != 0;
    let r_pct = f.payload[4];
    let r_chg = f.payload[5] != 0;

    println!("\n[3/3] POWER_GET_STATUS(CRADLE_BATTERY)");
    send(
        &socket,
        DATA_MDR,
        seq,
        &[CMD_POWER_GET_STATUS, INQUIRE_CRADLE],
    )?;
    let f = drain_for(&socket, Duration::from_millis(2500), |f| {
        f.payload.first() == Some(&CMD_POWER_RET_STATUS)
            && f.payload.get(1) == Some(&INQUIRE_CRADLE)
    })?
    .ok_or_else(|| anyhow!("no cradle response"))?;

    if f.payload.len() < 4 {
        bail!("Case battery payload too short: {:02x?}", f.payload);
    }
    let c_pct = f.payload[2];
    let c_chg = f.payload[3] != 0;

    println!("\n═══════════════════════════════════════");
    println!("  {name}");
    println!(
        "  L {l_pct:3}% {}   R {r_pct:3}% {}   case {c_pct:3}% {}",
        bolt(l_chg),
        bolt(r_chg),
        bolt(c_chg)
    );
    println!("═══════════════════════════════════════");
    Ok(())
}

fn bolt(charging: bool) -> &'static str {
    if charging { "⚡" } else { "  " }
}

// ───── Bluetooth / RFCOMM ─────────────────────────────────────────

fn find_linkbuds() -> Result<DeviceInformation> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)?;
    let devices = DeviceInformation::FindAllAsyncAqsFilter(&selector)?.get()?;

    for d in devices {
        let n = d.Name()?.to_string();
        println!("  paired: {n}");
        if n.contains("LinkBuds S") || n.contains("WF-LS900N") {
            return Ok(d);
        }
    }
    Err(anyhow!(
        "no paired LinkBuds S found — pair in Windows Settings first"
    ))
}

fn connect_rfcomm(dev: &DeviceInformation) -> Result<StreamSocket> {
    let bt = BluetoothDevice::FromIdAsync(&dev.Id()?)?.get()?;

    let uuid: GUID = MDR_V2.into();
    let service_id = RfcommServiceId::FromUuid(uuid)?;

    let services = bt.GetRfcommServicesForIdAsync(&service_id)?.get()?;
    let list = services.Services()?;
    if list.Size()? == 0 {
        bail!("device exposes no MDR v2 RFCOMM service (UUID {MDR_V2})");
    }
    let svc = list.GetAt(0)?;

    let socket = StreamSocket::new()?;
    socket
        .ConnectWithProtectionLevelAsync(
            &svc.ConnectionHostName()?,
            &svc.ConnectionServiceName()?,
            SocketProtectionLevel::BluetoothEncryptionAllowNullAuthentication,
        )?
        .get()?;
    Ok(socket)
}

fn send(socket: &StreamSocket, data_type: u8, seq: u8, payload: &[u8]) -> Result<()> {
    let bytes = pack(data_type, seq, payload);
    println!("  → {} bytes: {:02x?}", bytes.len(), bytes);
    let writer = DataWriter::CreateDataWriter(&socket.OutputStream()?)?;
    writer.WriteBytes(&bytes)?;
    writer.StoreAsync()?.get()?;
    writer.DetachStream()?;
    Ok(())
}

/// Send ACK with seq = 1 - received_seq (per libmdr).
/// Without this the device keeps retransmitting its DATA frames.
fn send_ack(socket: &StreamSocket, received_seq: u8) -> Result<()> {
    let ack_seq = 1 - (received_seq & 1);
    let bytes = pack(ACK, ack_seq, &[]);
    println!("  ⇡ ACK seq={ack_seq}");
    let writer = DataWriter::CreateDataWriter(&socket.OutputStream()?)?;
    writer.WriteBytes(&bytes)?;
    writer.StoreAsync()?.get()?;
    writer.DetachStream()?;
    Ok(())
}

/// Keep reading frames until `pred` matches one, or the budget elapses.
/// Returns Ok(Some(frame)) on match, Ok(None) on timeout with no match,
/// Err on transport error.
fn drain_for<F>(socket: &StreamSocket, budget: Duration, pred: F) -> Result<Option<Frame>>
where
    F: Fn(&Frame) -> bool,
{
    let deadline = Instant::now() + budget;
    let reader = DataReader::CreateDataReader(&socket.InputStream()?)?;
    reader.SetInputStreamOptions(InputStreamOptions::Partial)?;

    let mut buf: Vec<u8> = Vec::with_capacity(512);
    let result = loop {
        if Instant::now() >= deadline {
            break Ok(None);
        }

        // LoadAsync returns whatever's available immediately (Partial mode).
        let op = match reader.LoadAsync(256) {
            Ok(o) => o,
            Err(e) => break Err(anyhow::Error::from(e)),
        };
        let n = match op.get() {
            Ok(n) => n,
            Err(e) => break Err(anyhow::Error::from(e)),
        };

        if n > 0 {
            let mut chunk = vec![0u8; n as usize];
            if let Err(e) = reader.ReadBytes(&mut chunk) {
                break Err(anyhow::Error::from(e));
            }
            buf.extend_from_slice(&chunk);
            println!("  ← {n} bytes (buf={})", buf.len());
        } else {
            std::thread::sleep(Duration::from_millis(20));
        }

        // Extract every complete frame from buffer, test against pred.
        let mut matched: Option<Frame> = None;
        loop {
            let Some(start) = buf.iter().position(|&b| b == 0x3E) else { break };
            let Some(end_rel) = buf[start + 1..].iter().position(|&b| b == 0x3C) else { break };
            let end = start + 1 + end_rel;
            let raw: Vec<u8> = buf[start..=end].to_vec();
            buf.drain(..=end);
            match unpack(&raw) {
                Ok(f) => {
                    println!(
                        "  ✓ frame: type={:02x} seq={} payload={:02x?}",
                        f.data_type, f.seq, f.payload
                    );
                    // Any DATA/DATA_MDR/*_MDR_* frame needs an ACK back, else
                    // device retransmits (seen empirically with LEA_NTFY_STATUS).
                    // ACKs themselves (type=0x01) don't need acknowledgment.
                    if f.data_type != ACK {
                        send_ack(socket, f.seq)?;
                    }
                    if pred(&f) {
                        matched = Some(f);
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("  ! unpack error: {e}  raw={:02x?}", raw);
                }
            }
        }
        if matched.is_some() {
            break Ok(matched);
        }
    };

    reader.DetachStream().ok();
    result.context("read loop failed")
}
