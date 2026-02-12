use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

/// PoW challenge for anti-spam protection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowChallenge {
    /// Random nonce from server
    pub challenge: String,
    /// Required number of leading zero bits
    pub difficulty: u8,
    /// Challenge expiry timestamp (Unix seconds)
    pub expires_at: i64,
}

/// PoW solution submitted by client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowSolution {
    pub challenge: String,
    pub nonce: u64,
    pub difficulty: u8,
}

impl PowChallenge {
    /// Create a new PoW challenge
    pub fn new(difficulty: u8, ttl_secs: i64) -> Self {
        let challenge = uuid::Uuid::new_v4().to_string();
        let expires_at = chrono::Utc::now().timestamp() + ttl_secs;
        Self { challenge, difficulty, expires_at }
    }

    /// Check if the challenge has expired
    pub fn is_expired(&self) -> bool {
        chrono::Utc::now().timestamp() > self.expires_at
    }
}

impl PowSolution {
    /// Verify this solution against the expected difficulty
    pub fn verify(&self) -> bool {
        let input = format!("{}:{}", self.challenge, self.nonce);
        let hash = Sha256::digest(input.as_bytes());
        leading_zero_bits(&hash) >= self.difficulty as u32
    }

    /// Solve a challenge by brute-force
    pub fn solve(challenge: &PowChallenge) -> Self {
        let mut nonce: u64 = 0;
        loop {
            let input = format!("{}:{}", challenge.challenge, nonce);
            let hash = Sha256::digest(input.as_bytes());
            if leading_zero_bits(&hash) >= challenge.difficulty as u32 {
                return Self {
                    challenge: challenge.challenge.clone(),
                    nonce,
                    difficulty: challenge.difficulty,
                };
            }
            nonce += 1;
        }
    }
}

/// Count the number of leading zero bits in a hash
fn leading_zero_bits(hash: &[u8]) -> u32 {
    let mut count = 0u32;
    for &byte in hash {
        if byte == 0 {
            count += 8;
        } else {
            count += byte.leading_zeros();
            break;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pow_solve_and_verify() {
        let challenge = PowChallenge::new(8, 300); // 8 leading zero bits = 1 zero byte
        let solution = PowSolution::solve(&challenge);
        assert!(solution.verify());
    }

    #[test]
    fn test_pow_invalid_solution() {
        let solution = PowSolution {
            challenge: "test-challenge".to_string(),
            nonce: 0,
            difficulty: 32, // impossibly high for nonce=0
        };
        assert!(!solution.verify());
    }

    #[test]
    fn test_leading_zero_bits() {
        assert_eq!(leading_zero_bits(&[0, 0, 0xFF]), 16);
        assert_eq!(leading_zero_bits(&[0x0F, 0xFF]), 4);
        assert_eq!(leading_zero_bits(&[0xFF]), 0);
        assert_eq!(leading_zero_bits(&[0, 0, 0, 0]), 32);
    }

    #[test]
    fn test_challenge_expiry() {
        let mut challenge = PowChallenge::new(8, 300);
        assert!(!challenge.is_expired());
        challenge.expires_at = chrono::Utc::now().timestamp() - 1;
        assert!(challenge.is_expired());
    }
}
