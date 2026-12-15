//! MDR V2 `PLAY_NTFY_TRACK_INFO` (cmd 0xa9) parser.
//!
//! Payload layout (reverse-engineered from LinkBuds S spike captures):
//!
//! ```text
//!   [0xa9] [subcmd] (tag len utf8-bytes)* ...
//! ```
//!
//! Where `tag` is a field type (0x02 = string, others ignored), `len` is
//! the string length in bytes, and the strings appear in the order:
//! title, album, artist. Extra fields (not strings) after the string run
//! are safely skipped — some devices tack on playback flags we don't care
//! about here.

use serde::Serialize;

/// MDR V2 command byte for the track-info notification.
pub const CMD_PLAY_NTFY_TRACK_INFO: u8 = 0xa9;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NowPlaying {
    pub title: Option<String>,
    pub album: Option<String>,
    pub artist: Option<String>,
}

impl NowPlaying {
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.album.is_none() && self.artist.is_none()
    }
}

/// Parse a frame payload (starting with the command byte) into a
/// NowPlaying. Returns None if the payload isn't a TRACK_INFO frame or
/// the format is unrecognizable.
pub fn parse(payload: &[u8]) -> Option<NowPlaying> {
    if payload.first() != Some(&CMD_PLAY_NTFY_TRACK_INFO) {
        return None;
    }
    if payload.len() < 2 {
        return None;
    }

    // Skip cmd byte + 1 subcmd byte.
    let mut pos = 2;
    let mut strings: Vec<String> = Vec::new();

    while pos < payload.len() {
        let tag = payload[pos];
        pos += 1;
        match tag {
            0x02 => {
                // String field: next byte = length, then UTF-8 bytes.
                if pos >= payload.len() {
                    break;
                }
                let len = payload[pos] as usize;
                pos += 1;
                if pos + len > payload.len() {
                    break;
                }
                if let Ok(s) = std::str::from_utf8(&payload[pos..pos + len]) {
                    strings.push(s.to_string());
                }
                pos += len;
            }
            _ => {
                // Unknown tag — assume 1-byte value and keep scanning.
                pos += 1;
            }
        }
    }

    if strings.is_empty() {
        return None;
    }
    Some(NowPlaying {
        title: strings.first().cloned(),
        album: strings.get(1).cloned(),
        artist: strings.get(2).cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_three_strings_from_spike_capture() {
        // Captured from a LinkBuds S handshake during Phase 2 spike.
        #[rustfmt::skip]
        let payload: Vec<u8> = vec![
            0xa9, 0x01,
            0x02, 0x0a, b'H', b'i', b'g', b'h', b' ', b'H', b'o', b'p', b'e', b's',
            0x02, 0x13, b'P', b'r', b'a', b'y', b' ', b'f', b'o', b'r', b' ', b't', b'h', b'e', b' ', b'W', b'i', b'c', b'k', b'e', b'd',
            0x02, 0x13, b'P', b'a', b'n', b'i', b'c', b'!', b' ', b'A', b't', b' ', b'T', b'h', b'e', b' ', b'D', b'i', b's', b'c', b'o',
            0x01, 0x00,
        ];
        let np = parse(&payload).unwrap();
        assert_eq!(np.title.as_deref(), Some("High Hopes"));
        assert_eq!(np.album.as_deref(), Some("Pray for the Wicked"));
        assert_eq!(np.artist.as_deref(), Some("Panic! At The Disco"));
    }

    #[test]
    fn returns_none_for_non_track_frame() {
        assert!(parse(&[0x23, 0x01, 100, 0, 100, 0]).is_none()); // battery
    }

    #[test]
    fn handles_truncated_payload() {
        assert!(parse(&[0xa9, 0x01, 0x02, 0xff, b'a']).is_none());
    }
}
