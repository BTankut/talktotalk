use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::database::{self, Model, ModelStatus};
use crate::models::{ModelDownloader, ModelInfo, ModelManager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub id: String,
    pub name: String,
    #[serde(rename = "modelType")]
    pub model_type: String,
    #[serde(rename = "filePath")]
    pub file_path: String,
    #[serde(rename = "fileSize")]
    pub file_size: i64,
    pub checksum: Option<String>,
    pub version: String,
    pub status: String,
    #[serde(rename = "downloadProgress")]
    pub download_progress: f64,
}

impl From<Model> for ModelResponse {
    fn from(m: Model) -> Self {
        ModelResponse {
            id: m.id,
            name: m.name,
            model_type: m.model_type,
            file_path: m.file_path,
            file_size: m.file_size,
            checksum: m.checksum,
            version: m.version,
            status: m.status.to_string(),
            download_progress: m.download_progress,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareResponse {
    #[serde(rename = "hasGpu")]
    pub has_gpu: bool,
    #[serde(rename = "gpuName")]
    pub gpu_name: Option<String>,
    #[serde(rename = "gpuVramMb")]
    pub gpu_vram_mb: Option<u64>,
    #[serde(rename = "cpuCores")]
    pub cpu_cores: usize,
    #[serde(rename = "hasAvx2")]
    pub has_avx2: bool,
    #[serde(rename = "availableMemoryMb")]
    pub available_memory_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatusResponse {
    #[serde(rename = "loadedModels")]
    pub loaded_models: Vec<String>,
    #[serde(rename = "memoryUsageMb")]
    pub memory_usage_mb: u64,
    #[serde(rename = "maxMemoryMb")]
    pub max_memory_mb: u64,
    pub hardware: HardwareResponse,
}

#[tauri::command]
pub async fn get_models() -> Result<Vec<ModelResponse>, String> {
    let models = database::models::get_all().map_err(|e| e.to_string())?;
    Ok(models.into_iter().map(ModelResponse::from).collect())
}

#[tauri::command]
pub async fn get_model_status() -> Result<ModelStatusResponse, String> {
    let manager = ModelManager::get().ok_or_else(|| "Model manager not initialized".to_string())?;

    let status = manager.get_model_status();

    Ok(ModelStatusResponse {
        loaded_models: status.loaded_models,
        memory_usage_mb: status.memory_usage_mb,
        max_memory_mb: status.max_memory_mb,
        hardware: HardwareResponse {
            has_gpu: status.hardware.has_gpu,
            gpu_name: status.hardware.gpu_name,
            gpu_vram_mb: status.hardware.gpu_vram_mb,
            cpu_cores: status.hardware.cpu_cores,
            has_avx2: status.hardware.has_avx2,
            available_memory_mb: status.hardware.available_memory_mb,
        },
    })
}

#[derive(Debug, Clone, Serialize)]
struct DownloadProgressEvent {
    #[serde(rename = "modelId")]
    model_id: String,
    #[serde(rename = "downloadedBytes")]
    downloaded_bytes: u64,
    #[serde(rename = "totalBytes")]
    total_bytes: u64,
    #[serde(rename = "progressPercent")]
    progress_percent: f64,
    status: String,
}

#[derive(Debug, Clone, Serialize)]
struct DownloadCompleteEvent {
    #[serde(rename = "modelId")]
    model_id: String,
}

#[tauri::command]
pub async fn download_model(
    model_id: String,
    app_handle: AppHandle,
) -> Result<(), String> {
    let manager = ModelManager::get().ok_or_else(|| "Model manager not initialized".to_string())?;

    // Get model info
    let default_models = ModelInfo::get_default_models();
    let model_info = default_models
        .iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| "Model not found".to_string())?
        .clone();

    let models_dir = manager.models_dir().clone();
    let downloader = ModelDownloader::new(models_dir);

    // Create progress channel
    let (tx, mut rx) = tokio::sync::mpsc::channel::<crate::models::DownloadProgress>(10);

    // Spawn download task
    let _model_id_clone = model_id.clone();
    let app_handle_clone = app_handle.clone();

    tokio::spawn(async move {
        // Forward progress events
        while let Some(progress) = rx.recv().await {
            let _ = app_handle_clone.emit(
                "model:download_progress",
                DownloadProgressEvent {
                    model_id: progress.model_id.clone(),
                    downloaded_bytes: progress.downloaded_bytes,
                    total_bytes: progress.total_bytes,
                    progress_percent: progress.progress_percent,
                    status: match progress.status {
                        crate::models::DownloadStatus::Pending => "pending".to_string(),
                        crate::models::DownloadStatus::Downloading => "downloading".to_string(),
                        crate::models::DownloadStatus::Verifying => "verifying".to_string(),
                        crate::models::DownloadStatus::Completed => "completed".to_string(),
                        crate::models::DownloadStatus::Failed(e) => format!("failed: {}", e),
                    },
                },
            );
        }
    });

    // Start download
    let result = downloader
        .download_model(&model_info, Some(tx))
        .await;

    match result {
        Ok(_) => {
            let _ = app_handle.emit(
                "model:download_complete",
                DownloadCompleteEvent { model_id: model_id.clone() },
            );
            tracing::info!("Model {} downloaded successfully", model_id);
            Ok(())
        }
        Err(e) => {
            let _ = database::models::update_status(&model_id, ModelStatus::Error);
            Err(e.to_string())
        }
    }
}

#[tauri::command]
pub async fn delete_model(model_id: String) -> Result<(), String> {
    let manager = ModelManager::get().ok_or_else(|| "Model manager not initialized".to_string())?;

    // Get model info
    let default_models = ModelInfo::get_default_models();
    let model_info = default_models
        .iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| "Model not found".to_string())?;

    let models_dir = manager.models_dir().clone();
    let downloader = ModelDownloader::new(models_dir);

    downloader
        .delete_model(model_info)
        .map_err(|e| e.to_string())?;

    tracing::info!("Model {} deleted", model_id);
    Ok(())
}

#[tauri::command]
pub async fn load_model(model_type: String) -> Result<(), String> {
    let manager = ModelManager::get().ok_or_else(|| "Model manager not initialized".to_string())?;

    let model_type = crate::models::ModelType::try_from(model_type.as_str())
        .map_err(|e| e.to_string())?;

    manager.load_model(model_type).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn unload_model(model_type: String) -> Result<(), String> {
    let manager = ModelManager::get().ok_or_else(|| "Model manager not initialized".to_string())?;

    let model_type = crate::models::ModelType::try_from(model_type.as_str())
        .map_err(|e| e.to_string())?;

    manager.unload_model(model_type).map_err(|e| e.to_string())?;
    Ok(())
}
