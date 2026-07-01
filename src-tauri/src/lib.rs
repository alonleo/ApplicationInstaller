pub mod commands;
pub mod config;
pub mod db;
pub mod download;
pub mod logger;

use db::Database;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub download_manager: Arc<Mutex<download::DownloadManager>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logger::init();

    let db = Database::new().expect("Failed to initialize database");
    let db = Arc::new(Mutex::new(db));

    let download_manager = download::DownloadManager::new(db.clone());
    let download_manager = Arc::new(Mutex::new(download_manager));

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            db,
            download_manager,
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::get_apps,
            commands::app::get_app_by_id,
            commands::app::add_app,
            commands::app::update_app,
            commands::app::delete_app,
            commands::app::export_apps,
            commands::app::import_apps,
            commands::app::add_local_file_app,
            commands::category::get_categories,
            commands::category::add_category,
            commands::category::update_category,
            commands::category::delete_category,
            commands::download::start_download,
            commands::download::pause_download,
            commands::download::resume_download,
            commands::download::cancel_download,
            commands::download::get_download_tasks,
            commands::download::open_download_folder,
            commands::download::open_file,
            commands::download::get_default_downloads_dir,
            commands::download::open_folder,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::update_setting,
            commands::fs::write_text_file,
            commands::fs::read_text_file,
            commands::fs::write_binary_file,
            commands::fs::read_binary_file,
            commands::fs::get_file_size,
            commands::download::get_pending_installable_apps,
            commands::download::refresh_installable_apps,
            commands::download::install_app,
            commands::download::install_apps_batch,
            commands::download::get_installed_apps,
            commands::download::delete_install_tasks,
            commands::download::check_app_in_registry,
            commands::log::get_logs,
            commands::log::clear_logs,
            commands::custom_language::get_custom_languages,
            commands::custom_language::save_custom_language,
            commands::custom_language::delete_custom_language,
            commands::download_type::get_download_types,
            commands::download_type::add_download_type,
            commands::download_type::delete_download_type,
            commands::download_type::update_download_type,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
