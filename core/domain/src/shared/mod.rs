//! The shared kernel: the few concepts every bounded context agrees on.

/// How the outside world should treat a broken business rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    /// The input violates the rule; `field` names the input to fix.
    InvalidInput { field: &'static str },
    /// The actor may not do this, whatever the input.
    Forbidden,
    /// The rule conflicts with the aggregate's current state.
    Conflict,
}

/// A broken business rule, with a code that clients can rely on across releases.
pub trait DomainRule: std::error::Error + Send + Sync + 'static {
    /// A stable, machine-readable code such as `change_management.invalid_gmud_number`.
    fn code(&self) -> &'static str;

    fn kind(&self) -> RuleKind;
}
