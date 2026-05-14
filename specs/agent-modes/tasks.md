# Agent Modes - Task Breakdown

**Feature**: agent-modes  
**Generated**: 2025-05-14

## Task Summary

| Phase | Tasks | Estimated |
|-------|-------|-----------|
| 1. Core Types & Config | 5 | 2-3 hours |
| 2. Mode Classifier | 4 | 2-3 hours |
| 3. Session State | 4 | 2 hours |
| 4. Safety Integration | 4 | 2-3 hours |
| 5. TUI Indicators | 3 | 1-2 hours |
| 6. Permission Prompts | 5 | 3-4 hours |
| 7. Keyboard Shortcuts | 3 | 1 hour |
| 8. Testing | 5 | 2-3 hours |
| **Total** | **33** | **15-21 hours** |

---

## Phase 1: Core Types and Config

### Task 1.1: Create AgentMode enum
**File**: `src/agent_mode/types.rs`  
**Priority**: Critical  
**Dependencies**: None  
**Description**: Define the core mode types:

```rust
/// Agent execution mode controlling tool permission behavior
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AgentMode {
    /// Maximum control - every action requires approval
    Strict,
    /// Balanced - writes need approval, reads auto-allowed (DEFAULT)
    #[default]
    Interactive,
    /// Quick iteration - only commits/pushes need approval
    Fast,
    /// Maximum speed - only destructive actions need approval
    Auto,
}

/// Per-tool override for mode behavior
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolOverride {
    /// Always allow without asking within current mode
    Auto,
    /// Always require permission regardless of mode
    Ask,
    /// Never allow this tool (block)
    Block,
}
```

**Acceptance Criteria**:
- [ ] Enum compiles without errors
- [ ] Default is Interactive
- [ ] Serde serialization works

---

### Task 1.2: Create AgentModeConfig struct
**File**: `src/agent_mode/types.rs`  
**Priority**: Critical  
**Dependencies**: Task 1.1  
**Description**: Configuration container:

```rust
/// Configuration for agent mode behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentModeConfig {
    /// Current active mode
    pub mode: AgentMode,
    /// Per-tool overrides (tool_name -> override)
    #[serde(default)]
    pub tool_overrides: HashMap<String, ToolOverride>,
    /// Batch approval settings
    #[serde(default)]
    pub batch_approval: BatchApprovalConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchApprovalConfig {
    pub max_batch_size: usize,
    pub default_batch_size: usize,
}
```

**Acceptance Criteria**:
- [ ] Struct parses from TOML
- [ ] Default values applied correctly
- [ ] Empty tool_overrides map initialized

---

### Task 1.3: Create agent_mode module
**File**: `src/agent_mode/mod.rs`  
**Priority**: Critical  
**Dependencies**: Tasks 1.1, 1.2  
**Description**: Module structure:

```rust
mod types;
mod classifier;

pub use types::*;
pub use classifier::ModeClassifier;

impl AgentMode {
    /// Get the next mode in cycle order
    pub fn cycle_next(self) -> Self {
        match self {
            Self::Strict => Self::Interactive,
            Self::Interactive => Self::Fast,
            Self::Fast => Self::Auto,
            Self::Auto => Self::Strict,
        }
    }
    
    /// Human-readable mode name
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Strict => "🔒 Strict",
            Self::Interactive => "🤝 Interactive",
            Self::Fast => "⚡ Fast",
            Self::Auto => "🚀 Auto",
        }
    }
}
```

**Acceptance Criteria**:
- [ ] Module compiles
- [ ] `cycle_next()` works correctly
- [ ] Display names visible in UI

---

### Task 1.4: Add config parsing for agent mode
**File**: `src/config/mod.rs`  
**Priority**: Critical  
**Dependencies**: Task 1.3  
**Description**: Extend Config struct:

```rust
// Add to Config struct
pub agent: AgentModeConfig,

// Add parsing in config loading
impl Config {
    fn parse_agent_mode(&self, table: &toml::Table) -> AgentModeConfig {
        // Parse [agent] section
    }
}
```

**Acceptance Criteria**:
- [ ] Config parses `[agent]` section
- [ ] Unknown fields don't break parsing
- [ ] Missing fields use defaults

---

