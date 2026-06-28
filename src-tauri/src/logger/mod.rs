use crate::db::Database;
use std::sync::Arc;
use tokio::sync::Mutex;

pub fn init() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        .init();

    log::info!("Application Installer started");
}

/// Log a message to both the console and the database
pub async fn log_to_db(db: &Arc<Mutex<Database>>, level: &str, message: &str, module: &str) {
    // Log to console
    match level {
        "ERROR" => log::error!("[{}] {}", module, message),
        "WARN" => log::warn!("[{}] {}", module, message),
        "DEBUG" => log::debug!("[{}] {}", module, message),
        _ => log::info!("[{}] {}", module, message),
    }

    // Log to database - clone what we need and spawn
    let db = db.clone();
    let level = level.to_string();
    let message = message.to_string();
    let module = module.to_string();
    tokio::spawn(async move {
        let db = db.lock().await;
        let _ = db.add_log(&level, &message, &module);
    });
}
