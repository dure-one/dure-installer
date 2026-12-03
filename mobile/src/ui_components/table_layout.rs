//! Layout helpers shared by the four datatable tabs (platform, ssh, dns, mycart).

/// Smallest window width the app allows.
pub const MIN_WINDOW_WIDTH: f32 = 400.0;

/// `egui_material3` datatable narrow threshold and drawer arrow widths.
const NARROW_TABLE_WIDTH: f32 = 500.0;
const ARROW_WIDE: f32 = 32.0;
const ARROW_NARROW: f32 = 20.0;
/// Narrowest operations column; its content scrolls horizontally beyond this.
const MIN_SECOND_COLUMN: f32 = 100.0;

/// Width of the drawer-arrow column the datatable adds on top of our columns.
fn drawer_arrow_width(columns_total: f32) -> f32 {
    if columns_total + ARROW_WIDE < NARROW_TABLE_WIDTH {
        ARROW_NARROW
    } else {
        ARROW_WIDE
    }
}

/// Split `available` (the width the table may occupy) into two column widths so
/// that `col1 + col2 + drawer arrow == available`, i.e. the table's right edge
/// lines up with the window's right margin.
///
/// The first column is `ratio` of the space, at least `min_first`, but never
/// more than half so the operations column keeps room on narrow windows.
pub fn column_widths(available: f32, min_first: f32, ratio: f32) -> (f32, f32) {
    let available = available.max(0.0);
    // Pick the arrow width the datatable will really use for these columns.
    let arrow = if available - ARROW_NARROW + ARROW_WIDE < NARROW_TABLE_WIDTH {
        ARROW_NARROW
    } else {
        ARROW_WIDE
    };
    let columns = (available - arrow).max(MIN_SECOND_COLUMN * 2.0);
    debug_assert!(drawer_arrow_width(columns) >= ARROW_NARROW);
    let first = (columns * ratio)
        .max(min_first)
        .min(columns * 0.5)
        .min(columns - MIN_SECOND_COLUMN)
        .max(0.0);
    (first, columns - first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(avail: f32, min_first: f32, ratio: f32) -> f32 {
        let (a, b) = column_widths(avail, min_first, ratio);
        a + b + drawer_arrow_width(a + b)
    }

    #[test]
    fn table_fills_available_width_when_wide() {
        for avail in [500.0, 640.0, 800.0, 1200.0] {
            assert!(
                (total(avail, 250.0, 0.3) - avail).abs() < 0.01,
                "avail={avail}"
            );
        }
    }

    #[test]
    fn table_fills_available_width_when_narrow() {
        for avail in [360.0, 400.0, 450.0] {
            assert!(
                (total(avail, 250.0, 0.3) - avail).abs() < 0.01,
                "avail={avail}"
            );
        }
    }

    #[test]
    fn table_never_overflows() {
        let mut avail = 300.0;
        while avail < 1500.0 {
            assert!(total(avail, 250.0, 0.3) <= avail + 0.01, "avail={avail}");
            avail += 7.0;
        }
    }

    #[test]
    fn first_column_respects_minimum_when_wide() {
        let (a, _) = column_widths(800.0, 250.0, 0.3);
        assert!(a >= 250.0);
    }

    #[test]
    fn first_column_shrinks_on_narrow_window() {
        let (a, b) = column_widths(360.0, 250.0, 0.3);
        assert!(a <= b + 0.01, "first {a} second {b}");
        assert!(b >= 100.0);
    }

    #[test]
    fn min_window_width_is_400() {
        assert_eq!(MIN_WINDOW_WIDTH, 400.0);
    }
}
