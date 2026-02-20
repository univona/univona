<p align="center">
  <h1 align="center">Univona</h1>
  <p align="center">
    <strong>混合架构即时通讯平台 — 共享类型库 + Protobuf 协议定义</strong>
  </p>
  <p align="center">
    <a href="./README_EN.md">English</a> |
    <a href="./ARCHITECTURE.md">架构设计</a> |
    <a href="./ROADMAP.md">开发路线图</a> |
    <a href="./CONTRIBUTING.md">参与贡献</a>
  </p>
</p>

---

## 本仓库是什么

本仓库（`univona/univona`）是 Univona 平台的**基础仓库**，包含所有服务端和客户端共享的核心组件：

- **`univona-shared`** — Rust 共享类型库（错误类型、配置管理、认证结构、频道模型、RBAC 权限、Protobuf 生成代码等）
- **`protocol/`** — Protobuf v1 协议定义（消息信封、内容格式、身份、群组、回执、系统消息）
- **`docs/`** — mdBook 项目文档（架构、快速开始、贡献指南）

Daemon、Panel、Admin Server 和 Client 均依赖 `univona-shared` crate 作为公共类型基础。

---

## Univona 平台简介

**Univona** = **Uni**（统一）+ **Vona**（源自拉丁语 *vox*，声音）= **统一之声**

Univona 是一个开源、跨平台的即时通讯平台，在同一个 App 中融合中心化与去中心化通讯。用户自主选择连接方式——无需在易用性和安全性之间妥协。

**无需手机号。无需邮箱。无需注册。** 身份由设备生成的 Ed25519 密钥对定义，BIP-39 助记词备份。

### 三种连接模式

```
┌──────────────────────────────────────────────────────────────┐
│                      Univona 客户端                          │
│                                                              │
│  [A] 官方服务器        [B] 社区服务器         [C] P2P 直连    │
│  - 实名认证 (KYC)     - 自建自管             - 设备直连       │
│  - 浏览社区目录       - 完全数据主权         - 无需服务器     │
│  - 官方广场频道       - 自定义规则           - 最高隐私       │
└──────────────────────────────────────────────────────────────┘
```

### 核心特性

- **端到端加密** — Signal Protocol (X3DH + Double Ratchet + ChaCha20-Poly1305)，强制启用，无明文选项
- **零注册身份** — Ed25519 密钥对即身份，BIP-39 助记词恢复
- **混合架构** — 官方目录、自建社区、P2P 直连三种模式自由切换
- **架构级隐私** — 目录服务器仅是电话簿，社区间完全隔离，元数据不汇聚
- **全平台** — Flutter UI + Rust 核心，Android / iOS / macOS / Windows / Linux

---

## 架构概览

```
┌──────────────────────────────────────────────────────────────────┐
│                         Univona 系统全景                         │
│                                                                  │
│                    ┌──────────────────┐                          │
│                    │   目录服务器       │                          │
│                    │  (Admin Server)   │                          │
│                    └────────┬─────────┘                          │
│                             │ 注册/搜索                          │
│              ┌──────────────┼──────────────┐                     │
│              ▼              ▼              ▼                     │
│     ┌──────────────┐ ┌──────────────┐ ┌──────────────┐         │
│     │ 社区 Daemon A │ │ 社区 Daemon B │ │ 社区 Daemon C │         │
│     │  (由 Panel    │ │              │ │              │         │
│     │   统一管理)   │ │ 完全隔离      │ │ 完全隔离      │         │
│     └──────┬───────┘ └──────┬───────┘ └──────┬───────┘         │
│            └────────────────┼────────────────┘                   │
│                             ▼                                    │
│                    ┌──────────────┐                               │
│                    │  客户端 App   │ ←── P2P 直连 (WebRTC)        │
│                    └──────────────┘                               │
└──────────────────────────────────────────────────────────────────┘
```

### 数据可见性

| 数据 | 客户端 | 社区 Daemon | 目录服务器 | P2P 对端 |
|------|--------|------------|-----------|---------|
| 消息明文 | ✓ | ✗ | ✗ | ✓ |
| 通讯元数据 | ✓ | ✓(仅本社区) | ✗ | ✓ |
| 成员列表 | ✓ | ✓(仅本社区) | ✗ | ✗ |
| 身份私钥 | ✓ | ✗ | ✗ | ✗ |

---

## univona-shared 共享库

所有 Univona 服务端和客户端共享的类型定义、错误处理、配置管理和 Protobuf 生成代码。

### 模块

