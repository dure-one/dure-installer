//! Pure paging logic for drawer log views (no egui dependency).
//!
//! Logs open at their last [`LOG_PAGE`] lines pinned to the bottom. When the user
//! scrolls up far enough, [`LogWindow::grow`] reveals the previous page.

use std::ops::Range;

/// Lines shown on first load and added per "load older" step.
pub const LOG_PAGE: usize = 200;

/// Load older lines once the scroll position is within this fraction of the
/// scrollable range measured from the top (i.e. the user scrolled up 80%).
pub const LOAD_OLDER_FRACTION: f32 = 0.2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogWindow {
    shown: usize,
}

impl Default for LogWindow {
    fn default() -> Self {
        Self { shown: LOG_PAGE }
    }
}

impl LogWindow {
    /// Index range of the lines to display out of `total` lines (always the newest).
    pub fn range(&self, total: usize) -> Range<usize> {
        total.saturating_sub(self.shown)..total
    }

    pub fn has_older(&self, total: usize) -> bool {
        total > self.shown
    }

    /// Reveal one more page of older lines. Returns how many lines were added.
    pub fn grow(&mut self, total: usize) -> usize {
        if !self.has_older(total) {
            return 0;
        }
        let added = LOG_PAGE.min(total - self.shown);
        self.shown += added;
        added
    }
}

/// True when the user is close enough to the top to want older lines.
///
/// "Close" is the top 20% of the scrollable range, but never more than one
/// viewport height: a pure percentage grows with every page appended, so on a long
/// log it would fire far from the top (and just after a prepend, while the
/// anchored view is still well below it).
pub fn should_load_older(offset_y: f32, content_height: f32, viewport_height: f32) -> bool {
    let max_offset = content_height - viewport_height;
    max_offset > 0.0 && offset_y <= (max_offset * LOAD_OLDER_FRACTION).min(viewport_height)
}

/// Edge detector for "reached the top": fires once per visit.
///
/// Returns `(fire, disarmed)`. Without it a page that is added while the view is
/// still near the top would immediately trigger the next one and fetch the whole
/// file without the user scrolling.
pub fn top_gate(near_top: bool, disarmed: bool) -> (bool, bool) {
    if near_top {
        (!disarmed, true)
    } else {
        (false, false)
    }
}

/// Seconds between automatic refreshes of the newest lines while at the bottom.
pub const REFRESH_SECS: f64 = 5.0;

/// What a log view asks the owner to fetch from the remote (`tail -n limit`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogRequest {
    /// Previous page, requested when the user reaches the top.
    Older(usize),
    /// Newest lines, requested periodically while the user sits at the bottom.
    Latest(usize),
}

impl LogRequest {
    pub fn limit(self) -> usize {
        match self {
            Self::Older(n) | Self::Latest(n) => n,
        }
    }
}

/// True when the scroll position is at (or within a couple of pixels of) the end,
/// including content that fits without scrolling.
pub fn is_at_bottom(offset_y: f32, content_height: f32, viewport_height: f32) -> bool {
    let max_offset = content_height - viewport_height;
    max_offset <= 0.0 || offset_y >= max_offset - 2.0
}

/// Whether the newest lines should be refreshed now: user at the bottom, no fetch
/// in flight, and [`REFRESH_SECS`] passed since the last request.
pub fn latest_refresh_due(at_bottom: bool, pending: bool, secs_since_last: f64) -> bool {
    at_bottom && !pending && secs_since_last >= REFRESH_SECS
}

/// Decide whether the remote must be asked for older lines.
///
/// Only when the user is at the top, every line already held is shown, no fetch
/// is in flight and the remote is not known to be exhausted. Returns the `tail -n`
/// size to request (everything held plus one more page).
pub fn older_fetch_limit(
    window: &LogWindow,
    total: usize,
    at_top: bool,
    pending: bool,
    exhausted: bool,
) -> Option<usize> {
    (at_top && !pending && !exhausted && !window.has_older(total)).then_some(total + LOG_PAGE)
}

