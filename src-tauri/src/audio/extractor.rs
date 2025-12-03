use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub struct AudioExtractionProgress {
    pub percent: f64,
    pub current_time: f64,
    pub total_duration: f64,
}

#[derive(Debug, Clone)]
pub struct AudioInfo {
    pub duration: f64,
    pub sample_rate: u32,
    pub channels: u32,
    pub codec: String,
}

pub struct AudioExtractor {
    ffmpeg_path: PathBuf,
    ffprobe_path: PathBuf,
}

impl AudioExtractor {
    pub fn new() -> Result<Self> {
        // Try to find ffmpeg and ffprobe
        let ffmpeg_path = Self::find_executable("ffmpeg")
            .context("FFmpeg not found. Please install FFmpeg.")?;
        let ffprobe_path = Self::find_executable("ffprobe")
            .context("FFprobe not found. Please install FFmpeg.")?;

        Ok(Self {
            ffmpeg_path,
            ffprobe_path,
        })
    }

    fn find_executable(name: &str) -> Option<PathBuf> {
        // Check common paths
        let common_paths = vec![
            format!("/usr/bin/{}", name),
            format!("/usr/local/bin/{}", name),
            format!("/opt/homebrew/bin/{}", name),
            format!("C:\\ffmpeg\\bin\\{}.exe", name),
        ];

        for path in common_paths {
            let path = PathBuf::from(&path);
            if path.exists() {
                return Some(path);
            }
        }

        // Try using which/where
        #[cfg(unix)]
        {
            if let Ok(output) = Command::new("which").arg(name).output() {
                if output.status.success() {
                    let path = String::from_utf8_lossy(&output.stdout)
                        .trim()
                        .to_string();
                    if !path.is_empty() {
                        return Some(PathBuf::from(path));
                    }
                }
            }
        }

        #[cfg(windows)]
        {
            if let Ok(output) = Command::new("where").arg(name).output() {
                if output.status.success() {
                    let path = String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .next()
                        .map(|s| s.trim().to_string());
                    if let Some(path) = path {
                        if !path.is_empty() {
                            return Some(PathBuf::from(path));
                        }
                    }
                }
            }
        }

        None
    }

    pub fn get_audio_info(&self, video_path: &Path) -> Result<AudioInfo> {
        let output = Command::new(&self.ffprobe_path)
            .args([
                "-v", "quiet",
                "-print_format", "json",
                "-show_format",
                "-show_streams",
                "-select_streams", "a:0",
            ])
            .arg(video_path)
            .output()
            .context("Failed to run ffprobe")?;

        if !output.status.success() {
            anyhow::bail!(
                "FFprobe failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)
            .context("Failed to parse ffprobe output")?;

        let format = json.get("format").context("No format info")?;
        let duration: f64 = format
            .get("duration")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);

        let stream = json
            .get("streams")
            .and_then(|s| s.as_array())
            .and_then(|arr| arr.first())
            .context("No audio stream found")?;

        let sample_rate: u32 = stream
            .get("sample_rate")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok())
            .unwrap_or(44100);

        let channels: u32 = stream
            .get("channels")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32)
            .unwrap_or(2);

        let codec = stream
            .get("codec_name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(AudioInfo {
            duration,
            sample_rate,
            channels,
            codec,
        })
    }

    pub fn get_video_duration(&self, video_path: &Path) -> Result<f64> {
        let output = Command::new(&self.ffprobe_path)
            .args([
                "-v", "quiet",
                "-print_format", "json",
                "-show_format",
            ])
            .arg(video_path)
            .output()
            .context("Failed to run ffprobe")?;

        if !output.status.success() {
            anyhow::bail!("FFprobe failed");
        }

        let json: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        let duration: f64 = json
            .get("format")
            .and_then(|f| f.get("duration"))
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);

        Ok(duration)
    }

    pub async fn extract_audio(
        &self,
        video_path: &Path,
        output_path: &Path,
        progress_sender: Option<mpsc::Sender<AudioExtractionProgress>>,
    ) -> Result<PathBuf> {
        let audio_info = self.get_audio_info(video_path)?;

        tracing::info!(
            "Extracting audio from {:?} (duration: {:.2}s)",
            video_path,
            audio_info.duration
        );

        // Ensure output directory exists
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Extract audio to WAV format (16kHz mono for speech processing)
        let output = Command::new(&self.ffmpeg_path)
            .args([
                "-i",
            ])
            .arg(video_path)
            .args([
                "-vn",                    // No video
                "-acodec", "pcm_s16le",   // PCM 16-bit
                "-ar", "16000",           // 16kHz sample rate (for Whisper)
                "-ac", "1",               // Mono
                "-y",                     // Overwrite output
            ])
            .arg(output_path)
            .output()
            .context("Failed to run ffmpeg")?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("FFmpeg failed: {}", error);
        }

        // Send completion progress
        if let Some(sender) = progress_sender {
            let _ = sender
                .send(AudioExtractionProgress {
                    percent: 100.0,
                    current_time: audio_info.duration,
                    total_duration: audio_info.duration,
                })
                .await;
        }

        tracing::info!("Audio extracted to {:?}", output_path);
        Ok(output_path.to_path_buf())
    }

    pub async fn extract_segment(
        &self,
        audio_path: &Path,
        output_path: &Path,
        start_time: f64,
        end_time: f64,
    ) -> Result<PathBuf> {
        let duration = end_time - start_time;

        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(audio_path)
            .args([
                "-ss", &format!("{:.3}", start_time),
                "-t", &format!("{:.3}", duration),
                "-acodec", "pcm_s16le",
                "-ar", "16000",
                "-ac", "1",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to extract audio segment")?;

        if !output.status.success() {
            anyhow::bail!(
                "FFmpeg segment extraction failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }
}

impl Default for AudioExtractor {
    fn default() -> Self {
        Self::new().expect("Failed to create AudioExtractor")
    }
}

// Generate waveform data for visualization
pub fn generate_waveform(audio_path: &Path, num_samples: usize) -> Result<Vec<f32>> {
    use hound::WavReader;

    let mut reader = WavReader::open(audio_path)
        .context("Failed to open WAV file")?;

    let spec = reader.spec();
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => {
            let max_value = (1 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .filter_map(|s| s.ok())
                .map(|s| s as f32 / max_value)
                .collect()
        }
        hound::SampleFormat::Float => {
            reader
                .samples::<f32>()
                .filter_map(|s| s.ok())
                .collect()
        }
    };

    // Downsample to num_samples for visualization
    let chunk_size = samples.len() / num_samples;
    if chunk_size == 0 {
        return Ok(samples);
    }

    let waveform: Vec<f32> = samples
        .chunks(chunk_size)
        .map(|chunk| {
            // Get peak amplitude in chunk
            chunk
                .iter()
                .map(|s| s.abs())
                .fold(0.0f32, |a, b| a.max(b))
        })
        .collect();

    Ok(waveform)
}
