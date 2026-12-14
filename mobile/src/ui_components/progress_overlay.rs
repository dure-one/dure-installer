//! Indeterminate progress bar drawn over a row's operation buttons.

use egui::{Rect, Ui};

/// Draw `label` plus an indeterminate bar covering `column_width` x 30px
/// starting at `top_left` (usually `ui.cursor().min` taken before the buttons
/// were added).  Renders on the same layer as the caller so it never floats
/// above modal dialogs.
pub fn operation_overlay(ui: &mut Ui, top_left: egui::Pos2, column_width: f32, label: &str) {
    use egui_material3::{linear_progress, theme::get_global_color};

    let rect = Rect::from_min_size(top_left, egui::vec2(column_width, 30.0));
    ui.painter().rect_filled(
        rect,
        egui::Rounding::same(4),
        get_global_color("surfaceContainer"),
    );
    ui.allocate_ui_at_rect(rect, |ui| {
        ui.add_space(2.0);
        ui.label(label);
        ui.add(
            linear_progress()
                .indeterminate(true)
                .width((column_width - 20.0).max(20.0))
                .height(4.0)
                .four_color_enabled(true),
        );
    });
}
