//! Mycart tab - Mycart admin settings management with data_table + drawer

use crate::storage::models::opslog::{NewOperationLog, OperationStatus};
use crate::ui_dlg::mycart::AddMycartDialog;
use crate::ui_dlg::mycart::{InstallEnvAction, InstallEnvDialog};
use crate::ui_dlg::mycart_crontab::{CrontabAction, CrontabDialog};
use crate::{dure_debug, dure_error, dure_info};
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{data_table, MaterialButton};

#[cfg(not(target_arch = "wasm32"))]
use crate::calc::{mycart, profile::ProfileContext};
#[cfg(not(target_arch = "wasm32"))]
use crate::config::AppConfig;
#[cfg(not(target_arch = "wasm32"))]
use crate::viewmodel::mycart::{DrawerState, DrawerTab};

// Button spacing
const BUTTON_VERTICAL_SPACING: f32 = 4.0;
const BUTTON_HORIZONTAL_SPACING: f32 = 4.0;

/// Operation state for visual feedback
#[derive(Debug, Clone, PartialEq, Default)]
pub enum OperationState {
    #[default]
    Idle,
    InProgress {
        operation: String,
        started_at: i64,
    },
    Completed {
        operation: String,
        completed_at: i64,
    },
    Failed {
        operation: String,
        error: String,
        failed_at: i64,
    },
}

/// Mycart row for data table
#[derive(Clone, Debug)]
pub struct MycartRow {
    pub site_address: String,
    pub email: String,
    pub created_at: u64,
    pub drawer_open: bool,
    pub drawer_state: DrawerState,
    pub seller_info: Option<crate::api::mycart::SellerInfo>,
    pub operation_state: OperationState,
    // Phase 2: Resolved display fields
    pub domain: String,
    pub platform_id_display: String,
    pub ssh_display: String,
    pub provider_id: Option<String>,
    pub host_ip: Option<String>,
    // Refresh check results
    pub login_ok: Option<bool>,
    pub mycart_ok: Option<bool>,
    pub xmpp_ok: Option<bool>,
    pub fail2ban_ok: Option<bool>,
}

/// Actions from mycart table rows
#[derive(Debug, Clone)]
enum MycartAction {
    OpenDrawer(String), // site_address
    Refresh(String),    // site_address
    Delete(String),     // site_address
    LoadStats(String),  // site_address
    LoadLogs(String),   // site_address
    // Phase 5: Crontab operations
    LoadCrontab(String), // site_address
    ToggleCronjob {
        site_address: String,
        job_id: String,
        enabled: bool,
    },
    SetCronjobInterval {
        site_address: String,
        job_id: String,
        interval: String,
    },
    UpdateCronjob {
        site_address: String,
        job_id: String,
        patch: crate::api::mycart::CrontabPatch,
    },
    // Phase 6: Service checks
    CheckDureMycart(String), // site_address
    CheckXmppProxy(String),  // site_address
    CheckFail2BanRS(String), // site_address
    // Phase 2: Crontab dialog
    OpenCrontabDialog(String), // site_address
    // Install env config dialog
    OpenInstallEnv(String), // site_address
}

/// Format Unix timestamp to readable date
fn format_created_at(timestamp: u64) -> String {
    use chrono::{DateTime, Utc};
    let dt = DateTime::<Utc>::from_timestamp(timestamp as i64, 0).unwrap_or_default();
    dt.format("%Y-%m-%d %H:%M").to_string()
}

/// Render site column with domain, platform_id, and ssh host
fn render_site_column(ui: &mut egui::Ui, row: &MycartRow) {
    use egui_material3::{badge, theme::get_global_color, BadgeColor, BadgeSize};

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;

        // Badges horizontal above domain
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            if row.platform_id_display != "—" {
                ui.add(
                    badge(&row.platform_id_display)
                        .color(BadgeColor::Primary)
                        .size(BadgeSize::Small),
                );
            }

            if let Some(provider) = &row.provider_id {
                ui.add(
                    badge(provider)
                        .color(BadgeColor::Primary)
                        .size(BadgeSize::Small),
                );
            }

            if let Some(host_ip) = &row.host_ip {
                ui.add(
                    badge(host_ip)
                        .color(BadgeColor::Primary)
                        .size(BadgeSize::Small),
                );
            }
        });

        // Domain (PRIMARY - big bold text)
        ui.label(
            egui::RichText::new(&row.domain)
                .size(16.0)
                .strong()
                .color(get_global_color("onSurface")),
        );
    });
}

/// Render operations column with action buttons
fn render_operations_column(
    ui: &mut egui::Ui,
    row: &MycartRow,
    action_trigger: &mut Option<MycartAction>,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = BUTTON_VERTICAL_SPACING;
        ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;

        let overlay_pos = ui.cursor().min;
        let column_width = ui.available_width();

        // Row 1: Refresh, Crontab and Delete
        ui.horizontal(|ui| {
            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-refresh")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::Refresh(row.site_address.clone()));
            }

            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-crontab")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::OpenCrontabDialog(row.site_address.clone()));
            }

            if ui
                .add(MaterialButton::outlined(&tr!("configure-env")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::OpenInstallEnv(row.site_address.clone()));
            }

            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-delete")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::Delete(row.site_address.clone()));
            }
        });

        // Row 2: Service check buttons
        ui.horizontal(|ui| {
            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-check-mycart")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::CheckDureMycart(row.site_address.clone()));
            }

            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-check-xmpp")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::CheckXmppProxy(row.site_address.clone()));
            }

            if ui
                .add(MaterialButton::outlined(&tr!("mycart-button-check-fail2ban")).small())
                .clicked()
            {
                *action_trigger = Some(MycartAction::CheckFail2BanRS(row.site_address.clone()));
            }
        });

        // Progress over the buttons while an operation (check / older-log pull) runs
        if let OperationState::InProgress {
            operation,
            started_at,
        } = &row.operation_state
        {
            if crate::ui_components::op_progress::show_progress(
                *started_at,
                chrono::Utc::now().timestamp(),
            ) {
                crate::ui_components::progress_overlay::operation_overlay(
                    ui,
                    overlay_pos,
                    column_width,
                    operation,
                );
            }
        }
    });
}

