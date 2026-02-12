use std::fmt;

use serde::{Deserialize, Serialize};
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
