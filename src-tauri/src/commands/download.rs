use crate::commands::install_helpers;
use crate::db::models::{DownloadTask, InstallableApp};
use crate::logger;
use crate::AppState;
use chrono::Utc;
use std::path::{Path, PathBuf};
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn get_download_tasks(state: State<'_, AppState>) -> Result<Vec<DownloadTask>, String> {
    let db = state.db.lock().await;
    db.get_download_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn start_download(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    app_id: String,
    url: String,
    file_name: String,
) -> Result<DownloadTask, String> {
    let db = state.db.lock().await;

    // Try to get the app's configured file size for initial display
    let initial_file_size = db
        .get_app_by_id(&app_id)
        .ok()
        .flatten()
        .and_then(|a| a.file_size)
        .unwrap_or(0);

    let task = DownloadTask {
        id: Uuid::new_v4().to_string(),
        app_id,
        url: url.clone(),
        file_name: file_name.clone(),
        file_size: initial_file_size,
        downloaded_size: 0,
        status: "downloading".to_string(),
        error_message: None,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };

    db.add_download_task(&task).map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Starting download: {} from {}", file_name, url),
        "download",
    )
    .await;

    let mut manager = state.download_manager.lock().await;
    manager
        .start_download(task.id.clone(), url, file_name, app_handle)
        .await?;

    Ok(task)
}

#[tauri::command]
pub async fn pause_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    let mut manager = state.download_manager.lock().await;
    manager.pause_download(&task_id).await?;

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Download paused: {}", task_id),
        "download",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn resume_download(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    task_id: String,
) -> Result<(), String> {
    let db = state.db.lock().await;
    let tasks = db.get_download_tasks().map_err(|e| e.to_string())?;
    let task = tasks
        .iter()
        .find(|t| t.id == task_id)
        .ok_or("Task not found")?;

    let url = task.url.clone();
    let file_name = task.file_name.clone();
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Resuming download: {}", task_id),
        "download",
    )
    .await;

    let mut manager = state.download_manager.lock().await;
    manager
        .start_download(task_id, url, file_name, app_handle)
        .await?;

    Ok(())
}

#[tauri::command]
pub async fn cancel_download(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    let mut manager = state.download_manager.lock().await;
    manager.cancel_download(&task_id).await?;

    let db = state.db.lock().await;
    // Delete related installation records first to satisfy foreign key constraint
    db.delete_installation_by_task_id(&task_id)
        .map_err(|e| e.to_string())?;
    db.delete_download_task(&task_id)
        .map_err(|e| e.to_string())?;
    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Download cancelled: {}", task_id),
        "download",
    )
    .await;

    Ok(())
}

#[tauri::command]
pub async fn cancel_all_downloads(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let mut manager = state.download_manager.lock().await;
    let ids = manager.cancel_all_downloads().await;
    drop(manager);

    if !ids.is_empty() {
        let db = state.db.lock().await;
        for id in &ids {
            let _ = db.delete_installation_by_task_id(id);
            let _ = db.delete_download_task(id);
        }
        drop(db);

        logger::log_to_db(
            &state.db,
            "INFO",
            &format!("All downloads cancelled on exit: {} tasks", ids.len()),
            "download",
        )
        .await;
    }

    Ok(ids)
}

#[tauri::command]
pub async fn pause_all_downloads(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let mut manager = state.download_manager.lock().await;
    let ids = manager.pause_all_downloads().await;
    drop(manager);

    if !ids.is_empty() {
        let db = state.db.lock().await;
        for id in &ids {
            let _ = db.update_download_task_status(id, "paused");
        }
        drop(db);

        logger::log_to_db(
            &state.db,
            "INFO",
            &format!("All downloads paused on exit: {} tasks", ids.len()),
            "download",
        )
        .await;
    }

    Ok(ids)
}

#[tauri::command]
pub async fn open_download_folder(state: State<'_, AppState>) -> Result<String, String> {
    let manager = state.download_manager.lock().await;
    let path = manager.get_download_dir().to_string_lossy().to_string();
    drop(manager);

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(path)
}

