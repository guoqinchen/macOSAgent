//! OpenAI Chat Completion API client with Function Calling support

use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;

use super::types::*;
use crate::llm::LlmClient;

/// OpenAI Chat Completion API endpoint
const OPENAI_API_URL: &str = "https://api.openai.com/v1/chat/completions";

/// OpenAI Chat Completion client
pub struct OpenAIClient {
    api_key: String,
    model: String,
    client: Client,
}

impl OpenAIClient {
    /// Create a new OpenAI client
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
impl LlmClient for OpenAIClient {
    fn name(&self) -> &str {
        "openai"
    }

    async fn chat(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> Result<LlmResponse> {
        let request_body = self.build_request_body(messages, tools);

        let response = self
            .client
            .post(OPENAI_API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await
            .context("Failed to send request to OpenAI API")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!(
                "OpenAI API error ({}): {}",
                status,
                error_text
            );
        }

        let response_body: OpenAIChatResponse = response
            .json()
            .await
            .context("Failed to parse OpenAI API response")?;

        self.convert_response(response_body)
    }
}

impl OpenAIClient {
    /// Build the OpenAI Chat Completion request body
    fn build_request_body(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> serde_json::Value {
        let openai_messages: Vec<serde_json::Value> = messages
            .iter()
            .map(|m| self.convert_message(m))
            .collect();

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": openai_messages,
        });

        // Add tools (function calling) if provided
        if !tools.is_empty() {
            let openai_tools: Vec<serde_json::Value> = tools
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "type": "function",
                        "function": {
                            "name": t.name,
                            "description": t.description,
                            "parameters": t.parameters,
                        }
                    })
                })
                .collect();
            body["tools"] = serde_json::json!(openai_tools);
            body["tool_choice"] = serde_json::json!("auto");
        }

        body
    }

    /// Convert a Message to OpenAI format
    fn convert_message(&self, msg: &Message) -> serde_json::Value {
        match msg.role {
            MessageRole::System | MessageRole::User | MessageRole::Assistant => {
                let mut value = serde_json::json!({
                    "role": msg.role.to_string(),
                    "content": msg.content,
                });
                if let Some(tool_calls) = &msg.tool_calls {
                    let openai_tool_calls: Vec<serde_json::Value> = tool_calls
                        .iter()
                        .map(|tc| {
                            serde_json::json!({
                                "id": tc.id,
                                "type": "function",
                                "function": {
                                    "name": tc.name,
                                    "arguments": tc.arguments.to_string(),
                                }
                            })
                        })
                        .collect();
                    value["tool_calls"] = serde_json::json!(openai_tool_calls);
                }
                value
            }
            MessageRole::Tool => {
                serde_json::json!({
                    "role": "tool",
                    "tool_call_id": msg.tool_call_id,
                    "content": msg.content,
                })
            }
        }
    }

    /// Convert OpenAI API response to our internal LlmResponse
    fn convert_response(&self, response: OpenAIChatResponse) -> Result<LlmResponse> {
        let choice = response
            .choices
            .into_iter()
            .next()
            .context("OpenAI returned no choices")?;

        let finish_reason = match choice.finish_reason.as_str() {
            "stop" => FinishReason::Stop,
            "tool_calls" => FinishReason::ToolCall,
            "content_filter" => FinishReason::ContentFilter,
            _ => FinishReason::Stop,
        };

        let tool_calls = choice
            .message
            .tool_calls
            .map(|tcs| {
                tcs.into_iter()
                    .map(|tc| ToolCall {
                        id: tc.id,
                        name: tc.function.name,
                        arguments: tc
                            .function
                            .arguments
                            .parse::<serde_json::Value>()
                            .unwrap_or(serde_json::Value::Null),
                    })
                    .collect::<Vec<_>>()
            });

        let message = Message {
            role: MessageRole::Assistant,
            content: choice.message.content.unwrap_or_default(),
            tool_calls,
            tool_call_id: None,
        };

        let usage = TokenUsage {
            prompt_tokens: response.usage.prompt_tokens,
            completion_tokens: response.usage.completion_tokens,
            total_tokens: response.usage.total_tokens,
        };

        Ok(LlmResponse {
            message,
            finish_reason,
            usage,
        })
    }
}

// ─── OpenAI API response types ─────────────────────────────────────

#[derive(Debug, Deserialize)]
struct OpenAIChatResponse {
    choices: Vec<OpenAIChoice>,
    usage: OpenAIUsage,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
    finish_reason: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIMessage {
    content: Option<String>,
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OpenAIToolCall {
    id: String,
    r#type: String,
    function: OpenAIFunction,
}

#[derive(Debug, Deserialize)]
struct OpenAIFunction {
    name: String,
    arguments: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}
