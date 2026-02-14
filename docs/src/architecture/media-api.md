# 媒体 API

Univona Daemon 提供完整的媒体文件管理 API，支持图片、视频、音频和文档的上传、下载、缩略图生成和删除。

## 架构概览

```
客户端                          Daemon                           存储
┌─────────┐   multipart/form  ┌──────────────┐               ┌────────┐
│  选择文件 │ ───────────────→ │ MediaValidator│──验证通过───→ │ 文件系统 │
│  (图片/   │                  │  (MIME/大小)  │               │ data/  │
│   文件/   │                  └──────┬───────┘               │ media/ │
│   语音)   │                         │                        │ YYYY/  │
└─────────┘                  ┌────────▼────────┐              │ MM/DD/ │
                             │ ThumbnailGenerator│             └────────┘
     ┌──────────┐            │  (图片→200x200)  │
     │ content_id│◀───JSON───└────────┬────────┘
     └─────┬────┘                     │
           │                  ┌───────▼───────┐
           │                  │  PostgreSQL    │
           │                  │ media_         │
           │                  │ attachments    │
           ▼                  └───────────────┘
  消息内容 = JSON
  {"content_id":"...",
   "file_name":"...",
   "mime_type":"...",
   "file_size":123}
```

## API 端点

### 上传媒体文件

```
POST /api/v1/media/upload
Content-Type: multipart/form-data
Authorization: Bearer <token>
```

**请求字段**:

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `file` | binary | 是 | 文件二进制数据 |
| `file_name` | string | 否 | 文件名（可从 file 字段获取） |
| `mime_type` | string | 否 | MIME 类型（自动检测） |

**响应**:

```json
{
  "success": true,
  "data": {
    "content_id": "01957d3a-...",
    "file_name": "photo.jpg",
    "mime_type": "image/jpeg",
    "file_size": 204800,
    "has_thumbnail": true
  }
}
```

### 下载媒体文件

```
GET /api/v1/media/{content_id}
Authorization: Bearer <token>
```

返回原始文件，Content-Type 和 Content-Disposition 头自动设置。

### 下载缩略图

```
GET /api/v1/media/{content_id}/thumbnail
Authorization: Bearer <token>
```

仅图片类型有缩略图（JPEG 格式，200x200）。非图片返回 404。

### 删除媒体文件

```
DELETE /api/v1/media/{content_id}
Authorization: Bearer <token>
```

仅上传者本人可删除。同时删除文件、缩略图和数据库记录。

## 验证规则

| 规则 | 值 |
|------|-----|
| 最大文件大小 | 50 MB |
| 允许的 MIME 类型 | image/jpeg, image/png, image/gif, image/webp, video/mp4, video/webm, audio/ogg, audio/opus, application/pdf |

## 存储结构

文件按日期分层存储在 `data/media/` 目录下：

```
data/media/
├── 2026/
│   └── 02/
│       └── 16/
│           ├── 01957d3a-xxxx    # 原始文件
│           └── 01957d3a-xxxx_thumb.jpg  # 缩略图
```

## 数据库表

```sql
CREATE TABLE media_attachments (
    id          UUID PRIMARY KEY,
    uploader_id UUID NOT NULL REFERENCES members(id),
    file_name   TEXT NOT NULL,
    mime_type   TEXT NOT NULL,
    file_size   BIGINT NOT NULL,
    storage_path TEXT NOT NULL,
    thumbnail_path TEXT,
    sha256_hash TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## 客户端集成

### 发送流程

1. 用户选择文件（image_picker / file_picker / 录音）
2. 客户端通过 `POST /api/v1/media/upload` 上传文件
3. 获得 `content_id`
4. 将媒体元数据序列化为 JSON 作为消息内容发送
5. 接收方解析 JSON，从 API 下载媒体文件

### 缓存策略

- 下载的媒体文件按 `content_id` 缓存到应用文档目录
- 再次访问同一 `content_id` 直接返回本地路径
- 缓存目录：`<app_documents>/media_cache/<content_id>`

## 安全考虑

- 所有媒体端点需要 Bearer token 认证
- 上传需要 `UploadMedia` RBAC 权限（Member 及以上角色）
- 删除仅限上传者本人
- 文件内容通过 SHA-256 哈希校验完整性
- 当前为明文存储（Mode B）；端到端加密频道的媒体加密在后续版本实现
