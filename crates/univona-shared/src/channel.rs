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
}

/// 创建频道请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateChannelRequest {
    pub name: String,
    pub description: Option<String>,
    pub channel_type: ChannelType,
    pub avatar_url: Option<String>,
}

/// 更新频道请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateChannelRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub channel_type: Option<ChannelType>,
    pub avatar_url: Option<String>,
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
}

/// 添加频道成员请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddChannelMemberRequest {
    pub member_id: String,
    pub role: Option<String>,
}
