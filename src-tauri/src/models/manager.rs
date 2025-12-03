use anyhow::{Context, Result};
use once_cell::sync::OnceCell;
use ort::{Environment, ExecutionProvider, GraphOptimizationLevel, Session, SessionBuilder};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use crate::database;

static MODEL_MANAGER: OnceCell<Arc<ModelManager>> = OnceCell::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelType {
    Whisper,
    Nllb,
    Xtts,
    Wav2lip,
}

impl std::fmt::Display for ModelType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelType::Whisper => write!(f, "whisper"),
            ModelType::Nllb => write!(f, "nllb"),
            ModelType::Xtts => write!(f, "xtts"),
            ModelType::Wav2lip => write!(f, "wav2lip"),
        }
    }
}

impl TryFrom<&str> for ModelType {
    type Error = anyhow::Error;

    fn try_from(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "whisper" => Ok(ModelType::Whisper),
            "nllb" => Ok(ModelType::Nllb),
            "xtts" => Ok(ModelType::Xtts),
            "wav2lip" => Ok(ModelType::Wav2lip),
            _ => anyhow::bail!("Unknown model type: {}", s),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub model_type: ModelType,
    pub filename: String,
    pub download_url: String,
    pub file_size: u64,
    pub checksum: String,
    pub version: String,
}

impl ModelInfo {
    pub fn get_default_models() -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "whisper-medium-int8".to_string(),
                name: "Whisper Medium (INT8)".to_string(),
                model_type: ModelType::Whisper,
                filename: "whisper-medium-int8.onnx".to_string(),
                download_url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.bin".to_string(),
                file_size: 1500_000_000, // ~1.5GB
                checksum: "".to_string(),
                version: "1.0".to_string(),
            },
            ModelInfo {
                id: "nllb-200-distilled".to_string(),
                name: "NLLB-200 Distilled".to_string(),
                model_type: ModelType::Nllb,
                filename: "nllb-200-distilled-int8.onnx".to_string(),
                download_url: "https://huggingface.co/facebook/nllb-200-distilled-600M/resolve/main/model.onnx".to_string(),
                file_size: 600_000_000, // ~600MB
                checksum: "".to_string(),
                version: "1.0".to_string(),
            },
            ModelInfo {
                id: "xtts-v2".to_string(),
                name: "XTTS v2".to_string(),
                model_type: ModelType::Xtts,
                filename: "xtts-v2-fp16.onnx".to_string(),
                download_url: "https://huggingface.co/coqui/XTTS-v2/resolve/main/model.pth".to_string(),
                file_size: 2000_000_000, // ~2GB
                checksum: "".to_string(),
                version: "2.0".to_string(),
            },
            ModelInfo {
                id: "wav2lip".to_string(),
                name: "Wav2Lip".to_string(),
                model_type: ModelType::Wav2lip,
                filename: "wav2lip-fp16.onnx".to_string(),
                download_url: "https://github.com/Rudrabha/Wav2Lip/raw/master/checkpoints/wav2lip.pth".to_string(),
                file_size: 500_000_000, // ~500MB
                checksum: "".to_string(),
                version: "1.0".to_string(),
            },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareCapabilities {
    pub has_gpu: bool,
    pub gpu_name: Option<String>,
    pub gpu_vram_mb: Option<u64>,
    pub cpu_cores: usize,
    pub has_avx2: bool,
    pub available_memory_mb: u64,
}

impl HardwareCapabilities {
    pub fn detect() -> Self {
        let cpu_cores = std::thread::available_parallelism()
            .map(|p| p.get())
            .unwrap_or(4);

        // Detect AVX2 support (x86_64 only)
        #[cfg(target_arch = "x86_64")]
        let has_avx2 = is_x86_feature_detected!("avx2");
        #[cfg(not(target_arch = "x86_64"))]
        let has_avx2 = false;

        // Get available system memory
        let available_memory_mb = Self::get_available_memory();

        // Try to detect GPU (placeholder - actual implementation would use CUDA/Metal APIs)
        let (has_gpu, gpu_name, gpu_vram_mb) = Self::detect_gpu();

        HardwareCapabilities {
            has_gpu,
            gpu_name,
            gpu_vram_mb,
            cpu_cores,
            has_avx2,
            available_memory_mb,
        }
    }

