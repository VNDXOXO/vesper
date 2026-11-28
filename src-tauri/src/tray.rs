use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{App, AppHandle};

use crate::config;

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

pub fn create(app: &App) -> tauri::Result<()> {
    let hotkey_label = MenuItem::with_id(
        app,
        "hotkey",
        format!("Hotkey: {}", config::HOTKEY),
        false, // greyed out, information only
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&hotkey_label, &separator, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(State::Idle))
        .tooltip("Vesper - idle")
        .menu(&menu)
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "quit" {
                app.exit(0);
            }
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