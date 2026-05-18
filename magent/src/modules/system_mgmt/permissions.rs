//! Permissions detection tool — check and request macOS permissions

use anyhow::Result;
use serde_json::Value;

use crate::tools::applescript::AppleScriptExecutor;
use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// macOS permission types that magent may need
#[derive(Debug, Clone)]
pub enum PermissionType {
    /// Accessibility permission
    Accessibility,
    /// Full Disk Access
    FullDiskAccess,
    /// Automation permission
    Automation,
    /// Screen Recording
    ScreenRecording,
    /// Developer Tools
    DeveloperTools,
}

impl PermissionType {
    /// Get the display name of the permission type
    fn display_name(&self) -> &str {
        match self {
            PermissionType::Accessibility => "辅助功能 (Accessibility)",
            PermissionType::FullDiskAccess => "完全磁盘访问 (Full Disk Access)",
            PermissionType::Automation => "自动化 (Automation)",
            PermissionType::ScreenRecording => "屏幕录制 (Screen Recording)",
            PermissionType::DeveloperTools => "开发者工具 (Developer Tools)",
        }
    }

    /// Parse from string
    fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "accessibility" | "辅助功能" => Some(PermissionType::Accessibility),
            "fulldiskaccess" | "full_disk_access" | "完全磁盘访问" => {
                Some(PermissionType::FullDiskAccess)
            }
            "automation" | "自动化" => Some(PermissionType::Automation),
            "screenrecording" | "screen_recording" | "屏幕录制" => {
                Some(PermissionType::ScreenRecording)
            }
            "developertools" | "developer_tools" | "开发者工具" => {
                Some(PermissionType::DeveloperTools)
            }
            _ => None,
        }
    }
}

/// Permission status
#[derive(Debug, Clone)]
pub enum PermissionStatus {
    Granted,
    Denied,
    NotDetermined,
    Unknown,
}

/// Permissions detection tool for macOS
pub struct PermissionsTool;

impl PermissionsTool {
    /// Create a new PermissionsTool
    pub fn new() -> Self {
        Self
    }

    /// Check the status of a macOS permission
    fn check_permission(&self, perm: &PermissionType) -> Result<ToolOutput> {
        match perm {
            PermissionType::Accessibility => {
                // Check accessibility using tccutil or AppleScript
                let script = "tell application \"System Events\" to get name of every process";
                let output = AppleScriptExecutor::execute(script)?;
                if output.success() {
                    Ok(ToolOutput::success_with_metadata(
                        format!("✅ {} 权限: 已授权", perm.display_name()),
                        serde_json::json!({
                            "permission": perm.display_name(),
                            "status": "granted"
                        }),
                    ))
                } else {
                    Ok(ToolOutput::success_with_metadata(
                        format!("❌ {} 权限: 未授权或未知", perm.display_name()),
                        serde_json::json!({
                            "permission": perm.display_name(),
                            "status": "denied",
                            "hint": "在 系统偏好设置 > 隐私与安全性 > 辅助功能 中授权"
                        }),
                    ))
                }
            }
            PermissionType::FullDiskAccess => {
                // Check Full Disk Access by trying to read a protected directory
                let check = ShellExecutor::execute(
                    "ls",
                    &["/Library/Application Support/com.apple.TCC"],
                )?;
                let status = if check.success() {
                    "granted"
                } else {
                    "denied"
                };
                let status_label = if status == "granted" {
                    "✅ 已授权"
                } else {
                    "❌ 未授权"
                };
                Ok(ToolOutput::success_with_metadata(
                    format!("{} 权限: {}", perm.display_name(), status_label),
                    serde_json::json!({
                        "permission": perm.display_name(),
                        "status": status,
                        "hint": if status != "granted" {
                            "在 系统偏好设置 > 隐私与安全性 > 完全磁盘访问权限 中授权"
                        } else {
                            ""
                        }
                    }),
                ))
            }
            PermissionType::Automation => {
                let script = "tell application \"Finder\" to get name of every window";
                let output = AppleScriptExecutor::execute(script)?;
                let status = if output.success() { "granted" } else { "denied" };
                let status_label = if status == "granted" {
                    "✅ 已授权"
                } else {
                    "❌ 未授权"
                };
                Ok(ToolOutput::success_with_metadata(
                    format!("{} 权限: {}", perm.display_name(), status_label),
                    serde_json::json!({
                        "permission": perm.display_name(),
                        "status": status,
                    }),
                ))
            }
            PermissionType::ScreenRecording => {
                // Screen Recording status is harder to check programmatically
                Ok(ToolOutput::success_with_metadata(
                    format!("{} 权限: 无法自动检测", perm.display_name()),
                    serde_json::json!({
                        "permission": perm.display_name(),
                        "status": "unknown",
                        "hint": "在 系统偏好设置 > 隐私与安全性 > 屏幕录制 中手动检查"
                    }),
                ))
            }
            PermissionType::DeveloperTools => {
                Ok(ToolOutput::success_with_metadata(
                    format!("{} 权限: 无法自动检测", perm.display_name()),
                    serde_json::json!({
                        "permission": perm.display_name(),
                        "status": "unknown",
                        "hint": "在 系统偏好设置 > 隐私与安全性 > 开发者工具 中手动检查"
                    }),
                ))
            }
        }
    }

