//! Tests for src/tools/shell.rs — ShellExecutor, CmdOutput

use magent::tools::shell::{CmdOutput, ShellExecutor};

#[test]
fn test_cmd_output_success() {
    let output = CmdOutput {
        stdout: "hello".to_string(),
        stderr: String::new(),
        exit_code: 0,
        timed_out: false,
    };
    assert!(output.success());
}

#[test]
fn test_cmd_output_failure_exit_code() {
    let output = CmdOutput {
        stdout: String::new(),
        stderr: "error".to_string(),
        exit_code: 1,
        timed_out: false,
    };
    assert!(!output.success());
}

#[test]
fn test_cmd_output_timed_out() {
    let output = CmdOutput {
        stdout: String::new(),
        stderr: "Command timed out".to_string(),
        exit_code: -1,
        timed_out: true,
    };
    assert!(!output.success());
}

#[test]
fn test_shell_execute_echo() {
    let result = ShellExecutor::execute("echo", &["hello world"]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.success());
    assert!(output.stdout.contains("hello world"));
}

#[test]
fn test_shell_execute_true() {
    let result = ShellExecutor::execute("true", &[]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.success());
}

#[test]
fn test_shell_execute_false() {
    let result = ShellExecutor::execute("false", &[]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.success());
    assert_ne!(output.exit_code, 0);
}

#[test]
fn test_shell_execute_nonexistent_command() {
    let result = ShellExecutor::execute("nonexistent_command_xyz", &[]);
    assert!(result.is_err());
}

#[test]
fn test_shell_execute_with_args() {
    let result = ShellExecutor::execute("printf", &["%s", "test"]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.success());
    assert!(output.stdout.contains("test"));
}

#[test]
fn test_shell_execute_shell_string() {
    let result = ShellExecutor::execute_shell("echo 'hello from shell'");
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.success());
    assert!(output.stdout.contains("hello from shell"));
}

#[test]
fn test_shell_execute_pwd() {
    let result = ShellExecutor::execute("pwd", &[]);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.success());
    assert!(!output.stdout.trim().is_empty());
}

#[test]
fn test_cmd_output_serde_roundtrip() {
    let output = CmdOutput {
        stdout: "out".to_string(),
        stderr: "err".to_string(),
        exit_code: 42,
        timed_out: true,
    };
    let json = serde_json::to_string(&output).unwrap();
    let decoded: CmdOutput = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.stdout, "out");
    assert_eq!(decoded.stderr, "err");
    assert_eq!(decoded.exit_code, 42);
    assert!(decoded.timed_out);
}
