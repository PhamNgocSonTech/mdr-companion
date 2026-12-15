//! Windows RFCOMM transport for MDR.

use crate::frame::{self, Frame, ty};
use crate::now_playing::{self, NowPlaying};
use anyhow::{Context, Result, anyhow, bail};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Latest `PLAY_NTFY_TRACK_INFO` seen on any session's drain. The device
/// pushes this spontaneously when music starts/changes, so we opportunistically
/// cache it here and expose via [`last_now_playing`].
static LAST_NP: OnceLock<Mutex<Option<NowPlaying>>> = OnceLock::new();
fn np_cell() -> &'static Mutex<Option<NowPlaying>> {
    LAST_NP.get_or_init(|| Mutex::new(None))
}

/// Returns the most recent now-playing info observed on any RFCOMM session.
/// Resets to None when a disconnect event fires (caller responsibility — this
/// module doesn't track connection state).
pub fn last_now_playing() -> Option<NowPlaying> {
    np_cell().lock().ok().and_then(|g| g.clone())
}

/// Clear the cached now-playing — caller uses this when transitioning to
/// "disconnected" so we don't keep showing a stale song after the earbuds
/// go away.
pub fn clear_now_playing() {
    if let Ok(mut g) = np_cell().lock() {
        *g = None;
    }
}
use windows::{
    Devices::{
        Bluetooth::{BluetoothDevice, Rfcomm::RfcommServiceId},
        Enumeration::DeviceInformation,
    },
    Networking::Sockets::{SocketProtectionLevel, StreamSocket},
    Storage::Streams::{DataReader, DataWriter, InputStreamOptions},
    core::GUID,
};

/// Sony MDR V2 service UUID (LinkBuds S, WF-1000XM4, mid-gen).
pub const MDR_V2: &str = "956C7B26-D49A-4BA8-B03F-B17D393CB6E2";
/// Sony MDR V1 service UUID (XM4 and older).
pub const MDR_V1: &str = "96CC203E-5068-46AD-B32D-E316F5E069BA";

/// A paired, connectable Sony device on the system.
pub struct Device {
    pub name: String,
    info: DeviceInformation,
}

impl Device {
    /// Find the first paired BT device whose name contains `name_substring`.
    pub fn find(name_substring: &str) -> Result<Self> {
        let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true)?;
        let devices = DeviceInformation::FindAllAsyncAqsFilter(&selector)?.get()?;
        for d in devices {
            let n = d.Name()?.to_string();
            if n.to_lowercase().contains(&name_substring.to_lowercase()) {
                return Ok(Self { name: n, info: d });
            }
        }
        Err(anyhow!(
            "no paired Bluetooth device whose name contains `{name_substring}`"
        ))
    }
}

/// Open RFCOMM socket to the given MDR service UUID.
pub struct Session {
    pub device_name: String,
    socket: StreamSocket,
    seq: u8,
}

impl Session {
    pub fn open(device: &Device, service_uuid: &str) -> Result<Self> {
        let bt = BluetoothDevice::FromIdAsync(&device.info.Id()?)?.get()?;
        let uuid: GUID = service_uuid.into();
        let service_id = RfcommServiceId::FromUuid(uuid)?;
        let services = bt.GetRfcommServicesForIdAsync(&service_id)?.get()?;
        let list = services.Services()?;
        if list.Size()? == 0 {
            bail!("device exposes no RFCOMM service for UUID {service_uuid}");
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

        Ok(Self {
            device_name: device.name.clone(),
            socket,
            seq: 0,
        })
    }

    /// Send a DATA_MDR frame with an auto-flipped seq number, then wait up to
    /// `timeout` for a response frame matching `pred` (while auto-ACKing
    /// every non-ACK frame seen).
    pub fn request(
        &mut self,
        payload: &[u8],
        pred: impl Fn(&Frame) -> bool,
        timeout: Duration,
    ) -> Result<Frame> {
        self.send(ty::DATA_MDR, self.seq, payload)?;
        self.seq ^= 1;
        self.drain(pred, timeout)?
            .ok_or_else(|| anyhow!("no matching response within {:?}", timeout))
    }

    /// Fire a request, drain whatever comes back for `drain_ms`, discard.
    /// Useful for the handshake (we don't care about the payload content).
    pub fn request_and_drain(&mut self, payload: &[u8], drain_ms: u64) -> Result<()> {
        self.send(ty::DATA_MDR, self.seq, payload)?;
        self.seq ^= 1;
        let _ = self.drain(|_| false, Duration::from_millis(drain_ms))?;
        Ok(())
    }

    fn send(&self, data_type: u8, seq: u8, payload: &[u8]) -> Result<()> {
        let bytes = frame::pack(data_type, seq, payload);
        let writer = DataWriter::CreateDataWriter(&self.socket.OutputStream()?)?;
        writer.WriteBytes(&bytes)?;
        writer.StoreAsync()?.get()?;
        writer.DetachStream()?;
        Ok(())
    }

    fn send_ack(&self, received_seq: u8) -> Result<()> {
        let ack_seq = 1 - (received_seq & 1);
        self.send(ty::ACK, ack_seq, &[])
    }

    /// Read frames until `pred` matches, auto-ACKing all non-ACK frames.
    fn drain(
        &self,
        pred: impl Fn(&Frame) -> bool,
        budget: Duration,
    ) -> Result<Option<Frame>> {
        let deadline = Instant::now() + budget;
        let reader = DataReader::CreateDataReader(&self.socket.InputStream()?)?;
        reader.SetInputStreamOptions(InputStreamOptions::Partial)?;

        let mut buf: Vec<u8> = Vec::with_capacity(512);
        let result = loop {
            if Instant::now() >= deadline {
                break Ok(None);
            }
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
            } else {
                std::thread::sleep(Duration::from_millis(20));
            }

            let mut matched: Option<Frame> = None;
            loop {
                let Some(start) = buf.iter().position(|&b| b == frame::START) else { break };
                let Some(end_rel) = buf[start + 1..].iter().position(|&b| b == frame::END) else { break };
                let end = start + 1 + end_rel;
                let raw: Vec<u8> = buf[start..=end].to_vec();
                buf.drain(..=end);
                match frame::unpack(&raw) {
                    Ok(f) => {
                        if f.data_type != ty::ACK {
                            self.send_ack(f.seq).ok();
                        }
                        // Opportunistically cache PLAY_NTFY_TRACK_INFO.
                        if let Some(np) = now_playing::parse(&f.payload) {
                            if let Ok(mut g) = np_cell().lock() {
                                *g = Some(np);
                            }
                        }
                        if pred(&f) {
                            matched = Some(f);
                            break;
                        }
                    }
                    Err(_) => {
                        // skip malformed; keep draining
                    }
                }
            }
            if matched.is_some() {
                break Ok(matched);
            }
        };

        reader.DetachStream().ok();
        result.context("RFCOMM read failed")
    }
}
