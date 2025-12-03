//! TalkToTalk CLI - Command-line interface for video dubbing
//!
//! Usage:
//!   talktotalk-cli project create --name "My Video" --video input.mp4 --target-lang es
//!   talktotalk-cli model download all
//!   talktotalk-cli pipeline run <project-id>
//!   talktotalk-cli export video <project-id> -o output.mp4

use anyhow::Result;
use talktotalk_lib::cli;

#[tokio::main]
async fn main() -> Result<()> {
    // Print banner
    cli::runner::print_banner();

    // Initialize CLI environment
    cli::runner::init()?;

    // Run CLI
    match cli::runner::run().await {
        Ok(()) => {
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("\x1b[31mError:\x1b[0m {}", e);
            if std::env::var("RUST_BACKTRACE").is_ok() {
                eprintln!("\nBacktrace:\n{:?}", e);
            }
            std::process::exit(1);
        }
    }
}
