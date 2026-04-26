pub mod auth;
pub mod channel;
pub mod config;
pub mod contacts;
pub mod error;
pub mod message;
pub mod pow;
pub mod proto;
pub mod rbac;
pub mod types;
pub mod zkp;

pub use auth::{
    AuthChallenge, AuthResponse, AuthToken, DeviceRegistration, RefreshRequest, RegisterRequest,
    UpdateProfileRequest,
};
pub use channel::{
    AddChannelMemberRequest, ChannelCategory, ChannelMemberResponse, ChannelResponse, ChannelType,
    CreateCategoryRequest, CreateChannelRequest, EncryptionPolicy, NotificationLevel,
    UpdateChannelRequest, UpdateEncryptionPolicyRequest,
};
pub use config::{ApnsConfig, FcmConfig, PanelConfig, PushConfig, ServerConfig};
pub use contacts::{
    ContactInfo, ContactRequestList, ContactRequestPayload, ContactRequestResponse,
    LookupMemberRequest, LookupMemberResponse, MemberPresence, PresenceQuery, PresenceResponse,
};
pub use error::{ApiResponse, AppError, PaginationInfo, PaginationParams};
pub use message::MentionInfo;
pub use pow::{PowChallenge, PowSolution};
pub use rbac::{Permission, Role};
pub use types::{NxlUuid, UnivonaId};
pub use zkp::age_proof::{AgeProof, AgeProver, AgeVerifier};

/// Crate version from Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
