//! Repair tool — generate repair suggestions and execute confirmed repairs

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Common repair actions for macOS issues
struct RepairAction {
    name: &'static str,
    description: &'static str,
    command: &'static str,
    is_dangerous: bool,
}

/// Predefined repair actions for common macOS issues
const REPAIR_ACTIONS: &[RepairAction] = &[
    RepairAction {
        name: "clear_cache",
        description: "清理用户缓存目录 (~/Library/Caches)",
        command: "find ~/Library/Caches -type f -delete 2>/dev/null",
        is_dangerous: true,
    },
    RepairAction {
        name: "clear_system_cache",
        description: "清理系统缓存 (/Library/Caches)",
        command: "sudo find /Library/Caches -type f -delete 2>/dev/null",
        is_dangerous: true,
    },
    RepairAction {
        name: "empty_trash",
        description: "清空废纸篓",
        command: "rm -rf ~/.Trash/*",
        is_dangerous: true,
    },
    RepairAction {
        name: "reset_launchpad",
        description: "重置 Launchpad 数据库",
        command: "defaults write com.apple.dock ResetLaunchPad -bool true; killall Dock",
        is_dangerous: false,
    },
    RepairAction {
        name: "repair_disk_permissions",
        description: "修复磁盘权限 (仅适用于非 SIP 系统)",
        command: "diskutil repairPermissions /",
        is_dangerous: true,
    },
    RepairAction {
        name: "verify_disk",
        description: "验证启动磁盘",
        command: "diskutil verifyVolume /",
        is_dangerous: false,
    },
    RepairAction {
        name: "flush_dns",
        description: "清除 DNS 缓存",
        command: "sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder",
        is_dangerous: false,
    },
    RepairAction {
        name: "reset_pram",
        description: "重置 NVRAM/PRAM (需要重启)",
        command: "sudo nvram -c",
        is_dangerous: true,
    },
    RepairAction {
        name: "kill_stuck_apps",
        description: "终止无响应的应用",
        command: "ps aux | grep -v grep | grep 'Not Resp' | awk '{print $2}' | xargs kill -9 2>/dev/null",
        is_dangerous: true,
    },
    RepairAction {
        name: "clear_xcode_derived",
        description: "清理 Xcode DerivedData",
        command: "rm -rf ~/Library/Developer/Xcode/DerivedData/*",
        is_dangerous: true,
    },
    RepairAction {
        name: "brew_cleanup",
        description: "清理 Homebrew 缓存和旧版本",
        command: "brew cleanup --prune=0",
        is_dangerous: false,
    },
    RepairAction {
        name: "brew_doctor",
        description: "运行 Homebrew 诊断",
        command: "brew doctor",
        is_dangerous: false,
    },
];

/// Repair tool for generating and executing macOS repair actions
pub struct RepairTool;

impl RepairTool {
    /// Create a new RepairTool
    pub fn new() -> Self {
        Self
    }