#[tauri::command]
pub fn get_default_downloads_dir() -> String {
    dirs::download_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn open_file(state: State<'_, AppState>, file_name: String) -> Result<(), String> {
    let manager = state.download_manager.lock().await;
    let file_path = manager.get_download_dir().join(&file_name);
    drop(manager);

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg("/select,")
            .arg(&file_path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(&file_path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(file_path.parent().unwrap_or(std::path::Path::new(".")))
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

// ===================================================================
// Install commands
// ===================================================================

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct DeleteInstallTaskResult {
    pub deleted_count: usize,
    pub file_deleted_count: usize,
    pub failed_count: usize,
}

#[tauri::command]
pub async fn get_pending_installable_apps(
    state: State<'_, AppState>,
) -> Result<Vec<InstallableApp>, String> {
    let db = state.db.lock().await;
    let mut apps = db
        .get_pending_installable_apps()
        .map_err(|e| e.to_string())?;
    drop(db);

    let manager = state.download_manager.lock().await;
    let download_dir = manager.get_download_dir().clone();
    drop(manager);

    // Fill in the file_path for each app
    for app in &mut apps {
        app.file_path = download_dir
            .join(&app.file_name)
            .to_string_lossy()
            .to_string();
    }

    Ok(apps)
}

/// Scan the download directory for files, create/update download tasks for items found on disk,
/// and return the updated list of installable apps.
#[tauri::command]
pub async fn refresh_installable_apps(
    state: State<'_, AppState>,
) -> Result<Vec<InstallableApp>, String> {
    // Get download dir
    let manager = state.download_manager.lock().await;
    let download_dir = manager.get_download_dir().clone();
    drop(manager);

    // Scan directory for files (non-recursive, skip .part. and .tmp files)
    let mut files_on_disk: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&download_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                if !name.contains(".part.") && !name.ends_with(".tmp") {
                    files_on_disk.push(name);
                }
            }
        }
    }

    // Process files: create or update download tasks
    let mut created_or_updated = 0;
    {
        let db = state.db.lock().await;
        let all_apps = db.get_apps().map_err(|e| e.to_string())?;

        for file_name in &files_on_disk {
            // Check if a task with this file_name already exists
            if let Ok(Some(task)) = db.get_download_task_by_filename(file_name) {
                if task.status != "completed" {
                    let _ = db.update_download_task_status(&task.id, "completed");
                    created_or_updated += 1;
                }
            } else {
                // No task found, try to find a matching app
                let stem = std::path::Path::new(file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();

                for app in &all_apps {
                    let app_name_lower = app.name.to_lowercase();
                    // Match if the filename stem contains the app name or vice versa
                    if stem.contains(&app_name_lower) || app_name_lower.contains(&stem) {
                        let task = crate::db::models::DownloadTask {
                            id: uuid::Uuid::new_v4().to_string(),
                            app_id: app.id.clone(),
                            url: app.download_url.clone(),
                            file_name: file_name.clone(),
                            file_size: 0,
                            downloaded_size: 0,
                            status: "completed".to_string(),
                            error_message: None,
                            created_at: chrono::Utc::now().to_rfc3339(),
                            updated_at: chrono::Utc::now().to_rfc3339(),
                        };
                        let _ = db.add_download_task(&task);
                        created_or_updated += 1;
                        break;
                    }
                }
            }
        }
    } // drop db lock

    crate::logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Refreshed installable apps: {} files found, {} tasks created/updated",
            files_on_disk.len(),
            created_or_updated
        ),
        "install",
    )
    .await;

    // Fetch the updated installable apps list
    let db = state.db.lock().await;
    let mut apps = db
        .get_pending_installable_apps()
        .map_err(|e| e.to_string())?;
    drop(db);

    // Fill in file paths
    let manager = state.download_manager.lock().await;
    let download_dir = manager.get_download_dir().clone();
    drop(manager);

    for app in &mut apps {
        app.file_path = download_dir
            .join(&app.file_name)
            .to_string_lossy()
            .to_string();
    }

    Ok(apps)
}

