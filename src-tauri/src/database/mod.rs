use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

static DATABASE: OnceCell<Mutex<Connection>> = OnceCell::new();

const SCHEMA: &str = include_str!("schema.sql");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub source_video_path: String,
    pub source_language: String,
    pub target_language: String,
    pub status: ProjectStatus,
    pub total_duration: f64,
    pub processed_duration: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    Created,
    Processing,
    Paused,
    Completed,
    Error,
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectStatus::Created => write!(f, "created"),
            ProjectStatus::Processing => write!(f, "processing"),
            ProjectStatus::Paused => write!(f, "paused"),
            ProjectStatus::Completed => write!(f, "completed"),
            ProjectStatus::Error => write!(f, "error"),
        }
    }
}

impl From<String> for ProjectStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "created" => ProjectStatus::Created,
            "processing" => ProjectStatus::Processing,
            "paused" => ProjectStatus::Paused,
            "completed" => ProjectStatus::Completed,
            "error" => ProjectStatus::Error,
            _ => ProjectStatus::Created,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub id: i64,
    pub project_id: String,
    pub segment_index: i32,
    pub start_time: f64,
    pub end_time: f64,
    pub original_text: Option<String>,
    pub translated_text: Option<String>,
    pub speaker_id: i32,
    pub audio_path: Option<String>,
    pub lip_sync_path: Option<String>,
    pub status: SegmentStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SegmentStatus {
    Pending,
    Transcribed,
    Translated,
    Cloned,
    Synced,
    Error,
}

impl std::fmt::Display for SegmentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SegmentStatus::Pending => write!(f, "pending"),
            SegmentStatus::Transcribed => write!(f, "transcribed"),
            SegmentStatus::Translated => write!(f, "translated"),
            SegmentStatus::Cloned => write!(f, "cloned"),
            SegmentStatus::Synced => write!(f, "synced"),
            SegmentStatus::Error => write!(f, "error"),
        }
    }
}

impl From<String> for SegmentStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "pending" => SegmentStatus::Pending,
            "transcribed" => SegmentStatus::Transcribed,
            "translated" => SegmentStatus::Translated,
            "cloned" => SegmentStatus::Cloned,
            "synced" => SegmentStatus::Synced,
            "error" => SegmentStatus::Error,
            _ => SegmentStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: i64,
    pub project_id: String,
    pub stage: String,
    pub segment_index: i32,
    pub data: Option<Vec<u8>>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setting {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Speaker {
    pub id: i64,
    pub project_id: String,
    pub name: String,
    pub voice_embedding: Option<Vec<u8>>,
    pub sample_audio_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub model_type: String,
    pub file_path: String,
    pub file_size: i64,
    pub checksum: Option<String>,
    pub version: String,
    pub status: ModelStatus,
    pub download_progress: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ModelStatus {
    Pending,
    Downloading,
    Ready,
    Error,
}

impl std::fmt::Display for ModelStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelStatus::Pending => write!(f, "pending"),
            ModelStatus::Downloading => write!(f, "downloading"),
            ModelStatus::Ready => write!(f, "ready"),
            ModelStatus::Error => write!(f, "error"),
        }
    }
}

impl From<String> for ModelStatus {
    fn from(s: String) -> Self {
        match s.as_str() {
            "pending" => ModelStatus::Pending,
            "downloading" => ModelStatus::Downloading,
            "ready" => ModelStatus::Ready,
            "error" => ModelStatus::Error,
            _ => ModelStatus::Pending,
        }
    }
}

pub fn init_database(app_data_dir: PathBuf) -> Result<()> {
    let db_path = app_data_dir.join("talktotalk.db");

    // Create directory if it doesn't exist
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let conn = Connection::open(&db_path)
        .with_context(|| format!("Failed to open database at {:?}", db_path))?;

    // Enable foreign keys
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;

    // Run schema
    conn.execute_batch(SCHEMA)
        .context("Failed to initialize database schema")?;

    DATABASE
        .set(Mutex::new(conn))
        .map_err(|_| anyhow::anyhow!("Database already initialized"))?;

    tracing::info!("Database initialized at {:?}", db_path);
    Ok(())
}

fn get_connection() -> &'static Mutex<Connection> {
    DATABASE.get().expect("Database not initialized")
}

// Project CRUD operations
pub mod projects {
    use super::*;

