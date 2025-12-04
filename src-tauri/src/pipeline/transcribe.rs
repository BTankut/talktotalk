use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::Mutex;
use serde::Deserialize;
use tokio::process::Command;

use super::{PipelineError, PipelineProgress, PipelineResult, TranscribedSegment};

/// Whisper Speech-to-Text module powered by faster-whisper (Python)
pub struct WhisperSTT {
    models_dir: PathBuf,
    sample_rate: u32,
    chunk_duration: f64,
    loaded_model: Arc<Mutex<Option<String>>>,
}

impl WhisperSTT {
    /// Create a new WhisperSTT instance
    pub fn new(models_dir: PathBuf) -> Self {
        Self {
            models_dir,
            sample_rate: 16000,
            chunk_duration: 30.0, // Whisper's max chunk size
            loaded_model: Arc::new(Mutex::new(None)),
        }
    }

    /// "Load" the Whisper model. In this implementation we resolve to a faster-whisper model name
    /// and keep it in memory. The actual weights are handled by faster-whisper when invoked.
    pub fn load_model(&self, model_name: &str) -> PipelineResult<()> {
        let resolved = Self::resolve_model_name(model_name);
        let mut loaded = self.loaded_model.lock();
        *loaded = Some(resolved.to_string());
        tracing::info!("Whisper model set to {}", resolved);
        Ok(())
    }

    /// Unload the model to free memory
    pub fn unload_model(&self) -> PipelineResult<()> {
        let mut session_guard = self.loaded_model.lock();
        *session_guard = None;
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
        let model_name = {
            let guard = self.loaded_model.lock();
            guard
                .clone()
                .ok_or_else(|| PipelineError::ModelNotLoaded("Whisper model not loaded".to_string()))?
        };

        if !audio_path.exists() {
            return Err(PipelineError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Audio file not found: {}", audio_path.display()),
            )));
        }

        let language = source_language.unwrap_or("auto");
        let transcript =
            self.run_python_transcription(audio_path, &model_name, language)
                .await?;

        let total_segments = transcript.segments.len();
        let mut segments = Vec::with_capacity(total_segments);

        for (idx, seg) in transcript.segments.into_iter().enumerate() {
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "transcribing".to_string(),
                    progress: (idx as f64 / total_segments.max(1) as f64) * 100.0,
                    current_segment: Some(idx),
                    total_segments: Some(total_segments),
                    message: format!("Segment {} -> {:.2}-{:.2}", idx + 1, seg.start, seg.end),
                });
            }

            segments.push(TranscribedSegment {
                index: idx,
                start_time: seg.start,
                end_time: seg.end,
                text: seg.text.trim().to_string(),
                confidence: seg.avg_logprob.unwrap_or(-1.0),
                speaker_id: None,
            });
        }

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

    /// Get audio file duration using FFprobe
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
        let _ = audio_path;
        // In production, this would run language detection
        Ok("en".to_string())
    }

    /// Resolve model name to something faster-whisper understands
    fn resolve_model_name(model_name: &str) -> &str {
        let lower = model_name.to_lowercase();
        if lower.contains("large") {
            "large-v2"
        } else if lower.contains("medium") {
            "medium"
        } else if lower.contains("small") {
            "small"
        } else if lower.contains("base") {
            "base"
        } else {
            "small"
        }
    }

    async fn run_python_transcription(
        &self,
        audio_path: &Path,
        model_name: &str,
        language: &str,
    ) -> PipelineResult<PythonTranscript> {
        let script = r#"
import json
import sys

audio_path = sys.argv[1]
model_name = sys.argv[2] if len(sys.argv) > 2 else "small"
language = sys.argv[3] if len(sys.argv) > 3 else "auto"

try:
    from faster_whisper import WhisperModel
except ImportError:
    sys.stderr.write("Missing dependency: faster-whisper. Install with `pip install faster-whisper`.\n")
    sys.exit(3)

try:
    model = WhisperModel(model_name, device="cpu", compute_type="int8")
    segments, info = model.transcribe(
        audio_path,
        beam_size=5,
        language=None if language in ("", "auto") else language,
        vad_filter=True,
    )

    data = {"duration": getattr(info, "duration", 0), "segments": []}

    for seg in segments:
        data["segments"].append({
            "start": float(seg.start),
            "end": float(seg.end),
            "text": seg.text.strip(),
            "avg_logprob": float(getattr(seg, "avg_logprob", -1.0)),
        })

    print(json.dumps(data, ensure_ascii=False))
except Exception as exc:
    sys.stderr.write(f"Transcription error: {exc}\\n")
    sys.exit(2)
"#;

        let output = Command::new("python3")
            .arg("-u")
            .arg("-c")
            .arg(script)
            .arg(audio_path)
            .arg(model_name)
            .arg(language)
            .output()
            .await
            .map_err(|e| PipelineError::ProcessingError(format!("Failed to run python: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.contains("faster-whisper") {
                return Err(PipelineError::ProcessingError(
                    "Python dependency missing: faster-whisper (pip install faster-whisper)".into(),
                ));
            }
            return Err(PipelineError::ProcessingError(format!(
                "Transcription command failed: {}",
                stderr.trim()
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        // HuggingFace hub sometimes prints info lines to stdout; pick the last JSON-looking line.
        let json_line = stdout
            .lines()
            .rev()
            .find(|line| line.trim_start().starts_with('{'))
            .unwrap_or(stdout.trim());

        let parsed: PythonTranscript = serde_json::from_str(json_line.trim()).map_err(|e| {
            PipelineError::ProcessingError(format!("Failed to parse transcription output: {}", e))
        })?;

        Ok(parsed)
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
            ("tr", "Turkish"),
        ]
    }
}

#[derive(Debug, Deserialize)]
struct PythonTranscript {
    duration: Option<f64>,
    segments: Vec<PythonSegment>,
}

#[derive(Debug, Deserialize)]
struct PythonSegment {
    start: f64,
    end: f64,
    text: String,
    avg_logprob: Option<f32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_whisper_creation() {
        let temp = tempdir().unwrap();
        let whisper = WhisperSTT::new(temp.path().to_path_buf());
        assert!(whisper.loaded_model.lock().is_none());
    }

    #[test]
    fn test_supported_languages() {
        let languages = WhisperSTT::supported_languages();
        assert!(!languages.is_empty());
        assert!(languages.iter().any(|(code, _)| *code == "en"));
    }
}
