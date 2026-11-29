mod config;
mod gemini;
mod selection;
mod tray;

use dotenvy::dotenv;
use std::env;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::ShortcutState;

use tray::State;

// Shared app data. Tauri stores it (app.manage) and gives it back with app.state::<AppState>().
struct AppState {
    busy: AtomicBool,               // true while a request is running
    gemini: Option<gemini::Gemini>, // None if no API key was found
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcuts = tauri_plugin_global_shortcut::Builder::new()
        .with_shortcuts([config::HOTKEY])
        .expect("HOTKEY in config.rs is not a valid shortcut")
        .with_handler(|app, _shortcut, event| {
            // Act on release, so you're not still holding the keys when we press Ctrl+C.
            if event.state() == ShortcutState::Released {
                on_hotkey(app);
            }
        })
        .build();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {})) // must be first
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(shortcuts)
        .setup(|app| {
            tray::create(app)?;

            dotenv().ok();
            let api_key = std::env::var("GEMINI_API_KEY")
                .or_else(|_| std::env::var("GOOGLE_API_KEY"))
                .ok()
                .filter(|k| !k.trim().is_empty());

            let gemini = match api_key {
                Some(key) => Some(gemini::Gemini::new(key)?),
                None => {
                    tray::set_state(
                        app.handle(),
                        State::Error,
                        "No API key. Set GEMINI_API_KEY, then restart",
                    );
                    None
                }
            };

            app.manage(AppState { busy: AtomicBool::new(false), gemini });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Quick Answer");
}

// Must return quickly, so the real work runs on a new thread.
fn on_hotkey(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return; // already working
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
    let gemini = state
        .gemini
        .as_ref()
        .ok_or("No API key. Set GEMINI_API_KEY, then restart")?;

    tray::set_state(app, State::Busy, "Reading selection...");
    let Some(text) = selection::grab_selection(app)? else {
        tray::set_state(app, State::Idle, "No text was selected");
        return Ok(());
    };

    tray::set_state(app, State::Busy, "Thinking...");
    let answer = gemini.ask(&text)?;

    app.clipboard()
        .write_text(answer)
        .map_err(|e| format!("Couldn't write to clipboard: {e}"))?;

    tray::set_state(app, State::Done, "Answer copied");
    thread::sleep(Duration::from_millis(1500));
    tray::set_state(app, State::Idle, "");
    Ok(())
}