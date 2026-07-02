pub mod models;
pub mod seed_languages;

use rusqlite::{Connection, Result};
use std::path::PathBuf;

pub struct Database {
    conn: Connection,
}

/// Detect the OS language and map it to a supported language code.
/// On Windows: reads the `LANG` environment variable (set by Tauri based on OS locale).
/// Falls back to "en-US" (English-friendly default).
fn detect_system_language() -> String {
    std::env::var("LANG").map_or_else(
        |_| "en-US".to_string(),
        |lang| {
            if lang.starts_with("zh") {
                "zh-CN".to_string()
            } else if lang.starts_with("ja") {
                "ja-JP".to_string()
            } else {
                "en-US".to_string()
            }
        },
    )
}

impl Database {
    pub fn new() -> Result<Self> {
        let db_path = Self::get_db_path();
        let conn = Connection::open(db_path)?;

        // Enable WAL mode and performance pragmas
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA cache_size=-8000;",
        )?;

        let db = Database { conn };
        db.init_tables()?;
        db.seed_default_languages()?;
        Ok(db)
    }

    fn get_db_path() -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("application-installer");
        std::fs::create_dir_all(&path).ok();
        path.push("data.db");
        path
    }

    fn init_tables(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS apps (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                version TEXT NOT NULL,
                download_url TEXT NOT NULL,
                description TEXT,
                icon_url TEXT,
                file_size INTEGER,
                category TEXT DEFAULT 'other',
                author TEXT,
                homepage_url TEXT,
                file_hash TEXT,
                silent_args TEXT,
                platform TEXT DEFAULT 'windows',
                download_type TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS download_tasks (
                id TEXT PRIMARY KEY,
                app_id TEXT NOT NULL,
                url TEXT NOT NULL,
                file_name TEXT NOT NULL,
                file_size INTEGER DEFAULT 0,
                downloaded_size INTEGER DEFAULT 0,
                status TEXT DEFAULT 'pending',
                error_message TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (app_id) REFERENCES apps(id)
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                level TEXT NOT NULL,
                message TEXT NOT NULL,
                module TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE INDEX IF NOT EXISTS idx_download_tasks_status ON download_tasks(status);
            CREATE INDEX IF NOT EXISTS idx_download_tasks_app_id ON download_tasks(app_id);
            CREATE INDEX IF NOT EXISTS idx_logs_created_at ON logs(created_at);
            CREATE INDEX IF NOT EXISTS idx_logs_level ON logs(level);
            CREATE TABLE IF NOT EXISTS categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS installations (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                app_id TEXT NOT NULL,
                app_name TEXT NOT NULL,
                file_name TEXT NOT NULL,
                status TEXT DEFAULT 'pending',
                error_message TEXT,
                installed_at DATETIME,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (task_id) REFERENCES download_tasks(id),
                FOREIGN KEY (app_id) REFERENCES apps(id)
            );

            CREATE TABLE IF NOT EXISTS download_types (
                name TEXT PRIMARY KEY,
                description TEXT
            );

            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                icon TEXT,
                external_url TEXT,
                open_mode TEXT DEFAULT 'internal',
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            CREATE INDEX IF NOT EXISTS idx_apps_category ON apps(category);
            CREATE INDEX IF NOT EXISTS idx_installations_status ON installations(status);

            CREATE TABLE IF NOT EXISTS custom_languages (
                code TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                data TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS system_modules (
                id TEXT PRIMARY KEY,
                system_id TEXT NOT NULL,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                icon TEXT,
                sort_order INTEGER DEFAULT 0,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (system_id) REFERENCES projects(id)
            );
            CREATE INDEX IF NOT EXISTS idx_system_modules_system_id ON system_modules(system_id);
            ",
        )?;

        // Helper to check if a column exists in a table
        fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool> {
            let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
            let cols: Vec<String> = stmt
                .query_map([], |row| row.get(1))?
                .filter_map(|r| r.ok())
                .collect();
            Ok(cols.contains(&column.to_string()))
        }

        // Migrate: add new columns if they don't exist (check via PRAGMA table_info)
        let migration_steps = [
            ("apps", "author", "TEXT"),
            ("apps", "homepage_url", "TEXT"),
            ("apps", "file_hash", "TEXT"),
            ("apps", "silent_args", "TEXT"),
            ("apps", "platform", "TEXT DEFAULT 'windows'"),
            ("apps", "download_type", "TEXT DEFAULT 'exe'"),
            ("apps", "download_dir", "TEXT"),
            ("apps", "install_dir", "TEXT"),
            ("download_tasks", "error_message", "TEXT"),
            ("download_types", "description", "TEXT"),
            ("categories", "color", "TEXT"),
            ("download_types", "color", "TEXT"),
            ("download_types", "install_tool", "TEXT"),
            ("download_types", "install_args", "TEXT"),
            ("projects", "system_type", "TEXT DEFAULT 'project'"),
            ("projects", "route_prefix", "TEXT"),
            ("projects", "is_builtin", "INTEGER DEFAULT 0"),
            ("projects", "external_url", "TEXT"),
            ("projects", "open_mode", "TEXT DEFAULT 'internal'"),
        ];
        for (table, column, col_type) in &migration_steps {
            if !column_exists(&self.conn, table, column)? {
                self.conn.execute(
                    &format!("ALTER TABLE {} ADD COLUMN {} {}", table, column, col_type),
                    [],
                )?;
            }
        }

        // Seed default download_types after ensuring description column exists
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('exe', 'Windows executable installer')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('zip', 'Compressed archive')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('msi', 'Windows Installer package')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('appimage', 'Portable Linux application')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('dmg', 'macOS disk image')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('deb', 'Debian/Ubuntu package')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('rpm', 'Red Hat/Fedora package')",
            [],
        );
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description) VALUES ('pkg', 'macOS installer package')",
            [],
        );

        // Insert default settings if not exist
        let defaults = [
            ("download_dir", ""),
            ("install_dir", ""),
            ("max_concurrent_downloads", "3"),
            ("download_speed_limit", "0"),
            ("download_threads", "3"),
            ("auto_check_updates", "true"),
            ("theme", "light"),
            ("window_width", "1500"),
            ("window_height", "1150"),
            (
                "name_exclusion_rules",
                "x64,x86,setup,install,installer,setup,安装,インストーラ",
            ),
            ("name_exclusion_case_sensitive", "false"),
            ("name_remove_spaces", "false"),
        ];

        for (key, value) in defaults {
            self.conn.execute(
                "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
                rusqlite::params![key, value],
            )?;
        }

        // Insert language setting with OS locale detection
        let lang = detect_system_language();
        self.conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            rusqlite::params!["language", lang],
        )?;

        // Seed default categories if none exist
        let category_count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))?;

        if category_count == 0 {
            let now = chrono::Utc::now().to_rfc3339();
            let default_categories = [
                ("browser", "Web browsing applications"),
                ("editor", "Code and text editors"),
                ("media", "Media players and editors"),
                ("utility", "System utilities and tools"),
                ("game", "Games and entertainment"),
                ("other", "Other applications"),
            ];

            for (name, description) in default_categories {
                self.conn.execute(
                    "INSERT INTO categories (id, name, description, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![uuid::Uuid::new_v4().to_string(), name, description, now, now],
                )?;
            }
        }

        // Seed Application Installer as a built-in tool system if not exists
        let installer_count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM projects WHERE route_prefix = 'installer'",
            [],
            |row| row.get(0),
        )?;
        if installer_count == 0 {
            let now = chrono::Utc::now().to_rfc3339();
            self.conn.execute(
                "INSERT INTO projects (id, name, description, icon, system_type, route_prefix, is_builtin, external_url, open_mode, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    uuid::Uuid::new_v4().to_string(),
                    "Application Installer",
                    "Application download and installation management",
                    "Download",
                    "tool",
                    "installer",
                    1,
                    rusqlite::types::Null,
                    "internal",
                    now,
                    now,
                ],
            )?;
        }

        Ok(())
    }

    // App CRUD
    pub fn get_apps(&self) -> Result<Vec<models::AppConfig>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, version, download_url, description, icon_url, file_size, category, author, homepage_url, file_hash, silent_args, platform, download_type, download_dir, install_dir, created_at, updated_at FROM apps ORDER BY updated_at DESC"
        )?;

        let apps = stmt
            .query_map([], |row| {
                Ok(models::AppConfig {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    version: row.get(2)?,
                    download_url: row.get(3)?,
                    description: row.get(4)?,
                    icon_url: row.get(5)?,
                    file_size: row.get(6)?,
                    category: row.get(7)?,
                    author: row.get(8)?,
                    homepage_url: row.get(9)?,
                    file_hash: row.get(10)?,
                    silent_args: row.get(11)?,
                    platform: row.get(12)?,
                    download_type: row.get(13)?,
                    download_dir: row.get(14)?,
                    install_dir: row.get(15)?,
                    created_at: row.get(16)?,
                    updated_at: row.get(17)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(apps)
    }

    pub fn get_app_by_id(&self, id: &str) -> Result<Option<models::AppConfig>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, version, download_url, description, icon_url, file_size, category, author, homepage_url, file_hash, silent_args, platform, download_type, download_dir, install_dir, created_at, updated_at FROM apps WHERE id = ?1"
        )?;

        let mut apps = stmt.query_map([id], |row| {
            Ok(models::AppConfig {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                download_url: row.get(3)?,
                description: row.get(4)?,
                icon_url: row.get(5)?,
                file_size: row.get(6)?,
                category: row.get(7)?,
                author: row.get(8)?,
                homepage_url: row.get(9)?,
                file_hash: row.get(10)?,
                silent_args: row.get(11)?,
                platform: row.get(12)?,
                download_type: row.get(13)?,
                download_dir: row.get(14)?,
                install_dir: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
            })
        })?;

        match apps.next() {
            Some(app) => Ok(Some(app?)),
            None => Ok(None),
        }
    }

    /// Check if an app exists by name (case-insensitive)
    pub fn app_exists_by_name(&self, name: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM apps WHERE LOWER(name) = LOWER(?1)",
            [name],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// Get an app by name (case-insensitive)
    pub fn get_app_by_name(&self, name: &str) -> Result<Option<models::AppConfig>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, version, download_url, description, icon_url, file_size, category, author, homepage_url, file_hash, silent_args, platform, download_type, download_dir, install_dir, created_at, updated_at FROM apps WHERE LOWER(name) = LOWER(?1)"
        )?;

        let mut apps = stmt.query_map([name], |row| {
            Ok(models::AppConfig {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                download_url: row.get(3)?,
                description: row.get(4)?,
                icon_url: row.get(5)?,
                file_size: row.get(6)?,
                category: row.get(7)?,
                author: row.get(8)?,
                homepage_url: row.get(9)?,
                file_hash: row.get(10)?,
                silent_args: row.get(11)?,
                platform: row.get(12)?,
                download_type: row.get(13)?,
                download_dir: row.get(14)?,
                install_dir: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
            })
        })?;

        match apps.next() {
            Some(app) => Ok(Some(app?)),
            None => Ok(None),
        }
    }

    /// Check if an app exists by ID
    pub fn app_exists(&self, id: &str) -> Result<bool> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM apps WHERE id = ?1", [id], |row| {
                    row.get(0)
                })?;
        Ok(count > 0)
    }

    pub fn add_app(&self, app: &models::AppConfig) -> Result<()> {
        self.conn.execute(
            "INSERT INTO apps (id, name, version, download_url, description, icon_url, file_size, category, author, homepage_url, file_hash, silent_args, platform, download_type, download_dir, install_dir, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            rusqlite::params![
                app.id, app.name, app.version, app.download_url, app.description,
                app.icon_url, app.file_size, app.category, app.author, app.homepage_url,
                app.file_hash, app.silent_args, app.platform, app.download_type,
                app.download_dir, app.install_dir, app.created_at, app.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn update_app(&self, app: &models::AppConfig) -> Result<()> {
        self.conn.execute(
            "UPDATE apps SET name = ?2, version = ?3, download_url = ?4, description = ?5, icon_url = ?6, file_size = ?7, category = ?8, author = ?9, homepage_url = ?10, file_hash = ?11, silent_args = ?12, platform = ?13, download_type = ?14, download_dir = ?15, install_dir = ?16, updated_at = ?17 WHERE id = ?1",
            rusqlite::params![
                app.id, app.name, app.version, app.download_url, app.description,
                app.icon_url, app.file_size, app.category, app.author, app.homepage_url,
                app.file_hash, app.silent_args, app.platform, app.download_type,
                app.download_dir, app.install_dir, app.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn delete_app(&self, id: &str) -> Result<()> {
        // Delete related records first to avoid foreign key constraint violations
        self.conn
            .execute("DELETE FROM installations WHERE app_id = ?1", [id])?;
        self.conn
            .execute("DELETE FROM download_tasks WHERE app_id = ?1", [id])?;
        self.conn.execute("DELETE FROM apps WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn update_app_file_size(&self, app_id: &str, file_size: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE apps SET file_size = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![app_id, file_size],
        )?;
        Ok(())
    }

    // Download task CRUD
    pub fn get_download_tasks(&self) -> Result<Vec<models::DownloadTask>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, app_id, url, file_name, file_size, downloaded_size, status, error_message, created_at, updated_at FROM download_tasks ORDER BY created_at DESC"
        )?;

        let tasks = stmt
            .query_map([], |row| {
                Ok(models::DownloadTask {
                    id: row.get(0)?,
                    app_id: row.get(1)?,
                    url: row.get(2)?,
                    file_name: row.get(3)?,
                    file_size: row.get(4)?,
                    downloaded_size: row.get(5)?,
                    status: row.get(6)?,
                    error_message: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(tasks)
    }

    pub fn add_download_task(&self, task: &models::DownloadTask) -> Result<()> {
        self.conn.execute(
            "INSERT INTO download_tasks (id, app_id, url, file_name, file_size, downloaded_size, status, error_message, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                task.id, task.app_id, task.url, task.file_name, task.file_size,
                task.downloaded_size, task.status, task.error_message, task.created_at, task.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn update_download_task(&self, task: &models::DownloadTask) -> Result<()> {
        self.conn.execute(
            "UPDATE download_tasks SET file_size = ?2, downloaded_size = ?3, status = ?4, updated_at = ?5 WHERE id = ?1",
            rusqlite::params![
                task.id, task.file_size, task.downloaded_size, task.status, task.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn delete_download_task(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM download_tasks WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn get_download_task_by_id(&self, id: &str) -> Result<Option<models::DownloadTask>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, app_id, url, file_name, file_size, downloaded_size, status, error_message, created_at, updated_at FROM download_tasks WHERE id = ?1"
        )?;
        let mut tasks = stmt.query_map([id], |row| {
            Ok(models::DownloadTask {
                id: row.get(0)?,
                app_id: row.get(1)?,
                url: row.get(2)?,
                file_name: row.get(3)?,
                file_size: row.get(4)?,
                downloaded_size: row.get(5)?,
                status: row.get(6)?,
                error_message: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;
        match tasks.next() {
            Some(task) => Ok(Some(task?)),
            None => Ok(None),
        }
    }

    pub fn get_download_task_by_filename(
        &self,
        file_name: &str,
    ) -> Result<Option<models::DownloadTask>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, app_id, url, file_name, file_size, downloaded_size, status, error_message, created_at, updated_at FROM download_tasks WHERE file_name = ?1"
        )?;
        let mut tasks = stmt.query_map([file_name], |row| {
            Ok(models::DownloadTask {
                id: row.get(0)?,
                app_id: row.get(1)?,
                url: row.get(2)?,
                file_name: row.get(3)?,
                file_size: row.get(4)?,
                downloaded_size: row.get(5)?,
                status: row.get(6)?,
                error_message: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;
        match tasks.next() {
            Some(task) => Ok(Some(task?)),
            None => Ok(None),
        }
    }

    pub fn update_download_task_progress(
        &self,
        id: &str,
        downloaded: i64,
        total: i64,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE download_tasks SET downloaded_size = ?2, file_size = ?3, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, downloaded, total],
        )?;
        Ok(())
    }

    pub fn update_download_task_status(&self, id: &str, status: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE download_tasks SET status = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, status],
        )?;
        Ok(())
    }

    pub fn update_download_task_error(&self, id: &str, error_message: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE download_tasks SET error_message = ?2, status = 'failed', updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, error_message],
        )?;
        Ok(())
    }

    // Settings
    pub fn get_settings(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare("SELECT key, value FROM settings")?;

        let settings = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;

        Ok(settings)
    }

    pub fn update_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
            rusqlite::params![key, value],
        )?;
        Ok(())
    }

    // Logs
    pub fn add_log(&self, level: &str, message: &str, module: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO logs (level, message, module) VALUES (?1, ?2, ?3)",
            rusqlite::params![level, message, module],
        )?;
        Ok(())
    }

    pub fn get_logs(&self, limit: i64) -> Result<Vec<models::LogEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, level, message, module, created_at FROM logs ORDER BY created_at DESC LIMIT ?1"
        )?;

        let logs = stmt
            .query_map([limit], |row| {
                Ok(models::LogEntry {
                    id: row.get(0)?,
                    level: row.get(1)?,
                    message: row.get(2)?,
                    module: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(logs)
    }

    pub fn clear_logs(&self) -> Result<()> {
        self.conn.execute("DELETE FROM logs", [])?;
        Ok(())
    }

    // Category CRUD
    pub fn get_categories(&self) -> Result<Vec<models::Category>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, color, created_at, updated_at FROM categories ORDER BY created_at ASC"
        )?;

        let categories = stmt
            .query_map([], |row| {
                Ok(models::Category {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    color: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(categories)
    }

    pub fn add_category(&self, category: &models::Category) -> Result<()> {
        self.conn.execute(
            "INSERT INTO categories (id, name, description, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                category.id, category.name, category.description, category.color,
                category.created_at, category.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn update_category(&self, category: &models::Category) -> Result<()> {
        self.conn.execute(
            "UPDATE categories SET name = ?2, description = ?3, color = ?4, updated_at = ?5 WHERE id = ?1",
            rusqlite::params![
                category.id,
                category.name,
                category.description,
                category.color,
                category.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn delete_category(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM categories WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn get_pending_installable_apps(&self) -> Result<Vec<models::InstallableApp>> {
        let mut stmt = self.conn.prepare(
            "SELECT dt.id, dt.app_id, a.name, a.version, dt.file_name, dt.file_size, a.category, a.icon_url, a.silent_args, dt.updated_at,
                    CASE WHEN i.id IS NOT NULL THEN 1 ELSE 0 END
             FROM download_tasks dt
             JOIN apps a ON dt.app_id = a.id
             LEFT JOIN installations i ON i.task_id = dt.id AND i.status = 'completed'
             WHERE dt.status = 'completed'
             ORDER BY dt.updated_at DESC"
        )?;

        let apps = stmt
            .query_map([], |row| {
                Ok(models::InstallableApp {
                    task_id: row.get(0)?,
                    app_id: row.get(1)?,
                    app_name: row.get(2)?,
                    app_version: row.get(3)?,
                    file_name: row.get(4)?,
                    file_size: row.get(5)?,
                    category: row.get(6)?,
                    icon_url: row.get(7)?,
                    silent_args: row.get(8)?,
                    downloaded_at: row.get(9)?,
                    installed: row.get::<_, i32>(10)? != 0,
                    file_path: String::new(),
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(apps)
    }

    pub fn add_installation(&self, installation: &models::Installation) -> Result<()> {
        self.conn.execute(
            "INSERT INTO installations (id, task_id, app_id, app_name, file_name, status, error_message, installed_at, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![
                installation.id, installation.task_id, installation.app_id, installation.app_name,
                installation.file_name, installation.status, installation.error_message,
                installation.installed_at, installation.created_at, installation.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn update_installation_status(&self, id: &str, status: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE installations SET status = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, status],
        )?;
        Ok(())
    }

    pub fn update_installation_error(&self, id: &str, error_message: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE installations SET status = 'failed', error_message = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, error_message],
        )?;
        Ok(())
    }

    pub fn mark_installation_completed(&self, id: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE installations SET status = 'completed', installed_at = ?2, updated_at = CURRENT_TIMESTAMP WHERE id = ?1",
            rusqlite::params![id, now],
        )?;
        Ok(())
    }

    pub fn delete_installation_by_task_id(&self, task_id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM installations WHERE task_id = ?1", [task_id])?;
        Ok(())
    }

    pub fn get_installed_apps(&self) -> Result<Vec<models::Installation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, task_id, app_id, app_name, file_name, status, error_message, installed_at, created_at, updated_at FROM installations WHERE status = 'completed' ORDER BY installed_at DESC"
        )?;

        let installations = stmt
            .query_map([], |row| {
                Ok(models::Installation {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    app_id: row.get(2)?,
                    app_name: row.get(3)?,
                    file_name: row.get(4)?,
                    status: row.get(5)?,
                    error_message: row.get(6)?,
                    installed_at: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(installations)
    }

    // Download Type CRUD
    pub fn get_download_types(&self) -> Result<Vec<models::DownloadType>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name, description, color, install_tool, install_args FROM download_types ORDER BY name")?;
        let types = stmt
            .query_map([], |row| {
                Ok(models::DownloadType {
                    name: row.get(0)?,
                    description: row.get(1)?,
                    color: row.get(2)?,
                    install_tool: row.get(3)?,
                    install_args: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(types)
    }

    pub fn add_download_type(
        &self,
        name: &str,
        description: Option<&str>,
        color: Option<&str>,
        install_tool: Option<&str>,
        install_args: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO download_types (name, description, color, install_tool, install_args) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![name, description, color, install_tool, install_args],
        )?;
        Ok(())
    }

    pub fn delete_download_type(&self, name: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM download_types WHERE name = ?1", [name])?;
        Ok(())
    }

    pub fn update_download_type(
        &self,
        name: &str,
        description: Option<&str>,
        color: Option<&str>,
        install_tool: Option<&str>,
        install_args: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE download_types SET description = ?1, color = ?2, install_tool = ?3, install_args = ?4 WHERE name = ?5",
            rusqlite::params![description, color, install_tool, install_args, name],
        )?;
        Ok(())
    }

    // --- Custom Language CRUD ---

    pub fn get_custom_languages(&self) -> Result<Vec<models::CustomLanguage>> {
        let mut stmt = self.conn.prepare(
            "SELECT code, name, data, created_at, updated_at FROM custom_languages ORDER BY code",
        )?;
        let languages = stmt
            .query_map([], |row| {
                Ok(models::CustomLanguage {
                    code: row.get(0)?,
                    name: row.get(1)?,
                    data: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(languages)
    }

    pub fn save_custom_language(&self, code: &str, name: &str, data: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO custom_languages (code, name, data, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(code) DO UPDATE SET name = ?2, data = ?3, updated_at = ?5",
            rusqlite::params![code, name, data, now, now],
        )?;
        Ok(())
    }

    pub fn delete_custom_language(&self, code: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM custom_languages WHERE code = ?1", [code])?;
        Ok(())
    }

    // --- Project CRUD ---

    pub fn get_projects(&self) -> Result<Vec<models::Project>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, icon, system_type, route_prefix, is_builtin, external_url, open_mode, created_at, updated_at FROM projects ORDER BY created_at DESC"
            )?;
        let projects = stmt
            .query_map([], |row| {
                Ok(models::Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    icon: row.get(3)?,
                    system_type: row.get::<_, String>(4)?,
                    route_prefix: row.get(5)?,
                    is_builtin: row.get::<_, i32>(6).unwrap_or(0) != 0,
                    external_url: row.get(7)?,
                    open_mode: row.get::<_, String>(8).unwrap_or("internal".to_string()),
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(projects)
    }

    pub fn add_project(&self, project: &models::Project) -> Result<()> {
        self.conn.execute(
            "INSERT INTO projects (id, name, description, icon, system_type, route_prefix, is_builtin, external_url, open_mode, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![project.id, project.name, project.description, project.icon, project.system_type, project.route_prefix, project.is_builtin as i32, project.external_url, project.open_mode, project.created_at, project.updated_at],
        )?;
        Ok(())
    }

    pub fn update_project(
        &self,
        id: &str,
        name: &str,
        description: Option<&str>,
        icon: Option<&str>,
        system_type: &str,
        route_prefix: Option<&str>,
        is_builtin: bool,
        external_url: Option<&str>,
        open_mode: &str,
        updated_at: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE projects SET name = ?1, description = ?2, icon = ?3, system_type = ?4, route_prefix = ?5, is_builtin = ?6, external_url = ?7, open_mode = ?8, updated_at = ?9 WHERE id = ?10",
            rusqlite::params![name, description, icon, system_type, route_prefix, is_builtin as i32, external_url, open_mode, updated_at, id],
        )?;
        Ok(())
    }

    pub fn delete_project(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM projects WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn get_system_modules(&self, system_id: &str) -> Result<Vec<models::SystemModule>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, system_id, name, path, icon, sort_order, created_at, updated_at FROM system_modules WHERE system_id = ?1 ORDER BY sort_order ASC, created_at ASC"
        )?;
        let modules = stmt
            .query_map([system_id], |row| {
                Ok(models::SystemModule {
                    id: row.get(0)?,
                    system_id: row.get(1)?,
                    name: row.get(2)?,
                    path: row.get(3)?,
                    icon: row.get(4)?,
                    sort_order: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(modules)
    }

    pub fn add_system_module(&self, module: &models::SystemModule) -> Result<()> {
        self.conn.execute(
            "INSERT INTO system_modules (id, system_id, name, path, icon, sort_order, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![module.id, module.system_id, module.name, module.path, module.icon, module.sort_order, module.created_at, module.updated_at],
        )?;
        Ok(())
    }

    pub fn update_system_module(
        &self,
        id: &str,
        name: &str,
        path: &str,
        icon: Option<&str>,
        sort_order: i32,
        updated_at: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE system_modules SET name = ?1, path = ?2, icon = ?3, sort_order = ?4, updated_at = ?5 WHERE id = ?6",
            rusqlite::params![name, path, icon, sort_order, updated_at, id],
        )?;
        Ok(())
    }

    pub fn delete_system_module(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM system_modules WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_db() -> Database {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "
                CREATE TABLE IF NOT EXISTS apps (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    version TEXT NOT NULL,
                    download_url TEXT NOT NULL,
                    description TEXT,
                    icon_url TEXT,
                    file_size INTEGER,
                    category TEXT DEFAULT 'other',
                    author TEXT,
                    homepage_url TEXT,
                    file_hash TEXT,
                    silent_args TEXT,
                    platform TEXT DEFAULT 'windows',
                    download_type TEXT,
                    download_dir TEXT,
                    install_dir TEXT,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
                );

                CREATE TABLE IF NOT EXISTS download_tasks (
                    id TEXT PRIMARY KEY,
                    app_id TEXT NOT NULL,
                    url TEXT NOT NULL,
                    file_name TEXT NOT NULL,
                    file_size INTEGER DEFAULT 0,
                    downloaded_size INTEGER DEFAULT 0,
                    status TEXT DEFAULT 'pending',
                    error_message TEXT,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    FOREIGN KEY (app_id) REFERENCES apps(id)
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
                );

                CREATE TABLE IF NOT EXISTS logs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    level TEXT NOT NULL,
                    message TEXT NOT NULL,
                    module TEXT,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
                );

                CREATE TABLE IF NOT EXISTS installations (
                    id TEXT PRIMARY KEY,
                    task_id TEXT NOT NULL,
                    app_id TEXT NOT NULL,
                    app_name TEXT NOT NULL,
                    file_name TEXT NOT NULL,
                    status TEXT DEFAULT 'pending',
                    error_message TEXT,
                    installed_at DATETIME,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    FOREIGN KEY (task_id) REFERENCES download_tasks(id),
                    FOREIGN KEY (app_id) REFERENCES apps(id)
                );

                CREATE TABLE IF NOT EXISTS projects (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT,
                    icon TEXT,
                    system_type TEXT DEFAULT 'project',
                    route_prefix TEXT,
                    is_builtin INTEGER DEFAULT 0,
                    external_url TEXT,
                    open_mode TEXT DEFAULT 'internal',
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
                );

                CREATE TABLE IF NOT EXISTS system_modules (
                    id TEXT PRIMARY KEY,
                    system_id TEXT NOT NULL,
                    name TEXT NOT NULL,
                    path TEXT NOT NULL,
                    icon TEXT,
                    sort_order INTEGER DEFAULT 0,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    FOREIGN KEY (system_id) REFERENCES projects(id)
                );
                ",
        )
        .unwrap();

        Database { conn }
    }

    fn sample_app() -> models::AppConfig {
        models::AppConfig {
            id: "test-1".to_string(),
            name: "Test App".to_string(),
            version: "1.0.0".to_string(),
            download_url: "https://example.com/app.exe".to_string(),
            description: Some("A test app".to_string()),
            icon_url: None,
            file_size: Some(1048576),
            category: "utility".to_string(),
            author: None,
            homepage_url: None,
            file_hash: None,
            silent_args: None,
            platform: "windows".to_string(),
            download_type: Some("direct".to_string()),
            download_dir: None,
            install_dir: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn test_add_and_get_apps() {
        let db = create_test_db();
        let app = sample_app();

        db.add_app(&app).unwrap();
        let apps = db.get_apps().unwrap();

        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].id, "test-1");
        assert_eq!(apps[0].name, "Test App");
    }

    #[test]
    fn test_get_app_by_id_found() {
        let db = create_test_db();
        let app = sample_app();

        db.add_app(&app).unwrap();
        let result = db.get_app_by_id("test-1").unwrap();

        assert!(result.is_some());
        assert_eq!(result.unwrap().name, "Test App");
    }

    #[test]
    fn test_get_app_by_id_not_found() {
        let db = create_test_db();
        let result = db.get_app_by_id("nonexistent").unwrap();

        assert!(result.is_none());
    }

    #[test]
    fn test_update_app() {
        let db = create_test_db();
        let mut app = sample_app();
        db.add_app(&app).unwrap();

        app.name = "Updated App".to_string();
        app.version = "2.0.0".to_string();
        db.update_app(&app).unwrap();

        let updated = db.get_app_by_id("test-1").unwrap().unwrap();
        assert_eq!(updated.name, "Updated App");
        assert_eq!(updated.version, "2.0.0");
    }

    #[test]
    fn test_delete_app() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();

        db.delete_app("test-1").unwrap();
        let apps = db.get_apps().unwrap();

        assert_eq!(apps.len(), 0);
    }

    #[test]
    fn test_add_and_get_download_tasks() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "pending".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();
        let tasks = db.get_download_tasks().unwrap();

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].id, "task-1");
    }

    #[test]
    fn test_update_download_task() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let mut task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "pending".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();

        task.status = "downloading".to_string();
        task.downloaded_size = 524288;
        db.update_download_task(&task).unwrap();

        let tasks = db.get_download_tasks().unwrap();
        assert_eq!(tasks[0].status, "downloading");
        assert_eq!(tasks[0].downloaded_size, 524288);
    }

    #[test]
    fn test_update_download_task_progress() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "downloading".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();
        db.update_download_task_progress("task-1", 524288, 1048576)
            .unwrap();

        let tasks = db.get_download_tasks().unwrap();
        assert_eq!(tasks[0].downloaded_size, 524288);
        assert_eq!(tasks[0].file_size, 1048576);
    }

    #[test]
    fn test_update_download_task_status() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "pending".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();
        db.update_download_task_status("task-1", "completed")
            .unwrap();

        let tasks = db.get_download_tasks().unwrap();
        assert_eq!(tasks[0].status, "completed");
    }

    #[test]
    fn test_delete_download_task() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "pending".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();
        db.delete_download_task("task-1").unwrap();

        let tasks = db.get_download_tasks().unwrap();
        assert_eq!(tasks.len(), 0);
    }

    #[test]
    fn test_get_download_task_by_id() {
        let db = create_test_db();
        let app = sample_app();
        db.add_app(&app).unwrap();
        let task = models::DownloadTask {
            id: "task-1".to_string(),
            app_id: "test-1".to_string(),
            url: "https://example.com/file.exe".to_string(),
            file_name: "file.exe".to_string(),
            file_size: 1048576,
            downloaded_size: 0,
            status: "pending".to_string(),
            error_message: None,
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        };

        db.add_download_task(&task).unwrap();

        let found = db.get_download_task_by_id("task-1").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().file_name, "file.exe");

        let not_found = db.get_download_task_by_id("nonexistent").unwrap();
        assert!(not_found.is_none());
    }

    #[test]
    fn test_settings_crud() {
        let db = create_test_db();

        db.update_setting("theme", "light").unwrap();
        db.update_setting("language", "en-US").unwrap();

        let settings = db.get_settings().unwrap();
        let map: std::collections::HashMap<String, String> = settings.into_iter().collect();

        assert_eq!(map.get("theme").unwrap(), "light");
        assert_eq!(map.get("language").unwrap(), "en-US");
    }

    #[test]
    fn test_update_existing_setting() {
        let db = create_test_db();

        db.update_setting("theme", "dark").unwrap();
        db.update_setting("theme", "light").unwrap();

        let settings = db.get_settings().unwrap();
        let map: std::collections::HashMap<String, String> = settings.into_iter().collect();

        assert_eq!(map.get("theme").unwrap(), "light");
    }

    #[test]
    fn test_log_crud() {
        let db = create_test_db();

        db.add_log("INFO", "Test message", "test").unwrap();
        db.add_log("ERROR", "Error message", "test").unwrap();

        let logs = db.get_logs(10).unwrap();
        assert_eq!(logs.len(), 2);
        // Both logs share the same CURRENT_TIMESTAMP, so ORDER BY created_at
        // DESC may not guarantee order. Verify content without relying on order.
        let levels: Vec<&str> = logs.iter().map(|l| l.level.as_str()).collect();
        assert!(levels.contains(&"INFO"));
        assert!(levels.contains(&"ERROR"));
    }

    #[test]
    fn test_clear_logs() {
        let db = create_test_db();

        db.add_log("INFO", "Message 1", "test").unwrap();
        db.add_log("WARN", "Message 2", "test").unwrap();

        db.clear_logs().unwrap();
        let logs = db.get_logs(10).unwrap();

        assert_eq!(logs.len(), 0);
    }

    #[test]
    fn test_get_logs_with_limit() {
        let db = create_test_db();

        db.add_log("INFO", "Message 1", "test").unwrap();
        db.add_log("INFO", "Message 2", "test").unwrap();
        db.add_log("INFO", "Message 3", "test").unwrap();

        let logs = db.get_logs(2).unwrap();
        assert_eq!(logs.len(), 2);
    }

    #[test]
    fn test_multiple_apps_empty_db() {
        let db = create_test_db();
        let apps = db.get_apps().unwrap();
        assert_eq!(apps.len(), 0);
    }

    #[test]
    fn test_download_tasks_empty_db() {
        let db = create_test_db();
        let tasks = db.get_download_tasks().unwrap();
        assert_eq!(tasks.len(), 0);
    }
}