### Task 1.5: Add default config content
**File**: `src/config/default_file.rs`  
**Priority**: High  
**Dependencies**: Task 1.4  
**Description**: Add to default config template:

```toml
[agent]
# Agent mode: strict | interactive | fast | auto
mode = "interactive"

[agent.tool_overrides]
# Per-tool override examples

[agent.batch_approval]
max_batch_size = 20
default_batch_size = 5
```

**Acceptance Criteria**:
- [ ] `jcode` creates default config with agent section
- [ ] Comments explain each setting
- [ ] No breaking changes to existing configs

---

## Phase 2: Mode Classifier

### Task 2.1: Define tool tier mappings
**File**: `src/agent_mode/classifier.rs`  
**Priority**: Critical  
**Dependencies**: Task 1.3  
**Description**: Mode-specific tool classifications:

```rust
/// Tools auto-allowed in strict mode (none)
const STRICT_AUTO_ALLOWED: &[&str] = &[];

/// Tools auto-allowed in interactive mode
const INTERACTIVE_AUTO_ALLOWED: &[&str] = &[
    "read", "grep", "glob", "ls", "memory", 
    "todo", "conversation_search", "session_search", "codesearch"
];

/// Tools auto-allowed in fast mode
const FAST_AUTO_ALLOWED: &[&str] = &[
    "read", "grep", "glob", "ls", "memory", "todo",
    "conversation_search", "session_search", "codesearch",
    "write", "edit", "multiedit", "patch", "apply_patch", "bash"
];

/// Tools auto-allowed in auto mode (almost everything)
const AUTO_AUTO_ALLOWED: &[&str] = &[
    // All except in ALWAYS_ASK
];

/// Tools that always require permission regardless of mode
const ALWAYS_ASK: &[&str] = &[
    "gmail", "webfetch", "browser", 
    // Add more destructive/irreversible tools
];
```

**Acceptance Criteria**:
- [ ] All existing tools classified
- [ ] Tier lists are mutually exclusive where needed
- [ ] Documentation explains rationale

---

### Task 2.2: Implement ModeClassifier
**File**: `src/agent_mode/classifier.rs`  
**Priority**: Critical  
**Dependencies**: Task 2.1  
**Description**: Classification logic:

```rust
pub struct ModeClassifier {
    config: AgentModeConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    AutoAllowed,
    RequiresPermission,
    Blocked,
}

impl ModeClassifier {
    pub fn new(config: AgentModeConfig) -> Self {
        Self { config }
    }
    
    /// Classify a tool based on mode and overrides
    pub fn classify(&self, tool_name: &str) -> Classification {
        // 1. Check tool-specific override
        // 2. Check if always-ask
        // 3. Check mode-based tier
        // 4. Return classification
    }
    
    /// Update the current mode
    pub fn set_mode(&mut self, mode: AgentMode) {
        self.config.mode = mode;
    }
    
    /// Set a tool override
    pub fn set_override(&mut self, tool: String, override: ToolOverride) {
        self.config.tool_overrides.insert(tool, override);
    }
}
```

**Acceptance Criteria**:
- [ ] Classification is deterministic
- [ ] Performance: <1ms per classification
- [ ] Unit tests for all modes

---

### Task 2.3: Write classifier unit tests
**File**: `tests/agent_mode_tests.rs`  
**Priority**: High  
**Dependencies**: Task 2.2  
**Description**: Comprehensive tests:

```rust
#[test]
fn test_strict_mode_blocks_everything() {
    let classifier = ModeClassifier::new(AgentModeConfig {
        mode: AgentMode::Strict,
        ..Default::default()
    });
    assert_eq!(classifier.classify("read"), Classification::RequiresPermission);
    assert_eq!(classifier.classify("write"), Classification::RequiresPermission);
    assert_eq!(classifier.classify("bash"), Classification::RequiresPermission);
}

#[test]
fn test_fast_mode_allows_edits() {
    let classifier = ModeClassifier::new(AgentModeConfig {
        mode: AgentMode::Fast,
        ..Default::default()
    });
    assert_eq!(classifier.classify("edit"), Classification::AutoAllowed);
    assert_eq!(classifier.classify("bash"), Classification::AutoAllowed);
    assert_eq!(classifier.classify("commit"), Classification::RequiresPermission);
}

#[test]
fn test_tool_override_promotes_to_auto() {
    let mut config = AgentModeConfig::default();
    config.tool_overrides.insert("bash".into(), ToolOverride::Auto);
    let classifier = ModeClassifier::new(config);
    
    // Even in strict mode, bash should be auto-allowed with override
    assert_eq!(classifier.classify("bash"), Classification::AutoAllowed);
}
```