/// Level filter shared by all drawers: "All" or a `[LEVEL]` tag in the line.
pub fn matches_level(line: &str, filter: &str) -> bool {
    filter == "All" || line.contains(&format!("[{filter}]"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_load_shows_last_200_lines() {
        let w = LogWindow::default();
        assert_eq!(w.range(1000), 800..1000);
    }

    #[test]
    fn short_log_shows_everything() {
        let w = LogWindow::default();
        assert_eq!(w.range(50), 0..50);
        assert!(!w.has_older(50));
    }

    #[test]
    fn grow_loads_previous_200() {
        let mut w = LogWindow::default();
        assert_eq!(w.grow(1000), 200);
        assert_eq!(w.range(1000), 600..1000);
    }

    #[test]
    fn grow_takes_only_what_is_left() {
        let mut w = LogWindow::default();
        assert_eq!(w.grow(250), 50);
        assert_eq!(w.range(250), 0..250);
        assert_eq!(w.grow(250), 0, "nothing older remains");
    }

    #[test]
    fn grow_keeps_window_anchored_when_new_lines_arrive() {
        let mut w = LogWindow::default();
        w.grow(1000);
        // 10 new lines appended: still shows the newest 400
        assert_eq!(w.range(1010), 610..1010);
    }

    #[test]
    fn load_older_triggers_after_scrolling_up_80_percent() {
        // content 1000, viewport 200 => max offset 800
        assert!(!should_load_older(800.0, 1000.0, 200.0), "at bottom");
        assert!(!should_load_older(400.0, 1000.0, 200.0), "halfway");
        assert!(
            !should_load_older(161.0, 1000.0, 200.0),
            "just short of 80%"
        );
        assert!(should_load_older(160.0, 1000.0, 200.0), "80% up");
        assert!(should_load_older(0.0, 1000.0, 200.0), "top");
    }

    #[test]
    fn load_older_never_triggers_when_content_fits() {
        assert!(!should_load_older(0.0, 100.0, 200.0));
        assert!(!should_load_older(0.0, 200.0, 200.0));
    }

    #[test]
    fn fetch_older_requests_held_plus_one_page() {
        let w = LogWindow::default();
        assert_eq!(older_fetch_limit(&w, 200, true, false, false), Some(400));
    }

    #[test]
    fn no_fetch_while_memory_still_has_older_lines() {
        let w = LogWindow::default();
        assert_eq!(older_fetch_limit(&w, 500, true, false, false), None);
    }

    #[test]
    fn no_fetch_when_not_at_top_pending_or_exhausted() {
        let w = LogWindow::default();
        assert_eq!(older_fetch_limit(&w, 200, false, false, false), None);
        assert_eq!(older_fetch_limit(&w, 200, true, true, false), None);
        assert_eq!(older_fetch_limit(&w, 200, true, false, true), None);
    }

    #[test]
    fn long_log_triggers_within_one_viewport_of_top() {
        // content 20000, viewport 200: 20% would be 3960px, capped at 200
        assert!(should_load_older(200.0, 20000.0, 200.0));
        assert!(!should_load_older(201.0, 20000.0, 200.0));
        assert!(!should_load_older(3000.0, 20000.0, 200.0));
    }

    #[test]
    fn gate_fires_once_per_visit_to_the_top() {
        let (fire, d) = top_gate(true, false);
        assert!(fire);
        assert_eq!(
            top_gate(true, d),
            (false, true),
            "still near top: no cascade"
        );
        assert_eq!(top_gate(false, d), (false, false), "scrolled away re-arms");
        assert_eq!(top_gate(true, false).0, true, "next visit fires again");
    }

    #[test]
    fn bottom_detection() {
        assert!(is_at_bottom(800.0, 1000.0, 200.0));
        assert!(is_at_bottom(799.0, 1000.0, 200.0), "within 2px");
        assert!(!is_at_bottom(700.0, 1000.0, 200.0));
        assert!(is_at_bottom(0.0, 100.0, 200.0), "content fits");
    }

    #[test]
    fn refresh_due_only_at_bottom_idle_and_after_5s() {
        assert!(latest_refresh_due(true, false, 5.0));
        assert!(!latest_refresh_due(true, false, 4.9));
        assert!(
            !latest_refresh_due(false, false, 60.0),
            "scrolled up: no refresh"
        );
        assert!(!latest_refresh_due(true, true, 60.0), "fetch in flight");
    }

    #[test]
    fn request_limit() {
        assert_eq!(LogRequest::Older(400).limit(), 400);
        assert_eq!(LogRequest::Latest(200).limit(), 200);
    }

    #[test]
    fn level_filter() {
        assert!(matches_level("12:00:00 [INFO] hi", "All"));
        assert!(matches_level("12:00:00 [INFO] hi", "INFO"));
        assert!(!matches_level("12:00:00 [INFO] hi", "ERROR"));
    }
}
