//! mdr-companion Tauri backend.
//!
//! Exposes `get_battery` command; manages a background poller that keeps
//! last-known battery state cached (fast UI reads); wires a tray icon with
//! hover popup showing lowest percentage.

use serde::Serialize;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{
    AppHandle, Emitter, Manager, State,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_updater::UpdaterExt;

/// Global lock: only one Bluetooth RFCOMM op at a time. Poller + manual
/// refresh can both fire; without this they race on the socket and WinRT
/// returns opaque errors ("device not found", "access denied") despite
/// the device being perfectly paired.
static BT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
fn bt_lock() -> &'static Mutex<()> {
    BT_LOCK.get_or_init(|| Mutex::new(()))
}

/// One attempt at reading battery with a hard timeout.
fn try_read_battery_once(timeout: Duration) -> BatteryDto {
    use std::sync::mpsc;
    use std::thread;

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let r = match mdr_core::read_battery(DEVICE_NAME) {
            Ok(r) => BatteryDto::ok(r),
            Err(e) => BatteryDto::err(e.to_string()),
        };
        let _ = tx.send(r);
    });
    match rx.recv_timeout(timeout) {
        Ok(dto) => dto,
        Err(_) => BatteryDto::err(
            "timed out — earbuds may be asleep or out of range".into(),
        ),
    }
}

/// Read battery with retry + blocking mutex. Waits for the lock (so
/// manual refresh never trips on the poller's ongoing read) and retries
/// once on failure (BT stack often wakes up on the second try).
fn read_battery_guarded() -> BatteryDto {
    // Blocking lock: callers are already on a worker thread via
    // spawn_blocking (refresh) or the poller thread — neither freezes UI.
    let _guard = bt_lock().lock().expect("BT_LOCK poisoned");

    let first = try_read_battery_once(Duration::from_secs(8));
    if first.ok {
        return first;
    }
    // One retry — covers the common case where WinRT returned a transient
    // "access denied" or the device was just entering an active state.
    std::thread::sleep(Duration::from_millis(300));
    try_read_battery_once(Duration::from_secs(8))
}