**Acceptance Criteria**:
- [ ] 100% coverage of classification logic
- [ ] Edge cases tested (unknown tools, empty names)
- [ ] Performance bench included

---

### Task 2.4: Task 2.4: Export classifier from module
**File**: `src/agent_mode/mod.rs`  
**Priority**: High  
**Dependencies**: Task 2.2  
**Description**: Ensure classifier is accessible:

```rust
pub use classifier::ModeClassifier;
```

And in `src/lib.rs`:
```rust
pub mod agent_mode;
```

**Acceptance Criteria**:
- [ ] `agent_mode::ModeClassifier` accessible from rest of crate
- [ ] No circular dependencies

---

## Phase 3: Session State Integration

### Task 3.1: Add mode to Session struct
**File**: `src/session.rs`  
**Priority**: Critical  
**Dependencies**: Task 1.3  
**Description**: Extend session:

```rust
pub struct Session {
    // existing fields...
    
    /// Agent mode for this session
    #[serde(default)]
    pub agent_mode: AgentMode,
    
    /// Active tool overrides
    #[serde(default)]
    pub tool_overrides: HashMap<String, ToolOverride>,
    
    /// Active batch approval counters
    #[serde(default)]
    pub batch_approvals: HashMap<String, usize>,
}
```

**Acceptance Criteria**:
- [ ] Session save/load includes mode
- [ ] Default mode applied for new sessions
- [ ] Backward compatible with old session files

---

### Task 3.2: Implement mode management functions
**File**: `src/session.rs`  
**Priority**: High  
**Dependencies**: Task 3.1  
**Description**:

```rust
impl Session {
    /// Change the agent mode for this session
    pub fn set_mode(&mut self, mode: AgentMode) {
        let old_mode = self.agent_mode;
        self.agent_mode = mode;
        // Log mode change for history
    }
    
    /// Cycle to next mode
    pub fn cycle_mode(&mut self) {
        self.set_mode(self.agent_mode.cycle_next());
    }
    
    /// Set a tool-specific override
    pub fn set_tool_override(&mut self, tool: String, override: ToolOverride) {
        self.tool_overrides.insert(tool, override);
    }
    
    /// Batch approve next N tool calls of type
    pub fn batch_approve(&mut self, tool: String, count: usize) {
        self.batch_approvals.insert(tool, count);
    }
}
```

**Acceptance Criteria**:
- [ ] Mode changes work
- [ ] Session persists correctly
- [ ] Batch approvals counted down

---

### Task 3.3: Add mode to session history
**File**: `src/session.rs`  
**Priority**: Medium  
**Dependencies**: Task 3.2  
**Description**: Track mode changes:

```rust
pub struct SessionHistoryEntry {
    pub timestamp: DateTime<Utc>,
    pub event: SessionEvent,
}

pub enum SessionEvent {
    ModeChanged { from: AgentMode, to: AgentMode },
    ToolOverrideSet { tool: String, override: ToolOverride },
    BatchApprovalUsed { tool: String, remaining: usize },
    // existing events...
}
```

**Acceptance Criteria**:
- [ ] Mode changes logged
- [ ] History queryable
- [ ] Useful for debugging

---

### Task 3.4: Update session save/load
**File**: `src/session.rs`  
**Priority**: Critical  
**Dependencies**: Task 3.1  
**Description**: Ensure persistence:

```rust
impl Session {
    pub fn save(&self) -> Result<()> {
        // Include agent_mode, tool_overrides, batch_approvals in JSON
    }
    
    pub fn load(id: &str) -> Result<Self> {
        // Parse agent_mode with default fallback
    }
}
```

**Acceptance Criteria**:
- [ ] Session roundtrip preserves mode
- [ ] Old sessions without mode field load correctly
- [ ] No data loss on session restore

---

## Phase 4: Safety System Integration

