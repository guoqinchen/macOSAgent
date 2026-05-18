//! Development environment tool — configure Node, Python, Go, Rust, etc.

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// Development environment configuration tool
pub struct DevEnvTool;

impl DevEnvTool {
    pub fn new() -> Self {
        Self
    }

    /// Check if a development tool is installed
    fn check_tool(&self, tool: &str) -> Result<ToolOutput> {
        let (check_cmd, version_flag, name) = match tool.to_lowercase().as_str() {
            "node" | "nodejs" => ("node", "--version", "Node.js"),
            "npm" => ("npm", "--version", "npm"),
            "python" | "python3" => ("python3", "--version", "Python"),
            "pip" => ("pip3", "--version", "pip"),
            "go" => ("go", "version", "Go"),
            "rust" | "rustc" => ("rustc", "--version", "Rust"),
            "cargo" => ("cargo", "--version", "Cargo"),
            "ruby" => ("ruby", "--version", "Ruby"),
            "java" => ("java", "--version", "Java"),
            "git" => ("git", "--version", "Git"),
            "docker" => ("docker", "--version", "Docker"),
            "kubectl" => ("kubectl", "version", "kubectl"),
            "terraform" => ("terraform", "--version", "Terraform"),
            "ansible" => ("ansible", "--version", "Ansible"),
            _ => return Ok(ToolOutput::error(&format!("未知工具: {}", tool))),
        };

        let output = crate::tools::ShellExecutor::execute(check_cmd, &[version_flag])?;

        if output.success() && !output.stdout.trim().is_empty() {
            let version = output.stdout.lines().next().unwrap_or("Unknown").trim();
            Ok(ToolOutput::success_with_metadata(
                format!("✅ {} 已安装: {}", name, version),
                json!({ "installed": true, "tool": name, "version": version }),
            ))
        } else {
            Ok(ToolOutput::success_with_metadata(
                format!("❌ {} 未安装", name),
                json!({ "installed": false, "tool": name }),
            ))
        }
    }

    /// List installed development tools
    fn list_tools(&self) -> Result<ToolOutput> {
        let tools = vec![
            "Node.js",
            "npm",
            "Python",
            "pip",
            "Go",
            "Rust",
            "Cargo",
            "Ruby",
            "Java",
            "Git",
            "Docker",
            "kubectl",
            "Terraform",
            "Ansible",
        ];

        let mut result = String::from("🔧 开发工具状态:\n\n");
        let mut status = Vec::new();

        for tool in &tools {
            let (cmd, flag, _name) = match *tool {
                "Node.js" => ("node", "--version", "node"),
                "npm" => ("npm", "--version", "npm"),
                "Python" => ("python3", "--version", "python3"),
                "pip" => ("pip3", "--version", "pip3"),
                "Go" => ("go", "version", "go"),
                "Rust" => ("rustc", "--version", "rustc"),
                "Cargo" => ("cargo", "--version", "cargo"),
                "Ruby" => ("ruby", "--version", "ruby"),
                "Java" => ("java", "--version", "java"),
                "Git" => ("git", "--version", "git"),
                "Docker" => ("docker", "--version", "docker"),
                "kubectl" => ("kubectl", "version", "kubectl"),
                "Terraform" => ("terraform", "--version", "terraform"),
                "Ansible" => ("ansible", "--version", "ansible"),
                _ => continue,
            };

            let output = crate::tools::ShellExecutor::execute(cmd, &[flag])?;
            let installed = output.success() && !output.stdout.trim().is_empty();
            let version = if installed {
                output
                    .stdout
                    .lines()
                    .next()
                    .unwrap_or("Unknown")
                    .trim()
                    .to_string()
            } else {
                "未安装".to_string()
            };

            let icon = if installed { "✅" } else { "❌" };
            result.push_str(&format!("{} {}: {}\n", icon, tool, version));
            status.push(json!({ "tool": tool, "installed": installed, "version": version }));
        }

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "tools": status }),
        ))
    }

    /// Setup a development environment (basic recommendations)
    fn setup_env(&self, env_type: &str) -> Result<ToolOutput> {
        let recommendations = match env_type.to_lowercase().as_str() {
            "basic" => vec![
                ("Git", "brew install git"),
                ("Shell工具", "brew install curl wget jq fd ripgrep fzf"),
                ("开发基础", "xcode-select --install"),
            ],
            "web" => vec![
                ("Node.js", "brew install node"),
                ("pnpm", "npm install -g pnpm"),
                ("Yarn", "npm install -g yarn"),
            ],
            "data" => vec![
                ("Python", "brew install python"),
                ("pip", "curl https://bootstrap.pypa.io/get-pip.py | python3"),
                ("Virtualenv", "pip3 install virtualenv"),
            ],
            "rust" => vec![(
                "Rust",
                "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh",
            )],
            "go" => vec![("Go", "brew install go")],
            _ => {
                return Ok(ToolOutput::error(&format!(
                    "未知环境类型: {}\n\n支持的类型: basic, web, data, rust, go",
                    env_type
                )));
            }
        };

        let mut result = format!("📦 {} 环境配置建议:\n\n", env_type);
        result.push_str("推荐安装:\n\n");

        for (name, cmd) in &recommendations {
            result.push_str(&format!("{}: {}\n  命令: {}\n\n", name, cmd, cmd));
        }

        Ok(ToolOutput::success(result))
    }
}

impl Tool for DevEnvTool {
    fn name(&self) -> &str {
        "dev_env"
    }

    fn description(&self) -> &str {
        "开发环境配置：检查开发工具状态、配置开发环境、推荐安装包"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["check", "list", "setup"],
                    "description": "操作: check=检查单个工具, list=列出所有工具状态, setup=配置环境"
                },
                "tool": {
                    "type": "string",
                    "description": "工具名称 (用于 check)"
                },
                "env_type": {
                    "type": "string",
                    "enum": ["basic", "web", "data", "rust", "go"],
                    "description": "环境类型 (用于 setup): basic=基础, web=Web开发, data=数据科学, rust=Rust开发, go=Go开发"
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
            "check" => {
                let tool = args.get("tool").and_then(|v| v.as_str()).unwrap_or("");
                self.check_tool(tool)
            }
            "list" => self.list_tools(),
            "setup" => {
                let env_type = args
                    .get("env_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("basic");
                self.setup_env(env_type)
            }
            _ => Ok(ToolOutput::error("无效操作，请使用 check, list, setup")),
        }
    }
}
