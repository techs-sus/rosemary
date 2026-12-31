/// CFRunLoop owns autorelease-pool bracketing for run-loop iterations.
/// AppKit keeps a turn guard so `turn()` can bracket its own larger scope.

/// Marks an AppKit turn as active on this thread while the guard lives.
pub(crate) struct TurnGuard;

impl TurnGuard {
    pub(crate) fn enter() -> Self {
        Self
    }
}

/// Retained for compatibility; CFRunLoop owns pool bracketing.
pub(crate) fn install() {}

/// Retained for compatibility; CFRunLoop owns pool bracketing.
pub(crate) fn ensure_mode(_mode: &str) {}