const DEVICE_NAME: &str = "LinkBuds S";
// Poll cadence. Fast enough to feel realtime (matches Windows' own BT
// state changes within ~5s), slow enough to not keep the RFCOMM socket
// hot nonstop. If user needs true <1s realtime, switch to the WinRT
// BluetoothDevice.ConnectionStatusChanged event path.
const POLL_INTERVAL_SECS: u64 = 5;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatteryDto {
    device_name: String,
    left: SideDto,
    right: SideDto,
    case: SideDto,
    ok: bool,
    error: Option<String>,
    now_playing: Option<NowPlayingDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NowPlayingDto {
    title: Option<String>,
    album: Option<String>,
    artist: Option<String>,
}

impl From<mdr_core::NowPlaying> for NowPlayingDto {
    fn from(n: mdr_core::NowPlaying) -> Self {
        Self { title: n.title, album: n.album, artist: n.artist }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
struct SideDto {
    percent: u8,
    charging: bool,
}

impl BatteryDto {
    fn ok(r: mdr_core::BatteryReport) -> Self {
        Self {
            device_name: r.device_name,
            left: SideDto { percent: r.left.percent, charging: r.left.charging },
            right: SideDto { percent: r.right.percent, charging: r.right.charging },
            case: SideDto { percent: r.case.percent, charging: r.case.charging },
            ok: true,
            error: None,
            now_playing: mdr_core::last_now_playing().map(Into::into),
        }
    }
    fn err(msg: String) -> Self {
        Self {
            device_name: DEVICE_NAME.into(),
            left: SideDto { percent: 0, charging: false },
            right: SideDto { percent: 0, charging: false },
            case: SideDto { percent: 0, charging: false },
            ok: false,
            error: Some(msg),
            now_playing: None,
        }
    }
}

struct BatteryState(Mutex<BatteryDto>);

#[tauri::command]
fn get_battery(state: State<'_, BatteryState>) -> BatteryDto {
    state.0.lock().unwrap().clone()
}

/// Async + spawn_blocking so the BT I/O (1-8s) doesn't freeze the UI.
#[tauri::command]
async fn refresh_battery(app: AppHandle) -> BatteryDto {
    let fresh = tauri::async_runtime::spawn_blocking(read_battery_guarded)
        .await
        .unwrap_or_else(|e| BatteryDto::err(format!("worker panic: {e}")));

    if let Some(state) = app.try_state::<BatteryState>() {
        *state.0.lock().unwrap() = fresh.clone();
    }
    let _ = app.emit("battery:updated", &fresh);
    fresh
}

/// Minimize the window to the tray (hide).
#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(BatteryState(Mutex::new(BatteryDto::err(
            "not read yet".into(),
        ))))
        .invoke_handler(tauri::generate_handler![
            get_battery,
            refresh_battery,
            hide_to_tray,
            check_for_update,
            install_update_and_restart,
        ])
        .setup(|app| {
            // Tray
            let show_item = MenuItem::with_id(app, "show", "Open", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("mdr-companion")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // Window close → hide to tray instead of quit.
            if let Some(w) = app.get_webview_window("main") {
                let w2 = w.clone();
                w.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = w2.hide();
                    }
                });
            }

            // Update check on startup (non-blocking, emits event if available).
            let app_update = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                check_update_task(app_update).await;
            });

            // Background poller.
            //
            // Hysteresis: LinkBuds S enters low-power mode when idle and BT
            // reads transiently fail for 5-15s even though the device is still
            // "paired". A single failure flipping the UI to disconnected makes
            // the app feel flappy. So we only treat it as truly disconnected
            // after `FAIL_TOLERANCE` consecutive failures. Meanwhile the UI
            // keeps showing the last-good values.
            const FAIL_TOLERANCE: u32 = 2;
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut last_ok_published = false;
                let mut last_good: Option<BatteryDto> = None;
                let mut fail_streak: u32 = 0;
                let mut last_title: Option<String> = None;
                loop {
                    let fresh = read_battery_guarded();

                    // Decide what to publish to the UI.
                    let (published, really_connected) = if fresh.ok {
                        fail_streak = 0;
                        last_good = Some(fresh.clone());
                        (fresh.clone(), true)
                    } else {
                        fail_streak += 1;
                        if fail_streak < FAIL_TOLERANCE && last_good.is_some() {
                            // Soft failure — keep showing last-good state.
                            let mut held = last_good.clone().unwrap();
                            held.error = Some(format!(
                                "transient read failure ({} of {}), holding",
                                fail_streak, FAIL_TOLERANCE
                            ));
                            (held, true)
                        } else {
                            // Hard disconnect.
                            (fresh.clone(), false)
                        }
                    };

                    if let Some(state) = app_handle.try_state::<BatteryState>() {
                        *state.0.lock().unwrap() = published.clone();
                    }
                    let _ = app_handle.emit("battery:updated", &published);

                    // Transition events — use `really_connected`, not the raw
                    // `fresh.ok`, so toasts don't fire on transient blips.
                    if really_connected && !last_ok_published {
                        let _ = app_handle.emit("device:connected", &published);
                    } else if !really_connected && last_ok_published {
                        let _ = app_handle.emit("device:disconnected", &published);
                        last_good = None;
                        // Keep the last NowPlaying cached across disconnects.
                        // When earbuds reconnect, the device only pushes
                        // TRACK_INFO (0xa9) on the next track change — if we
                        // clear here, the Now Playing card stays empty until
                        // the user skips a song. Keeping the stale value
                        // beats showing nothing for the common case where
                        // the same song is still playing.
                    }
                    last_ok_published = really_connected;

                    // Track change event.
                    let cur_title = published.now_playing.as_ref().and_then(|n| n.title.clone());
                    if cur_title != last_title {
                        if let Some(np) = &published.now_playing {
                            let _ = app_handle.emit("now_playing:changed", np);
                        }
                        last_title = cur_title;
                    }

                    // Tray tooltip.
                    if let Some(tray) = app_handle.tray_by_id("main-tray") {
                        let tip = if really_connected {
                            let low = published
                                .left
                                .percent
                                .min(published.right.percent)
                                .min(published.case.percent);
                            format!("{} — {}%", published.device_name, low)
                        } else {
                            format!("{} — disconnected", DEVICE_NAME)
                        };
                        let _ = tray.set_tooltip(Some(&tip));
                    }

                    // Adaptive poll: 5s steady, 3s during transient failure
                    // (recover fast), 8s when fully disconnected (watch for
                    // reconnect without hammering BT stack).
                    let sleep_secs = if really_connected && fail_streak == 0 {
                        POLL_INTERVAL_SECS
                    } else if really_connected {
                        3
                    } else {
                        8
                    };
                    std::thread::sleep(std::time::Duration::from_secs(sleep_secs));
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// ───── Auto-update ─────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdateInfo {
    available: bool,
    version: Option<String>,
    notes: Option<String>,
}

#[tauri::command]
async fn check_for_update(app: AppHandle) -> UpdateInfo {
    match app.updater() {
        Ok(updater) => match updater.check().await {
            Ok(Some(u)) => UpdateInfo {
                available: true,
                version: Some(u.version.clone()),
                notes: u.body.clone(),
            },
            Ok(None) => UpdateInfo { available: false, version: None, notes: None },
            Err(e) => {
                eprintln!("update check failed: {e}");
                UpdateInfo { available: false, version: None, notes: None }
            }
        },
        Err(e) => {
            eprintln!("updater init failed: {e}");
            UpdateInfo { available: false, version: None, notes: None }
        }
    }
}

#[tauri::command]
async fn install_update_and_restart(app: AppHandle) -> Result<(), String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "no update available".to_string())?;

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;

    app.restart();
}

/// Runs once on startup, then every 4 hours. Emits `update:available`
/// event with UpdateInfo so the UI can show a banner.
async fn check_update_task(app: AppHandle) {
    loop {
        if let Ok(updater) = app.updater() {
            match updater.check().await {
                Ok(Some(u)) => {
                    let info = UpdateInfo {
                        available: true,
                        version: Some(u.version.clone()),
                        notes: u.body.clone(),
                    };
                    let _ = app.emit("update:available", &info);
                }
                Ok(None) => {}
                Err(e) => eprintln!("update check: {e}"),
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(4 * 60 * 60)).await;
    }
}
