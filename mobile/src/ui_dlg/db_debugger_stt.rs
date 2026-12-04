//! Profile debugger dialog state

#[derive(Default, PartialEq, Clone, Debug)]
pub enum ProfileDebugTab {
    #[default]
    Config,
    Keyring,
    Database,
}

#[derive(Default)]
pub struct DlgDbDebugger {
    pub open: bool,
    pub active_tab: ProfileDebugTab,
    // Config tab
    pub config_text: String,
    pub config_loaded: bool,
    // Keyring tab
    pub keyring_entries: Vec<crate::calc::keyring::KeyEntry>,
    pub keyring_loaded: bool,
    // Database tab
    pub selected_table: String,
    pub table_names: Vec<String>,
    pub table_data: Vec<Vec<String>>,
    pub column_names: Vec<String>,
    pub error_message: Option<String>,
    pub key_sequence_count: u8,
    pub last_key_time: f64,
    pub data_loaded: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let state = DlgDbDebugger::default();
        assert!(!state.open);
        assert_eq!(state.selected_table, "");
        assert_eq!(state.key_sequence_count, 0);
        assert_eq!(state.last_key_time, 0.0);
        assert!(!state.data_loaded);
        assert!(!state.config_loaded);
        assert!(!state.keyring_loaded);
        assert_eq!(state.active_tab, ProfileDebugTab::Config);
    }

    #[test]
    fn test_tab_default() {
        let state = DlgDbDebugger::default();
        assert_eq!(state.active_tab, ProfileDebugTab::Config);
    }

    #[test]
    fn test_key_sequence_reset() {
        let mut state = DlgDbDebugger::default();
        state.key_sequence_count = 3;
        state.last_key_time = 100.0;

        state.key_sequence_count = 0;
        state.last_key_time = 0.0;

        assert_eq!(state.key_sequence_count, 0);
        assert_eq!(state.last_key_time, 0.0);
    }

    #[test]
    fn test_error_message() {
        let mut state = DlgDbDebugger::default();
        assert!(state.error_message.is_none());

        state.error_message = Some("Test error".to_string());
        assert_eq!(state.error_message, Some("Test error".to_string()));
    }
}
