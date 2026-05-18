# Issue Tracker Configuration

**Type**: GitHub Issues

**CLI**: `gh` (GitHub CLI)

## Configuration

Issues for the magent project are tracked in GitHub Issues using the `gh` CLI.

### Repository

- **Owner**: guoqinchen
- **Repo**: macOSAgent
- **URL**: https://github.com/guoqinchen/macOSAgent/issues

### Usage

Skills that use the issue tracker:

| Skill | Operation |
|-------|-----------|
| `to-issues` | Create issues from plans/PRD |
| `triage` | Process incoming issues through triage workflow |
| `to-prd` | Convert conversation to PRD and create issue |

### Commands

```bash
# List issues
gh issue list

# Create issue
gh issue create --title "Issue title" --body "Issue body"

# View issue
gh issue view 123

# Add labels
gh issue edit 123 --add-label needs-triage
```

### Label Requirements

The triage workflow requires these labels to exist in the repository:

- `needs-triage`
- `needs-info`
- `ready-for-agent`
- `ready-for-human`
- `wontfix`

If labels don't exist, they will be created automatically by the `triage` skill.

## First-Time Setup

```bash
# Authenticate with GitHub
gh auth login

# Verify repository access
gh repo view guoqinchen/macOSAgent
```

## Notes

- Issues should be written in English for consistency
- Use the triage labels to track issue state
- `ready-for-agent` issues can be picked up by AI agents with no human context
- Include relevant code references (file paths, function names) in issue descriptions