    pub fn create(project: &Project) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "INSERT INTO projects (id, name, source_video_path, source_language, target_language, status, total_duration, processed_duration)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                project.id,
                project.name,
                project.source_video_path,
                project.source_language,
                project.target_language,
                project.status.to_string(),
                project.total_duration,
                project.processed_duration,
            ],
        )?;
        Ok(())
    }

    pub fn get(id: &str) -> Result<Option<Project>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, source_video_path, source_language, target_language, status, total_duration, processed_duration, created_at, updated_at
             FROM projects WHERE id = ?1"
        )?;

        let project = stmt.query_row(params![id], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                source_video_path: row.get(2)?,
                source_language: row.get(3)?,
                target_language: row.get(4)?,
                status: ProjectStatus::from(row.get::<_, String>(5)?),
                total_duration: row.get(6)?,
                processed_duration: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        });

        match project {
            Ok(p) => Ok(Some(p)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get_all() -> Result<Vec<Project>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, source_video_path, source_language, target_language, status, total_duration, processed_duration, created_at, updated_at
             FROM projects ORDER BY updated_at DESC"
        )?;

        let projects = stmt.query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                source_video_path: row.get(2)?,
                source_language: row.get(3)?,
                target_language: row.get(4)?,
                status: ProjectStatus::from(row.get::<_, String>(5)?),
                total_duration: row.get(6)?,
                processed_duration: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;

        projects.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn update_status(id: &str, status: ProjectStatus) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE projects SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![status.to_string(), id],
        )?;
        Ok(())
    }

    pub fn update_progress(id: &str, processed_duration: f64) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE projects SET processed_duration = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![processed_duration, id],
        )?;
        Ok(())
    }

    pub fn delete(id: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        Ok(())
    }
}

// Segment CRUD operations
pub mod segments {
    use super::*;

    pub fn create(segment: &Segment) -> Result<i64> {
        let conn = get_connection().lock();
        conn.execute(
            "INSERT INTO segments (project_id, segment_index, start_time, end_time, original_text, translated_text, speaker_id, audio_path, lip_sync_path, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                segment.project_id,
                segment.segment_index,
                segment.start_time,
                segment.end_time,
                segment.original_text,
                segment.translated_text,
                segment.speaker_id,
                segment.audio_path,
                segment.lip_sync_path,
                segment.status.to_string(),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn create_batch(segments: &[Segment]) -> Result<()> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "INSERT INTO segments (project_id, segment_index, start_time, end_time, original_text, translated_text, speaker_id, audio_path, lip_sync_path, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)"
        )?;

        for segment in segments {
            stmt.execute(params![
                segment.project_id,
                segment.segment_index,
                segment.start_time,
                segment.end_time,
                segment.original_text,
                segment.translated_text,
                segment.speaker_id,
                segment.audio_path,
                segment.lip_sync_path,
                segment.status.to_string(),
            ])?;
        }
        Ok(())
    }

    pub fn get_by_project(project_id: &str) -> Result<Vec<Segment>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, project_id, segment_index, start_time, end_time, original_text, translated_text, speaker_id, audio_path, lip_sync_path, status
             FROM segments WHERE project_id = ?1 ORDER BY segment_index"
        )?;

        let segments = stmt.query_map(params![project_id], |row| {
            Ok(Segment {
                id: row.get(0)?,
                project_id: row.get(1)?,
                segment_index: row.get(2)?,
                start_time: row.get(3)?,
                end_time: row.get(4)?,
                original_text: row.get(5)?,
                translated_text: row.get(6)?,
                speaker_id: row.get(7)?,
                audio_path: row.get(8)?,
                lip_sync_path: row.get(9)?,
                status: SegmentStatus::from(row.get::<_, String>(10)?),
            })
        })?;

        segments.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn update(segment: &Segment) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE segments SET original_text = ?1, translated_text = ?2, speaker_id = ?3, audio_path = ?4, lip_sync_path = ?5, status = ?6, updated_at = CURRENT_TIMESTAMP
             WHERE id = ?7",
            params![
                segment.original_text,
                segment.translated_text,
                segment.speaker_id,
                segment.audio_path,
                segment.lip_sync_path,
                segment.status.to_string(),
                segment.id,
            ],
        )?;
        Ok(())
    }

    pub fn update_status(id: i64, status: SegmentStatus) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE segments SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![status.to_string(), id],
        )?;
        Ok(())
    }

    pub fn delete_by_project(project_id: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute("DELETE FROM segments WHERE project_id = ?1", params![project_id])?;
        Ok(())
    }
}

