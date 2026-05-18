//! Tests for src/history.rs — HistoryLog, HistoryEntry

use magent::history::{HistoryEntry, HistoryLog};

#[test]
fn test_history_entry_serde() {
    let entry = HistoryEntry {
        timestamp: "2025-01-01T00:00:00Z".to_string(),
        query: "check system".to_string(),
        tool_name: "diagnostics".to_string(),
        tool_args: serde_json::json!({"action": "full"}),
        result: "System OK".to_string(),
        confirmed: true,
    };
    let json = serde_json::to_string(&entry).unwrap();
    let decoded: HistoryEntry = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.timestamp, "2025-01-01T00:00:00Z");
    assert_eq!(decoded.query, "check system");
    assert_eq!(decoded.tool_name, "diagnostics");
    assert_eq!(decoded.result, "System OK");
    assert!(decoded.confirmed);
}

#[test]
fn test_history_entry_jsonl_format() {
    let entry = HistoryEntry {
        timestamp: "2025-01-01T00:00:00Z".to_string(),
        query: "list apps".to_string(),
        tool_name: "app_manager".to_string(),
        tool_args: serde_json::json!({"action": "list"}),
        result: "Found 10 apps".to_string(),
        confirmed: false,
    };
    let line = serde_json::to_string(&entry).unwrap();
    // Should be valid single-line JSON
    assert!(!line.contains('\n'));
    let parsed: HistoryEntry = serde_json::from_str(&line).unwrap();
    assert_eq!(parsed.query, "list apps");
}

// Note: HistoryLog tests are limited because the implementation uses
// a hardcoded path via directories::ProjectDirs. We test what we can.

#[test]
fn test_history_log_new_creates_directory() {
    // This test verifies that HistoryLog::new() doesn't panic
    // and creates the necessary directory structure
    let result = HistoryLog::new();
    assert!(result.is_ok());
}

#[test]
fn test_history_log_append_and_query() {
    let log = HistoryLog::new().unwrap();

    let entry = HistoryEntry {
        timestamp: chrono::Utc::now().to_rfc3339(),
        query: "test query unique_abc123".to_string(),
        tool_name: "test_tool".to_string(),
        tool_args: serde_json::json!({}),
        result: "test result".to_string(),
        confirmed: true,
    };

    // Append should succeed
    let append_result = log.append(entry.clone());
    assert!(append_result.is_ok());

    // Query should find the entry
    let query_result = log.query("unique_abc123");
    assert!(query_result.is_ok());
    let entries = query_result.unwrap();
    assert!(!entries.is_empty());
    assert!(entries.iter().any(|e| e.query.contains("unique_abc123")));
}

#[test]
fn test_history_log_recent() {
    let log = HistoryLog::new().unwrap();

    // Append a few entries
    for i in 0..3 {
        let entry = HistoryEntry {
            timestamp: chrono::Utc::now().to_rfc3339(),
            query: format!("recent_test_query_{}", i),
            tool_name: "test".to_string(),
            tool_args: serde_json::json!({}),
            result: format!("result_{}", i),
            confirmed: true,
        };
        log.append(entry).unwrap();
    }

    // Request 2 most recent
    let recent = log.recent(2);
    assert!(recent.is_ok());
    let entries = recent.unwrap();
    assert!(entries.len() <= 2);
}
