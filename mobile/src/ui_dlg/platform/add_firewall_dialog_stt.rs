use crate::ui_tabs::platform::FirewallRule;

#[derive(Default)]
pub struct AddFirewallDialog {
    pub open: bool,
    pub platform: String,
    pub form_data: FirewallRule,
    pub edit_idx: Option<usize>,
    pub save_in_progress: bool,
    pub save_error: Option<String>,
    // Validation error state — persists across frames so errors show after save attempt
    pub name_error: bool,
    pub network_error: bool,
    pub direction_error: bool,
    pub allowed_denied_error: bool,
    pub allowed_format_error: bool,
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
