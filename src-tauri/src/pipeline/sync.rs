use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::Mutex;

use super::{ClonedAudioSegment, LipSyncData, PipelineError, PipelineProgress, PipelineResult, VisemeFrame};

/// Wav2Lip lip synchronization module
/// Generates lip movements that match the dubbed audio
pub struct Wav2LipSync {
    models_dir: PathBuf,
    output_dir: PathBuf,
    frame_rate: f32,
    face_detection_threshold: f32,
    is_loaded: Arc<Mutex<bool>>,
}

/// Face detection result for a video frame
#[derive(Debug, Clone)]
pub struct FaceDetection {
    pub frame_number: u32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub confidence: f32,
}

/// Processed video segment with lip sync
#[derive(Debug, Clone)]
pub struct LipSyncedSegment {
    pub index: usize,
    pub start_frame: u32,
    pub end_frame: u32,
    pub video_path: PathBuf,
    pub frames_processed: u32,
}

impl Wav2LipSync {
    /// Create a new Wav2LipSync instance
    pub fn new(models_dir: PathBuf, output_dir: PathBuf) -> Self {
        Self {
            models_dir,
            output_dir,
            frame_rate: 25.0,
            face_detection_threshold: 0.5,
            is_loaded: Arc::new(Mutex::new(false)),
        }
    }

    /// Load the Wav2Lip model
    pub fn load_model(&self) -> PipelineResult<()> {
        let wav2lip_path = self.models_dir.join("wav2lip.onnx");
        let face_detector_path = self.models_dir.join("face_detector.onnx");

        if !wav2lip_path.exists() {
            tracing::warn!("Wav2Lip model not found at: {}", wav2lip_path.display());
        }
        if !face_detector_path.exists() {
            tracing::warn!("Face detector model not found at: {}", face_detector_path.display());
        }

        // Create output directory
        std::fs::create_dir_all(&self.output_dir)
            .map_err(|e| PipelineError::IoError(e))?;

        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = true;

        tracing::info!("Wav2Lip sync initialized");
        Ok(())
    }

    /// Unload the model to free memory
    pub fn unload_model(&self) -> PipelineResult<()> {
        let mut is_loaded = self.is_loaded.lock();
        *is_loaded = false;
        tracing::info!("Wav2Lip model unloaded");
        Ok(())
    }

