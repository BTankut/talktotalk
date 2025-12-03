use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::mpsc;

use crate::audio::AudioExtractor;
use crate::database::{self, ProjectStatus, Segment, SegmentStatus};

static PIPELINE_STATE: OnceCell<Arc<Mutex<PipelineState>>> = OnceCell::new();

#[derive(Debug, Clone, PartialEq)]
pub enum PipelineStage {
    Idle,
    Extracting,
    Transcribing,
    Translating,
    Cloning,
    Syncing,
    Compositing,
    Complete,
    Error,
    Paused,
}

#[derive(Debug)]
struct PipelineState {
    current_project_id: Option<String>,
    stage: PipelineStage,
    is_paused: bool,
    cancel_sender: Option<mpsc::Sender<()>>,
}

impl Default for PipelineState {
    fn default() -> Self {
        PipelineState {
            current_project_id: None,
            stage: PipelineStage::Idle,
            is_paused: false,
            cancel_sender: None,
        }
    }
}

fn get_pipeline_state() -> Arc<Mutex<PipelineState>> {
    PIPELINE_STATE
        .get_or_init(|| Arc::new(Mutex::new(PipelineState::default())))
        .clone()
}

#[derive(Debug, Clone, Serialize)]
struct PipelineProgressEvent {
    progress: f64,
    segment_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
struct PipelineStageCompleteEvent {
    stage: String,
    segments: Option<Vec<super::project::SegmentResponse>>,
}

#[derive(Debug, Clone, Serialize)]
struct PipelineErrorEvent {
    error: String,
}

#[tauri::command]
pub async fn start_pipeline(
    project_id: String,
    app_handle: AppHandle,
) -> Result<(), String> {
    let state = get_pipeline_state();

    // Check if pipeline is already running
    {
        let state_guard = state.lock();
        if state_guard.current_project_id.is_some() && state_guard.stage != PipelineStage::Idle {
            return Err("Pipeline is already running".to_string());
        }
    }

    // Update project status
    database::projects::update_status(&project_id, ProjectStatus::Processing)
        .map_err(|e| e.to_string())?;

    // Create cancel channel
    let (cancel_tx, cancel_rx) = mpsc::channel::<()>(1);

    // Update state
    {
        let mut state_guard = state.lock();
        state_guard.current_project_id = Some(project_id.clone());
        state_guard.stage = PipelineStage::Extracting;
        state_guard.is_paused = false;
        state_guard.cancel_sender = Some(cancel_tx);
    }

    // Spawn pipeline task
    let project_id_clone = project_id.clone();
    let app_handle_clone = app_handle.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        let result = run_pipeline(
            project_id_clone.clone(),
            app_handle_clone.clone(),
            state_clone.clone(),
            cancel_rx,
        )
        .await;

        // Update state on completion
        let mut state_guard = state_clone.lock();
        state_guard.cancel_sender = None;

        match result {
            Ok(_) => {
                state_guard.stage = PipelineStage::Complete;
                let _ = database::projects::update_status(&project_id_clone, ProjectStatus::Completed);
            }
            Err(e) => {
                state_guard.stage = PipelineStage::Error;
                let _ = database::projects::update_status(&project_id_clone, ProjectStatus::Error);
                let _ = app_handle_clone.emit(
                    "pipeline:error",
                    PipelineErrorEvent { error: e },
                );
            }
        }
    });

    Ok(())
}

