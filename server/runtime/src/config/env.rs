//! Environment helpers used only while loading `ServerConfig`.

use std::env;

use super::error::ConfigError;

pub fn env_or(key: &'static str, default: String) -> Result<String, ConfigError> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(source) => Err(ConfigError::Env { key, source }),
    }
}

pub fn env_parse<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
{
    match env::var(key) {
        Ok(value) if !value.is_empty() => value
            .parse()
            .map_err(|_| ConfigError::Invalid { key, value }),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(source) => Err(ConfigError::Env { key, source }),
    }
}

pub fn env_optional(key: &'static str) -> Result<Option<String>, ConfigError> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(Some(value)),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(source) => Err(ConfigError::Env { key, source }),
    }
}
