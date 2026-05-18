//! AppleScript executor — wraps osascript for running AppleScript commands

use anyhow::{Context, Result};
use std::process::{Command, Stdio};

use super::shell::CmdOutput;

/// AppleScript executor — wraps macOS `osascript` command
pub struct AppleScriptExecutor;

impl AppleScriptExecutor {
    /// Execute an AppleScript snippet and return the output
    pub fn execute(script: &str) -> Result<CmdOutput> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn osascript")?
            .wait_with_output()
            .context("Failed to wait for osascript output")?;

        let exit_code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        Ok(CmdOutput {
            stdout,
            stderr,
            exit_code,
            timed_out: false,
        })
    }

    /// Execute an AppleScript file (.scpt)
    pub fn execute_file(path: &str) -> Result<CmdOutput> {
        let output = Command::new("osascript")
            .arg(path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn osascript for file")?
            .wait_with_output()
            .context("Failed to wait for osascript file output")?;

        let exit_code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        Ok(CmdOutput {
            stdout,
            stderr,
            exit_code,
            timed_out: false,
        })
    }

    /// Execute a JavaScript for Automation (JXA) script
    pub fn execute_jxa(script: &str) -> Result<CmdOutput> {
        let output = Command::new("osascript")
            .arg("-l")
            .arg("JavaScript")
            .arg("-e")
            .arg(script)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn osascript for JXA")?
            .wait_with_output()
            .context("Failed to wait for JXA output")?;

        let exit_code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        Ok(CmdOutput {
            stdout,
            stderr,
            exit_code,
            timed_out: false,
        })
    }
}
