# Application Installer

一个基于 **Tauri v2 + Vue 3 + Element Plus + Rust** 构建的跨平台桌面应用程序。支持多线程分段下载、SQLite 数据库持久化、数据库驱动的多语言国际化(i18n)、深色/浅色主题切换等完整功能。

---

## 功能特性

### 首页（首页）
- **应用列表展示** — 展示所有应用数据项，支持搜索和分类筛选
- **新增/编辑** — 完善的应用元数据管理（名称、版本、URL、描述、分类、平台、文件哈希、静默安装参数、下载类型等）
- **自动解析** — 从下载 URL 中自动解析版本号和下载类型（如 `https://example.com/app-2.19.0.0-64bit.msi` → 版本 `2.19.0.0`，类型 `msi`）
- **图标上传** — 支持 URL 和拖拽上传应用图标
- **批量操作** — 支持批量下载、批量删除和批量设置下载/安装目录
- **下载/安装目录** — 每个应用可单独设置下载目录和安装目录，支持默认目录

### 下载（下载）
- **多线程分段下载** — 支持 HTTP Range 请求的大文件分段下载（默认 3 个线程，可配置 1~16）
- **队列并发控制** — 支持配置最大并发下载数量（1~10）
- **任务控制** — 暂停 / 继续 / 取消 / 重试下载任务
- **实时进度** — 下载进度条、实时速度显示、已下载/总大小
- **断点续传** — 中断后可从断点处继续下载，支持分段续传
- **HTTP 客户端下载引擎** — 使用 Rust 异步 HTTP 客户端 reqwest
- **失败重试** — 下载失败时支持一键重试，显示失败原因

### 安装（安装）
- **待安装列表** — 自动扫描已下载完成的应用，展示所有可安装项
- **已安装标记** — 安装后标记为已安装，不从列表中移除，显示「已安装」徽标
- **单个/批量安装** — 支持勾选批量安装或单个安装
- **安装选项** — 支持创建桌面快捷方式和添加系统环境变量
- **压缩包处理** — 支持解压安装（如 `.zip` 文件），可选添加快捷方式和环境变量
- **删除安装任务** — 支持批量删除安装任务，可选择同时删除已下载的源文件
- **状态区分** — 已安装项目禁用勾选和操作按钮，避免重复安装

### 数据管理（数据管理）
- **数据列表** — 表格视图展示所有应用数据，支持搜索和筛选
- **CRUD 操作** — 完整的新增、编辑、删除功能
- **导入/导出** — 支持 JSON 和 XLSX 格式的数据导入导出
- **模板下载** — 提供 JSON 和 XLSX 模板文件下载
- **选择导出** — 可导出自定义字段的数据
- **分类管理** — 自定义应用分类的增删改管理
- **下载类型管理** — 自定义下载类型（如 exe、msi、zip 等）的增删改管理，含描述信息
- **语言管理** — 可添加、编辑、删除语言的显示文本内容

### 日志（日志）
- **实时日志查看** — 日志列表显示系统运行状态
- **日志级别筛选** — 按级别（INFO / WARN / ERROR / DEBUG）查看日志
- **清空日志** — 支持一键清空所有日志

### 设置（设置）
- **基本设置** — 配置下载目录、安装目录
- **下载设置** — 并发数、线程数、速度限制等参数
- **自动保存** — 修改后立即自动保存，无需手动点击保存按钮
- **语言选择** — 支持多语言切换，切换即时生效
- **语言管理** — 可对现有语言进行编辑或添加新的显示语言
- **主题切换** — 深色 / 浅色 / 跟随系统
- **窗口尺寸** — 可自定义初始窗口宽高（Tauri 桌面模式），下次启动自动应用

### 🎨 界面
- **深色/浅色主题** — 深色/浅色主题切换，现代化 UI 设计
- **Element Plus 组件库** — 统一的桌面级 UI 设计语言
- **自定义标题栏** — 显示当前模块图标和名称，支持窗口控制（最小化 / 最大化 / 关闭）
- **侧边栏图标导航** — 68px 宽度，图标在上、文字在下居中导航
- **浏览器模式** — 支持浏览器模式运行（部分功能降级，使用 localStorage 持久化）

### 🌐 国际化 (i18n)
- **简体中文 (zh-CN)** — 默认语言
- **English (en-US)** — 英语
- **日本語 (ja-JP)** — 日语
- 语言数据存储在数据库 `custom_languages` 表中，支持添加新语言和编辑现有语言
- 启动时自动跟随系统语言（中文系统默认中文，英文系统默认英文）
- 切换语言即时生效，无需刷新

