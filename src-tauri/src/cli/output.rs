//! Output formatting utilities for CLI

use console::{style, Style, Term};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use serde::Serialize;
use std::io::Write;
use tabled::{Table, Tabled};

use super::OutputFormat;

/// Styled output helper
pub struct Output {
    format: OutputFormat,
    term: Term,
}

impl Output {
    pub fn new(format: OutputFormat) -> Self {
        Self {
            format,
            term: Term::stdout(),
        }
    }

    /// Print a success message
    pub fn success(&self, message: &str) {
        match self.format {
            OutputFormat::Text => {
                println!("{} {}", style("✓").green().bold(), message);
            }
            OutputFormat::Json => {
                self.json(&serde_json::json!({
                    "status": "success",
                    "message": message
                }));
            }
        }
    }

    /// Print an error message
    pub fn error(&self, message: &str) {
        match self.format {
            OutputFormat::Text => {
                eprintln!("{} {}", style("✗").red().bold(), message);
            }
            OutputFormat::Json => {
                self.json(&serde_json::json!({
                    "status": "error",
                    "message": message
                }));
            }
        }
    }

    /// Print a warning message
    pub fn warning(&self, message: &str) {
        match self.format {
            OutputFormat::Text => {
                println!("{} {}", style("⚠").yellow().bold(), message);
            }
            OutputFormat::Json => {
                self.json(&serde_json::json!({
                    "status": "warning",
                    "message": message
                }));
            }
        }
    }

    /// Print an info message
    pub fn info(&self, message: &str) {
        match self.format {
            OutputFormat::Text => {
                println!("{} {}", style("ℹ").blue().bold(), message);
            }
            OutputFormat::Json => {
                self.json(&serde_json::json!({
                    "status": "info",
                    "message": message
                }));
            }
        }
    }

    /// Print a header
    pub fn header(&self, title: &str) {
        if matches!(self.format, OutputFormat::Text) {
            println!();
            println!("{}", style(title).cyan().bold().underlined());
            println!();
        }
    }

    /// Print a table
    pub fn table<T: Tabled>(&self, items: &[T]) {
        if matches!(self.format, OutputFormat::Text) {
            let table = Table::new(items).to_string();
            println!("{}", table);
        }
    }

    /// Print JSON data
    pub fn json<T: Serialize>(&self, data: &T) {
        if let Ok(json) = serde_json::to_string_pretty(data) {
            println!("{}", json);
        }
    }

    /// Print raw data (respects format)
    pub fn data<T: Serialize + std::fmt::Debug>(&self, data: &T) {
        match self.format {
            OutputFormat::Text => {
                println!("{:#?}", data);
            }
            OutputFormat::Json => {
                self.json(data);
            }
        }
    }

    /// Print key-value pair
    pub fn kv(&self, key: &str, value: &str) {
        if matches!(self.format, OutputFormat::Text) {
            println!("  {} {}", style(format!("{}:", key)).dim(), value);
        }
    }

    /// Print a list item
    pub fn list_item(&self, item: &str) {
        if matches!(self.format, OutputFormat::Text) {
            println!("  {} {}", style("•").dim(), item);
        }
    }

    /// Print a blank line
    pub fn blank(&self) {
        if matches!(self.format, OutputFormat::Text) {
            println!();
        }
    }

    /// Clear the terminal
    pub fn clear(&self) {
        let _ = self.term.clear_screen();
    }
}

/// Progress bar helper for pipeline stages
pub struct PipelineProgress {
    multi: MultiProgress,
    bars: Vec<ProgressBar>,
    stage_names: Vec<String>,
}

impl PipelineProgress {
    pub fn new(stages: &[&str]) -> Self {
        let multi = MultiProgress::new();
        let mut bars = Vec::new();
        let stage_names: Vec<String> = stages.iter().map(|s| s.to_string()).collect();

        for (i, stage) in stages.iter().enumerate() {
            let style = ProgressStyle::with_template(
                "{prefix:.bold.dim} [{bar:40.cyan/blue}] {pos:>3}% {msg}",
            )
            .unwrap()
            .progress_chars("█▓▒░  ");

            let pb = multi.add(ProgressBar::new(100));
            pb.set_style(style);
            pb.set_prefix(format!("[{}/{}] {}", i + 1, stages.len(), stage));
            bars.push(pb);
        }

        Self {
            multi,
            bars,
            stage_names,
        }
    }

    pub fn set_stage_progress(&self, stage_index: usize, progress: u64, message: &str) {
        if let Some(bar) = self.bars.get(stage_index) {
            bar.set_position(progress);
            bar.set_message(message.to_string());
        }
    }

    pub fn complete_stage(&self, stage_index: usize) {
        if let Some(bar) = self.bars.get(stage_index) {
            bar.finish_with_message(style("Done").green().to_string());
        }
    }

    pub fn fail_stage(&self, stage_index: usize, error: &str) {
        if let Some(bar) = self.bars.get(stage_index) {
            bar.abandon_with_message(format!("{} {}", style("Failed:").red(), error));
        }
    }

    pub fn finish_all(&self) {
        for bar in &self.bars {
            if !bar.is_finished() {
                bar.finish();
            }
        }
    }
}

/// Spinner for indeterminate progress
pub struct Spinner {
    pb: ProgressBar,
}

impl Spinner {
    pub fn new(message: &str) -> Self {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::with_template("{spinner:.cyan} {msg}")
                .unwrap()
                .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]),
        );
        pb.set_message(message.to_string());
        pb.enable_steady_tick(std::time::Duration::from_millis(80));

        Self { pb }
    }

    pub fn set_message(&self, message: &str) {
        self.pb.set_message(message.to_string());
    }

    pub fn finish(&self, message: &str) {
        self.pb
            .finish_with_message(format!("{} {}", style("✓").green(), message));
    }

    pub fn fail(&self, message: &str) {
        self.pb
            .finish_with_message(format!("{} {}", style("✗").red(), message));
    }
}

/// Table row types for CLI output
#[derive(Tabled)]
pub struct ProjectRow {
    #[tabled(rename = "ID")]
    pub id: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "Status")]
    pub status: String,
    #[tabled(rename = "Source")]
    pub source_lang: String,
    #[tabled(rename = "Target")]
    pub target_lang: String,
    #[tabled(rename = "Created")]
    pub created_at: String,
}

#[derive(Tabled)]
pub struct ModelRow {
    #[tabled(rename = "ID")]
    pub id: String,
    #[tabled(rename = "Name")]
    pub name: String,
    #[tabled(rename = "Type")]
    pub model_type: String,
    #[tabled(rename = "Size")]
    pub size: String,
    #[tabled(rename = "Status")]
    pub status: String,
}

#[derive(Tabled)]
pub struct SegmentRow {
    #[tabled(rename = "#")]
    pub index: usize,
    #[tabled(rename = "Start")]
    pub start: String,
    #[tabled(rename = "End")]
    pub end: String,
    #[tabled(rename = "Original")]
    pub original: String,
    #[tabled(rename = "Translated")]
    pub translated: String,
}

/// Format duration in seconds to human readable
pub fn format_duration(seconds: f64) -> String {
    let total_secs = seconds as u64;
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let secs = total_secs % 60;

    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    } else {
        format!("{:02}:{:02}", minutes, secs)
    }
}

/// Format bytes to human readable
pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0.0), "00:00");
        assert_eq!(format_duration(65.0), "01:05");
        assert_eq!(format_duration(3661.0), "01:01:01");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(500), "500 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1048576), "1.00 MB");
        assert_eq!(format_bytes(1073741824), "1.00 GB");
    }
}
