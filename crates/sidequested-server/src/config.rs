//! Server configuration. Loads from `config.toml` (default path, override via
//! `SIDEQ_CONFIG` env var), then applies env-var overrides for sensitive /
//! per-deploy fields.
//!
//! Shape: TOML provides structure; env vars win on conflict. Twelve-factor friendly.

use serde::Deserialize;
use std::path::PathBuf;

use crate::error::ServerError;

const DEFAULT_BIND: &str = "127.0.0.1:3030";
const DEFAULT_CONFIG_PATH: &str = "config.toml";

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_bind")]
    pub bind_addr: String,

    pub storage: StorageConfig,

    #[serde(default)]
    pub auth: AuthConfig,
}

fn default_bind() -> String {
    DEFAULT_BIND.to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct StorageConfig {
    /// "sqlite" (only supported backend in v1).
    pub backend: String,
    /// Path to the SQLite file. ":memory:" for tests.
    pub path: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AuthConfig {
    /// API key for bearer-token auth. If None, server auto-generates one
    /// and prints it to logs on first boot.
    pub api_key: Option<String>,
}

impl Config {
    /// Load config: env vars first, then TOML file, then defaults.
    pub fn load() -> Result<Self, ServerError> {
        // .env is optional — load if present, ignore if not.
        let _ = dotenvy::dotenv();

        // Config path: SIDEQ_CONFIG env var → "config.toml" relative to CWD.
        let config_path: PathBuf = std::env::var("SIDEQ_CONFIG")
            .unwrap_or_else(|_| DEFAULT_CONFIG_PATH.to_string())
            .into();

        let builder = config::Config::builder()
            .set_default("bind_addr", DEFAULT_BIND)
            .map_err(|e| ServerError::Config(e.to_string()))?
            .add_source(
                config::File::from(config_path)
                    .required(false)
                    .format(config::FileFormat::Toml),
            )
            // Env vars override file: SIDEQ_BIND_ADDR, SIDEQ_STORAGE__BACKEND, etc.
            .add_source(
                config::Environment::with_prefix("SIDEQ")
                    .separator("__")
                    .try_parsing(true),
            );

        let cfg = builder
            .build()
            .map_err(|e| ServerError::Config(e.to_string()))?;

        cfg.try_deserialize::<Config>()
            .map_err(|e| ServerError::Config(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_bind() {
        assert_eq!(default_bind(), "127.0.0.1:3030");
    }
}