---

## 技术栈

| 层级 | 技术选型 | 说明 |
|------|----------|------|
| 前端框架 | [Vue 3](https://vuejs.org/) | 响应式 UI 框架，组合式 API |
| UI 组件库 | [Element Plus](https://element-plus.org/) | 桌面级 UI 组件库 |
| 状态管理 | [Pinia](https://pinia.vuejs.org/) | Vue 3 状态管理 |
| 路由 | [Vue Router](https://router.vuejs.org/) | SPA 路由管理 |
| 桌面框架 | [Tauri v2](https://v2.tauri.app/) | 轻量级跨平台桌面框架 |
| 后端语言 | [Rust](https://www.rust-lang.org/) | 高性能系统编程语言 |
| HTTP 客户端 | [reqwest](https://docs.rs/reqwest/) | Rust HTTP 客户端（下载引擎） |
| 数据库 | [SQLite](https://www.sqlite.org/) (via [rusqlite](https://github.com/rusqlite/rusqlite)) | 本地轻量级数据库 |
| 构建工具 | [Vite](https://vitejs.dev/) | 前端构建工具 |
| 窗口控制 | [@tauri-apps/api](https://v2.tauri.app/) | Tauri JavaScript API |

### 前端依赖

| 包名 | 用途 |
|------|------|
| `vue` | Vue 3 框架 |
| `vue-router` | Vue 路由 |
| `pinia` | 全局状态管理 |
| `element-plus` | UI 组件库 |
| `@element-plus/icons-vue` | Element Plus 图标库 |
| `@tauri-apps/api` | Tauri JavaScript API |
| `@tauri-apps/plugin-dialog` | Tauri 原生对话框插件 |
| `@tauri-apps/plugin-shell` | Tauri Shell 插件 |
| `xlsx` | XLSX 文件导入/导出 |
| `uuid` | 唯一标识生成 |
| `@vueuse/core` | Vue 实用工具库 |

### Rust 依赖

| 包名 | 用途 |
|------|------|
| `tauri` | Tauri 桌面框架 |
| `reqwest` | HTTP 客户端（支持 Range 分段下载） |
| `tokio` | 异步运行时 |
| `rusqlite` | SQLite 数据库操作 |
| `serde` / `serde_json` | 序列化/反序列化 |
| `uuid` | 唯一标识生成 |
| `chrono` | 日期时间处理 |
| `futures-util` | 异步流处理 |
| `log` / `env_logger` | 日志记录 |
| `zip` | ZIP 压缩包解压（安装模块） |

---

## 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/tools/install) (用于 Tauri 后端构建)
- Windows：需要 [Microsoft Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 或 Visual Studio 的 C++ 工作负载

### 安装依赖

```bash
cd Application-Installer
npm install
```

### 启动开发服务器

```bash
# 启动前端开发服务器（浏览器模式，部分功能受限）
npm run dev
# 访问 http://localhost:1420/

# 启动 Tauri 桌面应用（需要 Rust 环境）
npm run tauri dev
```

### 构建

```bash
# 构建前端
npm run build

# 构建 Tauri 桌面应用（安装包）
npm run tauri build
# 构建产物位于 src-tauri/target/release/bundle/
```

---

## 项目结构

```
project-root/
├── src-tauri/                          # Tauri 后端（Rust）
│   ├── src/
│   │   ├── main.rs                    # 主入口
│   │   ├── lib.rs                     # 库入口，注册 IPC 命令
│   │   ├── commands/                  # Tauri IPC 命令
│   │   │   ├── mod.rs                 # 命令模块导出
│   │   │   ├── app.rs                 # 应用 CRUD IPC 命令
│   │   │   ├── category.rs            # 分类管理 IPC 命令
│   │   │   ├── download.rs            # 下载任务 IPC 命令
│   │   │   ├── download_type.rs       # 下载类型管理 IPC 命令
│   │   │   ├── install.rs             # 安装 IPC 命令
│   │   │   ├── custom_language.rs     # 自定义语言 IPC 命令
│   │   │   ├── settings.rs            # 设置读写命令
│   │   │   ├── fs.rs                  # 文件读写命令
│   │   │   └── log.rs                 # 日志查询命令
│   │   ├── db/                        # SQLite 数据库操作
│   │   │   ├── mod.rs                 # 数据库初始化与 CRUD
│   │   │   └── models.rs              # 数据模型定义
│   │   ├── download/                  # 多线程下载模块
│   │   │   └── mod.rs                 # DownloadManager 实现
│   │   └── logger/                    # 日志模块
│   │       └── mod.rs                 # 日志初始化与写入
│   ├── icons/                         # 应用图标资源
│   ├── capabilities/
│   │   └── default.json               # Tauri v2 权限配置
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── src/                                # Vue 3 前端
│   ├── App.vue                        # 根组件（布局框架）
│   ├── main.js                        # 入口文件
│   ├── components/                    # 全局组件
│   │   ├── Sidebar.vue                # 侧边栏导航（68px）
│   │   ├── TitleBar.vue               # 自定义标题栏
│   │   ├── AppCard.vue                # 首页应用卡片组件
│   │   ├── AppEditDialog.vue          # 应用编辑弹窗（可复用组件）
│   │   ├── IconUploader.vue           # 图标上传组件
│   │   ├── BatchDirSettingsDialog.vue # 批量目录设置弹窗
│   │   ├── ConfigManageDialog.vue     # 配置管理弹窗（分类+下载类型）
│   │   ├── LanguageManageDialog.vue   # 语言管理弹窗
│   │   └── LanguageEditDialog.vue     # 语言编辑弹窗
│   ├── views/                         # 页面视图
│   │   ├── HomeView.vue               # 首页
│   │   ├── DownloadView.vue           # 下载页面
│   │   ├── InstallView.vue            # 安装页面
│   │   ├── DataManageView.vue         # 数据管理页面
│   │   ├── LogView.vue                # 日志页面
│   │   └── SettingsView.vue           # 设置页面
│   ├── router/
│   │   └── index.js                   # 路由配置
│   ├── stores/                        # Pinia 状态管理
│   │   ├── app.js                     # 应用数据状态
│   │   ├── download.js                # 下载状态
│   │   ├── category.js                # 分类状态
│   │   ├── downloadType.js            # 下载类型状态
│   │   ├── theme.js                   # 主题/语言状态（含所有语言数据）
│   │   └── toast.js                   # Toast 通知状态
│   ├── utils/
│   │   └── format.js                  # 工具函数（formatSize 等）
│   └── router/
│       └── index.js                   # 路由配置
├── dist/                               # 前端构建产物
├── package.json
├── vite.config.js
├── vitest.config.js                    # 测试配置
└── index.html
```

---

## 页面与路由

| 路由 | 页面 | 说明 |
|------|------|------|
| `/` | 首页 | 应用列表展示、搜索、分类筛选、批量操作、目录设置 |
| `/downloads` | 下载 | 下载任务管理、进度跟踪、暂停/继续/取消/重试 |
| `/install` | 安装 | 已下载应用的安装管理，支持批量/单个安装 |
| `/data-manage` | 数据管理 | 应用 CRUD、数据导入/导出（JSON/XLSX）、模板下载、分类/类型管理 |
| `/logs` | 日志 | 系统日志查看，按级别筛选，清空 |
| `/settings` | 设置 | 全局配置管理（目录、下载、语言、主题、窗口尺寸） |

### 标题栏导航

标题栏居中显示当前模块图标和模块名称，右侧提供窗口控制按钮（最小化/最大化/关闭），仅桌面模式可用。

---

## 下载架构

### 下载策略

下载模块采用 **reqwest** 异步 HTTP 客户端作为下载引擎，支持多线程分段下载和断点续传。

```
检测文件大小 + Range 支持
     │
     ├─ 大于 1MB 且支持 Range ──→ 分段下载（reqwest 多线程异步）
     │                            ├─ 每个线程下载一个分片
     │                            ├─ 支持断点续传（检查 .part 文件）
     │                            ├─ 实时汇总进度并发送事件
     │                            └─ 完成后合并分片
     │
     └─ 小于 1MB 或不支持 Range ──→ 单线程流式下载（reqwest）
                                     ├─ 定期发送进度事件
                                     ├─ 支持断点续传
                                     └─ 下载完成
```

### 多线程分段下载

- **统一引擎** — 使用 `reqwest` 异步 HTTP 客户端，`futures-util::StreamExt` 流式处理
- **HTTP Range 分片** — 根据文件大小和线程数计算分片边界，每个线程发送 `Range: bytes=start-end` 请求
- **断点续传** — 恢复下载时检测已存在的 `.part` 文件，从已有大小处继续下载
- **进度事件** — 定期通过 Tauri 事件系统（`download-progress`）推送分段汇总进度到前端
- **队列管理** — 支持配置最大并发下载数量，任务排队等待

### 下载线程数

- 默认线程数从设置中读取（`download_threads`，范围 1~16）
- 分段下载仅对 **大于 1MB** 且 **服务器支持 Range 请求** 的文件生效
- 每个线程通过 HTTP `Range` 头请求文件的不同字节区间
- 最终下载完成后合并所有 `.part` 分片文件

---

## 数据库设计

### 核心表结构

#### apps 表 — 应用数据
```sql
CREATE TABLE IF NOT EXISTS apps (
    id            TEXT    PRIMARY KEY,
    name          TEXT    NOT NULL,
    version       TEXT    NOT NULL,
    download_url  TEXT    NOT NULL,
    description   TEXT,
    icon_url      TEXT,
    file_size     INTEGER,
    category      TEXT    DEFAULT 'other',
    author        TEXT,
    homepage_url  TEXT,
    file_hash     TEXT,
    silent_args   TEXT,
    platform      TEXT    DEFAULT 'windows',
    download_type TEXT,
    download_dir  TEXT,
    install_dir   TEXT,
    created_at    DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at    DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### download_tasks 表 — 下载任务
```sql
CREATE TABLE IF NOT EXISTS download_tasks (
    id              TEXT    PRIMARY KEY,
    app_id          TEXT    NOT NULL,
    url             TEXT    NOT NULL,
    file_name       TEXT    NOT NULL,
    file_size       INTEGER DEFAULT 0,
    downloaded_size INTEGER DEFAULT 0,
    status          TEXT    DEFAULT 'pending',
    error_message   TEXT,
    created_at      DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at      DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (app_id) REFERENCES apps(id)
);
```

**状态枚举**: `pending` → `downloading` → `paused` / `completed` / `failed` / `cancelled`

#### installations 表 — 安装记录
```sql
CREATE TABLE IF NOT EXISTS installations (
    id            TEXT    PRIMARY KEY,
    task_id       TEXT    NOT NULL,
    app_id        TEXT    NOT NULL,
    app_name      TEXT    NOT NULL,
    file_name     TEXT    NOT NULL,
    status        TEXT    DEFAULT 'pending',
    error_message TEXT,
    installed_at  DATETIME,
    created_at    DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at    DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (task_id) REFERENCES download_tasks(id),
    FOREIGN KEY (app_id) REFERENCES apps(id)
);
```

#### settings 表 — 应用设置
```sql
CREATE TABLE IF NOT EXISTS settings (
    key        TEXT    PRIMARY KEY,
    value      TEXT    NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### logs 表 — 日志记录
```sql
CREATE TABLE IF NOT EXISTS logs (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    level      TEXT    NOT NULL,
    message    TEXT    NOT NULL,
    module     TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### categories 表 — 分类
```sql
CREATE TABLE IF NOT EXISTS categories (
    id          TEXT    PRIMARY KEY,
    name        TEXT    NOT NULL,
    description TEXT,
    created_at  DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at  DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### download_types 表 — 下载类型
```sql
CREATE TABLE IF NOT EXISTS download_types (
    name        TEXT    PRIMARY KEY,
    description TEXT
);
```

#### custom_languages 表 — 自定义语言
```sql
CREATE TABLE IF NOT EXISTS custom_languages (
    code       TEXT    PRIMARY KEY,
    name       TEXT    NOT NULL,
    data       TEXT    NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

---

## 性能优化

### 前端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| 路由懒加载 | 使用动态 `import()` 按需加载页面组件 | 减少首屏加载时间 |
| 搜索防抖 | 搜索输入 300ms 防抖，避免频繁计算 | 减少不必要的计算 |
| `v-memo` 指令 | 列表组件使用 `v-memo` 避免不必要的重渲染 | 减少 DOM 更新 |
| 进度节流 | 进度更新限制为 250ms 一次 | 避免频繁 DOM 操作 |
| 共享工具函数 | 提取格式化函数到 `utils/format.js` | 减少代码重复 |

### 后端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| SQLite WAL 模式 | 启用 WAL + NORMAL 同步 + 缓存 | 提升并发读写性能 |
| 数据库索引 | 为常用查询字段创建索引 | 加速查询 |
| HTTP 客户端复用 | DownloadManager 共享 `reqwest::Client` | 减少连接开销 |
| 降低 DB 写入频率 | 进度更新节流 | 减少 I/O 压力 |
| 异步日志写入 | 使用 `tokio::spawn` 非阻塞写入 | 避免阻塞主线程 |
| 分段下载 | 利用 HTTP Range 多线程并行下载 | 显著提升大文件下载速度 |

---

## 开发计划（标准模板）

> 以下为通用的桌面应用开发计划标准模板，适用于 Tauri + Rust + Vue 项目。
> 各阶段中的模块名为占位名称（模块1、模块2...），实际项目中应替换为具体模块名。

### 阶段一：项目初始化
- [ ] 创建项目文档（ProjectDocument.md + README.md）
- [ ] 初始化 Tauri + Vue 项目
- [ ] 配置开发环境（npm install + cargo build）
- [ ] 生成应用图标

### 阶段二：核心功能开发
- [ ] 实现数据库模块（SQLite + WAL 模式 + 索引）
- [ ] 实现模块1（核心 CRUD + 业务逻辑）
- [ ] 实现模块2（多线程队列 + 分段下载 + 断点续传）
- [ ] 实现模块3（批量/单个操作 + 状态标记）
- [ ] 实现模块4（数据管理 - CRUD + 表格 + 导入导出）
- [ ] 实现模块5（日志模块 - 后端日志写入 + 前端日志页面）
- [ ] 实现模块6（设置模块 - Key-Value 持久化 + 多语言 + 主题）

### 阶段三：前端开发
- [ ] 创建基础布局（侧边栏 + 标题栏 + 内容区域）
- [ ] 实现模块1页面（数据列表 + 搜索筛选 + 快速操作）
- [ ] 实现模块2页面（进度跟踪 + 任务控制 + 重试 + 实时事件推送）
- [ ] 实现模块3页面（勾选批量操作 + 状态跟踪）
- [ ] 实现模块4页面（数据管理 - CRUD + 表格 + 导入导出）
- [ ] 实现模块5页面（日志查看 + 筛选 + 清空）
- [ ] 实现模块6页面（配置项 + 自动保存）

### 阶段四：完善和优化
- [ ] 错误处理和异常捕获
- [ ] Toast 通知系统
- [ ] 数据导入导出（JSON/XLSX）
- [ ] 多语言国际化（zh-CN / en-US / ja-JP）
- [ ] 深色/浅色主题切换
- [ ] 文件哈希校验
- [ ] 分类管理
- [ ] 图标拖拽上传
- [ ] 性能优化
- [ ] 测试和调试

### 阶段五：模板化和可复用性
- [ ] 创建可复用的模块组件
- [ ] 标准化 IPC 命令模式
- [ ] 统一错误处理机制
- [ ] 文档和完善 README

---

## 常见问题

### 1. `npm run dev` 页面显示空白

确保已运行 `npm install` 安装所有依赖。如果 PowerShell 报告执行策略错误，请使用 **CMD（命令提示符）** 运行命令，或在 PowerShell 中先执行：

```powershell
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

### 2. `npm install` 报错 "禁止运行脚本"

这是 PowerShell 执行策略限制。解决方案：

- **方案一**：使用 CMD 运行 `npm install`
- **方案二**：在 PowerShell 中执行 `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned -Force`，然后重试

### 3. 如何构建桌面应用？

需要安装 Rust 环境。然后运行：

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/` 目录。

### 4. 浏览器模式与桌面模式有什么区别？

浏览器模式运行于 `http://localhost:1420/`，部分功能受限：
- ✅ 数据列表浏览、搜索、筛选
- ✅ 数据管理（CRUD）
- ✅ 分类管理和下载类型管理
- ✅ 设置管理（保存到 localStorage）
- ❌ 窗口控制（最小化/最大化/关闭）
- ❌ 窗口尺寸设置（仅桌面模式显示）
- ❌ 下载功能（需 Tauri 运行时 + Rust 后端）
- ❌ 安装功能（需操作系统原生支持）

### 5. 下载线程数设置多少合适？

- **1 个线程**：等同于单线程下载，兼容性最好
- **3~5 个线程**：推荐设置，兼顾速度与稳定性
- **8~16 个线程**：适合大文件下载，但可能被服务器限流
- 请根据网络条件和目标服务器支持情况调整

---

## License

[MIT](LICENSE)
