use serde::{Deserialize, Serialize};

/// 通过 identity_key 查找成员请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupMemberRequest {
    pub identity_key: String,
}

/// 查找成员响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupMemberResponse {
    pub member_id: String,
    pub username: String,
    pub display_name: Option<String>,
}

/// 发送联系人请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactRequestPayload {
    pub to_member_id: String,
    pub message: Option<String>,
}

/// 联系人请求响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactRequestResponse {
    pub id: String,
    pub from_member_id: String,
    pub to_member_id: String,
    pub status: String,
    pub message: Option<String>,
    pub channel_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_display_name: Option<String>,
}

/// 联系人信息（已接受的联系人）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactInfo {
    pub member_id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub dm_channel_id: String,
}

/// 联系人请求列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactRequestList {
    pub incoming: Vec<ContactRequestResponse>,
    pub outgoing: Vec<ContactRequestResponse>,
}
