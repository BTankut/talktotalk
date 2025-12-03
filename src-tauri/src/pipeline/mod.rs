pub mod transcribe;
pub mod translate;
pub mod clone;
pub mod sync;
pub mod composite;

pub use transcribe::WhisperSTT;
pub use translate::NLLBTranslator;
pub use clone::XTTSCloner;
pub use sync::Wav2LipSync;
pub use composite::VideoCompositor;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents a transcribed segment with timing information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscribedSegment {
    pub index: usize,
    pub start_time: f64,
    pub end_time: f64,
    pub text: String,
    pub confidence: f32,
    pub speaker_id: Option<i32>,
}

/// Represents a translated segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslatedSegment {
    pub index: usize,
    pub start_time: f64,
    pub end_time: f64,
    pub original_text: String,
    pub translated_text: String,
    pub target_language: String,
}

/// Represents a cloned audio segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClonedAudioSegment {
    pub index: usize,
    pub start_time: f64,
    pub end_time: f64,
    pub audio_path: PathBuf,
    pub duration: f64,
}

/// Represents lip sync data for a segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LipSyncData {
    pub index: usize,
    pub start_frame: u32,
    pub end_frame: u32,
    pub viseme_data: Vec<VisemeFrame>,
}

/// Represents a single viseme frame
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisemeFrame {
    pub frame_number: u32,
    pub viseme_id: u8,
    pub intensity: f32,
}

/// Pipeline configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineConfig {
    pub project_id: String,
    pub source_video_path: PathBuf,
    pub output_dir: PathBuf,
    pub source_language: String,
    pub target_language: String,
    pub whisper_model: String,
    pub quality_preset: QualityPreset,
}

/// Quality presets for different use cases
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
pub enum QualityPreset {
    Fast,       // Lower quality, faster processing
    #[default]
    Balanced,   // Default balance
    Quality,    // Higher quality, slower processing
}

/// Pipeline progress callback type
pub type ProgressCallback = Box<dyn Fn(PipelineProgress) + Send + Sync>;

/// Pipeline progress information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineProgress {
    pub stage: String,
    pub progress: f64,
    pub current_segment: Option<usize>,
    pub total_segments: Option<usize>,
    pub message: String,
}

/// Pipeline error types
#[derive(Debug, thiserror::Error)]
pub enum PipelineError {
    #[error("Model not loaded: {0}")]
    ModelNotLoaded(String),

    #[error("Processing error: {0}")]
    ProcessingError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Audio error: {0}")]
    AudioError(String),

    #[error("Video error: {0}")]
    VideoError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

pub type PipelineResult<T> = Result<T, PipelineError>;
