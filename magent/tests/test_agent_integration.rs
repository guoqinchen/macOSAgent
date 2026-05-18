//! Integration tests for Agent Loop behavior
//!
//! Note: Testing the full Agent Loop requires a mock LLM client that can be
//! injected into Agent. Currently tested via test_critical_logic.rs (boundary
//! conditions). This file contains structural tests.

use magent::agent::formatter::format_output;
use magent::cli::CliOptions;

/// Test: format_output produces JSON when json flag is set
#[test]
fn test_format_output_json_mode() {
    let content = "测试内容";
    let opts = CliOptions {
        json: true,
        yes: false,
        limit: None,
    };
    let output = format_output(content, &opts);
    // JSON mode should produce valid JSON
    assert!(serde_json::from_str::<serde_json::Value>(&output).is_ok());
}

/// Test: format_output produces friendly text by default
#[test]
fn test_format_output_friendly_mode() {
    let content = "测试内容";
    let opts = CliOptions {
        json: false,
        yes: false,
        limit: None,
    };
    let output = format_output(content, &opts);
    assert!(output.contains("测试内容"));
}

/// Test: CliOptions defaults are sensible
#[test]
fn test_cli_options_default() {
    let opts = CliOptions::default();
    assert!(!opts.json, "Default should be friendly (not JSON) output");
    assert!(
        !opts.yes,
        "Default should require confirmation for dangerous ops"
    );
    assert!(opts.limit.is_none(), "Default limit should be None");
}

/// Test: Agent config validation blocks missing API keys
#[test]
fn test_config_validate_blocks_missing_openai_key() {
    use magent::config::{AppConfig, LlmProvider};

    let mut config = AppConfig::default();
    config.llm_provider = LlmProvider::OpenAI;
    config.openai_api_key = None;

    // Without env var, validation should fail
    std::env::remove_var("OPENAI_API_KEY");
    let result = config.validate();
    assert!(result.is_err(), "Should fail without OpenAI key");
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("API Key") || err.contains("magent init"),
        "Error should mention API Key or init: {}",
        err
    );
}
