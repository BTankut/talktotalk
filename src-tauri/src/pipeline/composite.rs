use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use parking_lot::Mutex;

use super::{ClonedAudioSegment, PipelineError, PipelineProgress, PipelineResult};

/// Video compositor module
/// Merges lip-synced video segments with dubbed audio
pub struct VideoCompositor {
    output_dir: PathBuf,
    temp_dir: PathBuf,
    video_codec: String,
    audio_codec: String,
    video_bitrate: String,
    audio_bitrate: String,
}

/// Export format configuration
#[derive(Debug, Clone)]
pub struct ExportConfig {
    pub format: ExportFormat,
    pub resolution: Option<(u32, u32)>,
    pub video_bitrate: Option<String>,
    pub audio_bitrate: Option<String>,
    pub include_original_audio: bool,
    pub original_audio_volume: f32,
}

impl Default for ExportConfig {
    fn default() -> Self {
        Self {
            format: ExportFormat::Mp4,
            resolution: None,
            video_bitrate: None,
            audio_bitrate: None,
            include_original_audio: false,
            original_audio_volume: 0.3,
        }
    }
}

/// Supported export formats
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExportFormat {
    Mp4,
    Webm,
    Mkv,
    Mov,
}

impl ExportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Mp4 => "mp4",
            ExportFormat::Webm => "webm",
            ExportFormat::Mkv => "mkv",
            ExportFormat::Mov => "mov",
        }
    }

    pub fn video_codec(&self) -> &'static str {
        match self {
            ExportFormat::Mp4 | ExportFormat::Mov => "libx264",
            ExportFormat::Webm => "libvpx-vp9",
            ExportFormat::Mkv => "libx264",
        }
    }

    pub fn audio_codec(&self) -> &'static str {
        match self {
            ExportFormat::Mp4 | ExportFormat::Mov | ExportFormat::Mkv => "aac",
            ExportFormat::Webm => "libopus",
        }
    }
}

impl VideoCompositor {
    /// Create a new VideoCompositor
    pub fn new(output_dir: PathBuf) -> Self {
        let temp_dir = output_dir.join("temp");
        Self {
            output_dir,
            temp_dir,
            video_codec: "libx264".to_string(),
            audio_codec: "aac".to_string(),
            video_bitrate: "5M".to_string(),
            audio_bitrate: "192k".to_string(),
        }
    }

    /// Initialize compositor (create directories)
    pub fn init(&self) -> PipelineResult<()> {
        std::fs::create_dir_all(&self.output_dir)
            .map_err(|e| PipelineError::IoError(e))?;
        std::fs::create_dir_all(&self.temp_dir)
            .map_err(|e| PipelineError::IoError(e))?;
        Ok(())
    }

    /// Cleanup temporary files
    pub fn cleanup(&self) -> PipelineResult<()> {
        if self.temp_dir.exists() {
            std::fs::remove_dir_all(&self.temp_dir).ok();
        }
        Ok(())
    }

    /// Composite final video from source video and dubbed audio
    pub async fn composite<F>(
        &self,
        source_video: &Path,
        audio_segments: &[ClonedAudioSegment],
        output_path: &Path,
        config: &ExportConfig,
        progress_callback: Option<F>,
    ) -> PipelineResult<PathBuf>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        self.init()?;

