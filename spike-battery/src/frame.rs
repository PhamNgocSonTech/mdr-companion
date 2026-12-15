// MDR frame format (from libmdr/Command.cpp):
//
//   > [ ESCAPED( Type(1) | Seq(1) | LenBE32(4) | Payload(N) | Checksum(1) ) ] <
//
//   Start marker : 0x3E
//   End marker   : 0x3C
//   Escape sentry: 0x3D
//   Escape rules :
//     0x3C → 0x3D 0x2C
//     0x3D → 0x3D 0x2D
//     0x3E → 0x3D 0x2E
//   Checksum     : 1-byte modular sum of (Type + Seq + Len + Payload)
//   Length       : big-endian uint32, length of UNESCAPED payload only.

use anyhow::{Result, bail};

pub const START: u8 = 0x3E;
pub const END: u8 = 0x3C;
pub const ESC: u8 = 0x3D;

#[derive(Debug)]
pub struct Frame {
    pub data_type: u8,
    pub seq: u8,
    pub payload: Vec<u8>,
}

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b))
}

fn escape(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() * 2);
    for &b in data {
        match b {
            0x3C => {
                out.push(ESC);
                out.push(0x2C);
            }
            0x3D => {
                out.push(ESC);
                out.push(0x2D);
            }
            0x3E => {
                out.push(ESC);
                out.push(0x2E);
            }
            _ => out.push(b),
        }
    }
    out
}

fn unescape(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        if data[i] == ESC && i + 1 < data.len() {
            let decoded = match data[i + 1] {
                0x2C => 0x3C,
                0x2D => 0x3D,
                0x2E => 0x3E,
                other => other, // malformed; pass through
            };
            out.push(decoded);
            i += 2;
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}

pub fn pack(data_type: u8, seq: u8, payload: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(7 + payload.len());
    body.push(data_type);
    body.push(seq);
    let len = payload.len() as u32;
    body.extend_from_slice(&len.to_be_bytes());
    body.extend_from_slice(payload);
    body.push(checksum(&body));

    let mut frame = Vec::with_capacity(body.len() * 2 + 2);
    frame.push(START);
    frame.extend_from_slice(&escape(&body));
    frame.push(END);
    frame
}

pub fn unpack(raw: &[u8]) -> Result<Frame> {
    if raw.len() < 3 {
        bail!("frame too short ({} bytes)", raw.len());
    }
    if raw[0] != START {
        bail!("bad start marker 0x{:02x}", raw[0]);
    }
    if *raw.last().unwrap() != END {
        bail!("bad end marker 0x{:02x}", raw.last().unwrap());
    }

    let body = unescape(&raw[1..raw.len() - 1]);
    if body.len() < 7 {
        bail!("body too short ({} bytes)", body.len());
    }

    let data_type = body[0];
    let seq = body[1];
    let len = u32::from_be_bytes([body[2], body[3], body[4], body[5]]) as usize;

    if body.len() < 6 + len + 1 {
        bail!(
            "truncated: declared payload len {}, body has {} bytes",
            len,
            body.len()
        );
    }

    let payload = body[6..6 + len].to_vec();
    let got = body[6 + len];
    let want = checksum(&body[..6 + len]);
    if got != want {
        bail!("checksum mismatch: got 0x{:02x}, want 0x{:02x}", got, want);
    }

    Ok(Frame {
        data_type,
        seq,
        payload,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_simple() {
        let payload = [0x10, 0x01]; // GET_BATTERY_LEVEL(LEFT_RIGHT)
        let raw = pack(0x00, 0, &payload);
        assert_eq!(raw[0], START);
        assert_eq!(*raw.last().unwrap(), END);
        let f = unpack(&raw).unwrap();
        assert_eq!(f.data_type, 0x00);
        assert_eq!(f.seq, 0);
        assert_eq!(f.payload, payload);
    }

    #[test]
    fn escapes_markers_inside_payload() {
        let payload = [0x3C, 0x3D, 0x3E]; // all three special bytes
        let raw = pack(0x00, 0, &payload);
        // Must not contain raw 0x3C or 0x3E except at boundaries.
        assert!(raw[1..raw.len() - 1].iter().all(|&b| b != 0x3C && b != 0x3E));
        let f = unpack(&raw).unwrap();
        assert_eq!(f.payload, payload);
    }

    #[test]
    fn example_from_c_impl() {
        // DATA | seq=0 | len=00000002 | 10 01 | sum
        // 10 + 01 = 0x11; type+seq+len bytes = 00+00+00+00+00+02 = 0x02
        // total sum = 0x13
        let raw = pack(0x00, 0, &[0x10, 0x01]);
        // Unescaped body (what goes between markers, before escape):
        // 00 00 00 00 00 02 10 01 13
        // None of those bytes are 3C/3D/3E, so frame is just: 3E .. 3C
        assert_eq!(
            raw,
            vec![0x3E, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x10, 0x01, 0x13, 0x3C]
        );
    }
}
