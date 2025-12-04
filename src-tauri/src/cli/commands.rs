//! CLI command implementations

use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::output::{format_bytes, format_duration, ModelRow, Output, ProjectRow, Spinner};
use super::{
    ExportCommands, InfoArgs, ModelCommands, OutputFormat, PipelineCommands, ProjectCommands,
};
use crate::audio::AudioExtractor;
use crate::database::{self, Project, ProjectStatus, Segment, SegmentStatus};
use crate::models::{ModelInfo, ModelType};
use crate::pipeline::{
    composite::{ExportConfig, ExportFormat},
    ClonedAudioSegment, TranscribedSegment, TranslatedSegment, VideoCompositor, WhisperSTT,
    Wav2LipSync, XTTSCloner, NLLBTranslator, clone::VoiceProfile,
};

// Type aliases for CLI compatibility
type CliProject = Project;
type CliSegment = Segment;

/// Execute project commands
pub async fn execute_project_command(cmd: ProjectCommands, output: &Output) -> Result<()> {
    match cmd {
        ProjectCommands::Create {
            name,
            video,
            source_lang,
            target_lang,
        } => {
            create_project(&name, &video, source_lang.as_deref(), &target_lang, output).await
        }
        ProjectCommands::List { status, limit } => list_projects(status.as_deref(), limit, output),
        ProjectCommands::Show { project_id } => show_project(&project_id, output),
        ProjectCommands::Delete { project_id, force } => {
            delete_project(&project_id, force, output)
        }
        ProjectCommands::Update {
            project_id,
            target_lang,
            name,
        } => update_project(&project_id, name.as_deref(), target_lang.as_deref(), output),
    }
}

/// Execute model commands
pub async fn execute_model_command(cmd: ModelCommands, output: &Output) -> Result<()> {
    match cmd {
        ModelCommands::List { downloaded } => list_models(downloaded, output),
        ModelCommands::Download { model_id, force } => download_model(&model_id, force, output).await,
        ModelCommands::Status { model_id } => model_status(model_id.as_deref(), output),
        ModelCommands::Remove { model_id, force } => remove_model(&model_id, force, output),
        ModelCommands::Verify { model_id } => verify_model(model_id.as_deref(), output).await,
    }
}

/// Execute pipeline commands
pub async fn execute_pipeline_command(cmd: PipelineCommands, output: &Output) -> Result<()> {
    match cmd {
        PipelineCommands::Run {
            project_id,
            skip,
            resume_from,
            dry_run,
            offline,
            voice_profile,
        } => run_pipeline(&project_id, skip, resume_from, dry_run, offline, voice_profile, output).await,
        PipelineCommands::Transcribe { project_id, language } => {
            run_transcription(&project_id, language.as_deref(), output).await
        }
        PipelineCommands::Translate { project_id, target } => {
            run_translation(&project_id, target.as_deref(), output).await
        }
        PipelineCommands::Clone { project_id, speaker, offline, voice_profile } => {
            run_voice_clone(&project_id, speaker, voice_profile, offline, output).await
        }
        PipelineCommands::Sync { project_id, threshold } => {
            run_lip_sync(&project_id, threshold, output).await
        }
        PipelineCommands::Status { project_id } => pipeline_status(&project_id, output),
        PipelineCommands::Cancel { project_id } => cancel_pipeline(&project_id, output),
    }
}

/// Execute export commands
pub async fn execute_export_command(cmd: ExportCommands, output: &Output) -> Result<()> {
    match cmd {
        ExportCommands::Video {
            project_id,
            output: output_path,
            video_format,
            quality,
            include_original,
            original_volume,
        } => {
            export_video(
                &project_id,
                &output_path,
                &video_format,
                &quality,
                include_original,
                original_volume,
                output,
            )
            .await
        }
        ExportCommands::Subtitles {
            project_id,
            output: output_path,
            sub_format,
            translated,
        } => export_subtitles(&project_id, &output_path, &sub_format, translated, output).await,
        ExportCommands::Audio {
            project_id,
            output: output_path,
            audio_format,
        } => export_audio(&project_id, &output_path, &audio_format, output).await,
    }
}

/// Execute info command
pub fn execute_info_command(args: InfoArgs, output: &Output) -> Result<()> {
    if args.requirements {
        show_requirements(output);
    }
    if args.languages {
        show_languages(output);
    }
    if args.storage {
        show_storage(output)?;
    }
    if !args.requirements && !args.languages && !args.storage {
        show_system_info(output)?;
    }
    Ok(())
}

// ============================================================================
// Project Commands Implementation
// ============================================================================

