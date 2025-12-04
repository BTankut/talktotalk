//! CLI runner - main execution logic

use anyhow::Result;
use clap::Parser;
use console::style;
use dialoguer::{theme::ColorfulTheme, Select};

use super::commands::{
    execute_export_command, execute_info_command, execute_model_command,
    execute_pipeline_command, execute_project_command,
};
use super::output::Output;
use super::{Cli, Commands};
use crate::database;

/// Initialize the CLI environment
pub fn init() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::WARN.into()),
        )
        .init();

    // Initialize database
    database::init()?;

    Ok(())
}

/// Run the CLI with parsed arguments
pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    let output = Output::new(cli.format.clone());

    if cli.verbose {
        // Re-initialize with debug logging
        // In production, this would set RUST_LOG
    }

    match cli.command {
        Commands::Project(cmd) => execute_project_command(cmd, &output).await,
        Commands::Model(cmd) => execute_model_command(cmd, &output).await,
        Commands::Pipeline(cmd) => execute_pipeline_command(cmd, &output).await,
        Commands::Export(cmd) => execute_export_command(cmd, &output).await,
        Commands::Info(args) => execute_info_command(args, &output),
        Commands::Interactive => run_interactive(&output).await,
    }
}

/// Run interactive mode
async fn run_interactive(output: &Output) -> Result<()> {
    output.header("TalkToTalk Interactive Mode");

    loop {
        let choices = vec![
            "Create new project",
            "List projects",
            "Run pipeline",
            "Manage models",
            "Export video",
            "System info",
            "Exit",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("What would you like to do?")
            .items(&choices)
            .default(0)
            .interact()?;

        match selection {
            0 => interactive_create_project(output).await?,
            1 => {
                let cmd = super::ProjectCommands::List {
                    status: None,
                    limit: 10,
                };
                execute_project_command(cmd, output).await?;
            }
            2 => interactive_run_pipeline(output).await?,
            3 => interactive_manage_models(output).await?,
            4 => interactive_export(output).await?,
            5 => {
                let args = super::InfoArgs {
                    requirements: false,
                    languages: false,
                    storage: false,
                };
                execute_info_command(args, output)?;
            }
            6 => {
                output.info("Goodbye!");
                break;
            }
            _ => {}
        }

        println!();
    }

    Ok(())
}

async fn interactive_create_project(output: &Output) -> Result<()> {
    use dialoguer::Input;

    let name: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Project name")
        .interact_text()?;

    let video: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Video file path")
        .interact_text()?;

    let languages = vec!["en", "es", "fr", "de", "it", "pt", "ru", "zh", "ja", "ko"];

    let source_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Source language (or 'auto' to detect)")
        .items(&["auto"].iter().chain(languages.iter()).collect::<Vec<_>>())
        .default(0)
        .interact()?;

    let source_lang = if source_idx == 0 {
        None
    } else {
        Some(languages[source_idx - 1].to_string())
    };

    let target_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Target language")
        .items(&languages)
        .default(0)
        .interact()?;

    let target_lang = languages[target_idx].to_string();

    let cmd = super::ProjectCommands::Create {
        name,
        video,
        source_lang,
        target_lang,
    };

    execute_project_command(cmd, output).await
}

async fn interactive_run_pipeline(output: &Output) -> Result<()> {
    use dialoguer::Input;

    // List projects first
    let cmd = super::ProjectCommands::List {
        status: None,
        limit: 10,
    };
    execute_project_command(cmd, output).await?;

    let project_id: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Enter project ID")
        .interact_text()?;

    let stages = vec!["Full Pipeline", "Transcription Only", "Translation Only", "Voice Clone Only", "Lip Sync Only"];

    let stage_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select pipeline stage")
        .items(&stages)
        .default(0)
        .interact()?;

    match stage_idx {
        0 => {
            let cmd = super::PipelineCommands::Run {
                project_id,
                skip: None,
                resume_from: None,
                dry_run: false,
                offline: false,
                voice_profile: None,
            };
            execute_pipeline_command(cmd, output).await
        }
        1 => {
            let cmd = super::PipelineCommands::Transcribe {
                project_id,
                language: None,
            };
            execute_pipeline_command(cmd, output).await
        }
        2 => {
            let cmd = super::PipelineCommands::Translate {
                project_id,
                target: None,
            };
            execute_pipeline_command(cmd, output).await
        }
        3 => {
            let cmd = super::PipelineCommands::Clone {
                project_id,
                speaker: None,
                offline: false,
                voice_profile: None,
            };
            execute_pipeline_command(cmd, output).await
        }
        4 => {
            let cmd = super::PipelineCommands::Sync {
                project_id,
                threshold: 0.5,
            };
            execute_pipeline_command(cmd, output).await
        }
        _ => Ok(()),
    }
}

async fn interactive_manage_models(output: &Output) -> Result<()> {
    let choices = vec![
        "List models",
        "Download model",
        "Check status",
        "Remove model",
        "Back",
    ];

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Model management")
        .items(&choices)
        .default(0)
        .interact()?;

    match selection {
        0 => {
            let cmd = super::ModelCommands::List { downloaded: false };
            execute_model_command(cmd, output).await
        }
        1 => {
            let models = vec!["all", "whisper-medium-int8", "nllb-200-distilled", "xtts-v2", "wav2lip"];
            let model_idx = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Select model to download")
                .items(&models)
                .default(0)
                .interact()?;

            let cmd = super::ModelCommands::Download {
                model_id: models[model_idx].to_string(),
                force: false,
            };
            execute_model_command(cmd, output).await
        }
        2 => {
            let cmd = super::ModelCommands::Status { model_id: None };
            execute_model_command(cmd, output).await
        }
        3 => {
            use dialoguer::Input;
            let model_id: String = Input::with_theme(&ColorfulTheme::default())
                .with_prompt("Model ID to remove")
                .interact_text()?;

            let cmd = super::ModelCommands::Remove {
                model_id,
                force: true,
            };
            execute_model_command(cmd, output).await
        }
        _ => Ok(()),
    }
}

async fn interactive_export(output: &Output) -> Result<()> {
    use dialoguer::Input;

    // List projects first
    let cmd = super::ProjectCommands::List {
        status: None,
        limit: 10,
    };
    execute_project_command(cmd, output).await?;

    let project_id: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Enter project ID")
        .interact_text()?;

    let export_types = vec!["Video", "Subtitles", "Audio only"];
    let export_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Export type")
        .items(&export_types)
        .default(0)
        .interact()?;

    let output_path: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Output file path")
        .interact_text()?;

    match export_idx {
        0 => {
            let cmd = super::ExportCommands::Video {
                project_id,
                output: output_path,
                video_format: "mp4".to_string(),
                quality: "high".to_string(),
                include_original: false,
                original_volume: 0.3,
            };
            execute_export_command(cmd, output).await
        }
        1 => {
            let cmd = super::ExportCommands::Subtitles {
                project_id,
                output: output_path,
                sub_format: "srt".to_string(),
                translated: true,
            };
            execute_export_command(cmd, output).await
        }
        2 => {
            let cmd = super::ExportCommands::Audio {
                project_id,
                output: output_path,
                audio_format: "wav".to_string(),
            };
            execute_export_command(cmd, output).await
        }
        _ => Ok(()),
    }
}

/// Print CLI banner
pub fn print_banner() {
    println!();
    println!(
        "{}",
        style(r#"
  _____     _ _   _____    _____     _ _
 |_   _|_ _| | |_|_   _|__|_   _|_ _| | | __
   | |/ _` | | / / | |/ _ \| |/ _` | | |/ /
   | | (_| | |   < | | (_) | | (_| | |   <
   |_|\__,_|_|_|\_\|_|\___/|_|\__,_|_|_|\_\
"#)
        .cyan()
    );
    println!(
        "  {} {}",
        style("Fully Offline AI Dubbing").bold(),
        style(format!("v{}", env!("CARGO_PKG_VERSION"))).dim()
    );
    println!();
}
