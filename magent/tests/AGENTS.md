<!-- Parent: ../../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# tests

## Purpose

Integration and unit tests for the magent application covering CLI, agent, LLM types, shell execution, modules registry, and tool registry.

## Key Files

| File                        | Description                    |
| --------------------------- | ------------------------------ |
| `test_agent.rs`             | Agent unit tests               |
| `test_agent_integration.rs` | Agent integration tests        |
| `test_cli.rs`               | CLI argument parsing tests     |
| `test_config.rs`            | Configuration loading tests    |
| `test_critical_logic.rs`    | Critical path tests            |
| `test_history.rs`           | History management tests       |
| `test_integration.rs`       | Full integration tests         |
| `test_llm_types.rs`         | LLM type serialization tests   |
| `test_modules_registry.rs`  | Module registry tests          |
| `test_path_safety.rs`       | Path validation security tests |
| `test_shell.rs`             | Shell execution tests          |
| `test_shell_timeout.rs`     | Shell timeout tests            |
| `test_tools_registry.rs`    | Tool registry tests            |

## For AI Agents

### Working In This Directory

- Tests use Rust's built-in `#[test]` attribute
- Run with `cargo test` from `magent/` directory
- `test_path_safety.rs` is critical for security - ensures no directory traversal

### Running Tests

```bash
cd magent
cargo test
# Or specific test file:
cargo test test_shell
```

<!-- MANUAL: -->
