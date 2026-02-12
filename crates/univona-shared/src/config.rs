use figment::{
    Figment,
    providers::{Env, Format, Toml},
};
use serde::{Deserialize, Serialize};

// ── Shared config components ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default)]
    pub json: bool,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            json: false,
        }
    }
}

// ── Daemon configuration ──

/// Configuration for Univona Daemon (lightweight community core).
/// Loaded from `univona-daemon.toml` or `UNIVONA_DAEMON_` env vars.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_daemon_port")]
    pub port: u16,
    pub database: DatabaseConfig,
    #[serde(default)]
    pub redis: Option<RedisConfig>,
    #[serde(default)]
    pub log: LogConfig,
}

impl ServerConfig {
    pub fn load() -> Result<Self, figment::Error> {
        Figment::new()
            .merge(Toml::file("univona-daemon.toml"))
            .merge(Toml::file("Univona.toml"))
            .merge(Env::prefixed("UNIVONA_").split("__"))
            .extract()
    }
}

// ── Panel configuration ──

/// Configuration for Univona Panel (management hub + centralized services).
/// Loaded from `univona-panel.toml` or `UNIVONA_PANEL_` env vars.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_panel_port")]
    pub port: u16,
    pub database: DatabaseConfig,
    #[serde(default)]
    pub redis: Option<RedisConfig>,
    #[serde(default)]
    pub log: LogConfig,
}

impl PanelConfig {
    pub fn load() -> Result<Self, figment::Error> {
        Figment::new()
            .merge(Toml::file("univona-panel.toml"))
            .merge(Env::prefixed("UNIVONA_PANEL_").split("__"))
            .extract()
    }
}

// ── Defaults ──

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_daemon_port() -> u16 {
    3001
}

fn default_panel_port() -> u16 {
    3000
}

fn default_max_connections() -> u32 {
    10
}

fn default_log_level() -> String {
    "info".to_string()
}
