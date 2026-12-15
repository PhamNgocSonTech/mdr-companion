//! mdr-companion Tauri backend.
//!
//! Exposes `get_battery` command; manages a background poller that keeps
//! last-known battery state cached (fast UI reads); wires a tray icon with
//! hover popup showing lowest percentage.

use serde::Serialize;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, State,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_updater::UpdaterExt;

const DEVICE_NAME: &str = "LinkBuds S";
const POLL_INTERVAL_SECS: u64 = 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatteryDto {
    device_name: String,
    left: SideDto,
    right: SideDto,
    case: SideDto,
    ok: bool,
    error: Option<String>,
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
        }
    }
}

struct BatteryState(Mutex<BatteryDto>);

#[tauri::command]
fn get_battery(state: State<'_, BatteryState>) -> BatteryDto {
    state.0.lock().unwrap().clone()
}

/// Async + spawn_blocking so the BT I/O (1-3s) doesn't freeze the UI.
#[tauri::command]
async fn refresh_battery(app: AppHandle) -> BatteryDto {
    let fresh = tauri::async_runtime::spawn_blocking(|| match mdr_core::read_battery(DEVICE_NAME) {
        Ok(r) => BatteryDto::ok(r),
        Err(e) => BatteryDto::err(e.to_string()),
    })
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
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    let fresh = match mdr_core::read_battery(DEVICE_NAME) {
                        Ok(r) => BatteryDto::ok(r),
                        Err(e) => BatteryDto::err(e.to_string()),
                    };
                    if let Some(state) = app_handle.try_state::<BatteryState>() {
                        *state.0.lock().unwrap() = fresh.clone();
                    }
                    let _ = app_handle.emit("battery:updated", &fresh);
                    // Update tray tooltip with lowest %.
                    if let Some(tray) = app_handle.tray_by_id("main-tray") {
                        let tip = if fresh.ok {
                            let low = fresh
                                .left
                                .percent
                                .min(fresh.right.percent)
                                .min(fresh.case.percent);
                            format!("{} — {}%", fresh.device_name, low)
                        } else {
                            format!("{} — disconnected", DEVICE_NAME)
                        };
                        let _ = tray.set_tooltip(Some(&tip));
                    }
                    std::thread::sleep(std::time::Duration::from_secs(POLL_INTERVAL_SECS));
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
