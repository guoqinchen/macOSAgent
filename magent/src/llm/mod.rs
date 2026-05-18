//! LLM client module — LlmClient trait + factory function

pub mod claude;
pub mod openai;
pub mod types;

use anyhow::{anyhow, Result};
use async_trait::async_trait;

use crate::config::{AppConfig, LlmProvider};
pub use types::*;

/// LLM client trait — unified interface for OpenAI / Claude
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// Provider name (e.g. "openai", "claude")
    fn name(&self) -> &str;

    /// Send a chat request with tool schemas, returning the LLM response
    async fn chat(&self, messages: Vec<Message>, tools: Vec<ToolSchema>) -> Result<LlmResponse>;
}

/// Create an LLM client based on the application configuration
pub fn create_client(config: &AppConfig) -> Result<Box<dyn LlmClient>> {
    match config.llm_provider {
        LlmProvider::OpenAI => {
            let api_key = config.effective_openai_key().ok_or_else(|| {
                anyhow!("OpenAI API key not configured. Set OPENAI_API_KEY or run 'magent init'")
            })?;
            Ok(Box::new(openai::OpenAIClient::new(
                api_key,
                config.openai_model.clone(),
            )))
        }
        LlmProvider::Claude => {
            let api_key = config.effective_anthropic_key().ok_or_else(|| {
                anyhow!(
                    "Anthropic API key not configured. Set ANTHROPIC_API_KEY or run 'magent init'"
                )
            })?;
            Ok(Box::new(claude::ClaudeClient::new(
                api_key,
                config.anthropic_model.clone(),
            )))
        }
    }
}
