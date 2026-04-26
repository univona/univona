use serde::{Deserialize, Serialize};

/// Challenge issued by the server for client authentication.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthChallenge {
    /// Unique challenge ID (for anti-replay).
    pub challenge_id: String,
    /// Random nonce bytes (hex-encoded).
    pub nonce: String,
    /// Server timestamp (millis since epoch).
    pub timestamp: i64,
    /// Challenge expiry (millis since epoch).
    pub expires_at: i64,
}

/// Client's response to an authentication challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    /// The challenge ID being responded to.
    pub challenge_id: String,
    /// Ed25519 public key of the client (hex-encoded).
    pub public_key: String,
    /// Ed25519 signature of the challenge nonce (hex-encoded).
    pub signature: String,
    /// Device ID (for multi-device support).
    pub device_id: String,
}

/// Authentication token returned after successful verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthToken {
    /// JWT access token.
    pub access_token: String,
    /// JWT refresh token.
    pub refresh_token: String,
    /// Access token expiry (millis since epoch).
    pub expires_at: i64,
    /// The member's UnivonaId.
    pub member_id: String,
}

/// Registration request for a new member.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    /// Desired username.
    pub username: String,
    /// Optional display name.
    pub display_name: Option<String>,
    /// Ed25519 identity public key (hex-encoded).
    pub identity_key: String,
    /// Device information.
    pub device: DeviceRegistration,
}

/// Device registration data included in registration or device addition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRegistration {
    /// Device ID (UUIDv4).
    pub device_id: String,
    /// Platform (android, ios, macos, windows, linux, web).
    pub platform: String,
    /// Human-readable device name.
    pub device_name: String,
    /// Device identity key (Ed25519, hex-encoded).
    pub device_identity_key: String,
    /// Signed prekey (X25519, hex-encoded).
    pub signed_prekey: String,
    /// Signature of signed prekey by device identity key (hex-encoded).
    pub signed_prekey_signature: String,
    /// Signed prekey ID.
    pub signed_prekey_id: u32,
}

/// Token refresh request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshRequest {
    /// The refresh token to exchange.
    pub refresh_token: String,
}

/// Update profile request (display name, bio, avatar).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub display_name: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}
