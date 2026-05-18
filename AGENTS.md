# macOS Agent

## Purpose

A multi-agent system for macOS automation built in Rust. The `magent` CLI tool orchestrates LLM-powered agents that perform system troubleshooting, management, and optimization tasks on macOS.

## Key Files

| File           | Description                              |
| -------------- | ---------------------------------------- |
| `README.md`    | Project overview and quick start         |
| `DESIGN.md`    | System architecture and design decisions |
| `PRD.md`       | Product requirements document            |
| `CHANGELOG.md` | Version history and changes              |
| `LICENSE`      | Apache 2.0 license                       |
| `index.html`   | Landing page                             |
| `.gitignore`   | Git ignore patterns                      |

## Subdirectories

| Directory     | Purpose                                                      |
| ------------- | ------------------------------------------------------------ |
| `magent/`     | Main Rust CLI application                                   |
| `docs/`       | System design and API documentation                         |
| `examples/`   | Usage examples and sample configs                            |
| `scripts/`    | Installation and setup scripts                              |
| `.omc/`       | OMC orchestration state and session data                    |
| `.workbuddy/` | WorkBuddy memory and session storage                        |

## For AI Agents

### Working In This Directory

- Main development happens in `magent/` - Rust CLI project
- `magent/` uses Cargo for dependency management
- Run `cargo build` and `cargo test` from within `magent/`
- Documentation lives in `docs/` and `*.md` files at root

### Project Type

This is a Rust workspace with a single crate `magent`

### Common Patterns

- Semantic versioning (v0.1.0, v0.2.0, etc.)
- Modular architecture with plugins in `modules/`
- LLM integration via `llm/` module (Claude + OpenAI)
- Tool execution via `tools/` module

## Coding Guidelines

### Karpathy Guidelines

Follow these principles to reduce common LLM coding mistakes:

1. **Think Before Coding** — Don't assume. Surface tradeoffs explicitly. If multiple interpretations exist, present them. If simpler approach exists, say so.

2. **Simplicity First** — Minimum code that solves the problem. No speculative features, abstractions for single-use code, or "flexibility" not requested. If 200 lines could be 50, rewrite.

3. **Surgical Changes** — Touch only what you must. Don't "improve" adjacent code, comments, or formatting. Match existing style. Every changed line traces directly to the user's request.

4. **Goal-Driven Execution** — Define verifiable success criteria before implementing. For multi-step tasks, state a brief plan with verification checks.

## Dependencies

- Rust toolchain (stable)
- Cargo (Rust package manager)