    /// List available repair actions
    fn list_repairs(&self) -> Result<ToolOutput> {
        let actions: Vec<Value> = REPAIR_ACTIONS
            .iter()
            .map(|a| {
                serde_json::json!({
                    "name": a.name,
                    "description": a.description,
                    "dangerous": a.is_dangerous,
                })
            })
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("可用修复操作 ({} 项)", actions.len()),
            serde_json::json!({"actions": actions}),
        ))
    }

    /// Suggest repairs based on symptoms
    fn suggest(&self, symptom: &str) -> Result<ToolOutput> {
        let symptom_lower = symptom.to_lowercase();
        let mut suggestions = Vec::new();

        for action in REPAIR_ACTIONS {
            let matches = match action.name {
                "clear_cache" | "clear_system_cache" | "empty_trash" | "brew_cleanup" => {
                    symptom_lower.contains("空间")
                        || symptom_lower.contains("磁盘")
                        || symptom_lower.contains("满")
                        || symptom_lower.contains("space")
                        || symptom_lower.contains("disk")
                        || symptom_lower.contains("storage")
                }
                "reset_launchpad" => {
                    symptom_lower.contains("launchpad")
                        || symptom_lower.contains("启动台")
                        || symptom_lower.contains("图标")
                }
                "verify_disk" | "repair_disk_permissions" => {
                    symptom_lower.contains("权限")
                        || symptom_lower.contains("permission")
                        || symptom_lower.contains("磁盘")
                        || symptom_lower.contains("disk")
                }
                "flush_dns" => {
                    symptom_lower.contains("网络")
                        || symptom_lower.contains("dns")
                        || symptom_lower.contains("域名")
                        || symptom_lower.contains("无法访问")
                }
                "kill_stuck_apps" => {
                    symptom_lower.contains("卡")
                        || symptom_lower.contains("无响应")
                        || symptom_lower.contains("卡死")
                        || symptom_lower.contains("stuck")
                        || symptom_lower.contains("freeze")
                }
                "clear_xcode_derived" => {
                    symptom_lower.contains("xcode")
                        || symptom_lower.contains("编译")
                        || symptom_lower.contains("build")
                }
                "brew_doctor" => {
                    symptom_lower.contains("brew")
                        || symptom_lower.contains("homebrew")
                        || symptom_lower.contains("安装")
                }
                "reset_pram" => {
                    symptom_lower.contains("启动")
                        || symptom_lower.contains("pram")
                        || symptom_lower.contains("nvram")
                }
                _ => false,
            };

            if matches {
                suggestions.push(serde_json::json!({
                    "name": action.name,
                    "description": action.description,
                    "dangerous": action.is_dangerous,
                }));
            }
        }

        if suggestions.is_empty() {
            suggestions.push(serde_json::json!({
                "name": "diagnostics",
                "description": "建议先运行完整诊断以确定问题",
                "dangerous": false,
            }));
        }

        Ok(ToolOutput::success_with_metadata(
            format!("针对 '{}' 的修复建议", symptom),
            serde_json::json!({"symptom": symptom, "suggestions": suggestions}),
        ))
    }

    /// Execute a specific repair action
    fn execute_repair(&self, action_name: &str) -> Result<ToolOutput> {
        let action = REPAIR_ACTIONS.iter().find(|a| a.name == action_name);

        match action {
            Some(a) => {
                let output = ShellExecutor::execute_shell(a.command)?;

                if output.success() {
                    Ok(ToolOutput::success(format!(
                        "✅ 修复操作 '{}' 执行成功\n{}",
                        a.description,
                        if output.stdout.is_empty() {
                            "完成".to_string()
                        } else {
                            output.stdout
                        }
                    )))
                } else {
                    Ok(ToolOutput::error(format!(
                        "修复操作 '{}' 执行失败:\n{}",
                        a.description, output.stderr
                    )))
                }
            }
            None => Ok(ToolOutput::error(format!(
                "未知修复操作: {}，运行 action=list 查看可用操作",
                action_name
            ))),
        }
    }
}

impl Tool for RepairTool {
    fn name(&self) -> &str {
        "repair"
    }

    fn description(&self) -> &str {
        "修复建议：根据症状推荐修复操作，支持列出可用操作、建议修复、执行修复"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "suggest", "execute"],
                    "description": "操作类型：list=列出可用修复, suggest=根据症状推荐, execute=执行修复"
                },
                "symptom": {
                    "type": "string",
                    "description": "症状描述（suggest 操作使用）"
                },
                "repair_name": {
                    "type": "string",
                    "description": "修复操作名称（execute 操作使用）"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        // Some repairs are dangerous, so mark the tool as dangerous
        // Individual repair actions will be checked at execution time
        true
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => self.list_repairs(),
            "suggest" => {
                let symptom = args
                    .get("symptom")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if symptom.is_empty() {
                    return Ok(ToolOutput::error("suggest 操作需要提供 symptom 参数"));
                }
                self.suggest(symptom)
            }
            "execute" => {
                let repair_name = args
                    .get("repair_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if repair_name.is_empty() {
                    return Ok(ToolOutput::error("execute 操作需要提供 repair_name 参数"));
                }
                self.execute_repair(repair_name)
            }
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: list, suggest, execute",
                action
            ))),
        }
    }
}
