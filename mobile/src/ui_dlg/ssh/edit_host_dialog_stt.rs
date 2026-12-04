#[derive(Default)]
pub struct EditHostDialog {
    pub open: bool,
    pub original_host: String,
    pub host: String,
    pub port: String,
    pub use_password: bool,
    pub password: String,
    pub use_private_key: bool,
    pub selected_key_domain: String,
    pub available_key_domains: Vec<String>,
    pub domains_loaded: bool,
    pub import_error: Option<String>,
    pub su_password: String,
    #[cfg(feature = "gui")]
    pub file_dialog: Option<egui_file_dialog::FileDialog>,
}

pub enum EditHostAction {
    Save {
        original_host: String,
        host: String,
        port: String,
        use_password: bool,
        password_keyring_domain: Option<String>,
        use_private_key: bool,
        keyring_domain: Option<String>,
        su_keyring_domain: Option<String>,
    },
    Cancel,
    None,
}