#[tauri::command]
pub async fn install_app(
    state: State<'_, AppState>,
    task_id: String,
    app_id: String,
    app_name: String,
    file_name: String,
    silent_args: Option<String>,
    create_shortcut: bool,
    add_to_path: bool,
) -> Result<String, String> {
    let db = state.db.lock().await;

    let installation = crate::db::models::Installation {
        id: Uuid::new_v4().to_string(),
        task_id: task_id.clone(),
        app_id: app_id.clone(),
        app_name: app_name.clone(),
        file_name: file_name.clone(),
        status: "installing".to_string(),
        error_message: None,
        installed_at: None,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };

    db.add_installation(&installation)
        .map_err(|e| e.to_string())?;
    let installation_id = installation.id.clone();
    drop(db);

    // Get the download directory to find the file
    let manager = state.download_manager.lock().await;
    let download_dir = manager.get_download_dir().clone();
    drop(manager);
    let file_path = download_dir.join(&file_name);

    // Get the install directory from settings or use default
    let install_dir = {
        let db = state.db.lock().await;
        let settings = db.get_settings().unwrap_or_default();
        let dir_map: std::collections::HashMap<String, String> = settings.into_iter().collect();
        let dir = dir_map.get("install_dir").cloned().unwrap_or_default();
        if dir.is_empty() {
            download_dir
                .parent()
                .unwrap_or(&download_dir)
                .join("installed")
                .join(&app_name)
        } else {
            PathBuf::from(&dir).join(&app_name)
        }
    };

    // Log the installation attempt
    logger::log_to_db(
        &state.db,
        "INFO",
        &format!("Installing: {} (file: {:?})", app_name, file_path),
        "install",
    )
    .await;

    let app_name_clone = app_name.clone();
    let file_path_clone = file_path.clone();
    let inst_id = installation_id.clone();

    // Look up the download type's install tool/args
    let (install_tool, install_args) = {
        let db = state.db.lock().await;
        let info = get_install_tool_info(&db, &app_id);
        drop(db);
        info
    };

    let needs_registry_check =
        install_tool.is_none() && !install_helpers::is_compressed_file(&file_name);

    tokio::task::spawn_blocking(move || -> Result<String, String> {
        // If an install tool is configured, use it directly
        if let Some(ref tool) = install_tool {
            let mut cmd = std::process::Command::new(tool);
            if let Some(ref args) = install_args {
                for arg in args.split_whitespace() {
                    if !arg.is_empty() {
                        cmd.arg(arg);
                    }
                }
            }
            cmd.arg(&file_path_clone);

            log::info!(
                "Running install tool: {} {:?} {:?}",
                tool,
                install_args.as_deref().unwrap_or(""),
                file_path_clone
            );

            let output = cmd
                .output()
                .map_err(|e| format!("执行安装工具失败: {}", e))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("安装工具执行失败: {}", stderr));
            }

            if create_shortcut {
                install_helpers::create_desktop_shortcut(&app_name_clone, &file_path_clone)?;
            }

            Ok(inst_id)
        // Check if the file is a compressed archive
        } else if install_helpers::is_compressed_file(&file_name) {
            // Extract the archive
            log::info!(
                "Extracting compressed file: {:?} to {:?}",
                file_path_clone,
                install_dir
            );
            install_helpers::extract_archive(&file_path_clone, &install_dir)?;

            // If create_shortcut is requested, find the extracted executable
            if create_shortcut {
                let exe = find_executable_in_dir(&install_dir, &app_name_clone);
                if let Some(exe_path) = exe {
                    install_helpers::create_desktop_shortcut(&app_name_clone, &exe_path)?;
                } else {
                    log::warn!(
                        "No executable found in extracted directory: {:?}",
                        install_dir
                    );
                }
            }

            // If add_to_path is requested
            if add_to_path {
                install_helpers::add_to_user_path(&install_dir)?;
            }

            Ok(inst_id)
        } else {
            // Launch the installer (exe, msi, etc.) with elevated privileges.
            // run_elevated now uses -Wait, so this blocks until the installer completes.
            log::info!(
                "Launching installer: {:?} (exists: {})",
                file_path_clone,
                file_path_clone.exists()
            );
            install_helpers::run_elevated(&file_path_clone, silent_args.as_deref())?;
            log::info!("Installer completed for: {:?}", file_path_clone);

            // Don't create shortcut to the installer file; the installer itself
            // usually creates shortcuts. Creating a shortcut to the downloaded
            // installer would be confusing.

            Ok(inst_id)
        }
    })
    .await
    .map_err(|e| format!("安装任务执行失败: {}", e))?
    .map_err(|e| e)?;

    // After installer completes, verify via registry (Windows only)
    let registry_verified = if needs_registry_check {
        let app_name_check = app_name.clone();
        tokio::task::spawn_blocking(move || {
            install_helpers::check_app_installed_via_registry(&app_name_check).unwrap_or(false)
        })
        .await
        .unwrap_or(false)
    } else {
        // Compressed files and install_tool: skip registry verification
        true
    };

    // Mark as completed with verification result
    {
        let db = state.db.lock().await;
        db.mark_installation_completed(&installation_id)
            .map_err(|e| e.to_string())?;
        if !registry_verified {
            // Installer ran but registry verification didn't find the app.
            // Log a warning but keep status as 'completed' since the installer
            // itself exited successfully.
            log::warn!(
                "Installer completed but no registry entry found for {}",
                app_name
            );
        } else {
            log::info!("Installation verified via registry: {}", app_name);
        }
    }

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Installation {}: {} (registry_verified={})",
            if registry_verified {
                "completed"
            } else {
                "finished (unverified)"
            },
            app_name,
            registry_verified
        ),
        "install",
    )
    .await;

    Ok(installation_id)
}