/// Render drawer for a specific row
fn render_drawer_for_row(
    ui: &mut egui::Ui,
    row: &mut MycartRow,
    action_trigger: &mut Option<MycartAction>,
) {
    use crate::ui_tabs::mycart_drawer;

    // Create unique drawer ID for persistent tab storage (mirror platform.rs:977)
    let drawer_id = egui::Id::new("mycart_drawer").with(&row.site_address);

    // Load active tab from persistent storage (source of truth - mirror platform.rs:816)
    let active_tab: DrawerTab =
        ui.data_mut(|d| d.get_persisted(drawer_id).unwrap_or(DrawerTab::Status));

    let mut tab_switch: Option<DrawerTab> = None;
    let drawer_action: Option<mycart_drawer::DrawerAction> = None;

    mycart_drawer::render_drawer(
        ui,
        &row.site_address,
        &row.drawer_state.stats,
        &row.seller_info,
        &active_tab,
        &mut tab_switch,
        &row.drawer_state.logs,
        row.drawer_state.logs_loading,
        &row.drawer_state.operations,
        false, // operations_loading
        &row.drawer_state.mycart_logs,
        row.drawer_state.mycart_loading,
        &row.drawer_state.mycart_config,
        row.drawer_state.mycart_config_loading,
        &row.drawer_state.xmppproxy_logs,
        row.drawer_state.xmppproxy_loading,
        &row.drawer_state.xmppproxy_config,
        row.drawer_state.xmppproxy_config_loading,
        &row.drawer_state.fail2banrs_logs,
        row.drawer_state.fail2banrs_loading,
        &row.drawer_state.fail2banrs_config,
        row.drawer_state.fail2banrs_config_loading,
        &row.drawer_state.fail2banrs_nft,
        row.drawer_state.fail2banrs_nft_loading,
        row.login_ok,
        row.mycart_ok,
        row.xmpp_ok,
        row.fail2ban_ok,
    );

    // Handle tab switch (no auto-load - user clicks button to load)
    if let Some(new_tab) = tab_switch {
        // Persist tab switch (mirror platform.rs:1015)
        ui.data_mut(|d| d.insert_persisted(drawer_id, new_tab));

        // Backward compat: update row state
        row.drawer_state.active_tab = new_tab;
    }

    // Handle drawer actions
    if let Some(action) = drawer_action {
        match action {
            mycart_drawer::DrawerAction::ToggleCronjob { job_id, enabled } => {
                *action_trigger = Some(MycartAction::ToggleCronjob {
                    site_address: row.site_address.clone(),
                    job_id,
                    enabled,
                });
            }
            mycart_drawer::DrawerAction::SetCronjobInterval { job_id, interval } => {
                *action_trigger = Some(MycartAction::SetCronjobInterval {
                    site_address: row.site_address.clone(),
                    job_id,
                    interval,
                });
            }
        }
    }
}

/// Mycart tab state
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default)]
pub struct MycartTab {
    #[cfg_attr(feature = "serde", serde(skip))]
    rows: Vec<MycartRow>,
    #[cfg_attr(feature = "serde", serde(skip))]
    loaded: bool,
    #[cfg_attr(feature = "serde", serde(skip))]
    load_error: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip))]
    config_path: Option<std::path::PathBuf>,

    // Add dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    add_dialog: Option<AddMycartDialog>,

    // Crontab dialog (Phase 3)
    #[cfg_attr(feature = "serde", serde(skip))]
    crontab_dialog: Option<CrontabDialog>,

    // Set when crontab needs reload but vm was not available (e.g. recursive call)
    #[cfg_attr(feature = "serde", serde(skip))]
    crontab_reload_pending: Option<String>,

    // Install env config dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    install_env_dialog: InstallEnvDialog,
}

impl MycartTab {
    pub fn open_add_for_host(
        &mut self,
        host: String,
        platform_id: Option<String>,
        site_address: Option<String>,
        admin_email: Option<String>,
        admin_password: Option<String>,
    ) {
        let mut dialog = AddMycartDialog::new();
        dialog.open_for_host(host, platform_id, site_address, admin_email, admin_password);
        self.add_dialog = Some(dialog);
    }

