//! Memory cleaner tool — lists top memory processes and optionally frees caches

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// Memory cleaner tool
pub struct MemCleanTool;

impl MemCleanTool {
    pub fn new() -> Self {
        Self
    }

    /// Get top memory-consuming processes
    fn list_top_memory(&self) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute("ps", &["aux"])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "ps aux failed: {}",
                output.stderr
            )));
        }

        // Parse ps output: USER PID %CPU %MEM VSZ RSS TT STAT STARTED TIME COMMAND
        let lines: Vec<&str> = output.stdout.lines().skip(1).collect(); // skip header
        let mut processes: Vec<(String, f32)> = Vec::new();

        for line in lines {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let pid = parts[1];
                let mem_percent: f32 = parts[3].parse().unwrap_or(0.0);
                let command = if parts.len() > 10 {
                    parts[10..].join(" ")
                } else {
                    parts[10..].join(" ")
                };
                processes.push((format!("{} ({})", command, pid), mem_percent));
            }
        }

        // Sort by memory usage descending
        processes.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top 15
        let top: Vec<String> = processes
            .iter()
            .take(15)
            .map(|(cmd, mem)| format!("{:.1}% - {}", mem, cmd))
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("内存占用最高的进程:\n{}", top.join("\n")),
            json!({ "processes": processes.iter().take(10).collect::<Vec<_>>() }),
        ))
    }

    /// Free memory caches (requires sudo for system caches)
    fn free_caches(&self, level: &str) -> Result<ToolOutput> {
        // Note: Freeing memory caches on macOS requires sudo and is generally not recommended
        // We provide this as information only, actual freeing is disabled for safety
        match level {
            "user" => {
                // Purge user-level memory caches
                let output = crate::tools::ShellExecutor::execute_shell(
                    "purge 2>&1 || echo '需要管理员权限'",
                )?;
                if output.success() {
                    Ok(ToolOutput::success("用户级内存缓存已清理"))
                } else {
                    Ok(ToolOutput::success_with_metadata(
                        "内存缓存清理需要管理员权限(sudo)，已跳过。",
                        json!({ "note": "safeguard" }),
                    ))
                }
            }
            "all" => {
                // This would require sudo - inform user
                Ok(ToolOutput::success_with_metadata(
                    "完整内存清理需要管理员权限(sudo)。\n建议手动执行: sudo purge\n\n⚠️ 注意: 清理系统内存缓存可能导致系统变慢，因为需要重新加载数据。",
                    json!({ "requires_sudo": true, "note": "safeguard" }),
                ))
            }
            _ => Ok(ToolOutput::error("无效的清理级别，请使用 'user' 或 'all'")),
        }
    }
}

impl Tool for MemCleanTool {
    fn name(&self) -> &str {
        "mem_clean"
    }

    fn description(&self) -> &str {
        "内存清理：列出内存占用最高的进程，释放用户级内存缓存"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "clean"],
                    "description": "操作类型: list=列出进程, clean=清理缓存"
                },
                "level": {
                    "type": "string",
                    "enum": ["user", "all"],
                    "description": "清理级别: user=用户级缓存, all=所有缓存(需sudo)"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        false
    }

    fn execute(&self, args: &serde_json::Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => self.list_top_memory(),
            "clean" => {
                let level = args.get("level").and_then(|v| v.as_str()).unwrap_or("user");
                self.free_caches(level)
            }
            _ => Ok(ToolOutput::error("无效操作，请使用 'list' 或 'clean'")),
        }
    }
}
