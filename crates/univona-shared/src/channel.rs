use serde::{Deserialize, Serialize};

/// 频道类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelType {
    /// 公开频道 (所有成员可见)
    Public,
    /// 私有频道 (仅邀请可见)
    Private,
    /// 公告频道 (仅管理员可发送)
    Announce,
    /// 私聊频道 (两人 DM)
    Direct,
}

/// 频道加密策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncryptionPolicy {
    /// Mode B: 明文 — 服务端存储明文，可审计
    Plaintext,
    /// Mode A: 端到端加密 — X3DH + Double Ratchet，服务器零知识
    E2eRequired,
    /// Mode C: 管理员启用加密 — 与 Mode A 相同协议，管理员主动开启
    AdminEncrypted,
}

impl Default for EncryptionPolicy {
    fn default() -> Self {
        Self::Plaintext
    }
}

impl EncryptionPolicy {
    /// 从字符串解析
    pub fn from_str_policy(s: &str) -> Option<Self> {
        match s {
            "plaintext" => Some(Self::Plaintext),
            "e2e_required" => Some(Self::E2eRequired),
            "admin_encrypted" => Some(Self::AdminEncrypted),
            _ => None,
        }
    }

    /// 转为字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Plaintext => "plaintext",
            Self::E2eRequired => "e2e_required",
            Self::AdminEncrypted => "admin_encrypted",
        }
    }

    /// 是否需要端到端加密
    pub fn requires_encryption(&self) -> bool {
        matches!(self, Self::E2eRequired | Self::AdminEncrypted)
    }
}

/// 创建频道请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    pub description: Option<String>,
    pub channel_type: ChannelType,
    pub avatar_url: Option<String>,
    pub encryption_policy: Option<EncryptionPolicy>,
}

/// 更新频道请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateChannelRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub channel_type: Option<ChannelType>,
    pub avatar_url: Option<String>,
    pub encryption_policy: Option<EncryptionPolicy>,
    pub announcement: Option<String>,
}

/// 更新加密策略请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEncryptionPolicyRequest {
    pub encryption_policy: EncryptionPolicy,
}

/// 频道响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub channel_type: ChannelType,
    pub avatar_url: Option<String>,
    pub created_by: String,
    pub member_count: i64,
    pub encryption_policy: EncryptionPolicy,
    pub announcement: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 频道成员响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelMemberResponse {
    pub member_id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub role: String,
    pub joined_at: i64,
    pub muted_until: Option<i64>,
}

/// 添加频道成员请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddChannelMemberRequest {
    pub member_id: String,
    pub role: Option<String>,
}
