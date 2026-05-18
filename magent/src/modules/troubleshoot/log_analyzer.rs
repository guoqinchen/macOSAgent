//! Log Analyzer tool — fetch and analyze macOS system logs

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Log entry classification
#[derive(Debug, Clone)]
pub enum LogCategory {
    Error,
    Fault,
    Warning,
    Info,
    Unknown,
}

impl LogCategory {
    fn from_message_type(mt: u16) -> Self {
        match mt {
            16 => LogCategory::Error,
            17 => LogCategory::Fault,
            14..=15 => LogCategory::Warning,
            6..=8 => LogCategory::Info,
            _ => LogCategory::Unknown,
        }
    }

    fn emoji(&self) -> &str {
        match self {
            LogCategory::Error => "🔴",
            LogCategory::Fault => "💥",
            LogCategory::Warning => "🟡",
            LogCategory::Info => "🔵",
            LogCategory::Unknown => "⚪",
        }
    }

    fn label(&self) -> &str {
        match self {
            LogCategory::Error => "Error",
            LogCategory::Fault => "Fault",
            LogCategory::Warning => "Warning",
            LogCategory::Info => "Info",
            LogCategory::Unknown => "Unknown",
        }
    }
}

/// Log Analyzer tool for macOS system log analysis
pub struct LogAnalyzerTool;

impl LogAnalyzerTool {
    /// Create a new LogAnalyzerTool
    pub fn new() -> Self {
        Self
    }

    /// Fetch system logs using `log show` with the given predicate and time range
    fn fetch_logs(&self, predicate: &str, last: &str) -> Result<ToolOutput> {
        let mut args = vec![
            "show".to_string(),
            "--style".to_string(),
            "compact".to_string(),
        ];

        // Add time range
        if !last.is_empty() {
            args.push("--last".to_string());
            args.push(last.to_string());
        }

        // Add predicate
        if !predicate.is_empty() {
            args.push("--predicate".to_string());
            args.push(predicate.to_string());
        }

        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let output = ShellExecutor::execute("log", &args_ref)?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "获取系统日志失败: {}",
                output.stderr
            )));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let total_lines = lines.len();

        // Classify and summarize
        let (classified, summary) = self.classify_errors(&output.stdout);

        Ok(ToolOutput::success_with_metadata(
            format!(
                "获取到 {} 行日志，分类: {} 错误, {} 故障, {} 警告, {} 信息",
                total_lines,
                summary.errors,
                summary.faults,
                summary.warnings,
                summary.infos
            ),
            serde_json::json!({
                "total_lines": total_lines,
                "predicate": predicate,
                "last": last,
                "summary": {
                    "errors": summary.errors,
                    "faults": summary.faults,
                    "warnings": summary.warnings,
                    "infos": summary.infos,
                },
                "classified_entries": classified,
            }),
        ))
    }

    /// Classify error log entries from raw log output
    fn classify_errors(&self, raw: &str) -> (Vec<Value>, LogSummary) {
        let mut summary = LogSummary::default();
        let mut classified = Vec::new();

        for line in raw.lines().take(100) {
            if line.is_empty() {
                continue;
            }

            // Try to determine category from log content
            let category = if line.contains("Error") || line.contains("error") {
                summary.errors += 1;
                LogCategory::Error
            } else if line.contains("Fault") || line.contains("fault") {
                summary.faults += 1;
                LogCategory::Fault
            } else if line.contains("Warning") || line.contains("warning") {
                summary.warnings += 1;
                LogCategory::Warning
            } else {
                summary.infos += 1;
                LogCategory::Info
            };

            // Only include non-info entries in the classified list
            if !matches!(category, LogCategory::Info) {
                classified.push(serde_json::json!({
                    "category": category.label(),
                    "emoji": category.emoji(),
                    "line": line.trim().chars().take(200).collect::<String>(),
                }));
            }
        }

        (classified, summary)
    }

    /// Search logs for a specific keyword
    fn search_logs(&self, keyword: &str, last: &str) -> Result<ToolOutput> {
        let predicate = format!("eventMessage CONTAINS[cd] \"{}\"", keyword);
        self.fetch_logs(&predicate, last)
    }
}

/// Summary of log classification
#[derive(Default)]
struct LogSummary {
    errors: usize,
    faults: usize,
    warnings: usize,
    infos: usize,
}

impl Tool for LogAnalyzerTool {
    fn name(&self) -> &str {
        "log_analyzer"
    }

    fn description(&self) -> &str {
        "日志分析：获取和分析 macOS 系统日志，支持按类型/关键词过滤"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["fetch", "search"],
                    "description": "操作类型：fetch=获取日志, search=搜索关键词"
                },
                "predicate": {
                    "type": "string",
                    "description": "log show 过滤谓词（如 'messageType == 16' 过滤错误）"
                },
                "keyword": {
                    "type": "string",
                    "description": "搜索关键词（search 操作使用）"
                },
                "last": {
                    "type": "string",
                    "description": "时间范围（如 '1h', '1d', '7d'）",
                    "default": "1h"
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
            .unwrap_or("fetch");

        let last = args
            .get("last")
            .and_then(|v| v.as_str())
            .unwrap_or("1h");

        match action {
            "fetch" => {
                let predicate = args
                    .get("predicate")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                self.fetch_logs(predicate, last)
            }
            "search" => {
                let keyword = args
                    .get("keyword")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if keyword.is_empty() {
                    return Ok(ToolOutput::error("search 操作需要提供 keyword 参数"));
                }
                self.search_logs(keyword, last)
            }
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: fetch, search",
                action
            ))),
        }
    }
}