### Task 4.1: Create unified classification function
**File**: `src/safety.rs`  
**Priority**: Critical  
**Dependencies**: Task 2.2, 3.1  
**Description**: Combine mode + safety:

```rust
impl SafetySystem {
    /// Unified classification combining mode and safety rules
    pub fn classify_with_mode(
        &self,
        action: &str,
        mode: AgentMode,
        overrides: &HashMap<String, ToolOverride>,
    ) -> ActionTier {
        // 1. Check tool override
        if let Some(override) = overrides.get(action) {
            match override {
                ToolOverride::Auto => return ActionTier::AutoAllowed,
                ToolOverride::Ask => return ActionTier::RequiresPermission,
                ToolOverride::Block => return ActionTier::RequiresPermission,
            }
        }
        
        // 2. Get mode-based classification
        let classifier = ModeClassifier::from_mode(mode);
        let mode_tier = classifier.classify(action);
        
        // 3. Get safety system classification
        let safety_tier = self.classify(action);
        
        // 4. Most restrictive wins
        match (mode_tier, safety_tier) {
            (Classification::AutoAllowed, ActionTier::AutoAllowed) => ActionTier::AutoAllowed,
            _ => ActionTier::RequiresPermission,
        }
    }
}
```

**Acceptance Criteria**:
- [ ] Mode affects tool execution
- [ ] Safety system still enforced
- [ ] Clear priority rules

---

### Task 4.2: Route tools through classifier
**File**: `src/tool/mod.rs` or `src/server.rs`  
**Priority**: Critical  
**Dependencies**: Task 4.1  
**Description**: Tool execution flow:

```rust
// In tool execution path
fn execute_tool(tool_name: &str, params: Value, session: &Session) -> Result<ToolResult> {
    let safety = SafetySystem::new();
    let tier = safety.classify_with_mode(
        tool_name,
        session.agent_mode,
        &session.tool_overrides,
    );
    
    match tier {
        ActionTier::AutoAllowed => {
            // Execute immediately
            run_tool(tool_name, params)
        }
        ActionTier::RequiresPermission => {
            // Check batch approval
            if let Some(count) = session.batch_approvals.get_mut(tool_name) {
                if *count > 0 {
                    *count -= 1;
                    return run_tool(tool_name, params);
                }
            }
            
            // Queue permission request
            queue_permission_request(tool_name, params, session)
        }
    }
}
```

**Acceptance Criteria**:
- [ ] Tools blocked when appropriate
- [ ] Batch approvals counted down
- [ ] Permission flow triggered

---

### Task 4.3: Add mode context to permission requests
**File**: `src/safety.rs`  
**Priority**: Medium  
**Dependencies**: Task 4.1  
**Description**:

```rust
pub struct PermissionRequest {
    // existing fields...
    
    /// Mode context when request was generated
    pub mode: AgentMode,
    /// Why permission is needed given the mode
    pub mode_reason: String,
}
```

**Acceptance Criteria**:
- [ ] Permission UI shows mode context
- [ ] Users understand why they're being asked

---

### Task 4.4: Test safety integration
**File**: `tests/safety_tests.rs` or `tests/agent_mode_tests.rs`  
**Priority**: High  
**Dependencies**: Task 4.2  
**Description**: Integration tests:

```rust
#[test]
fn test_mode_blocks_tool_in_strict() {
    // Create session in strict mode
    // Try to execute "read" tool
    // Verify permission is queued
}

#[test]
fn test_mode_allows_tool_in_fast() {
    // Create session in fast mode
    // Try to execute "edit" tool
    // Verify tool executes without prompt
}

#[test]
fn test_override_promotes_to_auto() {
    // Create session in strict mode with bash override to auto
    // Try to execute "bash" tool
    // Verify tool executes
}
```

**Acceptance Criteria**:
- [ ] All mode combinations tested
- [ ] No regression in ambient mode

---

## Phase 5: TUI Mode Indicator

### Task 5.1: Create mode indicator component
**File**: `src/tui/mode_indicator.rs`  
**Priority**: High  
**Dependencies**: Task 3.1  
**Description**:

