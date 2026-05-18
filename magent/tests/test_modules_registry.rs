//! Tests for src/modules/mod.rs — Module trait, ModuleRegistry, tool aggregation

use magent::modules::ModuleRegistry;

#[test]
fn test_module_registry_new_with_defaults() {
    let registry = ModuleRegistry::new_with_defaults();

    // Should have 6 modules: system_usage, system_mgmt, troubleshoot, performance, security, toolchain
    let modules = registry.all_modules();
    assert_eq!(modules.len(), 6);

    let module_names: Vec<&str> = modules.iter().map(|m| m.name()).collect();
    assert!(module_names.contains(&"system_usage"));
    assert!(module_names.contains(&"system_mgmt"));
    assert!(module_names.contains(&"troubleshoot"));
    assert!(module_names.contains(&"performance"));
    assert!(module_names.contains(&"security"));
    assert!(module_names.contains(&"toolchain"));
}

#[test]
fn test_module_registry_default_tools_registered() {
    let registry = ModuleRegistry::new_with_defaults();

    // Should have 17 tools total:
    // 2 (system_usage) + 2 (system_mgmt) + 3 (troubleshoot) + 3 (performance) + 4 (security) + 3 (toolchain)
    let schemas = registry.all_tool_schemas();
    assert_eq!(schemas.len(), 17);

    let tool_names: Vec<&str> = schemas.iter().map(|s| s.name.as_str()).collect();
    // system_usage
    assert!(tool_names.contains(&"app_manager"));
    assert!(tool_names.contains(&"file_ops"));
    // system_mgmt
    assert!(tool_names.contains(&"process"));
    assert!(tool_names.contains(&"permissions"));
    // troubleshoot
    assert!(tool_names.contains(&"log_analyzer"));
    assert!(tool_names.contains(&"diagnostics"));
    assert!(tool_names.contains(&"repair"));
    // performance
    assert!(tool_names.contains(&"mem_clean"));
    assert!(tool_names.contains(&"disk_analyze"));
    assert!(tool_names.contains(&"startup"));
    // security
    assert!(tool_names.contains(&"privacy_audit"));
    assert!(tool_names.contains(&"firewall"));
    assert!(tool_names.contains(&"security_events"));
    assert!(tool_names.contains(&"file_vault"));
    // toolchain
    assert!(tool_names.contains(&"brew"));
    assert!(tool_names.contains(&"dev_env"));
    assert!(tool_names.contains(&"cli_tools"));
}

#[test]
fn test_module_registry_find_tool() {
    let registry = ModuleRegistry::new_with_defaults();

    // Should find known tools
    assert!(registry.find_tool("app_manager").is_some());
    assert!(registry.find_tool("file_ops").is_some());
    assert!(registry.find_tool("process").is_some());
    assert!(registry.find_tool("permissions").is_some());
    assert!(registry.find_tool("log_analyzer").is_some());
    assert!(registry.find_tool("diagnostics").is_some());
    assert!(registry.find_tool("repair").is_some());

    // Should not find unknown tools
    assert!(registry.find_tool("nonexistent").is_none());
    assert!(registry.find_tool("shell").is_none());
}

#[test]
fn test_module_registry_find_tool_properties() {
    let registry = ModuleRegistry::new_with_defaults();

    // Check dangerous tools
    let app_manager = registry.find_tool("app_manager").unwrap();
    assert!(app_manager.is_dangerous());

    let file_ops = registry.find_tool("file_ops").unwrap();
    assert!(file_ops.is_dangerous());

    let process = registry.find_tool("process").unwrap();
    assert!(process.is_dangerous());

    let permissions = registry.find_tool("permissions").unwrap();
    assert!(!permissions.is_dangerous());

    let repair = registry.find_tool("repair").unwrap();
    assert!(repair.is_dangerous());
}

#[test]
fn test_module_registry_tool_schemas_structure() {
    let registry = ModuleRegistry::new_with_defaults();
    let schemas = registry.all_tool_schemas();

    for schema in &schemas {
        // Every tool should have a name
        assert!(!schema.name.is_empty(), "Tool name should not be empty");
        // Every tool should have a description
        assert!(
            !schema.description.is_empty(),
            "Tool description should not be empty"
        );
        // Every tool should have a valid JSON Schema for parameters
        assert!(
            schema.parameters.is_object(),
            "Tool parameters should be a JSON object"
        );
        // Parameters should have a "type" field set to "object"
        assert_eq!(
            schema.parameters.get("type").and_then(|v| v.as_str()),
            Some("object"),
            "Tool '{}' parameters should have type=object",
            schema.name
        );
    }
}

#[test]
fn test_module_registry_default_trait() {
    let registry = ModuleRegistry::default();
    let modules = registry.all_modules();
    assert_eq!(modules.len(), 6);
}

#[test]
fn test_module_descriptions_not_empty() {
    let registry = ModuleRegistry::new_with_defaults();
    for module in registry.all_modules() {
        assert!(
            !module.description().is_empty(),
            "Module '{}' should have a non-empty description",
            module.name()
        );
    }
}

#[test]
fn test_tool_execute_with_valid_action() {
    let registry = ModuleRegistry::new_with_defaults();

    // Test diagnostics tool with "full" action
    let diagnostics = registry.find_tool("diagnostics").unwrap();
    let result = diagnostics.execute(&serde_json::json!({"action": "full"}));
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.is_error);
}

#[test]
fn test_tool_execute_repair_list() {
    let registry = ModuleRegistry::new_with_defaults();

    let repair = registry.find_tool("repair").unwrap();
    let result = repair.execute(&serde_json::json!({"action": "list"}));
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.is_error);
    assert!(output.content.contains("修复操作"));
}

#[test]
fn test_tool_execute_unknown_action() {
    let registry = ModuleRegistry::new_with_defaults();

    let repair = registry.find_tool("repair").unwrap();
    let result = repair.execute(&serde_json::json!({"action": "nonexistent_action"}));
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.is_error);
}
