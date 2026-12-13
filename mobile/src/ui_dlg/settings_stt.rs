#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default)]
pub struct DlgSettings {
    pub open: bool,
    // Action results
    pub save_clicked: bool,
    pub theme_to_apply: Option<String>,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dlg_settings_default() {
        let dlg = DlgSettings::default();
        assert!(!dlg.open);
        assert!(!dlg.save_clicked);
        assert!(dlg.theme_to_apply.is_none());
    }
}
