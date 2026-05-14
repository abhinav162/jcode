//! Agent mode system for controlling tool permissions.
//!
//! This module provides a mode-based permission system that allows users
//! to control which actions the agent can perform automatically versus
//! which require explicit permission.
//!
//! ## Overview
//!
//! The mode system provides four levels of autonomy:
//!
//! | Mode | Description | Auto-allowed | Requires Permission |
//! |------|-------------|--------------|---------------------|
//! | **Strict** | Maximum control | None | Everything |
//! | **Interactive** | Balanced (default) | Reads, searches | Writes, bash, commits |
//! | **Fast** | Quick iteration | + Edits, bash | Commits, pushes, deploys |
//! | **Auto** | Maximum speed | Most operations | Destructive actions |
//!
//! ## Usage
//!
//! ```rust
//! use jcode::agent_mode::{AgentMode, ModeClassifier};
//! use jcode::config::AgentModeConfig;
//!
//! // Create a classifier with a specific mode
//! let classifier = ModeClassifier::with_mode(AgentMode::Interactive);
//!
//! // Classify a tool
//! if classifier.is_auto_allowed("read") {
//!     // Execute without asking
//! } else {
//!     // Request permission
//! }
//!
//! // Cycle modes
//! let next_mode = AgentMode::Interactive.cycle_next(); // -> Fast
//! ```
//!
//! ## Configuration
//!
//! The mode can be configured in `~/.jcode/config.toml`:
//!
//! ```toml
//! [agent_mode]
//! mode = "interactive"
//!
//! [agent_mode.tool_overrides]
//! # Allow bash without asking in any mode
//! bash = "auto"
//! # Always ask before reading files
//! read = "ask"
//!
//! [agent_mode.batch_approval]
//! max_batch_size = 20
//! default_batch_size = 5
//! ```
//!
//! ## Integration Points
//!
//! The mode system integrates with:
//!
//! - **Safety System** (`safety`): Mode classifier adds an additional permission layer
//! - **Session State** (`session`): Mode is persisted per-session
//! - **TUI** (`tui`): Mode indicator shows current mode in status bar

mod classifier;

pub use classifier::{classify_tool, always_requires_permission, is_commit_level_tool, ModeClassifier, ToolClassification};
pub use crate::config::{AgentMode, AgentModeConfig, BatchApprovalConfig, ToolOverride};