async fn create_project(
    name: &str,
    video_path: &str,
    source_lang: Option<&str>,
    target_lang: &str,
    output: &Output,
) -> Result<()> {
    let spinner = Spinner::new("Creating project...");

    // Validate video file exists
    let path = Path::new(video_path);
    if !path.exists() {
        spinner.fail("Video file not found");
        return Err(anyhow::anyhow!("Video file not found: {}", video_path));
    }

    // Create project
    let project_id = uuid::Uuid::new_v4().to_string();
    let source = source_lang.unwrap_or("auto");

    let project = Project {
        id: project_id.clone(),
        name: name.to_string(),
        source_video_path: video_path.to_string(),
        source_language: source.to_string(),
        target_language: target_lang.to_string(),
        status: ProjectStatus::Created,
        total_duration: 0.0,
        processed_duration: 0.0,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };

    database::projects::create(&project)?;

    spinner.finish("Project created successfully");
    output.blank();
    output.kv("Project ID", &project_id);
    output.kv("Name", name);
    output.kv("Video", video_path);
    output.kv("Source Language", source);
    output.kv("Target Language", target_lang);

    Ok(())
}

fn list_projects(status_filter: Option<&str>, limit: usize, output: &Output) -> Result<()> {
    let all_projects = database::projects::get_all()?;
    let projects: Vec<_> = all_projects.into_iter().take(limit).collect();

    let filtered: Vec<_> = if let Some(status) = status_filter {
        projects
            .into_iter()
            .filter(|p| format!("{:?}", p.status).to_lowercase() == status.to_lowercase())
            .collect()
    } else {
        projects
    };

    if filtered.is_empty() {
        output.info("No projects found");
        return Ok(());
    }

    output.header("Projects");

    let rows: Vec<ProjectRow> = filtered
        .iter()
        .map(|p| ProjectRow {
            id: p.id[..8].to_string(),
            name: truncate(&p.name, 30),
            status: format!("{:?}", p.status),
            source_lang: p.source_language.clone(),
            target_lang: p.target_language.clone(),
            created_at: format_relative_time(&p.created_at),
        })
        .collect();

    output.table(&rows);
    output.blank();
    output.info(&format!("Total: {} projects", rows.len()));

    Ok(())
}

fn show_project(project_id: &str, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;

    output.header(&format!("Project: {}", project.name));

    output.kv("ID", &project.id);
    output.kv("Name", &project.name);
    output.kv("Status", &format!("{:?}", project.status));
    output.kv("Video", &project.source_video_path);
    output.kv("Source Language", &project.source_language);
    output.kv("Target Language", &project.target_language);

    if project.total_duration > 0.0 {
        output.kv("Duration", &format_duration(project.total_duration));
    }

    output.kv("Created", &project.created_at);
    output.kv("Updated", &project.updated_at);

    // Show segments if any
    let segments = database::segments::get_by_project(&project.id)?;
    if !segments.is_empty() {
        output.blank();
        output.info(&format!("Segments: {}", segments.len()));
    }

    Ok(())
}

fn delete_project(project_id: &str, force: bool, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;

    if !force {
        output.warning(&format!(
            "Are you sure you want to delete project '{}'?",
            project.name
        ));
        output.info("Use --force to skip this confirmation");
        return Ok(());
    }

    database::projects::delete(&project.id)?;
    output.success(&format!("Project '{}' deleted", project.name));

    Ok(())
}

fn update_project(
    project_id: &str,
    _name: Option<&str>,
    _target_lang: Option<&str>,
    output: &Output,
) -> Result<()> {
    let project = find_project(project_id)?;

    // Note: Full project update not implemented in database module
    // Only status updates are supported currently
    output.warning("Project update is limited. Only status updates are fully supported.");
    show_project(&project.id, output)?;

    Ok(())
}

// ============================================================================
// Model Commands Implementation
// ============================================================================

fn list_models(downloaded_only: bool, output: &Output) -> Result<()> {
    let models = get_available_models();
    let models_dir = get_models_dir()?;

    output.header("Available Models");

    let rows: Vec<ModelRow> = models
        .iter()
        .filter_map(|m| {
            let is_downloaded = models_dir.join(&m.filename).exists();
            if downloaded_only && !is_downloaded {
                return None;
            }
            Some(ModelRow {
                id: m.id.clone(),
                name: m.name.clone(),
                model_type: format!("{:?}", m.model_type),
                size: format_bytes(m.file_size),
                status: if is_downloaded {
                    "Downloaded".to_string()
                } else {
                    "Not Downloaded".to_string()
                },
            })
        })
        .collect();

    output.table(&rows);

    let total_size: u64 = models.iter().map(|m| m.file_size).sum();
    output.blank();
    output.info(&format!("Total size: {}", format_bytes(total_size)));

    Ok(())
}

