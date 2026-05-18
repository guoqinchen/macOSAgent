//! Shell command executor — wraps std::process::Command with unified output capture.
//!
//! Uses a dedicated join-handle thread for reliable timeout + process kill.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Default command execution timeout (30 seconds)
const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Output from a shell command execution
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CmdOutput {
    /// Standard output content
    pub stdout: String,
    /// Standard error content
    pub stderr: String,
    /// Exit code (0 = success)
    pub exit_code: i32,
    /// Whether the command timed out
    pub timed_out: bool,
}

impl CmdOutput {
    /// Whether the command succeeded (exit code 0 and not timed out)
    pub fn success(&self) -> bool {
        self.exit_code == 0 && !self.timed_out
    }
}

/// Shell executor — unified wrapper around std::process::Command
pub struct ShellExecutor;

impl ShellExecutor {
    /// Execute a command with arguments, capturing stdout/stderr/exit_code.
    /// Uses a dedicated timeout of 30 seconds.
    pub fn execute(cmd: &str, args: &[&str]) -> Result<CmdOutput> {
        Self::execute_with_timeout(cmd, args, Duration::from_secs(DEFAULT_TIMEOUT_SECS))
    }

    /// Execute a command with a custom timeout (with true timeout + process kill).
    ///
    /// Strategy: spawn child, wait in a thread, sleep in main thread for timeout,
    /// if timeout fires: kill child by PID, return timed-out result.
    pub fn execute_with_timeout(
        cmd: &str,
        args: &[&str],
        timeout: Duration,
    ) -> Result<CmdOutput> {
        let mut child = Command::new(cmd)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context(format!("Failed to spawn command: {} {:?}", cmd, args))?;

        let pid = child.id();

        // Channel to receive the wait result from the child thread
        let (tx, rx) = mpsc::channel();

        // Spawn thread to wait for the child
        let _handle = thread::spawn(move || {
            let result = child.wait_with_output();
            let _ = tx.send(result);
        });

        // Wait for either the child to finish or the timeout
        match rx.recv_timeout(timeout) {
            Ok(Ok(output)) => {
                // Child finished before timeout
                let exit_code = output.status.code().unwrap_or(-1);
                Ok(CmdOutput {
                    stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                    stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                    exit_code,
                    timed_out: false,
                })
            }
            Ok(Err(e)) => {
                // wait_with_output error
                Ok(CmdOutput {
                    stdout: String::new(),
                    stderr: format!("Process error: {}", e),
                    exit_code: e.raw_os_error().unwrap_or(-1),
                    timed_out: false,
                })
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Timeout — kill the process by PID
                let _ = Command::new("kill")
                    .arg("-9")
                    .arg(pid.to_string())
                    .output();
                Ok(CmdOutput {
                    stdout: String::new(),
                    stderr: format!(
                        "Command timed out after {:?} (PID {} killed)",
                        timeout, pid
                    ),
                    exit_code: -1,
                    timed_out: true,
                })
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                // Thread panicked (unlikely)
                Ok(CmdOutput {
                    stdout: String::new(),
                    stderr: "Wait thread disconnected unexpectedly".to_string(),
                    exit_code: -1,
                    timed_out: false,
                })
            }
        }
    }

    /// Execute a shell command string (using /bin/sh -c)
    pub fn execute_shell(command_str: &str) -> Result<CmdOutput> {
        Self::execute("/bin/sh", &["-c", command_str])
    }
}