```rust
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

pub struct ModeIndicator {
    mode: AgentMode,
    pending_count: usize,
}

impl ModeIndicator {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let (icon, color) = match self.mode {
            AgentMode::Strict => ("🔒", Color::Red),
            AgentMode::Interactive => ("🤝", Color::Yellow),
            AgentMode::Fast => ("⚡", Color::Green),
            AgentMode::Auto => ("🚀", Color::Blue),
        };
        
        let text = if self.pending_count > 0 {
            format!("{} {} ({})", icon, self.mode.display_name(), self.pending_count)
        } else {
            format!("{} {}", icon, self.mode.display_name())
        };
        
        // Render as styled paragraph
    }
}
```

**Acceptance Criteria**:
- [ ] Mode visible in TUI
- [ ] Colors match mode semantics
- [ ] Pending count shown

---

### Task 5.2: Integrate indicator into TUI
**File**: `src/tui/app/mod.rs`  
**Priority**: High  
**Dependencies**: Task 5.1  
**Description**:

```rust
// In App struct
mode_indicator: ModeIndicator,

// In render
fn render_status_bar(&self, frame: &mut Frame, area: Rect) {
    // Add mode indicator to status bar
    let mode_area = Rect::new(/* position in status bar */);
    self.mode_indicator.render(frame, mode_area);
}
```

**Acceptance Criteria**:
- [ ] Indicator fits in status bar
- [ ] Updates on mode change
- [ ] No layout issues

---

### Task 5.3: Update indicator on mode change
**File**: `src/tui/app/mod.rs`  
**Priority**: High  
**Dependencies**: Task 5.2  
**Description**:

```rust
impl App {
    pub fn handle_mode_change(&mut self, new_mode: AgentMode) {
        self.mode_indicator.set_mode(new_mode);
        self.session.set_mode(new_mode);
        // Log to chat
        self.add_system_message(format!("Mode changed to {}", new_mode.display_name()));
    }
}
```

**Acceptance Criteria**:
- [ ] UI updates instantly
- [ ] Chat shows mode change
- [ ] Session state updated

---

## Phase 6: Permission Prompt Modal

### Task 6.1: Design permission prompt UI
**File**: `src/tui/permission_prompt.rs`  
**Priority**: Critical  
**Dependencies**: None (parallel)  
**Description**:

```rust
pub struct PermissionPrompt {
    request: PermissionRequest,
    batch_input: Option<usize>,
    selected_action: PromptAction,
}

enum PromptAction {
    Approve,
    Deny,
    ApproveBatch,
}

impl PermissionPrompt {
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Create centered modal
        // Show tool name, description, rationale
        // Show action buttons
        // Show batch input if active
    }
}
```

**Acceptance Criteria**:
- [ ] Modal is centered and readable
- [ ] Clear visual hierarchy
- [ ] Keyboard navigation works

---

### Task 6.2: Implement prompt lifecycle
**File**: `src/tui/app/mod.rs`  
**Priority**: Critical  
**Dependencies**: Task 6.1, 4.2  
**Description**:

```rust
impl App {
    pub fn show_permission_prompt(&mut self, request: PermissionRequest) {
        self.permission_prompt = Some(PermissionPrompt::new(request));
    }
    
    pub fn handle_permission_decision(&mut self, decision: PermissionDecision) {
        match decision {
            PermissionDecision::Approve => self.approve_current_tool(),
            PermissionDecision::Deny => self.deny_current_tool(),
            PermissionDecision::ApproveBatch(n) => {
                self.session.batch_approve(self.current_tool().to_string(), n);
                self.approve_current_tool();
            }
        }
        self.permission_prompt = None;
    }
}
```

**Acceptance Criteria**:
- [ ] Prompt appears on blocked tool
- [ ] Decision triggers correct action
- [ ] Modal dismisses after decision

---

### Task 6.3: Implement batch approval UI
**File**: `src/tui/permission_prompt.rs`  
**Priority**: High  
**Dependencies**: Task 6.1  
**Description**:

```rust
impl PermissionPrompt {
    pub fn handle_batch_input(&mut self, key: KeyCode) {
        // Number keys add to batch count
        // Enter confirms batch
        // Escape cancels batch input
    }
    
    fn render_batch_input(&self, frame: &mut Frame, area: Rect) {
        // Show "Approve next N [tool] actions"
        // Show input field with current number
    }
}
```