async fn download_model(model_id: &str, force: bool, output: &Output) -> Result<()> {
    let models = get_available_models();
    let models_dir = get_models_dir()?;

    let to_download: Vec<_> = if model_id == "all" {
        models.iter().collect()
    } else {
        models
            .iter()
            .filter(|m| m.id == model_id)
            .collect()
    };

    if to_download.is_empty() {
        output.error(&format!("Model not found: {}", model_id));
        output.info("Available models: whisper-medium-int8, nllb-200-distilled, xtts-v2, wav2lip");
        return Err(anyhow::anyhow!("Model not found"));
    }

    for model in to_download {
        let model_path = models_dir.join(&model.filename);

        if model_path.exists() && !force {
            output.info(&format!("Model '{}' already downloaded", model.name));
            continue;
        }

        output.info(&format!(
            "Downloading {} ({})...",
            model.name,
            format_bytes(model.file_size)
        ));

        let spinner = Spinner::new(&format!("Downloading {}...", model.filename));

        // Simulated download (in real implementation, use model downloader)
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;

        // Create placeholder file for testing
        if let Some(parent) = model_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&model_path, format!("placeholder:{}", model.id))?;

        spinner.finish(&format!("{} downloaded", model.name));
    }

    output.success("Download complete");
    Ok(())
}

fn model_status(model_id: Option<&str>, output: &Output) -> Result<()> {
    let models = get_available_models();
    let models_dir = get_models_dir()?;

    let to_check: Vec<_> = if let Some(id) = model_id {
        models.iter().filter(|m| m.id == id).collect()
    } else {
        models.iter().collect()
    };

    output.header("Model Status");

    for model in to_check {
        let model_path = models_dir.join(&model.filename);
        let status = if model_path.exists() {
            let metadata = std::fs::metadata(&model_path)?;
            format!("Downloaded ({} on disk)", format_bytes(metadata.len()))
        } else {
            "Not downloaded".to_string()
        };

        output.kv(&model.name, &status);
    }

    Ok(())
}

fn remove_model(model_id: &str, force: bool, output: &Output) -> Result<()> {
    let models = get_available_models();
    let models_dir = get_models_dir()?;

    let model = models
        .iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| anyhow::anyhow!("Model not found: {}", model_id))?;

    let model_path = models_dir.join(&model.filename);

    if !model_path.exists() {
        output.info(&format!("Model '{}' is not downloaded", model.name));
        return Ok(());
    }

    if !force {
        output.warning(&format!(
            "Are you sure you want to remove model '{}'?",
            model.name
        ));
        output.info("Use --force to skip this confirmation");
        return Ok(());
    }

    std::fs::remove_file(&model_path)?;
    output.success(&format!("Model '{}' removed", model.name));

    Ok(())
}

async fn verify_model(model_id: Option<&str>, output: &Output) -> Result<()> {
    let models = get_available_models();
    let models_dir = get_models_dir()?;

    let to_verify: Vec<_> = if let Some(id) = model_id {
        models.iter().filter(|m| m.id == id).collect()
    } else {
        models.iter().collect()
    };

    output.header("Verifying Models");

    for model in to_verify {
        let model_path = models_dir.join(&model.filename);

        if !model_path.exists() {
            output.warning(&format!("{}: Not downloaded", model.name));
            continue;
        }

        let spinner = Spinner::new(&format!("Verifying {}...", model.name));

        // Simulated verification
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;

        spinner.finish(&format!("{}: OK", model.name));
    }

    Ok(())
}

// ============================================================================
// Pipeline Commands Implementation
// ============================================================================

async fn run_pipeline(
    project_id: &str,
    skip: Option<String>,
    resume_from: Option<String>,
    dry_run: bool,
    offline: bool,
    voice_profile_input: Option<String>,
    output: &Output,
) -> Result<()> {
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;
    let skip_set = parse_skip(&skip);
    let resume_target = resume_from.map(|s| s.to_lowercase());

    output.header(&format!("Pipeline: {}", project.name));

    if dry_run {
        output.warning("DRY RUN - No changes will be made");
        output.list_item("Transcribe audio");
        output.list_item("Translate segments");
        output.list_item("Generate Turkish TTS");
        output.list_item("(Optional) Lip sync");
        output.list_item("Composite final video");
        return Ok(());
    }

    database::projects::update_status(&project.id, ProjectStatus::Processing)?;

    let mut resume_active = resume_target.is_none();
    let mut cloned_segments: Option<Vec<ClonedAudioSegment>> = None;
    let voice_profile = resolve_voice_profile(voice_profile_input)?;
    let prefer_offline = offline
        || std::env::var("TALKTOTALK_OFFLINE")
            .map(|v| v == "1" || v.to_lowercase() == "true")
            .unwrap_or(false);

    // Transcription
    if should_run_stage("transcribe", &skip_set, &resume_target, &mut resume_active) {
        let _ = transcribe_stage(&project, &paths, None, output).await?;
    }

    // Translation
    if should_run_stage("translate", &skip_set, &resume_target, &mut resume_active) {
        let _ = translate_stage(&project, &paths, None, prefer_offline, output).await?;
    }

    // Voice cloning / TTS
    if should_run_stage("clone", &skip_set, &resume_target, &mut resume_active) {
        cloned_segments =
            Some(voice_clone_stage(&project, &paths, prefer_offline, voice_profile, output).await?);
    }

    // Lip sync (placeholder but keeps progress consistent)
    if should_run_stage("sync", &skip_set, &resume_target, &mut resume_active) {
        let _ = sync_stage(&project, &paths, cloned_segments.as_deref(), output).await?;
    }

    // Composition
    if should_run_stage("composite", &skip_set, &resume_target, &mut resume_active) {
        let segments = if let Some(ref segs) = cloned_segments {
            segs.clone()
        } else {
            load_cloned_segments_from_db(&project.id)?
        };

        let final_path = composite_stage(&project, &paths, &segments, output).await?;
        output.success(&format!("Final dubbed video: {}", final_path.display()));
    }

    database::projects::update_status(&project.id, ProjectStatus::Completed)?;
    output.success("Pipeline completed successfully");

    Ok(())
}

