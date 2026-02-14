# 三层信任模型

Univona 支持三种不同的频道加密模式，使社区管理员可以在隐私与合规之间进行明确的权衡控制。

## 模式

### 模式 A — 点对点端到端加密 (`e2e_required`)

- **协议**: X3DH 密钥交换 + Double Ratchet（Signal 协议）。
- **服务器角色**: 零知识中继。守护进程仅存储不透明的密文，无法读取、索引或搜索消息内容。
- **安全保证**: 前向保密、妥协后安全、可否认性。
- **谁可以读取**: 仅目标接收者的设备。
- **使用场景**: 高隐私社区、举报人频道、敏感私信。

### 模式 B — 服务器路由的明文 (`plaintext`，默认)

- **协议**: 消息以明文形式在守护进程上传输和存储。
- **服务器角色**: 完全的内容可见性。消息以明文存档在 `plaintext_content` 中，用于合规、审计、全文搜索和插件访问。
- **安全保证**: 传输中使用 TLS；静态数据保护取决于基础设施。
- **谁可以读取**: 服务器运营者、拥有 `ViewAuditLog` 权限的社区管理员。
- **使用场景**: 公开社区、受监管行业、客户支持。

### 模式 C — 管理员启用的加密 (`admin_encrypted`)

- **协议**: 与模式 A 相同（X3DH + Double Ratchet）。
- **服务器角色**: 与模式 A 相同（零知识中继）。
- **与模式 A 的区别**: 加密是由*管理员发起*的，而非协议强制的。管理员明确选择启用加密，并承认放弃服务器端审计能力。
- **谁可以读取**: 仅持有会话密钥的参与者。
- **使用场景**: 管理员希望为其社区提供隐私保护，但不需要协议级别保证的场景。

## 数据流

```
模式 B（明文）:
  客户端 → [明文信封] → 守护进程 → 存储 plaintext_content, is_encrypted=false
                                   → 中继给接收者

模式 A / C（加密）:
  客户端 → [加密信封, is_encrypted=true] → 守护进程 → 仅存储密文, plaintext_content=NULL
                                                     → 中继给接收者
  接收者 → 使用 Double Ratchet 会话在本地解密
```

## 威胁模型

| 威胁                          | 模式 A | 模式 B | 模式 C |
|-------------------------------|--------|--------|--------|
| 服务器被攻破后消息被读取       | 安全   | 暴露   | 安全   |
| TLS 中间人攻击                | 安全   | 暴露   | 安全   |
| 管理员读取消息                | 安全   | 可以   | 安全   |
| 执法机关传票                  | 无明文 | 有明文 | 无明文 |
| 恶意插件读取内容              | 否（content=None） | 是 | 否（content=None） |
| 前向保密                      | 是     | 否     | 是     |
| 消息可搜索性（服务器端）       | 否     | 是     | 否     |

## 安全属性

- **前向保密**（模式 A/C）: 长期密钥的泄露不会暴露过去的消息。
- **妥协后安全**（模式 A/C）: 会话密钥被泄露后，通过棘轮机制在几次消息交换后即可恢复安全性。
- **可否认性**（模式 A/C）: 密文无法向第三方证明来自特定发送者。
- **合规就绪**（模式 B）: 完整的明文存档以满足监管要求。

## 用户同意模型

- 加入服务器即表示同意该服务器的数据政策。
- 当用户首次连接到运行模式 B（明文）的服务器时，客户端会显示一次性隐私通知：*"此服务器以明文形式存储消息。服务器运营者可以读取您的消息。"*
- 用户的确认信息按服务器持久化存储在 `SharedPreferences` 中，因此该对话框仅显示一次。
- 模式 A/C 频道显示绿色锁标识；模式 B 频道显示灰色盾牌标识。

## 插件交互

插件接收 `PluginEvent::MessageReceived` 事件。`content` 字段的行为因模式而异：

| 模式 | `content` 字段 |
|------|-----------------|
| B（明文） | `Some(plaintext_string)` |
| A（e2e_required） | `None` — 插件无法访问加密内容 |
| C（admin_encrypted） | `None` — 与模式 A 相同 |

需要消息内容的插件（例如内容审核机器人）应仅部署在模式 B 频道上。

## RBAC

更改频道的加密策略需要 `ManageChannelEncryption` 权限，该权限授予 `Admin` 和 `Owner` 角色。

## API

### 设置加密策略

```
PUT /api/v1/channels/{id}/encryption-policy
Content-Type: application/json
Authorization: Bearer <token>

{
  "encryption_policy": "e2e_required"  // 或 "plaintext", "admin_encrypted"
}
```

### 响应

`ChannelResponse` 对象包含一个 `encryption_policy` 字段：

```json
{
  "id": "...",
  "name": "general",
  "encryption_policy": "plaintext",
  ...
}
```

## 数据库架构

```sql
-- 添加到 channels 表
ALTER TABLE channels ADD COLUMN encryption_policy VARCHAR(32) NOT NULL DEFAULT 'plaintext';

-- 添加到 messages 表
ALTER TABLE messages ADD COLUMN plaintext_content TEXT;
ALTER TABLE messages ADD COLUMN is_encrypted BOOLEAN NOT NULL DEFAULT false;
```

## 迁移路径

1. 所有现有频道默认为 `plaintext`（模式 B），保持当前行为。
2. 所有现有消息默认为 `is_encrypted = false`。
3. 管理员可以随时将频道切换为 `e2e_required` 或 `admin_encrypted`。
4. 从加密切换到明文**不会**追溯解密旧消息。
5. 从明文切换到加密**不会**追溯加密旧消息。

## 线路协议

`Envelope` protobuf 新增了一个 `bool is_encrypted = 10` 字段。客户端在发送前根据频道的加密策略设置此字段。守护进程使用此标志和频道策略来确定存储行为。

```protobuf
message Envelope {
  // ... 现有字段 ...
  bool is_encrypted = 10;
}

enum ChannelEncryptionPolicy {
  CHANNEL_ENCRYPTION_POLICY_UNSPECIFIED = 0;
  CHANNEL_ENCRYPTION_POLICY_PLAINTEXT = 1;
  CHANNEL_ENCRYPTION_POLICY_E2E_REQUIRED = 2;
  CHANNEL_ENCRYPTION_POLICY_ADMIN_ENCRYPTED = 3;
}
```

## 客户端行为摘要

| 频道策略 | 发送 | 接收 |
|---------------|------|---------|
| `plaintext` | 始终发送明文，`is_encrypted=false` | 直接显示内容 |
| `e2e_required` | 必须通过 Double Ratchet 加密，`is_encrypted=true` | 通过 Double Ratchet 解密 |
| `admin_encrypted` | 必须通过 Double Ratchet 加密，`is_encrypted=true` | 通过 Double Ratchet 解密 |
