<!-- Parent: ../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# magent

## Purpose

Core Rust CLI application providing multi-agent system for macOS automation. Contains the CLI entry point, agent orchestration, LLM integrations, tool system, and domain-specific modules.

## Key Files

| File             | Description                             |
| ---------------- | --------------------------------------- |
| `Cargo.toml`     | Rust project manifest with dependencies |
| `Cargo.lock`     | Dependency lock file                    |
| `README.md`      | Project documentation                   |
| `src/lib.rs`     | Library root - exports main modules     |
| `src/main.rs`    | Binary entry point                      |
| `src/cli.rs`     | Command-line argument parsing           |
| `src/config.rs`  | Configuration management                |
| `src/doctor.rs`  | System diagnostics command              |
| `src/history.rs` | Interaction history management          |

## Subdirectories

| Directory      | Purpose                                                                                     |
| -------------- | ------------------------------------------------------------------------------------------- |
| `src/agent/`   | Agent orchestration (planner, executor, formatter) (see `src/agent/AGENTS.md`)              |
| `src/llm/`     | LLM provider integrations (Claude, OpenAI) (see `src/llm/AGENTS.md`)                        |
| `src/tools/`   | Tool system (shell, applescript, confirm) (see `src/tools/AGENTS.md`)                       |
| `src/modules/` | Domain modules (troubleshoot, system_mgmt, performance, etc.) (see `src/modules/AGENTS.md`) |
| `tests/`       | Integration and unit tests (see `tests/AGENTS.md`)                                          |

## For AI Agents

### Working In This Directory

- This is a Cargo workspace root
- `cargo build` builds the CLI
- `cargo test` runs all tests
- `cargo clippy` for linting
- `cargo fmt` for formatting

### Build Requirements

- Rust stable toolchain
- `cargo` package manager

### Module Structure

The application follows a modular architecture:

1. **CLI** parses arguments and dispatches commands
2. **Agent** coordinates planning and execution
3. **LLM** handles AI provider communication
4. **Tools** provide execution capabilities
5. **Modules** contain domain-specific functionality

## Dependencies

### Internal

- `src/agent/` - Uses `src/llm/` for AI inference
- `src/agent/` - Uses `src/tools/` for execution
- `src/modules/` - Exposes tools used by agent

### External

- `clap` - CLI argument parsing
- `reqwest` - HTTP client for LLM APIs
- `serde`/`serde_json` - Serialization
- `tokio` - Async runtime
- `tracing` - Logging and diagnostics

<!-- MANUAL: -->
