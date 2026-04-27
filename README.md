# AI Music Creator

<!--
  Copyright (c) 2026 [yusheng129](https://github.com/yusheng129)
  @yusheng129 All Rights Reserved
-->

一个基于 Rust + Actix-web 的 AI 音乐创作后端服务，支持歌词生成、AI 作曲、音色克隆与翻唱等功能。

## 功能特性

### 1. 歌词生成 (Lyrics Generation)
- 根据主题和风格自动生成完整歌词
- 支持多种音乐风格：流行、Hip-Hop、摇滚、电子、民谣、R&B、爵士
- 支持歌词编辑和改写

### 2. AI 作曲 (Music Composition)
- 基于文本描述生成音乐
- 支持丰富的风格参数配置：
  - 主风格与子风格（Trap、Boom Bap、House、Techno 等）
  - BPM 速度控制
  - 节奏型、鼓组类型
  - 音色特征选择
  - 情绪与能量曲线
  - 参考曲目

### 3. 音色克隆与翻唱 (Voice Clone & Cover)
- 上传音频样本提取音色特征
- 使用音色特征进行翻唱生成
- 支持直接上传音频生成翻唱
- 音色库管理（保存、删除、列表）

### 4. 音频处理 (Audio Processing)
- 音频文件上传与存储
- Hex 编码格式音频处理
- 静态文件服务

## 技术架构

```
┌─────────────────────────────────────────────────────────────┐
│                      Frontend (code.html)                    │
│              AI Music Studio Web Interface                  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                   Actix-web HTTP Server                      │
│                        :8081                                │
└─────────────────────────────────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
┌───────────────┐     ┌───────────────┐     ┌───────────────┐
│    lyrics     │     │    music      │     │     voice     │
│   (歌词模块)   │     │   (作曲模块)   │     │   (音色模块)   │
└───────────────┘     └───────────────┘     └───────────────┘
        │                     │                     │
        └─────────────────────┼─────────────────────┘
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      MiniMax API                             │
│              (歌词生成 / 作曲 / 音色克隆)                      │
└─────────────────────────────────────────────────────────────┘
```

### 模块说明

| 模块 | 路径 | 功能 |
|------|------|------|
| **api** | `src/api/` | API 路由与请求处理 |
| **lyrics** | `src/lyrics/` | 歌词生成与编辑逻辑 |
| **music** | `src/music/` | 音乐作曲引擎 |
| **voice** | `src/voice/` | 音色克隆与翻唱 |
| **audio** | `src/audio/` | 音频处理工具 |
| **editor** | `src/editor/` | 音频编辑功能 |
| **workflow** | `src/workflow/` | 工作流编排 |
| **models** | `src/models/` | 数据模型定义 |

### 技术栈

- **Web 框架**: Actix-web 4
- **异步运行时**: Tokio
- **HTTP 客户端**: Reqwest
- **序列化**: Serde
- **错误处理**: Thiserror
- **日志**: Env_logger
- **配置**: Dotenvy

## API 端点

### 健康检查
```
GET /health
```

### 歌词模块
```
POST /api/lyrics/generate    # 生成歌词
POST /api/lyrics/edit        # 编辑歌词
```

### 作曲模块
```
POST /api/music/compose      # 生成音乐
```

### 音色模块
```
POST /api/voice/upload           # 上传音频
POST /api/voice/preprocess       # 预处理音色
POST /api/voice/preprocess/file  # 预处理本地文件
POST /api/voice/cover            # 生成翻唱
POST /api/voice/cover/direct    # 直接生成翻唱
POST /api/voice/save             # 保存音色
GET  /api/voice/list             # 获取音色列表
DELETE /api/voice/delete/{id}    # 删除音色
```

### 音频模块
```
POST /api/audio/save         # 保存音频
GET  /uploads/{filename}    # 获取上传文件
```

## 快速开始

### 环境要求
- Rust 1.56+
- MiniMax API Key

### 配置

1. 复制环境变量模板：
```bash
cp .env.example .env
```

2. 编辑 `.env` 文件，填入你的 MiniMax API Key：
```
MINIMAX_API_KEY=your_api_key_here
```

### 运行

```bash
# 开发模式
cargo run

# 构建
cargo build --release
```

服务启动后访问 `http://127.0.0.1:8081`

## 项目结构

```
ai-music-creator/
├── src/
│   ├── main.rs              # 入口 & 路由配置
│   ├── api/                 # API 层
│   │   ├── lyrics.rs        # 歌词 API
│   │   ├── music.rs         # 作曲 API
│   │   └── voice.rs        # 音色 API
│   ├── lyrics/              # 歌词模块
│   │   └── generator.rs    # 歌词生成器
│   ├── music/               # 作曲模块
│   │   └── composer.rs    # 音乐作曲引擎
│   ├── voice/               # 音色模块
│   │   ├── clone_voice.rs # 音色克隆
│   │   ├── cover.rs      # 翻唱生成
│   │   └── storage.rs    # 音色存储
│   ├── audio/              # 音频处理
│   ├── editor/             # 音频编辑
│   ├── workflow/           # 工作流
│   └── models/             # 数据模型
├── code.html               # 前端界面
├── Cargo.toml
├── .env.example
└── LICENSE
```

## 许可证

本项目采用 MIT 许可证，详情请参阅 [LICENSE](LICENSE) 文件。

---

**© 2026 [yusheng129](https://github.com/yusheng129) @yusheng129 All Rights Reserved**
