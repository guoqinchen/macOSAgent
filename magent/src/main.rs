//! magent — AI-powered macOS system management CLI agent
//!
//! Entry point: CLI parsing → subcommand dispatch / Agent Loop

mod agent;
mod cli;
mod config;
mod doctor;
mod history;
mod llm;
mod modules;
mod tools;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Commands};
use config::AppConfig;

use crate::agent::Agent;
use crate::doctor::run_doctor;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Dispatch based on subcommand
    match cli.command {
        Some(Commands::Init) => run_init()?,
        Some(Commands::Doctor) => run_doctor()?,
        Some(Commands::Config { list }) => run_config_show(list)?,
        Some(Commands::History { limit, filter }) => run_history(Some(limit), filter)?,
        None => {
            // No subcommand: treat the query argument as an agent query
            if let Some(ref query) = cli.query {
                run_agent_query(query.clone(), &cli).await?;
            } else {
                // No query and no subcommand: show help
                println!("Usage: magent \"<your query>\" or magent <command>");
                println!("Run 'magent --help' for more information.");
            }
        }
    }

    Ok(())
}

/// Run `magent init`: interactive configuration setup
fn run_init() -> Result<()> {
    use dialoguer::{Input, Select};
    use std::fs;

    let config_dir = AppConfig::config_dir();
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)?;
        println!("📁 Created config directory: {}", config_dir.display());
    }

    // Check macOS version
    let os_version = run_doctor_quick();
    println!("🖥  Detected: {}", os_version);

    // Select LLM provider
    let providers = &["OpenAI", "Claude"];
    let provider_idx = Select::new()
        .with_prompt("选择默认 LLM 提供商")
        .items(providers)
        .default(0)
        .interact()?;

    let provider_name = providers[provider_idx];

    // Input API key
    let api_key: String = Input::new()
        .with_prompt(format!("输入 {} API Key", provider_name))
        .interact()?;

    // Build and save config
    let mut config = AppConfig::default();
    match provider_idx {
        0 => {
            config.llm_provider = config::LlmProvider::OpenAI;
            config.openai_api_key = Some(api_key);
        }
        1 => {
            config.llm_provider = config::LlmProvider::Claude;
            config.anthropic_api_key = Some(api_key);
        }
        _ => {}
    }
    config.save()?;

    println!();
    println!("✅ magent 初始化完成！");
    println!("📁 配置文件: {}", AppConfig::config_path().display());
    println!("🔑 API Key: 已配置");
    println!("💡 运行 magent \"你的第一个问题\" 开始使用");

    Ok(())
}

/// Quick doctor check for init — returns OS version string
fn run_doctor_quick() -> String {
    use std::process::Command;
    let output = Command::new("sw_vers").arg("-productVersion").output();
    match output {
        Ok(o) => {
            let ver = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let arch = Command::new("uname")
                .arg("-m")
                .output()
                .ok()
                .map(|a| String::from_utf8_lossy(&a.stdout).trim().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            let arch_label = if arch == "arm64" {
                "Apple Silicon"
            } else {
                "Intel"
            };
            format!("macOS {} ({})", ver, arch_label)
        }
        Err(_) => "Unknown macOS".to_string(),
    }
}

/// Run `magent config --list`
fn run_config_show(list: bool) -> Result<()> {
    let config = AppConfig::load()?;
    if list {
        println!("{}", toml::to_string_pretty(&config)?);
    } else {
        println!("LLM Provider: {:?}", config.llm_provider);
        println!("OpenAI Model: {}", config.openai_model);
        println!("Anthropic Model: {}", config.anthropic_model);
        println!(
            "OpenAI Key: {}",
            config
                .openai_api_key
                .as_ref()
                .map(|k| if k.len() > 8 {
                    format!("{}...{}", &k[..4], &k[k.len() - 4..])
                } else {
                    "***".to_string()
                })
                .unwrap_or_else(|| "未配置".to_string())
        );
        println!(
            "Anthropic Key: {}",
            config
                .anthropic_api_key
                .as_ref()
                .map(|k| if k.len() > 8 {
                    format!("{}...{}", &k[..4], &k[k.len() - 4..])
                } else {
                    "***".to_string()
                })
                .unwrap_or_else(|| "未配置".to_string())
        );
        println!("Default Format: {:?}", config.default_format);
    }
    Ok(())
}

/// Run `magent history`
fn run_history(limit: Option<usize>, filter: Option<String>) -> Result<()> {
    let hist = history::HistoryLog::new()?;
    let n = limit.unwrap_or(20);
    let entries = if let Some(f) = filter {
        hist.query(&f)?
    } else {
        hist.recent(n)?
    };
    if entries.is_empty() {
        println!("No history entries found.");
        return Ok(());
    }
    for entry in &entries {
        println!(
            "[{}] {} → {} ({})",
            entry.timestamp, entry.query, entry.tool_name, entry.result
        );
    }
    println!("\nTotal: {} entries", entries.len());
    Ok(())
}

/// Run agent query: the core Agent Loop
async fn run_agent_query(query: String, cli: &Cli) -> Result<()> {
    let config = AppConfig::load()?;
    let agent = Agent::new(config)?;
    let opts = cli::CliOptions {
        json: cli.json,
        yes: cli.yes,
        limit: cli.limit,
    };

    match agent.run(query, &opts).await {
        Ok(output) => {
            println!("{}", output);
            Ok(())
        }
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("401")
                || msg.contains("invalid_api_key")
                || msg.contains("Incorrect API key")
            {
                eprintln!("\n❌ API Key 无效或已过期。\n请运行 `magent init` 重新配置 API Key。");
            } else if msg.contains("403") {
                eprintln!("\n❌ API Key 权限不足。请检查 API Key 是否有对应模型的访问权限。");
            } else if msg.contains("429") || msg.contains("rate_limit") {
                eprintln!("\n⚠️ API 请求频率超限。请稍后再试，或降低查询频率。");
            } else if msg.contains("connection") || msg.contains("timeout") || msg.contains("dns") {
                eprintln!("\n⚠️ 网络连接失败。请检查网络状态，或尝试使用代理。");
            } else if msg.contains("Invalid provider") || msg.contains("unknown provider") {
                eprintln!("\n❌ 未知的 LLM 提供商。请在配置中设置为 'openai' 或 'claude'。");
            } else {
                eprintln!("\n❌ 执行出错: {}", msg);
            }
            anyhow::bail!("Agent execution failed")
        }
    }
}
