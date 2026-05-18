//! Process management tool — list, kill, and monitor macOS processes

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Process management tool for macOS process operations
pub struct ProcessTool;

impl ProcessTool {
    /// Create a new ProcessTool
    pub fn new() -> Self {
        Self
    }

    /// List running processes using `ps aux`
    fn list_processes(&self, args: &Value) -> Result<ToolOutput> {
        let limit = args
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(30) as usize;
        let sort_by = args
            .get("sort_by")
            .and_then(|v| v.as_str())
            .unwrap_or("cpu");

        let ps_args = match sort_by {
            "memory" | "mem" => vec!["aux", "-m"],  // sort by memory
            _ => vec!["aux"],  // default sort by CPU
        };

        let output = ShellExecutor::execute("ps", &ps_args)?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "获取进程列表失败: {}",
                output.stderr
            )));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        if lines.is_empty() {
            return Ok(ToolOutput::success("没有找到运行中的进程"));
        }

        // Parse ps output: USER PID %CPU %MEM VSZ RSS TT STAT STARTED TIME COMMAND
        let header = lines[0];
        let processes: Vec<Value> = lines
            .iter()
            .skip(1)
            .take(limit)
            .filter(|l| !l.is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 11 {
                    let command = parts[10..].join(" ");
                    serde_json::json!({
                        "user": parts[0],
                        "pid": parts[1],
                        "cpu_percent": parts[2],
                        "mem_percent": parts[3],
                        "vsz": parts[4],
                        "rss": parts[5],
                        "stat": parts[7],
                        "command": command,
                    })
                } else {
                    serde_json::json!({"raw": line})
                }
            })
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("找到 {} 个进程 (显示前 {} 个)", processes.len(), limit),
            serde_json::json!({"processes": processes, "header": header}),
        ))
    }

    /// Kill a process by PID
    fn kill_process(&self, pid: u32) -> Result<ToolOutput> {
        let pid_str = pid.to_string();

        // Try SIGTERM first (graceful)
        let output = ShellExecutor::execute("kill", &[&pid_str])?;

        if output.success() {
            // Check if the process is still running
            let check = ShellExecutor::execute("ps", &["-p", &pid_str])?;
            if check.success() {
                // Process still running, try SIGKILL
                let force_output = ShellExecutor::execute("kill", &["-9", &pid_str])?;
                if force_output.success() {
                    Ok(ToolOutput::success(format!(
                        "✅ 进程 {} 已强制终止",
                        pid
                    )))
                } else {
                    Ok(ToolOutput::error(format!(
                        "无法终止进程 {}: {}",
                        pid, force_output.stderr
                    )))
                }
            } else {
                Ok(ToolOutput::success(format!(
                    "✅ 进程 {} 已终止",
                    pid
                )))
            }
        } else {
            Ok(ToolOutput::error(format!(
                "终止进程 {} 失败: {}",
                pid, output.stderr
            )))
        }
    }

    /// Get resource usage for a specific process
    fn get_usage(&self, pid: u32) -> Result<ToolOutput> {
        let pid_str = pid.to_string();
        let output = ShellExecutor::execute("ps", &["-p", &pid_str, "-o", "pid,pcpu,pmem,rss,vsz,command"])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "无法获取进程 {} 的资源使用信息",
                pid
            )));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        if lines.len() < 2 {
            return Ok(ToolOutput::error(format!("进程 {} 不存在", pid)));
        }

        let parts: Vec<&str> = lines[1].split_whitespace().collect();
        if parts.len() >= 5 {
            Ok(ToolOutput::success_with_metadata(
                format!("进程 {} 资源使用", pid),
                serde_json::json!({
                    "pid": parts[0],
                    "cpu_percent": parts[1],
                    "mem_percent": parts[2],
                    "rss_kb": parts[3],
                    "vsz_kb": parts[4],
                    "command": parts[5..].join(" "),
                }),
            ))
        } else {
            Ok(ToolOutput::success(lines[1]))
        }
    }
}

impl Tool for ProcessTool {
    fn name(&self) -> &str {
        "process"
    }

    fn description(&self) -> &str {
        "进程管理：列出运行中的进程、终止进程、查看进程资源使用"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "kill", "usage"],
                    "description": "操作类型：list=列出进程, kill=终止进程, usage=查看资源使用"
                },
                "pid": {
                    "type": "integer",
                    "description": "进程 ID（kill/usage 操作使用）"
                },
                "limit": {
                    "type": "integer",
                    "description": "列出进程的数量限制",
                    "default": 30
                },
                "sort_by": {
                    "type": "string",
                    "enum": ["cpu", "memory"],
                    "description": "排序方式",
                    "default": "cpu"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        // Kill is dangerous
        true
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => self.list_processes(args),
            "kill" => {
                let pid = args
                    .get("pid")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                if pid == 0 {
                    return Ok(ToolOutput::error("kill 操作需要提供 pid 参数"));
                }
                self.kill_process(pid)
            }
            "usage" => {
                let pid = args
                    .get("pid")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                if pid == 0 {
                    return Ok(ToolOutput::error("usage 操作需要提供 pid 参数"));
                }
                self.get_usage(pid)
            }
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: list, kill, usage",
                action
            ))),
        }
    }
}
