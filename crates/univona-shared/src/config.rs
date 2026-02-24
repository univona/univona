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

// ── Push notification configuration ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushConfig {
    pub fcm: Option<FcmConfig>,
    pub apns: Option<ApnsConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FcmConfig {
    /// Google Cloud project ID.
    pub project_id: String,
    /// Path to the service account JSON file.
    pub service_account_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApnsConfig {
    /// Path to the .p8 private key file.
    pub key_path: String,
    /// Key ID from Apple Developer portal.
    pub key_id: String,
    /// Team ID from Apple Developer portal.
    pub team_id: String,
    /// App bundle ID (used as APNs topic).
    pub bundle_id: String,
    /// Whether to use the sandbox environment.
    #[serde(default)]
    pub sandbox: bool,
}

// ── Security configuration ──

/// 安全相关配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    /// 允许的 CORS 源列表（默认 ["http://localhost:3000"]）
    /// 配置 ["*"] 则等同于 allow_origin(Any)，仅建议开发环境使用
    #[serde(default = "default_cors_origins")]
    pub cors_origins: Vec<String>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            cors_origins: default_cors_origins(),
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
    #[serde(default)]
    pub push: Option<PushConfig>,
    #[serde(default)]
    pub security: SecurityConfig,
    /// 社区名称，用于联系人请求通知中标识来源社区。
    #[serde(default = "default_community_name")]
    pub community_name: String,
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

fn default_cors_origins() -> Vec<String> {
    vec!["http://localhost:3000".to_string()]
}

fn default_community_name() -> String {
    "Univona Official".to_string()
}
