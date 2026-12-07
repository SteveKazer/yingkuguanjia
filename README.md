# 影库管家 (yingkuguanjia)

> AI生成

媒体资产管理桌面应用 — Rust + Tauri 2 + Vue 3 复刻版。

## 技术栈

| 层 | 技术 |
|---|------|
| 后端 | Rust + Tauri 2 |
| 前端 | Vue 3 + Vite + Naive UI |
| 数据库 | SQLite (rusqlite) |
| 构建 | GitHub Actions CI |

## 功能模块

- 视频管理：导入、详情、播放、转码、字幕生成、去重
- 图片管理：导入、浏览、编辑、去重、缩略图
- 音乐管理：导入、播放、元数据
- 文章/漫画/小说：阅读、章节编辑
- 艺术家/画廊管理
- 标签系统：标签 CRUD、关联
- 收藏/历史记录
- 多用户认证（Argon2 + JWT）
- 许可证系统
- 系统托盘
- 自动更新

## 开发

### 前置要求

- Node.js >= 20
- Rust (本地编译需安装，或走 CI)

### 前端开发

```bash
npm install
npm run dev
```

### 完整构建 (Tauri)

```bash
npm install
npm run tauri:build
```

### CI 构建

推送到 GitHub 后，Actions 会自动构建 Windows MSI/NSIS 安装包。

## 项目结构

```
yingkuguanjia/
├── src/                    # Vue 3 前端
│   ├── views/              # 页面组件
│   ├── stores/             # Pinia 状态管理
│   ├── router/             # 路由
│   ├── types/              # TypeScript 类型
│   └── styles/             # 全局样式
├── src-tauri/              # Rust 后端
│   ├── src/
│   │   ├── commands/       # Tauri 命令
│   │   ├── engine/         # 媒体引擎 (视频/图片/音频)
│   │   ├── db.rs           # 数据库
│   │   ├── models.rs       # 数据模型
│   │   ├── scanner.rs      # 文件扫描
│   │   └── utils.rs        # 工具函数
│   ├── Cargo.toml
│   └── tauri.conf.json
├── .github/workflows/      # CI 配置
└── package.json
```

## 许可证

MIT

> AI生成
