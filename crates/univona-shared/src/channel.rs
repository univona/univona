use serde::{Deserialize, Serialize};

/// 频道通知级别
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationLevel {
    /// 所有消息
    #[default]
    All,
    /// 仅@提及
    MentionsOnly,
    /// 静音
    Muted,
}

impl NotificationLevel {
    pub fn from_str_level(s: &str) -> Self {
        match s {
            "mentions_only" => Self::MentionsOnly,
            "muted" => Self::Muted,
            _ => Self::All,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::MentionsOnly => "mentions_only",
            Self::Muted => "muted",
        }
    }
}

/// 频道分类
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelCategory {
    pub id: String,
    pub name: String,
    pub position: i32,
}

/// 创建分类请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub position: Option<i32>,
}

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
    /// 默认监管模式 — 服务端可保存明文并进行内容审计
    #[serde(alias = "plaintext")]
    PlaintextMonitored,
    /// 显式私密端到端加密模式 — 服务端不得监听正文
    #[serde(alias = "e2e_required", alias = "admin_encrypted")]
    PrivateE2ee,
}

impl Default for EncryptionPolicy {
    fn default() -> Self {
        Self::PlaintextMonitored
    }
}

impl EncryptionPolicy {
    /// 从字符串解析
    pub fn from_str_policy(s: &str) -> Option<Self> {
        match s {
            "plaintext_monitored" | "plaintext" => Some(Self::PlaintextMonitored),
            "private_e2ee" | "e2e_required" | "admin_encrypted" => Some(Self::PrivateE2ee),
            _ => None,
        }
    }

    /// 转为字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PlaintextMonitored => "plaintext_monitored",
            Self::PrivateE2ee => "private_e2ee",
        }
    }

    /// 是否需要端到端加密
    pub fn requires_encryption(&self) -> bool {
        matches!(self, Self::PrivateE2ee)
    }
}

#[cfg(test)]
mod tests {
    use super::EncryptionPolicy;

    #[test]
    fn encryption_policy_uses_explicit_dual_mode_names() {
        assert_eq!(EncryptionPolicy::default(), EncryptionPolicy::PlaintextMonitored);
        assert_eq!(EncryptionPolicy::PlaintextMonitored.as_str(), "plaintext_monitored");
        assert_eq!(EncryptionPolicy::PrivateE2ee.as_str(), "private_e2ee");
    }

    #[test]
    fn encryption_policy_accepts_legacy_policy_names_as_aliases() {
        assert_eq!(
            EncryptionPolicy::from_str_policy("plaintext"),
            Some(EncryptionPolicy::PlaintextMonitored)
        );
        assert_eq!(
            EncryptionPolicy::from_str_policy("e2e_required"),
            Some(EncryptionPolicy::PrivateE2ee)
        );
        assert_eq!(
            EncryptionPolicy::from_str_policy("admin_encrypted"),
            Some(EncryptionPolicy::PrivateE2ee)
        );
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
    pub category_id: Option<String>,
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
    pub notification_level: String,
}

/// 添加频道成员请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddChannelMemberRequest {
    pub member_id: String,
    pub role: Option<String>,
}
