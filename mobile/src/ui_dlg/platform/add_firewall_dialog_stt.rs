use crate::ui_tabs::platform::FirewallRule;

#[derive(Default)]
pub struct AddFirewallDialog {
    pub open: bool,
    pub platform: String,
    pub form_data: FirewallRule,
    pub edit_idx: Option<usize>,
    pub save_in_progress: bool,
    pub save_error: Option<String>,
    // String buffer fields — initialized from form_data on open(), avoids egui persisted state bug
    pub src_ranges_str: String,
    pub dest_ranges_str: String,
    pub allowed_str: String,
    pub denied_str: String,
    pub src_tags_str: String,
    pub src_svc_str: String,
    pub target_tags_str: String,
    pub target_svc_str: String,
    pub priority_str: String,
}

pub enum AddFirewallAction {
    Save {
        rule_data: FirewallRule,
        edit_idx: Option<usize>,
    },
    Cancel,
    None,
}