async fn run_pipeline(
    project_id: String,
    app_handle: AppHandle,
    state: Arc<Mutex<PipelineState>>,
    mut cancel_rx: mpsc::Receiver<()>,
) -> Result<(), String> {
    let project = database::projects::get(&project_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Project not found".to_string())?;

    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let project_dir = app_data_dir.join("projects").join(&project_id);
    std::fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;

    // Stage 1: Extract Audio
    {
        let mut state_guard = state.lock();
        state_guard.stage = PipelineStage::Extracting;
    }

    let audio_path = project_dir.join("audio.wav");
    let extractor = AudioExtractor::new().map_err(|e| e.to_string())?;

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    extractor
        .extract_audio(
            std::path::Path::new(&project.source_video_path),
            &audio_path,
            None,
        )
        .await
        .map_err(|e| e.to_string())?;

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "extracting".to_string(),
            segments: None,
        },
    );

    // Stage 2: Transcribe (placeholder - will use Whisper in PART 9)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused {
            return Ok(());
        }
        state_guard.stage = PipelineStage::Transcribing;
    }

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    // Create dummy segments for now
    let duration = project.total_duration;
    let segment_duration = 5.0; // 5 second segments
    let num_segments = (duration / segment_duration).ceil() as i32;

    let mut segments = Vec::new();
    for i in 0..num_segments {
        let start = i as f64 * segment_duration;
        let end = ((i + 1) as f64 * segment_duration).min(duration);

        let segment = Segment {
            id: 0,
            project_id: project_id.clone(),
            segment_index: i,
            start_time: start,
            end_time: end,
            original_text: Some(format!("[Segment {} - Transcription pending]", i + 1)),
            translated_text: None,
            speaker_id: 0,
            audio_path: None,
            lip_sync_path: None,
            status: SegmentStatus::Transcribed,
        };
        segments.push(segment);

        // Emit progress
        let _ = app_handle.emit(
            "pipeline:progress",
            PipelineProgressEvent {
                progress: (i as f64 / num_segments as f64) * 100.0,
                segment_index: Some(i),
            },
        );

        // Simulate processing time
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    // Save segments to database
    database::segments::create_batch(&segments).map_err(|e| e.to_string())?;

    let segment_responses: Vec<super::project::SegmentResponse> = segments
        .iter()
        .map(|s| super::project::SegmentResponse::from(s.clone()))
        .collect();

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "transcribing".to_string(),
            segments: Some(segment_responses.clone()),
        },
    );

    // Stage 3: Translate (placeholder)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused {
            return Ok(());
        }
        state_guard.stage = PipelineStage::Translating;
    }

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    // Update segments with translations
    let segments = database::segments::get_by_project(&project_id).map_err(|e| e.to_string())?;

    for (i, mut segment) in segments.into_iter().enumerate() {
        segment.translated_text = Some(format!(
            "[Translation pending - {}]",
            project.target_language.to_uppercase()
        ));
        segment.status = SegmentStatus::Translated;
        database::segments::update(&segment).map_err(|e| e.to_string())?;

        let _ = app_handle.emit(
            "pipeline:progress",
            PipelineProgressEvent {
                progress: (i as f64 / num_segments as f64) * 100.0,
                segment_index: Some(i as i32),
            },
        );

        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    let updated_segments = database::segments::get_by_project(&project_id)
        .map_err(|e| e.to_string())?;
    let segment_responses: Vec<super::project::SegmentResponse> = updated_segments
        .iter()
        .map(|s| super::project::SegmentResponse::from(s.clone()))
        .collect();

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "translating".to_string(),
            segments: Some(segment_responses.clone()),
        },
    );

    // Stage 4: Clone Voice (placeholder)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused {
            return Ok(());
        }
        state_guard.stage = PipelineStage::Cloning;
    }

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    // Simulate voice cloning
    for i in 0..num_segments {
        let _ = app_handle.emit(
            "pipeline:progress",
            PipelineProgressEvent {
                progress: (i as f64 / num_segments as f64) * 100.0,
                segment_index: Some(i),
            },
        );
        tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;
    }

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "cloning".to_string(),
            segments: Some(segment_responses.clone()),
        },
    );

    // Stage 5: Lip Sync (placeholder)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused {
            return Ok(());
        }
        state_guard.stage = PipelineStage::Syncing;
    }

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    for i in 0..num_segments {
        let _ = app_handle.emit(
            "pipeline:progress",
            PipelineProgressEvent {
                progress: (i as f64 / num_segments as f64) * 100.0,
                segment_index: Some(i),
            },
        );
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
    }

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "syncing".to_string(),
            segments: Some(segment_responses.clone()),
        },
    );

    // Stage 6: Composite (placeholder)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused {
            return Ok(());
        }
        state_guard.stage = PipelineStage::Compositing;
    }

    // Check for cancellation
    if cancel_rx.try_recv().is_ok() {
        return Err("Pipeline cancelled".to_string());
    }

    for i in 0..10 {
        let _ = app_handle.emit(
            "pipeline:progress",
            PipelineProgressEvent {
                progress: (i as f64 / 10.0) * 100.0,
                segment_index: None,
            },
        );
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "compositing".to_string(),
            segments: None,
        },
    );

    // Update project progress
    database::projects::update_progress(&project_id, duration).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn pause_pipeline(project_id: String) -> Result<(), String> {
    let state = get_pipeline_state();
    let mut state_guard = state.lock();

    if state_guard.current_project_id.as_ref() != Some(&project_id) {
        return Err("Project is not being processed".to_string());
    }

    state_guard.is_paused = true;
    state_guard.stage = PipelineStage::Paused;

    database::projects::update_status(&project_id, ProjectStatus::Paused)
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn resume_pipeline(
    project_id: String,
    app_handle: AppHandle,
) -> Result<(), String> {
    let state = get_pipeline_state();

    {
        let state_guard = state.lock();
        if state_guard.current_project_id.as_ref() != Some(&project_id) {
            return Err("Project is not being processed".to_string());
        }
    }

    // For now, just restart the pipeline
    // In a full implementation, we'd resume from the checkpoint
    start_pipeline(project_id, app_handle).await
}

#[tauri::command]
pub async fn cancel_pipeline(project_id: String) -> Result<(), String> {
    let state = get_pipeline_state();

    // Extract sender before await to avoid holding MutexGuard across await
    let sender = {
        let mut state_guard = state.lock();

        if state_guard.current_project_id.as_ref() != Some(&project_id) {
            return Err("Project is not being processed".to_string());
        }

        state_guard.stage = PipelineStage::Idle;
        state_guard.current_project_id = None;
        state_guard.is_paused = false;

        state_guard.cancel_sender.take()
    };

    // Send cancel signal outside of lock
    if let Some(sender) = sender {
        let _ = sender.send(()).await;
    }

    database::projects::update_status(&project_id, ProjectStatus::Created)
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn export_video(
    project_id: String,
    output_path: String,
    format: String,
) -> Result<(), String> {
    // Placeholder - will implement actual export in PART 9
    tracing::info!(
        "Exporting project {} to {} as {}",
        project_id,
        output_path,
        format
    );
    Ok(())
}
