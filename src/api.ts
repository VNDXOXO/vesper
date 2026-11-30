// `invoke<T>` calls a #[tauri::command] and returns a Promise of its result.
import { invoke } from "@tauri-apps/api/core";
// Must match the Rust `Settings` struct (serde makes the field names camelCase).
export type Settings = {
  hotkey: string;
  model: string;
  thinkingLevel: string;
  systemPrompt: string;
  maxOutputTokens: number;
  maxInputChars: number;
  timeoutSecs: number;
};

export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (newSettings: Settings) => invoke<void>("save_settings", { newSettings });
export const hasApiKey = () => invoke<boolean>("has_api_key");
export const saveApiKey = (key: string) => invoke<void>("save_api_key", { key });
export const deleteApiKey = () => invoke<void>("delete_api_key");
export const getMaskedApi = () => invoke<string>("get_masked_api_key");
export const setHotkeyRecording = (recording: boolean) =>
  invoke<void>("set_hotkey_recording", { recording });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) => invoke<void>("set_autostart", { enabled });