//! Tools module — Tool trait, ToolRegistry, and tool implementations

pub mod applescript;
pub mod confirm;
pub mod shell;

pub use shell::ShellExecutor;

use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Tool output structure
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolOutput {
    /// Output content (text/JSON)
    pub content: String,
    /// Whether the execution resulted in an error
    pub is_error: bool,
    /// Optional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl ToolOutput {
    /// Create a successful output
    pub fn success(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: false,
            metadata: None,
        }
    }

    /// Create a successful output with metadata
    pub fn success_with_metadata(content: impl Into<String>, metadata: serde_json::Value) -> Self {
        Self {
            content: content.into(),
            is_error: false,
            metadata: Some(metadata),
        }
    }

    /// Create an error output
    pub fn error(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: true,
            metadata: None,
        }
    }
}

/// Tool trait — each tool corresponds to an executable system capability
pub trait Tool: Send + Sync {
    /// Tool unique identifier (e.g., "app_list")
    fn name(&self) -> &str;

    /// Tool description (used by LLM for tool selection)
    fn description(&self) -> &str;

    /// JSON Schema describing the tool's parameters
    fn parameters_schema(&self) -> serde_json::Value;

    /// Whether this tool is dangerous and requires confirmation
    fn is_dangerous(&self) -> bool;

    /// Execute the tool with the given arguments
    fn execute(&self, args: &serde_json::Value) -> Result<ToolOutput>;
}
