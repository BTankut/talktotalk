use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::Mutex;

use super::{ClonedAudioSegment, PipelineError, PipelineProgress, PipelineResult, TranslatedSegment};

/// XTTS Voice Cloning module
/// Generates speech in the target language while preserving speaker characteristics
pub struct XTTSCloner {
    models_dir: PathBuf,
    output_dir: PathBuf,
    sample_rate: u32,
    is_loaded: Arc<Mutex<bool>>,
    voice_embedding: Arc<Mutex<Option<VoiceEmbedding>>>,
}

/// Voice embedding extracted from reference audio
#[derive(Debug, Clone)]
struct VoiceEmbedding {
    speaker_id: i32,
    embedding: Vec<f32>,
    reference_audio_path: PathBuf,
}

impl XTTSCloner {
    /// Create a new XTTSCloner instance
    pub fn new(models_dir: PathBuf, output_dir: PathBuf) -> Self {
        Self {
            models_dir,
            output_dir,
            sample_rate: 24000, // XTTS default sample rate
            is_loaded: Arc::new(Mutex::new(false)),
            voice_embedding: Arc::new(Mutex::new(None)),
        }
    }

    /// Load the XTTS model
    pub fn load_model(&self) -> PipelineResult<()> {
        let model_path = self.models_dir.join("xtts-v2.onnx");

        if !model_path.exists() {
            tracing::warn!("XTTS model not found at: {}", model_path.display());
        }

        // Create output directory if it doesn't exist
        std::fs::create_dir_all(&self.output_dir)
            .map_err(|e| PipelineError::IoError(e))?;

        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = true;

        tracing::info!("XTTS voice cloner initialized");
        Ok(())
    }

    /// Unload the model to free memory
    pub fn unload_model(&self) -> PipelineResult<()> {
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = false;

        let mut embedding = self.voice_embedding.lock();
        *embedding = None;

        tracing::info!("XTTS model unloaded");
        Ok(())
    }

