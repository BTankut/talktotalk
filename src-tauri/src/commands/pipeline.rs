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

use crate::pipeline::{
    composite::ExportConfig,
    WhisperSTT, NLLBTranslator, XTTSCloner, Wav2LipSync, VideoCompositor, clone::VoiceProfile,
};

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

    let models_dir = app_data_dir.join("models");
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

    // Define progress callback helper
    let app_handle_clone = app_handle.clone();
    let progress_callback = move |p: crate::pipeline::PipelineProgress| {
        let _ = app_handle_clone.emit("pipeline:progress", PipelineProgressEvent {
            progress: p.progress,
            segment_index: p.current_segment.map(|i| i as i32),
        });
    };

    // Run extraction
    if !audio_path.exists() {
        extractor
            .extract_audio(
                std::path::Path::new(&project.source_video_path),
                &audio_path,
                None, // TODO: adapt AudioExtractor to use the generic callback or channel
            )
            .await
            .map_err(|e| e.to_string())?;
    }

    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "extracting".to_string(),
            segments: None,
        },
    );

    // Stage 2: Transcribe
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused { return Ok(()); }
        state_guard.stage = PipelineStage::Transcribing;
    }
    if cancel_rx.try_recv().is_ok() { return Err("Pipeline cancelled".to_string()); }

    let whisper = WhisperSTT::new(models_dir.clone());
    whisper.load_model("whisper-medium-int8").map_err(|e| e.to_string())?;
    
    // Use Arc for callback to be cloned
    let callback_clone = Arc::new(progress_callback);
    
    let transcribed_segments = whisper.transcribe(
        &audio_path,
        Some("auto"), // source language
        Some(|p| callback_clone(p)),
    ).await.map_err(|e| e.to_string())?;

    // Save to DB (convert TranscribedSegment to DB Segment)
    let mut db_segments = Vec::new();
    for ts in &transcribed_segments {
        db_segments.push(Segment {
            id: 0, // Auto-inc
            project_id: project_id.clone(),
            segment_index: ts.index as i32,
            start_time: ts.start_time,
            end_time: ts.end_time,
            original_text: Some(ts.text.clone()),
            translated_text: None,
            speaker_id: ts.speaker_id.unwrap_or(0),
            audio_path: None,
            lip_sync_path: None,
            status: SegmentStatus::Transcribed,
        });
    }
    // Clear existing and create new
    let _ = database::segments::delete_by_project(&project_id); 
    database::segments::create_batch(&db_segments).map_err(|e| e.to_string())?;

    let segment_responses: Vec<super::project::SegmentResponse> = db_segments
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

    // Stage 3: Translate
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused { return Ok(()); }
        state_guard.stage = PipelineStage::Translating;
    }
    if cancel_rx.try_recv().is_ok() { return Err("Pipeline cancelled".to_string()); }

    let translator = NLLBTranslator::new(models_dir.clone());
    translator.load_model().map_err(|e| e.to_string())?;

    let translated_segments = translator.translate(
        &transcribed_segments,
        &project.source_language, 
        &project.target_language,
        Some(|p| callback_clone(p)),
    ).await.map_err(|e| e.to_string())?;

    // Update DB
    let mut current_segments = database::segments::get_by_project(&project_id).map_err(|e| e.to_string())?;
    for (i, trans) in translated_segments.iter().enumerate() {
        if let Some(seg) = current_segments.get_mut(i) {
            seg.translated_text = Some(trans.translated_text.clone());
            seg.status = SegmentStatus::Translated;
            database::segments::update(seg).map_err(|e| e.to_string())?;
        }
    }

    // Re-fetch for response
    let updated_segments = database::segments::get_by_project(&project_id).map_err(|e| e.to_string())?;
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

    // Stage 4: Clone Voice
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused { return Ok(()); }
        state_guard.stage = PipelineStage::Cloning;
    }
    if cancel_rx.try_recv().is_ok() { return Err("Pipeline cancelled".to_string()); }

    let cloner = XTTSCloner::new(models_dir.clone(), project_dir.join("segments"));
    cloner.load_model().map_err(|e| e.to_string())?;
    
    // Extract embedding from original audio (mock)
    cloner.extract_voice_embedding(&audio_path, 0).await.map_err(|e| e.to_string())?;

    let cloned_audio_segments = cloner
        .clone_voice(
            &translated_segments,
            &project.target_language,
            false, // prefer_offline_tts
            VoiceProfile::Male, // default to male voice until UI toggle exists
            Some(|p| callback_clone(p)),
        )
        .await
        .map_err(|e| e.to_string())?;

    // Update DB with audio paths
    for (i, cloned) in cloned_audio_segments.iter().enumerate() {
        if let Some(seg) = current_segments.get_mut(i) {
            seg.audio_path = Some(cloned.audio_path.to_string_lossy().to_string());
            seg.status = SegmentStatus::Cloned;
            database::segments::update(seg).map_err(|e| e.to_string())?;
        }
    }
    
    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "cloning".to_string(),
            segments: None, // Segments didn't change structurally, just paths
        },
    );

    // Stage 5: Lip Sync
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused { return Ok(()); }
        state_guard.stage = PipelineStage::Syncing;
    }
    if cancel_rx.try_recv().is_ok() { return Err("Pipeline cancelled".to_string()); }

    let syncer = Wav2LipSync::new(models_dir.clone(), project_dir.join("video_segments"));
    syncer.load_model().map_err(|e| e.to_string())?;

    let _synced_segments = syncer.sync_lips(
        std::path::Path::new(&project.source_video_path),
        &cloned_audio_segments,
        Some(|p| callback_clone(p)),
    ).await.map_err(|e| e.to_string())?;

     let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "syncing".to_string(),
            segments: None,
        },
    );

    // Stage 6: Composite (Placeholder for now as module is empty)
    {
        let mut state_guard = state.lock();
        if state_guard.is_paused { return Ok(()); }
        state_guard.stage = PipelineStage::Compositing;
    }
    if cancel_rx.try_recv().is_ok() { return Err("Pipeline cancelled".to_string()); }

    // Compose final video with dubbed audio
    let compositor = VideoCompositor::new(project_dir.join("output"));
    let base_name = sanitize_filename(&project.name);
    let export_path = project_dir.join("output").join(format!("{}.mp4", base_name));
    let export_config = ExportConfig::default();

    let _final_output = compositor.composite(
        std::path::Path::new(&project.source_video_path),
        &cloned_audio_segments,
        &export_path,
        &export_config,
        Some(|p| callback_clone(p)),
    ).await.map_err(|e| e.to_string())?;

    // Legacy final.mp4 copy for compatibility
    let legacy_path = project_dir.join("output").join("final.mp4");
    let _ = std::fs::copy(&export_path, &legacy_path);
    
    let _ = app_handle.emit(
        "pipeline:stage_complete",
        PipelineStageCompleteEvent {
            stage: "compositing".to_string(),
            segments: None,
        },
    );
    
    // Update project progress
    database::projects::update_progress(&project_id, project.total_duration).map_err(|e| e.to_string())?;

    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    let mut sanitized = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            sanitized.push(ch);
        } else if ch.is_whitespace() {
            sanitized.push('_');
        }
    }
    if sanitized.is_empty() {
        "dubbed".to_string()
    } else {
        sanitized
    }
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
