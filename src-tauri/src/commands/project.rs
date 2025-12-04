use serde::{Deserialize, Serialize};
use tauri::Manager;
use uuid::Uuid;

use crate::audio::AudioExtractor;
use crate::database::{self, Project, ProjectStatus, Segment, SegmentStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectResponse {
    pub id: String,
    pub name: String,
    #[serde(rename = "sourceVideoPath")]
    pub source_video_path: String,
    #[serde(rename = "outputVideoPath")]
    pub output_video_path: Option<String>,
    #[serde(rename = "outputFileName")]
    pub output_file_name: Option<String>,
    #[serde(rename = "outputFileSize")]
    pub output_file_size: Option<u64>,
    #[serde(rename = "outputUpdatedAt")]
    pub output_updated_at: Option<String>,
    #[serde(rename = "sourceLanguage")]
    pub source_language: String,
    #[serde(rename = "targetLanguage")]
    pub target_language: String,
    pub status: String,
    #[serde(rename = "totalDuration")]
    pub total_duration: f64,
    #[serde(rename = "processedDuration")]
    pub processed_duration: f64,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

impl From<Project> for ProjectResponse {
    fn from(p: Project) -> Self {
        ProjectResponse {
            id: p.id,
            name: p.name,
            source_video_path: p.source_video_path,
            output_video_path: None,
            output_file_name: None,
            output_file_size: None,
            output_updated_at: None,
            source_language: p.source_language,
            target_language: p.target_language,
            status: p.status.to_string(),
            total_duration: p.total_duration,
            processed_duration: p.processed_duration,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentResponse {
    pub id: i64,
    #[serde(rename = "projectId")]
    pub project_id: String,
    #[serde(rename = "segmentIndex")]
    pub segment_index: i32,
    #[serde(rename = "startTime")]
    pub start_time: f64,
    #[serde(rename = "endTime")]
    pub end_time: f64,
    #[serde(rename = "originalText")]
    pub original_text: Option<String>,
    #[serde(rename = "translatedText")]
    pub translated_text: Option<String>,
    #[serde(rename = "speakerId")]
    pub speaker_id: i32,
    #[serde(rename = "audioPath")]
    pub audio_path: Option<String>,
    #[serde(rename = "lipSyncPath")]
    pub lip_sync_path: Option<String>,
    pub status: String,
}

impl From<Segment> for SegmentResponse {
    fn from(s: Segment) -> Self {
        SegmentResponse {
            id: s.id,
            project_id: s.project_id,
            segment_index: s.segment_index,
            start_time: s.start_time,
            end_time: s.end_time,
            original_text: s.original_text,
            translated_text: s.translated_text,
            speaker_id: s.speaker_id,
            audio_path: s.audio_path,
            lip_sync_path: s.lip_sync_path,
            status: s.status.to_string(),
        }
    }
}

#[tauri::command]
pub async fn create_project(
    name: String,
    video_path: String,
    target_lang: String,
) -> Result<ProjectResponse, String> {
    // Validate video file exists
    if !std::path::Path::new(&video_path).exists() {
        return Err("Video file not found".to_string());
    }

    // Get video duration
    let extractor = AudioExtractor::new().map_err(|e| e.to_string())?;
    let duration = extractor
        .get_video_duration(std::path::Path::new(&video_path))
        .map_err(|e| e.to_string())?;

    let project = Project {
        id: Uuid::new_v4().to_string(),
        name,
        source_video_path: video_path,
        source_language: "auto".to_string(),
        target_language: target_lang,
        status: ProjectStatus::Created,
        total_duration: duration,
        processed_duration: 0.0,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };

    database::projects::create(&project).map_err(|e| e.to_string())?;

    tracing::info!("Created project: {} ({})", project.name, project.id);
    Ok(ProjectResponse::from(project))
}

#[tauri::command]
pub async fn get_projects(app_handle: tauri::AppHandle) -> Result<Vec<ProjectResponse>, String> {
    let projects = database::projects::get_all().map_err(|e| e.to_string())?;
    Ok(projects
        .into_iter()
        .map(|p| attach_paths(&app_handle, p))
        .collect())
}

#[tauri::command]
pub async fn get_project(app_handle: tauri::AppHandle, id: String) -> Result<ProjectResponse, String> {
    let project = database::projects::get(&id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Project not found".to_string())?;

    Ok(attach_paths(&app_handle, project))
}

#[tauri::command]
pub async fn delete_project(id: String) -> Result<(), String> {
    // Delete segments first
    database::segments::delete_by_project(&id).map_err(|e| e.to_string())?;

    // Delete checkpoints
    database::checkpoints::delete_by_project(&id).map_err(|e| e.to_string())?;

    // Delete speakers
    database::speakers::delete_by_project(&id).map_err(|e| e.to_string())?;

    // Delete project
    database::projects::delete(&id).map_err(|e| e.to_string())?;

    tracing::info!("Deleted project: {}", id);
    Ok(())
}

#[tauri::command]
pub async fn get_segments(project_id: String) -> Result<Vec<SegmentResponse>, String> {
    let segments = database::segments::get_by_project(&project_id).map_err(|e| e.to_string())?;
    Ok(segments.into_iter().map(SegmentResponse::from).collect())
}

#[tauri::command]
pub async fn update_segment(
    id: i64,
    translated_text: Option<String>,
) -> Result<(), String> {
    // Get existing segment
    let segments = database::segments::get_by_project("")
        .map_err(|e| e.to_string())?;

    let mut segment = segments
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| "Segment not found".to_string())?;

    if let Some(text) = translated_text {
        segment.translated_text = Some(text);
    }

    database::segments::update(&segment).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveformData {
    pub samples: Vec<f32>,
    #[serde(rename = "sampleRate")]
    pub sample_rate: u32,
    pub duration: f64,
}

#[tauri::command]
pub async fn get_waveform(
    project_id: String,
    app_handle: tauri::AppHandle,
) -> Result<WaveformData, String> {
    let project = database::projects::get(&project_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Project not found".to_string())?;

    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let audio_path = app_data_dir
        .join("projects")
        .join(&project_id)
        .join("audio.wav");

    // If audio doesn't exist yet, return empty waveform
    if !audio_path.exists() {
        return Ok(WaveformData {
            samples: vec![],
            sample_rate: 16000,
            duration: project.total_duration,
        });
    }

    let samples = crate::audio::generate_waveform(&audio_path, 500)
        .map_err(|e| e.to_string())?;

    Ok(WaveformData {
        samples,
        sample_rate: 16000,
        duration: project.total_duration,
    })
}

#[tauri::command]
pub async fn select_video_file() -> Result<Option<String>, String> {
    // This will be handled by the frontend using @tauri-apps/plugin-dialog
    Ok(None)
}

#[tauri::command]
pub async fn select_output_path(_default_name: String) -> Result<Option<String>, String> {
    // This will be handled by the frontend using @tauri-apps/plugin-dialog
    Ok(None)
}

fn attach_paths(app_handle: &tauri::AppHandle, project: Project) -> ProjectResponse {
    let mut resp = ProjectResponse::from(project);

    if let Some(meta) = find_output_file(app_handle, &resp.id, &resp.name) {
        resp.output_video_path = Some(meta.path);
        resp.output_file_name = Some(meta.file_name);
        resp.output_file_size = Some(meta.size);
        resp.output_updated_at = Some(meta.modified);
    }

    resp
}

struct OutputMeta {
    path: String,
    file_name: String,
    size: u64,
    modified: String,
}

fn find_output_file(app_handle: &tauri::AppHandle, project_id: &str, project_name: &str) -> Option<OutputMeta> {
    let candidates = build_output_candidates(app_handle, project_id, project_name);

    for path in candidates {
        if let Ok(meta) = std::fs::metadata(&path) {
            if meta.is_file() {
                let modified = meta.modified().ok().map(|t| {
                    let dt: chrono::DateTime<chrono::Utc> = t.into();
                    dt.to_rfc3339()
                });
                return Some(OutputMeta {
                    path: path.to_string_lossy().to_string(),
                    file_name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                    size: meta.len(),
                    modified: modified.unwrap_or_else(|| chrono::Utc::now().to_rfc3339()),
                });
            }
        }
    }
    None
}

fn build_output_candidates(app_handle: &tauri::AppHandle, project_id: &str, project_name: &str) -> Vec<std::path::PathBuf> {
    let mut candidates = Vec::new();

    // Tauri app data dir (GUI pipeline)
    if let Ok(app_data_dir) = app_handle.path().app_data_dir() {
        let base = app_data_dir.join("projects").join(project_id).join("output");
        candidates.push(base.join("final.mp4"));
        candidates.push(base.join(format!("{}.mp4", sanitize_filename(project_name))));
    }

    // CLI/data dir fallback
    if let Some(local_dir) = dirs::data_local_dir() {
        let base = local_dir.join("talktotalk").join("data").join(project_id).join("output");
        candidates.push(base.join("final.mp4"));
        candidates.push(base.join(format!("{}.mp4", sanitize_filename(project_name))));
    }

    candidates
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
