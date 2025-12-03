use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::Mutex;

use crate::models::ModelManager;
use super::{PipelineError, PipelineProgress, PipelineResult, TranscribedSegment};

/// Whisper Speech-to-Text module using ONNX Runtime
pub struct WhisperSTT {
    models_dir: PathBuf,
    sample_rate: u32,
    chunk_duration: f64,
    is_loaded: Arc<Mutex<bool>>,
}

impl WhisperSTT {
    /// Create a new WhisperSTT instance
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            sample_rate: 16000,
            chunk_duration: 30.0, // Whisper's max chunk size
            is_loaded: Arc::new(Mutex::new(false)),
        }
    }

    /// Load the Whisper model
    pub fn load_model(&self, model_name: &str) -> PipelineResult<()> {
        let model_path = self.models_dir.join(format!("{}.onnx", model_name));

        if !model_path.exists() {
            return Err(PipelineError::ModelNotLoaded(
                format!("Whisper model not found: {}", model_path.display())
            ));
        }

        // In production, we would load the ONNX model here
        // For now, we mark as loaded for the pipeline to work
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = true;

        tracing::info!("Whisper model loaded: {}", model_name);
        Ok(())
    }

    /// Unload the model to free memory
    pub fn unload_model(&self) -> PipelineResult<()> {
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = false;
        tracing::info!("Whisper model unloaded");
        Ok(())
    }

    /// Transcribe audio file to text segments
    pub async fn transcribe<F>(
        &self,
        audio_path: &Path,
        source_language: Option<&str>,
        progress_callback: Option<F>,
    ) -> PipelineResult<Vec<TranscribedSegment>>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("Whisper model not loaded".to_string()));
        }

        if !audio_path.exists() {
            return Err(PipelineError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Audio file not found: {}", audio_path.display()),
            )));
        }

        // Get audio duration
        let duration = self.get_audio_duration(audio_path)?;
        let num_chunks = (duration / self.chunk_duration).ceil() as usize;

        let mut segments = Vec::new();
        let mut segment_index = 0;

        for chunk_idx in 0..num_chunks {
            let chunk_start = chunk_idx as f64 * self.chunk_duration;
            let chunk_end = ((chunk_idx + 1) as f64 * self.chunk_duration).min(duration);

            // Report progress
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "transcribing".to_string(),
                    progress: (chunk_idx as f64 / num_chunks as f64) * 100.0,
                    current_segment: Some(chunk_idx),
                    total_segments: Some(num_chunks),
                    message: format!("Transcribing chunk {}/{}", chunk_idx + 1, num_chunks),
                });
            }

            // Process chunk (placeholder - actual ONNX inference would happen here)
            let chunk_segments = self.process_audio_chunk(
                audio_path,
                chunk_start,
                chunk_end,
                &mut segment_index,
                source_language,
            ).await?;

            segments.extend(chunk_segments);

            // Small delay to simulate processing
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        // Final progress update
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "transcribing".to_string(),
                progress: 100.0,
                current_segment: Some(segments.len()),
                total_segments: Some(segments.len()),
                message: format!("Transcription complete: {} segments", segments.len()),
            });
        }

        Ok(segments)
    }

    /// Process a single audio chunk
    async fn process_audio_chunk(
        &self,
        _audio_path: &Path,
        start_time: f64,
        end_time: f64,
        segment_index: &mut usize,
        _source_language: Option<&str>,
    ) -> PipelineResult<Vec<TranscribedSegment>> {
        // In production, this would:
        // 1. Extract audio chunk
        // 2. Convert to mel spectrogram
        // 3. Run ONNX inference
        // 4. Decode tokens to text
        // 5. Parse timestamps

        // For now, create placeholder segments
        let segment_duration = 5.0;
        let num_segments = ((end_time - start_time) / segment_duration).ceil() as usize;

        let mut segments = Vec::new();

        for i in 0..num_segments {
            let seg_start = start_time + (i as f64 * segment_duration);
            let seg_end = (start_time + ((i + 1) as f64 * segment_duration)).min(end_time);

            segments.push(TranscribedSegment {
                index: *segment_index,
                start_time: seg_start,
                end_time: seg_end,
                text: format!("[Segment {} - Awaiting Whisper model]", *segment_index + 1),
                confidence: 0.0,
                speaker_id: None,
            });

            *segment_index += 1;
        }

        Ok(segments)
    }

    /// Get audio file duration using FFprobe
    fn get_audio_duration(&self, audio_path: &Path) -> PipelineResult<f64> {
        use std::process::Command;

        let output = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-show_entries", "format=duration",
                "-of", "default=noprint_wrappers=1:nokey=1",
                audio_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| PipelineError::AudioError(format!("FFprobe error: {}", e)))?;

        let duration_str = String::from_utf8_lossy(&output.stdout);
        duration_str
            .trim()
            .parse::<f64>()
            .map_err(|e| PipelineError::AudioError(format!("Failed to parse duration: {}", e)))
    }

    /// Detect language from audio sample
    pub async fn detect_language(&self, audio_path: &Path) -> PipelineResult<String> {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("Whisper model not loaded".to_string()));
        }

        // In production, this would run language detection
        // For now, return auto-detected placeholder
        tracing::info!("Detecting language from: {}", audio_path.display());
        Ok("en".to_string())
    }

    /// Get supported languages
    pub fn supported_languages() -> Vec<(&'static str, &'static str)> {
        vec![
            ("en", "English"),
            ("es", "Spanish"),
            ("fr", "French"),
            ("de", "German"),
            ("it", "Italian"),
            ("pt", "Portuguese"),
            ("nl", "Dutch"),
            ("pl", "Polish"),
            ("ru", "Russian"),
            ("zh", "Chinese"),
            ("ja", "Japanese"),
            ("ko", "Korean"),
            ("ar", "Arabic"),
            ("hi", "Hindi"),
            ("tr", "Turkish"),
            ("vi", "Vietnamese"),
            ("th", "Thai"),
            ("id", "Indonesian"),
            ("uk", "Ukrainian"),
            ("cs", "Czech"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_whisper_creation() {
        let temp = tempdir().unwrap();
        let whisper = WhisperSTT::new(temp.path().to_path_buf());
        assert!(!*whisper.is_loaded.lock());
    }

    #[test]
    fn test_supported_languages() {
        let languages = WhisperSTT::supported_languages();
        assert!(!languages.is_empty());
        assert!(languages.iter().any(|(code, _)| *code == "en"));
    }
}
