use crate::db::models::AppConfig;
use crate::db::models::DownloadTask;
use crate::logger;
use crate::AppState;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

/// Capitalize the first character of a string
fn capitalize_name(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().to_string() + chars.as_str(),
    }
}

/// Strip algorithm prefixes from a hash string (e.g., "sha256:8e93..." -> "8e93...")
/// Supported prefixes: sha256, sha1, sha512, sha384, md5, sha3-256, sha3-384, sha3-512,
/// sha3_256, sha3_384, sha3_512, blake2b, blake2s (case-insensitive, with : or ： separator)
fn strip_hash_prefix(s: &str) -> String {
    let s = s.trim();
    let lower = s.to_lowercase();
    let prefixes = [
        "sha256:",
        "sha1:",
        "sha512:",
        "sha384:",
        "md5:",
        "sha3-256:",
        "sha3-384:",
        "sha3-512:",
        "sha3_256:",
        "sha3_384:",
        "sha3_512:",
        "blake2b:",
        "blake2s:",
        "sha256：",
        "sha1：",
        "sha512：",
        "sha384：",
        "md5：",
        "sha3-256：",
        "sha3-384：",
        "sha3-512：",
        "sha3_256：",
        "sha3_384：",
        "sha3_512：",
        "blake2b：",
        "blake2s：",
    ];
    for prefix in &prefixes {
        if lower.starts_with(prefix) {
            return s[prefix.len()..].trim().to_string();
        }
    }
    s.to_string()
}

/// Merge imported app data with existing app data.
/// Only overwrite fields where the imported value is non-empty and different from the existing value.
fn merge_app_data(existing: &AppConfig, imported: &AppConfig) -> AppConfig {
    let mut result = existing.clone();

    // String fields: only overwrite if non-empty and different
    if !imported.version.is_empty() && imported.version != existing.version {
        result.version = imported.version.clone();
    }
    if !imported.download_url.is_empty() && imported.download_url != existing.download_url {
        result.download_url = imported.download_url.clone();
    }
    if !imported.category.is_empty() && imported.category != existing.category {
        result.category = imported.category.clone();
    }
    if !imported.platform.is_empty() && imported.platform != existing.platform {
        result.platform = imported.platform.clone();
    }

    // download_type (Option<String>): only overwrite if Some, non-empty, and different
    if let Some(ref dt) = imported.download_type {
        if !dt.is_empty() && Some(dt.as_str()) != existing.download_type.as_deref() {
            result.download_type = Some(dt.clone());
        }
    }

    // Nullable fields: only overwrite if Some and different from existing
    if let Some(ref desc) = imported.description {
        if !desc.is_empty() && Some(desc.as_str()) != existing.description.as_deref() {
            result.description = Some(desc.clone());
        }
    }
    if let Some(ref icon) = imported.icon_url {
        if !icon.is_empty() && Some(icon.as_str()) != existing.icon_url.as_deref() {
            result.icon_url = Some(icon.clone());
        }
    }
    if let Some(ref author) = imported.author {
        if !author.is_empty() && Some(author.as_str()) != existing.author.as_deref() {
            result.author = Some(author.clone());
        }
    }
    if let Some(ref url) = imported.homepage_url {
        if !url.is_empty() && Some(url.as_str()) != existing.homepage_url.as_deref() {
            result.homepage_url = Some(url.clone());
        }
    }
    if let Some(ref hash) = imported.file_hash {
        let stripped = strip_hash_prefix(hash);
        if !stripped.is_empty() && Some(stripped.as_str()) != existing.file_hash.as_deref() {
            result.file_hash = Some(stripped);
        }
    }
    if let Some(ref args) = imported.silent_args {
        if !args.is_empty() && Some(args.as_str()) != existing.silent_args.as_deref() {
            result.silent_args = Some(args.clone());
        }
    }
    if let Some(ref dir) = imported.download_dir {
        if !dir.is_empty() && Some(dir.as_str()) != existing.download_dir.as_deref() {
            result.download_dir = Some(dir.clone());
        }
    }
    if let Some(ref dir) = imported.install_dir {
        if !dir.is_empty() && Some(dir.as_str()) != existing.install_dir.as_deref() {
            result.install_dir = Some(dir.clone());
        }
    }

    // file_size (Option<i64>): only overwrite if Some and different
    if let Some(size) = imported.file_size {
        if Some(size) != existing.file_size {
            result.file_size = Some(size);
        }
    }

    result.updated_at = imported.updated_at.clone();
    result
}