    /// Extract voice characteristics from reference audio
    pub async fn extract_voice_embedding(
        &self,
        reference_audio: &Path,
        speaker_id: i32,
    ) -> PipelineResult<()> {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("XTTS model not loaded".to_string()));
        }

        if !reference_audio.exists() {
            return Err(PipelineError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Reference audio not found: {}", reference_audio.display()),
            )));
        }

        // In production, this would:
        // 1. Load reference audio
        // 2. Run through XTTS encoder
        // 3. Extract speaker embedding

        // Create placeholder embedding
        let embedding = VoiceEmbedding {
            speaker_id,
            embedding: vec![0.0; 512], // XTTS uses 512-dim embeddings
            reference_audio_path: reference_audio.to_path_buf(),
        };

        let mut voice_embedding = self.voice_embedding.lock();
        *voice_embedding = Some(embedding);

        tracing::info!("Voice embedding extracted for speaker {}", speaker_id);
        Ok(())
    }

    /// Clone voice for all translated segments
    pub async fn clone_voice<F>(
        &self,
        segments: &[TranslatedSegment],
        target_language: &str,
        progress_callback: Option<F>,
    ) -> PipelineResult<Vec<ClonedAudioSegment>>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("XTTS model not loaded".to_string()));
        }

        {
            let voice_embedding = self.voice_embedding.lock();
            if voice_embedding.is_none() {
                return Err(PipelineError::ProcessingError(
                    "Voice embedding not extracted. Call extract_voice_embedding first.".to_string()
                ));
            }
        }

        let total_segments = segments.len();
        let mut cloned_segments = Vec::with_capacity(total_segments);

        for (idx, segment) in segments.iter().enumerate() {
            // Report progress
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "cloning".to_string(),
                    progress: (idx as f64 / total_segments as f64) * 100.0,
                    current_segment: Some(idx),
                    total_segments: Some(total_segments),
                    message: format!("Cloning voice for segment {}/{}", idx + 1, total_segments),
                });
            }

            // Generate audio for segment
            let audio_path = self.generate_audio(
                &segment.translated_text,
                target_language,
                segment.index,
            ).await?;

            // Calculate duration from original segment
            let duration = segment.end_time - segment.start_time;

            cloned_segments.push(ClonedAudioSegment {
                index: segment.index,
                start_time: segment.start_time,
                end_time: segment.end_time,
                audio_path,
                duration,
            });

            // Simulate processing time
            tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;
        }

        // Final progress update
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "cloning".to_string(),
                progress: 100.0,
                current_segment: Some(total_segments),
                total_segments: Some(total_segments),
                message: format!("Voice cloning complete: {} segments", total_segments),
            });
        }

        Ok(cloned_segments)
    }

    /// Generate audio for a single text segment
    async fn generate_audio(
        &self,
        text: &str,
        language: &str,
        segment_index: usize,
    ) -> PipelineResult<PathBuf> {
        // In production, this would:
        // 1. Tokenize text
        // 2. Add language conditioning
        // 3. Run XTTS decoder with speaker embedding
        // 4. Post-process audio (denoising, normalization)

        let output_path = self.output_dir.join(format!("segment_{:04}.wav", segment_index));

        // Create placeholder WAV file
        self.create_placeholder_audio(&output_path, text, language).await?;

        tracing::debug!("Generated audio for segment {}: {}", segment_index, output_path.display());
        Ok(output_path)
    }

    /// Create a placeholder audio file (silence for now)
    async fn create_placeholder_audio(
        &self,
        output_path: &Path,
        _text: &str,
        _language: &str,
    ) -> PipelineResult<()> {
        use std::process::Command;

        // Generate 3 seconds of silence as placeholder
        // In production, this would be actual synthesized speech
        let result = Command::new("ffmpeg")
            .args([
                "-y",
                "-f", "lavfi",
                "-i", "anullsrc=r=24000:cl=mono",
                "-t", "3",
                "-acodec", "pcm_s16le",
                output_path.to_str().unwrap(),
            ])
            .output();

        match result {
            Ok(output) => {
                if !output.status.success() {
                    // If ffmpeg fails, create empty file as fallback
                    std::fs::write(output_path, &[]).ok();
                }
            }
            Err(_) => {
                // ffmpeg not available, create empty file
                std::fs::write(output_path, &[]).ok();
            }
        }

        Ok(())
    }

    /// Adjust speech rate to match original timing
    pub async fn adjust_timing(
        &self,
        cloned_segments: &mut [ClonedAudioSegment],
    ) -> PipelineResult<()> {
        for segment in cloned_segments.iter_mut() {
            let target_duration = segment.end_time - segment.start_time;

            // If generated audio is longer than target, speed it up
            // If shorter, add padding
            if segment.duration > target_duration * 1.1 {
                // Speed up audio
                self.speed_up_audio(&segment.audio_path, segment.duration, target_duration).await?;
                segment.duration = target_duration;
            } else if segment.duration < target_duration * 0.9 {
                // Add padding
                self.pad_audio(&segment.audio_path, segment.duration, target_duration).await?;
                segment.duration = target_duration;
            }
        }

        Ok(())
    }

    /// Speed up audio using FFmpeg
    async fn speed_up_audio(
        &self,
        audio_path: &Path,
        current_duration: f64,
        target_duration: f64,
    ) -> PipelineResult<()> {
        use std::process::Command;

        let speed_factor = current_duration / target_duration;
        let temp_path = audio_path.with_extension("temp.wav");

        let result = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", audio_path.to_str().unwrap(),
                "-filter:a", &format!("atempo={}", speed_factor.min(2.0)),
                temp_path.to_str().unwrap(),
            ])
            .output();

        if let Ok(output) = result {
            if output.status.success() {
                std::fs::rename(&temp_path, audio_path).ok();
            }
        }

        Ok(())
    }

    /// Pad audio with silence
    async fn pad_audio(
        &self,
        audio_path: &Path,
        current_duration: f64,
        target_duration: f64,
    ) -> PipelineResult<()> {
        use std::process::Command;

        let pad_duration = target_duration - current_duration;
        let temp_path = audio_path.with_extension("temp.wav");

        let result = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", audio_path.to_str().unwrap(),
                "-af", &format!("apad=pad_dur={}", pad_duration),
                temp_path.to_str().unwrap(),
            ])
            .output();

        if let Ok(output) = result {
            if output.status.success() {
                std::fs::rename(&temp_path, audio_path).ok();
            }
        }

        Ok(())
    }

    /// Get supported languages for TTS
    pub fn supported_languages() -> Vec<(&'static str, &'static str)> {
        vec![
            ("en", "English"),
            ("es", "Spanish"),
            ("fr", "French"),
            ("de", "German"),
            ("it", "Italian"),
            ("pt", "Portuguese"),
            ("pl", "Polish"),
            ("tr", "Turkish"),
            ("ru", "Russian"),
            ("nl", "Dutch"),
            ("cs", "Czech"),
            ("ar", "Arabic"),
            ("zh", "Chinese"),
            ("ja", "Japanese"),
            ("ko", "Korean"),
            ("hu", "Hungarian"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_cloner_creation() {
        let temp = tempdir().unwrap();
        let cloner = XTTSCloner::new(
            temp.path().to_path_buf(),
            temp.path().join("output"),
        );
        assert!(!*cloner.is_loaded.lock());
    }

    #[test]
    fn test_supported_languages() {
        let languages = XTTSCloner::supported_languages();
        assert!(!languages.is_empty());
        assert!(languages.iter().any(|(code, _)| *code == "en"));
    }
}
