//! LLM types — shared request/response types for all LLM providers

use serde::{Deserialize, Serialize};

/// Role of a message in the conversation
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

impl std::fmt::Display for MessageRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageRole::System => write!(f, "system"),
            MessageRole::User => write!(f, "user"),
            MessageRole::Assistant => write!(f, "assistant"),
            MessageRole::Tool => write!(f, "tool"),
        }
    }
}

/// A single message in the LLM conversation
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    /// Create a system message
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::System,
            content: content.into(),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create a user message
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            content: content.into(),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create an assistant message
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: content.into(),
            tool_calls: None,
            tool_call_id: None,
        }
    }

    /// Create an assistant message with tool calls
    pub fn assistant_with_tool_calls(
        content: impl Into<String>,
        tool_calls: Vec<ToolCall>,
    ) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: content.into(),
            tool_calls: Some(tool_calls),
            tool_call_id: None,
        }
    }

    /// Create a tool result message
    pub fn tool_result(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Tool,
            content: content.into(),
            tool_calls: None,
            tool_call_id: Some(tool_call_id.into()),
        }
    }
}

/// A tool call request from the LLM
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolCall {
    /// Unique ID of this tool call
    pub id: String,
    /// Name of the tool to invoke
    pub name: String,
    /// Arguments to pass to the tool
    pub arguments: serde_json::Value,
}

/// Result of a tool execution
#[derive(Serialize, Deserialize, Debug)]
pub struct ToolResult {
    /// ID of the tool call this result corresponds to
    pub tool_call_id: String,
    /// Output content from the tool
    pub output: String,
    /// Whether the tool execution resulted in an error
    pub is_error: bool,
}

/// LLM response
#[derive(Serialize, Deserialize, Debug)]
pub struct LlmResponse {
    /// The assistant's message (may contain tool_calls)
    pub message: Message,
    /// Why the LLM stopped generating
    pub finish_reason: FinishReason,
    /// Token usage statistics
    pub usage: TokenUsage,
}

/// Reason the LLM finished generating
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    ToolCall,
    ContentFilter,
}

/// Token usage statistics
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// Tool schema description (provided to the LLM for function calling)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ToolSchema {
    /// Tool name
    pub name: String,
    /// Tool description (used by LLM to select the right tool)
    pub description: String,
    /// JSON Schema for the tool's parameters
    pub parameters: serde_json::Value,
}

/// LLM error types
#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("API request failed: {0}")]
    RequestFailed(String),

    #[error("API response parsing failed: {0}")]
    ResponseParseFailed(String),

    #[error("API key not configured for provider: {0}")]
    ApiKeyMissing(String),

    #[error("Rate limited by provider: {0}")]
    RateLimited(String),

    #[error("Provider returned error: {status} - {message}")]
    ProviderError { status: u16, message: String },

    #[error("Network error: {0}")]
    NetworkError(String),
}
