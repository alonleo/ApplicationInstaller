use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_custom_languages(
    state: State<'_, AppState>,
) -> Result<Vec<crate::db::models::CustomLanguage>, String> {
    let db = state.db.lock().await;
    db.get_custom_languages()
        .map_err(|e| format!("获取自定义语言失败: {}", e))
}

#[tauri::command]
pub async fn save_custom_language(
    state: State<'_, AppState>,
    code: String,
    name: String,
    data: String,
) -> Result<(), String> {
    let db = state.db.lock().await;
    db.save_custom_language(&code, &name, &data)
        .map_err(|e| format!("保存自定义语言失败: {}", e))
}

#[tauri::command]
pub async fn delete_custom_language(
    state: State<'_, AppState>,
    code: String,
) -> Result<(), String> {
    let db = state.db.lock().await;
    db.delete_custom_language(&code)
        .map_err(|e| format!("删除自定义语言失败: {}", e))
}
