//! Per-row id salts for drawer tab bars.
//!
//! `egui_material3` derives tab widget ids from the salt only (not from the
//! parent `Ui`), so a static salt makes every row's drawer clash on ids once a
//! table has two or more rows.

/// Build a tab-bar id salt unique to one table row.
///
/// The `|` separator keeps `("a_b","c")` and `("a","b_c")` distinct.
pub fn drawer_tab_salt(prefix: &str, row_key: &str) -> String {
    format!("{}|{}", prefix, row_key)
}

#[cfg(test)]
mod tests {
    use super::drawer_tab_salt;

    #[test]
    fn salt_differs_per_row() {
        assert_ne!(
            drawer_tab_salt("platform_drawer_tabs", "proj-a"),
            drawer_tab_salt("platform_drawer_tabs", "proj-b")
        );
    }

    #[test]
    fn salt_differs_per_prefix() {
        assert_ne!(
            drawer_tab_salt("ssh_drawer_tabs", "x"),
            drawer_tab_salt("dns_drawer_tabs", "x")
        );
    }

    #[test]
    fn salt_is_stable_for_same_row() {
        assert_eq!(
            drawer_tab_salt("ssh_drawer_tabs", "root@1.2.3.4"),
            drawer_tab_salt("ssh_drawer_tabs", "root@1.2.3.4")
        );
    }

    #[test]
    fn salt_has_no_ambiguous_join() {
        assert_ne!(drawer_tab_salt("a_b", "c"), drawer_tab_salt("a", "b_c"));
    }
}
