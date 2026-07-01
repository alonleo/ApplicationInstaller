# Application Installer

一个基于 **Tauri v2 + Vue 3 + Element Plus + Rust** 构建的跨平台桌面应用程序，支持 **Spring Boot 后端服务**。支持多线程分段下载、SQLite 本地数据库 + PostgreSQL 服务端数据库双存储、数据库驱动的多语言国际化(i18n)、深色/浅色主题切换等完整功能。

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
- **服务端设置** — 配置服务端地址、启用/禁用服务端存储、测试连接、手动同步

### 界面
- **深色/浅色主题** — 深色/浅色主题切换，现代化 UI 设计
- **Element Plus 组件库** — 统一的桌面级 UI 设计语言
- **自定义标题栏** — 显示当前模块图标和名称，支持窗口控制（最小化 / 最大化 / 关闭）
- **圆角窗口** — 应用窗口采用圆角设计，视觉更柔和
- **侧边栏图标导航** — 68px 宽度，图标在上、文字在下居中导航
- **浏览器模式** — 支持浏览器模式运行（部分功能降级，使用 localStorage 持久化）

### 国际化 (i18n)
- **简体中文 (zh-CN)** — 默认语言
- **English (en-US)** — 英语
- **日本語 (ja-JP)** — 日语
- 语言数据存储在数据库 `custom_languages` 表中，支持添加新语言和编辑现有语言
- 启动时自动跟随系统语言（中文系统默认中文，英文系统默认英文）
- 切换语言即时生效，无需刷新

### 退出确认
- **智能检测** — 退出时自动检测是否有活跃下载任务
- **用户选择** — 可选择暂停所有下载或清除所有下载后退出
- **可配置** — 可在设置中关闭退出确认提示

---

## 技术栈

### 桌面端

