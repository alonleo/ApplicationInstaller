use crate::db::models::Category;
use crate::logger;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_categories(state: State<'_, AppState>) -> Result<Vec<Category>, String> {
    let db = state.db.lock().await;
    db.get_categories().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_category(state: State<'_, AppState>, category: Category) -> Result<(), String> {
    let db = state.db.lock().await;
    db.add_category(&category).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Category added: {}", category.name),
        "category",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn update_category(state: State<'_, AppState>, category: Category) -> Result<(), String> {
    let db = state.db.lock().await;
    db.update_category(&category).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Category updated: {}", category.name),
        "category",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn delete_category(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().await;
    db.delete_category(&id).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Category deleted: {}", id),
        "category",
    )
    .await;

    Ok(())
}
