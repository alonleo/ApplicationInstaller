use crate::db::models::SystemModule;
use crate::AppState;
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn get_system_modules(
    state: State<'_, AppState>,
    system_id: String,
) -> Result<Vec<SystemModule>, String> {
    let db = state.db.lock().await;
    db.get_system_modules(&system_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_system_module(
    state: State<'_, AppState>,
    system_id: String,
    name: String,
    path: String,
    icon: Option<String>,
    sort_order: Option<i32>,
) -> Result<SystemModule, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let module = SystemModule {
        id: Uuid::new_v4().to_string(),
        system_id,
        name,
        path,
        icon,
        sort_order: sort_order.unwrap_or(0),
        created_at: now.clone(),
        updated_at: now,
    };

    let db = state.db.lock().await;
    db.add_system_module(&module).map_err(|e| e.to_string())?;
    Ok(module)
}

#[tauri::command]
pub async fn update_system_module(
    state: State<'_, AppState>,
    id: String,
    name: String,
    path: String,
    icon: Option<String>,
    sort_order: Option<i32>,
) -> Result<(), String> {
    let now = chrono::Utc::now().to_rfc3339();
    let db = state.db.lock().await;
    db.update_system_module(
        &id,
        &name,
        &path,
        icon.as_deref(),
        sort_order.unwrap_or(0),
        &now,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_system_module(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().await;
    db.delete_system_module(&id).map_err(|e| e.to_string())
}
