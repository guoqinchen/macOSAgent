//! Integration tests for magent CLI commands

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_magent_help() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("AI-powered macOS system management agent"))
        .stdout(predicate::str::contains("init"))
        .stdout(predicate::str::contains("doctor"))
        .stdout(predicate::str::contains("config"))
        .stdout(predicate::str::contains("history"));
}

#[test]
fn test_magent_version() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_magent_no_args() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Usage"));
}

#[test]
fn test_magent_doctor() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("magent Doctor"))
        .stdout(predicate::str::contains("Rust"))
        .stdout(predicate::str::contains("macOS"))
        .stdout(predicate::str::contains("Homebrew"));
}

#[test]
fn test_magent_help_init() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.arg("init")
        .arg("--help")
        .assert()
        .success();
}

#[test]
fn test_magent_config_no_list() {
    let mut cmd = Command::cargo_bin("magent").unwrap();
    cmd.arg("config")
        .assert()
        .success()
        .stdout(predicate::str::contains("LLM Provider"));
}
