mod gemini;
mod secrets;
mod selection;
mod settings;
mod tray;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use settings::Settings;
use tray::State;

const NO_KEY_MESSAGE: &str = "No API key. Set GEMINI_API_KEY once, then restart";

struct AppState {
    busy: AtomicBool,
    gemini: gemini::Gemini,
    api_key: Mutex<Option<String>>,
    settings: Mutex<Settings>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be first. Starting the app again while it's running opens Settings instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_settings_window(app);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .setup(|app| {
            let (settings, load_error) = match settings::load(app.handle()) {
                Ok(s) => (s, None),
                Err(e) => (Settings::default(), Some(e)),
            };

            tray::create(app, &settings.hotkey)?;

            let (api_key, key_error) = load_api_key();
            let gemini = gemini::Gemini::new()?;
            let hotkey_result = register_hotkey(app.handle(), &settings.hotkey);

            if let Some(e) = load_error {
                tray::set_state(app.handle(), State::Error, &e);
            } else if let Err(e) = hotkey_result {
                let msg = format!("Hotkey \"{}\" didn't work: {e}", settings.hotkey);
                tray::set_state(app.handle(), State::Error, &msg);
            } else if let Some(e) = key_error {
                tray::set_state(app.handle(), State::Error, &e);
            } else if api_key.is_none() {
                tray::set_state(app.handle(), State::Error, NO_KEY_MESSAGE);
            }

            app.manage(AppState {
                busy: AtomicBool::new(false),
                gemini,
                api_key: Mutex::new(api_key),
                settings: Mutex::new(settings),
            });
            Ok(())
        })
        // Closing the settings window only hides it. The app keeps running in the tray.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        // The functions the window is allowed to call.
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            has_api_key,
            save_api_key,
            delete_api_key,
            get_masked_api_key,
            get_autostart,
            set_autostart,
            set_hotkey_recording
        ])
        .run(tauri::generate_context!())
        .expect("error while running Quick Answer");
}

// ---------------------------------------------------------------- hotkey

fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(hotkey, |app, _shortcut, event| {
            if event.state() == ShortcutState::Released {
                on_hotkey(app);
            }
        })
        .map_err(|e| e.to_string())
}

/// If the new hotkey fails, the old one goes back, so you're never left without one.
fn change_hotkey(app: &AppHandle, old: &str, new: &str) -> Result<(), String> {
    let _ = app.global_shortcut().unregister(old); // may never have registered: ignore
    if let Err(e) = register_hotkey(app, new) {
        let _ = register_hotkey(app, old);
        return Err(format!("Hotkey \"{new}\" didn't work: {e}"));
    }
    Ok(())
}

// ---------------------------------------------------------------- commands
// #[tauri::command] = callable from JS with invoke("name", { args }).
// Rust snake_case argument names become camelCase in JS: new_settings -> newSettings.
// Returning Err(message) makes the JS promise reject with that message.

#[tauri::command]
fn get_settings(state: tauri::State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    new_settings: Settings,
) -> Result<(), String> {
    let new_settings = new_settings.validated()?;
    let old_hotkey = state.settings.lock().unwrap().hotkey.clone();

    if new_settings.hotkey != old_hotkey {
        change_hotkey(&app, &old_hotkey, &new_settings.hotkey)?;
        tray::set_hotkey_label(&app, &new_settings.hotkey);
    }

    // Update the app first, so it always matches the hotkey that's actually registered.
    // `*` = replace the value inside the Mutex.
    *state.settings.lock().unwrap() = new_settings.clone();
    settings::save(&app, &new_settings)?;
    tray::set_state(&app, State::Idle, ""); // clear any old red error
    Ok(())
}

/// Only says WHETHER a key is saved. The key itself never goes to the frontend.
#[tauri::command]
fn has_api_key(state: tauri::State<'_, AppState>) -> bool {
    state.api_key.lock().unwrap().is_some()
}

#[tauri::command]
fn save_api_key(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    key: String,
) -> Result<(), String> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err("The API key can't be empty".into());
    }
    secrets::save_api_key(&key)?;
    *state.api_key.lock().unwrap() = Some(key);
    tray::set_state(&app, State::Idle, "");
    Ok(())
}

#[tauri::command]
fn delete_api_key(app: AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    secrets::delete_api_key()?;
    *state.api_key.lock().unwrap() = None;
    tray::set_state(&app, State::Error, NO_KEY_MESSAGE);
    Ok(())
}
#[tauri::command]
fn get_masked_api_key(state: tauri::State<'_, AppState>) -> String {
    let guard = state.api_key.lock().unwrap();
    let Some(key) = guard.as_deref() else {
        return String::new();
    };

    let chars: Vec<char> = key.chars().collect();
    if chars.len() <= 8 {
        return "•".repeat(chars.len());
    }

    let prefix: String = chars[..4].iter().collect();
    let suffix: String = chars[chars.len() - 4..].iter().collect();
    let bullets = "•".repeat((chars.len() - 8).min(12));
    format!("{prefix}{bullets}{suffix}")
}

#[tauri::command]
fn set_hotkey_recording(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    recording: bool,
) -> Result<(), String> {
    let hotkey = state.settings.lock().unwrap().hotkey.clone();
    let _ = app.global_shortcut().unregister(hotkey.as_str());
    if !recording {
        register_hotkey(&app, &hotkey)?;
    }
    Ok(())
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    // A dev build needs `npm run tauri dev` running, so starting it at login would
    // give you a blank settings window. Only allow it in the installed app.
    if cfg!(debug_assertions) && enabled {
        return Err("Start with Windows only works in the installed app (npm run tauri build)".into());
    }
    let autostart = app.autolaunch();
    let result = if enabled { autostart.enable() } else { autostart.disable() };
    result.map_err(|e| format!("Couldn't change the start-up setting: {e}"))
}

// ---------------------------------------------------------------- startup helpers

fn load_api_key() -> (Option<String>, Option<String>) {
    match secrets::load_api_key() {
        Ok(Some(key)) => (Some(key), None),
        Ok(None) => {
            let from_env = std::env::var("GEMINI_API_KEY")
                .ok()
                .map(|k| k.trim().to_string())
                .filter(|k| !k.is_empty());
            match &from_env {
                Some(key) => match secrets::save_api_key(key) {
                    Ok(()) => (from_env, None),
                    Err(e) => (from_env, Some(e)),
                },
                None => (None, None),
            }
        }
        Err(e) => (None, Some(e)),
    }
}

// ---------------------------------------------------------------- main flow

fn on_hotkey(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }

    let app = app.clone();
    thread::spawn(move || {
        if let Err(message) = answer_selection(&app) {
            tray::set_state(&app, State::Error, &message);
        }
        app.state::<AppState>().busy.store(false, Ordering::SeqCst);
    });
}

fn answer_selection(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let api_key = state.api_key.lock().unwrap().clone().ok_or(NO_KEY_MESSAGE)?;
    let settings = state.settings.lock().unwrap().clone();

    tray::set_state(app, State::Busy, "Reading selection...");
    let Some(text) = selection::grab_selection(app)? else {
        tray::set_state(app, State::Idle, "No text was selected");
        return Ok(());
    };

    tray::set_state(app, State::Busy, "Thinking...");
    let answer = state.gemini.ask(&settings, &api_key, &text)?;

    app.clipboard()
        .write_text(answer)
        .map_err(|e| format!("Couldn't write to clipboard: {e}"))?;

    tray::set_state(app, State::Done, "Answer copied");
    thread::sleep(Duration::from_millis(1500));
    tray::set_state(app, State::Idle, "");
    Ok(())
}