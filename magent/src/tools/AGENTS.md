<!-- Parent: ../../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# tools

## Purpose

Tool system providing executable capabilities to agents: shell commands, AppleScript, and user confirmation.

## Key Files

| File             | Description                         |
| ---------------- | ----------------------------------- |
| `mod.rs`         | Tool registry and trait definitions |
| `shell.rs`       | Shell command execution tool        |
| `applescript.rs` | AppleScript execution tool          |
| `confirm.rs`     | User confirmation/prompt tool       |

## For AI Agents

### Working In This Directory

- Tools are registered in `mod.rs` and dispatched by name
- `shell.rs` executes bash/zsh commands with timeout support
- `applescript.rs` runs AppleScript for macOS automation
- `confirm.rs` requests user input/approval

### Safety

- Shell commands are sanitized and validated
- Path safety checks in `shell.rs` prevent directory traversal
- AppleScript requires accessibility permissions

<!-- MANUAL: -->
