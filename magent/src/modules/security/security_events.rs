//! Security Events tool — view recent security-related events on macOS

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Security Events tool — view login history, sudo events, and security logs
pub struct SecurityEventsTool;

impl SecurityEventsTool {
    pub fn new() -> Self {
        Self
    }

    /// View recent login events
    fn view_logins(&self, limit: usize) -> Result<ToolOutput> {
        // Use last command to get login history
        let output = ShellExecutor::execute("last", &["-n", &(limit.to_string())])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "无法获取登录历史: {}",
                output.stderr
            )));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let mut events = Vec::new();

        for line in lines.iter().take(limit) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                let username = parts[0].to_string();
                let tty = parts[1].to_string();
                let ip_or_display = if parts.len() >= 3 {
                    parts[2].to_string()
                } else {
                    String::new()
                };
                let time = if parts.len() >= 4 {
                    parts[3..].join(" ")
                } else {
                    String::new()
                };

                // Determine event type
                let event_type = if parts[0] == "reboot" {
                    "系统启动"
                } else if parts[0] == "shutdown" {
                    "系统关机"
                } else {
                    "用户登录"
                };

                events.push(serde_json::json!({
                    "type": event_type,
                    "username": username,
                    "tty": tty,
                    "source": ip_or_display,
                    "time": time
                }));
            }
        }

        let result = format!(
            "📋 最近登录事件 ({} 条):\n\n{}",
            events.len(),
            events
                .iter()
                .take(20)
                .map(|e| format!(
                    "• [{}] {} - {} ({}) {}",
                    e["type"], e["username"], e["tty"], e["source"], e["time"]
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"events": events, "count": events.len()}),
        ))
    }

    /// View recent sudo events
    fn view_sudo_events(&self, limit: usize) -> Result<ToolOutput> {
        // Check system log for sudo events
        let output = ShellExecutor::execute_shell(&format!(
            "log show --predicate 'process == \"sudo\"' --last 24h --style compact 2>/dev/null | tail -{}",
            limit
        ))?;

        if !output.success() || output.stdout.is_empty() {
            return Ok(ToolOutput::success_with_metadata(
                "最近 24 小时内没有发现 sudo 事件",
                serde_json::json!({"events": [], "count": 0, "time_range": "24h"}),
            ));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let mut events = Vec::new();

        for line in lines.iter().take(limit) {
            if !line.trim().is_empty() {
                events.push(line.trim().to_string());
            }
        }

        let result = format!(
            "🔐 最近 sudo 事件 ({} 条, 最近 24 小时):\n\n{}\n\n⚠️ 如果发现不明 sudo 命令，请检查系统安全",
            events.len(),
            events.iter()
                .take(10)
                .map(|e| format!("• {}", e))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"events": events, "count": events.len(), "time_range": "24h"}),
        ))
    }

    /// View failed login attempts
    fn view_failed_logins(&self, limit: usize) -> Result<ToolOutput> {
        // Use lastb for failed logins (requires root)
        let output = ShellExecutor::execute("lastb", &["-n", &(limit.to_string())])?;

        if !output.success() {
            // Fallback: check auth.log via log command
            let fallback = ShellExecutor::execute_shell(&format!(
                "log show --predicate 'messageType == 16' --last 24h --style compact 2>/dev/null | grep -i 'failed\\|invalid\\|authentication failure' | tail -{}",
                limit
            ))?;

            if !fallback.success() || fallback.stdout.is_empty() {
                return Ok(ToolOutput::success_with_metadata(
                    "未发现失败登录尝试（或无法访问日志）",
                    serde_json::json!({"events": [], "count": 0, "note": "需要管理员权限查看完整失败登录记录"}),
                ));
            }

            let lines: Vec<&str> = fallback.stdout.lines().collect();
            let result = format!(
                "⚠️ 最近的认证失败事件 ({} 条, 最近 24 小时):\n\n{}",
                lines.len(),
                lines
                    .iter()
                    .take(10)
                    .map(|l| format!("• {}", l.trim()))
                    .collect::<Vec<_>>()
                    .join("\n")
            );

            return Ok(ToolOutput::success_with_metadata(
                result,
                serde_json::json!({"events": lines, "count": lines.len(), "time_range": "24h"}),
            ));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let mut events = Vec::new();

        for line in lines.iter().take(limit) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                events.push(serde_json::json!({
                    "username": parts[0],
                    "tty": parts[1],
                    "source": if parts.len() >= 3 { parts[2] } else { "" },
                    "time": if parts.len() >= 4 { parts[3..].join(" ") } else { String::new() }
                }));
            }
        }

        let result = format!(
            "⚠️ 失败登录尝试 ({} 条):\n\n{}",
            events.len(),
            events
                .iter()
                .take(20)
                .map(|e| format!(
                    "• 用户 {} 从 {} 在 {} 尝试登录",
                    e["username"], e["source"], e["time"]
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"events": events, "count": events.len()}),
        ))
    }

    /// View recent security events summary
    fn view_summary(&self) -> Result<ToolOutput> {
        // Get system security info
        let mut summary = Vec::new();

        // Check for recently modified system files
        let suid_check = ShellExecutor::execute_shell(
            "find /usr/bin /bin /usr/sbin /sbin -perm -4000 -type f 2>/dev/null | wc -l",
        )?;
        if suid_check.success() {
            let suid_count = suid_check.stdout.trim().parse::<usize>().unwrap_or(0);
            summary.push(serde_json::json!({
                "category": "SUID文件",
                "count": suid_count,
                "status": if suid_count > 50 { "warning" } else { "normal" },
                "note": "SUID 文件数量"
            }));
        }

        // Check gatekeeper status
        let gatekeeper =
            ShellExecutor::execute_shell("spctl --status 2>/dev/null || echo 'unknown'")?;
        let gatekeeper_enabled = gatekeeper.stdout.contains("enabled");
        summary.push(serde_json::json!({
            "category": "Gatekeeper",
            "status": if gatekeeper_enabled { "enabled" } else { "disabled" },
            "note": "应用签名验证"
        }));

        // Check sip status
        let sip = ShellExecutor::execute_shell("csrutil status 2>/dev/null || echo 'unknown'")?;
        let sip_enabled = sip.stdout.contains("enabled");
        summary.push(serde_json::json!({
            "category": "系统完整性保护 (SIP)",
            "status": if sip_enabled { "enabled" } else { "disabled" },
            "note": "核心系统保护"
        }));

        let result = format!(
            "🔒 macOS 安全状态摘要:\n\n{}",
            summary
                .iter()
                .map(|s| {
                    let status = s["status"].as_str().unwrap_or("");
                    let emoji = match status {
                        "enabled" | "normal" => "✅",
                        "disabled" | "warning" => "⚠️",
                        _ => "❓",
                    };
                    format!("{} {}: {}", emoji, s["category"], s["note"])
                })
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"summary": summary}),
        ))
    }
}

impl Tool for SecurityEventsTool {
    fn name(&self) -> &str {
        "security_events"
    }

    fn description(&self) -> &str {
        "安全事件：查看最近登录历史、sudo 事件、失败登录尝试、系统安全状态摘要"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["logins", "sudo_events", "failed_logins", "summary"],
                    "description": "操作：logins=最近登录, sudo_events=sudo命令, failed_logins=失败尝试, summary=安全状态摘要"
                },
                "limit": {
                    "type": "integer",
                    "description": "返回事件数量（默认 20）",
                    "default": 20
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
            .unwrap_or("summary");

        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;

        match action {
            "logins" => self.view_logins(limit),
            "sudo_events" => self.view_sudo_events(limit),
            "failed_logins" => self.view_failed_logins(limit),
            "summary" => self.view_summary(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: logins, sudo_events, failed_logins, summary",
                action
            ))),
        }
    }
}
