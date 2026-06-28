# Application Installer 项目文档

## 1. 项目概述

**项目名称**：Application Installer  
**目标**：一个用来快速下载指定应用程序的工具  
**核心功能**：支持多线程队列下载应用程序，提供友好的用户界面进行管理

## 2. 技术架构

### 2.1 技术栈

| 层级 | 技术选型 | 说明 |
|------|----------|------|
| 前端框架 | Vue 3 | 响应式UI框架 |
| UI组件库 | Element Plus | 界面样式和组件 |
| 桌面框架 | Tauri | 轻量级跨平台桌面应用框架 |
| 后端语言 | Rust | 高性能系统编程语言 |
| 数据库 | SQLite | 本地轻量级数据库 |
| 构建工具 | Vite | 前端构建工具 |

### 2.2 架构图

```
┌─────────────────────────────────────────────────────────┐
│                      用户界面层                          │
│              Vue 3 + Element Plus                      │
├─────────────────────────────────────────────────────────┤
│                    Tauri Bridge                          │
├─────────────────────────────────────────────────────────┤
│                      后端逻辑层                          │
│                    Rust (Tauri)                          │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐   │
│  │ 下载模块 │  │ 设置模块 │  │ 日志模块 │  │ 配置模块 │   │
│  └─────────┘  └─────────┘  └─────────┘  └─────────┘   │
├─────────────────────────────────────────────────────────┤
│                      数据存储层                          │
│                       SQLite                            │
└─────────────────────────────────────────────────────────┘
```

## 3. 模块设计

### 3.1 下载模块 (Download Module)

**功能描述**：管理应用程序的下载任务，支持多线程并发下载。

**核心功能**：
- 多线程队列下载
- 下载任务管理（添加、暂停、继续、删除）
- 下载进度实时显示
- 断点续传支持
- 下载速度限制（可选）

**数据结构**：
```rust
pub struct DownloadTask {
    pub id: String,
    pub app_id: String,
    pub url: String,
    pub file_name: String,
    pub file_size: u64,
    pub downloaded_size: u64,
    pub status: DownloadStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum DownloadStatus {
    Pending,
    Downloading,
    Paused,
    Completed,
    Failed,
}
```

### 3.2 设置模块 (Settings Module)

**功能描述**：管理应用程序的全局配置。

**配置项**：
- 下载目录路径
- 最大并发下载数
- 下载速度限制
- 自动检查更新
- 语言设置
- 主题设置

**数据结构**：
```rust
pub struct AppSettings {
    pub download_dir: String,
    pub max_concurrent_downloads: u32,
    pub download_speed_limit: u64,
    pub auto_check_updates: bool,
    pub language: String,
    pub theme: String,
}
```

### 3.3 日志模块 (Logging Module)

**功能描述**：记录应用程序运行日志和下载日志。

**日志级别**：
- INFO：一般信息
- WARN：警告信息
- ERROR：错误信息
- DEBUG：调试信息

**日志内容**：
- 下载开始/完成/失败
- 应用程序启动/关闭
- 错误和异常信息

### 3.4 应用数据配置模块 (App Config Module)

**功能描述**：管理可下载应用程序的元数据。

