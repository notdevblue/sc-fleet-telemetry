//! Environment helpers used only while loading `ClientConfig`.

use std::env;

use super::error::ConfigError;

pub fn env_flag(key: &'static str) -> Result<bool, ConfigError> {
    match env::var(key) {
        Ok(value) => Ok(matches!(value.as_str(), "1" | "true" | "TRUE" | "yes")),
        Err(env::VarError::NotPresent) => Ok(false),
        Err(source) => Err(ConfigError::Env { key, source }),
    }
}

pub fn env_or(key: &'static str, default: String) -> Result<String, ConfigError> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(source) => Err(ConfigError::Env { key, source }),
    }
}
