use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstallableApp {
    pub task_id: String,
    pub app_id: String,
    pub app_name: String,
    pub app_version: String,
    pub file_name: String,
    pub file_path: String,
    pub file_size: i64,
    pub category: String,
    pub icon_url: Option<String>,
    pub silent_args: Option<String>,
    pub downloaded_at: String,
    pub installed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Installation {
    pub id: String,
    pub task_id: String,
    pub app_id: String,
    pub app_name: String,
    pub file_name: String,
    pub status: String,
    pub error_message: Option<String>,
    pub installed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub id: String,
    pub name: String,
    pub version: String,
    pub download_url: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub file_size: Option<i64>,
    pub category: String,
    pub author: Option<String>,
    pub homepage_url: Option<String>,
    pub file_hash: Option<String>,
    pub silent_args: Option<String>,
    pub platform: String,
    pub download_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_dir: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DownloadTask {
    pub id: String,
    pub app_id: String,
    pub url: String,
    pub file_name: String,
    pub file_size: i64,
    pub downloaded_size: i64,
    pub status: String,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DownloadType {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub install_tool: Option<String>,
    pub install_args: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CustomLanguage {
    pub code: String,
    pub name: String,
    pub data: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub system_type: String,
    pub route_prefix: Option<String>,
    #[serde(default)]
    pub is_builtin: bool,
    pub external_url: Option<String>,
    pub open_mode: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogEntry {
    pub id: i64,
    pub level: String,
    pub message: String,
    pub module: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SystemModule {
    pub id: String,
    pub system_id: String,
    pub name: String,
    pub path: String,
    pub icon: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}