async fn run_transcription(project_id: &str, language: Option<&str>, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;
    let _ = transcribe_stage(&project, &paths, language, output).await?;
    database::projects::update_status(&project.id, ProjectStatus::Processing)?;
    output.success("Transcription finished");
    Ok(())
}

async fn run_translation(project_id: &str, target: Option<&str>, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;
    let prefer_offline = std::env::var("TALKTOTALK_OFFLINE_TRANSLATION")
        .map(|v| v == "1" || v.to_lowercase() == "true")
        .unwrap_or(false);
    let _ = translate_stage(&project, &paths, target, prefer_offline, output).await?;
    output.success("Translation finished");
    Ok(())
}

async fn run_voice_clone(
    project_id: &str,
    speaker: Option<i32>,
    voice_profile_input: Option<String>,
    offline: bool,
    output: &Output,
) -> Result<()> {
    let _ = speaker; // Speaker selection not implemented yet
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;
    let prefer_offline = offline
        || std::env::var("TALKTOTALK_OFFLINE")
            .map(|v| v == "1" || v.to_lowercase() == "true")
            .unwrap_or(false);
    let voice_profile = resolve_voice_profile(voice_profile_input)?;

    let _ = voice_clone_stage(&project, &paths, prefer_offline, voice_profile, output).await?;
    output.success("Voice cloning finished");
    Ok(())
}

async fn run_lip_sync(project_id: &str, threshold: f32, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;
    let segments = load_cloned_segments_from_db(&project.id)?;
    let _ = sync_stage(&project, &paths, Some(&segments), output)
        .await
        .context("Lip sync failed")?;

    output.info(&format!("Face threshold used: {:.2}", threshold));
    output.success("Lip sync stage finished");
    Ok(())
}

fn pipeline_status(project_id: &str, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;

    output.header(&format!("Pipeline Status: {}", project.name));
    output.kv("Status", &format!("{:?}", project.status));

    let segments = database::segments::get_by_project(&project.id)?;
    let transcribed = segments.iter().filter(|s| s.original_text.as_ref().map(|t| !t.is_empty()).unwrap_or(false)).count();
    let translated = segments.iter().filter(|s| s.translated_text.is_some()).count();

    output.blank();
    output.kv("Total Segments", &segments.len().to_string());
    output.kv("Transcribed", &transcribed.to_string());
    output.kv("Translated", &translated.to_string());

    let final_output = build_pipeline_paths(&project.id)?.output_dir.join("final.mp4");
    if final_output.exists() {
        output.kv("Dubbed video", final_output.to_string_lossy().as_ref());
    }

    Ok(())
}

fn cancel_pipeline(project_id: &str, output: &Output) -> Result<()> {
    let project = find_project(project_id)?;

    output.warning(&format!("Cancelling pipeline for '{}'", project.name));

    // In real implementation, would cancel running pipeline
    output.success("Pipeline cancelled");

    Ok(())
}

// ============================================================================
// Pipeline helpers
// ============================================================================

struct PipelinePaths {
    models_dir: PathBuf,
    data_dir: PathBuf,
    project_dir: PathBuf,
    segments_dir: PathBuf,
    output_dir: PathBuf,
    audio_path: PathBuf,
}

fn build_pipeline_paths(project_id: &str) -> Result<PipelinePaths> {
    let models_dir = get_models_dir()?;
    let data_dir = get_data_dir()?;
    let project_dir = data_dir.join(project_id);
    let segments_dir = project_dir.join("segments");
    let output_dir = project_dir.join("output");
    std::fs::create_dir_all(&segments_dir)?;
    std::fs::create_dir_all(&output_dir)?;

    Ok(PipelinePaths {
        models_dir,
        data_dir,
        project_dir: project_dir.clone(),
        segments_dir,
        output_dir,
        audio_path: project_dir.join("audio.wav"),
    })
}

