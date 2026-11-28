use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

/// Ok(Some(text)) if something was selected, Ok(None) if not.
pub fn grab_selection(app: &AppHandle) -> Result<Option<String>, String> {
    let clipboard = app.clipboard();
    let previous = clipboard.read_text().ok();

    let sentinel = format!("__quick_answer_{}__", unique_number());
    clipboard
        .write_text(sentinel.clone())
        .map_err(|e| format!("Couldn't write to clipboard: {e}"))?;

    wait_for_modifiers_release();
    press_copy()?;

    let deadline = Instant::now() + Duration::from_millis(1000);
    while Instant::now() < deadline {
        sleep(Duration::from_millis(50));
        if let Ok(current) = clipboard.read_text() {
            if current != sentinel {
                let text = current.trim().to_string();
                if text.is_empty() {
                    restore(app, previous);
                    return Ok(None);
                }
                return Ok(Some(text));
            }
        }
    }

    restore(app, previous); // nothing selected: put the old clipboard back
    Ok(None)
}

fn restore(app: &AppHandle, previous: Option<String>) {
    if let Some(text) = previous {
        let _ = app.clipboard().write_text(text);
    }
}

fn press_copy() -> Result<(), String> {
    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("Couldn't start keyboard simulation: {e}"))?;

    enigo
        .key(Key::Control, Direction::Press)
        .map_err(|e| format!("Couldn't press Ctrl: {e}"))?;
    let result = enigo.key(Key::Other(0x43), Direction::Click); // 0x43 = the C key on Windows
    let _ = enigo.key(Key::Control, Direction::Release); // always let go of Ctrl
    result.map_err(|e| format!("Couldn't press C: {e}"))
}

/// If Alt or Shift from the hotkey is still held, Ctrl+C would become Ctrl+Alt+C.
/// Wait up to 1.5 s for all modifier keys to be released.
fn wait_for_modifiers_release() {
    let deadline = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < deadline {
        if !modifiers_down() {
            return;
        }
        sleep(Duration::from_millis(20));
    }
    if let Ok(mut enigo) = Enigo::new(&Settings::default()) {
        for key in [Key::Control, Key::Alt, Key::Shift, Key::Meta] {
            let _ = enigo.key(key, Direction::Release);
        }
    }
}

/// Asks Windows whether Ctrl, Alt, Shift or the Windows key is held right now.
fn modifiers_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].iter().any(|&vk| {
        let state = unsafe { GetAsyncKeyState(vk as i32) }; // top bit set = held down
        (state as u16) & 0x8000 != 0
    })
}

fn unique_number() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}