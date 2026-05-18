//! Executor — tool lookup, safety confirmation, and execution

use anyhow::{anyhow, Result};

use crate::cli::CliOptions;
use crate::llm::types::ToolCall;
use crate::modules::ModuleRegistry;
use crate::tools::confirm::ConfirmTool;
use crate::tools::ToolOutput;

/// Executor handles tool call routing: lookup → safety check → confirm → execute
pub struct Executor;

impl Executor {
    /// Execute a tool call: find the tool, check if dangerous, confirm, and run
    pub fn execute_tool_call(
        registry: &ModuleRegistry,
        tool_call: &ToolCall,
        opts: &CliOptions,
    ) -> Result<ToolOutput> {
        // Find the tool in the registry
        let tool = registry
            .find_tool(&tool_call.name)
            .ok_or_else(|| anyhow!("Unknown tool: {}", tool_call.name))?;

        // Check if the tool is dangerous and requires confirmation
        if tool.is_dangerous() && !opts.yes {
            let confirmed = ConfirmTool::confirm_dangerous(
                &tool_call.name,
                &tool_call.arguments,
            )?;
            if !confirmed {
                return Ok(ToolOutput {
                    content: "操作已被用户取消".to_string(),
                    is_error: false,
                    metadata: Some(serde_json::json!({"cancelled": true})),
                });
            }
        }

        // Execute the tool
        let result = tool.execute(&tool_call.arguments);

        match result {
            Ok(output) => Ok(output),
            Err(e) => Ok(ToolOutput {
                content: format!("工具执行失败: {}", e),
                is_error: true,
                metadata: None,
            }),
        }
    }
}
