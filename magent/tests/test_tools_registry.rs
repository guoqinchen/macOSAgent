//! Tests for src/tools/mod.rs — ToolOutput and Tool trait

use magent::tools::{Tool, ToolOutput};
use serde_json::Value;

/// A simple mock tool for testing
struct MockTool {
    name: &'static str,
    description: &'static str,
    dangerous: bool,
}

impl MockTool {
    fn new(name: &'static str, description: &'static str, dangerous: bool) -> Self {
        Self {
            name,
            description,
            dangerous,
        }
    }
}

impl Tool for MockTool {
    fn name(&self) -> &str {
        self.name
    }
    fn description(&self) -> &str {
        self.description
    }
    fn parameters_schema(&self) -> Value {
        serde_json::json!({"type": "object", "properties": {}})
    }
    fn is_dangerous(&self) -> bool {
        self.dangerous
    }
    fn execute(&self, _args: &Value) -> anyhow::Result<ToolOutput> {
        Ok(ToolOutput::success(format!("Mock {} executed", self.name)))
    }
}

#[test]
fn test_tool_output_success() {
    let output = ToolOutput::success("Operation completed");
    assert_eq!(output.content, "Operation completed");
    assert!(!output.is_error);
    assert!(output.metadata.is_none());
}

#[test]
fn test_tool_output_error() {
    let output = ToolOutput::error("Something failed");
    assert_eq!(output.content, "Something failed");
    assert!(output.is_error);
    assert!(output.metadata.is_none());
}

#[test]
fn test_tool_output_success_with_metadata() {
    let meta = serde_json::json!({"count": 5});
    let output = ToolOutput::success_with_metadata("Found 5 items", meta.clone());
    assert_eq!(output.content, "Found 5 items");
    assert!(!output.is_error);
    assert!(output.metadata.is_some());
    assert_eq!(output.metadata.unwrap(), meta);
}

#[test]
fn test_tool_output_serde_roundtrip() {
    let output = ToolOutput::success_with_metadata("test", serde_json::json!({"key": "value"}));
    let json = serde_json::to_string(&output).unwrap();
    let decoded: ToolOutput = serde_json::from_str(&json).unwrap();
    assert_eq!(output.content, decoded.content);
    assert_eq!(output.is_error, decoded.is_error);
}

#[test]
fn test_mock_tool_execute() {
    let tool = MockTool::new("test_tool", "A test tool", false);
    let result = tool.execute(&serde_json::json!({})).unwrap();
    assert_eq!(result.content, "Mock test_tool executed");
    assert!(!result.is_error);
}

#[test]
fn test_mock_tool_dangerous_flag() {
    let safe_tool = MockTool::new("safe", "Safe tool", false);
    let dangerous_tool = MockTool::new("dangerous", "Dangerous tool", true);
    assert!(!safe_tool.is_dangerous());
    assert!(dangerous_tool.is_dangerous());
}
