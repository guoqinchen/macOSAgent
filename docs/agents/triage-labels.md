# Triage Labels Configuration

**Type**: GitHub Labels (default vocabulary)

## Label Definitions

This repository uses the five canonical triage labels for the issue state machine:

### `needs-triage`

- **Purpose**: Initial state for all new issues
- **Meaning**: Maintainer needs to evaluate the issue
- **When Applied**: Automatically on new issue creation
- **Transitions To**: `needs-info`, `ready-for-agent`, `ready-for-human`, or `wontfix`

### `needs-info`

- **Purpose**: Waiting on reporter for clarification
- **Meaning**: The issue requires more information from the reporter before it can proceed
- **When Applied**: When triage determines additional info is needed
- **Transitions To**: `needs-triage` (after info received), `wontfix`

### `ready-for-agent`

- **Purpose**: Fully specified, ready for AI agent to pick up
- **Meaning**: Issue has complete context, no human decisions needed
- **When Applied**: When triage determines issue is actionable by an agent
- **Transitions To**: `ready-for-human` (if agent can't resolve), closed

### `ready-for-human`

- **Purpose**: Requires human implementation or decision
- **Meaning**: Issue needs human work (complex review, architecture decision, etc.)
- **When Applied**: When issue requires human context or judgment
- **Transitions To**: Closed (when resolved)

### `wontfix`

- **Purpose**: Will not be actioned
- **Meaning**: Issue is invalid, duplicate, or out of scope
- **When Applied**: When triage determines issue won't be addressed
- **Transitions To**: N/A (terminal state)

## Label Colors

Recommended colors for GitHub labels (optional):

| Label | Color | Hex |
|-------|-------|-----|
| `needs-triage` | Yellow | `#FBBD04` |
| `needs-info` | Orange | `#F97583` |
| `ready-for-agent` | Green | `#7EE787` |
| `ready-for-human` | Blue | `#79C0FF` |
| `wontfix` | Gray | `#8B949E` |

## Usage in Triage Workflow

```
┌─────────────┐
│ New Issue   │
└──────┬──────┘
       │ (auto: needs-triage)
       ▼
┌─────────────┐     ┌───────────┐
│ needs-triage│────▶│ needs-info│ (need more info)
└──────┬──────┘     └───────────┘
       │
       ├────▶┌──────────────┐     ┌────────────────┐
       │     │ready-for-agent│────▶│  resolved      │
       │     └──────────────┘     └────────────────┘
       │
       ├────▶┌──────────────┐     ┌────────────────┐
       │     │ready-for-human│────▶│  resolved      │
       │     └──────────────┘     └────────────────┘
       │
       └────▶┌──────────┐
             │ wontfix │
             └─────────┘
```

## Creating Labels

If labels don't exist, create them via GitHub UI or CLI:

```bash
gh label create "needs-triage" --color "FBBD04" --description "Issue needs triage evaluation"
gh label create "needs-info" --color "F97583" --description "Waiting on reporter for more information"
gh label create "ready-for-agent" --color "7EE787" --description "Ready for AI agent to pick up"
gh label create "ready-for-human" --color "79C0FF" --description "Needs human implementation"
gh label create "wontfix" --color "8B949E" --description "Will not be addressed"
```
