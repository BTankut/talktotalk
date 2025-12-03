use anyhow::{Context, Result};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct AudioSegment {
    pub start_time: f64,
    pub end_time: f64,
    pub speaker_id: i32,
}

pub struct AudioProcessor {
    ffmpeg_path: PathBuf,
}

impl AudioProcessor {
    pub fn new() -> Result<Self> {
        let ffmpeg_path = Self::find_ffmpeg()
            .context("FFmpeg not found. Please install FFmpeg.")?;

        Ok(Self { ffmpeg_path })
    }

    fn find_ffmpeg() -> Option<PathBuf> {
        let common_paths = vec![
            "/usr/bin/ffmpeg",
            "/usr/local/bin/ffmpeg",
            "/opt/homebrew/bin/ffmpeg",
        ];

        for path in common_paths {
            let path = PathBuf::from(path);
            if path.exists() {
                return Some(path);
            }
        }

        #[cfg(unix)]
        {
            if let Ok(output) = Command::new("which").arg("ffmpeg").output() {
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

        None
    }

    // Mix dubbed audio with original background audio
    pub fn mix_audio(
        &self,
        original_audio: &Path,
        dubbed_audio: &Path,
        output_path: &Path,
        dubbed_volume: f64,
        background_volume: f64,
    ) -> Result<PathBuf> {
        // Use FFmpeg to mix audio tracks
        // Filter: lower volume of original, mix with dubbed
        let filter = format!(
            "[0:a]volume={:.2}[bg];[1:a]volume={:.2}[fg];[bg][fg]amix=inputs=2:duration=longest",
            background_volume, dubbed_volume
        );

        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(original_audio)
            .args(["-i"])
            .arg(dubbed_audio)
            .args([
                "-filter_complex", &filter,
                "-acodec", "pcm_s16le",
                "-ar", "44100",
                "-ac", "2",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to mix audio")?;

        if !output.status.success() {
            anyhow::bail!(
                "Audio mixing failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }

    // Concatenate multiple audio segments
    pub fn concatenate_audio(
        &self,
        audio_files: &[PathBuf],
        output_path: &Path,
    ) -> Result<PathBuf> {
        if audio_files.is_empty() {
            anyhow::bail!("No audio files to concatenate");
        }

        if audio_files.len() == 1 {
            std::fs::copy(&audio_files[0], output_path)?;
            return Ok(output_path.to_path_buf());
        }

        // Create concat list file
        let concat_file = output_path.with_extension("txt");
        let concat_content: String = audio_files
            .iter()
            .map(|p| format!("file '{}'", p.display()))
            .collect::<Vec<_>>()
            .join("\n");

        std::fs::write(&concat_file, concat_content)?;

        let output = Command::new(&self.ffmpeg_path)
            .args([
                "-f", "concat",
                "-safe", "0",
                "-i",
            ])
            .arg(&concat_file)
            .args([
                "-acodec", "pcm_s16le",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to concatenate audio")?;

        // Clean up concat file
        let _ = std::fs::remove_file(&concat_file);

        if !output.status.success() {
            anyhow::bail!(
                "Audio concatenation failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }

    // Apply timing to dubbed segment (stretch/compress to match duration)
    pub fn adjust_duration(
        &self,
        audio_path: &Path,
        output_path: &Path,
        target_duration: f64,
    ) -> Result<PathBuf> {
        // Get current duration
        let current_duration = self.get_duration(audio_path)?;

        if (current_duration - target_duration).abs() < 0.01 {
            // Duration close enough, just copy
            std::fs::copy(audio_path, output_path)?;
            return Ok(output_path.to_path_buf());
        }

        // Calculate tempo adjustment
        let tempo = current_duration / target_duration;

        // FFmpeg atempo filter works best in range 0.5 to 2.0
        // For larger changes, chain multiple atempo filters
        let filter = if tempo >= 0.5 && tempo <= 2.0 {
            format!("atempo={:.4}", tempo)
        } else if tempo < 0.5 {
            // Need to slow down more than 0.5x
            let sqrt_tempo = tempo.sqrt();
            format!("atempo={:.4},atempo={:.4}", sqrt_tempo, sqrt_tempo)
        } else {
            // Need to speed up more than 2x
            let sqrt_tempo = tempo.sqrt();
            format!("atempo={:.4},atempo={:.4}", sqrt_tempo, sqrt_tempo)
        };

        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(audio_path)
            .args([
                "-filter:a", &filter,
                "-acodec", "pcm_s16le",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to adjust audio duration")?;

        if !output.status.success() {
            anyhow::bail!(
                "Duration adjustment failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }

    // Get audio duration
    pub fn get_duration(&self, audio_path: &Path) -> Result<f64> {
        let reader = WavReader::open(audio_path).context("Failed to open audio file")?;
        let spec = reader.spec();
        let samples = reader.len();
        let duration = samples as f64 / spec.sample_rate as f64 / spec.channels as f64;
        Ok(duration)
    }

    // Create silence of specified duration
    pub fn create_silence(&self, output_path: &Path, duration: f64, sample_rate: u32) -> Result<PathBuf> {
        let spec = WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };

        let mut writer = WavWriter::create(output_path, spec)
            .context("Failed to create silence file")?;

        let num_samples = (duration * sample_rate as f64) as usize;
        for _ in 0..num_samples {
            writer.write_sample(0i16)?;
        }

        writer.finalize()?;
        Ok(output_path.to_path_buf())
    }

    // Normalize audio volume
    pub fn normalize_audio(
        &self,
        audio_path: &Path,
        output_path: &Path,
        target_db: f64,
    ) -> Result<PathBuf> {
        let filter = format!("loudnorm=I={}:TP=-1.5:LRA=11", target_db);

        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(audio_path)
            .args([
                "-filter:a", &filter,
                "-acodec", "pcm_s16le",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to normalize audio")?;

        if !output.status.success() {
            anyhow::bail!(
                "Audio normalization failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }

    // Apply fade in/out
    pub fn apply_fade(
        &self,
        audio_path: &Path,
        output_path: &Path,
        fade_in: f64,
        fade_out: f64,
    ) -> Result<PathBuf> {
        let duration = self.get_duration(audio_path)?;
        let fade_out_start = duration - fade_out;

        let filter = format!(
            "afade=t=in:st=0:d={:.3},afade=t=out:st={:.3}:d={:.3}",
            fade_in, fade_out_start, fade_out
        );

        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(audio_path)
            .args([
                "-filter:a", &filter,
                "-acodec", "pcm_s16le",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to apply fade")?;

        if !output.status.success() {
            anyhow::bail!(
                "Fade application failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }

    // Convert audio format
    pub fn convert_format(
        &self,
        audio_path: &Path,
        output_path: &Path,
        sample_rate: u32,
        channels: u8,
    ) -> Result<PathBuf> {
        let output = Command::new(&self.ffmpeg_path)
            .args(["-i"])
            .arg(audio_path)
            .args([
                "-ar", &sample_rate.to_string(),
                "-ac", &channels.to_string(),
                "-acodec", "pcm_s16le",
                "-y",
            ])
            .arg(output_path)
            .output()
            .context("Failed to convert audio format")?;

        if !output.status.success() {
            anyhow::bail!(
                "Format conversion failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(output_path.to_path_buf())
    }
}

impl Default for AudioProcessor {
    fn default() -> Self {
        Self::new().expect("Failed to create AudioProcessor")
    }
}

// Simple Voice Activity Detection
pub fn detect_voice_activity(samples: &[f32], threshold: f32) -> Vec<(usize, usize)> {
    let mut segments = Vec::new();
    let mut in_voice = false;
    let mut start = 0;

    let window_size = 1600; // 100ms at 16kHz
    let hop_size = 800;     // 50ms hop

    for i in (0..samples.len()).step_by(hop_size) {
        let end = (i + window_size).min(samples.len());
        let chunk = &samples[i..end];

        // Calculate RMS energy
        let rms: f32 = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();

        if rms > threshold {
            if !in_voice {
                start = i;
                in_voice = true;
            }
        } else {
            if in_voice {
                segments.push((start, i));
                in_voice = false;
            }
        }
    }

    // Close final segment
    if in_voice {
        segments.push((start, samples.len()));
    }

    // Merge close segments
    merge_segments(segments, 8000) // 500ms gap at 16kHz
}

fn merge_segments(segments: Vec<(usize, usize)>, min_gap: usize) -> Vec<(usize, usize)> {
    if segments.is_empty() {
        return segments;
    }

    let mut merged = Vec::new();
    let mut current = segments[0];

    for segment in segments.into_iter().skip(1) {
        if segment.0 - current.1 < min_gap {
            // Merge with current
            current.1 = segment.1;
        } else {
            merged.push(current);
            current = segment;
        }
    }
    merged.push(current);

    merged
}
