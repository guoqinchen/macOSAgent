//! Claude Messages API client with Tool Use support

use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;

use super::types::*;
use crate::llm::LlmClient;

/// Claude Messages API endpoint
const CLAUDE_API_URL: &str = "https://api.anthropic.com/v1/messages";

/// Anthropic API version header
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Claude Messages API client
pub struct ClaudeClient {
    api_key: String,
    model: String,
    client: Client,
}

impl ClaudeClient {
    /// Create a new Claude client
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .expect("Failed to create HTTP client"),
        }
    }
}

#[async_trait]
impl LlmClient for ClaudeClient {
    fn name(&self) -> &str {
        "claude"
    }

    async fn chat(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> Result<LlmResponse> {
        let request_body = self.build_request_body(messages, tools)?;

        let response = self
            .client
            .post(CLAUDE_API_URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .json(&request_body)
            .send()
            .await
            .context("Failed to send request to Claude API")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "Claude API error ({}): {}",
                status,
                error_text
            );
        }

        let response_body: ClaudeMessagesResponse = response
            .json()
            .await
            .context("Failed to parse Claude API response")?;

        self.convert_response(response_body)
    }
}

impl ClaudeClient {
    /// Build the Claude Messages API request body
    fn build_request_body(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> Result<serde_json::Value> {
        // Claude requires separating system message from the messages array
        let mut system_content = String::new();
        let mut claude_messages = Vec::new();

        for msg in messages {
            match msg.role {
                MessageRole::System => {
                    system_content = msg.content;
                }
                _ => {
                    claude_messages.push(self.convert_message(&msg)?);
                }
            }
        }

        let mut body = serde_json::json!({
            "model": self.model,
            "max_tokens": 4096,
            "messages": claude_messages,
        });

        if !system_content.is_empty() {
            body["system"] = serde_json::json!(system_content);
        }

        // Add tools (Claude Tool Use format) if provided
        if !tools.is_empty() {
            let claude_tools: Vec<serde_json::Value> = tools
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "input_schema": t.parameters,
                    })
                })
                .collect();
            body["tools"] = serde_json::json!(claude_tools);
        }

        Ok(body)
    }

    /// Convert a Message to Claude Messages API format
    fn convert_message(&self, msg: &Message) -> Result<serde_json::Value> {
        match msg.role {
            MessageRole::User => {
                Ok(serde_json::json!({
                    "role": "user",
                    "content": msg.content,
                }))
            }
            MessageRole::Assistant => {
                if let Some(tool_calls) = &msg.tool_calls {
                    // Assistant message with tool use blocks
                    let mut content_blocks: Vec<serde_json::Value> = Vec::new();
                    if !msg.content.is_empty() {
                        content_blocks.push(serde_json::json!({
                            "type": "text",
                            "text": msg.content,
                        }));
                    }
                    for tc in tool_calls {
                        content_blocks.push(serde_json::json!({
                            "type": "tool_use",
                            "id": tc.id,
                            "name": tc.name,
                            "input": tc.arguments,
                        }));
                    }
                    Ok(serde_json::json!({
                        "role": "assistant",
                        "content": content_blocks,
                    }))
                } else {
                    Ok(serde_json::json!({
                        "role": "assistant",
                        "content": msg.content,
                    }))
                }
            }
            MessageRole::Tool => {
                // Tool result in Claude format
                let tool_call_id = msg
                    .tool_call_id
                    .as_ref()
                    .context("Tool message missing tool_call_id")?;
                Ok(serde_json::json!({
                    "role": "user",
                    "content": [
                        {
                            "type": "tool_result",
                            "tool_use_id": tool_call_id,
                            "content": msg.content,
                        }
                    ],
                }))
            }
            MessageRole::System => {
                // System messages are handled separately in build_request_body
                anyhow::bail!("System messages should be handled at the request body level for Claude")
            }
        }
    }

    /// Convert Claude API response to our internal LlmResponse
    fn convert_response(&self, response: ClaudeMessagesResponse) -> Result<LlmResponse> {
        let mut content = String::new();
        let mut tool_calls = Vec::new();

        for block in &response.content {
            match block.r#type.as_str() {
                "text" => {
                    if let Some(text) = &block.text {
                        content.push_str(text);
                    }
                }
                "tool_use" => {
                    if let (Some(id), Some(name), Some(input)) =
                        (&block.id, &block.name, &block.input)
                    {
                        tool_calls.push(ToolCall {
                            id: id.clone(),
                            name: name.clone(),
                            arguments: input.clone(),
                        });
                    }
                }
                _ => {}
            }
        }

        let finish_reason = match response.stop_reason.as_deref() {
            Some("end_turn") | Some("stop") => FinishReason::Stop,
            Some("tool_use") => FinishReason::ToolCall,
            Some("content_filter") => FinishReason::ContentFilter,
            _ => FinishReason::Stop,
        };

        let message = if tool_calls.is_empty() {
            Message::assistant(&content)
        } else {
            Message::assistant_with_tool_calls(&content, tool_calls)
        };

        let usage = TokenUsage {
            prompt_tokens: response.usage.input_tokens,
            completion_tokens: response.usage.output_tokens,
            total_tokens: response.usage.input_tokens + response.usage.output_tokens,
        };

        Ok(LlmResponse {
            message,
            finish_reason,
            usage,
        })
    }
}

// ─── Claude API response types ─────────────────────────────────────

#[derive(Debug, Deserialize)]
struct ClaudeMessagesResponse {
    content: Vec<ClaudeContentBlock>,
    stop_reason: Option<String>,
    usage: ClaudeUsage,
}

#[derive(Debug, Deserialize)]
struct ClaudeContentBlock {
    r#type: String,
    text: Option<String>,
    id: Option<String>,
    name: Option<String>,
    input: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct ClaudeUsage {
    input_tokens: u32,
    output_tokens: u32,
}