/// App data for export (without internal timestamps)
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppExportItem {
    id: String,
    name: String,
    version: String,
    download_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_size: Option<i64>,
    category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    homepage_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    file_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    silent_args: Option<String>,
    platform: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    download_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    download_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    install_dir: Option<String>,
}

impl From<AppConfig> for AppExportItem {
    fn from(app: AppConfig) -> Self {
        Self {
            id: app.id,
            name: app.name,
            version: app.version,
            download_url: app.download_url,
            description: app.description,
            icon_url: app.icon_url,
            file_size: app.file_size,
            category: app.category,
            author: app.author,
            homepage_url: app.homepage_url,
            file_hash: app.file_hash,
            silent_args: app.silent_args,
            platform: app.platform,
            download_type: app.download_type,
            download_dir: app.download_dir,
            install_dir: app.install_dir,
        }
    }
}

impl AppExportItem {
    fn to_app_config(self, now: &str) -> AppConfig {
        AppConfig {
            id: self.id,
            name: self.name,
            version: self.version,
            download_url: self.download_url,
            description: self.description,
            icon_url: self.icon_url,
            file_size: self.file_size,
            category: self.category,
            author: self.author,
            homepage_url: self.homepage_url,
            file_hash: self.file_hash.map(|h| {
                if h.is_empty() {
                    h
                } else {
                    strip_hash_prefix(&h)
                }
            }),
            silent_args: self.silent_args,
            platform: self.platform,
            download_type: self.download_type,
            download_dir: self.download_dir,
            install_dir: self.install_dir,
            created_at: now.to_string(),
            updated_at: now.to_string(),
        }
    }
}

/// Wrapper format for export/import
#[derive(Debug, Serialize, Deserialize)]
struct AppExportData {
    version: String,
    exported_at: String,
    apps: Vec<AppExportItem>,
}