| 模块 | 功能 |
|------|------|
| `types` | 公共类型 — `UnivonaId`、`MemberId`、`ChannelId`、时间戳、分页参数 |
| `auth` | 认证结构 — 挑战-响应、JWT Claims、设备证书 |
| `channel` | 频道模型 — 频道类型、权限、成员角色 |
| `config` | 配置管理 — Figment (TOML + 环境变量) 统一配置结构 |
| `error` | 错误类型 — `UnivonaError` 枚举、API 错误响应格式 |
| `rbac` | 角色权限 — Role、Permission、访问控制矩阵 |
| `pow` | 工作量证明 — 反滥用注册保护 |
| `proto` | Protobuf 生成 — prost 编译的消息类型 |
| `zkp` | 零知识证明 — KYC 隐私验证（预留） |

### Feature Flags

| Feature | 启用内容 | 使用场景 |
|---------|---------|---------|
| `default` | 基础类型 + Protobuf | 所有项目 |
| `server` | + Axum 错误响应集成 | Daemon / Panel / Admin Server |
| `crypto` | + Ed25519 签名/验证 | 需要密码学操作的场景 |

### 使用方式

```toml
# 在其他 crate 的 Cargo.toml 中
[dependencies]
univona-shared = { path = "../univona/crates/univona-shared" }

# 服务端项目启用 server feature
univona-shared = { path = "../univona/crates/univona-shared", features = ["server"] }
```

---

## Protobuf 协议定义

`protocol/univona/v1/` 目录定义了 Univona 的线上传输协议，使用 Protocol Buffers v3 语法。

### 协议文件

| 文件 | 内容 |
|------|------|
| `envelope.proto` | 消息信封 — 加密消息包装、路由信息、设备标识 |
| `content.proto` | 消息内容 — 文本、媒体、文件等内容类型定义 |
| `identity.proto` | 身份协议 — Prekey Bundle、设备注册、密钥交换 |
| `group.proto` | 群组协议 — Sender Keys 分发、群组管理消息 |
| `receipt.proto` | 回执协议 — 送达确认、已读回执 |
| `system.proto` | 系统消息 — 服务器通知、连接状态、错误码 |

### 代码生成

Protobuf 编译通过 `prost-build` 在 `univona-shared/build.rs` 中完成，生成的 Rust 代码通过 `proto` 模块导出。客户端 (Flutter) 侧通过 `protoc` 生成 Dart 代码。

```bash
# Rust 侧：cargo build 时自动编译
cargo build -p univona-shared

# 使用 buf 工具链（可选）
cd protocol && buf generate
```

---

## 项目文档 (mdBook)

`docs/` 目录包含基于 mdBook 的项目文档。

```bash
# 安装 mdBook
cargo install mdbook

# 本地预览
cd docs && mdbook serve

# 构建静态站点
cd docs && mdbook build
```

---

## 项目结构

```
univona/
├── crates/
│   └── univona-shared/          # 共享类型库
│       ├── src/
│       │   ├── lib.rs           # 库入口
│       │   ├── types.rs         # 公共类型（UnivonaId · MemberId · 分页）
│       │   ├── auth.rs          # 认证结构（挑战-响应 · JWT）
│       │   ├── channel.rs       # 频道模型
│       │   ├── config.rs        # 配置管理（Figment）
│       │   ├── error.rs         # 统一错误类型
│       │   ├── rbac.rs          # 角色权限控制
│       │   ├── pow.rs           # 工作量证明
│       │   ├── proto.rs         # Protobuf 生成代码导出
│       │   └── zkp/             # 零知识证明（预留）
│       ├── build.rs             # prost-build 编译脚本
│       └── Cargo.toml
├── protocol/
│   ├── univona/v1/              # Protobuf v1 协议定义
│   │   ├── envelope.proto       # 消息信封
│   │   ├── content.proto        # 消息内容
│   │   ├── identity.proto       # 身份与密钥交换
│   │   ├── group.proto          # 群组协议
│   │   ├── receipt.proto        # 送达/已读回执
│   │   └── system.proto         # 系统消息
│   ├── buf.yaml                 # Buf 配置
│   └── buf.gen.yaml             # Buf 代码生成配置
├── docs/                        # mdBook 项目文档
│   ├── book.toml
│   └── src/
│       ├── SUMMARY.md           # 目录结构
│       ├── introduction.md      # 简介
│       ├── getting-started.md   # 快速开始
│       ├── architecture.md      # 架构概览
│       ├── contributing.md      # 贡献指南
│       ├── api/                 # API 参考文档
│       │   ├── overview.md      # API 总览
│       │   ├── admin-server-api.md  # Admin Server API 详细参考
│       │   ├── daemon-api.md    # Daemon 用户 API
│       │   ├── auth-flow.md     # 认证流程
│       │   └── websocket-protocol.md  # WebSocket 协议
│       ├── modules/             # 功能模块文档
│       │   ├── identity.md      # 身份系统
│       │   ├── encryption.md    # 加密系统
│       │   ├── channels.md      # 频道管理
│       │   ├── messages.md      # 消息系统
│       │   ├── media.md         # 媒体处理
│       │   ├── push-notifications.md  # 推送通知
│       │   ├── offline-relay.md # 离线消息
│       │   ├── sync.md          # 多设备同步
│       │   ├── rbac.md          # 权限控制
│       │   └── bots.md          # Bot 系统
│       ├── configuration/       # 配置文档
│       │   ├── admin-server.md  # Admin Server 配置参考
│       │   ├── environment-variables.md  # 环境变量列表
│       │   └── database-schema.md  # 数据库表结构
│       └── deployment/          # 部署文档
│           ├── quickstart.md    # 快速部署
│           ├── production.md    # 生产环境部署
│           ├── nginx-tls.md     # nginx + TLS 配置
│           └── docker.md        # Docker 部署
├── Cargo.toml                   # Workspace 根配置
├── rust-toolchain.toml          # Rust 1.92
├── clippy.toml                  # Clippy 配置
├── rustfmt.toml                 # 格式化配置
├── ARCHITECTURE.md              # 架构深度解析
├── ROADMAP.md                   # 开发路线图
├── CONTRIBUTING.md              # 贡献指南
├── README_EN.md                 # 英文版 README
└── LICENSE                      # AGPL-3.0
```

