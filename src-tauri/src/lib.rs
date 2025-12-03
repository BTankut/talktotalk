#![allow(unused_imports, dead_code)]

mod audio;
#[cfg(feature = "gui")]
mod commands;
pub mod database;
pub mod models;
mod pipeline;
pub mod cli;

#[cfg(feature = "gui")]
use tauri::Manager;

#[cfg(feature = "gui")]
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
        .invoke_handler(tauri::generate_handler![
            // Health check
            commands::health_check,
            // Project commands
            commands::create_project,
            commands::get_projects,
            commands::get_project,
            commands::delete_project,
            commands::get_segments,
            commands::update_segment,
            commands::get_waveform,
            commands::select_video_file,
            commands::select_output_path,
            // Pipeline commands
            commands::start_pipeline,
            commands::pause_pipeline,
            commands::resume_pipeline,
            commands::cancel_pipeline,
            commands::export_video,
            // Model commands
            commands::get_models,
            commands::get_model_status,
            commands::download_model,
            commands::delete_model,
            commands::load_model,
            commands::unload_model,
            // Settings commands
            commands::get_setting,
            commands::set_setting,
            commands::get_all_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
