//! App settings, saved as JSON in %APPDATA%\com.mrv.quickanswer\settings.json
//!
//! `#[derive(Serialize, Deserialize)]` lets serde turn this struct into JSON and back.
//! `#[serde(default)]` = if a field is missing from the file, use the value from `Default`.
//! So adding a new setting later won't break files saved by older versions.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub hotkey: String,
    pub model: String,
    pub thinking_level: String, // MINIMAL, LOW, MEDIUM, HIGH, or "" for the model default
    pub system_prompt: String,
    pub max_output_tokens: u32,
    pub max_input_chars: usize,
    pub timeout_secs: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: "ctrl+alt+space".into(),
            model: "gemini-3.5-flash".into(),
            thinking_level: "LOW".into(),
            system_prompt: "You answer questions that the user has selected on their screen. \
Reply with the answer only: no preamble, no restating the question, no markdown \
unless the content is code. Be concise. If the selection is not a question, \
do the most helpful obvious thing (explain it, fix it, or summarize it)."
                .into(),
            max_output_tokens: 4096,
            max_input_chars: 8000,
            timeout_secs: 60,
        }
    }
}

/// Where the settings file lives.
pub fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Couldn't find the settings folder: {e}"))?;
    Ok(dir.join("settings.json"))
}

/// Reads the settings file. If it doesn't exist yet, creates it with the defaults.
/// If it's broken JSON, returns an error and leaves the file alone so you can fix it.
pub fn load(app: &AppHandle) -> Result<Settings, String> {
    let path = settings_path(app)?;
    if !path.exists() {
        let defaults = Settings::default();
        save(app, &defaults)?;
        return Ok(defaults);
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("Couldn't read settings: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("settings.json has an error: {e}"))
}

/// Writes the settings file, pretty-printed so it's easy to edit by hand.
pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = settings_path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Couldn't create settings folder: {e}"))?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("Couldn't save settings: {e}"))
}