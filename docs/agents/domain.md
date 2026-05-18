# Domain Docs Configuration

**Layout**: Single-context

## Overview

The magent project uses a single-context layout for domain documentation. All domain knowledge, architectural decisions, and context files are located at the repository root level.

## File Locations

### CONTEXT.md

**Path**: `/Users/gq/macOS Agent/CONTEXT.md`

**Purpose**: Project domain language, terminology, and business context that AI agents need to understand the codebase.

**Skills That Read**: `diagnose`, `tdd`, `improve-codebase-architecture`

**Contents Should Include**:
- Domain terminology definitions
- Business rules and constraints
- Key concepts specific to macOS agent systems
- Important abbreviations and acronyms
- Project-specific conventions

### docs/adr/

**Path**: `/Users/gq/macOS Agent/docs/adr/`

**Purpose**: Architecture Decision Records - log of significant architectural decisions.

**Format**: Markdown files named with pattern `NNNN-title.md`

**Contents Should Include**:
- Decision context and problem statement
- Considered alternatives
- Decision outcome
- Consequences (positive and negative)

**Example Files**:
```
docs/adr/
├── 0001-use-agent-loop-pattern.md
├── 0002-llm-abstraction-layer.md
└── 0003-tool-safety-model.md
```

## Consumer Rules

### For AI Agents

When using skills that read domain docs:

1. **Read order**: `CONTEXT.md` first, then relevant ADRs
2. **Language**: Terms in `CONTEXT.md` should match code identifiers
3. **Updates**: Keep `CONTEXT.md` in sync when adding new domain concepts
4. **ADR additions**: When making significant architectural changes, create a new ADR

### Skills Reference

| Skill | Reads | Purpose |
|-------|-------|---------|
| `diagnose` | `CONTEXT.md`, `docs/adr/*.md` | Understand domain for debugging |
| `tdd` | `CONTEXT.md` | Understand domain for test writing |
| `improve-codebase-architecture` | `CONTEXT.md`, `docs/adr/*.md` | Evaluate architecture decisions |

## Creating ADRs

ADR file template:

```markdown
# ADR-XXXX: Title

**Date**: YYYY-MM-DD
**Status**: Proposed | Accepted | Deprecated | Superseded
**Deciders**: Names

## Context

[Problem statement and background]

## Decision

[Chosen solution]

## Consequences

### Positive
- ...

### Negative
- ...

### Neutral
- ...
```

## Notes

- Currently no `CONTEXT.md` or `docs/adr/` exists - this is the target layout
- When creating `CONTEXT.md`, prefer terms that match code identifiers
- ADR numbering should be sequential (0001, 0002, ...)
- Consider creating an index file at `docs/adr/README.md` for large ADR collections