**数据结构**：
```rust
pub struct AppConfig {
    pub id: String,
    pub name: String,
    pub version: String,
    pub download_url: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub file_size: Option<u64>,
    pub category: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

## 4. 数据库设计

### 4.1 表结构

#### apps 表 - 应用程序配置
```sql
CREATE TABLE apps (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    download_url TEXT NOT NULL,
    description TEXT,
    icon_url TEXT,
    file_size INTEGER,
    category TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### download_tasks 表 - 下载任务
```sql
CREATE TABLE download_tasks (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    url TEXT NOT NULL,
    file_name TEXT NOT NULL,
    file_size INTEGER,
    downloaded_size INTEGER DEFAULT 0,
    status TEXT DEFAULT 'pending',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (app_id) REFERENCES apps(id)
);
```

#### settings 表 - 应用设置
```sql
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### logs 表 - 日志记录
```sql
CREATE TABLE logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    level TEXT NOT NULL,
    message TEXT NOT NULL,
    module TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

## 5. 用户界面设计

### 5.1 页面结构

1. **主页面** - 应用列表和快速操作
2. **下载管理页面** - 下载任务列表和状态
3. **应用详情页面** - 应用详细信息和下载
4. **设置页面** - 全局配置管理
5. **日志页面** - 查看应用日志

### 5.2 布局设计

```
┌─────────────────────────────────────────────────────────┐
│  标题栏                                    最小化 最大化 关闭 │
├─────────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌─────────────────────────────────────┐  │
│  │          │  │                                     │  │
│  │  侧边栏   │  │           主内容区域                 │  │
│  │          │  │                                     │  │
│  │ - 首页   │  │                                     │  │
│  │ - 下载   │  │                                     │  │
│  │ - 数据   │  │                                     │  │
│  │ - 日志   │  │                                     │  │
│  │ - 设置   │  │                                     │  │
│  │          │  │                                     │  │
│  └──────────┘  └─────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## 6. 项目结构

```
Application-Installer/
├── src-tauri/                 # Tauri 后端代码
│   ├── src/
│   │   ├── main.rs           # 主入口
│   │   ├── lib.rs            # 库入口
│   │   ├── commands/         # Tauri 命令
│   │   ├── db/               # 数据库操作
│   │   ├── download/         # 下载模块
│   │   ├── config/           # 配置模块
│   │   └── logger/           # 日志模块
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                       # Vue 前端代码
│   ├── App.vue
│   ├── main.js
│   ├── components/           # Vue 组件
│   ├── views/                # 页面视图
│   ├── router/               # 路由配置
│   ├── stores/               # Pinia 状态管理
│   └── assets/               # 静态资源
├── package.json
├── vite.config.js
└── index.html
```

## 7. 开发计划

### 阶段一：项目初始化 ✅
- [x] 创建项目文档
- [x] 初始化 Tauri + Vue 项目
- [x] 配置开发环境

### 阶段二：核心功能开发 ✅
- [x] 实现数据库模块 (SQLite)
- [x] 实现应用配置模块
- [x] 实现下载模块（多线程队列）
- [x] 实现日志模块

### 阶段三：前端开发 ✅
- [x] 创建基础布局（侧边栏 + 标题栏）
- [x] 实现应用列表页面
- [x] 实现下载管理页面
- [x] 实现设置页面
- [x] 实现日志查看页面

### 阶段四：完善和优化 ✅
- [x] 错误处理和异常捕获
- [x] Toast 通知系统
- [x] 性能优化
- [x] 测试和调试

## 8. 性能优化

### 8.1 前端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| 路由懒加载 | 使用 `defineAsyncComponent` 按需加载页面组件 | 减少首屏加载时间 |
| 搜索防抖 | 搜索输入 300ms 防抖，避免频繁计算 | 减少不必要的计算 |
| `v-memo` 指令 | AppCard 和 DownloadItem 使用 `v-memo` 避免不必要的重渲染 | 减少 DOM 更新 |
| 下载进度节流 | 每个任务的进度更新限制为 250ms 一次 | 避免频繁 DOM 操作 |
| 共享工具函数 | 提取 `formatSize`/`formatSpeed` 到 `utils/format.js` | 减少代码重复 |
| Vite 代码分割 | 手动分块：vendor (Vue/Pinia/Router) 和 bootstrap | 优化缓存策略 |

### 8.2 后端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| SQLite WAL 模式 | 启用 WAL + NORMAL 同步 + 8MB 缓存 | 提升并发读写性能 |
| 数据库索引 | 为 status、app_id、created_at、level、category 创建索引 | 加速查询 |
| HTTP 客户端复用 | DownloadManager 共享 reqwest::Client | 减少连接开销 |
| 直接查询更新 | 新增 `update_download_task_status`/`update_download_task_progress` | 避免全表扫描 |
| 降低 DB 写入频率 | 进度更新从 0.5s 降为 2.0s | 减少 I/O 压力 |
| 异步日志写入 | `log_to_db` 使用 `tokio::spawn` 非阻塞写入 | 避免阻塞主线程 |