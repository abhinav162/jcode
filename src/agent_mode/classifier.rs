//! Mode classifier for determining tool permissions.
//!
//! This module implements the classification logic that determines whether
//! a tool call should be auto-allowed or require permission based on the
//! current mode and tool-specific overrides.

use crate::config::{AgentMode, AgentModeConfig, ToolOverride};

// ---------------------------------------------------------------------------
// Tool tier constants per mode
// ---------------------------------------------------------------------------

/// Tools auto-allowed in strict mode (none - everything requires permission)
const STRICT_AUTO_ALLOWED: &[&str] = &[];

/// Tools auto-allowed in interactive mode (reads only, no mutations)
const INTERACTIVE_AUTO_ALLOWED: &[&str] = &[
    // Information gathering tools
    "read",
    "grep",
    "glob",
    "ls",
    "agentgrep",
    // Memory and search tools (read-only)
    "memory",
    "conversation_search",
    "session_search",
    "codesearch",
    // Planning tools
    "todo",
    "goal",
    // Help and status
    "side_panel",
];

/// Tools auto-allowed in fast mode (reads + edits + bash, but not git)
const FAST_AUTO_ALLOWED: &[&str] = &[
    // All interactive tools
    "read",
    "grep",
    "glob",
    "ls",
    "agentgrep",
    "memory",
    "conversation_search",
    "session_search",
    "codesearch",
    "todo",
    "goal",
    "side_panel",
    // File modifications
    "write",
    "edit",
    "multiedit",
    "patch",
    "apply_patch",
    // Code execution
    "bash",
];

/// Tools auto-allowed in auto mode (nearly everything)
const AUTO_AUTO_ALLOWED: &[&str] = &[
    // All read tools
    "read",
    "grep",
    "glob",
    "ls",
    "agentgrep",
    "memory",
    "conversation_search",
    "session_search",
    "codesearch",
    "todo",
    "goal",
    "side_panel",
    // All file modifications
    "write",
    "edit",
    "multiedit",
    "patch",
    "apply_patch",
    // All execution
    "bash",
    // Git (except push --force)
    "open",
];

/// Tools that ALWAYS require permission regardless of mode.
///
/// These are destructive, irreversible, or externally visible actions.
const ALWAYS_ASK: &[&str] = &[
    // Communication with humans
    "gmail",
    "send_email",
    // External automation services
    "browser",
    "webfetch",
    // Repo/API actions
    "mcp",
];

/// Tools that always require permission in fast/auto modes (commits, pushes, deploys)
const COMMIT_LEVEL_TOOLS: &[&str] = &[
    // Git write operations
    "commit",
    "push",
    // These would be detected via bash command analysis in practice
];

// ---------------------------------------------------------------------------
// ToolClassification enum
// ---------------------------------------------------------------------------

/// Result of classifying a tool call against the mode system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolClassification {
    /// Tool is auto-allowed by current mode/override.
    AutoAllowed,

    /// Tool requires explicit permission.
    RequiresPermission,

    /// Tool is blocked and cannot be executed.
    Blocked,
}

impl ToolClassification {
    /// Whether tool can proceed without asking.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::AutoAllowed)
    }

    /// Whether permission prompt should be shown.
    pub fn needs_permission(&self) -> bool {
        matches!(self, Self::RequiresPermission)
    }
}

// ---------------------------------------------------------------------------
// ModeClassifier
// ---------------------------------------------------------------------------

/// Classifier for determining tool permissions based on mode.
///
/// Uses the mode and tool-specific overrides to determine whether
/// a tool should be auto-allowed, require permission, or be blocked.
#[derive(Debug, Clone)]
pub struct ModeClassifier {
    config: AgentModeConfig,
}

impl ModeClassifier {
    /// Create a new classifier with the given config.
    pub fn new(config: AgentModeConfig) -> Self {
        Self { config }
    }

    /// Create a classifier with default config and the specified mode.
    pub fn with_mode(mode: AgentMode) -> Self {
        Self::new(AgentModeConfig::with_mode(mode))
    }

    /// Get the current mode.
    pub fn mode(&self) -> AgentMode {
        self.config.mode
    }

