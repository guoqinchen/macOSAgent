//! Tests for src/config.rs — AppConfig, LlmProvider, OutputFormat, etc.

use magent::config::*;
use tempfile::TempDir;

#[test]
fn test_default_config() {
    let config = AppConfig::default();
    assert_eq!(config.llm_provider, LlmProvider::OpenAI);
    assert!(config.openai_api_key.is_none());
    assert!(config.anthropic_api_key.is_none());
    assert_eq!(config.openai_model, "gpt-4o");
    assert_eq!(config.anthropic_model, "claude-sonnet-4-20250514");
    assert_eq!(config.default_format, OutputFormat::Friendly);
}

#[test]
fn test_llm_provider_display() {
    assert_eq!(LlmProvider::OpenAI.to_string(), "openai");
    assert_eq!(LlmProvider::Claude.to_string(), "claude");
}

#[test]
fn test_llm_provider_serde() {
    let json = serde_json::to_string(&LlmProvider::OpenAI).unwrap();
    assert!(json.contains("openai"));

    let json = serde_json::to_string(&LlmProvider::Claude).unwrap();
    assert!(json.contains("claude"));
}

#[test]
fn test_output_format_default() {
    assert_eq!(OutputFormat::default(), OutputFormat::Friendly);
}

#[test]
fn test_output_format_serde() {
    let json = serde_json::to_string(&OutputFormat::Friendly).unwrap();
    assert!(json.contains("friendly"));
    let json = serde_json::to_string(&OutputFormat::Json).unwrap();
    assert!(json.contains("json"));
}

#[test]
fn test_config_save_and_load() {
    let tmp_dir = TempDir::new().unwrap();
    let config_path = tmp_dir.path().join("config.toml");

    // Manually create a config and serialize
    let mut config = AppConfig::default();
    config.openai_api_key = Some("sk-test-key-12345678".to_string());
    config.llm_provider = LlmProvider::Claude;

    let toml_str = toml::to_string_pretty(&config).unwrap();
    std::fs::write(&config_path, &toml_str).unwrap();

    // Load it back
    let loaded: AppConfig =
        toml::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();
    assert_eq!(loaded.llm_provider, LlmProvider::Claude);
    assert_eq!(
        loaded.openai_api_key,
        Some("sk-test-key-12345678".to_string())
    );
    assert_eq!(loaded.openai_model, "gpt-4o");
    assert_eq!(loaded.anthropic_model, "claude-sonnet-4-20250514");
}

#[test]
fn test_effective_openai_key_env_overrides_config() {
    let mut config = AppConfig::default();
    config.openai_api_key = Some("config-key".to_string());

    // Without env var, should return config key
    // Note: This test may pick up existing env vars, so we test the priority logic
    let effective = config.effective_openai_key();
    // If OPENAI_API_KEY is set in the environment, it will be returned;
    // otherwise the config key will be returned
    if std::env::var("OPENAI_API_KEY").is_ok() {
        assert_eq!(effective, std::env::var("OPENAI_API_KEY").ok());
    } else {
        assert_eq!(effective, Some("config-key".to_string()));
    }
}

#[test]
fn test_effective_anthropic_key_with_config() {
    let mut config = AppConfig::default();
    config.anthropic_api_key = Some("sk-ant-config".to_string());

    // If ANTHROPIC_API_KEY env is not set, should fall back to config
    if std::env::var("ANTHROPIC_API_KEY").is_err() {
        assert_eq!(
            config.effective_anthropic_key(),
            Some("sk-ant-config".to_string())
        );
    }
}

#[test]
fn test_validate_openai_no_key_fails() {
    let mut config = AppConfig::default();
    config.llm_provider = LlmProvider::OpenAI;
    config.openai_api_key = None;
    // Clear env var for this test
    std::env::remove_var("OPENAI_API_KEY");
    let result = config.validate();
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("API Key") || err.contains("API key") || err.contains("magent init"),
        "Error should mention API Key or init: {}",
        err
    );
}

#[test]
fn test_validate_claude_no_key_fails() {
    let mut config = AppConfig::default();
    config.llm_provider = LlmProvider::Claude;
    config.anthropic_api_key = None;
    std::env::remove_var("ANTHROPIC_API_KEY");
    let result = config.validate();
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("API Key") || err.contains("API key") || err.contains("magent init"),
        "Error should mention API Key or init: {}",
        err
    );
}

#[test]
fn test_validate_openai_with_key_succeeds() {
    let mut config = AppConfig::default();
    config.llm_provider = LlmProvider::OpenAI;
    config.openai_api_key = Some("sk-test".to_string());
    std::env::remove_var("OPENAI_API_KEY");
    let result = config.validate();
    assert!(result.is_ok());
}

#[test]
fn test_validate_claude_with_key_succeeds() {
    let mut config = AppConfig::default();
    config.llm_provider = LlmProvider::Claude;
    config.anthropic_api_key = Some("sk-ant-test".to_string());
    std::env::remove_var("ANTHROPIC_API_KEY");
    let result = config.validate();
    assert!(result.is_ok());
}

#[test]
fn test_config_toml_roundtrip() {
    let mut config = AppConfig::default();
    config.openai_api_key = Some("sk-abc".to_string());
    config.anthropic_api_key = Some("sk-ant-def".to_string());
    config.llm_provider = LlmProvider::Claude;

    let toml_str = toml::to_string_pretty(&config).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();

    assert_eq!(parsed.llm_provider, config.llm_provider);
    assert_eq!(parsed.openai_api_key, config.openai_api_key);
    assert_eq!(parsed.anthropic_api_key, config.anthropic_api_key);
    assert_eq!(parsed.openai_model, config.openai_model);
    assert_eq!(parsed.anthropic_model, config.anthropic_model);
    assert_eq!(parsed.default_format, config.default_format);
}

#[test]
fn test_config_skip_serializing_none() {
    let config = AppConfig::default();
    let toml_str = toml::to_string_pretty(&config).unwrap();
    // None fields should not appear in the TOML output
    assert!(!toml_str.contains("openai_api_key"));
    assert!(!toml_str.contains("anthropic_api_key"));
}