    /// Guide the user to request a permission (opens System Preferences)
    fn request_permission(&self, perm: &PermissionType) -> Result<ToolOutput> {
        let pane = match perm {
            PermissionType::Accessibility => "Accessibility",
            PermissionType::FullDiskAccess => "FullDiskAccess",
            PermissionType::Automation => "Accessibility", // Same pane
            PermissionType::ScreenRecording => "ScreenCapture",
            PermissionType::DeveloperTools => "DeveloperTools",
        };

        // Open System Preferences to the relevant pane
        let script = format!(
            "tell application \"System Preferences\"\n  activate\n  reveal anchor \"{}\" of pane id \"com.apple.preference.security\"\nend tell",
            pane
        );
        let output = AppleScriptExecutor::execute(&script)?;

        if output.success() {
            Ok(ToolOutput::success(format!(
                "✅ 已打开系统偏好设置 → 隐私与安全性 → {}，请在列表中授权 magent",
                perm.display_name()
            )))
        } else {
            // Fallback: just open System Preferences
            let fallback = ShellExecutor::execute("open", &["x-apple.systempreferences:com.apple.preference.security"])?;
            if fallback.success() {
                Ok(ToolOutput::success(format!(
                    "已打开系统偏好设置 → 隐私与安全性，请手动找到 {} 并授权 magent",
                    perm.display_name()
                )))
            } else {
                Ok(ToolOutput::error(format!(
                    "无法打开系统偏好设置: {}",
                    output.stderr
                )))
            }
        }
    }

    /// Check all relevant permissions
    fn check_all(&self) -> Result<ToolOutput> {
        let permissions = vec![
            PermissionType::Accessibility,
            PermissionType::FullDiskAccess,
            PermissionType::Automation,
        ];

        let mut results = Vec::new();
        for perm in &permissions {
            let check = self.check_permission(perm)?;
            if let Some(meta) = &check.metadata {
                results.push(meta.clone());
            }
        }

        Ok(ToolOutput::success_with_metadata(
            format!("检查了 {} 项权限", results.len()),
            serde_json::json!({"permissions": results}),
        ))
    }
}

impl Tool for PermissionsTool {
    fn name(&self) -> &str {
        "permissions"
    }

    fn description(&self) -> &str {
        "权限检测：检查/请求 macOS 权限（辅助功能、完全磁盘访问、自动化等）"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["check", "request", "check_all"],
                    "description": "操作类型：check=检查单个权限, request=请求权限(打开系统偏好设置), check_all=检查所有权限"
                },
                "permission": {
                    "type": "string",
                    "enum": ["accessibility", "full_disk_access", "automation", "screen_recording", "developer_tools"],
                    "description": "权限类型"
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
            .unwrap_or("check_all");

        match action {
            "check" => {
                let perm_str = args
                    .get("permission")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let perm = PermissionType::from_str(perm_str);
                match perm {
                    Some(p) => self.check_permission(&p),
                    None => Ok(ToolOutput::error(format!(
                        "未知权限类型: {}，支持: accessibility, full_disk_access, automation, screen_recording, developer_tools",
                        perm_str
                    ))),
                }
            }
            "request" => {
                let perm_str = args
                    .get("permission")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let perm = PermissionType::from_str(perm_str);
                match perm {
                    Some(p) => self.request_permission(&p),
                    None => Ok(ToolOutput::error(format!(
                        "未知权限类型: {}，支持: accessibility, full_disk_access, automation, screen_recording, developer_tools",
                        perm_str
                    ))),
                }
            }
            "check_all" => self.check_all(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: check, request, check_all",
                action
            ))),
        }
    }
}
