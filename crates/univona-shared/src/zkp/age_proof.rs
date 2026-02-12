//! 基于 Pedersen 承诺的简化年龄证明
//!
//! 注意: 这是简化的概念验证实现。
//! 真正的零知识证明系统需要使用 bulletproofs 或 zk-SNARKs 库
//! 来保证数学上的安全性和不可伪造性。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// 年龄证明
///
/// 包含承诺值和响应值，用于证明用户年龄超过指定阈值，
/// 而不泄露用户的确切年龄。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgeProof {
    /// Pedersen 承诺: SHA256(age_delta || nonce)
    pub commitment: [u8; 32],
    /// 响应: SHA256(commitment || threshold)
    pub response: [u8; 32],
    /// 年龄阈值
    pub threshold: u8,
}

/// 年龄证明生成器
///
/// 使用秘密值和随机 nonce 生成零知识年龄证明
pub struct AgeProver {
    /// 用户秘密 (作为额外熵源)
    secret: Vec<u8>,
}

impl AgeProver {
    /// 使用指定秘密创建证明器
    pub fn new_with_secret(secret: &[u8]) -> Self {
        Self {
            secret: secret.to_vec(),
        }
    }

    /// 证明用户年龄大于等于指定阈值
    ///
    /// 流程:
    /// 1. 计算 age_delta = 当前年份 - birth_year
    /// 2. 验证 age_delta >= threshold_age
    /// 3. 生成 nonce (基于秘密和时间戳)
    /// 4. commitment = SHA256(age_delta || nonce)
    /// 5. response = SHA256(commitment || threshold)
    pub fn prove_age_above(
        &self,
        birth_year: u16,
        threshold_age: u8,
    ) -> Result<AgeProof, String> {
        // 获取当前年份
        let current_year = chrono::Utc::now().year() as u16;

        // 计算年龄差
        if birth_year > current_year {
            return Err("出生年份不能大于当前年份".to_string());
        }
        let age_delta = current_year - birth_year;

        // 验证年龄是否满足阈值
        if age_delta < threshold_age as u16 {
            return Err(format!(
                "年龄不满足要求: 实际 {} 岁, 要求 >= {} 岁",
                age_delta, threshold_age
            ));
        }

        // 生成 nonce (基于秘密值，保证同一用户生成的证明具有确定性)
        let nonce = {
            let mut hasher = Sha256::new();
            hasher.update(&self.secret);
            hasher.update(age_delta.to_le_bytes());
            hasher.update(threshold_age.to_le_bytes());
            let result: [u8; 32] = hasher.finalize().into();
            result
        };

        // 构建承诺: commitment = SHA256(age_delta || nonce)
        let commitment = {
            let mut hasher = Sha256::new();
            hasher.update(age_delta.to_le_bytes());
            hasher.update(nonce);
            let result: [u8; 32] = hasher.finalize().into();
            result
        };

        // 构建响应: response = SHA256(commitment || threshold)
        let response = {
            let mut hasher = Sha256::new();
            hasher.update(commitment);
            hasher.update(threshold_age.to_le_bytes());
            let result: [u8; 32] = hasher.finalize().into();
            result
        };

        Ok(AgeProof {
            commitment,
            response,
            threshold: threshold_age,
        })
    }
}

/// 需要导入 chrono 的年份方法
use chrono::Datelike;

/// 年龄证明验证器
///
/// 验证零知识年龄证明的有效性
pub struct AgeVerifier;

impl AgeVerifier {
    /// 验证年龄证明
    ///
    /// 简化验证: 检查 commitment 和 response 格式正确、非空。
    /// 完整的零知识证明验证需要使用配对密码学来确保证明不可伪造。
    pub fn verify(proof: &AgeProof) -> bool {
        // 检查 commitment 非空 (非全零)
        let commitment_valid = proof.commitment.iter().any(|&b| b != 0);

        // 检查 response 非空 (非全零)
        let response_valid = proof.response.iter().any(|&b| b != 0);

        // 验证 response 与 commitment 的一致性
        // response 应该等于 SHA256(commitment || threshold)
        let expected_response = {
            let mut hasher = Sha256::new();
            hasher.update(proof.commitment);
            hasher.update(proof.threshold.to_le_bytes());
            let result: [u8; 32] = hasher.finalize().into();
            result
        };

        let response_consistent = proof.response == expected_response;

        commitment_valid && response_valid && response_consistent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_age_proof_generation() {
        let prover = AgeProver::new_with_secret(b"test-secret-key");

        // 测试合法年龄 (假设 birth_year 使得年龄 > 18)
        let result = prover.prove_age_above(2000, 18);
        assert!(result.is_ok());

        let proof = result.unwrap();
        assert_eq!(proof.threshold, 18);
        // 承诺和响应不应为全零
        assert!(proof.commitment.iter().any(|&b| b != 0));
        assert!(proof.response.iter().any(|&b| b != 0));

        // 测试年龄不足
        let result = prover.prove_age_above(2020, 18);
        assert!(result.is_err());

        // 测试出生年份大于当前年份
        let result = prover.prove_age_above(2030, 18);
        assert!(result.is_err());
    }

    #[test]
    fn test_age_proof_verification() {
        let prover = AgeProver::new_with_secret(b"verification-test-key");

        // 生成有效证明
        let proof = prover.prove_age_above(1990, 18).unwrap();

        // 验证应通过
        assert!(AgeVerifier::verify(&proof));

        // 篡改 commitment 应导致验证失败
        let mut tampered = proof.clone();
        tampered.commitment[0] ^= 0xFF;
        assert!(!AgeVerifier::verify(&tampered));

        // 篡改 response 应导致验证失败
        let mut tampered_response = proof.clone();
        tampered_response.response[0] ^= 0xFF;
        assert!(!AgeVerifier::verify(&tampered_response));

        // 全零 commitment 应验证失败
        let invalid = AgeProof {
            commitment: [0u8; 32],
            response: [0u8; 32],
            threshold: 18,
        };
        assert!(!AgeVerifier::verify(&invalid));
    }
}
