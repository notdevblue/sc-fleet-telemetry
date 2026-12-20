//! Environment helpers used only while loading `ServerConfig`.

use std::env;

pub fn env_or(key: &str, default: String) -> Result<String, String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("{key}: {err}")),
    }
}

pub fn env_parse<T>(key: &str, default: T) -> Result<T, String>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(value) if !value.is_empty() => value.parse().map_err(|err| format!("{key}: {err}")),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("{key}: {err}")),
    }
}

pub fn env_optional(key: &str) -> Result<Option<String>, String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(Some(value)),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(err) => Err(format!("{key}: {err}")),
    }
}
