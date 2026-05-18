# AI Slop Cleanup Plan

**Project**: macOS Agent
**Date**: 2026-05-18
**Status**: In Progress

---

## Identified Slop Patterns

### 1. Redundant AGENTS.md Templates (16 files)

**Pattern**: Every subdirectory has an AGENTS.md with nearly identical template content.

**Files**:
- `/Users/gq/macOS Agent/AGENTS.md` (root - KEEP - primary config)
- `/Users/gq/macOS Agent/magent/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/agent/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/llm/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/tools/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/system_usage/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/system_mgmt/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/troubleshoot/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/performance/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/security/AGENTS.md`
- `/Users/gq/macOS Agent/magent/src/modules/toolchain/AGENTS.md`
- `/Users/gq/macOS Agent/magent/tests/AGENTS.md`
- `/Users/gq/macOS Agent/docs/AGENTS.md`
- `/Users/gq/macOS Agent/examples/AGENTS.md`
- `/Users/gq/macOS Agent/scripts/AGENTS.md`

**Action**: DELETE all except root `AGENTS.md`

### 2. Generated/Manual Comment Markers (75 occurrences)

**Pattern**: `<!-- Generated: -->`, `<!-- MANUAL: -->`, `<!-- Parent: -->`

**Action**: Remove all such comments from markdown files

### 3. Verbose Code Wiki (docs/code/index.md)

**Pattern**: 1000+ lines with excessive tables and repetitive structure

**Action**: Simplify while preserving key information

### 4. Redundant Documentation Tables

**Pattern**: Same table content repeated across multiple files

**Action**: Consolidate into single source of truth

---

## Cleanup Passes

### Pass 1: Dead Code Deletion (AGENTS.md templates)

1. Delete all subdirectory AGENTS.md files
2. Keep only root AGENTS.md

### Pass 2: Comment Cleanup

1. Remove `<!-- Generated: ... -->` comments
2. Remove `<!-- MANUAL: -->` comments
3. Remove `<!-- Parent: ... -->` comments

### Pass 3: Documentation Simplification

1. Simplify docs/code/index.md
2. Remove redundant tables

---

## Verification Plan

1. Run `cargo build` to ensure no breaking changes
2. Run `cargo test` to ensure functionality intact
3. Check all markdown links are valid
4. Verify no orphan files

---

## Risk Assessment

| Change | Risk | Mitigation |
|--------|------|------------|
| Delete 15 AGENTS.md | Low | Files are template-generated, root AGENTS.md preserved |
| Remove HTML comments | None | Purely metadata, no functional impact |
| Simplify docs | Low | Preserve all key information, just remove verbosity |

---

## Expected Outcome

- **Files deleted**: 15 (AGENTS.md templates)
- **Lines removed**: ~500 (comments + verbosity)
- **Files modified**: 5 (remove comments)
- **Files simplified**: 1 (docs/code/index.md)
