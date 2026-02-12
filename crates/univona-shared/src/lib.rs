pub mod config;
pub mod error;
pub mod proto;
pub mod types;

pub use config::{PanelConfig, ServerConfig};
pub use error::{ApiResponse, AppError, PaginationInfo, PaginationParams};
pub use types::NxlUuid;

/// Crate version from Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