    /// Store mycart site directly after dure install — no dialog, no login check.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn add_site_for_host(
        &mut self,
        config_path: &std::path::Path,
        host: String,
        platform_id: Option<String>,
        site_address: Option<String>,
        email: Option<String>,
        password: Option<String>,
    ) {
        let site_addr = site_address.unwrap_or_default();
        if site_addr.is_empty() {
            return;
        }
        let em = email.unwrap_or_default();
        let pw = password.unwrap_or_default();
        let pid = platform_id.as_deref();
        let host_ref = if host.is_empty() {
            None
        } else {
            Some(host.as_str())
        };
        match mycart::store_mycart_site(config_path, &site_addr, &em, &pw, pid, host_ref) {
            Ok(_) => {
                dure_info!("Mycart site added for host {}: {}", host, site_addr);
                self.loaded = false;
            }
            Err(e) => {
                dure_error!("Failed to store mycart site for {}: {}", host, e);
            }
        }
    }

    pub fn ui(
        &mut self,
        current_profile: &Option<ProfileContext>,
        ui: &mut egui::Ui,
        mut vm: Option<&mut crate::viewmodel::ViewModel>,
        current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        // Poll for ViewModel events
        if let Some(ref mut viewmodel) = vm {
            let events = viewmodel.poll_events(ui.ctx());
            if !events.is_empty() {
                dure_debug!(
                    "[UI::Mycart]  Polled {} events from ViewModel",
                    events.len()
                );
            }
            for event in events {
                self.handle_event(event, current_profile, ui);
            }
        }

        // Fire deferred crontab reload (vm was None during the action handler)
        if let Some(site) = self.crontab_reload_pending.take() {
            if let Some(ref vm) = vm {
                let _ = vm.list_mycart_crontab(site);
            }
        }

        if current_profile.is_none() {
            ui.label(tr!("mycart-no-profile"));
            return;
        }

        // Store config path for async operations
        self.config_path = Some(current_profile.as_ref().unwrap().config_file.clone());

        ui.heading(tr!("mycart-heading"));
        ui.add_space(4.0);
        ui.label(tr!("mycart-description"));
        ui.add_space(8.0);

        // Action buttons
        ui.horizontal(|ui| {
            if ui
                .add(MaterialButton::filled(tr!("mycart-button-add")))
                .clicked()
            {
                let mut dialog = AddMycartDialog::new();
                dialog.open();
                self.add_dialog = Some(dialog);
            }
        });
        ui.add_space(8.0);

        // Lazy load
        if !self.loaded {
            self.load_rows();
            self.loaded = true;
        }

        // Error display
        if let Some(err) = &self.load_error {
            ui.colored_label(egui::Color32::from_rgb(255, 0, 0), format!(" {}", err));
            ui.add_space(4.0);
        }

        // Data table
        let table_height = ui.available_height() - 20.0;
        self.render_table(current_profile, ui, table_height, vm.as_deref_mut(), current_profile_kdbx);

        // Add Mycart dialog
        #[cfg(not(target_arch = "wasm32"))]
        let add_action = if let Some(ref mut dialog) = self.add_dialog {
            let ssh_hosts = if let Some(config_path) = &self.config_path {
                let config = AppConfig::load_or_default(&config_path.to_path_buf());
                config.ssh_hosts
            } else {
                Vec::new()
            };
            dialog.show(ui.ctx(), &ssh_hosts)
        } else {
            crate::ui_dlg::mycart::AddMycartAction::None
        };

        #[cfg(target_arch = "wasm32")]
        let add_action = crate::ui_dlg::mycart::AddMycartAction::None;

        // Handle add dialog actions
        match add_action {
            crate::ui_dlg::mycart::AddMycartAction::Add {
                site_address,
                email,
                password,
                ssh_host,
                platform_id,
            } => {
                if let Some(ref mut dialog) = self.add_dialog {
                    dialog.set_in_progress(true);
                    dialog.set_status(tr!("mycart-verifying"));
                }

                // Execute async add operation
                if let Some(ref config_path) = self.config_path {
                    use crate::calc::mycart;
                    let platform_id_opt = if !platform_id.is_empty() {
                        Some(platform_id.as_str())
                    } else {
                        None
                    };
                    let ssh_host_opt = if !ssh_host.is_empty() {
                        Some(ssh_host.as_str())
                    } else {
                        None
                    };

                    let result = smol::block_on(mycart::add_mycart_site(
                        config_path,
                        &site_address,
                        &email,
                        &password,
                        platform_id_opt,
                        ssh_host_opt,
                    ));

                    if let Some(ref mut dialog) = self.add_dialog {
                        dialog.set_in_progress(false);
                        match result {
                            Ok(_) => {
                                dialog.set_status(format!(
                                    " Site '{}' added successfully",
                                    site_address
                                ));
                                self.loaded = false; // Trigger reload
                                                     // Close dialog after short delay
                                smol::block_on(async {
                                    smol::Timer::after(std::time::Duration::from_secs(1)).await;
                                });
                                self.add_dialog = None;
                            }
                            Err(e) => {
                                dialog.set_status(format!(" Error: {}", e));
                            }
                        }
                    }
                }
            }
            crate::ui_dlg::mycart::AddMycartAction::Cancel => {
                self.add_dialog = None;
            }
            crate::ui_dlg::mycart::AddMycartAction::None => {}
        }

        // Crontab dialog (Phase 3)
        let crontab_action = if let Some(ref mut dialog) = self.crontab_dialog {
            let mut show_dialog = true;
            let action = dialog.render(ui.ctx(), &mut show_dialog);

            if !show_dialog {
                self.crontab_dialog = None;
            }

            action
        } else {
            None
        };

        // Install env config dialog
        #[cfg(not(target_arch = "wasm32"))]
        {
            let env_action = self.install_env_dialog.show(ui.ctx());
            match env_action {
                InstallEnvAction::Apply {
                    site_address,
                    env_content,
                } => {
                    if let Some(ref vm) = vm {
                        let kdbx = (*current_profile_kdbx).clone();
                        let _ = vm.write_env_file(site_address, env_content, kdbx);
                    }
                }
                InstallEnvAction::Cancel => {}
                InstallEnvAction::None => {}
            }
        }

        // Handle crontab dialog actions outside the borrow
        if let Some(action) = crontab_action {
            if let Some(ref dialog) = self.crontab_dialog {
                let site = dialog.site_address.clone();

                match action {
                    CrontabAction::ToggleJob { job_id, enabled } => {
                        self.handle_action(
                            current_profile,
                            MycartAction::ToggleCronjob {
                                site_address: site.clone(),
                                job_id,
                                enabled,
                            },
                            None,
                            current_profile_kdbx,
                        );
                        // Reload crontab to show updated state
                        self.handle_action(
                            current_profile,
                            MycartAction::OpenCrontabDialog(site),
                            None,
                            current_profile_kdbx,
                        );
                    }
                    CrontabAction::SetInterval { job_id, interval } => {
                        self.handle_action(
                            current_profile,
                            MycartAction::SetCronjobInterval {
                                site_address: site.clone(),
                                job_id,
                                interval,
                            },
                            None,
                            current_profile_kdbx,
                        );
                        // Reload crontab to show updated state
                        self.handle_action(
                            current_profile,
                            MycartAction::OpenCrontabDialog(site),
                            None,
                            current_profile_kdbx,
                        );
                    }
                    CrontabAction::UpdateJob { job_id, patch } => {
                        dure_info!(project_id = site, "Mycart tab: Received UpdateJob action",);
                        self.handle_action(
                            current_profile,
                            MycartAction::UpdateCronjob {
                                site_address: site.clone(),
                                job_id,
                                patch,
                            },
                            None,
                            current_profile_kdbx,
                        );
                        // Reload crontab to show updated state
                        self.handle_action(
                            current_profile,
                            MycartAction::OpenCrontabDialog(site),
                            None,
                            current_profile_kdbx,
                        );
                    }
                }
            }
        }
    }

    fn load_rows(&mut self) {
        // Preserve volatile check results and drawer state across reloads (not persisted to config)
        let mut saved: std::collections::HashMap<
            String,
            (
                DrawerState,
                bool,
                Option<bool>,
                Option<bool>,
                Option<bool>,
                Option<bool>,
            ),
        > = self
            .rows
            .iter()
            .map(|r| {
                (
                    r.site_address.clone(),
                    (
                        r.drawer_state.clone(),
                        r.drawer_open,
                        r.login_ok,
                        r.mycart_ok,
                        r.xmpp_ok,
                        r.fail2ban_ok,
                    ),
                )
            })
            .collect();

        self.rows.clear();
        self.load_error = None;

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(config_path) = &self.config_path {
                // Load full config for resolver
                let app_config = AppConfig::load_or_default(&config_path.to_path_buf());

                match mycart::list_mycart_sites(config_path) {
                    Ok(sites) => {
                        self.rows = sites
                            .into_iter()
                            .map(|site| {
                                // Restore volatile state preserved before reload
                                let (
                                    drawer_state,
                                    drawer_open,
                                    login_ok,
                                    mycart_ok,
                                    xmpp_ok,
                                    fail2ban_ok,
                                ) = saved.remove(&site.site_address).unwrap_or_default();

                                // Resolve platform and SSH host
                                let platform =
                                    mycart::resolve_platform_for_site(&app_config, &site);
                                let ssh_host =
                                    mycart::resolve_ssh_host_for_site(&app_config, &site);

                                // Extract domain from site_address
                                let domain = site
                                    .site_address
                                    .split(':')
                                    .next()
                                    .unwrap_or(&site.site_address)
                                    .to_string();

                                // Format platform_id display
                                let platform_id_display = platform
                                    .and_then(|p| p.gcp_selected_project_id.as_ref())
                                    .map(|id| id.to_string())
                                    .unwrap_or_else(|| "—".to_string());

                                // Format SSH display (host:port)
                                let ssh_display = ssh_host
                                    .as_ref()
                                    .map(|h| {
                                        let host_part =
                                            h.host.split('@').next_back().unwrap_or(&h.host);
                                        format!("{}:{}", host_part, h.port)
                                    })
                                    .unwrap_or_else(|| "—".to_string());

                                // Extract host IP from ssh_display
                                let host_ip = if ssh_display != "—" {
                                    ssh_display.split(':').next().map(|s| s.to_string())
                                } else {
                                    None
                                };

                                // Resolve provider_id from domain
                                let provider_id = app_config
                                    .dns_domains
                                    .iter()
                                    .find(|d| {
                                        // Extract domain from site_address
                                        let site_domain = site
                                            .site_address
                                            .split(':')
                                            .next()
                                            .unwrap_or(&site.site_address);
                                        d.domain == site_domain
                                    })
                                    .map(|d| d.provider.clone());

                                MycartRow {
                                    site_address: site.site_address,
                                    email: site.email,
                                    created_at: site.created_at,
                                    drawer_open,
                                    drawer_state,
                                    seller_info: None,
                                    operation_state: OperationState::Idle,
                                    domain,
                                    platform_id_display,
                                    ssh_display,
                                    provider_id,
                                    host_ip,
                                    login_ok,
                                    mycart_ok,
                                    xmpp_ok,
                                    fail2ban_ok,
                                }
                            })
                            .collect();
                    }
                    Err(e) => {
                        self.load_error = Some(format!("Failed to load sites: {}", e));
                    }
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            self.load_error = Some(tr!("mycart-wasm-unavailable"));
        }
    }

    fn render_table(
        &mut self,
        current_profile: &Option<ProfileContext>,
        ui: &mut egui::Ui,
        _height: f32,
        mut vm: Option<&mut crate::viewmodel::ViewModel>,
        current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        // Calculate responsive column widths to fill available space
        let (col1_width, col2_width) =
            crate::ui_components::table_layout::column_widths(ui.available_width(), 280.0, 0.35);

        // Build table with drawer support
        let table_id = egui::Id::new("mycart_sites_table");

        let mut table = data_table()
            .id(table_id)
            .allow_selection(false)
            .allow_drawer(true)
            .min_row_height(80.0)
            .drawer_row_height(500.0)
            .column(&tr!("mycart-table-col-site"), col1_width, false)
            .column(&tr!("mycart-table-col-operations"), col2_width, false);

        for row in self.rows.iter() {
            let row_for_site = row.clone();
            let row_for_ops = row.clone();
            let row_for_drawer = row.clone();

            table = table.row(move |r| {
                r.cell_widget(move |ui| {
                    crate::ui_components::operations_scroll::column_scroll(
                        ui,
                        "mycart_col1",
                        &row_for_site.site_address,
                        |ui| render_site_column(ui, &row_for_site),
                    );
                })
                .cell_widget(move |ui| {
                    let mut local_action = None;
                    crate::ui_components::operations_scroll::operations_scroll(
                        ui,
                        "mycart_ops",
                        &row_for_ops.site_address,
                        |ui| render_operations_column(ui, &row_for_ops, &mut local_action),
                    );
                    if let Some(action) = local_action {
                        ui.data_mut(|d| {
                            d.insert_temp(egui::Id::new("mycart_pending_action"), action);
                        });
                    }
                })
                .drawer(move |ui| {
                    let mut local_action = None;
                    render_drawer_for_row(ui, &mut row_for_drawer.clone(), &mut local_action);
                    if let Some(action) = local_action {
                        ui.data_mut(|d| {
                            d.insert_temp(egui::Id::new("mycart_pending_action"), action);
                        });
                    }
                })
            });
        }

        // Vertical scroll so every row stays reachable (same as platform tab).
        egui::ScrollArea::vertical()
            .id_salt("mycart_table_vscroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                table.show(ui);
            });

        // Handle pending actions
        if let Some(action) =
            ui.data(|d| d.get_temp::<MycartAction>(egui::Id::new("mycart_pending_action")))
        {
            ui.data_mut(|d| d.remove::<MycartAction>(egui::Id::new("mycart_pending_action")));
            self.handle_action(
                current_profile,
                action,
                vm.as_deref_mut(),
                current_profile_kdbx,
            );
        }

        // Drawer action: load older log lines (tail -n limit) for a service
        if let Some((site, service, request)) = ui.data(|d| {
            d.get_temp::<(String, String, crate::ui_components::drawer::LogRequest)>(egui::Id::new(
                crate::ui_tabs::mycart_drawer::OLDER_LOGS_REQUEST_ID,
            ))
        }) {
            ui.data_mut(|d| {
                d.remove::<(String, String, crate::ui_components::drawer::LogRequest)>(
                    egui::Id::new(crate::ui_tabs::mycart_drawer::OLDER_LOGS_REQUEST_ID),
                )
            });
            let limit = request.limit();
            // Only an older-page pull shows progress; the 5s refresh is silent.
            if matches!(request, crate::ui_components::drawer::LogRequest::Older(_)) {
                if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                    row.operation_state = OperationState::InProgress {
                        operation: crate::ui_components::op_progress::LOADING_OLDER_LOGS
                            .to_string(),
                        started_at: chrono::Utc::now().timestamp(),
                    };
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(ref vm) = vm {
                let kdbx = (*current_profile_kdbx).clone();
                let _ = match service.as_str() {
                    "mycart" => vm.load_mycart_logs(site, limit, kdbx),
                    "xmppproxy" => vm.load_xmppproxy_logs(site, limit, kdbx),
                    _ => vm.load_fail2banrs_logs(site, limit, kdbx),
                };
            }
        }

        // Drawer action: Refresh operations
        if let Some(site_address) =
            ui.data(|d| d.get_temp::<String>(egui::Id::new("drawer_action_refresh_operations")))
        {
            if let Some(row) = self
                .rows
                .iter_mut()
                .find(|r| r.site_address == site_address)
            {
                // Load operations from DB
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                        match crate::storage::models::opslog::get_mycart_operations(
                            &mut conn,
                            &site_address,
                            100,
                        ) {
                            Ok(ops) => row.drawer_state.operations = ops,
                            Err(e) => {
                                dure_error!(
                                    "Failed to load operations for {}: {}",
                                    site_address,
                                    e
                                );
                            }
                        }
                    }
                }
            }
            ui.data_mut(|d| d.remove::<String>(egui::Id::new("drawer_action_refresh_operations")));
        }

        // Drawer action: Refresh logs
        if let Some(site_address) =
            ui.data(|d| d.get_temp::<String>(egui::Id::new("mycart_drawer_action_refresh_logs")))
        {
            if let Some(sender) = crate::viewmodel::logs::get_log_sender() {
                let _ = sender.try_send(crate::viewmodel::logs::LogCommand::GetLogs {
                    host_id: site_address.clone(),
                });
            }
            ui.data_mut(|d| d.remove::<String>(egui::Id::new("mycart_drawer_action_refresh_logs")));
        }
    }

    fn handle_event(
        &mut self,
        event: crate::viewmodel::common::ViewModelEvent,
        _current_profile: &Option<ProfileContext>,
        ui: &mut egui::Ui,
    ) {
        use crate::viewmodel::mycart::events::MycartEvent;

        // Handle general log events (installer logs tagged with project_id)
        if let crate::viewmodel::common::ViewModelEvent::Logs(log_event) = &event {
            use crate::viewmodel::logs::LogEvent;
            if let LogEvent::LogsRetrieved { filter_id, lines } = log_event {
                if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == *filter_id) {
                    row.drawer_state.logs = lines.clone();
                    row.drawer_state.logs_loading = false;
                }
            }
        }

        if let crate::viewmodel::common::ViewModelEvent::Mycart(mycart_event) = event {
            match mycart_event {
                MycartEvent::MycartLogsLoaded { site_address, logs } => {
                    dure_info!(
                        project_id = site_address,
                        "Mycart logs loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        merge_service_logs(
                            ui,
                            "mycart",
                            &site_address,
                            &mut row.drawer_state.mycart_logs,
                            logs,
                        );
                        row.drawer_state.mycart_loading = false;
                        // Silent 5s refreshes must not steal focus or touch the operation state.
                        // Full refresh owns state transition via RefreshCompleted (sent last).
                        let running = match &row.operation_state {
                            OperationState::InProgress { operation, .. }
                                if operation == "Refresh" =>
                            {
                                None
                            }
                            OperationState::InProgress { operation, .. } => Some(
                                operation == crate::ui_components::op_progress::LOADING_OLDER_LOGS,
                            ),
                            _ => None,
                        };
                        if running == Some(false) {
                            row.drawer_state.active_tab =
                                crate::viewmodel::mycart::DrawerTab::Mycart;

                            // Persist tab for auto-focus (matches manual click behavior at line 240)
                            let drawer_id = egui::Id::new("mycart_drawer").with(&site_address);
                            ui.data_mut(|d| {
                                d.insert_persisted(
                                    drawer_id,
                                    crate::viewmodel::mycart::DrawerTab::Mycart,
                                )
                            });
                        }

                        if running.is_some() {
                            row.operation_state = OperationState::Completed {
                                operation: tr!("mycart-checking-mycart"),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                    }
                }
                MycartEvent::XMPPProxyLogsLoaded { site_address, logs } => {
                    dure_info!(
                        project_id = site_address,
                        "XMPPProxy logs loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        merge_service_logs(
                            ui,
                            "xmppproxy",
                            &site_address,
                            &mut row.drawer_state.xmppproxy_logs,
                            logs,
                        );
                        row.drawer_state.xmppproxy_loading = false;
                        // Silent 5s refreshes must not steal focus or touch the operation state.
                        // Full refresh owns state transition via RefreshCompleted (sent last).
                        let running = match &row.operation_state {
                            OperationState::InProgress { operation, .. }
                                if operation == "Refresh" =>
                            {
                                None
                            }
                            OperationState::InProgress { operation, .. } => Some(
                                operation == crate::ui_components::op_progress::LOADING_OLDER_LOGS,
                            ),
                            _ => None,
                        };
                        if running == Some(false) {
                            row.drawer_state.active_tab =
                                crate::viewmodel::mycart::DrawerTab::XMPPProxy;

                            // Persist tab for auto-focus (matches manual click behavior at line 240)
                            let drawer_id = egui::Id::new("mycart_drawer").with(&site_address);
                            ui.data_mut(|d| {
                                d.insert_persisted(
                                    drawer_id,
                                    crate::viewmodel::mycart::DrawerTab::XMPPProxy,
                                )
                            });
                        }

                        if running.is_some() {
                            row.operation_state = OperationState::Completed {
                                operation: "Checking XMPPProxy".to_string(),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                    }
                }
                MycartEvent::Fail2BanRSLogsLoaded { site_address, logs } => {
                    dure_info!(
                        project_id = site_address,
                        "Fail2BanRS logs loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        merge_service_logs(
                            ui,
                            "fail2banrs",
                            &site_address,
                            &mut row.drawer_state.fail2banrs_logs,
                            logs,
                        );
                        row.drawer_state.fail2banrs_loading = false;
                        // Silent 5s refreshes must not steal focus or touch the operation state.
                        // Full refresh owns state transition via RefreshCompleted (sent last).
                        let running = match &row.operation_state {
                            OperationState::InProgress { operation, .. }
                                if operation == "Refresh" =>
                            {
                                None
                            }
                            OperationState::InProgress { operation, .. } => Some(
                                operation == crate::ui_components::op_progress::LOADING_OLDER_LOGS,
                            ),
                            _ => None,
                        };
                        if running == Some(false) {
                            row.drawer_state.active_tab =
                                crate::viewmodel::mycart::DrawerTab::Fail2BanRS;

                            // Persist tab for auto-focus (matches manual click behavior at line 240)
                            let drawer_id = egui::Id::new("mycart_drawer").with(&site_address);
                            ui.data_mut(|d| {
                                d.insert_persisted(
                                    drawer_id,
                                    crate::viewmodel::mycart::DrawerTab::Fail2BanRS,
                                )
                            });
                        }

                        if running.is_some() {
                            row.operation_state = OperationState::Completed {
                                operation: "Checking Fail2BanRS".to_string(),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                    }
                }
                MycartEvent::MycartConfigLoaded {
                    site_address,
                    config,
                } => {
                    dure_info!(
                        project_id = site_address,
                        "Mycart config loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.drawer_state.mycart_config = Some(config);
                        row.drawer_state.mycart_config_loading = false;
                    }
                }
                MycartEvent::XMPPProxyConfigLoaded {
                    site_address,
                    config,
                } => {
                    dure_info!(
                        project_id = site_address,
                        "XMPPProxy config loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.drawer_state.xmppproxy_config = Some(config);
                        row.drawer_state.xmppproxy_config_loading = false;
                    }
                }
                MycartEvent::Fail2BanRSConfigLoaded {
                    site_address,
                    config,
                } => {
                    dure_info!(
                        project_id = site_address,
                        "Fail2BanRS config loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.drawer_state.fail2banrs_config = Some(config);
                        row.drawer_state.fail2banrs_config_loading = false;
                    }
                }
                MycartEvent::Fail2BanRSNFTLoaded {
                    site_address,
                    nft_rules,
                } => {
                    dure_info!(
                        project_id = site_address,
                        "Fail2BanRS NFT rules loaded for {}",
                        site_address
                    );
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.drawer_state.fail2banrs_nft = Some(nft_rules);
                        row.drawer_state.fail2banrs_nft_loading = false;
                    }
                }
                MycartEvent::LoginChecked { site_address, ok } => {
                    dure_info!(project_id = site_address, "Login check: {}", ok);
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.login_ok = Some(ok);
                    }
                }
                MycartEvent::MycartChecked { site_address, ok } => {
                    dure_info!(project_id = site_address, "Mycart check: {}", ok);
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.mycart_ok = Some(ok);
                    }
                }
                MycartEvent::XMPPProxyChecked { site_address, ok } => {
                    dure_info!(project_id = site_address, "XMPPProxy check: {}", ok);
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.xmpp_ok = Some(ok);
                    }
                }
                MycartEvent::Fail2BanRSChecked { site_address, ok } => {
                    dure_info!(project_id = site_address, "Fail2BanRS check: {}", ok);
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.fail2ban_ok = Some(ok);
                    }
                }
                MycartEvent::RefreshCompleted { site_address } => {
                    if let Some(row) = self
                        .rows
                        .iter_mut()
                        .find(|r| r.site_address == site_address)
                    {
                        row.operation_state = OperationState::Completed {
                            operation: "Refresh".to_string(),
                            completed_at: chrono::Utc::now().timestamp(),
                        };
                    }
                }
                MycartEvent::CrontabLoaded { site_address, jobs } => {
                    dure_debug!(
                        project_id = site_address,
                        "CrontabLoaded: {} jobs",
                        jobs.len()
                    );
                    if let Some(dialog) = &mut self.crontab_dialog {
                        if dialog.site_address == site_address {
                            dialog.set_jobs(jobs);
                        }
                    }
                }
                MycartEvent::EnvFileWritten {
                    site_address,
                    ok,
                    error,
                } => {
                    dure_info!(
                        project_id = site_address,
                        "EnvFileWritten: ok={}", ok
                    );
                    self.install_env_dialog.applying = false;
                    if ok {
                        self.install_env_dialog.success = true;
                        self.install_env_dialog.error = None;
                    } else {
                        self.install_env_dialog.error = Some(
                            error.unwrap_or_else(|| "Unknown error".to_string()),
                        );
                    }
                }
                MycartEvent::Error { operation, error } => {
                    dure_error!("Mycart operation '{}' failed: {}", operation, error);
                    // Crontab load error: show in dialog
                    if operation.starts_with("list_crontab:") {
                        if let Some(dialog) = &mut self.crontab_dialog {
                            dialog.set_error(error.clone());
                        }
                    } else {
                        // Generic: stop progress on every running row
                        for row in self.rows.iter_mut() {
                            if let OperationState::InProgress { operation: op, .. } =
                                &row.operation_state
                            {
                                row.operation_state = OperationState::Failed {
                                    operation: op.clone(),
                                    error: error.clone(),
                                    failed_at: chrono::Utc::now().timestamp(),
                                };
                            }
                        }
                    }
                }
                _ => {
                    // Other events not handled in UI yet
                }
            }
        }
    }

    fn handle_action(
        &mut self,
        _current_profile: &Option<ProfileContext>,
        action: MycartAction,
        vm: Option<&mut crate::viewmodel::ViewModel>,
        current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        match action {
            MycartAction::OpenDrawer(site) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                    row.drawer_open = !row.drawer_open;
                }
            }
            MycartAction::OpenCrontabDialog(site) => {
                self.crontab_dialog = Some(CrontabDialog::new(site.clone()));
                dure_debug!(project_id = site, "LoadCrontab triggered");
                if let Some(ref vm) = vm {
                    if let Err(e) = vm.list_mycart_crontab(site.clone()) {
                        dure_error!(project_id = site, "LoadCrontab: send failed: {}", e);
                        if let Some(dialog) = &mut self.crontab_dialog {
                            dialog.set_error(format!("Failed to load crontab: {}", e));
                        }
                    }
                } else {
                    // vm not available here (recursive call after action) — retry next frame
                    self.crontab_reload_pending = Some(site);
                }
            }
            MycartAction::Refresh(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                        row.login_ok = None;
                        row.mycart_ok = None;
                        row.xmpp_ok = None;
                        row.fail2ban_ok = None;
                        row.operation_state = OperationState::InProgress {
                            operation: "Refresh".to_string(),
                            started_at: chrono::Utc::now().timestamp(),
                        };
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.refresh_mycart_site(site, (*current_profile_kdbx).clone());
                    }
                }
            }
            MycartAction::Delete(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(config_path) = &self.config_path {
                        if let Err(e) = mycart::delete_mycart_site(config_path, &site) {
                            self.load_error = Some(format!("Failed to delete site: {}", e));
                        } else {
                            dure_info!(project_id = site, "Deleted mycart site");
                            if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                                let _ = crate::storage::models::opslog::create_log(
                                    &mut conn,
                                    NewOperationLog::mycart(&site, "delete_site", "config"),
                                );
                            }
                            self.loaded = false; // Trigger reload
                        }
                    }
                }
            }
            MycartAction::LoadStats(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let (Some(config_path), Some(row)) = (
                        &self.config_path,
                        self.rows.iter_mut().find(|r| r.site_address == site),
                    ) {
                        row.operation_state = OperationState::InProgress {
                            operation: "Loading stats".to_string(),
                            started_at: chrono::Utc::now().timestamp(),
                        };

                        // Load stats and seller info in parallel
                        let stats_result =
                            smol::block_on(mycart::get_site_stats(config_path, &site));
                        let seller_result =
                            smol::block_on(mycart::get_seller_info(config_path, &site));

                        match (stats_result, seller_result) {
                            (Ok(stats), Ok(seller)) => {
                                row.drawer_state.stats = Some(stats);
                                row.seller_info = Some(seller);
                                row.operation_state = OperationState::Completed {
                                    operation: "Loading stats".to_string(),
                                    completed_at: chrono::Utc::now().timestamp(),
                                };
                            }
                            (Err(e), _) | (_, Err(e)) => {
                                row.operation_state = OperationState::Failed {
                                    operation: "Loading stats".to_string(),
                                    error: e.to_string(),
                                    failed_at: chrono::Utc::now().timestamp(),
                                };
                            }
                        }
                    }
                }
            }
            // ponytail: LoadLogs removed - replaced by service-specific Check actions (Phase 4)
            MycartAction::LoadLogs(_site) => {}
            MycartAction::LoadCrontab(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let (Some(config_path), Some(row)) = (
                        &self.config_path,
                        self.rows.iter_mut().find(|r| r.site_address == site),
                    ) {
                        row.drawer_state.crontab_loading = true;
                        row.drawer_state.crontab_error = None;

                        match smol::block_on(mycart::get_site_crontab(config_path, &site)) {
                            Ok(jobs) => {
                                row.drawer_state.crontab_jobs = jobs;
                                row.drawer_state.crontab_loading = false;
                                row.drawer_state.active_tab = DrawerTab::Operations;
                            }
                            Err(e) => {
                                row.drawer_state.crontab_loading = false;
                                row.drawer_state.crontab_error = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            MycartAction::ToggleCronjob {
                site_address,
                job_id,
                enabled,
            } => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let (Some(config_path), Some(row)) = (
                        &self.config_path,
                        self.rows
                            .iter_mut()
                            .find(|r| r.site_address == site_address),
                    ) {
                        match smol::block_on(mycart::update_site_cronjob_enabled(
                            config_path,
                            &site_address,
                            &job_id,
                            enabled,
                        )) {
                            Ok(()) => {
                                dure_info!(project_id = site_address, "ToggleCronjob success");
                                if let Ok(mut conn) = crate::calc::db::establish_connection_result()
                                {
                                    let _ = crate::storage::models::opslog::create_log(
                                        &mut conn,
                                        NewOperationLog::mycart(
                                            &site_address,
                                            "toggle_cronjob",
                                            "config",
                                        )
                                        .details(format!("job_id={},enabled={}", job_id, enabled)),
                                    );
                                }
                                row.drawer_state.crontab_error = None;
                                // Job list will be reloaded by OpenCrontabDialog action
                            }
                            Err(e) => {
                                row.drawer_state.crontab_error = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            MycartAction::SetCronjobInterval {
                site_address,
                job_id,
                interval,
            } => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let (Some(config_path), Some(row)) = (
                        &self.config_path,
                        self.rows
                            .iter_mut()
                            .find(|r| r.site_address == site_address),
                    ) {
                        match smol::block_on(mycart::update_site_cronjob_interval(
                            config_path,
                            &site_address,
                            &job_id,
                            &interval,
                        )) {
                            Ok(()) => {
                                dure_info!(project_id = site_address, "SetCronjobInterval success");
                                if let Ok(mut conn) = crate::calc::db::establish_connection_result()
                                {
                                    let _ = crate::storage::models::opslog::create_log(
                                        &mut conn,
                                        NewOperationLog::mycart(
                                            &site_address,
                                            "set_interval",
                                            "config",
                                        )
                                        .details(format!(
                                            "job_id={},interval={}",
                                            job_id, interval
                                        )),
                                    );
                                }
                                row.drawer_state.crontab_error = None;
                                // Job list will be reloaded by OpenCrontabDialog action
                            }
                            Err(e) => {
                                row.drawer_state.crontab_error = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            MycartAction::UpdateCronjob {
                site_address,
                job_id,
                patch,
            } => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let (Some(config_path), Some(row)) = (
                        &self.config_path,
                        self.rows
                            .iter_mut()
                            .find(|r| r.site_address == site_address),
                    ) {
                        dure_info!(project_id = site_address, "UpdateCronjob: Calling API");

                        // Log operation
                        let log =
                            NewOperationLog::mycart(&site_address, "crontab_patch", "mycart_api")
                                .status(OperationStatus::Running)
                                .details(format!("job_id={}", job_id));
                        if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                            let _ = crate::storage::models::opslog::create_log(&mut conn, log);
                        }

                        match smol::block_on(mycart::update_site_cronjob(
                            config_path,
                            &site_address,
                            &job_id,
                            patch,
                        )) {
                            Ok(()) => {
                                dure_info!(project_id = site_address, "UpdateCronjob success");
                                row.drawer_state.crontab_error = None;
                                // Job list will be reloaded by OpenCrontabDialog action
                            }
                            Err(e) => {
                                dure_error!(
                                    project_id = site_address,
                                    "UpdateCronjob failed: {}",
                                    e
                                );
                                row.drawer_state.crontab_error = Some(e.to_string());
                            }
                        }
                    }
                }
            }
            MycartAction::CheckDureMycart(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                        row.drawer_state.mycart_loading = true;
                        row.drawer_state.mycart_config_loading = true;
                        row.operation_state = OperationState::InProgress {
                            operation: "Checking DureMycart".to_string(),
                            started_at: chrono::Utc::now().timestamp(),
                        };
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.load_mycart_logs(
                            site.clone(),
                            crate::calc::log_merge::LOG_CHUNK,
                            (*current_profile_kdbx).clone(),
                        );
                        let _ =
                            vm.load_mycart_config(site.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = site, "Mycart check triggered for {}", site);
                    }
                }
            }
            MycartAction::CheckXmppProxy(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                        row.drawer_state.xmppproxy_loading = true;
                        row.drawer_state.xmppproxy_config_loading = true;
                        row.operation_state = OperationState::InProgress {
                            operation: "Checking XMPPProxy".to_string(),
                            started_at: chrono::Utc::now().timestamp(),
                        };
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.load_xmppproxy_logs(
                            site.clone(),
                            crate::calc::log_merge::LOG_CHUNK,
                            (*current_profile_kdbx).clone(),
                        );
                        let _ =
                            vm.load_xmppproxy_config(site.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = site, "XMPPProxy check triggered for {}", site);
                    }
                }
            }
            MycartAction::CheckFail2BanRS(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.site_address == site) {
                        row.drawer_state.fail2banrs_loading = true;
                        row.drawer_state.fail2banrs_config_loading = true;
                        row.drawer_state.fail2banrs_nft_loading = true;
                        row.operation_state = OperationState::InProgress {
                            operation: "Checking Fail2BanRS".to_string(),
                            started_at: chrono::Utc::now().timestamp(),
                        };
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.load_fail2banrs_logs(
                            site.clone(),
                            crate::calc::log_merge::LOG_CHUNK,
                            (*current_profile_kdbx).clone(),
                        );
                        let _ = vm
                            .load_fail2banrs_config(site.clone(), (*current_profile_kdbx).clone());
                        let _ =
                            vm.load_fail2banrs_nft(site.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = site, "Fail2BanRS check triggered for {}", site);
                    }
                }
            }
            MycartAction::OpenInstallEnv(site) => {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(config_path) = &self.config_path {
                    let app_config = AppConfig::load_or_default(config_path);
                    let available_domains = app_config
                        .dns_domains
                        .iter()
                        .map(|d| d.domain.clone())
                        .collect();
                    let available_sellers = app_config
                        .seller_infos
                        .iter()
                        .map(|s| (s.id.clone(), s.business_name.clone()))
                        .collect();
                    // Load env fields from existing env_fields in config or empty
                    let env_fields = vec![];
                    self.install_env_dialog.open(
                        site,
                        available_domains,
                        available_sellers,
                        env_fields,
                    );
                }
            }
        }
    }
}

/// Merge freshly fetched log tails into those already held, per file, dropping
/// duplicated lines, and tell each paged view how many lines the fetch returned.
fn merge_service_logs(
    ui: &egui::Ui,
    service: &str,
    site: &str,
    held: &mut std::collections::HashMap<String, Vec<String>>,
    fetched: std::collections::HashMap<String, Vec<String>>,
) {
    for (file, lines) in fetched {
        let before = held.get(&file).map_or(0, Vec::len);
        log::info!(
            "[logpage] {service}/{file} for {site}: held {before}, fetched {}",
            lines.len()
        );
        let merged = crate::calc::log_merge::merge_tail(
            held.get(&file).map(Vec::as_slice).unwrap_or(&[]),
            &lines,
        );
        crate::ui_components::drawer::finish_log_fetch(
            ui,
            &crate::ui_components::drawer::log_view_key(service, &file, site),
            merged.len().saturating_sub(before),
        );
        log::info!("[logpage] {service}/{file}: merged -> {}", merged.len());
        held.insert(file, merged);
    }
}
