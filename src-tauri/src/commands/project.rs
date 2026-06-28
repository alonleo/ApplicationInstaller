use crate::db::models::Project;
use crate::AppState;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn get_projects(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    let db = state.db.lock().await;
    db.get_projects().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_project(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    icon: Option<String>,
    system_type: Option<String>,
    route_prefix: Option<String>,
    is_builtin: Option<bool>,
    external_url: Option<String>,
    open_mode: Option<String>,
) -> Result<Project, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        icon,
        system_type: system_type.unwrap_or_else(|| "project".to_string()),
        route_prefix,
        is_builtin: is_builtin.unwrap_or(false),
        external_url,
        open_mode: open_mode.unwrap_or_else(|| "internal".to_string()),
        created_at: now.clone(),
        updated_at: now,
    };

    let db = state.db.lock().await;
    db.add_project(&project).map_err(|e| e.to_string())?;
    Ok(project)
}

#[tauri::command]
pub async fn update_project(
    state: State<'_, AppState>,
    id: String,
    name: String,
    description: Option<String>,
    icon: Option<String>,
    system_type: Option<String>,
    route_prefix: Option<String>,
    is_builtin: Option<bool>,
    external_url: Option<String>,
    open_mode: Option<String>,
) -> Result<(), String> {
    let now = chrono::Utc::now().to_rfc3339();
    let db = state.db.lock().await;
    db.update_project(
        &id,
        &name,
        description.as_deref(),
        icon.as_deref(),
        &system_type.unwrap_or_else(|| "project".to_string()),
        route_prefix.as_deref(),
        is_builtin.unwrap_or(false),
        external_url.as_deref(),
        &open_mode.unwrap_or_else(|| "internal".to_string()),
        &now,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_project(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().await;
    db.delete_project(&id).map_err(|e| e.to_string())
}
