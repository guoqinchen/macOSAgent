<!-- Parent: ../../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# agent

## Purpose

Agent orchestration module implementing the core agent loop: planning via LLM, tool execution, and response formatting.

## Key Files

| File           | Description                          |
| -------------- | ------------------------------------ |
| `mod.rs`       | Module exports and trait definitions |
| `planner.rs`   | LLM-powered planning and reasoning   |
| `executor.rs`  | Tool execution and result handling   |
| `formatter.rs` | Response formatting for user display |

## For AI Agents

### Working In This Directory

- The agent follows a plan → execute → format loop
- `planner.rs` uses LLM to generate action plans
- `executor.rs` dispatches tools and handles results
- `formatter.rs` structures output for display

### Architecture

```
planner.rs → generates plan steps
executor.rs → executes each step via tools
formatter.rs → formats results for user
```

<!-- MANUAL: -->
