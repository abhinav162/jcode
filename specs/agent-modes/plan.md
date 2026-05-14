# Agent Modes Implementation Plan

**Feature**: agent-modes  
**Status**: Draft  
**Created**: 2025-05-14

## Architecture Overview

```mermaid
graph TB
    subgraph "Tool Execution Flow"
        A[Agent requests tool] --> B[Tool Dispatcher]
        B --> C{Mode Classifier}
        C -->|Mode allows| D[Execute Tool]
        C -->|Mode blocks| E[Permission Queue]
        E --> F[User Decision]
        F -->|Approve| D
        F -->|Deny| G[Skip Tool]
    end
    
    subgraph "State"
        M[(Session Mode State)]
        C --> M
    end
    
    subgraph "UI"
        H[Mode Indicator]
        I[Permission Prompt]
        M --> H
        E --> I
        I --> F
    end
```

## Tech Stack

- **Language**: Rust (existing codebase)
- **Config Format**: TOML (existing config system)
- **UI**: Ratatui (existing TUI framework)
- **State**: Session-level with persistence via existing session save mechanism

## File Changes

### New Files

| File | Purpose |
|------|---------|
| `src/agent_mode.rs` | Mode definitions, classification logic |
| `src/agent_mode/types.rs` | Mode enum, tool overrides, config structures |
| `src/agent_mode/classifier.rs` | Tool classification based on mode |
| `src/tui/mode_indicator.rs` | UI component for mode display |
| `src/tui/permission_prompt.rs` | Modal for permission requests |
| `tests/agent_mode_tests.rs` | Unit tests for mode system |

### Modified Files

| File | Changes |
|------|---------|
| `src/config/mod.rs` | Add agent mode config parsing |
| `src/config/default_file.rs` | Add default agent mode config |
| `src/safety.rs` | Integrate mode classifier |
| `src/tui/app/mod.rs` | Add mode state, indicator rendering |
| `src/tui/app/commands.rs` | Handle mode switch commands |
| `src/tool/mod.rs` | Route tools through mode classifier |
| `src/lib.rs` | Export agent_mode module |

## Implementation Phases

### Phase 1: Core Types and Config (2-3 hours)

**Goal**: Define mode types and config structures

**Tasks**:
1. Create `src/agent_mode/types.rs` with:
   - `AgentMode` enum (Strict, Interactive, Fast, Auto)
   - `ToolOverride` enum (Auto, Ask, Block)
   - `AgentModeConfig` struct

2. Create `src/agent_mode/mod.rs` with:
   - Module exports
   - Default mode implementation
   - Mode serialization/deserialization

3. Extend config parsing in `src/config/`:
   - Add `[agent]` section parsing
   - Add `[agent.tool_overrides]` parsing

**Success Criteria**:
- Config file parses correctly
- Mode can be read from config
- Default mode is "interactive"

### Phase 2: Mode Classifier (2-3 hours)

**Goal**: Implement tool classification logic

**Tasks**:
1. Create `src/agent_mode/classifier.rs` with:
   - `ModeClassifier` struct
   - `classify_tool(mode, tool_name) -> Decision`
   - Tool-to-tier mapping per mode

2. Create mode-specific tool tier tables:
   ```rust
   const STRICT_AUTO_ALLOWED: &[&str] = &[];
   const INTERACTIVE_AUTO_ALLOWED: &[&str] = &["read", "grep", "glob", "ls", "memory", "todo"];
   const FAST_AUTO_ALLOWED: &[&str] = &["read", "grep", "glob", "ls", "memory", "todo", "write", "edit", "bash"];
   const AUTO_AUTO_ALLOWED: &[&str] = &[/* all except destructive */];
   ```

3. Implement override logic:
   - Check tool-specific overrides first
   - Fall back to mode-based classification

**Success Criteria**:
- Unit tests pass for all mode combinations
- Classification adds <1ms latency
- Correct decisions for all defined tools

### Phase 3: Session State Integration (2 hours)

**Goal**: Track mode in session state

**Tasks**:
1. Add mode to `Session` struct:
   ```rust
   pub struct Session {
       // existing fields...
       pub agent_mode: AgentMode,
       pub mode_overrides: HashMap<String, ToolOverride>,
   }
   ```

2. Persist mode in session save/load:
   - Add to session JSON serialization
   - Restore mode on session resume

3. Create mode management functions:
   - `set_mode(mode)` - change current mode
   - `cycle_mode()` - cycle to next mode
   - `set_tool_override(tool, override)` - customize tool permission

**Success Criteria**:
- Mode persists across session restart
- Mode change logged to session history
- Multiple sessions can have different modes

### Phase 4: Safety System Integration (2-3 hours)

**Goal**: Route tools through mode classifier

**Tasks**:
1. Modify `SafetySystem::classify()`:
   ```rust
   pub fn classify(&self, action: &str, mode: &AgentMode) -> ActionTier {
       // First check mode-based classification
       // Then check safety system rules
       // Return most restrictive tier
   }
   ```

