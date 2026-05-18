//! CLI tools installation tool — install popular CLI utilities

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// CLI tools installation tool
pub struct CliToolsTool;

impl CliToolsTool {
    pub fn new() -> Self {
        Self
    }

    /// List popular CLI tools with their descriptions
    fn list_tools(&self) -> Result<ToolOutput> {
        let tools = json!([
            { "name": "jq", "description": "JSON 处理器", "category": "数据处理", "brew": "jq" },
            { "name": "fd", "description": "快速文件查找 (find 替代)", "category": "文件", "brew": "fd" },
            { "name": "ripgrep", "description": "快速代码搜索 (grep 替代)", "category": "搜索", "brew": "ripgrep" },
            { "name": "fzf", "description": "模糊搜索工具", "category": "搜索", "brew": "fzf" },
            { "name": "exa", "description": "现代 ls 替代", "category": "文件", "brew": "exa" },
            { "name": "bat", "description": "带语法的 cat 替代", "category": "文件", "brew": "bat" },
            { "name": "htop", "description": "交互式进程查看", "category": "系统监控", "brew": "htop" },
            { "name": "tree", "description": "目录树形显示", "category": "文件", "brew": "tree" },
            { "name": "httpie", "description": "HTTP 客户端 (curl 替代)", "category": "网络", "brew": "httpie" },
            { "name": "tldr", "description": "简化的 man 页面", "category": "文档", "brew": "tldr" },
            { "name": "shellcheck", "description": "Shell 脚本检查", "category": "开发", "brew": "shellcheck" },
            { "name": "starship", "description": "跨平台 prompt", "category": "Shell", "brew": "starship" },
            { "name": "zsh-autosuggestions", "description": "zsh 自动补全", "category": "Shell", "brew": "zsh-autosuggestions" },
            { "name": "fpp", "description": "PathPicker - 命令行文件选择器", "category": "工具", "brew": "facebook/pathpicker" },
            { "name": "gh", "description": "GitHub CLI", "category": "开发", "brew": "gh" }
        ]);

        let mut result = String::from("🛠️ 常用 CLI 工具推荐:\n\n");
        result.push_str("分类整理:\n\n");

        // Group by category
        let mut categories: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for tool in tools.as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            let desc = tool["description"].as_str().unwrap();
            let category = tool["category"].as_str().unwrap();
            let brew = tool["brew"].as_str().unwrap();

            categories
                .entry(category.to_string())
                .or_default()
                .push(format!(
                    "  • {} - {}\n    安装: brew install {}",
                    name, desc, brew
                ));
        }

        let mut categories_vec: Vec<_> = categories.iter().collect();
        categories_vec.sort_by(|a, b| a.0.cmp(&b.0));

        for (category, items) in categories_vec {
            result.push_str(&format!("【{}】\n", category));
            for item in items {
                result.push_str(item);
                result.push('\n');
            }
            result.push('\n');
        }

        result.push_str("\n💡 使用 `magent cli_tools install <name>` 安装单个工具");

        Ok(ToolOutput::success_with_metadata(result, tools))
    }

    /// Check if a tool is installed
    fn check_tool(&self, name: &str) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute("which", &[name])?;

        if output.success() && !output.stdout.trim().is_empty() {
            // Get version
            let version_output = crate::tools::ShellExecutor::execute(name, &["--version"])?;
            let version = version_output.stdout.lines().next().unwrap_or("Unknown");

            Ok(ToolOutput::success_with_metadata(
                format!("✅ {} 已安装: {}", name, version),
                json!({ "installed": true, "name": name, "version": version }),
            ))
        } else {
            Ok(ToolOutput::success_with_metadata(
                format!("❌ {} 未安装", name),
                json!({ "installed": false, "name": name }),
            ))
        }
    }

    /// Install a CLI tool
    fn install_tool(&self, name: &str) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute_with_timeout(
            "brew",
            &["install", name],
            std::time::Duration::from_secs(180),
        )?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ {} 安装成功", name)))
        } else {
            Ok(ToolOutput::error(format!(
                "❌ {} 安装失败: {}",
                name, output.stderr
            )))
        }
    }

    /// Install multiple recommended CLI tools
    fn install_recommended(&self) -> Result<ToolOutput> {
        let recommended = vec![
            "jq",
            "fd",
            "ripgrep",
            "fzf",
            "bat",
            "exa",
            "tree",
            "tldr",
            "shellcheck",
            "gh",
        ];

        let mut result = String::from("📦 安装推荐 CLI 工具...\n\n");
        let mut success_count = 0;
        let mut fail_count = 0;

        for tool in &recommended {
            let output = crate::tools::ShellExecutor::execute_with_timeout(
                "brew",
                &["install", tool],
                std::time::Duration::from_secs(180),
            )?;

            if output.success() {
                result.push_str(&format!("✅ {} 安装成功\n", tool));
                success_count += 1;
            } else {
                result.push_str(&format!("❌ {} 安装失败\n", tool));
                fail_count += 1;
            }
        }

        result.push_str(&format!(
            "\n📊 完成: {} 成功, {} 失败",
            success_count, fail_count
        ));

        Ok(ToolOutput::success(result))
    }
}

impl Tool for CliToolsTool {
    fn name(&self) -> &str {
        "cli_tools"
    }

    fn description(&self) -> &str {
        "CLI工具链：安装和管理常用命令行工具 (jq, fd, ripgrep, fzf 等)"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "check", "install", "install_recommended"],
                    "description": "操作: list=列出推荐工具, check=检查单个工具, install=安装单个工具, install_recommended=安装推荐工具集"
                },
                "name": {
                    "type": "string",
                    "description": "工具名称 (用于 check, install)"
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
            "list" => self.list_tools(),
            "check" => {
                let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
                self.check_tool(name)
            }
            "install" => {
                let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
                self.install_tool(name)
            }
            "install_recommended" => self.install_recommended(),
            _ => Ok(ToolOutput::error(
                "无效操作，请使用 list, check, install, install_recommended",
            )),
        }
    }
}
