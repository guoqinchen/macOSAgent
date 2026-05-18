//! Diagnostics tool — collect system state for intelligent diagnosis

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// System state information collected for diagnostics
#[derive(Debug)]
struct SystemState {
    macos_version: String,
    architecture: String,
    cpu_usage: String,
    memory_usage: String,
    disk_usage: String,
    uptime: String,
    top_processes: String,
    recent_errors: String,
}

/// Diagnostics tool — collects system state and generates a diagnostic report
pub struct DiagnosticsTool;

impl DiagnosticsTool {
    /// Create a new DiagnosticsTool
    pub fn new() -> Self {
        Self
    }

    /// Collect the current system state
    fn collect_system_state(&self) -> Result<SystemState> {
        // macOS version
        let version_output = ShellExecutor::execute("sw_vers", &["-productVersion"])?;
        let macos_version = if version_output.success() {
            version_output.stdout.trim().to_string()
        } else {
            "Unknown".to_string()
        };

        // Architecture
        let arch_output = ShellExecutor::execute("uname", &["-m"])?;
        let architecture = if arch_output.success() {
            let arch = arch_output.stdout.trim();
            if arch == "arm64" {
                "Apple Silicon".to_string()
            } else {
                format!("Intel ({})", arch)
            }
        } else {
            "Unknown".to_string()
        };

        // CPU usage (top 3 lines of top output)
        let cpu_output = ShellExecutor::execute_shell("top -l 1 -n 0 -s 0 | head -10")?;
        let cpu_usage = if cpu_output.success() {
            cpu_output
                .stdout
                .lines()
                .take(10)
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            "Unable to get CPU info".to_string()
        };

        // Memory usage
        let mem_output = ShellExecutor::execute_shell("vm_stat | head -10")?;
        let memory_usage = if mem_output.success() {
            mem_output.stdout
        } else {
            "Unable to get memory info".to_string()
        };

        // Disk usage
        let disk_output = ShellExecutor::execute("df", &["-h", "/"])?;
        let disk_usage = if disk_output.success() {
            disk_output.stdout
        } else {
            "Unable to get disk info".to_string()
        };

        // Uptime
        let uptime_output = ShellExecutor::execute("uptime", &[])?;
        let uptime = if uptime_output.success() {
            uptime_output.stdout.trim().to_string()
        } else {
            "Unknown".to_string()
        };

        // Top processes by CPU
        let top_output = ShellExecutor::execute_shell("ps aux | sort -nrk 3 | head -5")?;
        let top_processes = if top_output.success() {
            top_output.stdout
        } else {
            "Unable to get process info".to_string()
        };

        // Recent errors from log
        let log_output = ShellExecutor::execute(
            "log",
            &[
                "show",
                "--style",
                "compact",
                "--last",
                "1h",
                "--predicate",
                "messageType == 16",
            ],
        )?;
        let recent_errors = if log_output.success() {
            let lines: Vec<&str> = log_output.stdout.lines().take(20).collect();
            lines.join("\n")
        } else {
            "Unable to get recent errors".to_string()
        };

        Ok(SystemState {
            macos_version,
            architecture,
            cpu_usage,
            memory_usage,
            disk_usage,
            uptime,
            top_processes,
            recent_errors,
        })
    }

    /// Run a full diagnostic and generate a report
    fn run_diagnostics(&self) -> Result<ToolOutput> {
        let state = self.collect_system_state()?;

        let report = serde_json::json!({
            "macos_version": state.macos_version,
            "architecture": state.architecture,
            "cpu_usage": state.cpu_usage,
            "memory_usage": state.memory_usage,
            "disk_usage": state.disk_usage,
            "uptime": state.uptime,
            "top_processes": state.top_processes,
            "recent_errors": state.recent_errors,
        });

        Ok(ToolOutput::success_with_metadata(
            "系统诊断报告已生成",
            report,
        ))
    }

    /// Quick health check
    fn quick_check(&self) -> Result<ToolOutput> {
        let mut issues = Vec::new();

        // Check disk space
        let disk_output = ShellExecutor::execute_shell("df -h / | tail -1 | awk '{print $5}'")?;
        if disk_output.success() {
            let usage_str = disk_output.stdout.trim().trim_end_matches('%');
            if let Ok(usage) = usage_str.parse::<u32>() {
                if usage > 90 {
                    issues.push(serde_json::json!({
                        "severity": "critical",
                        "area": "磁盘空间",
                        "message": format!("磁盘使用率 {}%，空间严重不足", usage),
                        "suggestion": "清理不需要的文件，清空废纸篓，卸载不常用的应用"
                    }));
                } else if usage > 80 {
                    issues.push(serde_json::json!({
                        "severity": "warning",
                        "area": "磁盘空间",
                        "message": format!("磁盘使用率 {}%，空间偏少", usage),
                        "suggestion": "考虑清理缓存文件和临时文件"
                    }));
                }
            }
        }

        // Check memory pressure
        let mem_output =
            ShellExecutor::execute_shell("memory_pressure 2>/dev/null || vm_stat | head -5")?;
        if mem_output.success() && mem_output.stdout.contains("Pages free") {
            // Parse vm_stat output for memory pressure
            issues.push(serde_json::json!({
                "severity": "info",
                "area": "内存",
                "message": "内存状态已检查",
                "detail": mem_output.stdout.lines().take(5).collect::<Vec<_>>().join("\n")
            }));
        }

        // Check load average
        let load_output = ShellExecutor::execute_shell("sysctl -n vm.loadavg")?;
        if load_output.success() {
            let load = load_output.stdout.trim();
            let parts: Vec<&str> = load.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(load1) = parts[1].parse::<f64>() {
                    let cpu_count_output = ShellExecutor::execute_shell("sysctl -n hw.ncpu")?;
                    let cpu_count: f64 = if cpu_count_output.success() {
                        cpu_count_output.stdout.trim().parse().unwrap_or(4.0)
                    } else {
                        4.0
                    };
                    if load1 > cpu_count * 0.8 {
                        issues.push(serde_json::json!({
                            "severity": "warning",
                            "area": "CPU 负载",
                            "message": format!("系统负载 {:.1}（CPU 核心数: {:.0}），偏高", load1, cpu_count),
                            "suggestion": "检查是否有异常占用的进程"
                        }));
                    }
                }
            }
        }

        let status = if issues
            .iter()
            .any(|i| i.get("severity").and_then(|s| s.as_str()) == Some("critical"))
        {
            "⚠️ 系统存在需要注意的问题"
        } else if issues
            .iter()
            .any(|i| i.get("severity").and_then(|s| s.as_str()) == Some("warning"))
        {
            "🟡 系统基本正常，有轻微问题"
        } else {
            "✅ 系统状况良好"
        };

        Ok(ToolOutput::success_with_metadata(
            status,
            serde_json::json!({"issues": issues}),
        ))
    }
}

impl Tool for DiagnosticsTool {
    fn name(&self) -> &str {
        "diagnostics"
    }

    fn description(&self) -> &str {
        "智能诊断：收集系统状态并生成诊断报告，或快速健康检查"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["full", "quick"],
                    "description": "操作类型：full=完整诊断报告, quick=快速健康检查",
                    "default": "quick"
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
            .unwrap_or("quick");

        match action {
            "full" => self.run_diagnostics(),
            "quick" => self.quick_check(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: full, quick",
                action
            ))),
        }
    }
}
