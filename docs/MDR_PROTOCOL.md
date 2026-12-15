# MDR Protocol — reverse-engineering notes

Sources:
- `mdr-protocol` (AndreasOlofsson) — packet reference derived from Sony Headphones Connect APK (dex2jar + fernflower) and btsnoop captures.
- `mos9527/SonyHeadphonesClient` fork — C++ `libmdr` with generated protocol tables for V1T1/V1T2/V2T1/V2T2, plus Windows/Linux/iOS/macOS/Android/Emscripten transports.

## Transport

Sony headphones expose MDR over Bluetooth Classic **RFCOMM** (via SDP) for V1/V2, and over **BLE GATT** for the newest line (XM5+).

Service UUIDs (`libmdr/include/mdr-c/Base.h`):

| Protocol | UUID                                     | Devices                 |
|----------|------------------------------------------|-------------------------|
| V1 (SDP) | `96CC203E-5068-46AD-B32D-E316F5E069BA`   | WF-1000XM4 and older    |
| V2 (SDP) | `956C7B26-D49A-4BA8-B03F-B17D393CB6E2`   | **LinkBuds S, mid-gen** |
| BLE      | `5B833E20-6BC7-4802-8E9A-723CECA4BD8F`   | XM5 and newer           |

For **LinkBuds S (WF-LS900N)**: try V2 first, fall back to V1. Windows path: `Windows.Devices.Bluetooth.Rfcomm` + `RfcommDeviceService.FromIdAsync` + `StreamSocket.ConnectAsync`.

## Frame format

```
> ESCAPE( DataType(1) | Seq(1) | DataLenBE(4) | Payload(N) | Checksum(1) ) <
```

| Field      | Value                                              |
|------------|----------------------------------------------------|
| Start      | `0x3E` (`>`)                                        |
| End        | `0x3C` (`<`)                                        |
| Escape     | `0x3D` (`=`) — sentry                               |
| Checksum   | 1-byte modular sum of (DataType + Seq + Len + Payload) |
| DataLen    | big-endian int32, **length of unescaped payload**   |

Escape table (applied AFTER checksum, BEFORE framing):

| Raw byte | Escaped bytes |
|----------|---------------|
| `0x3C`   | `0x3D 0x2C`   |
| `0x3D`   | `0x3D 0x2D`   |
| `0x3E`   | `0x3D 0x2E`   |

DataType enum (`libmdr/include/mdr/Protocol.hpp`):

| Value | Name                | Use                                |
|-------|---------------------|-------------------------------------|
| `0x00`| DATA                | Normal request expecting ACK        |
| `0x01`| ACK                 | Acknowledgment                      |
| `0x0D`| DATA_COMMON         | Common-category DATA                |
| `0x1C`| SHOT_MDR            | Fire-and-forget                     |

Sequence number: alternates 0/1 per side, acts as nonce for ACK pairing.

## Battery packet

Command byte `0x10` = `COMMON_GET_BATTERY_LEVEL`. Response byte `0x11` = `COMMON_RET_BATTERY_LEVEL`. Notification byte `0x13` = `COMMON_NTFY_BATTERY_LEVEL` (sent automatically after you've asked once).

### Payload layouts

`InquiredType` first byte selects which battery:

**V1T1 enum** (`libmdr/include/mdr/Generated/ProtocolV1T1.hpp:198`):
```
BATTERY            = 0x00   // single device
LEFT_RIGHT_BATTERY = 0x01   // earbuds (L + R)
CRADLE_BATTERY     = 0x02   // case
```

**mdr-protocol docs** (AndreasOlofsson) give slightly different values:
```
BATTERY            = 0x00
LEFT_RIGHT_BATTERY = 0x02
CRADLE_BATTERY     = 0x03
```

Discrepancy — probably protocol version difference. Phase 2 spike will try V1T1 values first (empirically used by the C++ client that works on LinkBuds S per mos9527 fork matrix), fall back to the other set on no response.

### Response payload for LinkBuds S

```
GET request  :  10 <InquiredType>
                   ^cmd

RET LEFT_RIGHT (earbuds):
  11 01 <L%> <L_charging 0/1> <R%> <R_charging 0/1>

RET CRADLE (case):
  11 02 <case%> <case_charging 0/1>
```

Three separate requests needed to get all 3 numbers. LinkBuds S supports all three per the mos9527 device-support doc (status: untested — this is what Phase 2 confirms).

## Handshake

First packet must be `CONNECT_GET_PROTOCOL_INFO` (cmd `0x00`). Without it some devices silently drop battery requests. Flow:

```
App → Device   CONNECT_GET_PROTOCOL_INFO
Device → App   CONNECT_RET_PROTOCOL_INFO  (+ ACK)
App → Device   COMMON_GET_BATTERY_LEVEL 0x01
Device → App   COMMON_RET_BATTERY_LEVEL 0x01 L% Lchg R% Rchg
App → Device   COMMON_GET_BATTERY_LEVEL 0x02
Device → App   COMMON_RET_BATTERY_LEVEL 0x02 case% casechg
```

After that, `COMMON_NTFY_BATTERY_LEVEL 0x13` arrives unprompted when any value changes.

## Phase-2 implications

Rust spike (`spike-battery/`) needs:

1. `bluetooth-rust 0.3.5` — enumerate paired BT, open RFCOMM to V2 UUID. (If crate's Windows backend proves flaky, fall back to direct `windows-rs` + `Windows::Devices::Bluetooth::Rfcomm`.)
2. Hand-coded pack/unpack for the frame format above (~60 lines Rust).
3. 3 consecutive GETs: handshake → L/R → cradle.
4. Print: `LinkBuds S — L 85% R 83% · case 60% (not charging)`.

Verify against: Windows Settings → Bluetooth & devices → LinkBuds S → battery readout (which shows only one combined number; L/R/case split is our value-add).

## Risks

- **Protocol variant guess wrong**: LinkBuds S might actually be V2T1 or V2T2, not V1T1. Generated headers for V2 exist in `libmdr/include/mdr/Generated/ProtocolV2*.hpp`; grep didn't find `BatteryInquiredType` there — likely means V2 inherits V1T1's definition. Confirm empirically.
- **BatteryInquiredType value mismatch**: mdr-protocol repo vs mos9527 fork disagree (0x02/0x03 vs 0x01/0x02). Spike tries both.
- **RFCOMM channel discovery**: Windows SDP needs the service UUID resolved to a channel. `bluetooth-rust 0.3.5`'s Windows backend should handle this; if not, the escape hatch is enumerating `RfcommDeviceService` instances directly via WinRT.

## Verdict for Phase 2

**GO**. The protocol is fully documented at the byte level, three independent reference implementations exist, and LinkBuds S is listed as covered by the mos9527 fork (albeit "untested" for battery specifically). Risk is bounded to protocol-variant ambiguity, resolved by trying 2 sets of enum values.
