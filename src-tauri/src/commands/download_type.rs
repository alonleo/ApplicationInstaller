use crate::db::models::DownloadType;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_download_types(state: State<'_, AppState>) -> Result<Vec<DownloadType>, String> {
    let db = state.db.lock().await;
    db.get_download_types().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_download_type(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    color: Option<String>,
    install_tool: Option<String>,
    install_args: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().await;
    db.add_download_type(
        &name,
        description.as_deref(),
        color.as_deref(),
        install_tool.as_deref(),
        install_args.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn delete_download_type(state: State<'_, AppState>, name: String) -> Result<(), String> {
    let db = state.db.lock().await;
    db.delete_download_type(&name).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn update_download_type(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    color: Option<String>,
    install_tool: Option<String>,
    install_args: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().await;
    db.update_download_type(
        &name,
        description.as_deref(),
        color.as_deref(),
        install_tool.as_deref(),
        install_args.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
