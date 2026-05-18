//! Tools module — Tool trait, ToolRegistry, and tool implementations

pub mod applescript;
pub mod confirm;
pub mod shell;

pub use shell::ShellExecutor;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

/// Tool registry — stores and retrieves tools by name
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    /// Create a new empty tool registry
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Register a tool
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        self.tools.insert(tool.name().to_string(), tool);
    }

    /// Find a tool by name
    pub fn find(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    /// List all registered tools
    pub fn list_all(&self) -> Vec<&dyn Tool> {
        self.tools.values().map(|t| t.as_ref()).collect()
    }

    /// Get all tool schemas for LLM function calling
    pub fn all_schemas(&self) -> Vec<crate::llm::types::ToolSchema> {
        self.tools
            .values()
            .map(|t| crate::llm::types::ToolSchema {
                name: t.name().to_string(),
                description: t.description().to_string(),
                parameters: t.parameters_schema(),
            })
            .collect()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
