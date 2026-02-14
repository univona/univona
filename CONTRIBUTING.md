# 参与贡献

感谢你对 Univona 贡献的兴趣！本文档提供贡献指南。

---

## 行为准则

- 尊重他人，建设性交流
- 关注技术价值
- 禁止骚扰、歧视或人身攻击

## 如何贡献

### 报告 Bug

1. 搜索已有 issue 避免重复
2. 使用 `bug` 标签创建新 issue
3. 包含：平台、版本、复现步骤、预期与实际行为

### 建议功能

1. 使用 `feature-request` 标签创建 issue
2. 描述使用场景，而不仅是解决方案

### 提交代码

1. Fork 仓库
2. 创建功能分支：`git checkout -b feature/my-feature`
3. 编写代码和测试
4. 确保 CI 通过：`cargo test && cd client/flutter && flutter test`
5. 提交 PR 并附清晰描述

### 代码风格

**Rust:**
- 遵循 `rustfmt` 默认配置
- 运行 `cargo clippy` 无警告
- 为公开 API 编写文档注释

**Dart (Flutter):**
- 遵循 `dart format` 默认配置
- 运行 `dart analyze` 无问题

**提交规范:**
- 使用 conventional commits：`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`
- 保持提交原子化和聚焦

### 安全漏洞

**不要通过公开的 GitHub issue 报告安全漏洞。**

请发邮件至：security@univona.org（待设立）

## 开发环境搭建

```bash
# 前置条件
# - Rust 1.75+ (rustup.rs)
# - Flutter 3.19+ (flutter.dev)
# - PostgreSQL 15+ (服务端开发)
# - Protobuf 编译器 (protoc)

# 克隆仓库
git clone https://github.com/user/univona.git
cd univona

# 构建 Rust 核心
cargo build

# 运行 Rust 测试
cargo test

# 构建 Flutter 应用
cd client/flutter
flutter pub get
flutter run

# 运行 Flutter 测试
flutter test
```

## 许可证

参与贡献即表示你同意你的贡献将在 AGPLv3 下授权。
