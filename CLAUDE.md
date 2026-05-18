# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**magent** is an AI-powered macOS system management CLI agent built in Rust. It uses natural language to operate and manage macOS systems through LLM-powered agents.

- **Repository**: macOS Agent monorepo with Rust CLI (`magent/`)
- **Language**: Rust (edition 2021, MSRV 1.75)
- **LLM Backends**: OpenAI Function Calling + Claude Tool Use

---

## Agent Skills

### Issue tracker

GitHub Issues for the magent project (using `gh` CLI). See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout: one `CONTEXT.md` + `docs/adr/` at the repository root. See `docs/agents/domain.md`.

---

## Development Commands

```bash
# Build
cd magent && cargo build --release

# Run tests
cargo test

# Run specific test
cargo test test_shell

# Lint
cargo clippy

# Format
cargo fmt

# Run the CLI
cargo run -- "检查系统健康状况"
```

---

## Architecture

### Agent Loop

The core architecture follows an **Agent Loop** pattern:

```
User Query → Planner (LLM) → Tool Calls → Executor → Response → User
```

- `src/agent/planner.rs` — Builds system prompt, generates tool call plans via LLM
- `src/agent/executor.rs` — Executes tools and handles results
- `src/agent/formatter.rs` — Formats output for display

### Module System

Domain-specific functionality lives in `src/modules/`:

| Module          | Purpose                                      |
| --------------- | -------------------------------------------- |
| `troubleshoot/` | Diagnostics, log analysis, repair            |
| `system_mgmt/`  | Process management, permissions              |
| `performance/`  | Memory cleanup, disk analysis, startup items |
| `system_usage/` | File operations, app management              |
| `toolchain/`    | Homebrew, dev environment, CLI tools         |

Each module registers tools via `ModuleRegistry` in `src/modules/mod.rs`.

### LLM Integration

`src/llm/` provides a unified interface for multiple LLM providers:

- `src/llm/types.rs` — Shared `Message`, `Response`, `ToolCall` types
- `src/llm/claude.rs` — Claude API (Tool Use)
- `src/llm/openai.rs` — OpenAI API (Function Calling)

### Tool System

`src/tools/` provides executable capabilities:

- `shell.rs` — Shell command execution with path safety validation
- `applescript.rs` — AppleScript execution for macOS automation
- `confirm.rs` — User confirmation prompts

---

## Coding Guidelines

### Karpathy Guidelines (High Priority)

1. **Think Before Coding** — Surface tradeoffs, state assumptions, ask when unclear
2. **Simplicity First** — Minimum code that solves the problem, no speculative features
3. **Surgical Changes** — Touch only what you must; don't "improve" adjacent code
4. **Goal-Driven Execution** — Define verifiable success criteria before implementing

### Project Conventions

- Maximum Agent Loop iterations: `MAX_ITERATIONS = 10` (in `src/agent/mod.rs`)
- Tool results are logged to `~/.magent/history.jsonl`
- All dangerous operations (file delete, process kill) require user confirmation via `confirm` tool
- Path validation in shell tool prevents directory traversal attacks

---

## Key Files

| File                    | Purpose                                 |
| ----------------------- | --------------------------------------- |
| `magent/src/lib.rs`     | Library root, exports all modules       |
| `magent/src/main.rs`    | Binary entry point                      |
| `magent/src/cli.rs`     | CLI argument parsing (clap)             |
| `magent/src/config.rs`  | App config from `~/.magent/config.toml` |
| `magent/src/history.rs` | History log management                  |
| `magent/src/doctor.rs`  | System diagnostics command              |

---

## Safety Requirements

- Shell commands MUST be validated for path safety before execution
- All dangerous operations MUST go through the `confirm` tool
- API keys are read from environment variables, never hardcoded
- `cargo test test_path_safety` validates path traversal prevention

---

## Design System (for landing page work)

When working on `index.html` or related web assets:

- Dark-first theme (`--color-bg-base: #0A0A0B`)
- Accent colors: Cyan (`#00C9FF`) + Purple (`#7B61FF`)
- Font: Inter (body) + JetBrains Mono (code)
- See `DESIGN.md` for complete design tokens
