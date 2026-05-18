<!-- Parent: ../../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# modules

## Purpose

Domain-specific functional modules providing macOS system capabilities: troubleshooting, system management, performance, usage monitoring, and toolchain management.

## Subdirectories

| Directory       | Purpose                                                         |
| --------------- | --------------------------------------------------------------- |
| `troubleshoot/` | Diagnostics and repair (see `troubleshoot/AGENTS.md`)           |
| `system_mgmt/`  | Process and permission management (see `system_mgmt/AGENTS.md`) |
| `performance/`  | Startup, memory, disk analysis (see `performance/AGENTS.md`)    |
| `system_usage/` | File operations, app management (see `system_usage/AGENTS.md`)  |
| `toolchain/`    | Dev environment, brew, CLI tools (see `toolchain/AGENTS.md`)    |

## For AI Agents

### Working In This Directory

- Each module is self-contained with its own `mod.rs`
- Modules expose tools registered via the tool system
- Module selection is configured in `Cargo.toml` features

### Module Structure

Each module follows the pattern:

- `mod.rs` - Module entry point, exports submodules
- `*.rs` - Functional implementation files

<!-- MANUAL: -->
