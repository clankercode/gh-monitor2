//! Application settings, serialized to TOML.

use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Top-level user configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Tracked repositories as `owner/repo` strings.
    pub repos: Vec<String>,
    /// Tracked organization logins.
    pub orgs: Vec<String>,
    /// GitHub personal access token (optional; read from env `GITHUB_TOKEN`
    /// if unset here).
    #[serde(default)]
    pub token: Option<String>,
    /// Polling interval in seconds.
    #[serde(default = "default_poll_interval")]
    pub poll_interval: u64,
}

fn default_poll_interval() -> u64 {
    60
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            repos: Vec::new(),
            orgs: Vec::new(),
            token: None,
            poll_interval: default_poll_interval(),
        }
    }
}

impl Settings {
    pub fn config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gh-monitor2")
    }

    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let settings: Settings = toml::from_str(&content)?;
        Ok(settings)
    }

    pub fn save(&self) -> Result<()> {
        let dir = Self::config_dir();
        std::fs::create_dir_all(&dir)?;
        let content = toml::to_string_pretty(self)?;
        std::fs::write(Self::config_path(), content)?;
        Ok(())
    }

    pub fn token_or_env(&self) -> Option<String> {
        self.token
            .clone()
            .or_else(|| std::env::var("GITHUB_TOKEN").ok())
    }
}
