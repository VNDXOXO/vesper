use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle};

const TRAY_ID: &str = "main-tray";

#[derive(Clone, Copy)]
pub enum State {
    Idle,
    Busy,
    Done,
    Error,
}

// include_bytes! builds the PNGs into the .exe at compile time.
fn icon(state: State) -> Image<'static> {
    let bytes: &'static [u8] = match state {
        State::Idle => include_bytes!("../icons/tray/idle.png"),
        State::Busy => include_bytes!("../icons/tray/busy.png"),
        State::Done => include_bytes!("../icons/tray/done.png"),
        State::Error => include_bytes!("../icons/tray/error.png"),
    };
    Image::from_bytes(bytes).expect("bundled tray icon should be a valid PNG")
}

pub fn create(app: &App, hotkey: &str) -> tauri::Result<()> {
    let hotkey_label = MenuItem::with_id(
        app,
        "hotkey",
        format!("Hotkey: {hotkey}"),
        false,
        None::<&str>,
    )?;
    let open_settings = MenuItem::with_id(app, "settings", "Open settings file", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&hotkey_label, &open_settings, &separator, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(State::Idle))
        .tooltip("Vesper - idle")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => open_settings_file(app),
            "quit" => app.exit(0),
            _ => {} // any other item: do nothing
        })
        .build(app)?;
    Ok(())
}

pub fn set_state(app: &AppHandle, state: State, message: &str) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let mut tooltip = if message.is_empty() {
        "Vesper - idle".to_string()
    } else {
        format!("Vesper - {message}")
    };
    if tooltip.chars().count() > 120 {
        // Windows tooltip limit
        tooltip = tooltip.chars().take(117).collect::<String>() + "...";
    }
    let _ = tray.set_icon(Some(icon(state)));
    let _ = tray.set_tooltip(Some(tooltip));
}

/// Opens settings.json in Notepad. Changes take effect after you restart the app.
fn open_settings_file(app: &AppHandle) {
    match crate::settings::settings_path(app) {
        Ok(path) => {
            if let Err(e) = std::process::Command::new("notepad").arg(path).spawn() {
                set_state(app, State::Error, &format!("Couldn't open Notepad: {e}"));
            }
        }
        Err(e) => set_state(app, State::Error, &e),
    }
}