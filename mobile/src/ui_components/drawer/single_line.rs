//! Single-line text normalisation for drawer status values (no egui dependency).

/// Collapse all whitespace (including newlines) to single spaces and truncate to
/// `max_chars` characters, appending `…` when text was cut.
pub fn single_line(text: &str, max_chars: usize) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= max_chars {
        return collapsed;
    }
    let keep = max_chars.saturating_sub(1);
    let mut cut: String = collapsed.chars().take(keep).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newlines_become_spaces() {
        assert_eq!(single_line("a\nb\r\n c", 50), "a b c");
    }

    #[test]
    fn short_text_unchanged() {
        assert_eq!(single_line("ready", 50), "ready");
    }

    #[test]
    fn long_text_truncated_with_ellipsis() {
        let out = single_line(&"x".repeat(100), 10);
        assert_eq!(out.chars().count(), 10);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn multibyte_safe() {
        let out = single_line("가나다라마바사", 4);
        assert_eq!(out, "가나다…");
    }
}
