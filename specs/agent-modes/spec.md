# Agent Modes Feature Specification

**Feature ID**: agent-modes  
**Status**: Draft  
**Created**: 2025-05-14  
**Author**: Self-dev session

## Overview

Jcode currently lacks a mode system for controlling agent autonomy during development sessions. Unlike Claude Code which offers `auto-accept-edits`, `plan mode`, and `auto accept everything`, jcode only has ambient mode (background agent) and implicit "trust-based" operation for interactive sessions.

This feature introduces a **mode system** that gives users fine-grained control over which actions the agent can perform automatically versus which require explicit permission.

## Problem Statement

### Current Pain Points

1. **No commit control**: Agent commits by default ("Commit as you go by default")
   - Users cannot prevent unwanted commits to their repositories
   - Sensitive code changes may be committed without review

2. **All-or-nothing tool permissions**: Current safety system only applies to ambient mode
   - Interactive sessions have no permission gating
   - No way to say "ask before every file write"

3. **No plan mode**: Agent immediately executes rather than planning first
   - Users cannot review a plan before execution
   - No way to do dry-run or preview mode

4. **Inconsistent with competitor UX**: Claude Code users expect mode cycling
   - Jcode feels "too aggressive" or "not aggressive enough" depending on user needs
   - Missing familiar workflow patterns

## Goals

### Primary Goals

1. Implement a **mode spectrum** from strict (ask for everything) to auto (only dangerous actions need approval)
2. Allow **per-tool overrides** to customize behavior within modes
3. Enable **quick mode cycling** via keyboard shortcuts or commands
4. Integrate with **existing safety system** infrastructure

### Non-Goals

1. Replacing ambient mode - this feature is for interactive sessions
2. Changing how tools work internally - only affects permission flow
3. Network-based permission systems (for now)

## User Stories

### US-1: Cautious Developer

> As a developer new to jcode, I want to start in "strict" mode so that I can see every action the agent takes before trusting it to work autonomously.

**Acceptance Criteria**:
- Mode set to "strict" requires approval for every tool call
- Clear UI shows what action is pending approval
- User can approve/deny individual actions
- User can batch approve similar actions

### US-2: Fast Iteration

> As an experienced jcode user, I want "fast" mode so that I can iterate quickly on file edits while still being prompted for commits and pushes.

**Acceptance Criteria**:
- Mode set to "fast" auto-allows read/write/bash operations
- Commits, pushes, and deploys require approval
- Clear indicator shows current mode in UI
- Easy to switch modes mid-session

### US-3: Batch Approvals

> As a developer making many similar changes, I want to approve "10 edits at once" so I don't have to click approve for each one.

**Acceptance Criteria**:
- "Approve next N [action type]" functionality
- Batch counter shows remaining auto-approvals
- Can cancel batch approval early
- Batch approval respects current mode constraints

### US-4: Mode Indication

> As a user, I want to see what mode I'm in at all times so I know how much autonomy the agent has.

**Acceptance Criteria**:
- Mode indicator visible in TUI status area
- Clear visual differentiation between modes
- Mode changes logged to chat history
- Mode persistence indicator (session vs. permanent)

### US-5: Per-Tool Customization

> As a power user, I want to configure custom tool permissions so that my workflow is optimized for my specific needs.

**Acceptance Criteria**:
- Config file supports `[agent.tool_overrides]` section
- Can promote tools to auto-allow
- Can demote tools to require permission
- Changes apply immediately without restart

## Functional Requirements

### FR-1: Mode Definitions

| Mode | Description | Auto-allowed | Requires Permission |
|------|-------------|--------------|---------------------|
| **strict** | Maximum control | None | Everything (read, write, bash, commit, etc.) |
| **interactive** | Balanced (default) | read, grep, ls, glob, memory, todo | write, edit, bash, patch, commit, push |
| **fast** | Quick iteration | read, grep, ls, glob, memory, todo, write, edit, bash | commit, push, deploy, delete, web actions |
| **auto** | Maximum speed | All except destructive | push --force, deploy, delete files, financial, send emails |

### FR-2: Mode Cycling

- Keyboard shortcut to cycle through modes (default: `Ctrl+M` or `/mode`)
- Mode changes take effect immediately
- Current mode displayed in UI
- Default mode configurable in config.toml

### FR-3: Permission Flow Integration

- Mode classifier sits between tool execution and safety system
- Mode determines baseline; tool overrides fine-tune
- Permission requests include mode context
- Approved actions logged with mode information

### FR-4: Configuration

```toml
[agent]
# Current mode: strict | interactive | fast | auto
mode = "interactive"

# Per-tool overrides (promote or demote)
[agent.tool_overrides]
# Allow bash without asking in interactive mode
bash = "auto"
# Always ask before reading in any mode
read = "ask"

# Action-specific rules
[agent.ask_before]
commit = true
push = true
deploy = true
send_email = true
delete_files = true
install_packages = true
```

### FR-5: TUI Integration

- Mode indicator in status bar
- Permission prompt modal when action requires approval
- Approve/Deny/Approve N buttons
- Mode switcher accessible via keyboard

## Non-Functional Requirements

### NFR-1: Performance

- Mode classification must add <1ms latency to tool calls
- No visible UI lag when switching modes
- Permission prompts must appear within 50ms

### NFR-2: Backward Compatibility

- Existing sessions continue to work
- Default mode is "interactive" (closest to current behavior)
- Config file changes are additive only

### NFR-3: Security

- Mode settings cannot escalate permissions beyond existing safety system
- "strict" mode is always available as escape hatch
- Dangerous actions always log mode context

## Technical Considerations

### Existing Infrastructure

- **Safety System** (`src/safety.rs`): Already has `ActionTier` enum and `SafetySystem`
- **Permission TUI** (`src/tui/permissions.rs`): Already has permission viewer
- **Config System** (`src/config/`): TOML-based configuration

### Integration Points

1. Extend `SafetySystem::classify()` to consider current mode
2. Add mode state to session context
3. Create mode classifier middleware for tool execution
4. Add mode indicator to TUI render

## Dependencies

- No new external dependencies
- Leverages existing safety system infrastructure
- Integrates with existing config system

## Risks and Mitigations

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Performance regression from mode checks | Low | Medium | Benchmark mode classification overhead |
| User confusion about modes | Medium | Low | Clear documentation, sensible defaults |
| Mode state not persisting | Medium | Medium | Store mode in session state |
| Permission prompt spam in strict mode | High | Medium | Implement batch approvals |

## Success Metrics

1. Users can prevent unwanted commits (measured by feedback)
2. Permission prompt response time <100ms
3. Mode switching happens within one frame (<16ms)
4. Zero breaking changes to existing workflows

## Questions / Open Items

1. Should mode be per-session or project-wide?
2. How to handle mode for spawned subagents?
3. Should we support custom modes beyond the 4 predefined?
4. How does mode interact with ambient mode?

## References

- Claude Code mode system documentation
- Jcode existing safety system (`src/safety.rs`)
- Ambience mode design (`docs/AMBIENT_MODE.md`)
- Safety system design (`docs/SAFETY_SYSTEM.md`)
