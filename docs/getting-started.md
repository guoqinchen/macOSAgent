# Getting Started

Quick start guide for macOS Agent.

## Installation

### Prerequisites

- Rust toolchain (stable)
- Cargo package manager

### Build from Source

```bash
cd magent
cargo build --release
```

The binary will be available at `target/release/magent`.

## Configuration

Create a configuration file at `~/.config/magent/config.toml`:

```toml
[llm]
provider = "claude"  # or "openai"
model = "claude-3-sonnet-20240229"

[system]
log_level = "info"
```

## First Usage

Run the agent:

```bash
./target/release/magent
```

Type your query when prompted:

```
> Help me check system information
```

## Common Commands

| Command | Description |
|---------|-------------|
| `magent status` | Check system status |
| `magent config` | View current configuration |
| `magent help` | Show help information |
| `magent version` | Display version |

## Next Steps

- Read the [Architecture](architecture.md) documentation
- Explore [System Design](system_design.md) details
- Review [Agent Skills](../docs/agents/) configuration