        if !source_video.exists() {
            return Err(PipelineError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Source video not found: {}", source_video.display()),
            )));
        }

        // Report start
        if let Some(ref callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 0.0,
                current_segment: None,
                total_segments: None,
                message: "Starting video composition...".to_string(),
            });
        }

        // Step 1: Concatenate audio segments
        let combined_audio = self.concatenate_audio(audio_segments, &progress_callback).await?;

        // Step 2: Replace video audio with dubbed audio
        let final_output = self.replace_audio(
            source_video,
            &combined_audio,
            output_path,
            config,
            &progress_callback,
        ).await?;

        // Cleanup
        self.cleanup()?;

        // Final progress
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 100.0,
                current_segment: None,
                total_segments: None,
                message: format!("Export complete: {}", final_output.display()),
            });
        }

        Ok(final_output)
    }

    /// Concatenate audio segments into a single file
    async fn concatenate_audio<F>(
        &self,
        segments: &[ClonedAudioSegment],
        progress_callback: &Option<F>,
    ) -> PipelineResult<PathBuf>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if let Some(ref callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 20.0,
                current_segment: None,
                total_segments: None,
                message: "Concatenating audio segments...".to_string(),
            });
        }

        let combined_audio = self.temp_dir.join("combined_audio.wav");

        if segments.is_empty() {
            self.create_silence(&combined_audio, 10.0).await?;
            return Ok(combined_audio);
        }

        let mut ordered = segments.to_vec();
        ordered.sort_by(|a, b| a.start_time.partial_cmp(&b.start_time).unwrap_or(std::cmp::Ordering::Equal));

        let mut args: Vec<String> = vec!["-y".to_string()];
        for segment in &ordered {
            args.push("-i".to_string());
            args.push(segment.audio_path.to_string_lossy().to_string());
        }

        let mut filters = Vec::new();
        for (idx, segment) in ordered.iter().enumerate() {
            let delay_ms = (segment.start_time * 1000.0).max(0.0).round() as i64;
            filters.push(format!(
                "[{idx}:a]adelay={delay}|{delay}[a{idx}]",
                idx = idx,
                delay = delay_ms
            ));
        }

        let amix_inputs = (0..ordered.len())
            .map(|i| format!("[a{}]", i))
            .collect::<String>();

        let filter_complex = format!(
            "{}{}{}amix=inputs={}:normalize=0:duration=longest[out]",
            filters.join(";"),
            if !filters.is_empty() { ";" } else { "" },
            amix_inputs,
            ordered.len()
        );

        args.push("-filter_complex".to_string());
        args.push(filter_complex);
        args.push("-map".to_string());
        args.push("[out]".to_string());
        args.extend([
            "-ac".to_string(),
            "1".to_string(),
            "-ar".to_string(),
            "24000".to_string(),
            "-c:a".to_string(),
            "pcm_s16le".to_string(),
            combined_audio.to_string_lossy().to_string(),
        ]);

        let output = Command::new("ffmpeg")
            .args(&args)
            .output()
            .map_err(|e| PipelineError::AudioError(format!("FFmpeg error: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            tracing::warn!("Audio concatenation warning: {}", error);
            // Create silence as fallback
            self.create_silence(&combined_audio, 10.0).await?;
        }

        Ok(combined_audio)
    }

    /// Replace audio in video file
    async fn replace_audio<F>(
        &self,
        video_path: &Path,
        audio_path: &Path,
        output_path: &Path,
        config: &ExportConfig,
        progress_callback: &Option<F>,
    ) -> PipelineResult<PathBuf>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if let Some(ref callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 50.0,
                current_segment: None,
                total_segments: None,
                message: "Merging video and audio...".to_string(),
            });
        }

        let video_codec = config.format.video_codec();
        let audio_codec = config.format.audio_codec();

        let mut args = vec![
            "-y".to_string(),
            "-i".to_string(), video_path.to_str().unwrap().to_string(),
            "-i".to_string(), audio_path.to_str().unwrap().to_string(),
        ];

        // Build filter complex for audio mixing
        if config.include_original_audio {
            // Mix original and dubbed audio
            args.extend([
                "-filter_complex".to_string(),
                format!(
                    "[0:a]volume={}[orig];[1:a]volume=1.0[dub];[orig][dub]amix=inputs=2:duration=longest[out]",
                    config.original_audio_volume
                ),
                "-map".to_string(), "0:v".to_string(),
                "-map".to_string(), "[out]".to_string(),
            ]);
        } else {
            // Replace audio entirely
            args.extend([
                "-map".to_string(), "0:v".to_string(),
                "-map".to_string(), "1:a".to_string(),
            ]);
        }

        // Video encoding settings
        args.extend([
            "-c:v".to_string(), video_codec.to_string(),
            "-b:v".to_string(), config.video_bitrate.clone().unwrap_or(self.video_bitrate.clone()),
            "-c:a".to_string(), audio_codec.to_string(),
            "-b:a".to_string(), config.audio_bitrate.clone().unwrap_or(self.audio_bitrate.clone()),
        ]);

        // Resolution scaling if specified
        if let Some((width, height)) = config.resolution {
            args.extend([
                "-vf".to_string(),
                format!("scale={}:{}", width, height),
            ]);
        }

        // Quality preset
        if video_codec == "libx264" {
            args.extend([
                "-preset".to_string(), "medium".to_string(),
                "-crf".to_string(), "23".to_string(),
            ]);
        }

        // Keep final duration aligned with the shortest stream (typically the video)
        args.push("-shortest".to_string());
        args.push(output_path.to_str().unwrap().to_string());

        if let Some(ref callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 70.0,
                current_segment: None,
                total_segments: None,
                message: "Encoding final video...".to_string(),
            });
        }

        let output = Command::new("ffmpeg")
            .args(&args)
            .output()
            .map_err(|e| PipelineError::VideoError(format!("FFmpeg error: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(PipelineError::VideoError(format!("Video encoding failed: {}", error)));
        }

        Ok(output_path.to_path_buf())
    }

    /// Create a silence audio file
    async fn create_silence(&self, output_path: &Path, duration: f64) -> PipelineResult<()> {
        let output = Command::new("ffmpeg")
            .args([
                "-y",
                "-f", "lavfi",
                "-i", &format!("anullsrc=r=24000:cl=stereo:d={}", duration),
                "-acodec", "pcm_s16le",
                output_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| PipelineError::AudioError(format!("FFmpeg error: {}", e)))?;

        if !output.status.success() {
            // Fallback: create empty file
            std::fs::write(output_path, &[]).ok();
        }

        Ok(())
    }

    /// Export with subtitle track
    pub async fn export_with_subtitles<F>(
        &self,
        video_path: &Path,
        subtitle_path: &Path,
        output_path: &Path,
        progress_callback: Option<F>,
    ) -> PipelineResult<PathBuf>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if let Some(ref callback) = progress_callback {
            callback(PipelineProgress {
                stage: "compositing".to_string(),
                progress: 50.0,
                current_segment: None,
                total_segments: None,
                message: "Adding subtitles...".to_string(),
            });
        }

        let output = Command::new("ffmpeg")
            .args([
                "-y",
                "-i", video_path.to_str().unwrap(),
                "-i", subtitle_path.to_str().unwrap(),
                "-c", "copy",
                "-c:s", "mov_text",
                output_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| PipelineError::VideoError(format!("FFmpeg error: {}", e)))?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(PipelineError::VideoError(format!("Subtitle embedding failed: {}", error)));
        }

        Ok(output_path.to_path_buf())
    }

    /// Generate SRT subtitle file from segments
    pub fn generate_subtitles(
        &self,
        segments: &[(f64, f64, String, String)], // (start, end, original, translated)
        output_path: &Path,
        include_original: bool,
    ) -> PipelineResult<()> {
        let mut srt_content = String::new();

        for (idx, (start, end, original, translated)) in segments.iter().enumerate() {
            let start_time = Self::format_srt_time(*start);
            let end_time = Self::format_srt_time(*end);

            srt_content.push_str(&format!("{}\n", idx + 1));
            srt_content.push_str(&format!("{} --> {}\n", start_time, end_time));

            if include_original {
                srt_content.push_str(&format!("{}\n{}\n", original, translated));
            } else {
                srt_content.push_str(&format!("{}\n", translated));
            }
            srt_content.push('\n');
        }

        std::fs::write(output_path, &srt_content)
            .map_err(|e| PipelineError::IoError(e))?;

        Ok(())
    }

    /// Format time as SRT timestamp (HH:MM:SS,mmm)
    fn format_srt_time(seconds: f64) -> String {
        let hours = (seconds / 3600.0) as u32;
        let minutes = ((seconds % 3600.0) / 60.0) as u32;
        let secs = (seconds % 60.0) as u32;
        let millis = ((seconds % 1.0) * 1000.0) as u32;

        format!("{:02}:{:02}:{:02},{:03}", hours, minutes, secs, millis)
    }

    /// Get supported export formats
    pub fn supported_formats() -> Vec<ExportFormat> {
        vec![
            ExportFormat::Mp4,
            ExportFormat::Webm,
            ExportFormat::Mkv,
            ExportFormat::Mov,
        ]
    }

    /// Get recommended bitrates for different quality levels
    pub fn recommended_bitrates(quality: &str) -> (String, String) {
        match quality {
            "low" => ("2M".to_string(), "128k".to_string()),
            "medium" => ("5M".to_string(), "192k".to_string()),
            "high" => ("10M".to_string(), "256k".to_string()),
            "ultra" => ("20M".to_string(), "320k".to_string()),
            _ => ("5M".to_string(), "192k".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_compositor_creation() {
        let temp = tempdir().unwrap();
        let compositor = VideoCompositor::new(temp.path().to_path_buf());
        assert!(compositor.init().is_ok());
    }

    #[test]
    fn test_srt_time_format() {
        assert_eq!(VideoCompositor::format_srt_time(0.0), "00:00:00,000");
        assert_eq!(VideoCompositor::format_srt_time(65.5), "00:01:05,500");
        assert_eq!(VideoCompositor::format_srt_time(3723.123), "01:02:03,123");
    }

    #[test]
    fn test_export_format() {
        assert_eq!(ExportFormat::Mp4.extension(), "mp4");
        assert_eq!(ExportFormat::Webm.video_codec(), "libvpx-vp9");
        assert_eq!(ExportFormat::Mp4.audio_codec(), "aac");
    }

    #[test]
    fn test_supported_formats() {
        let formats = VideoCompositor::supported_formats();
        assert!(!formats.is_empty());
        assert!(formats.contains(&ExportFormat::Mp4));
    }
}