| 层级 | 技术选型 | 说明 |
|------|----------|------|
| 前端框架 | [Vue 3](https://vuejs.org/) | 响应式 UI 框架，组合式 API |
| UI 组件库 | [Element Plus](https://element-plus.org/) | 桌面级 UI 组件库 |
| 状态管理 | [Pinia](https://pinia.vuejs.org/) | Vue 3 状态管理 |
| 路由 | [Vue Router](https://router.vuejs.org/) | SPA 路由管理 |
| 桌面框架 | [Tauri v2](https://v2.tauri.app/) | 轻量级跨平台桌面框架 |
| 后端语言 | [Rust](https://www.rust-lang.org/) | 高性能系统编程语言 |
| HTTP 客户端 | [reqwest](https://docs.rs/reqwest/) | Rust HTTP 客户端（下载引擎） |
| 本地数据库 | [SQLite](https://www.sqlite.org/) (via [rusqlite](https://github.com/rusqlite/rusqlite)) | 本地轻量级数据库 |
| 构建工具 | [Vite](https://vitejs.dev/) | 前端构建工具 |

### 服务端

| 层级 | 技术选型 | 说明 |
|------|----------|------|
| 框架 | [Spring Boot 3.2](https://spring.io/projects/spring-boot) | Java Web 框架 |
| Web 层 | [Spring MVC](https://docs.spring.io/spring-framework/reference/web/webmvc.html) | REST API |
| ORM | [MyBatis Plus 3.5](https://baomidou.com/) | MyBatis 增强工具 |
| 数据库 | [PostgreSQL](https://www.postgresql.org/) | 关系型数据库 |
| 构建工具 | [Maven](https://maven.apache.org/) | Java 项目管理 |

---

## 存储架构

### 双存储策略

```
┌─────────────────────────────────────────────────────────────┐
│                    数据存储策略                               │
├─────────────────────────────────────────────────────────────┤
│  临时数据（下载任务、安装记录）→ 始终使用本地 SQLite            │
│  持久化数据（应用、分类、设置）→ 联网时同步到服务端 PostgreSQL  │
└─────────────────────────────────────────────────────────────┘
```

### 网络检测与自动同步

| 场景 | 行为 |
|------|------|
| 启动时联网 | 自动同步数据到服务端，使用 PostgreSQL |
| 启动时离线 | 使用本地 SQLite |
| 运行中恢复联网 | 自动触发同步，切换到服务端存储 |
| 运行中断网 | 自动降级到本地 SQLite |

### 数据流

```
在线模式: 前端 → dataService → API 调用 → 服务端 PostgreSQL
                                         ↓
                                    同步到本地 SQLite

离线模式: 前端 → dataService → Tauri 命令 → 本地 SQLite
```

---

## 快速开始

### 环境要求

**桌面端：**
- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/tools/install) (用于 Tauri 后端构建)
- Windows：需要 [Microsoft Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 或 Visual Studio 的 C++ 工作负载

**服务端：**
- [Java 17+](https://adoptium.net/)
- [PostgreSQL 12+](https://www.postgresql.org/download/)
- [Maven 3.6+](https://maven.apache.org/download.cgi)

### 1. 启动服务端

```bash
# 创建数据库
psql -U postgres -c "CREATE DATABASE appinstaller;"

# 初始化数据库表结构
psql -U postgres -d appinstaller -f server/src/main/resources/schema.sql

# 进入服务端目录
cd server

# 修改数据库连接配置（可选）
# 编辑 src/main/resources/application.yml

# 启动服务端
mvn spring-boot:run
```

服务端默认运行在 `http://localhost:8080/api`

### 2. 启动桌面端

```bash
# 安装依赖
npm install

# 启动开发服务器（浏览器模式，部分功能受限）
npm run dev
# 访问 http://localhost:1420/

# 启动 Tauri 桌面应用（需要 Rust 环境）
npm run tauri dev
```

### 3. 配置连接

1. 打开桌面应用
2. 进入「设置」页面
3. 在「服务端设置」中确认服务端地址（默认 `http://localhost:8080/api`）
4. 点击「测试连接」验证服务端是否可用
5. 开启「使用服务端存储」后，数据将自动同步到服务端

### 构建

```bash
# 构建前端
npm run build

# 构建 Tauri 桌面应用（安装包）
npm run tauri build
# 构建产物位于 src-tauri/target/release/bundle/

# 构建服务端 JAR
cd server
mvn clean package
# 构建产物位于 server/target/
```

---

## 项目结构

```
Application-Installer/
├── src-tauri/                          # Tauri 后端（Rust）
│   ├── src/
│   │   ├── main.rs                    # 主入口
│   │   ├── lib.rs                     # 库入口，注册 IPC 命令
│   │   ├── commands/                  # Tauri IPC 命令
│   │   │   ├── app.rs                 # 应用 CRUD
│   │   │   ├── category.rs            # 分类管理
│   │   │   ├── download.rs            # 下载任务
│   │   │   ├── download_type.rs       # 下载类型管理
│   │   │   ├── custom_language.rs     # 自定义语言
│   │   │   ├── settings.rs            # 设置读写
│   │   │   ├── fs.rs                  # 文件读写
│   │   │   └── log.rs                 # 日志查询
│   │   ├── db/                        # SQLite 数据库
│   │   │   ├── mod.rs                 # 数据库初始化与 CRUD
│   │   │   └── models.rs              # 数据模型
│   │   ├── config/                    # 配置管理
│   │   │   └── mod.rs                 # AppSettings 定义
│   │   ├── download/                  # 多线程下载
│   │   │   └── mod.rs                 # DownloadManager
│   │   └── logger/                    # 日志模块
│   ├── capabilities/
│   │   └── default.json               # Tauri v2 权限配置
│   ├── tauri.conf.json                # Tauri 配置
│   └── Cargo.toml
├── server/                             # Spring Boot 服务端
│   ├── src/main/
│   │   ├── java/com/appinstaller/
│   │   │   ├── Application.java       # 启动类
│   │   │   ├── config/                # 配置类
│   │   │   │   ├── CorsConfig.java    # 跨域配置
│   │   │   │   ├── MybatisPlusConfig.java  # MyBatis Plus 配置
│   │   │   │   └── GlobalExceptionHandler.java  # 全局异常处理
│   │   │   ├── entity/                # 实体类
│   │   │   │   ├── App.java
│   │   │   │   ├── Category.java
│   │   │   │   ├── DownloadTask.java
│   │   │   │   ├── Setting.java
│   │   │   │   ├── Log.java
│   │   │   │   ├── Installation.java
│   │   │   │   ├── DownloadType.java
│   │   │   │   └── CustomLanguage.java
│   │   │   ├── mapper/                # MyBatis Plus Mapper
│   │   │   ├── service/               # 业务逻辑层
│   │   │   └── controller/            # REST API 控制器
│   │   └── resources/
│   │       ├── application.yml        # 配置文件
│   │       └── schema.sql             # 数据库初始化脚本
│   └── pom.xml
├── src/                                # Vue 3 前端
│   ├── App.vue                        # 根组件
│   ├── main.ts                        # 入口文件
│   ├── components/                    # 全局组件
│   │   ├── Sidebar.vue                # 侧边栏导航
│   │   ├── TitleBar.vue               # 自定义标题栏（含退出确认）
│   │   ├── AppCard.vue                # 应用卡片
│   │   ├── AppEditDialog.vue          # 应用编辑弹窗
│   │   └── ...
│   ├── views/                         # 页面视图
│   │   ├── HomeView.vue               # 首页
│   │   ├── OperationView.vue          # 下载/安装页面
│   │   ├── DataManageView.vue         # 数据管理
│   │   ├── LogView.vue                # 日志
│   │   └── SettingsView.vue           # 设置（含服务端配置）
│   ├── stores/                        # Pinia 状态管理
│   │   ├── app.ts                     # 应用数据
│   │   ├── download.ts                # 下载状态
│   │   ├── category.ts                # 分类
│   │   ├── theme.ts                   # 主题/语言/设置
│   │   └── toast.ts                   # Toast 通知
│   ├── utils/
│   │   ├── api.ts                     # HTTP API 客户端
│   │   ├── dataService.ts             # 数据服务层（存储策略）
│   │   └── format.ts                  # 工具函数
│   └── router/
│       └── index.ts                   # 路由配置
├── package.json
└── vite.config.ts
```

---

## API 接口

### 服务端 REST API

| 模块 | 路径 | 方法 | 说明 |
|------|------|------|------|
| 应用 | `/api/apps` | GET | 获取所有应用 |
| 应用 | `/api/apps/{id}` | GET | 获取单个应用 |
| 应用 | `/api/apps` | POST | 添加应用 |
| 应用 | `/api/apps` | PUT | 更新应用 |
| 应用 | `/api/apps/{id}` | DELETE | 删除应用 |
| 应用 | `/api/apps/export` | POST | 导出应用 |
| 应用 | `/api/apps/import` | POST | 导入应用 |
| 分类 | `/api/categories` | GET | 获取所有分类 |
| 分类 | `/api/categories` | POST | 添加分类 |
| 分类 | `/api/categories` | PUT | 更新分类 |
| 分类 | `/api/categories/{id}` | DELETE | 删除分类 |
| 下载 | `/api/downloads/tasks` | GET | 获取下载任务 |
| 下载 | `/api/downloads/start` | POST | 开始下载 |
| 下载 | `/api/downloads/{taskId}/pause` | POST | 暂停下载 |
| 下载 | `/api/downloads/{taskId}/resume` | POST | 继续下载 |
| 下载 | `/api/downloads/{taskId}/cancel` | POST | 取消下载 |
| 下载 | `/api/downloads/pause-all` | POST | 暂停所有下载 |
| 下载 | `/api/downloads/cancel-all` | POST | 取消所有下载 |
| 设置 | `/api/settings` | GET | 获取所有设置 |
| 设置 | `/api/settings` | PUT | 更新设置 |
| 日志 | `/api/logs` | GET | 获取日志 |
| 日志 | `/api/logs` | DELETE | 清空日志 |
| 语言 | `/api/languages` | GET | 获取所有语言 |
| 语言 | `/api/languages` | POST | 保存语言 |
| 语言 | `/api/languages/{code}` | DELETE | 删除语言 |
| 类型 | `/api/download-types` | GET | 获取下载类型 |
| 类型 | `/api/download-types` | POST | 添加下载类型 |
| 类型 | `/api/download-types` | PUT | 更新下载类型 |
| 类型 | `/api/download-types/{name}` | DELETE | 删除下载类型 |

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

---

## 性能优化

### 前端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| 路由懒加载 | 使用动态 `import()` 按需加载页面组件 | 减少首屏加载时间 |
| 搜索防抖 | 搜索输入 300ms 防抖，避免频繁计算 | 减少不必要的计算 |
| `v-memo` 指令 | 列表组件使用 `v-memo` 避免不必要的重渲染 | 减少 DOM 更新 |
| 进度节流 | 进度更新限制为 250ms 一次 | 避免频繁 DOM 操作 |

### 后端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| SQLite WAL 模式 | 启用 WAL + NORMAL 同步 + 缓存 | 提升并发读写性能 |
| 数据库索引 | 为常用查询字段创建索引 | 加速查询 |
| HTTP 客户端复用 | DownloadManager 共享 `reqwest::Client` | 减少连接开销 |
| 分段下载 | 利用 HTTP Range 多线程并行下载 | 显著提升大文件下载速度 |

### 服务端优化

| 优化项 | 描述 | 效果 |
|--------|------|------|
| 连接池 | HikariCP 连接池管理 | 提升数据库连接效率 |
| MyBatis Plus | 自动分页、逻辑删除 | 简化开发 |
| 跨域配置 | 全局 CORS 支持 | 前端无缝对接 |

---

## 常见问题

### 1. `npm run dev` 页面显示空白

确保已运行 `npm install` 安装所有依赖。如果 PowerShell 报告执行策略错误，请使用 **CMD（命令提示符）** 运行命令，或在 PowerShell 中先执行：

```powershell
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

### 2. 如何构建桌面应用？

需要安装 Rust 环境。然后运行：

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/` 目录。

### 3. 服务端连接失败怎么办？

1. 确认 PostgreSQL 服务已启动
2. 确认数据库已创建：`CREATE DATABASE appinstaller;`
3. 确认已执行初始化脚本：`schema.sql`
4. 检查 `application.yml` 中的数据库连接配置
5. 确认服务端已启动：`mvn spring-boot:run`

### 4. 数据如何同步？

- 默认开启服务端存储，启动时自动检测网络并同步
- 联网时数据自动同步到服务端 PostgreSQL
- 离线时自动降级到本地 SQLite
- 恢复联网后自动触发同步

### 5. 下载线程数设置多少合适？

- **1 个线程**：等同于单线程下载，兼容性最好
- **3~5 个线程**：推荐设置，兼顾速度与稳定性
- **8~16 个线程**：适合大文件下载，但可能被服务器限流

---

## License

[MIT](LICENSE)