    /// Update the current mode.
    pub fn set_mode(&mut self, mode: AgentMode) {
        self.config.mode = mode;
    }

    /// Get the current config.
    pub fn config(&self) -> &AgentModeConfig {
        &self.config
    }

    /// Set a tool-specific override.
    pub fn set_override(&mut self, tool: String, override_val: ToolOverride) {
        self.config.tool_overrides.insert(tool, override_val);
    }

    /// Remove a tool-specific override.
    pub fn remove_override(&mut self, tool: &str) -> Option<ToolOverride> {
        self.config.tool_overrides.remove(tool)
    }

    /// Classify a tool based on current mode and overrides.
    ///
    /// Returns whether the tool should be auto-allowed, require permission,
    /// or be blocked.
    pub fn classify(&self, tool_name: &str) -> ToolClassification {
        let tool_lower = tool_name.to_lowercase();

        // 1. Check tool-specific override (highest priority)
        if let Some(override_val) = self.config.get_override(&tool_lower) {
            return match override_val {
                ToolOverride::Auto => ToolClassification::AutoAllowed,
                ToolOverride::Ask => ToolClassification::RequiresPermission,
                ToolOverride::Block => ToolClassification::Blocked,
            };
        }

        // 2. Check always-ask list (enforced regardless of mode)
        if ALWAYS_ASK.iter().any(|&t| t == tool_lower) {
            return ToolClassification::RequiresPermission;
        }

        // 3. Check commit-level tools (require permission in fast/auto modes)
        if COMMIT_LEVEL_TOOLS.iter().any(|&t| t == tool_lower) {
            // In strict/interactive modes, these are handled by mode tier
            // In fast/auto modes, still require permission for git operations
            if matches!(self.config.mode, AgentMode::Fast | AgentMode::Auto) {
                return ToolClassification::RequiresPermission;
            }
        }

        // 4. Check mode-based tier
        let auto_allowed = match self.config.mode {
            AgentMode::Strict => STRICT_AUTO_ALLOWED,
            AgentMode::Interactive => INTERACTIVE_AUTO_ALLOWED,
            AgentMode::Fast => FAST_AUTO_ALLOWED,
            AgentMode::Auto => AUTO_AUTO_ALLOWED,
        };

        if auto_allowed.iter().any(|&t| t == tool_lower) {
            return ToolClassification::AutoAllowed;
        }

        // 5. Default: require permission
        ToolClassification::RequiresPermission
    }

    /// Check if a tool is auto-allowed.
    pub fn is_auto_allowed(&self, tool_name: &str) -> bool {
        self.classify(tool_name).is_allowed()
    }

    /// Check if a tool requires permission.
    pub fn needs_permission(&self, tool_name: &str) -> bool {
        self.classify(tool_name).needs_permission()
    }

    /// Check if a tool is blocked.
    pub fn is_blocked(&self, tool_name: &str) -> bool {
        self.classify(tool_name) == ToolClassification::Blocked
    }
}

impl Default for ModeClassifier {
    fn default() -> Self {
        Self::new(AgentModeConfig::default())
    }
}

// ---------------------------------------------------------------------------
// Helper functions
// ---------------------------------------------------------------------------

/// Quick classification check for a tool in a given mode.
pub fn classify_tool(tool_name: &str, mode: AgentMode) -> ToolClassification {
    let classifier = ModeClassifier::with_mode(mode);
    classifier.classify(tool_name)
}

/// Check if a tool would require permission in any mode.
pub fn always_requires_permission(tool_name: &str) -> bool {
    let tool_lower = tool_name.to_lowercase();
    ALWAYS_ASK.iter().any(|&t| t == tool_lower)
}

