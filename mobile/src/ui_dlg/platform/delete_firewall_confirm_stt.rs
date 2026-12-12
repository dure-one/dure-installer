#[derive(Default)]
pub struct DeleteFirewallConfirmDialog {
    pub open: bool,
    pub rule_name: String,
    pub platform: String,
    pub rule_idx: Option<usize>,
    pub delete_in_progress: bool,
    pub delete_error: Option<String>,
}

pub enum DeleteFirewallConfirmAction {
    Delete {
        rule_name: String,
        platform: String,
        rule_idx: Option<usize>,
    },
    Cancel,
    None,
}
