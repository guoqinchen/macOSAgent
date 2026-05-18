//! Configuration management — load/save/validate ~/.magent/config.toml

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Default OpenAI model
fn default_openai_model() -> String {
    "gpt-4o".to_string()
}

/// Default Anthropic/Claude model
fn default_claude_model() -> String {
    "claude-sonnet-4-20250514".to_string()
}

/// Application configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    /// LLM provider selection
    pub llm_provider: LlmProvider,

    /// OpenAI API key (optional; can also use env var OPENAI_API_KEY)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_api_key: Option<String>,

    /// OpenAI model name
    #[serde(default = "default_openai_model")]
    pub openai_model: String,

    /// Anthropic API key (optional; can also use env var ANTHROPIC_API_KEY)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anthropic_api_key: Option<String>,

    /// Anthropic/Claude model name
    #[serde(default = "default_claude_model")]
    pub anthropic_model: String,

    /// Default output format
    #[serde(default)]
    pub default_format: OutputFormat,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            llm_provider: LlmProvider::OpenAI,
            openai_api_key: None,
            openai_model: default_openai_model(),
            anthropic_api_key: None,
            anthropic_model: default_claude_model(),
            default_format: OutputFormat::Friendly,
        }
    }
}

/// LLM provider enum
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum LlmProvider {
    OpenAI,
    Claude,
}

impl std::fmt::Display for LlmProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmProvider::OpenAI => write!(f, "openai"),
            LlmProvider::Claude => write!(f, "claude"),
        }
    }
}

/// Output format enum
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Friendly,
    Json,
}

impl AppConfig {
    /// Load configuration from ~/.magent/config.toml
    /// Falls back to defaults if file doesn't exist
    pub fn load() -> Result<Self> {
        let path = Self::config_path();
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: AppConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(config)
    }

    /// Save configuration to ~/.magent/config.toml
    pub fn save(&self) -> Result<()> {
        let dir = Self::config_dir();
        if !dir.exists() {
            fs::create_dir_all(&dir)?;
        }

        let path = Self::config_path();
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;

        fs::write(&path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;

        Ok(())
    }

    /// Get the configuration directory path: ~/.magent/
    pub fn config_dir() -> PathBuf {
        let base = directories::ProjectDirs::from("com", "magent", "magent")
            .map(|d| d.config_dir().to_path_buf())
            .unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                PathBuf::from(home).join(".magent")
            });
        base
    }

    /// Get the configuration file path: ~/.magent/config.toml
    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    /// Resolve the effective OpenAI API key (env var > config file)
    pub fn effective_openai_key(&self) -> Option<String> {
        std::env::var("OPENAI_API_KEY")
            .ok()
            .or_else(|| self.openai_api_key.clone())
    }

    /// Resolve the effective Anthropic API key (env var > config file)
    pub fn effective_anthropic_key(&self) -> Option<String> {
        std::env::var("ANTHROPIC_API_KEY")
            .ok()
            .or_else(|| self.anthropic_api_key.clone())
    }

    /// Validate configuration: check that the selected provider has an API key
    pub fn validate(&self) -> Result<()> {
        match self.llm_provider {
            LlmProvider::OpenAI => {
                if self.effective_openai_key().is_none() {
                    anyhow::bail!(
                        "OpenAI API Key 未配置。请设置 OPENAI_API_KEY 环境变量，或运行 'magent init' 进行配置。"
                    );
                }
            }
            LlmProvider::Claude => {
                if self.effective_anthropic_key().is_none() {
                    anyhow::bail!(
                        "Anthropic API Key 未配置。请设置 ANTHROPIC_API_KEY 环境变量，或运行 'magent init' 进行配置。"
                    );
                }
            }
        }
        Ok(())
    }
}
