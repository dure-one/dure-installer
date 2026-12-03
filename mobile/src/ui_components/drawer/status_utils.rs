use eframe::egui::{self, Color32, RichText, Ui};

/// A status line: `label: value` on exactly one line, neutral colour, never wrapped.
///
/// `warning()` / `error()` are kept for call-site readability but intentionally do
/// not change colour: all drawer tabs share the same look.
pub struct StatusLine {
    label: String,
    value: String,
}

impl StatusLine {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }

    pub fn warning(self) -> Self {
        self
    }

    pub fn error(self) -> Self {
        self
    }

    pub fn show(&self, ui: &mut Ui) {
        use egui_material3::theme::get_global_color;
        let text = super::single_line::single_line(&format!("{}: {}", self.label, self.value), 400);
        ui.add(
            egui::Label::new(RichText::new(&text).color(get_global_color("onSurface")))
                .truncate(),
        )
        .on_hover_text(format!("{}: {}", self.label, self.value));
        ui.add_space(4.0);
    }
}

/// Format elapsed time in human-readable form
pub fn format_elapsed(seconds: i64) -> String {
    if seconds < 60 {
        "just now".to_string()
    } else if seconds < 3600 {
        let mins = seconds / 60;
        format!("{} min{} ago", mins, if mins == 1 { "" } else { "s" })
    } else if seconds < 86400 {
        let hours = seconds / 3600;
        format!("{} hour{} ago", hours, if hours == 1 { "" } else { "s" })
    } else {
        let days = seconds / 86400;
        format!("{} day{} ago", days, if days == 1 { "" } else { "s" })
    }
}

/// Get color based on staleness (for refresh timestamps)
pub fn staleness_color(seconds: i64, _ui: &Ui) -> Color32 {
    use egui_material3::theme::get_global_color;
    if seconds < 3600 {
        get_global_color("onSurface")
    } else {
        Color32::from_rgb(255, 193, 7) // Warning color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_elapsed() {
        assert_eq!(format_elapsed(30), "just now");
        assert_eq!(format_elapsed(120), "2 mins ago");
        assert_eq!(format_elapsed(7200), "2 hours ago");
        assert_eq!(format_elapsed(172800), "2 days ago");
    }

    #[test]
    fn test_format_elapsed_edge_cases() {
        // Just under 60 seconds
        assert_eq!(format_elapsed(59), "just now");
        // Exactly 60 seconds
        assert_eq!(format_elapsed(60), "1 min ago");
        // Just under 1 hour
        assert_eq!(format_elapsed(3599), "59 mins ago");
        // Exactly 1 hour
        assert_eq!(format_elapsed(3600), "1 hour ago");
        // Just under 1 day
        assert_eq!(format_elapsed(86399), "23 hours ago");
        // Exactly 1 day
        assert_eq!(format_elapsed(86400), "1 day ago");
    }

    #[test]
    fn test_status_line_new() {
        let status = StatusLine::new("Status", "Connected");
        assert_eq!(status.label, "Status");
        assert_eq!(status.value, "Connected");
    }

    #[test]
    fn test_status_line_warning() {
        let status = StatusLine::new("Status", "Warning").warning();
        assert_eq!(status.label, "Status");
        assert_eq!(status.value, "Warning");
    }

    #[test]
    fn test_status_line_error() {
        let status = StatusLine::new("Status", "Error").error();
        assert_eq!(status.label, "Status");
        assert_eq!(status.value, "Error");
    }

    #[test]
    fn test_status_line_no_emojis() {
        let status = StatusLine::new("Connection", "Failed").error();
        let text = format!("{}: {}", status.label, status.value);
        // Verify no emoji characters are present
        assert!(!text.contains('✓'));
        assert!(!text.contains('✗'));
        assert!(!text.contains('⚠'));
        assert!(!text.contains('❌'));
        assert!(!text.contains('✅'));
    }

    #[test]
    fn test_format_elapsed_no_emojis() {
        let formatted = format_elapsed(30);
        assert!(!formatted.contains('✓'));
        assert!(!formatted.contains('⏱'));
        assert!(!formatted.contains('⌚'));
    }
}
