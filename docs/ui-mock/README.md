# UI Mock — mdr-companion

Static SVG comps locking design direction **before** building Tauri + Vue.

## Files

- [`main-window.svg`](./main-window.svg) — 380×560 main window (expanded view)
- [`tray-popup.svg`](./tray-popup.svg) — 240×180 tray hover popover
- [`connect-toast.svg`](./connect-toast.svg) — 360×110 notification shown when earbuds connect
- [`minimize-modes.svg`](./minimize-modes.svg) — 3 anchor/hide modes (tray / desktop widget / hidden)
- [`MOTION.md`](./MOTION.md) — transition spec (durations, easings, triggers)

## Lifecycle

```
earbuds pair + turn on
        │
        ▼
 ┌──────────────────┐
 │  connect-toast   │  slides from bottom-right, auto-fades ~5s
 └──────────────────┘
        │ click
        ▼
 ┌──────────────────┐
 │   main-window    │  full view (batteries + settings + actions)
 └──────────────────┘
        │ minimize ▾
        ▼
 ┌──────────────────┬─────────────────┬──────────────────┐
 │  System tray     │  Desktop widget │  Hidden          │
 │  (default)       │  always on top  │  hotkey only     │
 │  → hover popup   │  → click expand │  Ctrl+Shift+L    │
 └──────────────────┴─────────────────┴──────────────────┘
```

## Direction

Dark-first, emerald accent, Inter/SF Pro + JetBrains/SF Mono.

- **Flat vector, not 3D renders.** SonyHeadphonesClient uses a 3D product render + rings + text — three visual languages colliding. One language here.
- **3 batteries, not 1.** Per-side readout is the differentiator vs Windows Settings and SHC.
- **Mono for numerics** (`85`, `AAC`, `v4.3.1`, `L`, `R`, `CASE`). Sans for device name and setting labels.
- **No gradient, no color except emerald.** Charging = emerald-400 (one shade lighter) + bolt. Not a different hue.
- **Depth via subtle gradient + glow filter**, not via drop shadows. Window reads layered without feeling heavy.
- **Motion only on transitions.** No pulsing, no running arcs while visible. Toast slides in on connect, window scales on open, tray popup fades on hover — then stillness. See [MOTION.md](./MOTION.md).
- **Accent bar 1.5px on toast left edge.** Respects craft-floor "no colored border-left > 1px" rule by keeping it hairline.

## Not in the mock

Intentional omissions:
- Settings panels for ANC / Adaptive / LDAC — marked SOON in main window.
- Multi-device switcher (if also using WH-1000XM5) — out of scope for MVP.
- Light mode — dark-first, defer.
- Error states (BT off, device out of range) — Phase 3 design.

## Known risks baked in

- **Case charging state** shown in main-window bolt-less — spike must confirm `is_charging` byte for cradle. If missing, no visual change needed.
- **Desktop widget drag-snap** to corners — requires Tauri 2 window-decoration flags + custom hit-test.
- **Hidden mode hotkey** (`Ctrl+Shift+L`) — may clash with user's shortcuts; let them rebind in settings.
