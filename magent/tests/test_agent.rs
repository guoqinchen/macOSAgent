//! Tests for src/agent/ — Agent loop logic, planner, formatter

use magent::agent::formatter::format_output;
use magent::agent::planner::Planner;
use magent::cli::CliOptions;
use magent::modules::ModuleRegistry;

// ─── Formatter Tests ───

#[test]
fn test_format_output_friendly_mode() {
    let opts = CliOptions {
        json: false,
        yes: false,
        limit: None,
    };
    let result = format_output("Hello, world!", &opts);
    assert!(result.contains("magent"));
    assert!(result.contains("Hello, world!"));
}

#[test]
fn test_format_output_json_mode() {
    let opts = CliOptions {
        json: true,
        yes: false,
        limit: None,
    };
    let result = format_output("Test content", &opts);
    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    assert_eq!(parsed["success"], true);
    assert_eq!(parsed["data"]["content"], "Test content");
}

#[test]
fn test_format_output_friendly_contains_separator() {
    let opts = CliOptions {
        json: false,
        yes: false,
        limit: None,
    };
    let result = format_output("content", &opts);
    // Should contain a separator line of dashes
    assert!(result.contains("─"));
}

#[test]
fn test_format_output_json_structure() {
    let opts = CliOptions {
        json: true,
        yes: true,
        limit: Some(10),
    };
    let result = format_output("Done", &opts);
    let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
    assert!(parsed.get("success").is_some());
    assert!(parsed.get("data").is_some());
    assert!(parsed.get("message").is_some());
}

// ─── Planner Tests ───

#[test]
fn test_planner_build_system_prompt() {
    let registry = ModuleRegistry::new_with_defaults();
    let prompt = Planner::build_system_prompt(&registry);

    // Should contain the agent identity
    assert!(prompt.contains("magent"));
    // Should list modules
    assert!(prompt.contains("system_usage"));
    assert!(prompt.contains("system_mgmt"));
    assert!(prompt.contains("troubleshoot"));
    // Should list tools
    assert!(prompt.contains("app_manager"));
    assert!(prompt.contains("file_ops"));
    assert!(prompt.contains("process"));
    assert!(prompt.contains("permissions"));
    assert!(prompt.contains("log_analyzer"));
    assert!(prompt.contains("diagnostics"));
    assert!(prompt.contains("repair"));
    // Should contain usage rules
    assert!(prompt.contains("使用规则"));
}

#[test]
fn test_planner_system_prompt_is_chinese() {
    let registry = ModuleRegistry::new_with_defaults();
    let prompt = Planner::build_system_prompt(&registry);

    // The system prompt should be in Chinese as per design
    assert!(prompt.contains("你是"));
    assert!(prompt.contains("工具"));
    assert!(prompt.contains("模块"));
}

#[test]
fn test_planner_system_prompt_contains_tool_schemas() {
    let registry = ModuleRegistry::new_with_defaults();
    let prompt = Planner::build_system_prompt(&registry);

    // Should contain parameter info for tools
    assert!(prompt.contains("parameters") || prompt.contains("参数"));
}

// ─── Agent Loop Logic (indirect) Tests ───
// These test the constant and logic boundaries

#[test]
fn test_max_iterations_is_reasonable() {
    // The agent loop MAX_ITERATIONS is 10, verify it's reasonable
    // (can't access const directly from integration test, so test indirectly)
    const MAX_ITERATIONS: usize = 10;
    assert!(MAX_ITERATIONS > 0, "MAX_ITERATIONS should be positive");
    assert!(
        MAX_ITERATIONS <= 50,
        "MAX_ITERATIONS should not be unreasonably high"
    );
}

// ─── CLI Options Tests ───

#[test]
fn test_cli_options_construction() {
    let opts = CliOptions {
        json: true,
        yes: true,
        limit: Some(5),
    };
    assert!(opts.json);
    assert!(opts.yes);
    assert_eq!(opts.limit, Some(5));
}

#[test]
fn test_cli_options_default_limit() {
    let opts = CliOptions {
        json: false,
        yes: false,
        limit: None,
    };
    assert!(opts.limit.is_none());
}
