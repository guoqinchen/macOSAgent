//! Tests for ShellExecutor timeout behavior

use std::time::Duration;

#[test]
fn test_shell_execute_with_short_timeout_kills_slow_command() {
    use magent::tools::shell::ShellExecutor;

    // `sleep 10` should be killed after 500ms timeout
    let result = ShellExecutor::execute_with_timeout("sleep", &["10"], Duration::from_millis(500));

    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.timed_out, "Slow command should be timed out");
    assert!(
        output.stderr.contains("timed out") || output.stderr.contains("killed"),
        "Error message should mention timeout/kill"
    );
    assert_eq!(output.exit_code, -1, "Exit code should be -1 on timeout");
}

#[test]
fn test_shell_execute_fast_command_no_timeout() {
    use magent::tools::shell::ShellExecutor;

    // `echo` should complete before timeout
    let result = ShellExecutor::execute_with_timeout("echo", &["hello"], Duration::from_secs(5));

    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.timed_out, "Fast command should not timeout");
    assert!(output.success(), "Fast command should succeed");
    assert_eq!(output.exit_code, 0);
}
