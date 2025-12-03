mod project;
mod pipeline;
mod model;
mod settings;

pub use project::*;
pub use pipeline::*;
pub use model::*;
pub use settings::*;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> CommandResult<T> {
    pub fn ok(data: T) -> Self {
        CommandResult {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(error: String) -> Self {
        CommandResult {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

// Health check command
#[tauri::command]
pub fn health_check() -> Result<String, String> {
    Ok("healthy".to_string())
}
