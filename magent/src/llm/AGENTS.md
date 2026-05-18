<!-- Parent: ../../AGENTS.md -->
<!-- Generated: 2026-05-18 | Updated: 2026-05-18 -->

# llm

## Purpose

LLM provider integrations supporting multiple backends (Claude, OpenAI) with a unified interface.

## Key Files

| File        | Description                                   |
| ----------- | --------------------------------------------- |
| `mod.rs`    | Module exports and provider trait             |
| `types.rs`  | Shared type definitions (messages, responses) |
| `claude.rs` | Anthropic Claude API integration              |
| `openai.rs` | OpenAI API integration                        |

## For AI Agents

### Working In This Directory

- `types.rs` defines the common `Message` and `Response` types
- Each provider (`claude.rs`, `openai.rs`) implements the `LLMProvider` trait
- Provider selection is configured via config

### Provider Interface

All providers must implement:

- `complete()` - Send messages and get completion
- `complete_streaming()` - Stream responses

<!-- MANUAL: -->