// Checkpoint operations
pub mod checkpoints {
    use super::*;

    pub fn save(checkpoint: &Checkpoint) -> Result<i64> {
        let conn = get_connection().lock();

        // Delete existing checkpoint for this project and stage
        conn.execute(
            "DELETE FROM checkpoints WHERE project_id = ?1 AND stage = ?2",
            params![checkpoint.project_id, checkpoint.stage],
        )?;

        conn.execute(
            "INSERT INTO checkpoints (project_id, stage, segment_index, data)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                checkpoint.project_id,
                checkpoint.stage,
                checkpoint.segment_index,
                checkpoint.data,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_latest(project_id: &str) -> Result<Option<Checkpoint>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, project_id, stage, segment_index, data, created_at
             FROM checkpoints WHERE project_id = ?1 ORDER BY created_at DESC LIMIT 1"
        )?;

        let checkpoint = stmt.query_row(params![project_id], |row| {
            Ok(Checkpoint {
                id: row.get(0)?,
                project_id: row.get(1)?,
                stage: row.get(2)?,
                segment_index: row.get(3)?,
                data: row.get(4)?,
                created_at: row.get(5)?,
            })
        });

        match checkpoint {
            Ok(c) => Ok(Some(c)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn delete_by_project(project_id: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute("DELETE FROM checkpoints WHERE project_id = ?1", params![project_id])?;
        Ok(())
    }
}

// Settings operations
pub mod settings {
    use super::*;

    pub fn get(key: &str) -> Result<Option<String>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;

        let value = stmt.query_row(params![key], |row| row.get(0));

        match value {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set(key: &str, value: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_all() -> Result<Vec<Setting>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;

        let settings = stmt.query_map([], |row| {
            Ok(Setting {
                key: row.get(0)?,
                value: row.get(1)?,
            })
        })?;

        settings.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }
}

// Model operations
pub mod models {
    use super::*;

    pub fn create(model: &Model) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "INSERT INTO models (id, name, model_type, file_path, file_size, checksum, version, status, download_progress)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                model.id,
                model.name,
                model.model_type,
                model.file_path,
                model.file_size,
                model.checksum,
                model.version,
                model.status.to_string(),
                model.download_progress,
            ],
        )?;
        Ok(())
    }

    pub fn get(id: &str) -> Result<Option<Model>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, model_type, file_path, file_size, checksum, version, status, download_progress
             FROM models WHERE id = ?1"
        )?;

        let model = stmt.query_row(params![id], |row| {
            Ok(Model {
                id: row.get(0)?,
                name: row.get(1)?,
                model_type: row.get(2)?,
                file_path: row.get(3)?,
                file_size: row.get(4)?,
                checksum: row.get(5)?,
                version: row.get(6)?,
                status: ModelStatus::from(row.get::<_, String>(7)?),
                download_progress: row.get(8)?,
            })
        });

        match model {
            Ok(m) => Ok(Some(m)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get_all() -> Result<Vec<Model>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, model_type, file_path, file_size, checksum, version, status, download_progress
             FROM models ORDER BY model_type"
        )?;

        let models = stmt.query_map([], |row| {
            Ok(Model {
                id: row.get(0)?,
                name: row.get(1)?,
                model_type: row.get(2)?,
                file_path: row.get(3)?,
                file_size: row.get(4)?,
                checksum: row.get(5)?,
                version: row.get(6)?,
                status: ModelStatus::from(row.get::<_, String>(7)?),
                download_progress: row.get(8)?,
            })
        })?;

        models.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn get_by_type(model_type: &str) -> Result<Option<Model>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, name, model_type, file_path, file_size, checksum, version, status, download_progress
             FROM models WHERE model_type = ?1 AND status = 'ready' LIMIT 1"
        )?;

        let model = stmt.query_row(params![model_type], |row| {
            Ok(Model {
                id: row.get(0)?,
                name: row.get(1)?,
                model_type: row.get(2)?,
                file_path: row.get(3)?,
                file_size: row.get(4)?,
                checksum: row.get(5)?,
                version: row.get(6)?,
                status: ModelStatus::from(row.get::<_, String>(7)?),
                download_progress: row.get(8)?,
            })
        });

