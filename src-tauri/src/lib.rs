mod gemini;
mod secrets;
mod selection;
mod settings;
mod tray;


use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use settings::Settings;
use tray::State;

const NO_KEY_MESSAGE: &str = "No API key. Set GEMINI_API_KEY once, then restart";

struct AppState {
    busy: AtomicBool,
    gemini: gemini::Gemini,
    api_key: Mutex<Option<String>>, 
    // Mutex = only one thread can use it at a time. Step 2.3 will change settings while running.
    settings: Mutex<Settings>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {})) // must be first
        .plugin(tauri_plugin_clipboard_manager::init())
        // No hotkey here any more: it's registered in `setup`, after the settings load.
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Broken settings file? Use defaults and show why in the tray.
            let (settings, load_error) = match settings::load(app.handle()) {
                Ok(s) => (s, None),
                Err(e) => (Settings::default(), Some(e)),
            };

            tray::create(app, &settings.hotkey)?;
            let (api_key, key_error) = load_api_key();

            let gemini = gemini::Gemini::new()?;

            let hotkey_result = app
                .global_shortcut()
                .on_shortcut(settings.hotkey.as_str(), |app, _shortcut, event| {
                    if event.state() == ShortcutState::Released {
                        on_hotkey(app);
                    }
                });

            // Show the most important problem, if any.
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
                api_key:Mutex::new(api_key),
                settings: Mutex::new(settings),
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Quick Answer");
}
/// Reads the key from Credential Manager. If none is saved yet but the old GEMINI_API_KEY
/// environment variable exists, moves it into Credential Manager (one time only).
/// Returns (the key, if any) and (an error message, if something went wrong).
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
                    Err(e) => (from_env, Some(e)), // works this run, but wasn't saved
                },
                None => (None, None),
            }
        }
        Err(e) => (None, Some(e)),
    }
}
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
    // Copy the settings and release the lock right away, so we don't hold it during the network call.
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