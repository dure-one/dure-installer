//! Pure rules for the per-row operation progress overlay (no egui).

/// An operation whose completion event never arrives stops showing progress after this.
pub const OPERATION_TIMEOUT_SECS: i64 = 120;

/// Whether the progress overlay should still be drawn for an operation that started
/// at `started_at` (unix seconds), given the current time `now`.
pub fn show_progress(started_at: i64, now: i64) -> bool {
    now.saturating_sub(started_at) < OPERATION_TIMEOUT_SECS
}

/// Label shown over the buttons while older log lines are being pulled.
pub const LOADING_OLDER_LOGS: &str = "Loading older logs";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_operation_shows_progress() {
        assert!(show_progress(1_000, 1_000));
        assert!(show_progress(1_000, 1_000 + OPERATION_TIMEOUT_SECS - 1));
    }

    #[test]
    fn overdue_operation_hides_progress() {
        assert!(!show_progress(1_000, 1_000 + OPERATION_TIMEOUT_SECS));
        assert!(!show_progress(1_000, 1_000 + 10_000));
    }

    #[test]
    fn clock_going_backwards_still_shows() {
        assert!(show_progress(2_000, 1_000));
    }
}
