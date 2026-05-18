//! Firewall tool — check and manage macOS firewall status

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Firewall tool for macOS — check and display firewall status
pub struct FirewallTool;

impl FirewallTool {
    pub fn new() -> Self {
        Self
    }

    /// Check firewall status using /usr/libexec/ApplicationFirewall/socketfilterfw
    fn check_status(&self) -> Result<ToolOutput> {
        // Method 1: Use system_profiler for firewall info
        let output = ShellExecutor::execute_shell(
            "defaults read /Library/Preferences/com.apple.防火墙 GlobalState 2>/dev/null || echo 'NOT_FOUND'"
        )?;

        let global_state = if output.stdout.trim() == "NOT_FOUND" {
            // Firewall might be disabled or not configured
            -1
        } else {
            output.stdout.trim().parse().unwrap_or(-1)
        };

        // Also check via /usr/libexec/ApplicationFirewall/socketfilterfw
        let sfp_output = ShellExecutor::execute(
            "/usr/libexec/ApplicationFirewall/socketfilterfw",
            &["--getglobalstate"],
        )?;

        let status = if sfp_output.success() {
            let output_str = sfp_output.stdout.to_lowercase();
            if output_str.contains("enabled") || output_str.contains("on") {
                "enabled"
            } else if output_str.contains("disabled") || output_str.contains("off") {
                "disabled"
            } else {
                "unknown"
            }
        } else {
            // Fallback to defaults read
            match global_state {
                0 => "disabled",
                1 => "enabled_for_specific_services",
                2 => "enabled",
                _ => "disabled_or_not_configured",
            }
        };

        let (status_emoji, status_text, status_level) = match status {
            "enabled" => ("🟢", "防火墙已开启", "secure"),
            "enabled_for_specific_services" => ("🟡", "防火墙已开启（仅限指定服务）", "partial"),
            "disabled" | "disabled_or_not_configured" => ("🔴", "防火墙已关闭", "insecure"),
            _ => ("⚪", "防火墙状态未知", "unknown"),
        };

        let mut hints = Vec::new();
        if status != "enabled" && status != "enabled_for_specific_services" {
            hints.push("建议：在 系统设置 > 隐私与安全性 > 防火墙 中开启防火墙");
        }

        let result = format!(
            "{} {}\n\n当前状态: {}\n\n建议: {}",
            status_emoji,
            status_text,
            match status {
                "enabled" => "完全开启",
                "enabled_for_specific_services" => "部分开启",
                "disabled" | "disabled_or_not_configured" => "已关闭",
                _ => "未知",
            },
            if hints.is_empty() {
                "防火墙状态良好".to_string()
            } else {
                hints.join("\n")
            }
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({
                "firewall_status": status,
                "status_level": status_level,
                "recommendation": if hints.is_empty() { "secure" } else { "enable_firewall" },
                "hints": hints
            }),
        ))
    }

    /// List apps blocked by firewall
    fn list_blocked(&self) -> Result<ToolOutput> {
        let output = ShellExecutor::execute(
            "/usr/libexec/ApplicationFirewall/socketfilterfw",
            &["--listblockedapps"],
        )?;

        if !output.success() {
            return Ok(ToolOutput::success_with_metadata(
                "无法获取被阻止的应用列表（需要管理员权限）",
                serde_json::json!({
                    "status": "restricted",
                    "note": "需要 sudo 或管理员权限查看完整列表"
                }),
            ));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let apps: Vec<String> = lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .collect();

        if apps.is_empty() {
            return Ok(ToolOutput::success_with_metadata(
                "没有发现被防火墙阻止的应用",
                serde_json::json!({"blocked_apps": [], "count": 0 }),
            ));
        }

        let result = format!(
            "🚫 防火墙阻止的应用 ({} 个):\n\n{}",
            apps.len(),
            apps.iter()
                .enumerate()
                .map(|(i, app)| format!("{}. {}", i + 1, app))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"blocked_apps": apps, "count": apps.len() }),
        ))
    }
}

impl Tool for FirewallTool {
    fn name(&self) -> &str {
        "firewall"
    }

    fn description(&self) -> &str {
        "防火墙状态：检查 macOS 防火墙是否开启，查看被阻止的应用列表"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["status", "list_blocked"],
                    "description": "操作：status=检查防火墙状态, list_blocked=查看阻止列表"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        false
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("status");

        match action {
            "status" => self.check_status(),
            "list_blocked" => self.list_blocked(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: status, list_blocked",
                action
            ))),
        }
    }
}