---

## 快速开始

### 环境要求

- Rust 1.92+ (`rustup`)
- Protobuf 编译器 (`protoc`)（可选，如需 buf 工具链）

### 构建

```bash
# 克隆仓库
git clone https://github.com/univona/univona.git
cd univona

# 构建共享库
cargo build

# 运行测试
cargo test --workspace

# 检查代码
cargo clippy --workspace
```

---

## 技术栈

| 技术 | 用途 |
|------|------|
| Rust 1.92 (Edition 2024) | 核心语言 |
| prost 0.13 | Protobuf 编译与运行时 |
| serde + serde_json | JSON 序列化 |
| figment | 配置管理 (TOML + 环境变量) |
| thiserror 2 | 错误类型派生 |
| uuid | UUID v4/v7 生成 |
| chrono | 时间处理 |
| ed25519-dalek | Ed25519 签名 (可选 feature) |
| axum | Axum 错误响应集成 (可选 feature) |
| bs58 + sha2 | Base58 编码 + SHA-256 哈希 |
| mdBook | 项目文档 |

---

## 安全模型

| 威胁 | 缓解措施 |
|------|---------| 
| 服务器被入侵 | 端到端加密 — 服务器永远没有明文消息 |
| 身份盗用 | 私钥存储在设备安全硬件中 |
| 元数据监控（官方） | 目录服务器无权访问通讯数据 |
| 元数据监控（社区） | 社区间完全隔离，元数据不汇聚 |
| 设备丢失 | BIP-39 助记词恢复 |
| 中间人攻击 | 二维码/安全号码验证公钥 |

详细安全架构请参阅 [ARCHITECTURE.md](./ARCHITECTURE.md)。

---

## 开发路线图

详见 [ROADMAP.md](./ROADMAP.md)。

| 阶段 | 重点 | 状态 |
|------|------|------|
| Phase 0 | 项目搭建、CI/CD、协议规范 | ✅ 完成 |
| Phase 1 | 身份系统、端到端加密核心、客户端 UI | ✅ 完成 |
| Phase 2 | P2P 消息传递（模式 C） | 开发中 |
| Phase 3 | 社区服务器完善（模式 B） | ✅ 完成 |
| Phase 4 | 目录服务器 + 实名认证（模式 A） | ✅ 完成 |
| Phase 5 | 全平台发布与打磨 | 计划中 |

---

## 相关仓库

| 仓库 | 说明 | 技术栈 |
|------|------|--------|
| **本仓库** | 共享类型库 + Protobuf 协议 + 文档 | Rust · Protobuf |
| [univona-client](https://github.com/univona/univona-client) | 跨平台客户端（Android/iOS/桌面） | Flutter · Rust FFI |
| [univona-daemon](https://github.com/univona/univona-daemon) | 社区服务端 — 轻量级消息路由核心（参考源，功能已集成到 Admin Server） | Rust · Axum · PostgreSQL |
| [univona-panel](https://github.com/univona/univona-panel) | 旧版管理面板（已废弃，功能已内嵌到 Admin Server） | Rust · React · Ant Design |
| [univona-admin-server](https://github.com/univona/univona-admin-server) | 官方一体化服务端（Panel + Daemon + 目录服务 + KYC + RBAC） | Rust · Axum · React |
| [univona-docker-dev](https://github.com/univona/univona-docker-dev) | 开发环境 Docker 配置 | Docker Compose |

---

## 参与贡献

详见 [CONTRIBUTING.md](./CONTRIBUTING.md)。欢迎协议设计、Rust 开发、Flutter UI、服务端开发、文档编写和安全审计方面的贡献。

## 许可证

[AGPL-3.0-or-later](./LICENSE)

---

<p align="center">
  <strong>你的消息。你的身份。你的选择。</strong>
</p>