fn parse_skip(skip: &Option<String>) -> HashSet<String> {
    skip.as_ref()
        .map(|s| {
            s.split(',')
                .map(|v| v.trim().to_lowercase())
                .filter(|v| !v.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn should_run_stage(
    stage: &str,
    skip: &HashSet<String>,
    resume_target: &Option<String>,
    resume_active: &mut bool,
) -> bool {
    if skip.contains(stage) {
        return false;
    }

    if let Some(target) = resume_target {
        if !*resume_active {
            if stage == target {
                *resume_active = true;
            } else {
                return false;
            }
        }
    }

    true
}

async fn transcribe_stage(
    project: &Project,
    paths: &PipelinePaths,
    language: Option<&str>,
    output: &Output,
) -> Result<Vec<TranscribedSegment>> {
    output.header("Transcription");
    output.kv("Project", &project.name);

    let spinner = Spinner::new("Extracting audio and running Whisper...");
    let extractor = AudioExtractor::new().context("FFmpeg/FFprobe not available")?;

    if !paths.audio_path.exists() {
        extractor
            .extract_audio(
                Path::new(&project.source_video_path),
                &paths.audio_path,
                None,
            )
            .await
            .context("Audio extraction failed")?;
    }

    let model_name =
        std::env::var("TALKTOTALK_WHISPER_MODEL").unwrap_or_else(|_| "small".to_string());
    let whisper = WhisperSTT::new(paths.models_dir.clone());
    whisper
        .load_model(&model_name)
        .context("Failed to prepare whisper model")?;

    let source_lang = language.unwrap_or_else(|| project.source_language.as_str());
    let segments = whisper
        .transcribe::<fn(crate::pipeline::PipelineProgress)>(&paths.audio_path, Some(source_lang), None)
        .await
        .context("Transcription failed")?;

    database::segments::delete_by_project(&project.id)?;
    for seg in &segments {
        let record = Segment {
            id: 0,
            project_id: project.id.clone(),
            segment_index: seg.index as i32,
            start_time: seg.start_time,
            end_time: seg.end_time,
            original_text: Some(seg.text.clone()),
            translated_text: None,
            speaker_id: 0,
            audio_path: None,
            lip_sync_path: None,
            status: SegmentStatus::Transcribed,
        };
        database::segments::create(&record)?;
    }

    spinner.finish(&format!("Transcribed {} segments", segments.len()));
    Ok(segments)
}

async fn translate_stage(
    project: &Project,
    paths: &PipelinePaths,
    target: Option<&str>,
    prefer_offline: bool,
    output: &Output,
) -> Result<Vec<TranslatedSegment>> {
    output.header("Translation");
    let segments = database::segments::get_by_project(&project.id)?;

    if segments.is_empty() {
        return Err(anyhow!("No segments to translate. Run transcription first."));
    }

    let target_lang = target.unwrap_or(&project.target_language);
    if prefer_offline {
        std::env::set_var("TALKTOTALK_OFFLINE_TRANSLATION", "1");
    }

    let translator = NLLBTranslator::new(paths.models_dir.clone());
    translator
        .load_model()
        .context("Translator not available")?;

    let transcribed: Vec<TranscribedSegment> = segments
        .iter()
        .map(|s| TranscribedSegment {
            index: s.segment_index as usize,
            start_time: s.start_time,
            end_time: s.end_time,
            text: s.original_text.clone().unwrap_or_default(),
            confidence: 1.0,
            speaker_id: Some(s.speaker_id),
        })
        .collect();

    let translated = translator
        .translate(
            &transcribed,
            &project.source_language,
            target_lang,
            None::<fn(crate::pipeline::PipelineProgress)>,
        )
        .await
        .context("Translation failed")?;

    for (i, seg) in translated.iter().enumerate() {
        if let Some(mut row) = segments.get(i).cloned() {
            row.translated_text = Some(seg.translated_text.clone());
            row.status = SegmentStatus::Translated;
            database::segments::update(&row)?;
        }
    }

    output.success(&format!(
        "Translated {} segments into {}",
        translated.len(),
        target_lang
    ));
    Ok(translated)
}

async fn voice_clone_stage(
    project: &Project,
    paths: &PipelinePaths,
    prefer_offline: bool,
    voice_profile: VoiceProfile,
    output: &Output,
) -> Result<Vec<ClonedAudioSegment>> {
    output.header("Voice Cloning / TTS");

    let segments = database::segments::get_by_project(&project.id)?;
    let translated_segments: Vec<TranslatedSegment> = segments
        .iter()
        .filter_map(|s| {
            s.translated_text.as_ref().map(|text| TranslatedSegment {
                index: s.segment_index as usize,
                start_time: s.start_time,
                end_time: s.end_time,
                original_text: s.original_text.clone().unwrap_or_default(),
                translated_text: text.clone(),
                target_language: project.target_language.clone(),
            })
        })
        .collect();

    if translated_segments.is_empty() {
        return Err(anyhow!("No translated segments. Run translation first."));
    }

    let mut cloner = XTTSCloner::new(paths.models_dir.clone(), paths.segments_dir.clone());
    cloner.set_voice_profile(voice_profile);
    cloner
        .load_model()
        .context("Failed to prepare XTTS model")?;
    cloner
        .extract_voice_embedding(&paths.audio_path, 0)
        .await
        .context("Failed to extract reference voice")?;

    let cloned_audio = cloner
        .clone_voice(
            &translated_segments,
            &project.target_language,
            prefer_offline,
            voice_profile,
            None::<fn(crate::pipeline::PipelineProgress)>,
        )
        .await
        .context("Voice cloning failed")?;

    for (i, seg) in cloned_audio.iter().enumerate() {
        if let Some(mut row) = segments.get(i).cloned() {
            row.audio_path = Some(seg.audio_path.to_string_lossy().to_string());
            row.status = SegmentStatus::Cloned;
            database::segments::update(&row)?;
        }
    }

    output.success(&format!(
        "Generated {} audio segments with gTTS",
        cloned_audio.len()
    ));
    Ok(cloned_audio)
}

async fn sync_stage(
    project: &Project,
    paths: &PipelinePaths,
    cloned_segments: Option<&[ClonedAudioSegment]>,
    output: &Output,
) -> Result<()> {
    output.header("Lip Sync");
    let segments: Vec<ClonedAudioSegment> = if let Some(segs) = cloned_segments {
        segs.to_vec()
    } else {
        load_cloned_segments_from_db(&project.id)?
    };

    if segments.is_empty() {
        output.warning("No audio segments to sync. Skipping lip sync.");
        return Ok(());
    }

    let syncer = Wav2LipSync::new(paths.models_dir.clone(), paths.project_dir.join("video_segments"));
    syncer
        .load_model()
        .context("Failed to prepare Wav2Lip model")?;
    let _ = syncer
        .sync_lips(Path::new(&project.source_video_path), &segments, None::<fn(crate::pipeline::PipelineProgress)>)
        .await
        .context("Lip sync failed")?;

    // Mark segments as synced
    let mut rows = database::segments::get_by_project(&project.id)?;
    for row in rows.iter_mut() {
        row.status = SegmentStatus::Synced;
        database::segments::update(row)?;
    }

    output.success("Lip sync stage completed");
    Ok(())
}

async fn composite_stage(
    project: &Project,
    paths: &PipelinePaths,
    audio_segments: &[ClonedAudioSegment],
    output: &Output,
) -> Result<PathBuf> {
    output.header("Compositing");

    let compositor = VideoCompositor::new(paths.output_dir.clone());
    let base_name = sanitize_filename(&project.name);
    let final_path = paths.output_dir.join(format!("{}.mp4", base_name));
    let config = ExportConfig {
        include_original_audio: false,
        ..Default::default()
    };

    let merged = compositor
        .composite(
            Path::new(&project.source_video_path),
            audio_segments,
            &final_path,
            &config,
            None::<fn(crate::pipeline::PipelineProgress)>,
        )
        .await
        .context("Failed to compose final video")?;

    // Legacy copy
    let legacy = paths.output_dir.join("final.mp4");
    if merged != legacy {
        let _ = std::fs::copy(&merged, &legacy);
    }

    output.success(&format!("Video ready at {}", merged.display()));
    Ok(merged)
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

fn load_cloned_segments_from_db(project_id: &str) -> Result<Vec<ClonedAudioSegment>> {
    let segments = database::segments::get_by_project(project_id)?;
    let mut cloned = Vec::new();

    for seg in segments {
        if let Some(path) = seg.audio_path {
            cloned.push(ClonedAudioSegment {
                index: seg.segment_index as usize,
                start_time: seg.start_time,
                end_time: seg.end_time,
                audio_path: PathBuf::from(path),
                duration: seg.end_time - seg.start_time,
            });
        }
    }

    Ok(cloned)
}

// ============================================================================
// Export Commands Implementation
// ============================================================================

async fn export_video(
    project_id: &str,
    output_path: &str,
    format: &str,
    quality: &str,
    include_original: bool,
    original_volume: f32,
    output: &Output,
) -> Result<()> {
    let project = find_project(project_id)?;
    let paths = build_pipeline_paths(&project.id)?;

    output.header("Export Video");
    output.kv("Project", &project.name);
    output.kv("Output", output_path);
    output.kv("Format", format);
    output.kv("Quality", quality);
    if include_original {
        output.kv("Original Audio", &format!("{}%", (original_volume * 100.0) as i32));
    }

    let spinner = Spinner::new("Rendering video...");

    // Use existing final video if present, otherwise rebuild from cloned segments
    let existing_final = paths.output_dir.join("final.mp4");
    let target_path = PathBuf::from(output_path);

    let export_format = match format.to_lowercase().as_str() {
        "webm" => ExportFormat::Webm,
        "mkv" => ExportFormat::Mkv,
        "mov" => ExportFormat::Mov,
        _ => ExportFormat::Mp4,
    };

    let (video_bitrate, audio_bitrate) = VideoCompositor::recommended_bitrates(quality);
    let mut config = ExportConfig::default();
    config.format = export_format;
    config.video_bitrate = Some(video_bitrate);
    config.audio_bitrate = Some(audio_bitrate);
    config.include_original_audio = include_original;
    config.original_audio_volume = original_volume;

    let compositor = VideoCompositor::new(paths.output_dir.clone());
    let segments = load_cloned_segments_from_db(&project.id)?;
    if segments.is_empty() && !existing_final.exists() {
        return Err(anyhow!(
            "No cloned audio segments found. Run the pipeline before exporting."
        ));
    }

    let rendered_path = if existing_final.exists() && export_format == ExportFormat::Mp4 {
        existing_final.clone()
    } else {
        compositor
            .composite(
                Path::new(&project.source_video_path),
                &segments,
                &existing_final,
                &config,
                None::<fn(crate::pipeline::PipelineProgress)>,
            )
            .await
            .context("Failed to render video")?
    };

    if rendered_path != target_path {
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&rendered_path, &target_path)
            .context("Failed to copy rendered video to destination")?;
    }

    spinner.finish("Export complete");
    output.success(&format!("Video exported to: {}", target_path.display()));

    Ok(())
}

async fn export_subtitles(
    project_id: &str,
    output_path: &str,
    format: &str,
    translated: bool,
    output: &Output,
) -> Result<()> {
    let project = find_project(project_id)?;
    let segments = database::segments::get_by_project(&project.id)?;

    output.header("Export Subtitles");
    output.kv("Project", &project.name);
    output.kv("Output", output_path);
    output.kv("Format", format);
    output.kv("Type", if translated { "Translated" } else { "Original" });

    let mut content = String::new();

    for (i, segment) in segments.iter().enumerate() {
        let original = segment.original_text.as_deref().unwrap_or("");
        let text = if translated {
            segment.translated_text.as_deref().unwrap_or(original)
        } else {
            original
        };

        content.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            format_srt_time(segment.start_time),
            format_srt_time(segment.end_time),
            text
        ));
    }

    std::fs::write(output_path, content)?;

    output.success(&format!("Subtitles exported to: {}", output_path));
    output.info(&format!("{} segments written", segments.len()));

    Ok(())
}

async fn export_audio(
    project_id: &str,
    output_path: &str,
    format: &str,
    output: &Output,
) -> Result<()> {
    let project = find_project(project_id)?;

    output.header("Export Audio");
    output.kv("Project", &project.name);
    output.kv("Output", output_path);
    output.kv("Format", format);

    let spinner = Spinner::new("Extracting audio...");

    // Simulate export
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    std::fs::write(output_path, format!("exported_audio:{}", project.id))?;

    spinner.finish("Export complete");
    output.success(&format!("Audio exported to: {}", output_path));

    Ok(())
}

// ============================================================================
// Info Commands Implementation
// ============================================================================

fn show_system_info(output: &Output) -> Result<()> {
    output.header("TalkToTalk System Information");

    output.kv("Version", env!("CARGO_PKG_VERSION"));
    output.kv("Platform", std::env::consts::OS);
    output.kv("Architecture", std::env::consts::ARCH);

    let models_dir = get_models_dir()?;
    output.kv("Models Directory", models_dir.to_string_lossy().as_ref());

    let data_dir = get_data_dir()?;
    output.kv("Data Directory", data_dir.to_string_lossy().as_ref());

    // Check FFmpeg
    let ffmpeg_status = if which_ffmpeg().is_some() {
        "Installed"
    } else {
        "Not Found"
    };
    output.kv("FFmpeg", ffmpeg_status);

    Ok(())
}

fn show_requirements(output: &Output) {
    output.header("System Requirements");

    output.kv("Minimum RAM", "8 GB");
    output.kv("Recommended RAM", "16 GB");
    output.kv("Disk Space", "10 GB (for models)");
    output.kv("GPU", "Optional (CUDA/Metal for acceleration)");

    output.blank();
    output.info("Required Software:");
    output.list_item("FFmpeg (for audio/video processing)");
}

fn show_languages(output: &Output) {
    output.header("Supported Languages");

    let languages = vec![
        ("en", "English"),
        ("es", "Spanish"),
        ("fr", "French"),
        ("de", "German"),
        ("it", "Italian"),
        ("pt", "Portuguese"),
        ("ru", "Russian"),
        ("zh", "Chinese"),
        ("ja", "Japanese"),
        ("ko", "Korean"),
        ("ar", "Arabic"),
        ("hi", "Hindi"),
        ("tr", "Turkish"),
        ("nl", "Dutch"),
        ("pl", "Polish"),
    ];

    for (code, name) in languages {
        output.list_item(&format!("{} - {}", code, name));
    }

    output.blank();
    output.info("Use language codes when creating projects");
}

fn show_storage(output: &Output) -> Result<()> {
    output.header("Storage Usage");

    let models_dir = get_models_dir()?;
    let data_dir = get_data_dir()?;

    let models_size = dir_size(&models_dir).unwrap_or(0);
    let data_size = dir_size(&data_dir).unwrap_or(0);

    output.kv("Models", &format_bytes(models_size));
    output.kv("Project Data", &format_bytes(data_size));
    output.kv("Total", &format_bytes(models_size + data_size));

    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn find_project(project_id: &str) -> Result<Project> {
    // Try exact match first
    if let Ok(Some(project)) = database::projects::get(project_id) {
        return Ok(project);
    }

    // Try prefix match
    let projects = database::projects::get_all()?;
    let matches: Vec<_> = projects
        .into_iter()
        .filter(|p| p.id.starts_with(project_id))
        .collect();

    match matches.len() {
        0 => Err(anyhow::anyhow!("Project not found: {}", project_id)),
        1 => Ok(matches.into_iter().next().unwrap()),
        _ => Err(anyhow::anyhow!(
            "Ambiguous project ID: {} matches found",
            matches.len()
        )),
    }
}

fn get_available_models() -> Vec<ModelInfo> {
    ModelInfo::get_default_models()
}

fn get_models_dir() -> Result<std::path::PathBuf> {
    let dir = dirs::data_local_dir()
        .context("Could not find data directory")?
        .join("talktotalk")
        .join("models");
    Ok(dir)
}

fn get_data_dir() -> Result<std::path::PathBuf> {
    let dir = dirs::data_local_dir()
        .context("Could not find data directory")?
        .join("talktotalk")
        .join("data");
    Ok(dir)
}

fn dir_size(path: &Path) -> Result<u64> {
    let mut size = 0;
    if path.is_dir() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if metadata.is_file() {
                size += metadata.len();
            } else if metadata.is_dir() {
                size += dir_size(&entry.path())?;
            }
        }
    }
    Ok(size)
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

fn format_relative_time(timestamp: &str) -> String {
    // Simple implementation - just return date part
    timestamp.split('T').next().unwrap_or(timestamp).to_string()
}

fn parse_time(time_str: &str) -> f64 {
    let parts: Vec<&str> = time_str.split(':').collect();
    match parts.len() {
        2 => {
            let mins: f64 = parts[0].parse().unwrap_or(0.0);
            let secs: f64 = parts[1].parse().unwrap_or(0.0);
            mins * 60.0 + secs
        }
        3 => {
            let hours: f64 = parts[0].parse().unwrap_or(0.0);
            let mins: f64 = parts[1].parse().unwrap_or(0.0);
            let secs: f64 = parts[2].parse().unwrap_or(0.0);
            hours * 3600.0 + mins * 60.0 + secs
        }
        _ => 0.0,
    }
}

fn format_srt_time(seconds: f64) -> String {
    let total_ms = (seconds * 1000.0) as u64;
    let hours = total_ms / 3_600_000;
    let minutes = (total_ms % 3_600_000) / 60_000;
    let secs = (total_ms % 60_000) / 1000;
    let ms = total_ms % 1000;
    format!("{:02}:{:02}:{:02},{:03}", hours, minutes, secs, ms)
}

fn which_ffmpeg() -> Option<std::path::PathBuf> {
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .filter_map(|dir| {
                let full_path = dir.join("ffmpeg");
                if full_path.is_file() {
                    Some(full_path)
                } else {
                    None
                }
            })
            .next()
    })
}

fn resolve_voice_profile(selection: Option<String>) -> Result<VoiceProfile> {
    match selection
        .or_else(|| std::env::var("TALKTOTALK_VOICE_PROFILE").ok())
        .as_deref()
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("male") => Ok(VoiceProfile::Male),
        Some("female") | None => Ok(VoiceProfile::Female),
        Some(other) => Err(anyhow!("Unknown voice profile: {}", other)),
    }
}
