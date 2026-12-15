# mdr-companion

A Windows companion for Sony headphones speaking the **MDR (Music Drive Recorder)** protocol over Bluetooth RFCOMM.

Shows per-earbud and case battery, charging state, and connection toasts in the tray — without opening Sony's mobile app.

## Supported devices (planned)

| Device       | Model      | Status        |
|--------------|------------|---------------|
| LinkBuds S   | WF-LS900N  | In progress   |
| WF-1000XM4   | WF-1000XM4 | Planned       |
| WF-1000XM5   | WF-1000XM5 | Planned       |
| WH-1000XM5   | WH-1000XM5 | Planned       |

## Stack

- **Rust** + **Tauri 2** — desktop shell
- **windows-rs** + **bluetooth-rust** — RFCOMM over `Windows.Devices.Bluetooth.Rfcomm`
- **Vue 3** + **Tailwind** — frontend, design language shared with [nexora](https://github.com/PhamNgocSonTech/Nexora)

## Project layout

```
mdr-companion/
├── spike-battery/      CLI spike — reverse MDR battery command
├── core/               MDR protocol library (post-spike)
├── app/                Tauri 2 shell + Vue frontend (post-spike)
├── tray/               Windows tray icon (post-spike)
└── docs/
    └── MDR_PROTOCOL.md Protocol notes from reversing SonyHeadphonesClient
```

## Status

Phase 1 — protocol reverse.
