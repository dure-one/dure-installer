//! Install Dure wizard dialog
//!
//! Multi-step wizard for installing dure-mycart to remote hosts

use super::install_dure_stt::*;
use crate::calc::env_parser::{validate_field, ControlType, ValidateRule};
use crate::{dure_debug, dure_error, dure_info};
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{
    dialog, filter_chip, select, MaterialButton, MaterialInput, MaterialSwitch, SelectVariant,
};
use std::cell::Cell;

/// Install Dure wizard dialog
pub struct InstallDure {
    pub state: InstallDureState,
    profile_keyring: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
}

impl InstallDure {
    pub fn new(host: impl Into<String>) -> Self {
        let mut state = InstallDureState::new(host);
        state.start_fetch_tags();

        Self {
            state,
            profile_keyring: None,
        }
    }

    pub fn with_domain(mut self, domain: Option<String>) -> Self {
        if let Some(ref d) = domain {
            dure_info!("[InstallDure] Setting replacement_domain: {}", d);
        } else {
            dure_info!("[InstallDure] No domain provided (replacement_domain = None)");
        }
        self.state.replacement_domain = domain;
        self
    }

    pub fn with_keyring(
        mut self,
        keyring: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Self {
        self.profile_keyring = keyring;
        self
    }

    pub fn with_seller_info(mut self, info: Option<crate::config::SellerInfoConfig>) -> Self {
        self.state.seller_info = info;
        self
    }

    pub fn should_close(&self) -> bool {
        self.state.should_close
    }

    pub fn show(&mut self, ctx: &egui::Context, mut vm: Option<&mut crate::viewmodel::ViewModel>) {
        dure_debug!(
            "show() called: step={:?}, vm={}",
            self.state.step,
            if vm.is_some() { "Some" } else { "None" }
        );

        // Poll promises
        self.state.poll_fetch_tags();
        self.state.poll_download_env();

        // Poll EAB key fetch
        if let Some(result) = self.state.poll_fetch_eab() {
            match result {
                Ok((key_id, hmac_key)) => {
                    dure_info!(
                        "[InstallDure] Received EAB keys: key_id={}, hmac_key_len={}",
                        key_id,
                        hmac_key.len()
                    );
                    self.update_env_fields_for_gts(&key_id, &hmac_key);
                }
                Err(e) => {
                    dure_error!("[InstallDure] Failed to fetch EAB keys: {}", e);
                    self.state.step =
                        InstallStep::Error(format!("Failed to fetch EAB keys: {}", e));
                }
            }
        }

        // Trigger EAB fetch when provider changes to GTS (and we have credentials)
        if self.state.acme_provider == super::install_dure_stt::AcmeProvider::GoogleTrustServices
            && self.state.fetch_eab_promise.is_none()
            && !self.state.eab_fetch_attempted
            && self.state.gcp_project_id.is_some()
            && self.state.gcp_access_token.is_some()
        {
            let project_id = self.state.gcp_project_id.clone().unwrap();
            let access_token = self.state.gcp_access_token.clone().unwrap();
            dure_info!(
                "[InstallDure] Triggering EAB key fetch for project: {}",
                project_id
            );
            self.state.start_fetch_eab_keys(project_id, access_token);
        }

        // Always poll events (not just when Installing) to avoid missing completion event
        if let Some(ref mut vm_ref) = vm {
            let events = vm_ref.poll_events(ctx);
            dure_debug!(
                "Polling events: got {} events, current step={:?}",
                events.len(),
                self.state.step
            );

            for event in events {
                if let crate::viewmodel::ViewModelEvent::Ssh(ssh_event) = event {
                    if let crate::viewmodel::ssh::SshEvent::DureInstallCompleted {
                        host,
                        success,
                        error,
                        progress,
                        ..
                    } = ssh_event
                    {
                        dure_info!(
                            "[UiDlg::Ins] Dialog received DureInstallCompleted: host={}, success={}, current_step={:?}",
                            host,
                            success,
                            self.state.step
                        );

                        // Only process if we're the target host and currently installing
                        let host_matches = host == self.state.host;
                        let is_installing = matches!(self.state.step, InstallStep::Installing);

                        dure_info!(
                            "[UiDlg::Ins] Match check: host_matches={} ('{}' vs '{}'), is_installing={}",
                            host_matches,
                            host,
                            self.state.host,
                            is_installing
                        );

                        if host_matches && is_installing {
                            dure_info!("[UiDlg::Ins] Processing event - transitioning state");

                            dure_debug!(
                                "[UiDlg::Ins] Before update - progress_log has {} entries",
                                self.state.progress_log.len()
                            );

                            // Update progress log with actual installation progress
                            self.state.progress_log = progress;
                            ctx.request_repaint(); // Force UI update after progress change

                            dure_info!(
                                "[UiDlg::Ins] After update - progress_log has {} entries",
                                self.state.progress_log.len()
                            );
                            if !self.state.progress_log.is_empty() {
                                dure_debug!(
                                    "[UiDlg::Ins] Last progress message: {}",
                                    self.state.progress_log.last().unwrap()
                                );
                            }

                            if success {
                                self.state.step = InstallStep::Complete;
                                self.state
                                    .progress_log
                                    .push(" Installation completed successfully".to_string());
                                dure_info!("[UiDlg::Ins] Transitioned to Complete state");
                                ctx.request_repaint();
                            } else {
                                let err_msg =
                                    error.unwrap_or_else(|| "Installation failed".to_string());
                                self.state.step = InstallStep::Error(err_msg.clone());
                                self.state.progress_log.push(format!(" Error: {}", err_msg));
                                dure_error!(
                                    "[UiDlg::Ins] Transitioned to Error state: {}",
                                    err_msg
                                );
                                ctx.request_repaint();
                            }
                        } else {
                            dure_info!(
                                "[UiDlg::Ins] Skipping event - host_matches={}, is_installing={}",
                                host_matches,
                                is_installing
                            );
                        }
                    }
                }
            }
        }

        let title = format!("Install Dure - {}", self.state.host);
        let mut open = !self.state.should_close;

        let window_width = ctx.viewport_rect().width();
        let window_height = ctx.viewport_rect().height();

        // Button state tracking
        let close_clicked = Cell::new(false);
        let reset_clicked = Cell::new(false);
        let install_clicked = Cell::new(false);

        // Clone step before closure to avoid borrow issues
        let current_step = self.state.step.clone();

        let mut builder = dialog("install_dure_dialog", &title, &mut open)
            .min_width(350.0)
            .max_width(window_width - 120.0)
            .max_height(window_height - 120.0)
            .scrollable(true)
            .content(|ui, _| {
                self.render_header(ui);
                ui.add_space(16.0);

                match self.state.step.clone() {
                    InstallStep::VersionSelect => self.render_version_select(ui),
                    InstallStep::ConfigEdit => self.render_config_edit(ui),
                    InstallStep::Installing => self.render_installing(ui),
                    InstallStep::Complete => self.render_complete(ui),
                    InstallStep::Error(e) => self.render_error(ui, &e),
                }
            });

        // Conditional buttons based on state
        if matches!(current_step, InstallStep::ConfigEdit) {
            builder = builder.action(tr!("install"), || {
                install_clicked.set(true);
            });
        }

        if matches!(current_step, InstallStep::Complete | InstallStep::Error(_)) {
            builder = builder.action("Reset", || {
                reset_clicked.set(true);
            });
        }

        builder = builder.primary_action(tr!("close"), || {
            close_clicked.set(true);
        });

        builder.show(ctx);

        self.state.should_close = !open;

        // Handle button clicks
        if close_clicked.get() {
            self.state.should_close = true;
            ctx.request_repaint();
        }

        if reset_clicked.get() {
            self.state.reset();
            self.state.start_fetch_tags();
            ctx.request_repaint();
        }

        if install_clicked.get() {
            // Sync form to editor before install
            if self.state.active_tab == 0 {
                self.state.sync_form_to_editor();
            }
            self.state.pending_install = true;
        }

        // Handle deferred install action (after dialog to avoid closure borrow issues)
        if self.state.pending_install {
            self.state.pending_install = false;

            if let Some(ref mut vm_ref) = vm {
                // Pass env_fields directly (preserves comments and order)
                let env_fields = self.state.env_fields.clone();

                dure_info!(
                    "[InstallDure] Sending install command with {} env fields",
                    env_fields.len()
                );
                dure_debug!(
                    "[InstallDure] env_fields keys: {:?}",
                    env_fields.iter().map(|f| &f.key).collect::<Vec<_>>()
                );

                let version =
                    self.state.available_versions[self.state.selected_version.unwrap()].clone();
                let image_tag = self.state.image_tag.clone();

                match vm_ref.install_dure(
                    self.state.host.clone(),
                    version,
                    env_fields,
                    image_tag,
                    self.profile_keyring.clone(),
                ) {
                    Ok(_) => {
                        self.state.step = InstallStep::Installing;
                        self.state
                            .progress_log
                            .push("Installation started...".to_string());
                        dure_info!("Install Dure command sent to ViewModel");
                    }
                    Err(e) => {
                        self.state.step =
                            InstallStep::Error(format!("Failed to start installation: {}", e));
                        dure_error!("Failed to send install command: {}", e);
                    }
                }
            } else {
                self.state.step =
                    InstallStep::Error("ViewModel not available - cannot install".to_string());
                dure_error!("ViewModel not available for install");
            }
        }
    }

    fn render_header(&mut self, ui: &mut egui::Ui) {
        // Show domain if present
        if let Some(domain) = &self.state.replacement_domain {
            dure_debug!("[InstallDure] Rendering domain label: {}", domain);
            ui.horizontal(|ui| {
                ui.label("Domain:");
                ui.strong(domain); // Bold for emphasis
            });
            ui.add_space(4.0);
        } else {
            dure_debug!("[InstallDure] No replacement_domain in state, not showing domain label");
        }

        // Version selector
        ui.horizontal(|ui| {
            ui.label("Version:");

            let selected_text = self
                .state
                .selected_version
                .and_then(|idx| self.state.available_versions.get(idx))
                .map(|s| s.as_str())
                .unwrap_or("Select version");

            let options: Vec<&str> = self
                .state
                .available_versions
                .iter()
                .map(String::as_str)
                .collect();

            if !options.is_empty() {
                egui::ComboBox::from_id_salt("version_select")
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        for (idx, option) in options.iter().enumerate() {
                            ui.selectable_value(
                                &mut self.state.selected_version,
                                Some(idx),
                                *option,
                            );
                        }
                    });

                if ui.add(MaterialButton::filled("Download").small()).clicked()
                    && self.state.selected_version.is_some()
                {
                    self.state.start_download_env();
                }
            } else {
                ui.spinner();
                ui.label("Loading versions...");
            }
        });
    }

    fn render_version_select(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.heading("Select Dure Version");
            ui.add_space(20.0);

            if self.state.tags_fetched {
                ui.label("Select a version above and click Start");
            } else {
                ui.spinner();
                ui.label("Fetching available versions from GitHub...");
            }
        });
    }

    fn render_config_edit(&mut self, ui: &mut egui::Ui) {
        let mut generate_pw = false;

        // ACME Provider selector + Apply Seller Info + Random PW
        ui.horizontal(|ui| {
            ui.label("ACME Provider:");

            let provider_text = match self.state.acme_provider {
                super::install_dure_stt::AcmeProvider::LetsEncrypt => "Let's Encrypt",
                super::install_dure_stt::AcmeProvider::GoogleTrustServices => {
                    "Google Trust Services"
                }
            };

            egui::ComboBox::from_id_salt("acme_provider_select")
                .selected_text(provider_text)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(
                            &mut self.state.acme_provider,
                            super::install_dure_stt::AcmeProvider::LetsEncrypt,
                            "Let's Encrypt",
                        )
                        .changed()
                    {
                        self.update_env_fields_for_provider();
                    }
                    if ui
                        .selectable_value(
                            &mut self.state.acme_provider,
                            super::install_dure_stt::AcmeProvider::GoogleTrustServices,
                            "Google Trust Services",
                        )
                        .changed()
                    {
                        self.update_env_fields_for_provider();
                    }
                });

            if self.state.seller_info.is_some()
                && ui
                    .button("Apply Seller Info")
                    .on_hover_text("Fill seller info fields from the Seller Info tab")
                    .clicked()
            {
                self.apply_seller_info();
            }

            if ui
                .button("Random PW")
                .on_hover_text("Generate random password for admin, prosody, and SQL fields")
                .clicked()
            {
                generate_pw = true;
            }
        });

        if generate_pw {
            let pw = Self::generate_random_password(16);
            let admin_id = self
                .state
                .env_fields
                .iter()
                .find(|f| f.key == "MYCART_INITIAL_ADMIN_ID")
                .map(|f| f.value.clone())
                .unwrap_or_else(|| "admin".to_string());
            // Always key by IP — consistent with drawer lookup regardless of domain
            let ip = {
                let host = &self.state.host;
                host.split('@').nth(1).unwrap_or(host.as_str()).to_string()
            };
            self.set_env_field("MYCART_INITIAL_ADMIN_PW", &pw);
            self.set_env_field("PROSODY_ADMIN_PW", &pw);
            self.set_env_field("PROSODY_SQL_PASSWORD", &pw);
            self.state.sync_form_to_editor();
            if let Some(ref keyring) = self.profile_keyring {
                let key = format!("mycart_admin@{}", ip);
                if let Err(e) =
                    crate::calc::keyring::upsert_key_to_handle(keyring, &key, &admin_id, &pw)
                {
                    dure_error!(
                        "[InstallDure] Failed to save admin password to keyring: {}",
                        e
                    );
                } else {
                    dure_info!("[InstallDure] Saved admin password to keyring: {}", key);
                }
            }
        }

        // Show which version was loaded
        if let Some(idx) = self.state.selected_version {
            if let Some(version) = self.state.available_versions.get(idx) {
                ui.horizontal(|ui| {
                    ui.label("Loaded:");
                    ui.strong(version);
                });
            }
        }

        ui.add_space(8.0);

        // Tabs for Form / Code Editor
        let tab_labels = ["Input Form", "Code Editor"];

        ui.horizontal(|ui| {
            for (idx, &label) in tab_labels.iter().enumerate() {
                let is_selected = self.state.active_tab == idx;
                let button = if is_selected {
                    MaterialButton::filled(label)
                } else {
                    MaterialButton::outlined(label)
                };

                if ui.add(button.small()).clicked() {
                    // Sync before switching
                    if self.state.active_tab == 1 {
                        self.state.sync_editor_to_form();
                    } else {
                        self.state.sync_form_to_editor();
                    }
                    self.state.active_tab = idx;
                }
            }
        });

        ui.separator();

        egui::ScrollArea::vertical()
            .max_height(600.0)
            .show(ui, |ui| {
                if self.state.active_tab == 0 {
                    self.render_form_tab(ui);
                } else {
                    self.render_editor_tab(ui);
                }
            });
    }

    fn render_form_tab(&mut self, ui: &mut egui::Ui) {
        let mut last_section: Option<String> = None;

        for field in &mut self.state.env_fields {
            // Section header — only when section name changes
            if field.section != last_section {
                if let Some(ref sec) = field.section {
                    ui.add_space(12.0);
                    ui.strong(sec);
                    if let Some(ref desc) = field.section_desc {
                        ui.label(egui::RichText::new(desc).weak());
                    }
                    ui.separator();
                    ui.add_space(4.0);
                }
                last_section = field.section.clone();
            }

            // Non-annotation comments (strips @control / @section / @desc lines)
            for comment in field.display_comments() {
                if comment.contains("====") || comment.contains("----") {
                    ui.strong(comment);
                } else {
                    ui.label(egui::RichText::new(comment).weak());
                }
            }

            let control = field.control.clone();
            let validate = field.validate.clone();
            let error_msg = if field.enabled {
                validate_field(&field.value, &validate)
            } else {
                None
            };

            // Compact toggle for optional/annotated fields
            if field.description.is_some() || !field.enabled {
                ui.horizontal(|ui| {
                    ui.add(MaterialSwitch::new(&mut field.enabled));
                    let label = if field.enabled {
                        "enabled"
                    } else {
                        "commented out"
                    };
                    ui.label(egui::RichText::new(label).small().weak());
                });
            }

            match control {
                ControlType::Textbox | ControlType::Password => {
                    let is_pw = matches!(field.control, ControlType::Password)
                        || field.key.to_uppercase().contains("PASSWORD")
                        || matches!(validate, ValidateRule::Password { .. });
                    let mut input = MaterialInput::outlined(&mut field.value)
                        .label(&field.key)
                        .password(is_pw)
                        .enabled(field.enabled);
                    if let Some(ref msg) = error_msg {
                        input = input.is_error(true).error_text(msg);
                    }
                    ui.add(input);
                    // Description below input with proper word wrap
                    if let Some(ref hint) = field.description {
                        ui.add(egui::Label::new(egui::RichText::new(hint).small().weak()));
                    }
                }
                ControlType::Select { options } => {
                    let mut sel: Option<usize> = options.iter().position(|o| o == &field.value);
                    let mut s = select(&mut sel)
                        .variant(SelectVariant::Outlined)
                        .label(&field.key)
                        .enabled(field.enabled);
                    for (i, opt) in options.iter().enumerate() {
                        s = s.option(i, opt.as_str());
                    }
                    ui.add(s);
                    // Description below select with proper word wrap
                    if let Some(ref hint) = field.description {
                        ui.add(egui::Label::new(egui::RichText::new(hint).small().weak()));
                    }
                    if field.enabled {
                        if let Some(idx) = sel {
                            if idx < options.len() {
                                field.value = options[idx].clone();
                            }
                        }
                    }
                }
                ControlType::Multiselect { options } => {
                    ui.strong(&field.key);
                    if let Some(ref hint) = field.description {
                        ui.label(egui::RichText::new(hint).weak());
                    }
                    let current: std::collections::HashSet<String> = field
                        .value
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    let mut bools: Vec<bool> =
                        options.iter().map(|o| current.contains(o)).collect();
                    let mut changed = false;
                    ui.scope(|ui| {
                        ui.set_enabled(field.enabled);
                        ui.horizontal_wrapped(|ui| {
                            for (i, opt) in options.iter().enumerate() {
                                if ui.add(filter_chip(opt, &mut bools[i])).changed() {
                                    changed = true;
                                }
                            }
                        });
                    });
                    if changed && field.enabled {
                        let selected: Vec<&str> = options
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| bools[*i])
                            .map(|(_, o)| o.as_str())
                            .collect();
                        field.value = selected.join(",");
                    }
                }
                ControlType::Multiline => {
                    ui.strong(&field.key);
                    if let Some(ref hint) = field.description {
                        ui.label(egui::RichText::new(hint).weak());
                    }
                    ui.add_enabled(
                        field.enabled,
                        egui::TextEdit::multiline(&mut field.value)
                            .desired_width(ui.available_width() - 20.0)
                            .desired_rows(3),
                    );
                }
            }

            ui.add_space(8.0);
        }

        if self.state.env_fields.is_empty() {
            ui.label("No configuration fields found");
        }
    }

    fn generate_random_password(length: usize) -> String {
        use rand::Rng;
        let chars: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#%^&*";
        let mut rng = rand::thread_rng();
        (0..length)
            .map(|_| chars[rng.gen_range(0..chars.len())] as char)
            .collect()
    }

    fn render_editor_tab(&mut self, ui: &mut egui::Ui) {
        let theme = egui_extras::syntax_highlighting::CodeTheme::from_memory(ui.ctx(), ui.style());
        let mut layouter = |ui: &egui::Ui, string: &dyn egui::TextBuffer, wrap_width: f32| {
            let mut layout_job = egui_extras::syntax_highlighting::highlight(
                ui.ctx(),
                ui.style(),
                &theme,
                string.as_str(),
                "sh", // Shell script syntax — closest match for KEY=value .env format
            );
            layout_job.wrap.max_width = wrap_width;
            ui.painter().layout_job(layout_job)
        };

        ui.add(
            egui::TextEdit::multiline(&mut self.state.env_editor_text)
                .code_editor()
                .desired_width(ui.available_width() - 20.0)
                .desired_rows(25)
                .layouter(&mut layouter),
        );
    }

    fn render_installing(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.heading("Installing...");
            ui.add_space(20.0);
            ui.spinner();
            ui.add_space(20.0);

            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    for log_line in &self.state.progress_log {
                        ui.label(log_line);
                    }
                });
        });
    }

    fn render_complete(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.heading("Installation Complete");
            ui.add_space(20.0);

            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    for log_line in &self.state.progress_log {
                        ui.label(log_line);
                    }
                });
        });
    }

    fn render_error(&mut self, ui: &mut egui::Ui, error: &str) {
        ui.vertical_centered(|ui| {
            ui.heading("Error");
            ui.add_space(20.0);
            ui.colored_label(egui::Color32::from_rgb(200, 50, 50), error);
        });
    }

    /// Update env fields when ACME provider changes
    fn update_env_fields_for_provider(&mut self) {
        use super::install_dure_stt::AcmeProvider;

        match self.state.acme_provider {
            AcmeProvider::LetsEncrypt => {
                self.set_env_field("ACME_PROVIDER", "letsencrypt");
                self.set_env_field(
                    "ACME_DIRECTORY_URL",
                    "https://acme-v02.api.letsencrypt.org/directory",
                );
                self.remove_env_field("GTS_EAB_KID");
                self.remove_env_field("GTS_EAB_HMAC_KEY");
            }
            AcmeProvider::GoogleTrustServices => {
                self.set_env_field("ACME_PROVIDER", "google");
                self.set_env_field(
                    "ACME_DIRECTORY_URL",
                    "https://dv.acme-v02.api.pki.goog/directory",
                );
                // Reset fetch flag to allow re-fetch when switching back to GTS
                self.state.eab_fetch_attempted = false;
                // Keys will be filled by update_env_fields_for_gts when fetched
            }
        }
        self.state.sync_form_to_editor();
    }

    /// Update env fields with fetched GTS EAB keys
    fn update_env_fields_for_gts(&mut self, key_id: &str, hmac_key: &str) {
        self.set_env_field("GTS_EAB_KID", key_id);
        self.set_env_field("GTS_EAB_HMAC_KEY", hmac_key);
        self.state.sync_form_to_editor();
    }

    /// Set or update an env field value
    fn set_env_field(&mut self, key: &str, value: &str) {
        if let Some(field) = self.state.env_fields.iter_mut().find(|f| f.key == key) {
            field.value = value.to_string();
        } else {
            self.state
                .env_fields
                .push(crate::calc::env_parser::EnvField::new(key, value));
        }
    }

    /// Remove an env field if it exists
    fn remove_env_field(&mut self, key: &str) {
        self.state.env_fields.retain(|f| f.key != key);
    }

    /// Apply seller info from state to matching .env fields
    fn apply_seller_info(&mut self) {
        let Some(ref info) = self.state.seller_info.clone() else {
            return;
        };
        self.set_env_field("MYCART_SELLER_ENABLED", "true");
        self.set_env_field("MYCART_SELLER_BUSINESS_NAME", &info.business_name);
        self.set_env_field("MYCART_SELLER_REPRESENTATIVE", &info.representative);
        self.set_env_field("MYCART_SELLER_CUSTOMER_SERVICE", &info.business_phone);
        self.set_env_field(
            "MYCART_SELLER_BUSINESS_REG_NUMBER",
            &info.business_registration_no,
        );
        self.set_env_field("MYCART_SELLER_BUSINESS_ADDRESS", &info.business_address);
        self.set_env_field("MYCART_SELLER_ECOMMERCE_LICENSE", &info.remote_sales_reg_no);
        self.set_env_field("MYCART_SELLER_EMAIL", &info.business_email);
        self.state.sync_form_to_editor();
        dure_info!("[InstallDure] Applied seller info to env fields");
    }
}
