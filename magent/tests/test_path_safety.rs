//! Integration tests for path safety checks and tool registration

/// Test: file_ops tool is registered in ModuleRegistry
#[test]
fn test_file_ops_tool_registered() {
    use magent::modules::ModuleRegistry;

    let registry = ModuleRegistry::new_with_defaults();
    let tools = registry.tools();
    let names: Vec<_> = tools.iter().map(|t| t.name()).collect();
    assert!(
        names.contains(&"file_ops"),
        "file_ops tool should be registered"
    );
}

/// Test: all dangerous tools are marked as dangerous
#[test]
fn test_dangerous_tools_are_marked() {
    use magent::modules::ModuleRegistry;

    let registry = ModuleRegistry::new_with_defaults();
    let dangerous_tools = ["file_ops", "process", "app_manager", "repair"];

    for name in dangerous_tools {
        let tool = registry.find_tool(name);
        assert!(tool.is_some(), "Tool {} should exist", name);
        assert!(
            tool.unwrap().is_dangerous(),
            "Tool {} should be marked as dangerous",
            name
        );
    }
}

/// Test: file_ops tool can be found and has correct schema
#[test]
fn test_file_ops_tool_schema() {
    use magent::modules::ModuleRegistry;
    use serde_json::json;

    let registry = ModuleRegistry::new_with_defaults();
    let tool = registry
        .find_tool("file_ops")
        .expect("file_ops should exist");
    let schema = tool.parameters_schema();

    // Should have "action" parameter with enum
    assert_eq!(schema.pointer("/type").unwrap().as_str().unwrap(), "object");
    let actions = schema
        .pointer("/properties/action/enum")
        .unwrap()
        .as_array()
        .unwrap();
    assert!(actions.iter().any(|v| v.as_str().unwrap() == "delete"));
}

/// Test: delete action is blocked for root path via tool execution
#[test]
fn test_file_ops_delete_blocks_root_via_registry() {
    use magent::modules::ModuleRegistry;
    use serde_json::json;

    let registry = ModuleRegistry::new_with_defaults();
    let tool = registry
        .find_tool("file_ops")
        .expect("file_ops should exist");

    // Try to delete root — the tool's execute should handle the path check
    let args = json!({
        "action": "delete",
        "path": "/"
    });

    // This will fail at the tool level, not the trait level
    let result = tool.execute(&args);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(
        output.is_error,
        "Deleting / should be blocked: {}",
        output.content
    );
}

/// Test: repair tool is dangerous and has correct schema
#[test]
fn test_repair_tool_schema() {
    use magent::modules::ModuleRegistry;
    use serde_json::json;

    let registry = ModuleRegistry::new_with_defaults();
    let tool = registry.find_tool("repair").expect("repair should exist");

    assert!(tool.is_dangerous(), "repair tool should be dangerous");
    let schema = tool.parameters_schema();
    let actions = schema
        .pointer("/properties/action/enum")
        .unwrap()
        .as_array()
        .unwrap();
    assert!(actions.iter().any(|v| v.as_str().unwrap() == "execute"));
}
