//! Toolchain module — Homebrew, development environment, and CLI tools management

pub mod brew;
pub mod cli_tools;
pub mod dev_env;

use crate::modules::Module;
use crate::tools::Tool;

/// Toolchain module
pub struct ToolchainModule {
    brew: brew::BrewTool,
    dev_env: dev_env::DevEnvTool,
    cli_tools: cli_tools::CliToolsTool,
}

impl ToolchainModule {
    pub fn new() -> Self {
        Self {
            brew: brew::BrewTool::new(),
            dev_env: dev_env::DevEnvTool::new(),
            cli_tools: cli_tools::CliToolsTool::new(),
        }
    }
}

impl Module for ToolchainModule {
    fn name(&self) -> &str {
        "toolchain"
    }

    fn description(&self) -> &str {
        "工具生态：Homebrew管理、开发环境配置、CLI工具链安装"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(brew::BrewTool::new()),
            Box::new(dev_env::DevEnvTool::new()),
            Box::new(cli_tools::CliToolsTool::new()),
        ]
    }
}
