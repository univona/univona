use serde::{Deserialize, Serialize};

/// Mention 信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MentionInfo {
    pub message_id: String,
    pub mentioned_member_id: String,
    pub channel_id: String,
}
