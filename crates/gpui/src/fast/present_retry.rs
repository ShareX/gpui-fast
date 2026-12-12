//! A frame the platform could not present, and the attempts to present it.
//!
//! A platform can draw a frame and fail to put it on screen: macOS's Metal
//! layer hands out no drawable while the window it draws into has no size
//! yet, for instance. The frame is then neither shown nor drawn again, and
//! the window stays blank until something else draws it. A window that
//! knows a presentation is owed asks for one with every frame request, until
//! the platform presents the frame or the attempts run out.

/// How many times a window asks for a presentation again after one failed.
///
/// A window that cannot be presented at all (it has no size, or nothing
/// shows it) must not ask for ever: the attempts run out, and the window
/// waits for the next draw, which a resize or another invalidation brings.
const MAX_ATTEMPTS: u32 = 10;

/// A frame that was drawn but not presented.
///
/// The window keeps one of these, and asks for a presentation again while it
/// is pending.
#[derive(Debug, Default, Clone, Copy)]
pub struct PresentRetry {
    /// Whether the window is asking for a presentation.
    pending: bool,
    /// How many presentations have failed in a row.
    attempts: u32,
}

impl PresentRetry {
    /// Records that the platform presented the frame: nothing is owed.
    pub fn presented(&mut self) {
        self.pending = false;
        self.attempts = 0;
    }

    /// Records that the platform could not present the frame.
    ///
    /// Returns whether the window should ask for the frame again. The
    /// attempts run out after a while, so a window that cannot be presented
    /// at all stops asking.
    pub fn failed(&mut self) -> bool {
        self.attempts = self.attempts.saturating_add(1);
        self.pending = self.attempts <= MAX_ATTEMPTS;
        self.pending
    }

    /// Whether the window is asking for a presentation.
    pub fn is_pending(&self) -> bool {
        self.pending
    }

    /// How many presentations have failed in a row.
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Forgets the frame the window is asking for.
    ///
    /// A resize draws the window again, and the layer may have a drawable by
    /// then, so the attempts start over.
    pub fn reset(&mut self) {
        self.pending = false;
        self.attempts = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_presented_a_frame_owes_nothing() {
        let mut retry = PresentRetry::default();
        assert!(!retry.is_pending());
        assert_eq!(retry.attempts(), 0);

        retry.failed();
        assert!(retry.is_pending());

        retry.presented();
        assert!(!retry.is_pending());
        assert_eq!(retry.attempts(), 0);
    }

    #[test]
    fn a_frame_the_platform_could_not_present_is_asked_for_again() {
        let mut retry = PresentRetry::default();

        assert!(retry.failed(), "the window asks for the frame again");
        assert!(retry.is_pending());
        assert_eq!(retry.attempts(), 1);
    }

    #[test]
    fn the_attempts_run_out() {
        let mut retry = PresentRetry::default();

        for attempt in 1..=MAX_ATTEMPTS {
            assert!(
                retry.failed(),
                "the window asks again while the attempts last ({attempt})"
            );
            assert!(retry.is_pending());
        }

        assert!(
            !retry.failed(),
            "the window stops asking once the attempts run out"
        );
        assert!(!retry.is_pending());
        assert_eq!(retry.attempts(), MAX_ATTEMPTS + 1);
    }

    #[test]
    fn a_presented_frame_starts_the_attempts_over() {
        let mut retry = PresentRetry::default();
        for _ in 0..MAX_ATTEMPTS {
            retry.failed();
        }

        retry.presented();
        assert_eq!(retry.attempts(), 0);
        assert!(
            retry.failed(),
            "the window asks for the frame again after one was presented"
        );
        assert_eq!(retry.attempts(), 1);
    }

    #[test]
    fn a_resize_starts_the_attempts_over() {
        let mut retry = PresentRetry::default();
        // The window stops asking once the attempts run out, which is the
        // failure after the last one that still asked.
        for _ in 0..=MAX_ATTEMPTS {
            retry.failed();
        }
        assert!(!retry.is_pending());

        retry.reset();
        assert!(!retry.is_pending());
        assert_eq!(retry.attempts(), 0);
        assert!(
            retry.failed(),
            "the window asks for the frame again after a resize"
        );
        assert_eq!(retry.attempts(), 1);
    }
}
