use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Univona-specific UUID type wrapping uuid::Uuid (UUIDv7 for ordering, UUIDv4 for random).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NxlUuid(pub Uuid);

impl NxlUuid {
    /// Generate a new UUIDv7 (time-ordered).
    pub fn now_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// Generate a random UUIDv4.
    pub fn random_v4() -> Self {
        Self(Uuid::new_v4())
    }

    /// Parse from string.
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Ok(Self(Uuid::parse_str(s)?))
    }

    /// Get the inner UUID.
    pub fn inner(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for NxlUuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for NxlUuid {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<NxlUuid> for Uuid {
    fn from(nxl: NxlUuid) -> Self {
        nxl.0
    }
}

/// Prefix for all Univona identity strings.
pub const UNIVONA_ID_PREFIX: &str = "nxl:";

/// Univona identity derived from an Ed25519 public key.
///
/// Format: `nxl:` + Base58(SHA-256(Ed25519_PubKey))
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UnivonaId(String);

impl UnivonaId {
    /// Derive a UnivonaId from an Ed25519 public key (32 bytes).
    pub fn from_public_key(public_key: &[u8; 32]) -> Self {
        let hash = Sha256::digest(public_key);
        let encoded = bs58::encode(hash).into_string();
        Self(format!("{UNIVONA_ID_PREFIX}{encoded}"))
    }

    /// Parse a UnivonaId from a string, validating the `nxl:` prefix.
    pub fn parse(s: &str) -> Option<Self> {
        if s.starts_with(UNIVONA_ID_PREFIX) {
            let payload = &s[UNIVONA_ID_PREFIX.len()..];
            // Validate that the payload is valid Base58
            if bs58::decode(payload).into_vec().is_ok() {
                return Some(Self(s.to_string()));
            }
        }
        None
    }

    /// Get the full string representation including prefix.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Get just the Base58-encoded hash portion (without prefix).
    pub fn hash_part(&self) -> &str {
        &self.0[UNIVONA_ID_PREFIX.len()..]
    }
}

impl fmt::Display for UnivonaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for UnivonaId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_univona_id_deterministic() {
        let pubkey = [42u8; 32];
        let id1 = UnivonaId::from_public_key(&pubkey);
        let id2 = UnivonaId::from_public_key(&pubkey);
        assert_eq!(id1, id2);
        assert!(id1.as_str().starts_with("nxl:"));
    }

    #[test]
    fn test_univona_id_different_keys() {
        let key_a = [1u8; 32];
        let key_b = [2u8; 32];
        assert_ne!(
            UnivonaId::from_public_key(&key_a),
            UnivonaId::from_public_key(&key_b)
        );
    }

    #[test]
    fn test_univona_id_parse_valid() {
        let pubkey = [42u8; 32];
        let id = UnivonaId::from_public_key(&pubkey);
        let parsed = UnivonaId::parse(id.as_str()).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_univona_id_parse_invalid() {
        assert!(UnivonaId::parse("invalid").is_none());
        assert!(UnivonaId::parse("nxl:!!!invalid-base58!!!").is_none());
    }
}