**Acceptance Criteria**:
- [ ] Number input works
- [ ] Batch counter accurate
- [ ] Visual feedback on input

---

### Task 6.4: Handle keyboard navigation
**File**: `src/tui/permission_prompt.rs`  
**Priority**: High  
**Dependencies**: Task 6.1  
**Description**:

```rust
impl PermissionPrompt {
    pub fn handle_key(&mut self, key: KeyEvent) -> Option<PermissionDecision> {
        match key.code {
            KeyCode::Char('a') | KeyCode::Char('y') => Some(PermissionDecision::Approve),
            KeyCode::Char('d') | KeyCode::Char('n') => Some(PermissionDecision::Deny),
            KeyCode::Char('b') => self.batch_input = Some(5), // default batch
            KeyCode::Char(c) if c.is_numeric() && self.batch_input.is_some() => {
                // Update batch count
            },
            KeyCode::Enter if self.batch_input.is_some() => {
                Some(PermissionDecision::ApproveBatch(self.batch_input.unwrap()))
            },
            _ => None,
        }
    }
}
```

**Acceptance Criteria**:
- [ ] a/y approve
- [ ] d/n deny
- [ ] b starts batch, numbers adjust, Enter confirms

---

### Task 6.5: Style permission prompt
**File**: `src/tui/permission_prompt.rs`  
**Priority**: Medium  
**Dependencies**: Task 6.1  
**Description**: Visual polish:

```rust
// Color scheme matching jcode theme
const APPROVE_COLOR: Color = Color::Green;
const DENY_COLOR: Color = Color::Red;
const BATCH_COLOR: Color = Color::Yellow;

// Add borders, padding, emphasis
```

**Acceptance Criteria**:
- [ ] Consistent with jcode visual style
- [ ] Buttons clearly labeled
- [ ] High contrast for readability

---

## Phase 7: Keyboard Shortcuts

### Task 7.1: Add mode cycling keybinding
**File**: `src/config/keybindings.rs` or `src/tui/app/commands.rs`  
**Priority**: High  
**Dependencies**: Task 5.3  
**Description**:

```rust
// In keybinding handling
KeyCode::Char('m') if modifiers.contains(KeyModifiers::CONTROL) => {
    self.cycle_mode();
}

// Or add to config
keybindings.mode_cycle = "ctrl+m"
```

**Acceptance Criteria**:
- [ ] Ctrl+M cycles modes
- [ ] Mode change visible immediately
- [ ] Works during tool execution

---

### Task 7.2: Add direct mode shortcuts
**File**: `src/tui/app/commands.rs`  
**Priority**: Medium  
**Dependencies**: Task 7.1  
**Description**:

```rust
// Ctrl+Shift+1-4 for direct mode selection
(KeyCode::Char('1'), KeyModifiers::CONTROL | KeyModifiers::SHIFT) => {
    self.set_mode(AgentMode::Strict);
}
(KeyCode::Char('2'), KeyModifiers::CONTROL | KeyModifiers::SHIFT) => {
    self.set_mode(AgentMode::Interactive);
}
(KeyCode::Char('3'), KeyModifiers::CONTROL | KeyModifiers::SHIFT) => {
    self.set_mode(AgentMode::Fast);
}
(KeyCode::Char('4'), KeyModifiers::CONTROL | KeyModifiers::SHIFT) => {
    self.set_mode(AgentMode::Auto);
}
```

**Acceptance Criteria**:
- [ ] All 4 modes accessible via shortcut
- [ ] Works consistently

---

### Task 7.3: Add /mode command
**File**: `src/tui/app/commands.rs`  
**Priority**: Medium  
**Dependencies**: Task 5.3  
**Description**:

```rust
// Parse "/mode strict", "/mode fast", etc.
// Parse "/mode" to show current mode
// Parse "/mode cycle" to cycle
```

**Acceptance Criteria**:
- [ ] /mode shows current mode
- [ ] /mode <name> sets mode
- [ ] Tab completion for mode names

---

## Phase 8: Testing and Polish

### Task 8.1: Write comprehensive unit tests
**File**: `tests/agent_mode_tests.rs`  
**Priority**: Critical  
**Dependencies**: All previous phases  
**Description**:
- Classification tests for all modes
- Config parsing tests
- Session persistence tests
- UI component tests

