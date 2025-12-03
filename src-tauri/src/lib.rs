mod audio;
mod database;
mod models;

use tracing_subscriber;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // Get app data directory
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");

            // Initialize database
            database::init_database(app_data_dir.clone())
                .expect("Failed to initialize database");

            // Initialize model manager
            let models_dir = app_data_dir.join("models");
            models::ModelManager::init(models_dir.clone())
                .expect("Failed to initialize model manager");

            // Register default models in database
            let rt = tokio::runtime::Runtime::new().expect("Failed to create runtime");
            rt.block_on(async {
                models::ensure_models_registered(&models_dir).await
            }).expect("Failed to register models");

            tracing::info!("TalkToTalk application started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
