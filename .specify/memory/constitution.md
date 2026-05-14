# Jcode Constitution

## Core Principles

### I. Performance First
Jcode is built for performance - every millisecond matters. All changes must:
- Avoid introducing unnecessary allocations or clones
- Consider memory usage impact (target: <30MB baseline)
- Profile before optimizing premature optimizations
- Maintain sub-50ms first-input latency

### II. Rust Best Practices
- Use idiomatic Rust patterns
- Leverage the type system for safety
- Prefer `Result` over panics in library code
- Document public APIs with rustdoc
- Run `cargo clippy` and address warnings

### III. Backward Compatibility
- Config file changes must not break existing setups
- CLI flags should remain stable
- Deprecation requires proper migration path
- Version changes follow semver

### IV. Extensibility
- New features integrate with existing systems cleanly
- Avoid tight coupling between unrelated components
- Use trait-based abstractions for flexibility
- Support both programmatic and config-based configuration

### V. User Experience
- Error messages should be actionable, not cryptic
- Default settings should work for 80% of users
- Complex features need clear documentation
- TUI must remain responsive during operations

## Architecture Constraints

### Code Organization
- `src/` - Main application code
- `crates/` - Reusable libraries
- `docs/` - Architecture and feature documentation
- Tests mirror source structure

### Key Invariants
- Single ambient instance at a time
- Interactive sessions take priority over ambient
- Safety system gates all dangerous actions
- Tool calls are classified into tiers

## Development Workflow

### Testing Requirements
- Unit tests for new functionality
- Integration tests for cross-component changes
- Manual testing for TUI changes
- No breaking changes without migration

### Code Review Standards
- All changes reviewed by maintainer
- Clippy must pass with no warnings
- Documentation updated for public APIs
- Changelog entries for user-facing changes

## Governance

This constitution guides all development decisions. When in conflict:
1. Performance and user experience trump convenience
2. Backward compatibility requires strong justification to break
3. Security and safety concerns override other considerations
4. Simplicity preferred over complexity when solutions are equivalent

**Version**: 1.0.0 | **Ratified**: 2025-05-14 | **Last Amended**: 2025-05-14