/// Try to find an executable file in the given directory (recursive).
/// Priority 1: find .exe files whose name matches the app name.
/// Priority 2: find the largest .exe file in the directory tree.
fn find_executable_in_dir(dir: &Path, app_name: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }

    let mut name_matches: Vec<(PathBuf, u64)> = Vec::new();
    let mut all_executables: Vec<(PathBuf, u64)> = Vec::new();
    let mut dirs_to_visit = vec![dir.to_path_buf()];
    let app_lower = app_name.to_lowercase();

    while let Some(current_dir) = dirs_to_visit.pop() {
        if let Ok(entries) = std::fs::read_dir(&current_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs_to_visit.push(path);
                } else if path.is_file() {
                    let name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .map(|s| s.to_lowercase())
                        .unwrap_or_default();
                    #[cfg(target_os = "windows")]
                    let is_exe = {
                        name.ends_with(".exe")
                            || name.ends_with(".msi")
                            || name.ends_with(".bat")
                            || name.ends_with(".cmd")
                    };
                    #[cfg(not(target_os = "windows"))]
                    let is_exe = {
                        name.ends_with(".appimage")
                            || name.ends_with(".sh")
                            || name.ends_with(".run")
                    };

                    if is_exe {
                        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                        all_executables.push((path.clone(), size));

                        // Check if the filename (without extension) matches the app name
                        let file_stem = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .map(|s| s.to_lowercase())
                            .unwrap_or_default();
                        if file_stem.contains(&app_lower) || app_lower.contains(&file_stem) {
                            name_matches.push((path.clone(), size));
                        }
                    }
                }
            }
        }
    }

    // Priority 1: Return the largest .exe that matches the app name
    if !name_matches.is_empty() {
        name_matches.sort_by(|a, b| b.1.cmp(&a.1));
        return Some(name_matches[0].0.clone());
    }

    // Priority 2: Return the largest .exe overall
    if !all_executables.is_empty() {
        all_executables.sort_by(|a, b| b.1.cmp(&a.1));
        return Some(all_executables[0].0.clone());
    }

    None
}

/// Look up the install tool and arguments configured for an app's download type.
fn get_install_tool_info(
    db: &crate::db::Database,
    app_id: &str,
) -> (Option<String>, Option<String>) {
    if let Ok(Some(app)) = db.get_app_by_id(app_id) {
        if let Some(ref dt_name) = app.download_type {
            if let Ok(types) = db.get_download_types() {
                for dt in types {
                    if &dt.name == dt_name {
                        return (dt.install_tool, dt.install_args);
                    }
                }
            }
        }
    }
    (None, None)
}