        match model {
            Ok(m) => Ok(Some(m)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn update_status(id: &str, status: ModelStatus) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE models SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![status.to_string(), id],
        )?;
        Ok(())
    }

    pub fn update_progress(id: &str, progress: f64) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE models SET download_progress = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            params![progress, id],
        )?;
        Ok(())
    }

    pub fn delete(id: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute("DELETE FROM models WHERE id = ?1", params![id])?;
        Ok(())
    }
}

// Speaker operations
pub mod speakers {
    use super::*;

    pub fn create(speaker: &Speaker) -> Result<i64> {
        let conn = get_connection().lock();
        conn.execute(
            "INSERT INTO speakers (project_id, name, voice_embedding, sample_audio_path)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                speaker.project_id,
                speaker.name,
                speaker.voice_embedding,
                speaker.sample_audio_path,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_by_project(project_id: &str) -> Result<Vec<Speaker>> {
        let conn = get_connection().lock();
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, voice_embedding, sample_audio_path
             FROM speakers WHERE project_id = ?1"
        )?;

        let speakers = stmt.query_map(params![project_id], |row| {
            Ok(Speaker {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                voice_embedding: row.get(3)?,
                sample_audio_path: row.get(4)?,
            })
        })?;

        speakers.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn update_embedding(id: i64, embedding: &[u8]) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute(
            "UPDATE speakers SET voice_embedding = ?1 WHERE id = ?2",
            params![embedding, id],
        )?;
        Ok(())
    }

    pub fn delete_by_project(project_id: &str) -> Result<()> {
        let conn = get_connection().lock();
        conn.execute("DELETE FROM speakers WHERE project_id = ?1", params![project_id])?;
        Ok(())
    }
}

// CLI-compatible initialization
pub fn init() -> Result<()> {
    let data_dir = dirs::data_local_dir()
        .context("Could not find data directory")?
        .join("talktotalk");
    init_database(data_dir)
}

// Re-export for CLI compatibility - extended Project struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectCompat {
    pub id: String,
    pub name: String,
    pub video_path: String,
    pub audio_path: Option<String>,
    pub source_language: String,
    pub target_language: String,
    pub status: ProjectStatus,
    pub created_at: String,
    pub updated_at: String,
    pub duration: Option<f64>,
    pub frame_rate: Option<f32>,
    pub resolution: Option<String>,
}

// Extended segment struct for CLI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentCompat {
    pub id: i64,
    pub project_id: String,
    pub index: i32,
    pub start_time: f64,
    pub end_time: f64,
    pub original_text: String,
    pub translated_text: Option<String>,
    pub speaker_id: Option<i32>,
    pub status: SegmentStatus,
}

// CLI-compatible project operations
impl ProjectCompat {
    pub fn to_project(&self) -> Project {
        Project {
            id: self.id.clone(),
            name: self.name.clone(),
            source_video_path: self.video_path.clone(),
            source_language: self.source_language.clone(),
            target_language: self.target_language.clone(),
            status: self.status.clone(),
            total_duration: self.duration.unwrap_or(0.0),
            processed_duration: 0.0,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
        }
    }

    pub fn from_project(p: Project) -> Self {
        Self {
            id: p.id,
            name: p.name,
            video_path: p.source_video_path,
            audio_path: None,
            source_language: p.source_language,
            target_language: p.target_language,
            status: p.status,
            created_at: p.created_at,
            updated_at: p.updated_at,
            duration: Some(p.total_duration),
            frame_rate: None,
            resolution: None,
        }
    }
}

impl SegmentCompat {
    pub fn to_segment(&self) -> Segment {
        Segment {
            id: self.id,
            project_id: self.project_id.clone(),
            segment_index: self.index,
            start_time: self.start_time,
            end_time: self.end_time,
            original_text: Some(self.original_text.clone()),
            translated_text: self.translated_text.clone(),
            speaker_id: self.speaker_id.unwrap_or(0),
            audio_path: None,
            lip_sync_path: None,
            status: self.status.clone(),
        }
    }

    pub fn from_segment(s: Segment) -> Self {
        Self {
            id: s.id,
            project_id: s.project_id,
            index: s.segment_index,
            start_time: s.start_time,
            end_time: s.end_time,
            original_text: s.original_text.unwrap_or_default(),
            translated_text: s.translated_text,
            speaker_id: Some(s.speaker_id),
            status: s.status,
        }
    }
}
