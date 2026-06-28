use crate::config::AppSettings;
use crate::logger;
use crate::AppState;
use std::collections::HashMap;
use tauri::State;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let db = state.db.lock().await;
    let settings_vec = db.get_settings().map_err(|e| e.to_string())?;

    let map: HashMap<String, String> = settings_vec.into_iter().collect();
    Ok(AppSettings::from_map(&map))
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<(), String> {
    let db = state.db.lock().await;
    let map = settings.to_map();

    for (key, value) in map {
        db.update_setting(&key, &value).map_err(|e| e.to_string())?;
    }
    drop(db);

    // Propagate settings to download manager
    let mut manager = state.download_manager.lock().await;
    if !settings.download_dir.is_empty() {
        manager.set_download_dir(std::path::PathBuf::from(&settings.download_dir));
    }
    manager.set_max_concurrent(settings.max_concurrent_downloads);
    manager.set_speed_limit(settings.download_speed_limit * 1024); // Convert KB/s to bytes/s
    manager.set_download_threads(settings.download_threads);
    drop(manager);

    logger::log_to_db(&state.db, "INFO", "Settings updated", "settings").await;

    Ok(())
}

#[tauri::command]
pub async fn update_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), String> {
    let db = state.db.lock().await;
    db.update_setting(&key, &value).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Setting updated: {} = {}", key, value),
        "settings",
    )
    .await;

    Ok(())
}
