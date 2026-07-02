-- Application Installer Database Initialization Script for PostgreSQL

-- 创建数据库
-- CREATE DATABASE appinstaller;

-- 使用数据库
-- \c appinstaller;

-- 应用表
CREATE TABLE IF NOT EXISTS apps (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    version VARCHAR(50) NOT NULL,
    download_url TEXT NOT NULL,
    description TEXT,
    icon_url TEXT,
    file_size BIGINT,
    category VARCHAR(50) DEFAULT 'other',
    author VARCHAR(255),
    homepage_url TEXT,
    file_hash VARCHAR(255),
    silent_args TEXT,
    platform VARCHAR(50) DEFAULT 'windows',
    download_type VARCHAR(50),
    download_dir TEXT,
    install_dir TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 下载任务表
CREATE TABLE IF NOT EXISTS download_tasks (
    id VARCHAR(36) PRIMARY KEY,
    app_id VARCHAR(36) NOT NULL,
    url TEXT NOT NULL,
    file_name VARCHAR(255) NOT NULL,
    file_size BIGINT DEFAULT 0,
    downloaded_size BIGINT DEFAULT 0,
    status VARCHAR(50) DEFAULT 'pending',
    error_message TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (app_id) REFERENCES apps(id) ON DELETE CASCADE
);

-- 设置表
CREATE TABLE IF NOT EXISTS settings (
    setting_key VARCHAR(100) PRIMARY KEY,
    setting_value TEXT NOT NULL,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 日志表
CREATE TABLE IF NOT EXISTS logs (
    id BIGSERIAL PRIMARY KEY,
    level VARCHAR(20) NOT NULL,
    message TEXT NOT NULL,
    module VARCHAR(50),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 分类表
CREATE TABLE IF NOT EXISTS categories (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    color VARCHAR(20),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 安装记录表
CREATE TABLE IF NOT EXISTS installations (
    id VARCHAR(36) PRIMARY KEY,
    task_id VARCHAR(36) NOT NULL,
    app_id VARCHAR(36) NOT NULL,
    app_name VARCHAR(255) NOT NULL,
    file_name VARCHAR(255) NOT NULL,
    status VARCHAR(50) DEFAULT 'pending',
    error_message TEXT,
    installed_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (task_id) REFERENCES download_tasks(id) ON DELETE CASCADE,
    FOREIGN KEY (app_id) REFERENCES apps(id) ON DELETE CASCADE
);

-- 下载类型表
CREATE TABLE IF NOT EXISTS download_types (
    name VARCHAR(50) PRIMARY KEY,
    description TEXT,
    color VARCHAR(20),
    install_tool VARCHAR(100),
    install_args TEXT
);

-- 自定义语言表
CREATE TABLE IF NOT EXISTS custom_languages (
    code VARCHAR(20) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    data TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_download_tasks_status ON download_tasks(status);
CREATE INDEX IF NOT EXISTS idx_download_tasks_app_id ON download_tasks(app_id);
CREATE INDEX IF NOT EXISTS idx_logs_created_at ON logs(created_at);
CREATE INDEX IF NOT EXISTS idx_logs_level ON logs(level);
CREATE INDEX IF NOT EXISTS idx_apps_category ON apps(category);
CREATE INDEX IF NOT EXISTS idx_installations_status ON installations(status);
CREATE INDEX IF NOT EXISTS idx_installations_task_id ON installations(task_id);

-- 插入默认设置
INSERT INTO settings (setting_key, setting_value) VALUES
    ('download_dir', ''),
    ('install_dir', ''),
    ('max_concurrent_downloads', '3'),
    ('download_speed_limit', '0'),
    ('download_threads', '3'),
    ('auto_check_updates', 'true'),
    ('language', 'zh-CN'),
    ('theme', 'dark'),
    ('window_width', '1500'),
    ('window_height', '1150'),
    ('name_exclusion_rules', 'x64,x86,setup,install,installer'),
    ('name_exclusion_case_sensitive', 'false'),
    ('name_remove_spaces', 'false'),
    ('show_jump_download_confirm', 'true'),
    ('show_exit_download_confirm', 'true'),
    ('server_url', 'http://localhost:8080/api'),
    ('use_server_storage', 'true')
ON CONFLICT (setting_key) DO NOTHING;

-- 插入默认分类
INSERT INTO categories (id, name, description, color) VALUES
    ('cat-browser', '浏览器', 'Web浏览器应用', '#4A90D9'),
    ('cat-editor', '编辑器', '代码和文本编辑器', '#7B68EE'),
    ('cat-media', '媒体', '媒体播放和处理工具', '#FF6B6B'),
    ('cat-utility', '工具', '系统工具和实用程序', '#50C878'),
    ('cat-game', '游戏', '游戏应用', '#FFD700'),
    ('cat-other', '其他', '其他应用', '#808080')
ON CONFLICT (id) DO NOTHING;

-- 插入默认下载类型
INSERT INTO download_types (name, description) VALUES
    ('installer', '安装程序'),
    ('portable', '便携版'),
    ('archive', '压缩包')
ON CONFLICT (name) DO NOTHING;