    fn get_available_memory() -> u64 {
        // On macOS, use sysctl
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            let output = Command::new("sysctl")
                .args(["-n", "hw.memsize"])
                .output()
                .ok();

            if let Some(output) = output {
                if let Ok(mem_str) = String::from_utf8(output.stdout) {
                    if let Ok(mem_bytes) = mem_str.trim().parse::<u64>() {
                        return mem_bytes / (1024 * 1024);
                    }
                }
            }
        }

        // Default fallback
        8192
    }

    fn detect_gpu() -> (bool, Option<String>, Option<u64>) {
        // On macOS, check for Metal support
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            let output = Command::new("system_profiler")
                .args(["SPDisplaysDataType", "-json"])
                .output()
                .ok();

            if let Some(output) = output {
                if let Ok(json_str) = String::from_utf8(output.stdout) {
                    // Simple check for Apple Silicon GPU
                    if json_str.contains("Apple") {
                        return (true, Some("Apple Silicon GPU".to_string()), Some(8192));
                    }
                }
            }
        }

        (false, None, None)
    }

    pub fn recommended_execution_provider(&self) -> ExecutionProviderType {
        if self.has_gpu {
            #[cfg(target_os = "macos")]
            return ExecutionProviderType::CoreML;

            #[cfg(target_os = "windows")]
            return ExecutionProviderType::DirectML;

            #[cfg(target_os = "linux")]
            return ExecutionProviderType::CUDA;
        }

        ExecutionProviderType::CPU
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionProviderType {
    CPU,
    CUDA,
    CoreML,
    DirectML,
}

pub struct ModelManager {
    models_dir: PathBuf,
    environment: Arc<Environment>,
    loaded_sessions: Mutex<HashMap<ModelType, Arc<Session>>>,
    hardware: HardwareCapabilities,
    memory_usage: Mutex<u64>,
    max_memory_mb: u64,
}

impl ModelManager {
    pub fn init(models_dir: PathBuf) -> Result<Arc<Self>> {
        // Create models directory if it doesn't exist
        std::fs::create_dir_all(&models_dir)?;

        let hardware = HardwareCapabilities::detect();
        tracing::info!("Detected hardware: {:?}", hardware);

        // Get max memory from settings or default to 8GB
        let max_memory_mb = database::settings::get("max_memory_mb")
            .ok()
            .flatten()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8192);

        let environment = Arc::new(
            Environment::builder()
                .with_name("TalkToTalk")
                .with_log_level(ort::LoggingLevel::Warning)
                .build()
                .context("Failed to create ONNX Runtime environment")?,
        );

        let manager = Arc::new(ModelManager {
            models_dir,
            environment,
            loaded_sessions: Mutex::new(HashMap::new()),
            hardware,
            memory_usage: Mutex::new(0),
            max_memory_mb,
        });

        MODEL_MANAGER
            .set(manager.clone())
            .map_err(|_| anyhow::anyhow!("ModelManager already initialized"))?;

        tracing::info!("ModelManager initialized");
        Ok(manager)
    }

    pub fn get() -> Option<Arc<Self>> {
        MODEL_MANAGER.get().cloned()
    }

    pub fn models_dir(&self) -> &PathBuf {
        &self.models_dir
    }

    pub fn hardware(&self) -> &HardwareCapabilities {
        &self.hardware
    }

    pub fn memory_usage(&self) -> u64 {
        *self.memory_usage.lock()
    }

    pub fn is_model_loaded(&self, model_type: ModelType) -> bool {
        self.loaded_sessions.lock().contains_key(&model_type)
    }

    pub fn load_model(&self, model_type: ModelType) -> Result<Arc<Session>> {
        // Check if already loaded
        {
            let sessions = self.loaded_sessions.lock();
            if let Some(session) = sessions.get(&model_type) {
                tracing::debug!("Model {:?} already loaded", model_type);
                return Ok(session.clone());
            }
        }

        // Get model info from database
        let model_info = database::models::get_by_type(&model_type.to_string())
            .context("Failed to query model info")?
            .ok_or_else(|| anyhow::anyhow!("Model {:?} not found in database", model_type))?;

        let model_path = PathBuf::from(&model_info.file_path);
        if !model_path.exists() {
            anyhow::bail!("Model file not found: {:?}", model_path);
        }

        // Estimate memory requirement (rough estimate based on file size)
        let estimated_memory = model_info.file_size as u64 / (1024 * 1024) * 2; // 2x file size for runtime

        // Check if we have enough memory
        let current_usage = self.memory_usage();
        if current_usage + estimated_memory > self.max_memory_mb {
            anyhow::bail!(
                "Not enough memory to load model. Current: {}MB, Required: {}MB, Max: {}MB",
                current_usage,
                estimated_memory,
                self.max_memory_mb
            );
        }

        tracing::info!("Loading model {:?} from {:?}", model_type, model_path);

        // Build session with appropriate execution provider
        let mut builder = SessionBuilder::new(&self.environment)?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .with_intra_threads(self.hardware.cpu_cores as i16)?;

        // Configure execution provider based on hardware
        match self.hardware.recommended_execution_provider() {
            ExecutionProviderType::CoreML => {
                #[cfg(target_os = "macos")]
                {
                    builder = builder.with_execution_providers([ExecutionProvider::CoreML(Default::default())])?;
                }
            }
            ExecutionProviderType::CUDA => {
                builder = builder.with_execution_providers([ExecutionProvider::CUDA(Default::default())])?;
            }
            ExecutionProviderType::DirectML => {
                #[cfg(target_os = "windows")]
                {
                    builder = builder.with_execution_providers([ExecutionProvider::DirectML(Default::default())])?;
                }
            }
            ExecutionProviderType::CPU => {
                // CPU is the default, no additional configuration needed
            }
        }

        let session = builder
            .with_model_from_file(&model_path)
            .context("Failed to load ONNX model")?;

        let session = Arc::new(session);

        // Update memory usage
        *self.memory_usage.lock() += estimated_memory;

        // Store session
        self.loaded_sessions
            .lock()
            .insert(model_type, session.clone());

        tracing::info!(
            "Model {:?} loaded successfully. Memory usage: {}MB",
            model_type,
            self.memory_usage()
        );

        Ok(session)
    }

    pub fn unload_model(&self, model_type: ModelType) -> Result<()> {
        let mut sessions = self.loaded_sessions.lock();

        if let Some(_session) = sessions.remove(&model_type) {
            // Get model info to estimate freed memory
            if let Ok(Some(model_info)) = database::models::get_by_type(&model_type.to_string()) {
                let estimated_memory = model_info.file_size as u64 / (1024 * 1024) * 2;
                let mut usage = self.memory_usage.lock();
                *usage = usage.saturating_sub(estimated_memory);
            }

            tracing::info!(
                "Model {:?} unloaded. Memory usage: {}MB",
                model_type,
                self.memory_usage()
            );
        }

        Ok(())
    }

    pub fn unload_all_models(&self) -> Result<()> {
        let mut sessions = self.loaded_sessions.lock();
        sessions.clear();
        *self.memory_usage.lock() = 0;
        tracing::info!("All models unloaded");
        Ok(())
    }

    pub fn get_session(&self, model_type: ModelType) -> Option<Arc<Session>> {
        self.loaded_sessions.lock().get(&model_type).cloned()
    }

    pub fn get_model_status(&self) -> ModelStatus {
        let sessions = self.loaded_sessions.lock();
        let loaded_models: Vec<String> = sessions.keys().map(|k| k.to_string()).collect();

        ModelStatus {
            loaded_models,
            memory_usage_mb: self.memory_usage(),
            max_memory_mb: self.max_memory_mb,
            hardware: self.hardware.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatus {
    pub loaded_models: Vec<String>,
    pub memory_usage_mb: u64,
    pub max_memory_mb: u64,
    pub hardware: HardwareCapabilities,
}
