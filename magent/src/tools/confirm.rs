//! Confirm tool — dangerous operation confirmation using dialoguer

use anyhow::Result;
use dialoguer::Confirm;
use serde_json::Value;

/// Confirm tool handles dangerous operation confirmation prompts
pub struct ConfirmTool;

impl ConfirmTool {
    /// Show a confirmation prompt for a dangerous tool execution
    /// Returns true if the user confirms, false otherwise
    pub fn confirm_dangerous(tool_name: &str, args: &Value) -> Result<bool> {
        let args_str = serde_json::to_string_pretty(args).unwrap_or_else(|_| args.to_string());
        let prompt = format!(
            "⚠️  即将执行危险操作:\n  工具: {}\n  参数: {}\n\n确认执行？",
            tool_name, args_str
        );

        let confirmed = Confirm::new()
            .with_prompt(prompt)
            .default(false)
            .wait_for_newline(true)
            .interact()?;

        Ok(confirmed)
    }
}