/// Check if a tool is a commit-level operation.
pub fn is_commit_level_tool(tool_name: &str) -> bool {
    let tool_lower = tool_name.to_lowercase();
    COMMIT_LEVEL_TOOLS.iter().any(|&t| t == tool_lower)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strict_mode_blocks_everything() {
        let classifier = ModeClassifier::with_mode(AgentMode::Strict);

        // Even read operations require permission in strict mode
        assert_eq!(classifier.classify("read"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("grep"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("bash"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("write"), ToolClassification::RequiresPermission);
    }

    #[test]
    fn test_interactive_mode_allows_reads() {
        let classifier = ModeClassifier::with_mode(AgentMode::Interactive);

        // Read operations are allowed
        assert_eq!(classifier.classify("read"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("grep"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("glob"), ToolClassification::AutoAllowed);

        // Write operations require permission
        assert_eq!(classifier.classify("write"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("edit"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("bash"), ToolClassification::RequiresPermission);
    }

    #[test]
    fn test_fast_mode_allows_edits() {
        let classifier = ModeClassifier::with_mode(AgentMode::Fast);

        // Reads and writes are allowed
        assert_eq!(classifier.classify("read"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("write"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("edit"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("bash"), ToolClassification::AutoAllowed);

        // Commits require permission
        assert_eq!(classifier.classify("commit"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("push"), ToolClassification::RequiresPermission);
    }

    #[test]
    fn test_auto_mode_allows_most_things() {
        let classifier = ModeClassifier::with_mode(AgentMode::Auto);

        // Most operations are allowed
        assert_eq!(classifier.classify("read"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("write"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("edit"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("bash"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("open"), ToolClassification::AutoAllowed);

        // Commits require permission
        assert_eq!(classifier.classify("commit"), ToolClassification::RequiresPermission);
        assert_eq!(classifier.classify("push"), ToolClassification::RequiresPermission);
    }

    #[test]
    fn test_always_ask_enforced() {
        // Always-ask tools require permission regardless of mode
        for mode in [AgentMode::Fast, AgentMode::Auto] {
            let classifier = ModeClassifier::with_mode(mode);
            assert_eq!(
                classifier.classify("gmail"),
                ToolClassification::RequiresPermission
            );
            assert_eq!(
                classifier.classify("browser"),
                ToolClassification::RequiresPermission
            );
        }
    }

    #[test]
    fn test_tool_override_auto() {
        let mut config = AgentModeConfig::with_mode(AgentMode::Strict);
        config.tool_overrides.insert("read".into(), ToolOverride::Auto);

        let classifier = ModeClassifier::new(config);

        // Even in strict mode, read is allowed with override
        assert_eq!(classifier.classify("read"), ToolClassification::AutoAllowed);
    }

    #[test]
    fn test_tool_override_ask() {
        let mut config = AgentModeConfig::with_mode(AgentMode::Auto);
        config.tool_overrides.insert("read".into(), ToolOverride::Ask);

        let classifier = ModeClassifier::new(config);

        // Even in auto mode, read requires permission with override
        assert_eq!(classifier.classify("read"), ToolClassification::RequiresPermission);
    }

    #[test]
    fn test_tool_override_block() {
        let mut config = AgentModeConfig::with_mode(AgentMode::Auto);
        config.tool_overrides.insert("bash".into(), ToolOverride::Block);

        let classifier = ModeClassifier::new(config);

        // Bash is blocked
        assert_eq!(classifier.classify("bash"), ToolClassification::Blocked);
    }

    #[test]
    fn test_classification_is_case_insensitive() {
        let classifier = ModeClassifier::with_mode(AgentMode::Interactive);

        assert_eq!(classifier.classify("READ"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("Read"), ToolClassification::AutoAllowed);
        assert_eq!(classifier.classify("read"), ToolClassification::AutoAllowed);
    }

    #[test]
    fn test_helper_functions() {
        assert!(always_requires_permission("gmail"));
        assert!(always_requires_permission("browser"));
        assert!(!always_requires_permission("read"));

        assert!(is_commit_level_tool("commit"));
        assert!(is_commit_level_tool("push"));
        assert!(!is_commit_level_tool("bash"));
    }

    #[test]
    fn test_mode_change() {
        let mut classifier = ModeClassifier::with_mode(AgentMode::Strict);
        assert!(!classifier.is_auto_allowed("read"));

        classifier.set_mode(AgentMode::Interactive);
        assert!(classifier.is_auto_allowed("read"));
    }

    #[test]
    fn test_classifier_default() {
        let classifier = ModeClassifier::default();
        assert_eq!(classifier.mode(), AgentMode::Interactive);
    }
}
