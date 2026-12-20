//! Environment helpers used only while loading `ClientConfig`.

use std::env;

pub fn env_flag(key: &str) -> Result<bool, String> {
    match env::var(key) {
        Ok(value) => Ok(matches!(value.as_str(), "1" | "true" | "TRUE" | "yes")),
        Err(env::VarError::NotPresent) => Ok(false),
        Err(err) => Err(format!("{key}: {err}")),
    }
}

pub fn env_or(key: &str, default: String) -> Result<String, String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("{key}: {err}")),
    }
}
