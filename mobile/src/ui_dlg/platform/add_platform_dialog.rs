pub use super::add_platform_dialog_stt::*;

impl AddPlatformDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, platform_type: String) {
        self.open = true;
        self.platform_type = platform_type;
        self.reauth_mode = false;
        self.existing_project_id.clear();
        self.needs_step_reset = true;
    }

    pub fn open_reauth(&mut self, existing_project_id: String, existing_email: Option<String>) {
        self.open = true;
        self.reauth_mode = true;
        self.existing_project_id = existing_project_id;
        self.existing_email = existing_email;
        self.oauth_account_mismatch = None;
        self.needs_step_reset = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.oauth_url = None;
        self.oauth_result = None;
        self.oauth_promise = None;
        self.connected_email = None;
        self.project_list.clear();
        self.selected_project = None;
        self.create_new = false;
        self.new_project_id.clear();
        self.reauth_mode = false;
        self.existing_project_id.clear();
        self.existing_email = None;
        self.oauth_account_mismatch = None;
    }

}
