//! CLI argument definitions using clap derive API

use clap::{Parser, Subcommand};

/// magent — AI-powered macOS system management CLI agent
#[derive(Parser, Debug)]
#[command(name = "magent", version = "0.1.0")]
#[command(about = "AI-powered macOS system management agent")]
#[command(
    after_help = "Examples:\n  magent \"检查系统健康状况\"\n  magent \"列出所有正在运行的应用\"\n  magent \"清理缓存文件\" --yes\n  magent init"
)]
pub struct Cli {
    /// Natural language query for the agent
    #[arg(index = 1)]
    pub query: Option<String>,

    /// Output in JSON format
    #[arg(long, global = true)]
    pub json: bool,

    /// Auto-confirm dangerous operations (use with caution!)
    #[arg(long, global = true)]
    pub yes: bool,

    /// Limit output quantity
    #[arg(long, global = true)]
    pub limit: Option<usize>,

    /// Subcommand
    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Available subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize magent configuration (interactive setup)
    Init,

    /// Run environment diagnostics and dependency checks
    Doctor,

    /// View or manage configuration
    Config {
        /// List full configuration in TOML format
        #[arg(long)]
        list: bool,
    },

    /// View command history
    History {
        /// Number of recent entries to show
        #[arg(long, default_value_t = 20)]
        limit: usize,

        /// Filter history by keyword
        #[arg(long)]
        filter: Option<String>,
    },
}

/// CLI options passed to the Agent Loop
#[derive(Debug, Clone, Default)]
pub struct CliOptions {
    pub json: bool,
    pub yes: bool,
    pub limit: Option<usize>,
}
