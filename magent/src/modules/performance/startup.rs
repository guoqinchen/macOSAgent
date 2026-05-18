//! Startup items management tool — list and manage login items

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// Startup items management tool
pub struct StartupTool;

impl StartupTool {
    pub fn new() -> Self {
        Self
    }

    /// List all login items
    fn list_login_items(&self) -> Result<ToolOutput> {
        // Get login items from System Settings (macOS 13+)
        let output = crate::tools::ShellExecutor::execute(
            "osascript",
            &["-e", "tell application \"System Events\" to get the name of every login item"],
        )?;

        let items = if output.success() && !output.stdout.trim().is_empty() && output.stdout.trim() != "error" {
            output.stdout
                .split(", ")
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        if items.is_empty() {
            return Ok(ToolOutput::success_with_metadata(
                "未找到登录项",
                json!({ "items": [], "count": 0 }),
            ));
        }

        let result = format!(
                "登录项 ({} 个):\n\n{}\n\n使用 `magent startup enable/disable <name>` 管理登录项",
                items.len(),
                items.iter()
                    .enumerate()
                    .map(|(i, item)| format!("{}. {}", i + 1, item))
                    .collect::<Vec<_>>()
                    .join("\n")
            );

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "items": items, "count": items.len() }),
        ))
    }

    /// List LaunchAgents (user-level)
    fn list_launch_agents(&self) -> Result<ToolOutput> {
        let home = std::env::var("HOME").unwrap_or_default();
        let launch_agents_path = format!("{}/Library/LaunchAgents", home);

        let output = crate::tools::ShellExecutor::execute(
            "ls",
            &["-la", &launch_agents_path],
        )?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "无法读取 LaunchAgents: {}",
                output.stderr
            )));
        }

        let lines: Vec<&str> = output.stdout.lines().skip(1).collect();
        let mut items = Vec::new();

        for line in lines {
            if line.contains(".plist") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 9 {
                    let perms = parts[0].to_string();
                    let size = parts[4].to_string();
                    let date = format!("{} {} {}", parts[5], parts[6], parts[7]);
                    let name = parts[8..].join(" ").to_string();
                    items.push(json!({
                        "name": name,
                        "path": format!("{}/{}", launch_agents_path, name),
                        "perms": perms,
                        "size": size,
                        "date": date,
                        "type": "LaunchAgent"
                    }));
                }
            }
        }

        if items.is_empty() {
            return Ok(ToolOutput::success_with_metadata(
                "未找到用户级 LaunchAgents",
                json!({ "items": [], "count": 0 }),
            ));
        }

        let result = format!(
                "用户 LaunchAgents ({} 个):\n\n{}\n\n⚠️ 修改 LaunchAgents 需要管理员权限",
                items.len(),
                items.iter()
                    .enumerate()
                    .map(|(i, item)| format!(
                        "{}. {} ({})",
                        i + 1,
                        item["name"],
                        item["type"]
                    ))
                    .collect::<Vec<_>>()
                    .join("\n")
            );

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "items": items, "count": items.len() }),
        ))
    }

    /// Enable or disable a login item (requires osascript)
    fn set_login_item(&self, name: &str, enable: bool) -> Result<ToolOutput> {
        let action = if enable { "true" } else { "false" };
        let script = format!(
            "tell application \"System Events\"\n set login item \"{}\" to {{hidden:{}}}\nend tell",
            name, action
        );

        let output = crate::tools::ShellExecutor::execute(
            "osascript",
            &["-e", &script],
        )?;

        if output.success() {
            Ok(ToolOutput::success(format!(
                "{} 登录项 '{}'",
                if enable { "已启用" } else { "已禁用" },
                name
            )))
        } else {
            Ok(ToolOutput::error(format!(
                "无法修改登录项 '{}': {}\n\n可能原因:\n1. 登录项名称不匹配\n2. 需要在 系统设置 > 通用 > 登录项 中手动管理",
                name,
                output.stderr
            )))
        }
    }
}

impl Tool for StartupTool {
    fn name(&self) -> &str {
        "startup"
    }

    fn description(&self) -> &str {
        "启动项管理：列出并管理 macOS 登录项和 LaunchAgents"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "list_agents", "enable", "disable"],
                    "description": "操作: list=登录项列表, list_agents=LaunchAgents列表, enable=启用, disable=禁用"
                },
                "name": {
                    "type": "string",
                    "description": "登录项名称 (用于 enable/disable)"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        false
    }

    fn execute(&self, args: &serde_json::Value) -> Result<ToolOutput> {
        let action = args.get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => self.list_login_items(),
            "list_agents" => self.list_launch_agents(),
            "enable" => {
                let name = args.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.is_empty() {
                    return Ok(ToolOutput::error("请提供登录项名称"));
                }
                self.set_login_item(name, true)
            }
            "disable" => {
                let name = args.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.is_empty() {
                    return Ok(ToolOutput::error("请提供登录项名称"));
                }
                self.set_login_item(name, false)
            }
            _ => Ok(ToolOutput::error("无效操作，请使用 list, list_agents, enable, disable")),
        }
    }
}
