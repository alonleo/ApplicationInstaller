use crate::db::models::LogEntry;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_logs(state: State<'_, AppState>, limit: Option<i64>) -> Result<Vec<LogEntry>, String> {
    let db = state.db.lock().await;
    db.get_logs(limit.unwrap_or(100)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clear_logs(state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().await;
    db.clear_logs().map_err(|e| e.to_string())
}
