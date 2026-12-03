use super::log_window::{
    is_at_bottom, latest_refresh_due, matches_level, older_fetch_limit, should_load_older,
    top_gate, LogRequest, LogWindow,
};
use eframe::egui::{self, Id, ScrollArea, Ui};
use egui_i18n::tr;

/// Log display shared by every drawer: heading + level filter, newest 200 lines
/// pinned to the bottom, 200 older lines on each scroll-up. Neutral colours only.
pub struct LogsRenderer {
    title: String,
    refresh_interval_secs: u64,
    max_height: f32,
    key: String,
}

/// Per-view state kept in egui temp data.
#[derive(Clone, Default)]
struct LogViewState {
    window: LogWindow,
    /// Line index (in the unfiltered list) to scroll to after older lines were prepended.
    anchor: Option<usize>,
    /// Frames rendered; the first frame has no layout yet so never pages.
    frames: u32,
    /// In-flight remote fetch and when it was issued.
    pending: Option<(LogRequest, std::time::Instant)>,
    /// When the newest lines were last requested (None until first frame).
    last_refresh: Option<std::time::Instant>,
    /// The remote has no older lines.
    exhausted: bool,
    /// A page was already triggered during this visit to the top.
    disarmed: bool,
    /// Older lines just arrived: reveal them (anchored) on the next frame.
    reveal_older: bool,
}

/// A fetch that never answers is forgotten after this long.
const PENDING_TIMEOUT_SECS: u64 = 30;

const LEVELS: [&str; 5] = ["All", "DEBUG", "INFO", "WARN", "ERROR"];

impl LogsRenderer {
    /// Create a new LogsRenderer with a title
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            refresh_interval_secs: 1,
            max_height: 400.0,
            key: String::new(),
        }
    }

    /// Set the auto-refresh interval in seconds (default 1)
    pub fn refresh_interval(mut self, secs: u64) -> Self {
        self.refresh_interval_secs = secs;
        self
    }

    /// Set the maximum height of the log area (default 400.0)
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// Identify the row this view belongs to (host, project, domain, site) so each
    /// row keeps its own paging and filter state.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Show logs with auto-refresh, returns true if should refresh
    pub fn show(&self, ui: &mut Ui, logs: &[String], refresh_trigger_id: Id) -> bool {
        // Auto-refresh logic
        let refresh_id = ui.id().with("log_refresh");
        let now = std::time::Instant::now();
        let should_refresh = ui.data(|d| {
            d.get_temp::<std::time::Instant>(refresh_id)
                .map(|last| now.duration_since(last).as_secs() >= self.refresh_interval_secs)
                .unwrap_or(true)
        });

        if should_refresh {
            ui.data_mut(|d| {
                d.insert_temp(refresh_id, now);
                d.insert_temp(refresh_trigger_id, ());
            });
        }

        let state_id = Id::new(("drawer_log_state", &self.key));
        let filter_id = Id::new(("drawer_log_filter", &self.key));
        let mut state: LogViewState = ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
        let mut filter: String = ui
            .data(|d| d.get_temp(filter_id))
            .unwrap_or_else(|| "All".to_string());

        ui.horizontal(|ui| {
            ui.heading(&self.title);
            ui.add_space(8.0);
            ui.label(tr!("platform-drawer-logs-level"));
            egui::ComboBox::from_id_salt(("drawer_log_level", &self.key))
                .selected_text(&filter)
                .show_ui(ui, |ui| {
                    for level in LEVELS {
                        ui.selectable_value(&mut filter, level.to_string(), level);
                    }
                });
        });
        ui.separator();

        if logs.is_empty() {
            ui.label(tr!("logs-no-logs-yet"));
        } else {
            show_lines(ui, &self.key, self.max_height, logs, &filter, &mut state);
        }

        ui.data_mut(|d| {
            d.insert_temp(state_id, state);
            d.insert_temp(filter_id, filter);
        });
        should_refresh
    }
}

/// Body-only paged view (no heading/filter) for text blobs such as config, nft,
/// host and docker output. `key` must be unique per view.
pub fn show_text_body(ui: &mut Ui, key: &str, text: &str, max_height: f32) {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    show_log_body(ui, key, &lines, max_height);
}

/// Key shared by the view and the code that reports fetch results.
pub fn log_view_key(service: &str, file: &str, site: &str) -> String {
    format!("{service}_{file}_{site}")
}

/// Report that the remote answered an older-lines request for view `key` with
/// which added `added` new lines. An older-page answer decides whether more history
/// exists; a latest-lines answer only releases the view for the next refresh.
pub fn finish_log_fetch(ui: &Ui, key: &str, added: usize) {
    let state_id = Id::new(("drawer_log_state", key));
    ui.data_mut(|d| {
        if let Some(mut state) = d.get_temp::<LogViewState>(state_id) {
            match state.pending.take() {
                Some((LogRequest::Older(_), _)) => {
                    state.exhausted = crate::calc::log_merge::is_exhausted(added);
                    state.reveal_older = added > 0;
                }
                // Count the 5s from when the answer arrived, not from when it was
                // asked: a slow remote would otherwise be re-polled back to back.
                Some((LogRequest::Latest(_), _)) => {
                    state.last_refresh = Some(std::time::Instant::now());
                }
                None => {}
            }
            d.insert_temp(state_id, state);
        }
    });
}

