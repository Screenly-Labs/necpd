//! Cooperative cancellation for long, multi-command operations.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A flag another thread can raise to stop a [`Monitor`](crate::Monitor)
/// between commands.
///
/// Attach it with [`Monitor::set_cancel_token`](crate::Monitor::set_cancel_token).
/// The monitor checks it before sending each command and while waiting to
/// retry one, and fails with [`Error::Cancelled`](crate::Error::Cancelled)
/// once it is raised. A command already on the wire is allowed to finish,
/// so cancellation takes effect within about one command round-trip and
/// never leaves a half-read reply on the line.
///
/// ```
/// let token = necpd::CancelToken::new();
/// let other = token.clone();
/// assert!(!token.is_cancelled());
/// other.cancel();
/// assert!(token.is_cancelled());
/// ```
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// A token that has not been cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Ask every monitor holding this token (or a clone of it) to stop.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether [`cancel`](Self::cancel) has been called.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}
