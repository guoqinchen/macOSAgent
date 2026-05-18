//! Homebrew management tool — search, install, update, cleanup brew packages

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// Homebrew management tool
pub struct BrewTool;

impl BrewTool {
    pub fn new() -> Self {
        Self
    }

    /// Check if Homebrew is installed
    fn check_brew(&self) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute("which", &["brew"])?;

        if output.success() && !output.stdout.trim().is_empty() {
            // Get brew version
            let version_output = crate::tools::ShellExecutor::execute("brew", &["--version"])?;
            let version = version_output
                .stdout
                .lines()
                .next()
                .unwrap_or("Unknown")
                .trim();

            Ok(ToolOutput::success_with_metadata(
                format!("✅ Homebrew 已安装: {}", version),
                json!({ "installed": true, "version": version }),
            ))
        } else {
            Ok(ToolOutput::success_with_metadata(
                "❌ Homebrew 未安装\n\n安装命令: /bin/bash -c \"$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)\"",
                json!({ "installed": false }),
            ))
        }
    }

    /// List installed packages
    fn list_installed(&self, formula_only: bool) -> Result<ToolOutput> {
        let args = if formula_only {
            vec!["list", "--formula"]
        } else {
            vec!["list", "--formula", "--cask"]
        };

        let output = crate::tools::ShellExecutor::execute("brew", &args)?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "brew list failed: {}",
                output.stderr
            )));
        }

        let packages: Vec<String> = output
            .stdout
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let count = packages.len();
        let list = packages.join("\n");

        Ok(ToolOutput::success_with_metadata(
            format!("已安装 {} 个包:\n\n{}", count, list),
            json!({ "count": count, "packages": packages }),
        ))
    }

    /// Search for packages
    fn search(&self, query: &str) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &["search", query],
            std::time::Duration::from_secs(60),
        )?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "brew search failed: {}",
                output.stderr
            )));
        }

        let results: Vec<String> = output
            .stdout
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        if results.is_empty() {
            return Ok(ToolOutput::success(&format!("未找到匹配 '{}' 的包", query)));
        }

        Ok(ToolOutput::success_with_metadata(
            format!(
                "找到 {} 个匹配 '{}' 的包:\n\n{}",
                results.len(),
                query,
                results.join("\n")
            ),
            json!({ "count": results.len(), "results": results }),
        ))
    }

    /// Install a package
    fn install(&self, name: &str, options: &[&str]) -> Result<ToolOutput> {
        let mut args = vec!["install", name];
        args.extend(options);

        let output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &args,
            std::time::Duration::from_secs(300), // 5 min timeout for installs
        )?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ '{}' 安装成功", name)))
        } else {
            Ok(ToolOutput::error(format!(
                "❌ '{}' 安装失败: {}",
                name, output.stderr
            )))
        }
    }

    /// Update Homebrew and packages
    fn update(&self) -> Result<ToolOutput> {
        // First update brew itself
        let update_output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &["update"],
            std::time::Duration::from_secs(120),
        )?;

        if !update_output.success() {
            return Ok(ToolOutput::error(format!(
                "❌ Homebrew 更新失败: {}",
                update_output.stderr
            )));
        }

        // Then upgrade packages
        let upgrade_output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &["upgrade"],
            std::time::Duration::from_secs(300),
        )?;

        let mut result = String::from("✅ Homebrew 已更新\n");

        if upgrade_output.stdout.contains("Already up-to-date") {
            result.push_str("所有包已是最新的");
        } else {
            result.push_str("已升级:\n");
            result.push_str(&upgrade_output.stdout);
        }

        Ok(ToolOutput::success(result))
    }

    /// Clean up old versions and caches
    fn cleanup(&self) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &["cleanup", "--prune=all"],
            std::time::Duration::from_secs(180),
        )?;

        if output.stdout.contains("Nothing to clean") {
            return Ok(ToolOutput::success("✅ 清理完成，无需清理的内容"));
        }

        let cleaned = output.stdout.trim();
        Ok(ToolOutput::success(format!("✅ 清理完成:\n{}", cleaned)))
    }

    /// Get outdated packages
    fn outdated(&self) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute("brew", &["outdated"])?;

        if output.stdout.trim().is_empty() {
            return Ok(ToolOutput::success("✅ 所有包都已是最新的"));
        }

        Ok(ToolOutput::success_with_metadata(
            format!("可更新的包:\n\n{}", output.stdout),
            json!({ "outdated": output.stdout.lines().map(|s| s.to_string()).collect::<Vec<_>>() }),
        ))
    }
}

impl Tool for BrewTool {
    fn name(&self) -> &str {
        "brew"
    }

    fn description(&self) -> &str {
        "Homebrew管理：搜索、安装、更新、清理 Homebrew 包和 cask"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["check", "list", "search", "install", "update", "cleanup", "outdated"],
                    "description": "操作类型"
                },
                "name": {
                    "type": "string",
                    "description": "包名称 (用于 search, install)"
                },
                "options": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "额外选项 (用于 install, 如 ['--cask'])",
                    "default": []
                },
                "formula_only": {
                    "type": "boolean",
                    "description": "仅列出 formula (用于 list)",
                    "default": false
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
            .unwrap_or("check");

        match action {
            "check" => self.check_brew(),
            "list" => {
                let formula_only = args
                    .get("formula_only")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.list_installed(formula_only)
            }
            "search" => {
                let query = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
                self.search(query)
            }
            "install" => {
                let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let options: Vec<&str> = args
                    .get("options")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|s| s.as_str()).collect())
                    .unwrap_or_default();
                self.install(name, &options)
            }
            "update" => self.update(),
            "cleanup" => self.cleanup(),
            "outdated" => self.outdated(),
            _ => Ok(ToolOutput::error("无效操作")),
        }
    }
}
