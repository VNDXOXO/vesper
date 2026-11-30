//! Keeps the Gemini API key in Windows Credential Manager (encrypted by Windows).
//! You can see it in: Control Panel > Credential Manager > Windows Credentials.

use keyring::Entry;

const SERVICE: &str = "com.mrv.quickanswer";
const USER: &str = "gemini-api-key";

fn entry() -> Result<Entry, String> {
    Entry::new(SERVICE, USER).map_err(|e| format!("Credential Manager error: {e}"))
}

/// Ok(Some(key)) if a key is saved, Ok(None) if not.
pub fn load_api_key() -> Result<Option<String>, String> {
    match entry()?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None), // nothing saved yet: not an error
        Err(e) => Err(format!("Couldn't read the API key: {e}")),
    }
}

pub fn save_api_key(key: &str) -> Result<(), String> {
    entry()?
        .set_password(key.trim())
        .map_err(|e| format!("Couldn't save the API key: {e}"))
}

pub fn delete_api_key() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Couldn't delete the API key: {e}")),
    }
}