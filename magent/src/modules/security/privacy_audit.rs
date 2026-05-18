//! Privacy Audit tool — check app privacy permissions on macOS

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Privacy Audit tool for macOS — checks app privacy permissions
pub struct PrivacyAuditTool;

impl PrivacyAuditTool {
    pub fn new() -> Self {
        Self
    }

    /// List apps with specific privacy permission
    fn check_service(&self, service: &str) -> Result<ToolOutput> {
        // Use tccutil to query privacy database
        // Note: Full access requires sudo or Full Disk Access
        let output = ShellExecutor::execute_shell(&format!(
            "sqlite3 /Library/Application\\ Support/com.apple.TCC/TCC.db \"SELECT service, client, auth_value FROM access WHERE service='{}'\" 2>/dev/null || echo 'TCC_DB_ERROR'",
            service
        ))?;

        if !output.success() || output.stdout.contains("TCC_DB_ERROR") {
            // Fallback: use system_profiler
            let fallback =
                ShellExecutor::execute("system_profiler", &["SPApplicationsDataType", "-json"])?;

            if fallback.success() {
                return Ok(ToolOutput::success_with_metadata(
                    format!("服务 '{}' 权限查询需要 Full Disk Access，使用 system_profiler 获取应用信息", service),
                    serde_json::json!({
                        "service": service,
                        "status": "partial",
                        "note": "需要完全磁盘访问权限才能完整查询"
                    }),
                ));
            }

            return Ok(ToolOutput::success_with_metadata(
                format!("无法直接查询 '{}' 服务权限（需要管理员权限）", service),
                serde_json::json!({
                    "service": service,
                    "status": "restricted",
                    "hint": format!("运行 'magent security check_service {}' 需要 sudo 或 Full Disk Access", service)
                }),
            ));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let mut apps = Vec::new();

        for line in lines {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() >= 3 {
                apps.push(serde_json::json!({
                    "service": parts[0],
                    "app": parts[1],
                    "authorized": parts[2] == "1"
                }));
            }
        }

        Ok(ToolOutput::success_with_metadata(
            format!("服务 '{}' 授权应用 ({} 个)", service, apps.len()),
            serde_json::json!({
                "service": service,
                "apps": apps,
                "count": apps.len()
            }),
        ))
    }

    /// List all privacy services
    fn list_services(&self) -> Result<ToolOutput> {
        let services = vec![
            ("LocationServices", "位置服务"),
            ("Contacts", "通讯录"),
            ("Calendar", "日历"),
            ("Reminders", "提醒事项"),
            ("Photos", "照片"),
            ("Camera", "相机"),
            ("Microphone", "麦克风"),
            ("ScreenCapture", "屏幕录制"),
            ("Accessibility", "辅助功能"),
            ("AppleEvents", "自动化 (Apple Events)"),
        ];

        let mut result = String::from("🔐 macOS 隐私服务:\n\n");
        let mut metadata = Vec::new();

        for (id, name) in &services {
            result.push_str(&format!("• {} ({})\n", name, id));
            metadata.push(serde_json::json!({
                "id": id,
                "name": name
            }));
        }

        result.push_str("\n💡 使用 'magent security check_service <service_id>' 查看详细授权");

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"services": metadata}),
        ))
    }

    /// Check app privacy permissions using system_profiler
    fn list_app_permissions(&self) -> Result<ToolOutput> {
        let output =
            ShellExecutor::execute("system_profiler", &["SPApplicationsDataType", "-json"])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "无法获取应用信息: {}",
                output.stderr
            )));
        }

        // Parse JSON output
        let parsed: serde_json::Value = serde_json::from_str(&output.stdout)
            .map_err(|e| anyhow::anyhow!("JSON解析失败: {}", e))?;

        let apps = parsed
            .get("SPApplicationsDataType")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|app| {
                        let name = app.get("name")?.as_str()?.to_string();
                        let mut perms = Vec::new();

                        // Check common privacy permissions
                        if app
                            .get("location")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false)
                        {
                            perms.push("位置服务");
                        }
                        if app
                            .get("contacts")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false)
                        {
                            perms.push("通讯录");
                        }
                        if app
                            .get("calendar")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false)
                        {
                            perms.push("日历");
                        }
                        if app.get("photos").and_then(|v| v.as_bool()).unwrap_or(false) {
                            perms.push("照片");
                        }
                        if app.get("camera").and_then(|v| v.as_bool()).unwrap_or(false) {
                            perms.push("相机");
                        }
                        if app
                            .get("microphone")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false)
                        {
                            perms.push("麦克风");
                        }

                        Some(serde_json::json!({
                            "name": name,
                            "permissions": perms
                        }))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let result = format!(
            "📱 应用隐私权限 ({} 个应用)\n\n显示前 20 个请求隐私权限的应用:\n\n{}",
            apps.len(),
            apps.iter()
                .filter(|a| a["permissions"]
                    .as_array()
                    .map(|v| !v.is_empty())
                    .unwrap_or(false))
                .take(20)
                .map(|a| format!(
                    "• {}: {}",
                    a["name"],
                    a["permissions"]
                        .as_array()
                        .map(|v| v
                            .iter()
                            .map(|p| p.as_str().unwrap_or(""))
                            .collect::<Vec<_>>()
                            .join(", "))
                        .unwrap_or_default()
                ))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({"apps": apps}),
        ))
    }
}

impl Tool for PrivacyAuditTool {
    fn name(&self) -> &str {
        "privacy_audit"
    }

    fn description(&self) -> &str {
        "隐私审计：检查 macOS 应用隐私权限，查看位置、相机、麦克风等授权状态"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list_services", "check_service", "list_apps"],
                    "description": "操作：list_services=列出所有隐私服务, check_service=检查服务授权, list_apps=列出应用权限"
                },
                "service": {
                    "type": "string",
                    "description": "服务标识符（如 LocationServices, Camera, Microphone）"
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
            .unwrap_or("list_services");

        match action {
            "list_services" => self.list_services(),
            "check_service" => {
                let service = args.get("service").and_then(|v| v.as_str()).unwrap_or("");
                if service.is_empty() {
                    return Ok(ToolOutput::error("需要提供 service 参数"));
                }
                self.check_service(service)
            }
            "list_apps" => self.list_app_permissions(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: list_services, check_service, list_apps",
                action
            ))),
        }
    }
}
