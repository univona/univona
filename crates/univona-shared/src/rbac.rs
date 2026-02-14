use serde::{Deserialize, Serialize};

/// 社区角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// 访客 (最低权限)
    Guest = 0,
    /// 普通成员
    Member = 1,
    /// 版主
    Moderator = 2,
    /// 管理员
    Admin = 3,
    /// 所有者 (最高权限)
    Owner = 4,
}

/// 权限枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    // 消息权限
    SendMessage,
    DeleteOwnMessage,
    DeleteAnyMessage,
    PinMessage,

    // 频道权限
    CreateChannel,
    UpdateChannel,
    DeleteChannel,
    ViewChannel,

    // 成员权限
    InviteMember,
    KickMember,
    BanMember,
    ManageRoles,

    // 媒体权限
    UploadMedia,
    ManageMedia,

    // 管理权限
    ViewAuditLog,
    ManageServer,
    ManageChannelEncryption,
}

impl Role {
    /// 检查角色是否拥有指定权限
    pub fn has_permission(&self, permission: Permission) -> bool {
        match permission {
            // 所有人都能查看频道和发消息
            Permission::ViewChannel => true,
            Permission::SendMessage => *self >= Role::Member,
            Permission::DeleteOwnMessage => *self >= Role::Member,
            Permission::UploadMedia => *self >= Role::Member,

            // 版主权限
            Permission::DeleteAnyMessage => *self >= Role::Moderator,
            Permission::PinMessage => *self >= Role::Moderator,
            Permission::KickMember => *self >= Role::Moderator,
            Permission::BanMember => *self >= Role::Moderator,

            // 管理员权限
            Permission::CreateChannel => *self >= Role::Admin,
            Permission::UpdateChannel => *self >= Role::Admin,
            Permission::DeleteChannel => *self >= Role::Admin,
            Permission::InviteMember => *self >= Role::Admin,
            Permission::ManageRoles => *self >= Role::Admin,
            Permission::ManageMedia => *self >= Role::Admin,
            Permission::ViewAuditLog => *self >= Role::Admin,
            Permission::ManageChannelEncryption => *self >= Role::Admin,

            // 所有者权限
            Permission::ManageServer => *self >= Role::Owner,
        }
    }

    /// 从字符串解析角色
    pub fn from_str_role(s: &str) -> Option<Self> {
        match s {
            "guest" => Some(Role::Guest),
            "member" => Some(Role::Member),
            "moderator" => Some(Role::Moderator),
            "admin" => Some(Role::Admin),
            "owner" => Some(Role::Owner),
            _ => None,
        }
    }

    /// 转为字符串
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Guest => "guest",
            Role::Member => "member",
            Role::Moderator => "moderator",
            Role::Admin => "admin",
            Role::Owner => "owner",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_role_ordering() {
        assert!(Role::Owner > Role::Admin);
        assert!(Role::Admin > Role::Moderator);
        assert!(Role::Moderator > Role::Member);
        assert!(Role::Member > Role::Guest);
    }

    #[test]
    fn test_permissions() {
        assert!(Role::Owner.has_permission(Permission::ManageServer));
        assert!(!Role::Admin.has_permission(Permission::ManageServer));
        assert!(Role::Admin.has_permission(Permission::CreateChannel));
        assert!(Role::Admin.has_permission(Permission::ManageChannelEncryption));
        assert!(!Role::Moderator.has_permission(Permission::ManageChannelEncryption));
        assert!(Role::Moderator.has_permission(Permission::KickMember));
        assert!(!Role::Member.has_permission(Permission::KickMember));
        assert!(Role::Member.has_permission(Permission::SendMessage));
        assert!(Role::Guest.has_permission(Permission::ViewChannel));
        assert!(!Role::Guest.has_permission(Permission::SendMessage));
    }
}
