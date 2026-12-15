# Motion Spec — mdr-companion

Only transitions move. No ambient motion (no pulsing dots, no running arcs). A background utility that moves while idle becomes a nuisance.

## Easings

| Name            | `cubic-bezier`               | Use                              |
|-----------------|------------------------------|----------------------------------|
| `ease-out-expo` | `0.19, 1, 0.22, 1`           | Enters. Snappy, settles fast.    |
| `ease-out-quart`| `0.25, 1, 0.5, 1`            | Gentle enters (secondary UI).    |
| `ease-in-quad`  | `0.55, 0, 0.68, 0`           | Exits. Accelerates away.         |

Window system animations (minimize, restore) should use OS defaults — Windows handles them better than we can.

## Durations

Hard cap: 240ms for enters, 180ms for exits. Faster feels broken; slower feels slow.

| Transition               | Duration | Easing          | Notes                                   |
|--------------------------|----------|-----------------|-----------------------------------------|
| Connect toast enter      | 240ms    | ease-out-expo   | slide up 16px + fade                    |
| Connect toast hold       | 4000ms   | —               | static; resets on hover (stay visible)  |
| Connect toast exit       | 180ms    | ease-in-quad    | translate down 16px + fade              |
| Main window open         | 180ms    | ease-out-expo   | scale 0.96→1 + fade                     |
| Main window close        | 140ms    | ease-in-quad    | scale 1→0.96 + fade                     |
| Tray popup show on hover | 120ms    | ease-out-quart  | fade + translate 4px up                 |
| Tray popup hide          | 100ms    | ease-in-quad    | fade only                               |
| Widget → full expand     | 220ms    | ease-out-expo   | morph size + cross-fade contents        |
| Full → widget collapse   | 180ms    | ease-in-quad    | reverse of above                        |
| Settings row chevron     | 120ms    | ease-out-quart  | on row hover, chevron slides 2px right  |
| Battery number change    | 0ms      | —               | instant. Numbers morphing look wrong.   |
| Ring arc change          | 320ms    | ease-out-quart  | OK to animate stroke-dasharray — data   |

## Triggers

**Connect toast**
- Trigger: MDR `COMMON_NTFY_CONNECTION_STATUS` → connected (or initial RFCOMM connect).
- Suppress: if main window is already visible on screen.
- Hover during hold: pause hold timer, resume on mouse-leave.
- Click body: open main window (slide toast into window position).
- Click ×: dismiss immediately (exit anim), no window.

**Disconnect toast** (not shown in mock)
- Same as connect toast, but different subtitle ("Disconnected") and no battery readout.
- Shorter hold: 2.5s. Nothing actionable.

**Main window open**
- Trigger: click tray icon / click toast body / hotkey.
- Origin: pivot from the trigger's screen position if possible (toast → inline grow; tray → grow from tray icon). Fall back to center-of-cursor if origin unknown.

**Widget drag-snap**
- Pick up: scale 1.05, drop-shadow intensifies (120ms).
- Snap to corner: translate with spring (not cubic-bezier) — mass 1, stiffness 180, damping 20.
- Release: scale back to 1 (120ms).

## Implementation (Tauri + Vue)

CSS-only where possible. Use Vue's `<Transition>` for enter/leave, plain CSS keyframes elsewhere.

```css
/* tokens */
:root {
  --ease-out-expo: cubic-bezier(0.19, 1, 0.22, 1);
  --ease-in-quad: cubic-bezier(0.55, 0, 0.68, 0);
  --ease-out-quart: cubic-bezier(0.25, 1, 0.5, 1);
}

.toast-enter-active { transition: transform 240ms var(--ease-out-expo), opacity 240ms var(--ease-out-expo); }
.toast-leave-active { transition: transform 180ms var(--ease-in-quad), opacity 180ms var(--ease-in-quad); }
.toast-enter-from, .toast-leave-to { transform: translateY(16px); opacity: 0; }
```

For the widget spring-snap use a JS animation (requestAnimationFrame + spring math); CSS can't do real springs.

## What doesn't move

- Battery numbers — instant swap (animating digits is visual noise for small values).
- Charging bolt — appears/disappears instant, no fade.
- Status dot — color change only, no transition.
- Settings row background on hover — 60ms fill fade max. Any longer feels laggy.

## Reduced motion

If OS `prefers-reduced-motion: reduce` is set:
- Replace all enter/exit transforms with `opacity` only.
- Halve durations.
- Spring snap becomes instant.
