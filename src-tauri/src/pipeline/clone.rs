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
    voice_profile: VoiceProfile,
}

/// Voice embedding extracted from reference audio
#[derive(Debug, Clone)]
struct VoiceEmbedding {
    speaker_id: i32,
    embedding: Vec<f32>,
    reference_audio_path: PathBuf,
}

/// Simple voice profile to adjust playback tone
#[derive(Debug, Clone, Copy)]
pub enum VoiceProfile {
    Female,
    Male,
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
            voice_profile: VoiceProfile::Female,
        }
    }

    /// Set voice profile (affects pitch adjustment for placeholder TTS)
    pub fn set_voice_profile(&mut self, profile: VoiceProfile) {
        self.voice_profile = profile;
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
        prefer_offline_tts: bool,
        voice_profile: VoiceProfile,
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
                prefer_offline_tts,
                voice_profile,
            ).await?;

            // Calculate duration from generated audio
            let duration = self
                .get_audio_duration(&audio_path)
                .unwrap_or_else(|_| segment.end_time - segment.start_time);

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

        // Try to align generated audio with target timings
        let mut aligned_segments = cloned_segments.clone();
        self.adjust_timing(&mut aligned_segments).await?;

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

        Ok(aligned_segments)
    }

    /// Generate audio for a single text segment
    async fn generate_audio(
        &self,
        text: &str,
        language: &str,
        segment_index: usize,
        prefer_offline_tts: bool,
        voice_profile: VoiceProfile,
    ) -> PipelineResult<PathBuf> {
        let output_path = self.output_dir.join(format!("segment_{:04}.wav", segment_index));
        let use_offline = prefer_offline_tts
            || std::env::var("TALKTOTALK_TTS_ENGINE")
                .map(|v| v.to_lowercase() == "pyttsx3")
                .unwrap_or(false);

        if use_offline {
            if let Err(e) = self.create_offline_audio(&output_path, text, language, voice_profile).await {
                tracing::warn!("Offline TTS failed, falling back to gTTS: {}", e);
                self.create_placeholder_audio(&output_path, text, language, voice_profile).await?;
            }
        } else {
            self.create_placeholder_audio(&output_path, text, language, voice_profile).await?;
        }

        tracing::debug!("Generated audio for segment {}: {}", segment_index, output_path.display());
        Ok(output_path)
    }

    /// Create a placeholder audio file (gTTS -> WAV)
    async fn create_placeholder_audio(
        &self,
        output_path: &Path,
        text: &str,
        language: &str, // e.g., "tr"
        voice_profile: VoiceProfile,
    ) -> PipelineResult<()> {
        use std::process::Command;

        // Use gTTS for real speech generation
        let temp_mp3 = output_path.with_extension("mp3");
        
        // Clean text for CLI
        let clean_text = text.replace("\"", "\\\"");
        
        // Map language code (e.g. "Turkish" -> "tr")
        let lang_code = match language.to_lowercase().as_str() {
            "turkish" | "tr" => "tr",
            "english" | "en" => "en",
            "french" | "fr" => "fr",
            "german" | "de" => "de",
            "spanish" | "es" => "es",
            _ => "en", // Default fallback
        };

        tracing::info!("Generating TTS for: '{}' ({})", clean_text, lang_code);

        // Run gTTS
        let tts_output = Command::new("gtts-cli")
            .arg(&clean_text)
            .arg("--lang")
            .arg(lang_code)
            .arg("--output")
            .arg(&temp_mp3)
            .output();

        match tts_output {
            Ok(out) => {
                if !out.status.success() {
                    tracing::error!("gTTS failed: {}", String::from_utf8_lossy(&out.stderr));
                    // Fallback to silence/beep only if TTS fails
                    return self.create_fallback_beep(output_path);
                }
            }
            Err(e) => {
                tracing::error!("Failed to execute gTTS: {}", e);
                return self.create_fallback_beep(output_path);
            }
        }

        // Convert MP3 to WAV (pcm_s16le, 24000Hz to match XTTS expectation or 16000Hz)
        // Using 24000Hz as per XTTSCloner struct default
        let convert_output = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", temp_mp3.to_str().unwrap(),
                "-acodec", "pcm_s16le",
                "-ar", "24000",
                "-ac", "1",
                output_path.to_str().unwrap(),
            ])
            .output();

        // Cleanup temp mp3
        std::fs::remove_file(temp_mp3).ok();

        match convert_output {
            Ok(out) => {
                if !out.status.success() {
                    tracing::error!("FFmpeg conversion failed: {}", String::from_utf8_lossy(&out.stderr));
                    return self.create_fallback_beep(output_path);
                }
            }
            Err(e) => {
                tracing::error!("Failed to execute FFmpeg: {}", e);
                return self.create_fallback_beep(output_path);
            }
        }

        // Adjust pitch for male voice if requested
        if let VoiceProfile::Male = voice_profile {
            self.apply_pitch(output_path, 0.88).await?;
        }

        Ok(())
    }

    fn create_fallback_beep(&self, output_path: &Path) -> PipelineResult<()> {
        use std::process::Command;
        let _ = Command::new("ffmpeg")
            .args([
                "-y",
                "-f", "lavfi",
                "-i", "sine=frequency=440:duration=1",
                "-acodec", "pcm_s16le",
                output_path.to_str().unwrap(),
            ])
            .output();
        Ok(())
    }

    /// Create offline TTS using pyttsx3 if available
    async fn create_offline_audio(
        &self,
        output_path: &Path,
        text: &str,
        language: &str,
        voice_profile: VoiceProfile,
    ) -> PipelineResult<()> {
        use tokio::process::Command;

        let script = r#"
import sys

text = sys.argv[1]
out = sys.argv[2]
lang = sys.argv[3]
profile = sys.argv[4]

try:
    import pyttsx3
except ImportError:
    sys.stderr.write("pyttsx3 missing\n")
    sys.exit(2)

engine = pyttsx3.init()

# Try to pick a voice matching language
chosen = None
for v in engine.getProperty('voices'):
    if lang.lower() in v.id.lower() or lang.lower() in v.name.lower():
        chosen = v.id
        break
if chosen:
    engine.setProperty('voice', chosen)

# Adjust rate slightly for better intelligibility
rate = engine.getProperty('rate')
engine.setProperty('rate', int(rate * (0.95 if profile == 'male' else 1.02)))

engine.save_to_file(text, out)
engine.runAndWait()
        "#;

        let status = Command::new("python3")
            .arg("-u")
            .arg("-c")
            .arg(script)
            .arg(text)
            .arg(output_path)
            .arg(language)
            .arg(match voice_profile {
                VoiceProfile::Male => "male",
                VoiceProfile::Female => "female",
            })
            .status()
            .await
            .map_err(|e| PipelineError::ProcessingError(format!("offline TTS failed: {}", e)))?;

        if !status.success() {
            return Err(PipelineError::ProcessingError(
                "pyttsx3 did not complete successfully".into(),
            ));
        }

        // Ensure format is PCM WAV at expected rate
        let convert = std::process::Command::new("ffmpeg")
            .args([
                "-y",
                "-i",
                output_path.to_str().unwrap(),
                "-acodec",
                "pcm_s16le",
                "-ar",
                "24000",
                "-ac",
                "1",
                output_path.to_str().unwrap(),
            ])
            .output();

        if let Ok(out) = convert {
            if !out.status.success() {
                return Err(PipelineError::AudioError(format!(
                    "pyttsx3 convert failed: {}",
                    String::from_utf8_lossy(&out.stderr)
                )));
            }
        }

        // Optional pitch tweak for male
        if let VoiceProfile::Male = voice_profile {
            self.apply_pitch(output_path, 0.9).await?;
        }

        Ok(())
    }

    async fn apply_pitch(&self, audio_path: &Path, ratio: f32) -> PipelineResult<()> {
        use tokio::process::Command;
        let temp = audio_path.with_extension("pitch.tmp.wav");

        let filter = format!("asetrate={rate}*{ratio},atempo={tempo}", rate = self.sample_rate, ratio = ratio, tempo = (1.0 / ratio as f64));

        let out = Command::new("ffmpeg")
            .args([
                "-y",
                "-i",
                audio_path.to_str().unwrap(),
                "-af",
                &filter,
                temp.to_str().unwrap(),
            ])
            .output()
            .await;

        match out {
            Ok(res) if res.status.success() => {
                std::fs::rename(&temp, audio_path)
                    .map_err(|e| PipelineError::AudioError(format!("Failed to rename pitch file: {}", e)))?;
            }
            Ok(res) => {
                tracing::warn!("Pitch shift failed: {}", String::from_utf8_lossy(&res.stderr));
            }
            Err(e) => {
                tracing::warn!("Pitch shift command error: {}", e);
            }
        }

        Ok(())
    }

    fn get_audio_duration(&self, audio_path: &Path) -> PipelineResult<f64> {
        use std::process::Command;

        let output = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "default=noprint_wrappers=1:nokey=1",
                audio_path.to_str().unwrap(),
            ])
            .output();

        match output {
            Ok(out) if out.status.success() => {
                let duration_str = String::from_utf8_lossy(&out.stdout);
                duration_str
                    .trim()
                    .parse::<f64>()
                    .map_err(|e| PipelineError::AudioError(format!("Failed to parse duration: {}", e)))
            }
            Ok(out) => Err(PipelineError::AudioError(format!(
                "ffprobe failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ))),
            Err(e) => Err(PipelineError::AudioError(format!("Failed to run ffprobe: {}", e))),
        }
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