#[tauri::command]
pub async fn install_apps_batch(
    state: State<'_, AppState>,
    apps: Vec<InstallableApp>,
    create_shortcut: bool,
    add_to_path: bool,
) -> Result<Vec<String>, String> {
    let mut results = Vec::new();

    for app in &apps {
        match install_app_internal(&state, app, create_shortcut, add_to_path).await {
            Ok(id) => results.push(id),
            Err(e) => {
                logger::log_to_db(
                    &state.db,
                    "ERROR",
                    &format!("Failed to install {}: {}", app.app_name, e),
                    "install",
                )
                .await;
            }
        }
    }

    Ok(results)
}

async fn install_app_internal(
    state: &State<'_, AppState>,
    app: &InstallableApp,
    create_shortcut: bool,
    add_to_path: bool,
) -> Result<String, String> {
    let db = state.db.lock().await;

    let installation = crate::db::models::Installation {
        id: Uuid::new_v4().to_string(),
        task_id: app.task_id.clone(),
        app_id: app.app_id.clone(),
        app_name: app.app_name.clone(),
        file_name: app.file_name.clone(),
        status: "installing".to_string(),
        error_message: None,
        installed_at: None,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    };

    db.add_installation(&installation)
        .map_err(|e| e.to_string())?;
    let installation_id = installation.id.clone();
    let file_path = PathBuf::from(&app.file_path);
    let app_name_clone = app.app_name.clone();
    let silent_args = app.silent_args.clone();
    let file_name_clone = app.file_name.clone();
    drop(db);

    // Get install directory
    let install_dir = {
        let db = state.db.lock().await;
        let settings = db.get_settings().unwrap_or_default();
        let dir_map: std::collections::HashMap<String, String> = settings.into_iter().collect();
        let dir = dir_map.get("install_dir").cloned().unwrap_or_default();
        if dir.is_empty() {
            file_path
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .join("installed")
                .join(&app_name_clone)
        } else {
            PathBuf::from(&dir).join(&app_name_clone)
        }
    };

    // Look up the download type's install tool/args
    let (install_tool, install_args) = {
        let db = state.db.lock().await;
        let info = get_install_tool_info(&db, &app.app_id);
        drop(db);
        info
    };

    let inst_id = installation_id.clone();
    let app_name_clone2 = app_name_clone.clone();

    let needs_registry_check =
        install_tool.is_none() && !install_helpers::is_compressed_file(&file_name_clone);

    tokio::task::spawn_blocking(move || -> Result<String, String> {
        // If an install tool is configured, use it directly
        if let Some(ref tool) = install_tool {
            let mut cmd = std::process::Command::new(tool);
            if let Some(ref args) = install_args {
                for arg in args.split_whitespace() {
                    if !arg.is_empty() {
                        cmd.arg(arg);
                    }
                }
            }
            cmd.arg(&file_path);

            log::info!(
                "Running install tool: {} {:?} {:?}",
                tool,
                install_args.as_deref().unwrap_or(""),
                file_path
            );

            let output = cmd
                .output()
                .map_err(|e| format!("执行安装工具失败: {}", e))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("安装工具执行失败: {}", stderr));
            }

            if create_shortcut {
                install_helpers::create_desktop_shortcut(&app_name_clone, &file_path)?;
            }

            Ok(inst_id)
        } else if install_helpers::is_compressed_file(&file_name_clone) {
            install_helpers::extract_archive(&file_path, &install_dir)?;

            if create_shortcut {
                let exe = find_executable_in_dir(&install_dir, &app_name_clone);
                if let Some(exe_path) = exe {
                    install_helpers::create_desktop_shortcut(&app_name_clone, &exe_path)?;
                }
            }

            if add_to_path {
                install_helpers::add_to_user_path(&install_dir)?;
            }

            Ok(inst_id)
        } else {
            // Launch the installer (exe, msi, etc.) with elevated privileges.
            // run_elevated now uses -Wait, so this blocks until the installer completes.
            log::info!(
                "Launching installer: {:?} (exists: {})",
                file_path,
                file_path.exists()
            );
            install_helpers::run_elevated(&file_path, silent_args.as_deref())?;
            log::info!("Installer completed for: {:?}", file_path);

            // Don't create shortcut to the installer file
            Ok(inst_id)
        }
    })
    .await
    .map_err(|e| format!("安装任务执行失败: {}", e))?
    .map_err(|e| e)?;

    // After installer completes, verify via registry (Windows only)
    let registry_verified = if needs_registry_check {
        let app_name_check = app_name_clone2.clone();
        tokio::task::spawn_blocking(move || {
            install_helpers::check_app_installed_via_registry(&app_name_check).unwrap_or(false)
        })
        .await
        .unwrap_or(false)
    } else {
        true
    };

    // Mark as completed with verification result
    {
        let db = state.db.lock().await;
        db.mark_installation_completed(&installation_id)
            .map_err(|e| e.to_string())?;
        if !registry_verified {
            log::warn!(
                "Installer completed but no registry entry found for {}",
                app_name_clone2
            );
        } else {
            log::info!("Installation verified via registry: {}", app_name_clone2);
        }
    }

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Installation {}: {} (registry_verified={})",
            if registry_verified {
                "completed"
            } else {
                "finished (unverified)"
            },
            app_name_clone2,
            registry_verified
        ),
        "install",
    )
    .await;

    Ok(installation_id)
}

