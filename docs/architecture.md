# Architecture

System architecture and design overview for macOS Agent.

## System Overview

macOS Agent (magent) is a CLI tool for macOS automation powered by LLM agents. It uses an Agent Loop architecture to process user requests and execute system tasks.

## Module Structure

```
magent/
├── src/
│   ├── main.rs          # Entry point
│   ├── agent/           # Agent logic
│   ├── llm/             # LLM integration
│   ├── tools/           # System tools
│   └── modules/         # Feature modules
```

## Key Components

### 1. Agent Loop

The core execution loop:

```
User Input → LLM Intent Understanding → Tool Selection → Execution → Output Formatting
```

### 2. LLM Integration

Supports multiple providers:
- Claude (Anthropic)
- OpenAI GPT models

### 3. Tool System

Modular tool plugins for:
- System usage monitoring
- System management
- Troubleshooting
- Performance optimization
- Security auditing
- Toolchain management

## Data Flow

```
┌─────────────┐
│   User      │
│   Input     │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Parser    │
│   & Intent  │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   LLM       │
│   Router    │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Tool      │
│   Executor  │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Output    │
│   Formatter │
└─────────────┘
```

## Security Model

### Permission Management

Tools execute with minimal necessary permissions. Sensitive operations require explicit user confirmation.

### Input Validation

All user inputs are validated before processing to prevent injection attacks.

### Audit Logging

All operations are logged for security auditing purposes.

## Extension Points

- **Custom Tools**: Add new tools in `modules/`
- **LLM Providers**: Implement new providers in `llm/`
- **Output Formats**: Extend formatters for different output types
