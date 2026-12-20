//! Environment helpers used only while loading `ServerConfig`.

use std::env;

use shared_error::{Error, Result};

pub fn env_or(key: &str, default: String) -> Result<String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}

pub fn env_parse<T>(key: &str, default: T) -> Result<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(value) if !value.is_empty() => value
            .parse()
            .map_err(|err| Error::config(format!("{key}: {err}"))),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}

pub fn env_optional(key: &str) -> Result<Option<String>> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(Some(value)),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}
