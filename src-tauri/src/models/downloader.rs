use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::PathBuf;
use tokio::sync::mpsc;

use crate::database::{self, ModelStatus as DbModelStatus};
use super::{ModelInfo, ModelType};

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub model_id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub progress_percent: f64,
    pub status: DownloadStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DownloadStatus {
    Pending,
    Downloading,
    Verifying,
    Completed,
    Failed(String),
}

pub struct ModelDownloader {
    client: Client,
    models_dir: PathBuf,
}

impl ModelDownloader {
    pub fn new(models_dir: PathBuf) -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(3600)) // 1 hour timeout for large models
            .build()
            .expect("Failed to create HTTP client");

        ModelDownloader { client, models_dir }
    }

    pub async fn download_model(
        &self,
        model_info: &ModelInfo,
        progress_sender: Option<mpsc::Sender<DownloadProgress>>,
    ) -> Result<PathBuf> {
        let model_path = self.models_dir.join(&model_info.filename);

        // Check if model already exists
        if model_path.exists() {
            // Verify checksum if available
            if !model_info.checksum.is_empty() {
                if let Ok(existing_checksum) = Self::calculate_checksum(&model_path) {
                    if existing_checksum == model_info.checksum {
                        tracing::info!("Model {} already exists and checksum matches", model_info.id);
                        return Ok(model_path);
                    }
                }
            } else {
                tracing::info!("Model {} already exists", model_info.id);
                return Ok(model_path);
            }
        }

        // Update database status to downloading
        let _ = database::models::update_status(&model_info.id, DbModelStatus::Downloading);

        // Send initial progress
        if let Some(ref sender) = progress_sender {
            let _ = sender
                .send(DownloadProgress {
                    model_id: model_info.id.clone(),
                    downloaded_bytes: 0,
                    total_bytes: model_info.file_size,
                    progress_percent: 0.0,
                    status: DownloadStatus::Downloading,
                })
                .await;
        }

        tracing::info!(
            "Starting download of {} from {}",
            model_info.id,
            model_info.download_url
        );

        // Start download
        let response = self
            .client
            .get(&model_info.download_url)
            .send()
            .await
            .context("Failed to start download")?;

        if !response.status().is_success() {
            let error = format!("Download failed with status: {}", response.status());
            let _ = database::models::update_status(&model_info.id, DbModelStatus::Error);
            anyhow::bail!(error);
        }

        let total_size = response
            .content_length()
            .unwrap_or(model_info.file_size);

        // Create temporary file
        let temp_path = model_path.with_extension("tmp");
        let mut file = std::fs::File::create(&temp_path)
            .context("Failed to create temporary file")?;

        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();
        let mut hasher = Sha256::new();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("Error downloading chunk")?;
            file.write_all(&chunk).context("Failed to write chunk")?;
            hasher.update(&chunk);

            downloaded += chunk.len() as u64;
            let progress_percent = (downloaded as f64 / total_size as f64) * 100.0;

            // Update database progress
            let _ = database::models::update_progress(&model_info.id, progress_percent);

            // Send progress update
            if let Some(ref sender) = progress_sender {
                let _ = sender
                    .send(DownloadProgress {
                        model_id: model_info.id.clone(),
                        downloaded_bytes: downloaded,
                        total_bytes: total_size,
                        progress_percent,
                        status: DownloadStatus::Downloading,
                    })
                    .await;
            }
        }

        file.flush()?;
        drop(file);

        // Verify checksum if provided
        if !model_info.checksum.is_empty() {
            if let Some(ref sender) = progress_sender {
                let _ = sender
                    .send(DownloadProgress {
                        model_id: model_info.id.clone(),
                        downloaded_bytes: downloaded,
                        total_bytes: total_size,
                        progress_percent: 100.0,
                        status: DownloadStatus::Verifying,
                    })
                    .await;
            }

            let calculated_checksum = hex::encode(hasher.finalize());
            if calculated_checksum != model_info.checksum {
                // Delete temp file
                let _ = std::fs::remove_file(&temp_path);
                let _ = database::models::update_status(&model_info.id, DbModelStatus::Error);

                let error = format!(
                    "Checksum mismatch: expected {}, got {}",
                    model_info.checksum, calculated_checksum
                );
                anyhow::bail!(error);
            }
        }

        // Rename temp file to final path
        std::fs::rename(&temp_path, &model_path)
            .context("Failed to rename downloaded file")?;

        // Update database status to ready
        let _ = database::models::update_status(&model_info.id, DbModelStatus::Ready);
        let _ = database::models::update_progress(&model_info.id, 100.0);

        // Send completion progress
        if let Some(ref sender) = progress_sender {
            let _ = sender
                .send(DownloadProgress {
                    model_id: model_info.id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes: total_size,
                    progress_percent: 100.0,
                    status: DownloadStatus::Completed,
                })
                .await;
        }

        tracing::info!("Successfully downloaded {} to {:?}", model_info.id, model_path);
        Ok(model_path)
    }

    pub async fn download_model_with_resume(
        &self,
        model_info: &ModelInfo,
        progress_sender: Option<mpsc::Sender<DownloadProgress>>,
    ) -> Result<PathBuf> {
        let model_path = self.models_dir.join(&model_info.filename);
        let temp_path = model_path.with_extension("tmp");

        // Check for existing partial download
        let start_byte = if temp_path.exists() {
            std::fs::metadata(&temp_path)
                .map(|m| m.len())
                .unwrap_or(0)
        } else {
            0
        };

        // If file is complete or nearly complete, verify it
        if model_path.exists() {
            return self.download_model(model_info, progress_sender).await;
        }

        // Update database status
        let _ = database::models::update_status(&model_info.id, DbModelStatus::Downloading);

        tracing::info!(
            "Resuming download of {} from byte {}",
            model_info.id,
            start_byte
        );

        // Build request with range header
        let mut request = self.client.get(&model_info.download_url);
        if start_byte > 0 {
            request = request.header("Range", format!("bytes={}-", start_byte));
        }

        let response = request.send().await.context("Failed to start download")?;

        // Check if server supports range requests
        let (total_size, actual_start) = if response.status().is_success() {
            if response.status() == reqwest::StatusCode::PARTIAL_CONTENT {
                // Server supports range requests
                (
                    response.content_length().unwrap_or(model_info.file_size - start_byte) + start_byte,
                    start_byte,
                )
            } else {
                // Server doesn't support range, start from beginning
                (response.content_length().unwrap_or(model_info.file_size), 0)
            }
        } else {
            let error = format!("Download failed with status: {}", response.status());
            let _ = database::models::update_status(&model_info.id, DbModelStatus::Error);
            anyhow::bail!(error);
        };

        // Open file for appending or create new
        let mut file = if actual_start > 0 && temp_path.exists() {
            std::fs::OpenOptions::new()
                .append(true)
                .open(&temp_path)
                .context("Failed to open temp file for appending")?
        } else {
            std::fs::File::create(&temp_path)
                .context("Failed to create temporary file")?
        };

        let mut downloaded: u64 = actual_start;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("Error downloading chunk")?;
            file.write_all(&chunk).context("Failed to write chunk")?;

            downloaded += chunk.len() as u64;
            let progress_percent = (downloaded as f64 / total_size as f64) * 100.0;

            // Update database progress
            let _ = database::models::update_progress(&model_info.id, progress_percent);

            // Send progress update
            if let Some(ref sender) = progress_sender {
                let _ = sender
                    .send(DownloadProgress {
                        model_id: model_info.id.clone(),
                        downloaded_bytes: downloaded,
                        total_bytes: total_size,
                        progress_percent,
                        status: DownloadStatus::Downloading,
                    })
                    .await;
            }
        }

        file.flush()?;
        drop(file);

        // Rename temp file to final path
        std::fs::rename(&temp_path, &model_path)
            .context("Failed to rename downloaded file")?;

        // Update database status
        let _ = database::models::update_status(&model_info.id, DbModelStatus::Ready);

        // Send completion
        if let Some(ref sender) = progress_sender {
            let _ = sender
                .send(DownloadProgress {
                    model_id: model_info.id.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes: total_size,
                    progress_percent: 100.0,
                    status: DownloadStatus::Completed,
                })
                .await;
        }

        tracing::info!("Successfully downloaded {} to {:?}", model_info.id, model_path);
        Ok(model_path)
    }

    pub fn delete_model(&self, model_info: &ModelInfo) -> Result<()> {
        let model_path = self.models_dir.join(&model_info.filename);
        let temp_path = model_path.with_extension("tmp");

        // Delete main file
        if model_path.exists() {
            std::fs::remove_file(&model_path)
                .context("Failed to delete model file")?;
        }

        // Delete temp file if exists
        if temp_path.exists() {
            std::fs::remove_file(&temp_path)?;
        }

        // Update database
        let _ = database::models::delete(&model_info.id);

        tracing::info!("Deleted model {}", model_info.id);
        Ok(())
    }

    pub fn calculate_checksum(path: &PathBuf) -> Result<String> {
        let file = std::fs::File::open(path)?;
        let mut reader = std::io::BufReader::new(file);
        let mut hasher = Sha256::new();

        std::io::copy(&mut reader, &mut hasher)?;
        Ok(hex::encode(hasher.finalize()))
    }

    pub fn get_model_path(&self, model_info: &ModelInfo) -> PathBuf {
        self.models_dir.join(&model_info.filename)
    }

    pub fn is_model_downloaded(&self, model_info: &ModelInfo) -> bool {
        let model_path = self.models_dir.join(&model_info.filename);
        model_path.exists()
    }
}

pub async fn ensure_models_registered(models_dir: &PathBuf) -> Result<()> {
    let default_models = ModelInfo::get_default_models();

    for model_info in default_models {
        let model_path = models_dir.join(&model_info.filename);
        let status = if model_path.exists() {
            DbModelStatus::Ready
        } else {
            DbModelStatus::Pending
        };

        let db_model = database::Model {
            id: model_info.id.clone(),
            name: model_info.name.clone(),
            model_type: model_info.model_type.to_string(),
            file_path: model_path.to_string_lossy().to_string(),
            file_size: model_info.file_size as i64,
            checksum: Some(model_info.checksum.clone()),
            version: model_info.version.clone(),
            status,
            download_progress: if model_path.exists() { 100.0 } else { 0.0 },
        };

        // Only create if not exists
        if database::models::get(&model_info.id)?.is_none() {
            database::models::create(&db_model)?;
        }
    }

    Ok(())
}
