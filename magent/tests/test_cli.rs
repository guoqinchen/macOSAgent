//! Tests for src/cli.rs — CLI parsing and command definitions

use clap::Parser;
use magent::cli::{Cli, Commands};

#[test]
fn test_cli_parse_query_only() {
    let cli = Cli::try_parse_from(["magent", "check system health"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert_eq!(cli.query, Some("check system health".to_string()));
    assert!(!cli.json);
    assert!(!cli.yes);
    assert!(cli.limit.is_none());
    assert!(cli.command.is_none());
}

#[test]
fn test_cli_parse_json_flag() {
    let cli = Cli::try_parse_from(["magent", "--json", "query"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.json);
}

#[test]
fn test_cli_parse_yes_flag() {
    let cli = Cli::try_parse_from(["magent", "--yes", "query"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.yes);
}

#[test]
fn test_cli_parse_limit_flag() {
    let cli = Cli::try_parse_from(["magent", "--limit", "5", "query"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert_eq!(cli.limit, Some(5));
}

#[test]
fn test_cli_parse_init_command() {
    let cli = Cli::try_parse_from(["magent", "init"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(matches!(cli.command, Some(Commands::Init)));
}

#[test]
fn test_cli_parse_doctor_command() {
    let cli = Cli::try_parse_from(["magent", "doctor"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(matches!(cli.command, Some(Commands::Doctor)));
}

#[test]
fn test_cli_parse_config_command_with_list() {
    let cli = Cli::try_parse_from(["magent", "config", "--list"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(matches!(cli.command, Some(Commands::Config { list: true })));
}

#[test]
fn test_cli_parse_config_command_without_list() {
    let cli = Cli::try_parse_from(["magent", "config"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(matches!(
        cli.command,
        Some(Commands::Config { list: false })
    ));
}

#[test]
fn test_cli_parse_history_command_default_limit() {
    let cli = Cli::try_parse_from(["magent", "history"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    match cli.command {
        Some(Commands::History { limit, filter }) => {
            assert_eq!(limit, 20);
            assert!(filter.is_none());
        }
        _ => panic!("Expected History command"),
    }
}

#[test]
fn test_cli_parse_history_with_options() {
    let cli = Cli::try_parse_from(["magent", "history", "--limit", "50", "--filter", "shell"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    match cli.command {
        Some(Commands::History { limit, filter }) => {
            assert_eq!(limit, 50);
            assert_eq!(filter, Some("shell".to_string()));
        }
        _ => panic!("Expected History command"),
    }
}

#[test]
fn test_cli_parse_no_args() {
    let cli = Cli::try_parse_from(["magent"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.query.is_none());
    assert!(cli.command.is_none());
}

#[test]
fn test_cli_parse_version() {
    let cli = Cli::try_parse_from(["magent", "--version"]);
    // --version causes early exit, so try_parse_from may return an error
    // but it should be a DisplayVersion error, not a parse error
    assert!(cli.is_err()); // clap exits with version info
}

#[test]
fn test_cli_parse_combined_flags() {
    let cli = Cli::try_parse_from(["magent", "--json", "--yes", "--limit", "10", "check disk"]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.json);
    assert!(cli.yes);
    assert_eq!(cli.limit, Some(10));
    assert_eq!(cli.query, Some("check disk".to_string()));
}