/// Body-only paged view of log lines: newest 200 pinned to bottom, older pages on
/// scroll-up, newest lines refreshed every 5s while at the bottom. Returns the
/// remote fetch the owner should perform, if any.
pub fn show_log_body(
    ui: &mut Ui,
    key: &str,
    lines: &[String],
    max_height: f32,
) -> Option<LogRequest> {
    let state_id = Id::new(("drawer_log_state", key));
    let mut state: LogViewState = ui.data(|d| d.get_temp(state_id)).unwrap_or_default();
    let request = show_lines(ui, key, max_height, lines, "All", &mut state);
    ui.data_mut(|d| d.insert_temp(state_id, state));
    request
}

fn show_lines(
    ui: &mut Ui,
    key: &str,
    max_height: f32,
    logs: &[String],
    filter: &str,
    state: &mut LogViewState,
) -> Option<LogRequest> {
        if std::mem::take(&mut state.reveal_older) && state.window.has_older(logs.len()) {
            let before = state.window.range(logs.len()).start;
            state.window.grow(logs.len());
            state.anchor = Some(before);
        }
        let range = state.window.range(logs.len());
        let first_index = range.start;
        let anchor = state.anchor.take();

        let output = ScrollArea::vertical()
            .id_salt(("drawer_log_scroll", &key))
            .auto_shrink([false, false])
            .max_height(max_height)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for (offset, line) in logs[range].iter().enumerate() {
                    if !matches_level(line, filter) {
                        continue;
                    }
                    let response = ui.label(egui::RichText::new(line).monospace());
                    if anchor == Some(first_index + offset) {
                        response.scroll_to_me(Some(egui::Align::TOP));
                    }
                }
            });

        state.frames = state.frames.saturating_add(1);
        let near_top = state.frames > 2
            && should_load_older(
                output.state.offset.y,
                output.content_size.y,
                output.inner_rect.height(),
            );
        // One page per trip to the top: the user must scroll away before the next.
        let (fire, disarmed) = top_gate(near_top, state.disarmed);
        state.disarmed = disarmed;

        if state
            .pending
            .is_some_and(|(_, at)| at.elapsed().as_secs() >= PENDING_TIMEOUT_SECS)
        {
            state.pending = None;
        }
        let mut request = None;
        if fire {
            if state.window.has_older(logs.len()) {
                // Keep the previously-first visible line in view after prepending.
                let before = state.window.range(logs.len()).start;
                state.window.grow(logs.len());
                state.anchor = Some(before);
            } else {
                request = older_fetch_limit(
                    &state.window,
                    logs.len(),
                    true,
                    state.pending.is_some(),
                    state.exhausted,
                )
                .map(LogRequest::Older);
                if let Some(req) = request {
                    log::info!("[logpage] top reached, requesting tail -n {}", req.limit());
                }
            }
        }

        // Auto-refresh the newest lines while the user sits at the bottom.
        let at_bottom = state.frames > 2
            && is_at_bottom(
                output.state.offset.y,
                output.content_size.y,
                output.inner_rect.height(),
            );
        let last = *state
            .last_refresh
            .get_or_insert_with(std::time::Instant::now);
        let since = last.elapsed().as_secs_f64();
        if request.is_none()
            && latest_refresh_due(at_bottom, state.pending.is_some(), since)
        {
            log::info!("[logpage] at bottom, refreshing latest {} lines", crate::calc::log_merge::LOG_CHUNK);
            request = Some(LogRequest::Latest(crate::calc::log_merge::LOG_CHUNK));
            state.last_refresh = Some(std::time::Instant::now());
        }
        if at_bottom && state.pending.is_none() {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(
                (super::log_window::REFRESH_SECS - since).clamp(0.2, super::log_window::REFRESH_SECS),
            ));
        }
        if let Some(req) = request {
            state.pending = Some((req, std::time::Instant::now()));
        }
        request
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logs_renderer_new() {
        let renderer = LogsRenderer::new("Test Logs");
        assert_eq!(renderer.title, "Test Logs");
        assert_eq!(renderer.refresh_interval_secs, 1);
        assert_eq!(renderer.max_height, 400.0);
    }

    #[test]
    fn test_logs_renderer_refresh_interval() {
        let renderer = LogsRenderer::new("Logs").refresh_interval(5);
        assert_eq!(renderer.refresh_interval_secs, 5);
    }

    #[test]
    fn test_logs_renderer_max_height() {
        let renderer = LogsRenderer::new("Logs").max_height(600.0);
        assert_eq!(renderer.max_height, 600.0);
    }

    #[test]
    fn test_logs_renderer_builder_chain() {
        let renderer = LogsRenderer::new("Logs")
            .refresh_interval(2)
            .max_height(500.0);
        assert_eq!(renderer.title, "Logs");
        assert_eq!(renderer.refresh_interval_secs, 2);
        assert_eq!(renderer.max_height, 500.0);
    }

    #[test]
    fn test_logs_renderer_title_from_string() {
        let renderer = LogsRenderer::new("SSH Logs".to_string());
        assert_eq!(renderer.title, "SSH Logs");
    }

    #[test]
    fn test_logs_renderer_no_emojis_in_title() {
        let renderer = LogsRenderer::new("Logs");
        assert!(!renderer.title.contains('✓'));
        assert!(!renderer.title.contains('✗'));
        assert!(!renderer.title.contains('⚠'));
    }
}
