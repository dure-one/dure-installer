//! Horizontal scroll wrapper for datatable "operations" cells.

use egui::{Id, ScrollArea, Ui};

/// Run `add_contents` inside a horizontal-only scroll area so buttons never get
/// clipped when the operations column is narrower than its content.
/// `salt` must be unique per row (e.g. the row key) to avoid widget id clashes.
pub fn operations_scroll<R>(
    ui: &mut Ui,
    prefix: &str,
    row_key: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    // Keep `available_width()` inside the scroll area equal to the column width
    // (a horizontal scroll area would otherwise report an unbounded width).
    let column_width = ui.available_width();
    ScrollArea::horizontal()
        .id_salt(Id::new((prefix, row_key)))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(column_width);
            add_contents(ui)
        })
        .inner
}

/// Like [`operations_scroll`] but for text columns: wrapping is disabled so long
/// text extends and the horizontal scrollbar appears instead of word-wrapping.
pub fn column_scroll<R>(
    ui: &mut Ui,
    prefix: &str,
    row_key: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ScrollArea::horizontal()
        .id_salt(Id::new((prefix, row_key)))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            add_contents(ui)
        })
        .inner
}
