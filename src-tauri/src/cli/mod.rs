//! CLI module for TalkToTalk
//! Provides command-line interface for managing projects, models, and pipelines

pub mod commands;
pub mod output;
pub mod runner;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "talktotalk-cli")]
#[command(author = "TalkToTalk Team")]
#[command(version = "0.1.0")]
#[command(about = "Fully offline AI dubbing application - CLI interface")]
#[command(long_about = r#"
TalkToTalk CLI - Manage video dubbing projects from the command line.

This CLI allows you to:
  - Create and manage dubbing projects
  - Download and manage AI models
  - Run the dubbing pipeline on video files
  - Export dubbed videos in various formats

All processing happens locally - no data is sent to any server.
"#)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Output format (text, json)
    #[arg(short, long, global = true, default_value = "text")]
    pub format: OutputFormat,
}

#[derive(Clone, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Project management commands
    #[command(subcommand)]
    Project(ProjectCommands),

    /// Model management commands
    #[command(subcommand)]
    Model(ModelCommands),

    /// Pipeline execution commands
    #[command(subcommand)]
    Pipeline(PipelineCommands),

    /// Export and rendering commands
    #[command(subcommand)]
    Export(ExportCommands),

    /// System information and diagnostics
    Info(InfoArgs),

    /// Interactive mode
    Interactive,
}

#[derive(Subcommand)]
pub enum ProjectCommands {
    /// Create a new project
    Create {
        /// Project name
        #[arg(short, long)]
        name: String,

        /// Video file path
        #[arg(short = 'i', long)]
        video: String,

        /// Source language (auto-detect if not specified)
        #[arg(long)]
        source_lang: Option<String>,

        /// Target language
        #[arg(short, long)]
        target_lang: String,
    },

    /// List all projects
    List {
        /// Filter by status
        #[arg(short, long)]
        status: Option<String>,

        /// Limit number of results
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },

    /// Show project details
    Show {
        /// Project ID
        project_id: String,
    },

    /// Delete a project
    Delete {
        /// Project ID
        project_id: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Update project settings
    Update {
        /// Project ID
        project_id: String,

        /// New target language
        #[arg(long)]
        target_lang: Option<String>,

        /// New project name
        #[arg(long)]
        name: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ModelCommands {
    /// List available models
    List {
        /// Show only downloaded models
        #[arg(short, long)]
        downloaded: bool,
    },

    /// Download a model
    Download {
        /// Model ID (whisper, nllb, xtts, wav2lip, or 'all')
        model_id: String,

        /// Force re-download even if exists
        #[arg(short, long)]
        force: bool,
    },

    /// Check model status
    Status {
        /// Model ID (optional, shows all if not specified)
        model_id: Option<String>,
    },

    /// Remove a downloaded model
    Remove {
        /// Model ID
        model_id: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },

    /// Verify model integrity
    Verify {
        /// Model ID (optional, verifies all if not specified)
        model_id: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum PipelineCommands {
    /// Run the full dubbing pipeline
    Run {
        /// Project ID
        project_id: String,

        /// Skip specific stages (comma-separated: transcribe,translate,clone,sync)
        #[arg(long)]
        skip: Option<String>,

        /// Resume from a specific stage
        #[arg(long)]
        resume_from: Option<String>,

        /// Dry run (show what would be done without executing)
        #[arg(long)]
        dry_run: bool,

        /// Prefer offline engines (pyttsx3/installed models) over online services
        #[arg(long)]
        offline: bool,

        /// Voice profile to use for TTS (male|female)
        #[arg(long)]
        voice_profile: Option<String>,
    },

    /// Run only transcription stage
    Transcribe {
        /// Project ID
        project_id: String,

        /// Override source language
        #[arg(long)]
        language: Option<String>,
    },

    /// Run only translation stage
    Translate {
        /// Project ID
        project_id: String,

        /// Override target language
        #[arg(long)]
        target: Option<String>,
    },

    /// Run only voice cloning stage
    Clone {
        /// Project ID
        project_id: String,

        /// Speaker ID to use for cloning
        #[arg(long)]
        speaker: Option<i32>,

        /// Prefer offline TTS engine
        #[arg(long)]
        offline: bool,

        /// Voice profile to use for TTS (male|female)
        #[arg(long)]
        voice_profile: Option<String>,
    },

    /// Run only lip sync stage
    Sync {
        /// Project ID
        project_id: String,

        /// Face detection threshold (0.0-1.0)
        #[arg(long, default_value = "0.5")]
        threshold: f32,
    },

    /// Show pipeline status for a project
    Status {
        /// Project ID
        project_id: String,
    },

    /// Cancel a running pipeline
    Cancel {
        /// Project ID
        project_id: String,
    },
}

#[derive(Subcommand)]
pub enum ExportCommands {
    /// Export dubbed video
    Video {
        /// Project ID
        project_id: String,

        /// Output file path
        #[arg(short, long)]
        output: String,

        /// Output format (mp4, webm, mkv, mov)
        #[arg(long, default_value = "mp4")]
        video_format: String,

        /// Video quality (low, medium, high, ultra)
        #[arg(short, long, default_value = "high")]
        quality: String,

        /// Include original audio track
        #[arg(long)]
        include_original: bool,

        /// Original audio volume (0.0-1.0)
        #[arg(long, default_value = "0.3")]
        original_volume: f32,
    },

    /// Export subtitles
    Subtitles {
        /// Project ID
        project_id: String,

        /// Output file path
        #[arg(short, long)]
        output: String,

        /// Subtitle format (srt, vtt, ass)
        #[arg(long, default_value = "srt")]
        sub_format: String,

        /// Export translated subtitles (default: original language)
        #[arg(long)]
        translated: bool,
    },

    /// Export audio only
    Audio {
        /// Project ID
        project_id: String,

        /// Output file path
        #[arg(short, long)]
        output: String,

        /// Audio format (wav, mp3, aac, flac)
        #[arg(long, default_value = "wav")]
        audio_format: String,
    },
}

#[derive(clap::Args)]
pub struct InfoArgs {
    /// Show system requirements check
    #[arg(long)]
    pub requirements: bool,

    /// Show supported languages
    #[arg(long)]
    pub languages: bool,

    /// Show storage usage
    #[arg(long)]
    pub storage: bool,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Text
    }
}