#[tauri::command]
pub async fn get_apps(state: State<'_, AppState>) -> Result<Vec<AppConfig>, String> {
    let db = state.db.lock().await;
    db.get_apps().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_app_by_id(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<AppConfig>, String> {
    let db = state.db.lock().await;
    db.get_app_by_id(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_app(state: State<'_, AppState>, mut app: AppConfig) -> Result<(), String> {
    app.name = capitalize_name(&app.name);
    app.file_hash = app.file_hash.map(|h| {
        if h.is_empty() {
            h
        } else {
            strip_hash_prefix(&h)
        }
    });
    let db = state.db.lock().await;
    db.add_app(&app).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("App added: {} (v{})", app.name, app.version),
        "app",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn update_app(state: State<'_, AppState>, mut app: AppConfig) -> Result<(), String> {
    app.name = capitalize_name(&app.name);
    app.file_hash = app.file_hash.map(|h| {
        if h.is_empty() {
            h
        } else {
            strip_hash_prefix(&h)
        }
    });
    let db = state.db.lock().await;
    db.update_app(&app).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("App updated: {} (v{})", app.name, app.version),
        "app",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn delete_app(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().await;
    // Get app name before deleting
    let app_name = db
        .get_app_by_id(&id)
        .ok()
        .flatten()
        .map(|a| a.name)
        .unwrap_or_else(|| "Unknown".to_string());
    db.delete_app(&id).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("App deleted: {} ({})", app_name, id),
        "app",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn export_apps(
    state: State<'_, AppState>,
    file_path: String,
    app_ids: Option<Vec<String>>,
    fields: Option<Vec<String>>,
) -> Result<(), String> {
    let db = state.db.lock().await;
    let apps = if let Some(ref ids) = app_ids {
        // Export only selected apps
        let all_apps = db.get_apps().map_err(|e| e.to_string())?;
        all_apps
            .into_iter()
            .filter(|a| ids.contains(&a.id))
            .collect()
    } else {
        // Export all apps
        db.get_apps().map_err(|e| e.to_string())?
    };
    drop(db);

    let export_items: Vec<serde_json::Value> = apps
        .into_iter()
        .map(|app| match &fields {
            Some(field_names) => {
                let full: AppExportItem = app.into();
                let mut obj = serde_json::Map::new();
                for field_name in field_names {
                    let value = match field_name.as_str() {
                        "id" => serde_json::json!(full.id),
                        "name" => serde_json::json!(full.name),
                        "version" => serde_json::json!(full.version),
                        "download_url" => serde_json::json!(full.download_url),
                        "description" => serde_json::json!(full.description),
                        "icon_url" => serde_json::json!(full.icon_url),
                        "file_size" => serde_json::json!(full.file_size),
                        "category" => serde_json::json!(full.category),
                        "author" => serde_json::json!(full.author),
                        "homepage_url" => serde_json::json!(full.homepage_url),
                        "file_hash" => serde_json::json!(full.file_hash),
                        "silent_args" => serde_json::json!(full.silent_args),
                        "platform" => serde_json::json!(full.platform),
                        "download_type" => serde_json::json!(full.download_type),
                        "download_dir" => serde_json::json!(full.download_dir),
                        "install_dir" => serde_json::json!(full.install_dir),
                        _ => continue,
                    };
                    obj.insert(field_name.clone(), value);
                }
                serde_json::Value::Object(obj)
            }
            None => {
                let item: AppExportItem = app.into();
                serde_json::to_value(item).unwrap_or(serde_json::Value::Null)
            }
        })
        .collect();

    let export_data = serde_json::json!({
        "version": "1.0.0",
        "exported_at": Utc::now().to_rfc3339(),
        "apps": export_items,
    });

    let json =
        serde_json::to_string_pretty(&export_data).map_err(|e| format!("序列化数据失败: {}", e))?;

    std::fs::write(&file_path, &json).map_err(|e| format!("写入文件失败: {}", e))?;

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Apps exported to: {}", file_path),
        "app",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn import_apps(
    state: State<'_, AppState>,
    file_path: String,
) -> Result<ImportResult, String> {
    let json = std::fs::read_to_string(&file_path).map_err(|e| format!("读取文件失败: {}", e))?;

    let export_data: AppExportData =
        serde_json::from_str(&json).map_err(|e| format!("解析数据失败: {}", e))?;

    let db = state.db.lock().await;
    let mut imported = 0u32;
    let mut updated = 0u32;
    let skipped = 0u32;

    let now = Utc::now().to_rfc3339();
    for item in export_data.apps {
        let mut app_config = item.to_app_config(&now);
        // Capitalize the first letter of the app name
        if let Some(first_char) = app_config.name.chars().next() {
            let capitalized: String =
                first_char.to_uppercase().to_string() + &app_config.name[first_char.len_utf8()..];
            app_config.name = capitalized;
        }
        // Check by name (case-insensitive) — if exists, merge non-empty different fields; otherwise insert
        let existing = db
            .get_app_by_name(&app_config.name)
            .map_err(|e| e.to_string())?;
        if let Some(existing_app) = existing {
            let merged = merge_app_data(&existing_app, &app_config);
            db.update_app(&merged).map_err(|e| e.to_string())?;
            updated += 1;
        } else {
            db.add_app(&app_config).map_err(|e| e.to_string())?;
            imported += 1;
        }
    }
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Apps imported: {} new, {} updated, {} skipped from {}",
            imported, updated, skipped, file_path
        ),
        "app",
    )
    .await;

    Ok(ImportResult {
        imported,
        updated,
        skipped,
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportResult {
    pub imported: u32,
    pub updated: u32,
    pub skipped: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddLocalFileResult {
    pub app_id: String,
    pub task_id: String,
}

/// Add a local file as both an app record and a completed download task.
/// This makes the app immediately available in the Install module.
#[tauri::command]
pub async fn add_local_file_app(
    state: State<'_, AppState>,
    app: AppConfig,
    file_name: String,
    file_size: i64,
) -> Result<AddLocalFileResult, String> {
    let db = state.db.lock().await;

    // 1. Add app to apps table
    db.add_app(&app)
        .map_err(|e| format!("添加应用记录失败: {}", e))?;

    // 2. Add completed download task so it shows up in Install module
    let now = Utc::now().to_rfc3339();
    let task = DownloadTask {
        id: Uuid::new_v4().to_string(),
        app_id: app.id.clone(),
        url: app.download_url.clone(),
        file_name: file_name.clone(),
        file_size,
        downloaded_size: file_size,
        status: "completed".to_string(),
        error_message: None,
        created_at: now.clone(),
        updated_at: now,
    };
    db.add_download_task(&task)
        .map_err(|e| format!("添加下载任务失败: {}", e))?;

    let task_id = task.id.clone();
    let app_id = app.id.clone();

    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Local file app added: {} (v{}), file: {}",
            app.name, app.version, file_name
        ),
        "app",
    )
    .await;

    Ok(AddLocalFileResult { app_id, task_id })
}
