//! End-to-end CLI tests
//!
//! These tests verify the complete CLI workflow:
//! 1. Project creation
//! 2. Pipeline execution
//! 3. Export functionality

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn cli() -> Command {
    Command::cargo_bin("talktotalk-cli").unwrap()
}

#[test]
fn test_cli_help() {
    cli()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("TalkToTalk CLI"))
        .stdout(predicate::str::contains("project"))
        .stdout(predicate::str::contains("model"))
        .stdout(predicate::str::contains("pipeline"))
        .stdout(predicate::str::contains("export"));
}

#[test]
fn test_cli_version() {
    cli()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_info_command() {
    cli()
        .arg("info")
        .assert()
        .success()
        .stdout(predicate::str::contains("TalkToTalk System Information"))
        .stdout(predicate::str::contains("Version:"))
        .stdout(predicate::str::contains("Platform:"));
}

#[test]
fn test_info_requirements() {
    cli()
        .args(["info", "--requirements"])
        .assert()
        .success()
        .stdout(predicate::str::contains("System Requirements"))
        .stdout(predicate::str::contains("Minimum RAM"));
}

#[test]
fn test_info_languages() {
    cli()
        .args(["info", "--languages"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Supported Languages"))
        .stdout(predicate::str::contains("English"))
        .stdout(predicate::str::contains("Spanish"));
}

#[test]
fn test_model_list() {
    cli()
        .args(["model", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Available Models"))
        .stdout(predicate::str::contains("whisper"))
        .stdout(predicate::str::contains("nllb"))
        .stdout(predicate::str::contains("xtts"))
        .stdout(predicate::str::contains("wav2lip"));
}

#[test]
fn test_model_status() {
    cli()
        .args(["model", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Model Status"));
}

#[test]
fn test_project_list_empty_or_with_projects() {
    // This test accepts either empty list or existing projects
    cli()
        .args(["project", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Projects").or(predicate::str::contains("No projects")));
}

#[test]
fn test_project_create_missing_video() {
    cli()
        .args([
            "project",
            "create",
            "--name",
            "Test",
            "--video",
            "/nonexistent/video.mp4",
            "--target-lang",
            "es",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Video file not found"));
}

#[test]
fn test_full_workflow() {
    // Create a temporary directory for test files
    let temp_dir = tempdir().unwrap();
    let video_path = temp_dir.path().join("test_video.mp4");
    let subtitle_path = temp_dir.path().join("output.srt");

    // Create a dummy video file
    fs::write(&video_path, "dummy video content").unwrap();

    // 1. Create a project
    let output = cli()
        .args([
            "project",
            "create",
            "--name",
            "E2E Test Project",
            "--video",
            video_path.to_str().unwrap(),
            "--target-lang",
            "de",
        ])
        .assert()
        .success();

    // Extract project ID from output
    let stdout = String::from_utf8_lossy(&output.get_output().stdout);
    let project_id = extract_project_id(&stdout);
    assert!(!project_id.is_empty(), "Project ID should be extracted");

    // 2. Run transcription
    cli()
        .args(["pipeline", "transcribe", &project_id])
        .assert()
        .success()
        .stdout(predicate::str::contains("Transcription"))
        .stdout(predicate::str::contains("Created 3 segments"));

    // 3. Run translation
    cli()
        .args(["pipeline", "translate", &project_id])
        .assert()
        .success()
        .stdout(predicate::str::contains("Translation"))
        .stdout(predicate::str::contains("Translated 3 segments"));

    // 4. Check pipeline status
    cli()
        .args(["pipeline", "status", &project_id])
        .assert()
        .success()
        .stdout(predicate::str::contains("Total Segments: 3"))
        .stdout(predicate::str::contains("Transcribed: 3"))
        .stdout(predicate::str::contains("Translated: 3"));

    // 5. Export subtitles
    cli()
        .args([
            "export",
            "subtitles",
            &project_id,
            "--output",
            subtitle_path.to_str().unwrap(),
            "--translated",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Subtitles exported"));

    // 6. Verify subtitle file was created
    assert!(subtitle_path.exists(), "Subtitle file should be created");
    let subtitle_content = fs::read_to_string(&subtitle_path).unwrap();
    assert!(
        subtitle_content.contains("[DE]"),
        "Subtitle should contain translated text"
    );
    assert!(
        subtitle_content.contains("-->"),
        "Subtitle should have SRT format timestamps"
    );

    // 7. Show project details
    cli()
        .args(["project", "show", &project_id])
        .assert()
        .success()
        .stdout(predicate::str::contains("E2E Test Project"))
        .stdout(predicate::str::contains("de"));

    // 8. Delete the project
    cli()
        .args(["project", "delete", &project_id, "--force"])
        .assert()
        .success()
        .stdout(predicate::str::contains("deleted"));
}

#[test]
fn test_pipeline_dry_run() {
    let temp_dir = tempdir().unwrap();
    let video_path = temp_dir.path().join("test_video.mp4");
    fs::write(&video_path, "dummy video content").unwrap();

    // Create project
    let output = cli()
        .args([
            "project",
            "create",
            "--name",
            "Dry Run Test",
            "--video",
            video_path.to_str().unwrap(),
            "--target-lang",
            "ja",
        ])
        .assert()
        .success();

    let stdout = String::from_utf8_lossy(&output.get_output().stdout);
    let project_id = extract_project_id(&stdout);

    // Run pipeline with --dry-run
    cli()
        .args(["pipeline", "run", &project_id, "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("DRY RUN"))
        .stdout(predicate::str::contains("Would run: Transcription"))
        .stdout(predicate::str::contains("Would run: Translation"))
        .stdout(predicate::str::contains("Would run: Voice Cloning"))
        .stdout(predicate::str::contains("Would run: Lip Sync"))
        .stdout(predicate::str::contains("Would run: Compositing"));

    // Clean up
    cli()
        .args(["project", "delete", &project_id, "--force"])
        .assert()
        .success();
}

#[test]
fn test_json_output_format() {
    cli()
        .args(["--format", "json", "model", "list"])
        .assert()
        .success();
}

#[test]
fn test_project_subcommands_help() {
    cli()
        .args(["project", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("create"))
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("delete"));
}

#[test]
fn test_pipeline_subcommands_help() {
    cli()
        .args(["pipeline", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("run"))
        .stdout(predicate::str::contains("transcribe"))
        .stdout(predicate::str::contains("translate"))
        .stdout(predicate::str::contains("clone"))
        .stdout(predicate::str::contains("sync"))
        .stdout(predicate::str::contains("status"));
}

#[test]
fn test_export_subcommands_help() {
    cli()
        .args(["export", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("video"))
        .stdout(predicate::str::contains("subtitles"))
        .stdout(predicate::str::contains("audio"));
}

// Helper function to extract project ID from CLI output
fn extract_project_id(output: &str) -> String {
    for line in output.lines() {
        if line.contains("Project ID:") {
            return line
                .split(':')
                .nth(1)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
        }
    }
    // Try to find UUID pattern if Project ID line not found
    let uuid_pattern = regex::Regex::new(
        r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}",
    )
    .unwrap();
    uuid_pattern
        .find(output)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod format_tests {
    use super::*;

    #[test]
    fn test_output_format_text_default() {
        cli()
            .args(["info"])
            .assert()
            .success()
            .stdout(predicate::str::contains("TalkToTalk"));
    }

    #[test]
    fn test_verbose_flag() {
        cli()
            .args(["--verbose", "info"])
            .assert()
            .success();
    }
}
