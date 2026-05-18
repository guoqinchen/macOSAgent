//! Tests for src/tools/mod.rs — ToolOutput, ToolRegistry, Tool trait

use magent::tools::{Tool, ToolOutput, ToolRegistry};
use serde_json::Value;

/// A simple mock tool for testing the registry
struct MockTool {
    name: &'static str,
    description: &'static str,
    dangerous: bool,
}

impl MockTool {
    fn new(name: &'static str, description: &'static str, dangerous: bool) -> Self {
        Self { name, description, dangerous }
    }
}

impl Tool for MockTool {
    fn name(&self) -> &str { self.name }
    fn description(&self) -> &str { self.description }
    fn parameters_schema(&self) -> Value {
        serde_json::json!({"type": "object", "properties": {}})
    }
    fn is_dangerous(&self) -> bool { self.dangerous }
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
    let output = ToolOutput::success_with_metadata(
        "test",
        serde_json::json!({"key": "value"}),
    );
    let json = serde_json::to_string(&output).unwrap();
    let decoded: ToolOutput = serde_json::from_str(&json).unwrap();
    assert_eq!(output.content, decoded.content);
    assert_eq!(output.is_error, decoded.is_error);
}

#[test]
fn test_tool_registry_new() {
    let registry = ToolRegistry::new();
    let tools = registry.list_all();
    assert!(tools.is_empty());
}

#[test]
fn test_tool_registry_register_and_find() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(MockTool::new("tool_a", "Tool A", false)));
    registry.register(Box::new(MockTool::new("tool_b", "Tool B", true)));

    assert!(registry.find("tool_a").is_some());
    assert!(registry.find("tool_b").is_some());
    assert!(registry.find("nonexistent").is_none());

    let tool_a = registry.find("tool_a").unwrap();
    assert_eq!(tool_a.name(), "tool_a");
    assert_eq!(tool_a.description(), "Tool A");
    assert!(!tool_a.is_dangerous());

    let tool_b = registry.find("tool_b").unwrap();
    assert!(tool_b.is_dangerous());
}

#[test]
fn test_tool_registry_list_all() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(MockTool::new("tool_1", "First", false)));
    registry.register(Box::new(MockTool::new("tool_2", "Second", false)));
    registry.register(Box::new(MockTool::new("tool_3", "Third", true)));

    let all = registry.list_all();
    assert_eq!(all.len(), 3);
}

#[test]
fn test_tool_registry_all_schemas() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(MockTool::new("shell", "Execute shell", true)));
    registry.register(Box::new(MockTool::new("app", "App manager", false)));

    let schemas = registry.all_schemas();
    assert_eq!(schemas.len(), 2);

    let names: Vec<&str> = schemas.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains(&"shell"));
    assert!(names.contains(&"app"));
}

#[test]
fn test_tool_registry_default() {
    let registry = ToolRegistry::default();
    assert!(registry.list_all().is_empty());
}

#[test]
fn test_mock_tool_execute() {
    let tool = MockTool::new("test_tool", "A test tool", false);
    let result = tool.execute(&serde_json::json!({})).unwrap();
    assert_eq!(result.content, "Mock test_tool executed");
    assert!(!result.is_error);
}

#[test]
fn test_tool_registry_overwrite_on_duplicate_name() {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(MockTool::new("same", "First version", false)));
    registry.register(Box::new(MockTool::new("same", "Second version", true)));

    // Second registration should overwrite the first
    let tool = registry.find("same").unwrap();
    assert_eq!(tool.description(), "Second version");
    assert!(tool.is_dangerous());
    assert_eq!(registry.list_all().len(), 1);
}