**Acceptance Criteria**:
- [ ] >90% coverage
- [ ] All edge cases tested
- [ ] No flaky tests

---

### Task 8.2: Write integration tests
**File**: `tests/integration/agent_mode.rs`  
**Priority**: High  
**Dependencies**: Task 8.1  
**Description**:
- End-to-end mode change flow
- Tool execution blocking
- Permission flow complete
- Session restore with mode

**Acceptance Criteria**:
- [ ] Real tool execution affected
- [ ] UI updates correctly
- [ ] State persists across restart

---

### Task 8.3: Performance benchmarks
**File**: `benches/agent_mode.rs`  
**Priority**: Medium  
**Dependencies**: Task 8.1  
**Description**:

```rust
#[bench]
fn bench_mode_classification(b: &mut Bencher) {
    let classifier = ModeClassifier::default();
    b.iter(|| classifier.classify("write"));
}

#[bench]
fn bench_mode_change(b: &mut Bencher) {
    let mut session = Session::new();
    b.iter(|| session.cycle_mode());
}
```

**Acceptance Criteria**:
- [ ] Classification <1ms
- [ ] Mode change <10ms
- [ ] No memory leaks

---

### Task 8.4: Update documentation
**Files**: `README.md`, `docs/`, config help  
**Priority**: High  
**Dependencies**: Task 8.3  
**Description**:
- Document new modes feature
- Update config file comments
- Add usage examples
- Document keyboard shortcuts

**Acceptance Criteria**:
- [ ] README mentions modes
- [ ] Config help complete
- [ ] Usage examples clear

---

### Task 8.5: Manual testing checklist
**Priority**: Critical  
**Dependencies**: All previous  
**Description**: Verify:
- [ ] All modes work correctly
- [ ] Permission prompts appear when expected
- [ ] Batch approvals work
- [ ] Keyboard shortcuts functional
- [ ] Mode persists across sessions
- [ ] No TUI rendering issues
- [ ] Config changes apply immediately

---

## Dependency Graph

```mermaid
graph LR
    T1.1[1.1 AgentMode enum] --> T1.2[1.2 Config struct]
    T1.2 --> T1.3[1.3 Module]
    T1.3 --> T1.4[1.4 Config parsing]
    T1.4 --> T1.5[1.5 Default config]
    
    T1.3 --> T2.1[2.1 Tier mappings]
    T2.1 --> T2.2[2.2 ModeClassifier]
    T2.2 --> T2.3[2.3 Tests]
    T2.2 --> T2.4[2.4 Export]
    
    T1.3 --> T3.1[3.1 Session struct]
    T3.1 --> T3.2[3.2 Mode functions]
    T3.2 --> T3.3[3.3 History]
    T3.1 --> T3.4[3.4 Save/load]
    
    T2.2 --> T4.1[4.1 Unified classify]
    T3.1 --> T4.1
    T4.1 --> T4.2[4.2 Tool routing]
    T4.1 --> T4.3[4.3 Permission context]
    T4.2 --> T4.4[4.4 Integration tests]
    
    T3.1 --> T5.1[5.1 Indicator component]
    T5.1 --> T5.2[5.2 TUI integration]
    T5.2 --> T5.3[5.3 Mode updates]
    
    T6.1[6.1 Prompt UI] --> T6.2[6.2 Prompt lifecycle]
    T6.1 --> T6.3[6.3 Batch UI]
    T6.1 --> T6.4[6.4 Keyboard nav]
    T6.1 --> T6.5[6.5 Styling]
    
    T5.3 --> T7.1[7.1 Mode cycling]
    T7.1 --> T7.2[7.2 Direct shortcuts]
    T5.3 --> T7.3[7.3 /mode command]
    
    T4.4 --> T8.1[8.1 Unit tests]
    T8.1 --> T8.2[8.2 Integration tests]
    T8.1 --> T8.3[8.3 Benchmarks]
    T8.2 --> T8.4[8.4 Documentation]
    T8.4 --> T8.5[8.5 Manual testing]
```

---

## Notes

- Tasks can be developed in parallel across phases where dependencies allow
- Phase 1-2 are foundational and should complete first
- Phase 6 (Permission Prompts) can start early as it's mostly UI
- Testing should be ongoing, not just at the end
