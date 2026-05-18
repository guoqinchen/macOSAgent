//! Tests for src/llm/types.rs — Message, ToolCall, LlmResponse, etc.

use magent::llm::types::*;

#[test]
fn test_message_role_display() {
    assert_eq!(MessageRole::System.to_string(), "system");
    assert_eq!(MessageRole::User.to_string(), "user");
    assert_eq!(MessageRole::Assistant.to_string(), "assistant");
    assert_eq!(MessageRole::Tool.to_string(), "tool");
}

#[test]
fn test_message_role_serde_roundtrip() {
    let roles = vec![
        MessageRole::System,
        MessageRole::User,
        MessageRole::Assistant,
        MessageRole::Tool,
    ];
    for role in roles {
        let json = serde_json::to_string(&role).unwrap();
        let decoded: MessageRole = serde_json::from_str(&json).unwrap();
        assert_eq!(role, decoded);
    }
}

#[test]
fn test_message_system_constructor() {
    let msg = Message::system("You are a helpful assistant");
    assert_eq!(msg.role, MessageRole::System);
    assert_eq!(msg.content, "You are a helpful assistant");
    assert!(msg.tool_calls.is_none());
    assert!(msg.tool_call_id.is_none());
}

#[test]
fn test_message_user_constructor() {
    let msg = Message::user("Check my system");
    assert_eq!(msg.role, MessageRole::User);
    assert_eq!(msg.content, "Check my system");
    assert!(msg.tool_calls.is_none());
    assert!(msg.tool_call_id.is_none());
}

#[test]
fn test_message_assistant_constructor() {
    let msg = Message::assistant("Here is your result");
    assert_eq!(msg.role, MessageRole::Assistant);
    assert_eq!(msg.content, "Here is your result");
    assert!(msg.tool_calls.is_none());
    assert!(msg.tool_call_id.is_none());
}

#[test]
fn test_message_assistant_with_tool_calls() {
    let tool_calls = vec![ToolCall {
        id: "call_123".to_string(),
        name: "shell".to_string(),
        arguments: serde_json::json!({"command": "ls"}),
    }];
    let msg = Message::assistant_with_tool_calls("Running tool", tool_calls.clone());
    assert_eq!(msg.role, MessageRole::Assistant);
    assert_eq!(msg.content, "Running tool");
    assert!(msg.tool_calls.is_some());
    let tc = msg.tool_calls.unwrap();
    assert_eq!(tc.len(), 1);
    assert_eq!(tc[0].id, "call_123");
    assert_eq!(tc[0].name, "shell");
    assert!(msg.tool_call_id.is_none());
}

#[test]
fn test_message_tool_result_constructor() {
    let msg = Message::tool_result("call_456", "output data");
    assert_eq!(msg.role, MessageRole::Tool);
    assert_eq!(msg.content, "output data");
    assert!(msg.tool_calls.is_none());
    assert_eq!(msg.tool_call_id, Some("call_456".to_string()));
}

#[test]
fn test_message_serde_roundtrip() {
    let msg = Message::assistant_with_tool_calls(
        "Using tool",
        vec![ToolCall {
            id: "tc_1".to_string(),
            name: "app_manager".to_string(),
            arguments: serde_json::json!({"action": "list"}),
        }],
    );
    let json = serde_json::to_string(&msg).unwrap();
    let decoded: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(msg.role, decoded.role);
    assert_eq!(msg.content, decoded.content);
    assert!(decoded.tool_calls.is_some());
}

#[test]
fn test_tool_call_serde() {
    let tc = ToolCall {
        id: "call_abc".to_string(),
        name: "file_ops".to_string(),
        arguments: serde_json::json!({"action": "browse", "path": "/tmp"}),
    };
    let json = serde_json::to_string(&tc).unwrap();
    let decoded: ToolCall = serde_json::from_str(&json).unwrap();
    assert_eq!(tc.id, decoded.id);
    assert_eq!(tc.name, decoded.name);
    assert_eq!(tc.arguments, decoded.arguments);
}

#[test]
fn test_tool_result_serde() {
    let tr = ToolResult {
        tool_call_id: "call_xyz".to_string(),
        output: "success".to_string(),
        is_error: false,
    };
    let json = serde_json::to_string(&tr).unwrap();
    let decoded: ToolResult = serde_json::from_str(&json).unwrap();
    assert_eq!(tr.tool_call_id, decoded.tool_call_id);
    assert_eq!(tr.output, decoded.output);
    assert_eq!(tr.is_error, decoded.is_error);
}

#[test]
fn test_finish_reason_serde() {
    let reasons = vec![
        FinishReason::Stop,
        FinishReason::ToolCall,
        FinishReason::ContentFilter,
    ];
    for reason in reasons {
        let json = serde_json::to_string(&reason).unwrap();
        let decoded: FinishReason = serde_json::from_str(&json).unwrap();
        assert_eq!(reason, decoded);
    }
}

#[test]
fn test_finish_reason_values() {
    // Verify snake_case serialization
    let stop_json = serde_json::to_string(&FinishReason::Stop).unwrap();
    assert!(stop_json.contains("stop"));

    let tool_call_json = serde_json::to_string(&FinishReason::ToolCall).unwrap();
    assert!(tool_call_json.contains("tool_call"));

    let cf_json = serde_json::to_string(&FinishReason::ContentFilter).unwrap();
    assert!(cf_json.contains("content_filter"));
}

#[test]
fn test_token_usage_default() {
    let usage = TokenUsage::default();
    assert_eq!(usage.prompt_tokens, 0);
    assert_eq!(usage.completion_tokens, 0);
    assert_eq!(usage.total_tokens, 0);
}

#[test]
fn test_tool_schema_serde() {
    let schema = ToolSchema {
        name: "shell".to_string(),
        description: "Execute shell commands".to_string(),
        parameters: serde_json::json!({
            "type": "object",
            "properties": {
                "command": {"type": "string"}
            }
        }),
    };
    let json = serde_json::to_string(&schema).unwrap();
    let decoded: ToolSchema = serde_json::from_str(&json).unwrap();
    assert_eq!(schema.name, decoded.name);
    assert_eq!(schema.description, decoded.description);
    assert_eq!(schema.parameters, decoded.parameters);
}

#[test]
fn test_llm_response_construction() {
    let response = LlmResponse {
        message: Message::assistant("All good"),
        finish_reason: FinishReason::Stop,
        usage: TokenUsage {
            prompt_tokens: 10,
            completion_tokens: 5,
            total_tokens: 15,
        },
    };
    assert_eq!(response.message.content, "All good");
    assert_eq!(response.finish_reason, FinishReason::Stop);
    assert_eq!(response.usage.total_tokens, 15);
}

#[test]
fn test_llm_error_display() {
    let err = LlmError::RequestFailed("timeout".to_string());
    assert!(err.to_string().contains("timeout"));

    let err = LlmError::ApiKeyMissing("openai".to_string());
    assert!(err.to_string().contains("openai"));

    let err = LlmError::ProviderError {
        status: 429,
        message: "rate limited".to_string(),
    };
    assert!(err.to_string().contains("429"));
    assert!(err.to_string().contains("rate limited"));
}