    /// Process video and audio to generate lip-synced output
    pub async fn sync_lips<F>(
        &self,
        video_path: &Path,
        audio_segments: &[ClonedAudioSegment],
        progress_callback: Option<F>,
    ) -> PipelineResult<Vec<LipSyncedSegment>>
    where
        F: Fn(PipelineProgress) + Send + Sync,
    {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("Wav2Lip model not loaded".to_string()));
        }

        if !video_path.exists() {
            return Err(PipelineError::IoError(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Video file not found: {}", video_path.display()),
            )));
        }

        let total_segments = audio_segments.len();
        let mut synced_segments = Vec::with_capacity(total_segments);

        // Extract video metadata
        let video_info = self.get_video_info(video_path)?;

        for (idx, audio_segment) in audio_segments.iter().enumerate() {
            // Report progress
            if let Some(ref callback) = progress_callback {
                callback(PipelineProgress {
                    stage: "syncing".to_string(),
                    progress: (idx as f64 / total_segments as f64) * 100.0,
                    current_segment: Some(idx),
                    total_segments: Some(total_segments),
                    message: format!("Syncing lips for segment {}/{}", idx + 1, total_segments),
                });
            }

            // Calculate frame range
            let start_frame = (audio_segment.start_time * video_info.frame_rate as f64) as u32;
            let end_frame = (audio_segment.end_time * video_info.frame_rate as f64) as u32;

            // Process segment
            let synced = self.process_segment(
                video_path,
                &audio_segment.audio_path,
                start_frame,
                end_frame,
                audio_segment.index,
            ).await?;

            synced_segments.push(synced);

            // Simulate processing time
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        // Final progress update
        if let Some(callback) = progress_callback {
            callback(PipelineProgress {
                stage: "syncing".to_string(),
                progress: 100.0,
                current_segment: Some(total_segments),
                total_segments: Some(total_segments),
                message: format!("Lip sync complete: {} segments", total_segments),
            });
        }

        Ok(synced_segments)
    }

    /// Process a single segment
    async fn process_segment(
        &self,
        _video_path: &Path,
        _audio_path: &Path,
        start_frame: u32,
        end_frame: u32,
        segment_index: usize,
    ) -> PipelineResult<LipSyncedSegment> {
        // In production, this would:
        // 1. Extract video frames for the segment
        // 2. Detect faces in each frame
        // 3. Extract audio mel spectrogram
        // 4. Run Wav2Lip inference
        // 5. Blend modified mouth region with original frames
        // 6. Encode output video segment

        let output_path = self.output_dir.join(format!("lip_sync_{:04}.mp4", segment_index));

        // Create placeholder (in production, this would be actual lip-synced video)
        let frames_processed = end_frame - start_frame;

        Ok(LipSyncedSegment {
            index: segment_index,
            start_frame,
            end_frame,
            video_path: output_path,
            frames_processed,
        })
    }

    /// Generate lip sync data (visemes) for a segment
    pub async fn generate_lip_sync_data(
        &self,
        _audio_path: &Path,
        start_frame: u32,
        end_frame: u32,
        segment_index: usize,
    ) -> PipelineResult<LipSyncData> {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("Wav2Lip model not loaded".to_string()));
        }

        // In production, this would analyze audio and generate viseme timing
        let num_frames = end_frame - start_frame;
        let mut viseme_data = Vec::with_capacity(num_frames as usize);

        for frame_num in start_frame..end_frame {
            // Placeholder viseme data
            viseme_data.push(VisemeFrame {
                frame_number: frame_num,
                viseme_id: (frame_num % 15) as u8, // Cycle through visemes
                intensity: 0.8,
            });
        }

        Ok(LipSyncData {
            index: segment_index,
            start_frame,
            end_frame,
            viseme_data,
        })
    }

    /// Detect faces in video frames
    pub async fn detect_faces(&self, video_path: &Path) -> PipelineResult<Vec<FaceDetection>> {
        if !*self.is_loaded.lock() {
            return Err(PipelineError::ModelNotLoaded("Face detector not loaded".to_string()));
        }

        // In production, this would:
        // 1. Sample frames from video
        // 2. Run face detection model
        // 3. Return bounding boxes

        let video_info = self.get_video_info(video_path)?;
        let sample_interval = 30; // Sample every 30 frames

        let mut faces = Vec::new();
        for frame in (0..video_info.total_frames).step_by(sample_interval) {
            faces.push(FaceDetection {
                frame_number: frame as u32,
                x: 0.3,
                y: 0.2,
                width: 0.4,
                height: 0.5,
                confidence: 0.95,
            });
        }

        Ok(faces)
    }

    /// Get video information using FFprobe
    fn get_video_info(&self, video_path: &Path) -> PipelineResult<VideoInfo> {
        use std::process::Command;

        // Get duration
        let duration_output = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-show_entries", "format=duration",
                "-of", "default=noprint_wrappers=1:nokey=1",
                video_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| PipelineError::VideoError(format!("FFprobe error: {}", e)))?;

        let duration: f64 = String::from_utf8_lossy(&duration_output.stdout)
            .trim()
            .parse()
            .unwrap_or(0.0);

        // Get frame rate
        let fps_output = Command::new("ffprobe")
            .args([
                "-v", "error",
                "-select_streams", "v:0",
                "-show_entries", "stream=r_frame_rate",
                "-of", "default=noprint_wrappers=1:nokey=1",
                video_path.to_str().unwrap(),
            ])
            .output()
            .map_err(|e| PipelineError::VideoError(format!("FFprobe error: {}", e)))?;

        let fps_str = String::from_utf8_lossy(&fps_output.stdout);
        let fps = Self::parse_frame_rate(fps_str.trim());

        Ok(VideoInfo {
            duration,
            frame_rate: fps,
            total_frames: (duration * fps as f64) as usize,
        })
    }

    /// Parse frame rate from FFprobe output (e.g., "30/1" or "30")
    fn parse_frame_rate(fps_str: &str) -> f32 {
        if fps_str.contains('/') {
            let parts: Vec<&str> = fps_str.split('/').collect();
            if parts.len() == 2 {
                let num: f32 = parts[0].parse().unwrap_or(25.0);
                let den: f32 = parts[1].parse().unwrap_or(1.0);
                return num / den;
            }
        }
        fps_str.parse().unwrap_or(25.0)
    }

    /// Set face detection threshold
    pub fn set_face_threshold(&mut self, threshold: f32) {
        self.face_detection_threshold = threshold.clamp(0.0, 1.0);
    }

    /// Get the standard viseme set
    pub fn get_viseme_set() -> Vec<(&'static str, &'static str)> {
        vec![
            ("sil", "Silence"),
            ("PP", "Bilabial plosive (p, b, m)"),
            ("FF", "Labiodental (f, v)"),
            ("TH", "Dental (th)"),
            ("DD", "Alveolar (d, t, n)"),
            ("kk", "Velar (k, g)"),
            ("CH", "Postalveolar (ch, j, sh)"),
            ("SS", "Sibilant (s, z)"),
            ("nn", "Alveolar nasal (n)"),
            ("RR", "Rhotic (r)"),
            ("aa", "Open vowel (a)"),
            ("E", "Front vowel (e)"),
            ("I", "Close front vowel (i)"),
            ("O", "Back vowel (o)"),
            ("U", "Close back vowel (u)"),
        ]
    }
}

/// Video metadata
#[derive(Debug, Clone)]
struct VideoInfo {
    duration: f64,
    frame_rate: f32,
    total_frames: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_sync_creation() {
        let temp = tempdir().unwrap();
        let sync = Wav2LipSync::new(
            temp.path().to_path_buf(),
            temp.path().join("output"),
        );
        assert!(!*sync.is_loaded.lock());
    }

    #[test]
    fn test_parse_frame_rate() {
        assert_eq!(Wav2LipSync::parse_frame_rate("30/1"), 30.0);
        // 24000/1001 ≈ 23.976 (allow small floating point difference)
        assert!((Wav2LipSync::parse_frame_rate("24000/1001") - 23.976).abs() < 0.001);
        assert_eq!(Wav2LipSync::parse_frame_rate("25"), 25.0);
    }

    #[test]
    fn test_viseme_set() {
        let visemes = Wav2LipSync::get_viseme_set();
        assert!(!visemes.is_empty());
        assert!(visemes.iter().any(|(id, _)| *id == "sil"));
    }
}