2. Create unified classification:
   - Mode classifier + safety system = final decision
   - Most restrictive wins

3. Add mode context to permission requests:
   ```rust
   pub struct PermissionRequest {
       // existing fields...
       pub mode_context: ModeContext,
   }
   ```

**Success Criteria**:
- Mode affects actual tool execution
- Safety system still enforced
- No regression in ambient mode safety

### Phase 5: TUI Mode Indicator (1-2 hours)

**Goal**: Show current mode in UI

**Tasks**:
1. Create `src/tui/mode_indicator.rs`:
   - Render mode badge in status bar
   - Color coding per mode (red=strict, yellow=interactive, green=fast, blue=auto)
   - Show pending permission count

2. Integrate into main TUI render:
   - Add to status bar area
   - Handle resize gracefully

**Success Criteria**:
- Mode visible at all times
- Color coding matches mode semantics
- No layout breakage

### Phase 6: Permission Prompt Modal (3-4 hours)

**Goal**: Interactive permission prompts in TUI

**Tasks**:
1. Create `src/tui/permission_prompt.rs`:
   - Modal overlay design
   - Action description display
   - Approve/Deny/Batch buttons
   - Keyboard navigation

2. Handle prompt lifecycle:
   - Show on blocked tool
   - Capture user decision
   - Resume tool execution

3. Implement batch approvals:
   - "Approve next N" counter
   - Per-tool batch tracking

**Success Criteria**:
- Prompts appear for blocked tools
- Approve/Deny works correctly
- Batch approval counts down
- Modal doesn't block other UI state

### Phase 7: Keyboard Shortcuts (1 hour)

**Goal**: Quick mode cycling

**Tasks**:
1. Add binding to keybindings config:
   ```toml
   [keybindings]
   mode_cycle = "ctrl+m"
   mode_strict = "ctrl+shift+1"
   mode_interactive = "ctrl+shift+2"
   mode_fast = "ctrl+shift+3"
   mode_auto = "ctrl+shift+4"
   ```

2. Implement handlers in `src/tui/app/commands.rs`

**Success Criteria**:
- Ctrl+M cycles through modes
- Direct mode shortcuts work
- Mode change reflected in UI immediately

### Phase 8: Testing and Polish (2-3 hours)

**Goal**: Comprehensive test coverage

**Tasks**:
1. Unit tests:
   - Mode classification correctness
   - Config parsing edge cases
   - Persistence roundtrip

2. Integration tests:
   - Tool execution blocked when expected
   - Mode changes affect future tools
   - Session restore preserves mode

3. Manual testing:
   - TUI responsiveness
   - All keyboard shortcuts
   - Config changes hot-reload

**Success Criteria**:
- >90% coverage on new code
- No regressions in existing tests
- All acceptance criteria met

## Default Config Addition

```toml
# Add to src/config/default_file.rs default content:

[agent]
# Agent mode: strict | interactive | fast | auto
# strict: Ask permission for every action
# interactive: Ask for writes/edits/bash, allow reads automatically
# fast: Ask only for commits/pushes/destructive actions
# auto: Ask only for destructive/irreversible actions
mode = "interactive"

# Per-tool permission overrides
# Values: "auto" (allow without asking), "ask" (require permission), "block" (never allow)
[agent.tool_overrides]
# Example: Always allow bash in any mode
# bash = "auto"
# Example: Always ask before reading files
# read = "ask"

# Quick approval settings
[agent.batch_approval]
# Maximum number of actions to batch-approve at once
max_batch_size = 20
# Default batch size when using batch approve
default_batch_size = 5
```

## Migration Path

1. **Existing sessions**: Continue working, default to "interactive" mode
2. **Ambient mode**: Unaffected, uses existing safety system
3. **Config upgrade**: New config sections are additive, no breaking changes

## Rollback Plan

If issues arise:
1. Feature flag to disable mode system
2. Fallback to "interactive" mode behavior
3. Remove mode classifier from tool path

## Dependencies on Other Work

- None blocking; can be developed independently
- Integrates with existing safety system
- Uses existing config infrastructure

## Estimated Timeline

| Phase | Duration |
|-------|----------|
| Phase 1: Types & Config | 2-3 hours |
| Phase 2: Classifier | 2-3 hours |
| Phase 3: Session State | 2 hours |
| Phase 4: Safety Integration | 2-3 hours |
| Phase 5: Mode Indicator | 1-2 hours |
| Phase 6: Permission Prompts | 3-4 hours |
| Phase 7: Keyboard Shortcuts | 1 hour |
| Phase 8: Testing | 2-3 hours |
| **Total** | **15-21 hours** |

## Questions to Resolve

1. Should we support custom user-defined modes?
2. How does mode interact with swarm/spawned agents?
3. Should mode be stored globally or per-project?
4. How to handle mode in non-interactive runs (`jcode run`)?
