//! App Manager tool — list, search, install, and uninstall macOS applications

use anyhow::Result;
use serde_json::Value;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// App Manager tool for macOS application management
pub struct AppManagerTool {
    #[allow(dead_code)]
    homebrew_available: bool,
}

impl AppManagerTool {
    /// Create a new AppManagerTool
    pub fn new() -> Self {
        let homebrew_available = std::process::Command::new("which")
            .arg("brew")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        Self { homebrew_available }
    }

    /// List installed applications using mdfind and system_profiler
    fn list_apps(&self, args: &Value) -> Result<ToolOutput> {
        let limit = args
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(50) as usize;

        // Use mdfind with a single query string (mdfind expects one query argument)
        let mdfind_query = "kMDItemKind == 'Application' || kMDItemContentType == 'com.apple.application-bundle'";
        let output = ShellExecutor::execute("mdfind", &[mdfind_query])?;

        if !output.success() {
            // Fallback: list /Applications directory
            let fallback = ShellExecutor::execute("ls", &["-1", "/Applications/"])?;
            if !fallback.success() {
                return Ok(ToolOutput::error(format!(
                    "Failed to list applications: {}",
                    fallback.stderr
                )));
            }
            let apps: Vec<&str> = fallback.stdout.lines().take(limit).collect();
            let apps_json: Vec<Value> = apps
                .iter()
                .filter(|a| a.ends_with(".app"))
                .map(|a| serde_json::json!({"name": a.trim_end_matches(".app"), "path": format!("/Applications/{}", a)}))
                .collect();
            return Ok(ToolOutput::success_with_metadata(
                format!("找到 {} 个应用", apps_json.len()),
                serde_json::json!({"apps": apps_json}),
            ));
        }

        let apps: Vec<&str> = output.stdout.lines().take(limit).collect();
        let apps_json: Vec<Value> = apps
            .iter()
            .map(|path| {
                let name = path
                    .rsplit('/')
                    .next()
                    .unwrap_or(path)
                    .trim_end_matches(".app");
                serde_json::json!({"name": name, "path": path})
            })
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("找到 {} 个应用", apps_json.len()),
            serde_json::json!({"apps": apps_json}),
        ))
    }

    /// Search for an application by name
    fn search_app(&self, query: &str) -> Result<ToolOutput> {
        let mdfind_query = format!(
            "kMDItemFSName == '*.app' && kMDItemFSName == '*{}*'",
            query
        );
        let output = ShellExecutor::execute("mdfind", &[&mdfind_query])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "搜索失败: {}",
                output.stderr
            )));
        }

        let apps: Vec<Value> = output
            .stdout
            .lines()
            .filter(|l| !l.is_empty())
            .map(|path| {
                let name = path
                    .rsplit('/')
                    .next()
                    .unwrap_or(path)
                    .trim_end_matches(".app");
                serde_json::json!({"name": name, "path": path})
            })
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("搜索 '{}' 找到 {} 个结果", query, apps.len()),
            serde_json::json!({"query": query, "apps": apps}),
        ))
    }

    /// Install an application using Homebrew
    fn install_app(&self, name: &str) -> Result<ToolOutput> {
        // Try brew install first
        let output = ShellExecutor::execute("brew", &["install", name])?;

        if output.success() {
            Ok(ToolOutput::success(format!(
                "✅ 应用 '{}' 安装成功\n{}",
                name, output.stdout
            )))
        } else {
            // Try brew install --cask
            let cask_output = ShellExecutor::execute("brew", &["install", "--cask", name])?;
            if cask_output.success() {
                Ok(ToolOutput::success(format!(
                    "✅ 应用 '{}' (cask) 安装成功\n{}",
                    name, cask_output.stdout
                )))
            } else {
                Ok(ToolOutput::error(format!(
                    "安装 '{}' 失败:\nbrew: {}\ncask: {}",
                    name, output.stderr, cask_output.stderr
                )))
            }
        }
    }

    /// Uninstall an application using Homebrew
    fn uninstall_app(&self, name: &str) -> Result<ToolOutput> {
        // Try brew uninstall
        let output = ShellExecutor::execute("brew", &["uninstall", name])?;

        if output.success() {
            Ok(ToolOutput::success(format!(
                "✅ 应用 '{}' 已卸载",
                name
            )))
        } else {
            // Try brew uninstall --cask
            let cask_output = ShellExecutor::execute("brew", &["uninstall", "--cask", name])?;
            if cask_output.success() {
                Ok(ToolOutput::success(format!(
                    "✅ 应用 '{}' (cask) 已卸载",
                    name
                )))
            } else {
                // Try removing from /Applications (specific app path, not system root)
                let app_path = format!("/Applications/{}.app", name);
                // Guard: refuse to delete the /Applications directory itself
                if app_path == "/Applications" {
                    return Ok(ToolOutput::error("拒绝删除 /Applications 目录本身"));
                }
                let rm_output =
                    ShellExecutor::execute("/bin/rm", &["-rf", &app_path])?;
                if rm_output.success() {
                    Ok(ToolOutput::success(format!(
                        "✅ 应用 '{}' 已从 /Applications 删除",
                        name
                    )))
                } else {
                    Ok(ToolOutput::error(format!(
                        "卸载 '{}' 失败:\nbrew: {}\ncask: {}\nrm: {}",
                        name, output.stderr, cask_output.stderr, rm_output.stderr
                    )))
                }
            }
        }
    }
}

impl Tool for AppManagerTool {
    fn name(&self) -> &str {
        "app_manager"
    }

    fn description(&self) -> &str {
        "管理 macOS 应用：列出已安装应用、搜索应用、通过 Homebrew 安装/卸载应用"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "search", "install", "uninstall"],
                    "description": "操作类型：list=列出应用, search=搜索应用, install=安装应用, uninstall=卸载应用"
                },
                "query": {
                    "type": "string",
                    "description": "搜索/安装/卸载的应用名称"
                },
                "limit": {
                    "type": "integer",
                    "description": "列出应用的数量限制",
                    "default": 50
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        // Uninstall is dangerous
        true
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list");

        match action {
            "list" => self.list_apps(args),
            "search" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if query.is_empty() {
                    return Ok(ToolOutput::error("search 操作需要提供 query 参数"));
                }
                self.search_app(query)
            }
            "install" => {
                let name = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.is_empty() {
                    return Ok(ToolOutput::error("install 操作需要提供 query 参数（应用名称）"));
                }
                self.install_app(name)
            }
            "uninstall" => {
                let name = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if name.is_empty() {
                    return Ok(ToolOutput::error("uninstall 操作需要提供 query 参数（应用名称）"));
                }
                self.uninstall_app(name)
            }
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: list, search, install, uninstall",
                action
            ))),
        }
    }
}