#[tauri::command]
pub async fn get_installed_apps(
    state: State<'_, AppState>,
) -> Result<Vec<crate::db::models::Installation>, String> {
    let db = state.db.lock().await;
    db.get_installed_apps().map_err(|e| e.to_string())
}

/// Check if an application is installed by searching the Windows registry.
///
/// This is exposed as a Tauri command so the frontend can verify installation status
/// by looking up the application name in the standard uninstall registry locations.
#[tauri::command]
pub async fn check_app_in_registry(app_name: String) -> Result<bool, String> {
    install_helpers::check_app_installed_via_registry(&app_name)
}

/// Delete completed install tasks (download task records) and optionally their files.
#[tauri::command]
pub async fn delete_install_tasks(
    state: State<'_, AppState>,
    task_ids: Vec<String>,
    file_names: Vec<String>,
    delete_files: bool,
) -> Result<DeleteInstallTaskResult, String> {
    let manager = state.download_manager.lock().await;
    let download_dir = manager.get_download_dir().clone();
    drop(manager);

    let db = state.db.lock().await;
    let mut deleted_count = 0usize;
    let mut file_deleted_count = 0usize;
    let mut failed_count = 0usize;

    for (i, task_id) in task_ids.iter().enumerate() {
        // First delete any related installation records (to satisfy FK constraints)
        let _ = db.delete_installation_by_task_id(task_id);

        // Delete the download task from database
        match db.delete_download_task(task_id) {
            Ok(_) => {
                deleted_count += 1;
            }
            Err(e) => {
                log::error!("Failed to delete download task {}: {}", task_id, e);
                failed_count += 1;
                continue;
            }
        }

        if delete_files {
            if let Some(file_name) = file_names.get(i) {
                if !file_name.is_empty() {
                    let file_path = download_dir.join(file_name);
                    if file_path.exists() {
                        match std::fs::remove_file(&file_path) {
                            Ok(_) => {
                                file_deleted_count += 1;
                                log::info!("Deleted file: {:?}", file_path);
                            }
                            Err(e) => {
                                log::warn!("Failed to delete file {:?}: {}", file_path, e);
                            }
                        }
                    }

                    // Also try to clean up any part files from segmented downloads
                    let dir = file_path.parent().unwrap_or(&download_dir);
                    let stem = file_path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if !stem.is_empty() {
                        for entry in std::fs::read_dir(dir).ok().into_iter().flatten() {
                            if let Ok(entry) = entry {
                                let name = entry.file_name().to_string_lossy().to_string();
                                if name.starts_with(&stem) && name.contains(".part.") {
                                    std::fs::remove_file(entry.path()).ok();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    drop(db);

    logger::log_to_db(
        &state.db,
        "INFO",
        &format!(
            "Install tasks deleted: {} tasks, {} files, {} failed",
            deleted_count, file_deleted_count, failed_count
        ),
        "install",
    )
    .await;

    Ok(DeleteInstallTaskResult {
        deleted_count,
        file_deleted_count,
        failed_count,
    })
}
