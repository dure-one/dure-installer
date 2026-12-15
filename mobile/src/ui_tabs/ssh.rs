//! SSH tab - SSH host configuration and management with drawer

use crate::{dure_debug, dure_error, dure_info, dure_warn};
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, MaterialButton};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

use crate::config::{AppConfig, SshHostConfig};
use crate::ui_dlg::ssh::{AddHostDialog, EditHostDialog, RemoveDureDialog, SshErrorDialog};
use crate::viewmodel::ssh::{DrawerState, DrawerTab};

// Button spacing matching Platform tab
const BUTTON_VERTICAL_SPACING: f32 = 4.0;
const BUTTON_HORIZONTAL_SPACING: f32 = 4.0;

/// Operation state for visual feedback with timestamps
#[derive(Debug, Clone, PartialEq, Default)]
pub enum OperationState {
    #[default]
    Idle,
    InProgress {
        operation: String,
        started_at: i64, // Unix timestamp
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

impl OperationState {
    pub fn start(operation: impl Into<String>) -> Self {
        Self::InProgress {
            operation: operation.into(),
            started_at: chrono::Utc::now().timestamp(),
        }
    }

    pub fn complete(self) -> Self {
        if let Self::InProgress { operation, .. } = self {
            Self::Completed {
                operation,
                completed_at: chrono::Utc::now().timestamp(),
            }
        } else {
            self
        }
    }

    pub fn fail(self, error: impl Into<String>) -> Self {
        if let Self::InProgress { operation, .. } = self {
            Self::Failed {
                operation,
                error: error.into(),
                failed_at: chrono::Utc::now().timestamp(),
            }
        } else {
            self
        }
    }

    pub fn reset(&mut self) {
        *self = Self::Idle;
    }
}

/// SSH connection check result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SshCheckResult {
    pub connected: bool,
    pub error: Option<String>,
    pub checked_at: i64,
}

/// Host system check result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HostCheckResult {
    pub installed: bool,
    pub missing_packages: Vec<String>,
    pub checked_at: i64,
}

/// Docker installation check result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DockerCheckResult {
    pub installed: bool,
    pub version: Option<String>,
    pub checked_at: i64,
}

/// Dure service check result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DureCheckResult {
    pub installed: bool,
    pub running: bool,
    pub services: Vec<String>,
    #[serde(default)]
    pub containers: Vec<crate::calc::dure_mycart::DureContainer>,
    pub checked_at: i64,
}

/// SSH row data for data table
#[derive(Clone, Debug)]
pub struct SshRow {
    // Identity
    pub host: String, // IP address (row key)
    pub port: u16,
    pub platform_id: Option<String>, // Connected platform ID (if applicable)
    pub keyring_domain: Option<String>, // Keyring domain for SSH key lookup
    pub username: Option<String>,    // Username extracted from host config
    pub domain: Option<String>,      // Domain or hostname if different from IP

    // Connection state
    pub ssh_connected: bool,

    // Service flags
    pub host_installed: bool,
    pub docker_installed: bool,
    pub dure_installed: bool,

    // SSH key for copy action
    pub ssh_private_key: Option<String>,

    // Drawer state
    pub drawer_open: bool,
    pub drawer_state: DrawerState,

    // Operation state tracking
    pub operation_state: OperationState,
    // True while a full Refresh is in flight; suppresses intermediate saves
    pub is_refreshing: bool,

    // Last check results
    pub last_ssh_check: Option<SshCheckResult>,
    pub last_host_check: Option<HostCheckResult>,
    pub last_docker_check: Option<DockerCheckResult>,
    pub last_dure_check: Option<DureCheckResult>,

    // SSH Tunnel state
    pub tunnel_enabled: bool,
    pub tunnel_local_port: Option<u16>,
    pub tunnel_remote_host: Option<String>,
    pub tunnel_remote_port: Option<u16>,
    pub tunnel_status: crate::viewmodel::ssh::TunnelStatus,
}

/// Actions that can be triggered from SSH table rows
#[derive(Debug, Clone)]
enum SshAction {
    Refresh(String),       // host
    SshCheck(String),      // host
    Edit(String),          // host
    Delete(String),        // host
    CheckHost(String),     // host
    InstallHost(String),   // host
    CheckDocker(String),   // host
    InstallDocker(String), // host
    RemoveDocker(String),  // host
    CheckDure(String),     // host
    InstallDure(String),   // host (triggers .env dialog)
    RemoveDure(String),    // host
    ToggleTunnel(String),  // host
}

/// Render operations column with 3 rows of conditional buttons
fn render_operations_column(
    ui: &mut egui::Ui,
    row: &SshRow,
    action_trigger: &mut Option<SshAction>,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = BUTTON_VERTICAL_SPACING;
        ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;

        let operation_in_progress =
            matches!(row.operation_state, OperationState::InProgress { .. });
        let overlay_pos = ui.cursor().min;
        let column_width = ui.available_width();
        let ssh_ok = row.ssh_connected;

        // Row 1: Basic operations (always enabled — needed to reconnect)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;

            if ui
                .add(MaterialButton::outlined(tr!("ssh-button-refresh")).small())
                .on_hover_text(tr!("ssh-button-refresh-tooltip"))
                .clicked()
            {
                *action_trigger = Some(SshAction::Refresh(row.host.clone()));
            }

            if ui
                .add(MaterialButton::outlined(tr!("ssh-button-ssh-check")).small())
                .on_hover_text(tr!("ssh-button-ssh-check-tooltip"))
                .clicked()
            {
                *action_trigger = Some(SshAction::SshCheck(row.host.clone()));
            }

            if ui
                .add(MaterialButton::outlined(tr!("ssh-button-edit")).small())
                .on_hover_text(tr!("ssh-button-edit-tooltip"))
                .clicked()
            {
                *action_trigger = Some(SshAction::Edit(row.host.clone()));
            }

            if ui
                .add(MaterialButton::outlined(tr!("ssh-button-delete")).small())
                .on_hover_text(tr!("ssh-button-delete-tooltip"))
                .clicked()
            {
                *action_trigger = Some(SshAction::Delete(row.host.clone()));
            }

            // Tunnel toggle
            let tunnel_label: String = if row.tunnel_enabled {
                tr!("ssh-tunnel-on")
            } else {
                tr!("ssh-tunnel-off")
            };
            let tunnel_button = if row.tunnel_enabled {
                MaterialButton::filled(&tunnel_label).small()
            } else {
                MaterialButton::outlined(&tunnel_label).small()
            };
            if ui
                .add(tunnel_button)
                .on_hover_text(tr!("ssh-tunnel-toggle-tooltip"))
                .clicked()
            {
                *action_trigger = Some(SshAction::ToggleTunnel(row.host.clone()));
            }
        });

        // Row 2: Host and Docker (disabled when SSH not connected)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;

            if ui
                .add_enabled(
                    ssh_ok,
                    MaterialButton::outlined(tr!("ssh-button-check-host")).small(),
                )
                .on_hover_text(tr!("ssh-button-check-host-tooltip"))
                .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                .clicked()
            {
                *action_trigger = Some(SshAction::CheckHost(row.host.clone()));
            }

            if !row.host_installed
                && ui
                    .add_enabled(
                        ssh_ok,
                        MaterialButton::outlined(tr!("ssh-button-install-host")).small(),
                    )
                    .on_hover_text(tr!("ssh-button-install-host-tooltip"))
                    .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                    .clicked()
            {
                *action_trigger = Some(SshAction::InstallHost(row.host.clone()));
            }

            if ui
                .add_enabled(
                    ssh_ok,
                    MaterialButton::outlined(tr!("ssh-button-check-docker")).small(),
                )
                .on_hover_text(tr!("ssh-button-check-docker-tooltip"))
                .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                .clicked()
            {
                *action_trigger = Some(SshAction::CheckDocker(row.host.clone()));
            }

            if !row.docker_installed {
                if ui
                    .add_enabled(
                        ssh_ok,
                        MaterialButton::outlined(tr!("ssh-button-install-docker")).small(),
                    )
                    .on_hover_text(tr!("ssh-button-install-docker-tooltip"))
                    .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                    .clicked()
                {
                    *action_trigger = Some(SshAction::InstallDocker(row.host.clone()));
                }
            } else if ui
                .add_enabled(
                    ssh_ok,
                    MaterialButton::outlined(tr!("ssh-button-remove-docker")).small(),
                )
                .on_hover_text(tr!("ssh-button-remove-docker-tooltip"))
                .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                .clicked()
            {
                *action_trigger = Some(SshAction::RemoveDocker(row.host.clone()));
            }
        });

        // Row 3: Dure operations (disabled when SSH not connected)
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;

            if ui
                .add_enabled(
                    ssh_ok,
                    MaterialButton::outlined(tr!("ssh-button-check-dure")).small(),
                )
                .on_hover_text(tr!("ssh-button-check-dure-tooltip"))
                .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                .clicked()
            {
                *action_trigger = Some(SshAction::CheckDure(row.host.clone()));
            }

            if !row.dure_installed {
                if ui
                    .add_enabled(
                        ssh_ok,
                        MaterialButton::outlined(tr!("ssh-button-install-dure")).small(),
                    )
                    .on_hover_text(tr!("ssh-button-install-dure-tooltip"))
                    .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                    .clicked()
                {
                    *action_trigger = Some(SshAction::InstallDure(row.host.clone()));
                }
            } else if ui
                .add_enabled(
                    ssh_ok,
                    MaterialButton::outlined(tr!("ssh-button-remove-dure")).small(),
                )
                .on_hover_text(tr!("ssh-button-remove-dure-tooltip"))
                .on_disabled_hover_text(tr!("ssh-button-disabled-no-connection"))
                .clicked()
            {
                *action_trigger = Some(SshAction::RemoveDure(row.host.clone()));
            }
        });

        if operation_in_progress {
            let label = if let OperationState::InProgress { operation, .. } = &row.operation_state {
                operation.as_str()
            } else {
                ""
            };
            crate::ui_components::progress_overlay::operation_overlay(
                ui,
                overlay_pos,
                column_width,
                label,
            );
        }
    });
}

/// Render host column with platform badge
fn render_host_column(ui: &mut egui::Ui, row: &SshRow) {
    use egui_material3::{badge, theme::get_global_color, BadgeColor, BadgeSize};

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;

        // Extract IP for display (username@ip → ip)
        let host_display = if row.host.contains('@') {
            row.host.split('@').next_back().unwrap_or(&row.host)
        } else {
            &row.host
        };

        // Badges horizontal above host
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            if let Some(platform_id) = &row.platform_id {
                ui.add(
                    badge(platform_id)
                        .color(BadgeColor::Primary)
                        .size(BadgeSize::Small),
                );
            }

            if let Some(username) = &row.username {
                ui.add(
                    badge(username)
                        .color(BadgeColor::Primary)
                        .size(BadgeSize::Small),
                );
            }

            if let Some(domain) = &row.domain {
                if domain != host_display {
                    ui.add(
                        badge(domain)
                            .color(BadgeColor::Primary)
                            .size(BadgeSize::Small),
                    );
                }
            }
        });

        // Host IP (PRIMARY - big bold text)
        ui.label(
            egui::RichText::new(host_display)
                .size(16.0)
                .strong()
                .color(get_global_color("onSurface")),
        );
    });
}

/// SSH tab state
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct SshTab {
    /// SSH rows for data table
    #[cfg_attr(feature = "serde", serde(skip))]
    rows: Vec<SshRow>,

    #[cfg_attr(feature = "serde", serde(skip))]
    loaded: bool,

    /// Error dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    error_dialog: SshErrorDialog,

    /// Config file last modified time (to detect changes)
    #[cfg_attr(feature = "serde", serde(skip))]
    config_last_modified: Option<std::time::SystemTime>,

    /// Add host dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    add_dialog: AddHostDialog,

    /// Edit host dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    edit_dialog: EditHostDialog,

    // Install Dure dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    show_install_dure_dialog: bool,

    #[cfg_attr(feature = "serde", serde(skip))]
    install_dure_host: String,

    #[cfg_attr(feature = "serde", serde(skip))]
    install_dure_domain: String,

    #[cfg_attr(feature = "serde", serde(skip))]
    install_dure_image_tag: String,

    /// Remove Dure dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    remove_dure_dialog: RemoveDureDialog,

    /// Remove Docker confirm dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    remove_docker_confirm_dialog: crate::ui_dlg::ssh::RemoveDockerConfirmDialog,
    /// (log view key, lines received) of older-log fetches not yet reported to the view
    finished_log_fetches: Vec<(String, usize)>,

    /// Automatic refresh deadline for log updates after operations
    #[cfg_attr(feature = "serde", serde(skip))]
    refresh_until: Option<Instant>,

    /// Install Dure wizard dialog
    #[cfg_attr(feature = "serde", serde(skip))]
    install_dure_dialog: Option<crate::ui_dlg::ssh::install_dure::InstallDure>,

    /// Track if initial tunnel cleanup has been done
    #[cfg_attr(feature = "serde", serde(skip))]
    initial_tunnel_cleanup_done: bool,

    /// Hosts pending auto-refresh after install completes
    #[cfg_attr(feature = "serde", serde(skip))]
    pending_refreshes: Vec<String>,

    /// Pending mycart add from DureInstall success (host, platform_id, site_address, admin_email, admin_password)
    #[cfg_attr(feature = "serde", serde(skip))]
    pending_mycart_add: Option<(
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )>,
}

impl Default for SshTab {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            loaded: false,
            error_dialog: SshErrorDialog::new(),
            config_last_modified: None,
            add_dialog: AddHostDialog::new(),
            edit_dialog: EditHostDialog::new(),
            show_install_dure_dialog: false,
            install_dure_host: String::new(),
            install_dure_domain: String::new(),
            install_dure_image_tag: "latest".to_string(),
            remove_dure_dialog: RemoveDureDialog::new(),
            remove_docker_confirm_dialog: crate::ui_dlg::ssh::RemoveDockerConfirmDialog::new(),
            finished_log_fetches: Vec::new(),
            refresh_until: None,
            install_dure_dialog: None,
            initial_tunnel_cleanup_done: false,
            pending_refreshes: Vec::new(),
            pending_mycart_add: None,
        }
    }
}

/// Get config file path
#[cfg(not(target_arch = "wasm32"))]
fn get_config_path(
    profile: &Option<crate::calc::profile::ProfileContext>,
) -> Result<std::path::PathBuf, String> {
    match profile {
        Some(ctx) => Ok(ctx.config_file.clone()),
        None => Err(tr!("ssh-error-no-profile")),
    }
}

/// Load application config
#[cfg(not(target_arch = "wasm32"))]
fn load_config(
    profile: &Option<crate::calc::profile::ProfileContext>,
) -> Result<(AppConfig, std::path::PathBuf), String> {
    let config_path = get_config_path(profile)?;
    let app_config = AppConfig::load_or_default(&config_path);
    Ok((app_config, config_path))
}

impl SshTab {
    /// Load SSH hosts from config and build row data
    fn load_rows(&mut self, profile: &Option<crate::calc::profile::ProfileContext>) {
        // Preserve transient row state across config reloads
        let mut existing_row_states: std::collections::HashMap<
            String,
            (DrawerState, bool, OperationState, bool),
        > = self
            .rows
            .iter()
            .map(|row| {
                (
                    row.host.clone(),
                    (
                        row.drawer_state.clone(),
                        row.drawer_open,
                        // Only keep InProgress state; completed/failed states are stale after reload
                        if matches!(row.operation_state, OperationState::InProgress { .. }) {
                            row.operation_state.clone()
                        } else {
                            OperationState::Idle
                        },
                        row.is_refreshing,
                    ),
                )
            })
            .collect();

        self.rows.clear();
        self.error_dialog.close();

        #[cfg(not(target_arch = "wasm32"))]
        {
            match load_config(profile) {
                Ok((mut app_config, config_path)) => {
                    // Cache config file metadata
                    if let Ok(metadata) = std::fs::metadata(&config_path) {
                        if let Ok(modified) = metadata.modified() {
                            self.config_last_modified = Some(modified);
                        }
                    }

                    // ponytail: tunnels don't survive restart, clear stale state from config (once)
                    if !self.initial_tunnel_cleanup_done {
                        let mut config_changed = false;
                        for host_cfg in &mut app_config.ssh_hosts {
                            if host_cfg.tunnel_enabled {
                                host_cfg.tunnel_enabled = false;
                                config_changed = true;
                            }
                        }
                        if config_changed {
                            let _ = app_config.save(&config_path);
                        }
                        self.initial_tunnel_cleanup_done = true;
                    }

                    for host_config in &app_config.ssh_hosts {
                        // Reuse existing transient state if available
                        let (drawer_state, drawer_open, operation_state, is_refreshing) =
                            existing_row_states
                                .remove(&host_config.host)
                                .unwrap_or_else(|| {
                                    let mut state = DrawerState::new();
                                    state.set_ssh_host(host_config.host.clone());
                                    (state, false, OperationState::Idle, false)
                                });

                        // Extract username and domain/IP from host config
                        let (username, domain) = if host_config.host.contains('@') {
                            let parts: Vec<&str> = host_config.host.split('@').collect();
                            (
                                Some(parts[0].to_string()),
                                Some(parts.get(1).unwrap_or(&"").to_string()),
                            )
                        } else {
                            (None, None)
                        };

                        // Use tunnel state from config (cleared on first load only)
                        let tunnel_enabled = host_config.tunnel_enabled;
                        let tunnel_status = if host_config.tunnel_enabled {
                            crate::viewmodel::ssh::TunnelStatus::Active
                        } else {
                            crate::viewmodel::ssh::TunnelStatus::Inactive
                        };

                        self.rows.push(SshRow {
                            host: host_config.host.clone(), // Keep original format for lookups
                            port: host_config.port,
                            platform_id: host_config.platform_id.clone(),
                            keyring_domain: host_config.keyring_domain.clone(),
                            username,
                            domain,
                            ssh_connected: host_config
                                .last_ssh_check
                                .as_ref()
                                .is_some_and(|c| c.connected),
                            host_installed: host_config
                                .last_host_check
                                .as_ref()
                                .is_some_and(|c| c.installed),
                            docker_installed: host_config
                                .last_docker_check
                                .as_ref()
                                .is_some_and(|c| c.installed),
                            dure_installed: host_config
                                .last_dure_check
                                .as_ref()
                                .is_some_and(|c| c.installed),
                            ssh_private_key: host_config.private_key_path.clone(),
                            drawer_open,
                            drawer_state,
                            operation_state,
                            is_refreshing,
                            last_ssh_check: host_config.last_ssh_check.clone(),
                            last_host_check: host_config.last_host_check.clone(),
                            last_docker_check: host_config.last_docker_check.clone(),
                            last_dure_check: host_config.last_dure_check.clone(),
                            tunnel_enabled,
                            tunnel_local_port: host_config.tunnel_local_port,
                            tunnel_remote_host: host_config.tunnel_remote_host.clone(),
                            tunnel_remote_port: host_config.tunnel_remote_port,
                            tunnel_status,
                        });
                    }
                    self.loaded = true;
                }
                Err(e) => {
                    self.error_dialog
                        .open(format!("Failed to load config: {}", e));
                    self.loaded = true;
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            self.error_dialog.open(tr!("ssh-error-wasm"));
            self.loaded = true;
        }
    }

    /// Reset loaded flag to force config reload on next render
    pub fn reset_loaded(&mut self) {
        self.loaded = false;
    }

    /// Check if config file has changed since last load
    #[cfg(not(target_arch = "wasm32"))]
    pub fn should_reload_config(
        &self,
        profile: &Option<crate::calc::profile::ProfileContext>,
    ) -> bool {
        // If never loaded, should reload
        if self.config_last_modified.is_none() {
            return true;
        }

        // Get current config file metadata
        if let Ok(config_path) = get_config_path(profile) {
            if let Ok(metadata) = std::fs::metadata(&config_path) {
                if let Ok(current_modified) = metadata.modified() {
                    // Compare with cached metadata
                    return Some(current_modified) != self.config_last_modified;
                }
            }
        }

        // If we can't get metadata, don't reload (ponytail: fail safe)
        false
    }

    #[cfg(target_arch = "wasm32")]
    pub fn should_reload_config(
        &self,
        _profile: &Option<crate::calc::profile::ProfileContext>,
    ) -> bool {
        // WASM doesn't have config files
        false
    }

    /// Returns true if automatic refresh window is active (for log updates)
    pub fn needs_refresh(&mut self) -> bool {
        if let Some(deadline) = self.refresh_until {
            if Instant::now() < deadline {
                true // Still within 5-second refresh window
            } else {
                self.refresh_until = None; // Clear expired deadline
                false
            }
        } else {
            false
        }
    }

    pub fn take_mycart_pending(
        &mut self,
    ) -> Option<(
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> {
        self.pending_mycart_add.take()
    }

    /// Save SSH check cache results to config
    #[cfg(not(target_arch = "wasm32"))]
    fn save_ssh_cache(
        &self,
        profile: &Option<crate::calc::profile::ProfileContext>,
        host: &str,
        last_ssh_check: Option<SshCheckResult>,
        last_host_check: Option<HostCheckResult>,
        last_docker_check: Option<DockerCheckResult>,
        last_dure_check: Option<DureCheckResult>,
    ) {
        dure_info!("Saving SSH cache for host: {}", host);
        match load_config(profile) {
            Ok((mut app_config, config_path)) => {
                dure_info!("Config loaded from: {:?}", config_path);
                if let Some(host_config) = app_config.ssh_hosts.iter_mut().find(|h| h.host == host)
                {
                    dure_info!("Found host config for: {}", host);
                    host_config.last_ssh_check = last_ssh_check;
                    host_config.last_host_check = last_host_check;
                    host_config.last_docker_check = last_docker_check;
                    host_config.last_dure_check = last_dure_check;

                    match app_config.save(&config_path) {
                        Ok(_) => dure_info!("SSH cache saved successfully to: {:?}", config_path),
                        Err(e) => dure_error!("Failed to save SSH cache to config: {}", e),
                    }
                } else {
                    dure_error!(
                        "Host '{}' not found in config. Available hosts: {:?}",
                        host,
                        app_config
                            .ssh_hosts
                            .iter()
                            .map(|h| &h.host)
                            .collect::<Vec<_>>()
                    );
                }
            }
            Err(e) => {
                dure_error!("Failed to load config for saving SSH cache: {}", e);
            }
        }
    }

    /// Find domain for SSH host by looking up platform config
    ///
    /// Logic:
    /// 1. Extract IP from host string (e.g., "root@1.2.3.4" → "1.2.3.4")
    /// 2. Find platform containing VM with matching external_ip
    /// 3. Check platform.bound_domain first
    /// 4. Fall back to dns_domains entry with matching platform_id
    #[cfg(not(target_arch = "wasm32"))]
    fn find_domain_for_host(host: &str, config_path: &std::path::PathBuf) -> Option<String> {
        use crate::config::AppConfig;

        // Extract IP from host (format: "user@ip" or "ip")
        let ip = host.split('@').next_back().unwrap_or(host);

        // Load config
        let config = AppConfig::load(config_path).ok()?;

        // Find platform with VM matching this IP
        for platform in &config.platforms {
            for vm in &platform.vms {
                if vm.external_ip.as_deref() == Some(ip) {
                    // Found matching platform, check bound_domain first
                    if let Some(ref domain) = platform.bound_domain {
                        dure_info!("Found bound_domain {} for host {}", domain, host);
                        return Some(domain.clone());
                    }

                    // Get platform identifier (GCP uses gcp_selected_project_id)
                    let platform_id = if platform.platform_type == "gcp" {
                        platform.gcp_selected_project_id.as_ref()
                    } else {
                        None
                    };

                    // Look for domain in dns_domains with matching platform_id
                    if let Some(pid) = platform_id {
                        for dns_domain in &config.dns_domains {
                            if dns_domain.platform_id.as_ref() == Some(pid) {
                                dure_info!(
                                    "Found dns_domain {} for platform_id {} (host {})",
                                    dns_domain.domain,
                                    pid,
                                    host
                                );
                                return Some(dns_domain.domain.clone());
                            }
                        }
                    }

                    dure_error!("Platform found for host {} but no domain configured", host);
                    return None;
                }
            }
        }

        dure_error!("No platform found with VM matching host {}", host);
        None
    }

    /// Handle ViewModel events to update UI state
    fn handle_event(
        &mut self,
        event: crate::viewmodel::ViewModelEvent,
        profile: &Option<crate::calc::profile::ProfileContext>,
    ) {
        use crate::viewmodel::ssh::SshEvent;
        use crate::viewmodel::ViewModelEvent;

        match event {
            ViewModelEvent::Ssh(SshEvent::HostAdded { name, focus_tab }) => {
                dure_info!("SSH host {} added", name);
                // Note: focus_tab will be used when drawer opens for new host
                let _ = focus_tab; // Silence unused warning for now
                self.loaded = false; // Trigger reload
            }

            ViewModelEvent::Ssh(SshEvent::HostDeleted { name, focus_tab }) => {
                dure_info!("SSH host {} deleted", name);
                let _ = focus_tab; // Not used - no drawer to focus after deletion

                // Remove from config
                #[cfg(not(target_arch = "wasm32"))]
                if let Ok((mut app_config, config_path)) = load_config(profile) {
                    app_config.ssh_hosts.retain(|h| h.host != name);
                    let _ = app_config.save(&config_path);
                }

                self.loaded = false; // Trigger reload
            }

            ViewModelEvent::Ssh(SshEvent::DockerStatusRetrieved {
                name, installed, ..
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == name) {
                    row.docker_installed = installed;
                }
            }

            ViewModelEvent::Ssh(SshEvent::RefreshCompleted {
                host,
                ssh_connected,
                host_installed,
                docker_installed,
                dure_installed,
                ssh_error,
                host_missing_packages,
                docker_version,
                dure_running,
                dure_services,
                host_status_raw,
                docker_ps_raw,
                dure_containers,
                focus_tab,
            }) => {
                #[cfg(not(target_arch = "wasm32"))]
                let cache_data = {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        let now = chrono::Utc::now().timestamp();

                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        row.ssh_connected = ssh_connected;
                        row.host_installed = host_installed;
                        row.docker_installed = docker_installed;
                        row.dure_installed = dure_installed;
                        row.operation_state = OperationState::Completed {
                            operation: tr!("ssh-operation-refresh"),
                            completed_at: now,
                        };
                        row.is_refreshing = false;

                        // Update cache from refresh results
                        row.last_ssh_check = Some(SshCheckResult {
                            connected: ssh_connected,
                            error: ssh_error.clone(),
                            checked_at: now,
                        });

                        row.last_host_check = Some(HostCheckResult {
                            installed: host_installed,
                            missing_packages: host_missing_packages.clone().unwrap_or_default(),
                            checked_at: now,
                        });

                        row.last_docker_check = Some(DockerCheckResult {
                            installed: docker_installed,
                            version: docker_version.clone(),
                            checked_at: now,
                        });

                        row.last_dure_check = Some(DureCheckResult {
                            installed: dure_installed,
                            running: dure_running.unwrap_or(false),
                            services: dure_services.clone().unwrap_or_default(),
                            containers: dure_containers.clone(),
                            checked_at: now,
                        });

                        // Populate raw drawer tab contents
                        row.drawer_state.host_status_raw = host_status_raw;
                        row.drawer_state.docker_ps_raw = docker_ps_raw;
                        row.drawer_state.dure_containers = dure_containers;

                        Some((
                            row.last_ssh_check.clone(),
                            row.last_host_check.clone(),
                            row.last_docker_check.clone(),
                            row.last_dure_check.clone(),
                        ))
                    } else {
                        None
                    }
                };

                #[cfg(not(target_arch = "wasm32"))]
                if let Some((ssh, host_check, docker, dure)) = cache_data {
                    self.save_ssh_cache(profile, &host, ssh, host_check, docker, dure);
                }

                #[cfg(target_arch = "wasm32")]
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.ssh_connected = ssh_connected;
                    row.host_installed = host_installed;
                    row.docker_installed = docker_installed;
                    row.dure_installed = dure_installed;
                    row.operation_state = OperationState::Completed {
                        operation: tr!("ssh-operation-refresh"),
                        completed_at: chrono::Utc::now().timestamp(),
                    };
                    row.drawer_state.host_status_raw = host_status_raw;
                    row.drawer_state.docker_ps_raw = docker_ps_raw;
                    row.drawer_state.dure_containers = dure_containers;
                }

                dure_info!("Refresh completed for host {}", host);
            }

            ViewModelEvent::Ssh(SshEvent::SshCheckCompleted {
                host,
                connected,
                error,
                focus_tab,
            }) => {
                #[cfg(not(target_arch = "wasm32"))]
                let cache_data = {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        row.ssh_connected = connected;
                        row.last_ssh_check = Some(SshCheckResult {
                            connected,
                            error: error.clone(),
                            checked_at: chrono::Utc::now().timestamp(),
                        });
                        if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                        {
                            row.operation_state = if error.is_none() {
                                OperationState::Completed {
                                    operation: tr!("ssh-operation-ssh-check"),
                                    completed_at: chrono::Utc::now().timestamp(),
                                }
                            } else {
                                OperationState::Failed {
                                    operation: tr!("ssh-operation-ssh-check"),
                                    error: error.unwrap(),
                                    failed_at: chrono::Utc::now().timestamp(),
                                }
                            };
                        }
                        if row.is_refreshing {
                            None
                        } else {
                            Some((
                                row.last_ssh_check.clone(),
                                row.last_host_check.clone(),
                                row.last_docker_check.clone(),
                                row.last_dure_check.clone(),
                            ))
                        }
                    } else {
                        None
                    }
                };

                #[cfg(not(target_arch = "wasm32"))]
                if let Some((ssh, host_check, docker, dure)) = cache_data {
                    self.save_ssh_cache(profile, &host, ssh, host_check, docker, dure);
                }

                #[cfg(target_arch = "wasm32")]
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.ssh_connected = connected;
                    row.last_ssh_check = Some(SshCheckResult {
                        connected,
                        error: error.clone(),
                        checked_at: chrono::Utc::now().timestamp(),
                    });
                    if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                    {
                        row.operation_state = if error.is_none() {
                            OperationState::Completed {
                                operation: tr!("ssh-operation-ssh-check"),
                                completed_at: chrono::Utc::now().timestamp(),
                            }
                        } else {
                            OperationState::Failed {
                                operation: tr!("ssh-operation-ssh-check"),
                                error: error.unwrap(),
                                failed_at: chrono::Utc::now().timestamp(),
                            }
                        };
                    }
                }
            }

            ViewModelEvent::Ssh(SshEvent::HostCheckCompleted {
                host,
                installed,
                missing_packages,
                focus_tab,
            }) => {
                #[cfg(not(target_arch = "wasm32"))]
                let cache_data = {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        // Trigger 5-second refresh for log updates
                        self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                        row.host_installed = installed;
                        row.last_host_check = Some(HostCheckResult {
                            installed,
                            missing_packages,
                            checked_at: chrono::Utc::now().timestamp(),
                        });
                        if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                        {
                            row.operation_state = OperationState::Completed {
                                operation: tr!("ssh-operation-host-check"),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                        if row.is_refreshing {
                            None
                        } else {
                            Some((
                                row.last_ssh_check.clone(),
                                row.last_host_check.clone(),
                                row.last_docker_check.clone(),
                                row.last_dure_check.clone(),
                            ))
                        }
                    } else {
                        None
                    }
                };

                #[cfg(not(target_arch = "wasm32"))]
                if let Some((ssh, host_check, docker, dure)) = cache_data {
                    self.save_ssh_cache(profile, &host, ssh, host_check, docker, dure);
                }

                #[cfg(target_arch = "wasm32")]
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.host_installed = installed;
                    row.last_host_check = Some(HostCheckResult {
                        installed,
                        missing_packages,
                        checked_at: chrono::Utc::now().timestamp(),
                    });
                    if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                    {
                        row.operation_state = OperationState::Completed {
                            operation: tr!("ssh-operation-base-check"),
                            completed_at: chrono::Utc::now().timestamp(),
                        };
                    }
                }
            }

            ViewModelEvent::Ssh(SshEvent::HostInstallCompleted {
                host,
                success,
                error,
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.host_installed = success;
                    row.operation_state = if success {
                        OperationState::Completed {
                            operation: tr!("ssh-operation-install-host"),
                            completed_at: chrono::Utc::now().timestamp(),
                        }
                    } else {
                        OperationState::Failed {
                            operation: tr!("ssh-operation-install-host"),
                            error: error.unwrap_or_else(|| tr!("ssh-error-unknown")),
                            failed_at: chrono::Utc::now().timestamp(),
                        }
                    };
                }
                if success {
                    dure_info!("Base packages installed successfully on {}", host);
                } else {
                    dure_error!("Base package installation failed on {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DockerCheckCompleted {
                host,
                installed,
                version,
                focus_tab,
            }) => {
                #[cfg(not(target_arch = "wasm32"))]
                let cache_data = {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        // Trigger 5-second refresh for log updates
                        self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                        row.docker_installed = installed;
                        row.last_docker_check = Some(DockerCheckResult {
                            installed,
                            version,
                            checked_at: chrono::Utc::now().timestamp(),
                        });
                        if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                        {
                            row.operation_state = OperationState::Completed {
                                operation: tr!("ssh-operation-docker-check"),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                        if row.is_refreshing {
                            None
                        } else {
                            Some((
                                row.last_ssh_check.clone(),
                                row.last_host_check.clone(),
                                row.last_docker_check.clone(),
                                row.last_dure_check.clone(),
                            ))
                        }
                    } else {
                        None
                    }
                };

                #[cfg(not(target_arch = "wasm32"))]
                if let Some((ssh, host_check, docker, dure)) = cache_data {
                    self.save_ssh_cache(profile, &host, ssh, host_check, docker, dure);
                }

                #[cfg(target_arch = "wasm32")]
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.docker_installed = installed;
                    row.last_docker_check = Some(DockerCheckResult {
                        installed,
                        version,
                        checked_at: chrono::Utc::now().timestamp(),
                    });
                    if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                    {
                        row.operation_state = OperationState::Completed {
                            operation: tr!("ssh-operation-docker-check"),
                            completed_at: chrono::Utc::now().timestamp(),
                        };
                    }
                }
            }

            ViewModelEvent::Ssh(SshEvent::DockerInstallCompleted {
                host,
                success,
                error,
                focus_tab,
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    // Auto-focus drawer tab if specified
                    if let Some(tab) = focus_tab {
                        row.drawer_state.active_tab = tab;
                    }

                    // Trigger 5-second refresh for log updates
                    self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                    row.docker_installed = success;
                    row.operation_state = if success {
                        OperationState::Completed {
                            operation: tr!("ssh-operation-install-docker"),
                            completed_at: chrono::Utc::now().timestamp(),
                        }
                    } else {
                        OperationState::Failed {
                            operation: tr!("ssh-operation-install-docker"),
                            error: error.unwrap_or_else(|| tr!("ssh-error-unknown")),
                            failed_at: chrono::Utc::now().timestamp(),
                        }
                    };
                }
                if success {
                    self.pending_refreshes.push(host.clone());
                    dure_info!("Docker installed successfully on {}", host);
                } else {
                    dure_error!("Docker installation failed on {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DockerRemoveCompleted {
                host,
                success,
                error,
                focus_tab,
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    // Auto-focus drawer tab if specified
                    if let Some(tab) = focus_tab {
                        row.drawer_state.active_tab = tab;
                    }

                    row.docker_installed = !success;
                    row.operation_state = if success {
                        OperationState::Completed {
                            operation: tr!("ssh-operation-remove-docker"),
                            completed_at: chrono::Utc::now().timestamp(),
                        }
                    } else {
                        OperationState::Failed {
                            operation: tr!("ssh-operation-remove-docker"),
                            error: error.unwrap_or_else(|| tr!("ssh-error-unknown")),
                            failed_at: chrono::Utc::now().timestamp(),
                        }
                    };
                }
                if success {
                    dure_info!("Docker removed successfully from {}", host);
                } else {
                    dure_error!("Docker removal failed on {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DureCheckCompleted {
                host,
                installed,
                running,
                services,
                containers,
                focus_tab,
            }) => {
                #[cfg(not(target_arch = "wasm32"))]
                let cache_data = {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        // Trigger 5-second refresh for log updates
                        self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                        row.dure_installed = installed;
                        row.last_dure_check = Some(DureCheckResult {
                            installed,
                            running,
                            services,
                            containers: containers.clone(),
                            checked_at: chrono::Utc::now().timestamp(),
                        });
                        if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                        {
                            row.operation_state = OperationState::Completed {
                                operation: tr!("ssh-operation-dure-check"),
                                completed_at: chrono::Utc::now().timestamp(),
                            };
                        }
                        row.drawer_state.dure_containers = containers.clone();
                        if row.is_refreshing {
                            None
                        } else {
                            Some((
                                row.last_ssh_check.clone(),
                                row.last_host_check.clone(),
                                row.last_docker_check.clone(),
                                row.last_dure_check.clone(),
                            ))
                        }
                    } else {
                        None
                    }
                };

                #[cfg(not(target_arch = "wasm32"))]
                if let Some((ssh, host_check, docker, dure)) = cache_data {
                    self.save_ssh_cache(profile, &host, ssh, host_check, docker, dure);
                }

                #[cfg(target_arch = "wasm32")]
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.dure_installed = installed;
                    row.last_dure_check = Some(DureCheckResult {
                        installed,
                        running,
                        services: services.clone(),
                        containers: containers.clone(),
                        checked_at: chrono::Utc::now().timestamp(),
                    });
                    if !matches!(&row.operation_state, OperationState::InProgress { operation, .. } if *operation == tr!("ssh-operation-refresh"))
                    {
                        row.operation_state = OperationState::Completed {
                            operation: tr!("ssh-operation-dure-check"),
                            completed_at: chrono::Utc::now().timestamp(),
                        };
                    }
                    row.drawer_state.dure_containers = containers;
                }
            }

            ViewModelEvent::Ssh(SshEvent::DureInstallCompleted {
                host,
                success,
                error,
                progress: _,
                focus_tab,
                site_address,
                admin_email,
                admin_password,
            }) => {
                // Clone error early for dialog update
                let error_msg = error.unwrap_or_else(|| tr!("ssh-error-unknown"));

                let row_platform_id =
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        // Auto-focus drawer tab if specified
                        if let Some(tab) = focus_tab {
                            row.drawer_state.active_tab = tab;
                        }

                        // Trigger 5-second refresh for log updates
                        self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                        row.dure_installed = success;
                        row.operation_state = if success {
                            OperationState::Completed {
                                operation: tr!("ssh-operation-install-dure"),
                                completed_at: chrono::Utc::now().timestamp(),
                            }
                        } else {
                            OperationState::Failed {
                                operation: tr!("ssh-operation-install-dure"),
                                error: error_msg.clone(),
                                failed_at: chrono::Utc::now().timestamp(),
                            }
                        };
                        row.platform_id.clone()
                    } else {
                        None
                    };

                // Update install wizard dialog if open for this host
                if let Some(dialog) = &mut self.install_dure_dialog {
                    if dialog.state.host == host {
                        use crate::ui_dlg::ssh::install_dure_stt::InstallStep;
                        if success {
                            dialog.state.step = InstallStep::Complete;
                            dure_info!("[UI::SSH] Updated dialog to Complete state");
                        } else {
                            dialog.state.step = InstallStep::Error(error_msg.clone());
                            dure_info!("[UI::SSH] Updated dialog to Error state");
                        }
                    }
                }

                if success {
                    self.pending_refreshes.push(host.clone());
                    self.pending_mycart_add = Some((
                        host.clone(),
                        row_platform_id,
                        site_address,
                        admin_email,
                        admin_password,
                    ));
                    dure_info!("Dure installed successfully on {}", host);
                } else {
                    dure_error!("Dure installation failed on {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DureRemoveCompleted {
                host,
                success,
                error,
                focus_tab,
            }) => {
                dure_info!("[UI::SSH]  Handling DureRemoveCompleted for host={}", host);
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    dure_info!("[UI::SSH]  Found row for host {} - updating state", host);
                    // Auto-focus drawer tab if specified
                    if let Some(tab) = focus_tab {
                        row.drawer_state.active_tab = tab;
                    }

                    // Trigger 5-second refresh for log updates
                    self.refresh_until = Some(Instant::now() + Duration::from_secs(5));

                    row.dure_installed = !success;
                    row.operation_state = if success {
                        OperationState::Completed {
                            operation: tr!("ssh-operation-remove-dure"),
                            completed_at: chrono::Utc::now().timestamp(),
                        }
                    } else {
                        OperationState::Failed {
                            operation: tr!("ssh-operation-remove-dure"),
                            error: error.unwrap_or_else(|| tr!("ssh-error-unknown")),
                            failed_at: chrono::Utc::now().timestamp(),
                        }
                    };
                } else {
                    dure_error!("[UI::SSH]  Row not found for host {}", host);
                }
                if success {
                    dure_info!("[UI::SSH]  Dure removed successfully from {}", host);
                } else {
                    dure_error!("[UI::SSH]  Dure removal failed on {}", host);
                }
            }

            ViewModelEvent::Logs(crate::viewmodel::logs::LogEvent::LogsRetrieved {
                filter_id,
                lines,
            }) => {
                // Update drawer logs for matching SSH host
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == filter_id) {
                    row.drawer_state.set_logs(lines.clone());
                } else {
                    dure_error!(" No matching row found for filter_id '{}'", filter_id);
                }
            }

            ViewModelEvent::Ssh(SshEvent::HostStatusRetrieved { host, raw_output }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.drawer_state.host_status_raw = Some(raw_output);
                    dure_info!("Host status updated for {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DockerStatusRawRetrieved { host, raw_output }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.drawer_state.docker_ps_raw = Some(raw_output);
                    dure_info!("Docker status updated for {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::DureContainerLogsRetrieved {
                host,
                container_logs,
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.drawer_state.dure_container_logs = container_logs;
                    dure_info!(
                        "Dure container logs updated for {} ({} containers)",
                        host,
                        row.drawer_state.dure_container_logs.len()
                    );
                }
            }

            ViewModelEvent::Ssh(SshEvent::DureContainerLogsChunk {
                host,
                container,
                logs,
            }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    let held = row
                        .drawer_state
                        .dure_container_logs
                        .entry(container.clone())
                        .or_default();
                    let before = held.len();
                    log::info!(
                        "[logpage] dure/{container} for {host}: held {before}, fetched {}",
                        logs.len()
                    );
                    *held = crate::calc::log_merge::merge_tail(held, &logs);
                    self.finished_log_fetches.push((
                        crate::ui_components::drawer::log_view_key("dure", &container, &host),
                        held.len().saturating_sub(before),
                    ));
                }
            }

            ViewModelEvent::Ssh(SshEvent::TunnelEnabled {
                host,
                local_port,
                remote_host,
                remote_port,
            }) => {
                dure_info!("[EVENT] TunnelEnabled for host: {}", host);
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    self.refresh_until = Some(Instant::now() + Duration::from_secs(5));
                    row.tunnel_enabled = true;
                    row.tunnel_local_port = Some(local_port);
                    row.tunnel_remote_host = Some(remote_host.clone());
                    row.tunnel_remote_port = Some(remote_port);
                    row.tunnel_status = crate::viewmodel::ssh::TunnelStatus::Active;
                    dure_info!(
                        "[EVENT] Row updated: tunnel_enabled={}, status={:?}",
                        row.tunnel_enabled,
                        row.tunnel_status
                    );
                } else {
                    dure_warn!("[EVENT] Row not found for host: {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::TunnelDisabled { host }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    self.refresh_until = Some(Instant::now() + Duration::from_secs(5));
                    row.tunnel_enabled = false;
                    row.tunnel_status = crate::viewmodel::ssh::TunnelStatus::Inactive;
                    dure_info!("Tunnel disabled for {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::TunnelStatusChanged { host, status }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.tunnel_status = status;
                    dure_info!("Tunnel status changed for {}", host);
                }
            }

            ViewModelEvent::Ssh(SshEvent::TunnelError { host, error }) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                    row.tunnel_status = crate::viewmodel::ssh::TunnelStatus::Error(error.clone());
                    dure_error!("Tunnel error for {}: {}", host, error);
                }
            }

            _ => {}
        }
    }

    /// Render the SSH tab
    pub fn ui(
        &mut self,
        profile: &Option<crate::calc::profile::ProfileContext>,
        ui: &mut egui::Ui,
        mut vm: Option<&mut crate::viewmodel::ViewModel>,
        current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        // Poll for ViewModel events
        if let Some(ref mut viewmodel) = vm {
            let events = viewmodel.poll_events(ui.ctx());
            if !events.is_empty() {
                dure_info!("[UI::SSH]  Polled {} events from ViewModel", events.len());
            }
            for event in events {
                self.handle_event(event, profile);
            }
        }

        if profile.is_none() {
            ui.label(tr!("no-profile-selected"));
            return;
        }

        // Load rows on first render
        if !self.loaded {
            self.load_rows(profile);
        }

        // Error dialog
        self.error_dialog.show(ui.ctx());
        if self.error_dialog.open {
            return;
        }

        // SSH host table (header is inside render_table)
        self.render_table(ui, profile, vm.as_deref_mut(), current_profile_kdbx);

        // Drain auto-refresh requests from install completions
        if !self.pending_refreshes.is_empty() {
            if let Some(ref vm) = vm {
                let hosts: Vec<String> = std::mem::take(&mut self.pending_refreshes);
                for h in hosts {
                    let _ = vm.refresh_ssh_host(h, (*current_profile_kdbx).clone());
                }
            }
        }

        // Add host dialog
        use crate::ui_dlg::ssh::AddHostAction;
        if let AddHostAction::Add {
            host,
            port,
            use_password,
            password_keyring_domain,
            use_private_key,
            keyring_domain,
            su_keyring_domain,
        } = self
            .add_dialog
            .show(ui.ctx(), current_profile_kdbx.as_deref())
        {
            self.handle_add_host(
                profile,
                host,
                port,
                use_password,
                password_keyring_domain,
                use_private_key,
                keyring_domain,
                su_keyring_domain,
            );
        }

        // Edit host dialog
        use crate::ui_dlg::ssh::EditHostAction;
        if let EditHostAction::Save {
            original_host,
            host,
            port,
            use_password,
            password_keyring_domain,
            use_private_key,
            keyring_domain,
            su_keyring_domain,
        } = self
            .edit_dialog
            .show(ui.ctx(), current_profile_kdbx.as_deref())
        {
            self.handle_edit_host(
                profile,
                original_host,
                host,
                port,
                use_password,
                password_keyring_domain,
                use_private_key,
                keyring_domain,
                su_keyring_domain,
            );
        }

        // Install Dure dialog
        self.render_install_dure_dialog(ui, profile);

        // Install Dure wizard dialog
        if let Some(dialog) = &mut self.install_dure_dialog {
            dialog.show(ui.ctx(), vm);

            // Mirror dialog step → row operation_state so the overlay tracks the wizard
            // (the dialog consumes DureInstallCompleted via poll_events, so the main
            //  event handler in this tab never sees it — we must mirror from dialog state)
            use crate::ui_dlg::ssh::install_dure_stt::InstallStep;
            let dialog_host = dialog.state.host.clone();
            match dialog.state.step.clone() {
                InstallStep::Installing => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == dialog_host) {
                        if !matches!(row.operation_state, OperationState::InProgress { .. }) {
                            row.operation_state =
                                OperationState::start(tr!("ssh-operation-install-dure"));
                        }
                    }
                }
                InstallStep::Complete => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == dialog_host) {
                        if matches!(row.operation_state, OperationState::InProgress { .. }) {
                            row.dure_installed = true;
                            let prev =
                                std::mem::replace(&mut row.operation_state, OperationState::Idle);
                            row.operation_state = prev.complete();
                        }
                    }
                }
                InstallStep::Error(err) => {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == dialog_host) {
                        if matches!(row.operation_state, OperationState::InProgress { .. }) {
                            let prev =
                                std::mem::replace(&mut row.operation_state, OperationState::Idle);
                            row.operation_state = prev.fail(err);
                        }
                    }
                }
                _ => {}
            }

            if dialog.should_close() {
                self.install_dure_dialog = None;
            }
        }

        // Remove Dure dialog
        use crate::ui_dlg::ssh::RemoveDureAction;
        if let RemoveDureAction::Remove { host, delete_data } =
            self.remove_dure_dialog.show(ui.ctx())
        {
            self.handle_remove_dure(profile, host, delete_data, ui);
        }
    }

    /// Render SSH hosts table with drawer
    fn render_table(
        &mut self,
        ui: &mut egui::Ui,
        profile: &Option<crate::calc::profile::ProfileContext>,
        vm: Option<&mut crate::viewmodel::ViewModel>,
        current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        use egui_material3::{data_table, MaterialButton};

        // Calculate responsive column widths to fill available space
        let (col1_width, col2_width) =
            crate::ui_components::table_layout::column_widths(ui.available_width(), 250.0, 0.3);

        // Build table with drawer support
        let table_id = egui::Id::new("ssh_hosts_table");

        let mut table = data_table()
            .id(table_id)
            .allow_selection(false)
            .allow_drawer(true)
            .min_row_height(120.0)
            .drawer_row_height(500.0)
            .column(&tr!("ssh-drawer-tab-host"), col1_width, false)
            .column(&tr!("ssh-drawer-tab-operations"), col2_width, false);

        for row in self.rows.iter() {
            let row_for_cells = row.clone();
            let row_for_drawer = row.clone();
            let _row_for_actions = row.clone();

            let row_for_ops = row.clone();
            let kdbx_for_drawer = current_profile_kdbx.clone();
            let _action_trigger: Option<SshAction> = None;

            table = table.row(move |r| {
                r.cell_widget(move |ui| {
                    crate::ui_components::operations_scroll::column_scroll(
                        ui,
                        "ssh_col1",
                        &row_for_cells.host,
                        |ui| render_host_column(ui, &row_for_cells),
                    );
                })
                .cell_widget(move |ui| {
                    let mut local_action = None;
                    crate::ui_components::operations_scroll::operations_scroll(
                        ui,
                        "ssh_ops",
                        &row_for_ops.host,
                        |ui| render_operations_column(ui, &row_for_ops, &mut local_action),
                    );
                    if let Some(action) = local_action {
                        ui.data_mut(|d| {
                            d.insert_temp(egui::Id::new("ssh_pending_action"), action);
                        });
                    }
                })
                .drawer(move |ui| {
                    use crate::ui_tabs::ssh_drawer;
                    let mut tab_switch = None;
                    ssh_drawer::render_drawer(
                        ui,
                        &row_for_drawer,
                        &row_for_drawer.drawer_state,
                        &mut tab_switch,
                        &kdbx_for_drawer,
                    );

                    if let Some(new_tab) = tab_switch {
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new("ssh_drawer_tab_switch").with(&row_for_drawer.host),
                                (row_for_drawer.host.clone(), new_tab),
                            );
                        });
                    }
                })
            });
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(tr!("ssh-main-heading"));
            ui.add_space(4.0);
            ui.label(tr!("ssh-main-desc"));
            ui.add_space(8.0);

            if ui
                .add(MaterialButton::filled(tr!("ssh-button-add")))
                .clicked()
            {
                self.add_dialog.open();
            }
            ui.add_space(8.0);

            table.show(ui);
        });

        for (key, received) in self.finished_log_fetches.drain(..) {
            crate::ui_components::drawer::finish_log_fetch(ui, &key, received);
        }

        // Periodic log refresh: consume trigger set by LogsRenderer every ~1 second
        let log_refresh_hosts: Vec<String> = self
            .rows
            .iter()
            .filter(|r| matches!(r.drawer_state.active_tab, DrawerTab::Logs))
            .filter_map(|r| {
                let host_key = r
                    .drawer_state
                    .ssh_host
                    .clone()
                    .unwrap_or_else(|| r.host.clone());
                let trigger_id = egui::Id::new("ssh_drawer_action_refresh_logs").with(&host_key);
                if ui.data(|d| d.get_temp::<()>(trigger_id)).is_some() {
                    ui.data_mut(|d| d.remove::<()>(trigger_id));
                    Some(r.host.clone())
                } else {
                    None
                }
            })
            .collect();
        for host in log_refresh_hosts {
            if let Some(ref vm) = vm {
                let _ = vm.get_ssh_logs(host);
            }
        }

        // Drawer action: load older lines of a Dure container log
        if let Some((host, container, limit)) = ui.data(|d| {
            d.get_temp::<(String, String, usize)>(egui::Id::new(
                crate::ui_tabs::ssh_drawer::OLDER_CONTAINER_LOGS_REQUEST_ID,
            ))
        }) {
            ui.data_mut(|d| {
                d.remove::<(String, String, usize)>(egui::Id::new(
                    crate::ui_tabs::ssh_drawer::OLDER_CONTAINER_LOGS_REQUEST_ID,
                ))
            });
            if let Some(ref vm) = vm {
                let _ =
                    vm.load_container_logs(host, container, limit, (*current_profile_kdbx).clone());
            }
        }

        // Handle pending actions
        if let Some(action) =
            ui.data(|d| d.get_temp::<SshAction>(egui::Id::new("ssh_pending_action")))
        {
            ui.data_mut(|d| d.remove::<SshAction>(egui::Id::new("ssh_pending_action")));

            match action {
                SshAction::Refresh(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state = OperationState::start(tr!("ssh-operation-refresh"));
                        row.is_refreshing = true;
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.refresh_ssh_host(host.clone(), (*current_profile_kdbx).clone());
                    }
                }
                SshAction::SshCheck(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state = OperationState::start(tr!("ssh-operation-ssh-check"));
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.ssh_check(host.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = host, "SSH check triggered for {}", host);
                    }
                }
                SshAction::Edit(host) => {
                    self.start_edit_host(&host, profile, current_profile_kdbx);
                }
                SshAction::Delete(host) => {
                    self.delete_host(&host, profile);
                }
                SshAction::CheckHost(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state =
                            OperationState::start(tr!("ssh-operation-host-check"));
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.check_host(host.clone(), (*current_profile_kdbx).clone());
                    }
                }
                SshAction::InstallHost(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state =
                            OperationState::start(tr!("ssh-operation-install-host"));
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.install_host(host.clone(), (*current_profile_kdbx).clone());
                        dure_info!(
                            project_id = host,
                            "Host installation triggered for {}",
                            host
                        );
                    }
                }
                SshAction::CheckDocker(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state =
                            OperationState::start(tr!("ssh-operation-docker-check"));
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.check_docker(host.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = host, "Docker check triggered for {}", host);
                    }
                }
                SshAction::InstallDocker(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state =
                            OperationState::start(tr!("ssh-operation-install-docker"));
                    }
                    if let Some(ref vm) = vm {
                        let _ =
                            vm.install_docker_daemon(host.clone(), (*current_profile_kdbx).clone());
                        dure_info!(
                            project_id = host,
                            "Docker installation triggered for {}",
                            host
                        );
                    }
                }
                SshAction::RemoveDocker(host) => {
                    dure_info!(
                        "Remove Docker button clicked for '{}' - showing confirmation",
                        host
                    );
                    self.remove_docker_confirm_dialog.open(host);
                }
                SshAction::CheckDure(host) => {
                    // Set operation state to InProgress before starting
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.operation_state =
                            OperationState::start(tr!("ssh-operation-dure-check"));
                    }
                    if let Some(ref vm) = vm {
                        let _ = vm.check_dure(host.clone(), (*current_profile_kdbx).clone());
                        dure_info!(project_id = host, "Dure check triggered for {}", host);
                    }
                }
                SshAction::InstallDure(host) => {
                    // Look up platform domain for this host
                    dure_debug!("[SSH] Looking up platform domain for host: {}", host);

                    let row = self.rows.iter().find(|r| r.host == host);
                    if let Some(row) = row {
                        dure_debug!("[SSH] Found row, platform_id: {:?}", row.platform_id);
                    } else {
                        dure_warn!("[SSH] No row found for host: {}", host);
                    }

                    let platform_domain = self.rows.iter()
                        .find(|r| r.host == host)
                        .and_then(|row| {
                            let platform_id = row.platform_id.clone();
                            if platform_id.is_none() {
                                dure_warn!("[SSH] Host {} has no platform_id", host);
                            }
                            platform_id
                        })
                        .and_then(|platform_id| {
                            dure_debug!("[SSH] Looking for domain with platform_id: {}", platform_id);
                            // Load config and find domain by project ID
                            profile.as_ref().and_then(|p| {
                                let config = AppConfig::load_or_default(&p.config_file);
                                dure_debug!("[SSH] Config has {} platforms, {} dns_domains",
                                    config.platforms.len(), config.dns_domains.len());

                                // Try 1: Check platforms[].bound_domain
                                let found_platform = config.platforms.iter()
                                    .find(|plat| {
                                        // Check GCP project ID
                                        if let Some(ref gcp_id) = plat.gcp_selected_project_id {
                                            gcp_id == &platform_id
                                        } else {
                                            false
                                        }
                                    });

                                if let Some(plat) = found_platform {
                                    if let Some(ref domain) = plat.bound_domain {
                                        dure_info!("[SSH] Found domain from platform.bound_domain: {}", domain);
                                        return Some(domain.clone());
                                    }
                                }

                                // Try 2: Check dns_domains[] where platform_id matches
                                let found_dns_domain = config.dns_domains.iter()
                                    .find(|dns| {
                                        dns.platform_id.as_ref() == Some(&platform_id)
                                    });

                                if let Some(dns) = found_dns_domain {
                                    dure_info!("[SSH] Found domain from dns_domains: {}", dns.domain);
                                    return Some(dns.domain.clone());
                                }

                                dure_warn!("[SSH] No domain found for platform_id: {} (checked platforms.bound_domain and dns_domains)", platform_id);
                                None
                            })
                        });

                    // Load first seller info entry for pre-fill
                    let seller_info = profile.as_ref().and_then(|p| {
                        let config = AppConfig::load_or_default(&p.config_file);
                        config.seller_infos.into_iter().next()
                    });

                    // Open new wizard dialog
                    let mut dlg = crate::ui_dlg::ssh::install_dure::InstallDure::new(host.clone())
                        .with_domain(platform_domain.clone())
                        .with_keyring((*current_profile_kdbx).clone())
                        .with_seller_info(seller_info);

                    // Get GCP project ID and access token from platform config
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(ref p) = profile {
                        let config = AppConfig::load_or_default(&p.config_file);
                        // Find host config to get platform_id
                        if let Some(host_config) = config.ssh_hosts.iter().find(|h| h.host == host)
                        {
                            if let Some(ref platform_id) = host_config.platform_id {
                                // Find platform config
                                if let Some(platform) = config.platforms.iter().find(|plat| {
                                    plat.gcp_selected_project_id.as_ref() == Some(platform_id)
                                }) {
                                    dlg.state.gcp_project_id =
                                        platform.gcp_selected_project_id.clone();
                                    dlg.state.gcp_access_token =
                                        platform.gcp_oauth_access_token.clone();
                                }
                            }
                        }
                    }

                    self.install_dure_dialog = Some(dlg);

                    if let Some(domain) = platform_domain {
                        dure_info!(
                            "[SSH] Opening install Dure wizard for {} (domain: {})",
                            host,
                            domain
                        );
                    } else {
                        dure_info!(
                            "[SSH] Opening install Dure wizard for {} (no platform domain)",
                            host
                        );
                    }
                }
                SshAction::RemoveDure(host) => {
                    // Open remove dialog
                    self.remove_dure_dialog.open(host.clone());
                    dure_info!("Opening remove Dure dialog for {}", host);
                }
                SshAction::ToggleTunnel(host) => {
                    if let Some(row) = self.rows.iter().find(|r| r.host == host) {
                        if row.tunnel_enabled {
                            // Disable tunnel
                            if let Some(ref vm) = vm {
                                let _ = vm.disable_tunnel(host.clone());
                                dure_info!("Disabling tunnel for {}", host);
                            }
                        } else {
                            // Enable tunnel - ponytail: random dynamic port + SSH, add config dialog later
                            use rand::Rng;
                            let local_port = rand::thread_rng().gen_range(49152..=65535);
                            let remote_host = "127.0.0.1".to_string();
                            let remote_port = 22; // SSH port
                            if let Some(ref vm) = vm {
                                let _ = vm.enable_tunnel(
                                    host.clone(),
                                    local_port,
                                    remote_host,
                                    remote_port,
                                    (*current_profile_kdbx).clone(),
                                );
                                dure_info!(
                                    "Enabling tunnel for {}: localhost:{} -> {}:{}",
                                    host,
                                    local_port,
                                    "127.0.0.1",
                                    remote_port
                                );
                            }
                        }
                    }
                }
            }
        }

        // Handle pending install Dure action
        if let Some((host, env_config)) = ui.data(|d| {
            d.get_temp::<(String, std::collections::HashMap<String, String>)>(egui::Id::new(
                "ssh_install_dure_pending",
            ))
        }) {
            ui.data_mut(|d| {
                d.remove::<(String, std::collections::HashMap<String, String>)>(egui::Id::new(
                    "ssh_install_dure_pending",
                ))
            });

            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.operation_state = OperationState::start("Install Dure");
            }
            if let Some(ref vm) = vm {
                // Legacy code path - use defaults for version and image_tag
                // TODO: Remove this once old dialog is fully replaced by wizard
                // Convert HashMap to Vec<EnvField> (no comments in legacy path)
                let env_fields: Vec<crate::calc::env_parser::EnvField> = env_config
                    .into_iter()
                    .map(|(k, v)| crate::calc::env_parser::EnvField::new(k, v))
                    .collect();

                let _ = vm.install_dure(
                    host,
                    "main".to_string(), // Default version
                    env_fields,
                    "latest".to_string(), // Default image tag
                    (*current_profile_kdbx).clone(),
                );
            }
        }

        // Handle pending remove Dure action
        if let Some((host, delete_data)) =
            ui.data(|d| d.get_temp::<(String, bool)>(egui::Id::new("ssh_remove_dure_pending")))
        {
            ui.data_mut(|d| d.remove::<(String, bool)>(egui::Id::new("ssh_remove_dure_pending")));

            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.operation_state = OperationState::start("Remove Dure");
            }
            if let Some(ref vm) = vm {
                let _ = vm.remove_dure(host, delete_data, (*current_profile_kdbx).clone());
            }
        }

        // Remove Docker confirmation dialog
        if let crate::ui_dlg::ssh::RemoveDockerConfirmAction::Remove { host } =
            self.remove_docker_confirm_dialog.show(ui.ctx())
        {
            dure_info!("Remove Docker confirmed for host '{}'", host);

            // Set operation state to InProgress
            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.operation_state = OperationState::start(tr!("ssh-operation-remove-docker"));
            }

            // Execute docker removal
            if let Some(ref vm) = vm {
                let _ = vm.remove_docker(host.clone(), (*current_profile_kdbx).clone());
                dure_info!(project_id = host, "Docker removal triggered for {}", host);
            }
        }

        // Handle drawer tab switch
        if let Some((host, new_tab)) = ui.data(|d| {
            self.rows.iter().find_map(|r| {
                d.get_temp::<(String, DrawerTab)>(
                    egui::Id::new("ssh_drawer_tab_switch").with(&r.host),
                )
            })
        }) {
            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.drawer_state.switch_tab(new_tab);

                // Load data when switching to Logs or Operations tabs
                match new_tab {
                    DrawerTab::Logs => {
                        // Request logs from log system
                        if let Some(ref vm) = vm {
                            if let Err(e) = vm.get_ssh_logs(host.clone()) {
                                dure_error!(" Failed to send GetLogs request: {}", e);
                            }
                        } else {
                            dure_error!(" No ViewModel available");
                        }
                    }
                    DrawerTab::Operations => {
                        // Load operations from database
                        self.load_operations_for_host(&host);
                        if let Some(updated_row) = self.rows.iter_mut().find(|r| r.host == host) {
                            updated_row.drawer_state.set_loading(false);
                        }
                    }
                    _ => {}
                }

                ui.data_mut(|d| {
                    d.remove::<(String, DrawerTab)>(
                        egui::Id::new("ssh_drawer_tab_switch").with(&host),
                    );
                });
            }
        }

        // Handle dure subtab selection
        if let Some((host, new_subtab)) = ui.data(|d| {
            self.rows.iter().find_map(|r| {
                d.get_temp::<(String, usize)>(egui::Id::new("dure_subtab_selection").with(&r.host))
            })
        }) {
            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.drawer_state.dure_active_subtab = new_subtab;
                row.drawer_state.dure_subtab_should_focus = true;
            }
            ui.data_mut(|d| {
                d.remove::<(String, usize)>(egui::Id::new("dure_subtab_selection").with(&host));
            });
        }

        // Clear dure subtab focus flag after applied
        if let Some(host) = ui.data(|d| {
            self.rows.iter().find_map(|r| {
                d.get_temp::<String>(egui::Id::new("dure_subtab_focus_applied").with(&r.host))
            })
        }) {
            if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                row.drawer_state.dure_subtab_should_focus = false;
            }
            ui.data_mut(|d| {
                d.remove::<String>(egui::Id::new("dure_subtab_focus_applied").with(&host));
            });
        }
    }

    /// Render add host dialog

    /// Handle add host action from extracted dialog
    fn handle_add_host(
        &mut self,
        profile: &Option<crate::calc::profile::ProfileContext>,
        host: String,
        port_str: String,
        use_password: bool,
        password_keyring_domain: Option<String>,
        use_private_key: bool,
        keyring_domain: Option<String>,
        su_keyring_domain: Option<String>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let port = match port_str.parse::<u16>() {
                Ok(p) => p,
                Err(e) => {
                    self.error_dialog.open(
                        tr!("ssh-error-invalid-port", {port: port_str, error: e.to_string()}),
                    );
                    return;
                }
            };

            match load_config(profile) {
                Ok((mut app_config, config_path)) => {
                    if app_config.ssh_hosts.iter().any(|h| h.host == host) {
                        self.error_dialog
                            .open(tr!("ssh-error-host-exists", {host: host.clone()}));
                        return;
                    }

                    let host_config = SshHostConfig {
                        host: host.clone(),
                        password: None,
                        password_keyring_domain: if use_password {
                            password_keyring_domain
                        } else {
                            None
                        },
                        private_key_path: None,
                        keyring_domain: if use_private_key {
                            keyring_domain
                        } else {
                            None
                        },
                        su_keyring_domain,
                        port,
                        ..Default::default()
                    };

                    app_config.ssh_hosts.push(host_config);

                    if let Err(e) = app_config.save(&config_path) {
                        self.error_dialog
                            .open(tr!("ssh-error-save-config", {error: e.to_string()}));
                        return;
                    }

                    dure_info!("SSH host '{}' added successfully", host);
                    crate::viewmodel::logs::append_log(
                        Some(host.clone()),
                        crate::viewmodel::logs::LogLevel::Info,
                        format!("▶ Host {} added", host),
                    );
                    self.loaded = false;
                }
                Err(e) => {
                    self.error_dialog
                        .open(tr!("ssh-error-load-config", {error: e.to_string()}));
                }
            }
        }
    }

    /// Reset add dialog fields
    /// Start editing an SSH host
    fn start_edit_host(
        &mut self,
        host: &str,
        profile: &Option<crate::calc::profile::ProfileContext>,
        kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match load_config(profile) {
                Ok((app_config, _)) => {
                    if let Some(host_config) = app_config.ssh_hosts.iter().find(|h| h.host == host)
                    {
                        let su_domain = format!("su.{}", host);
                        let su_password = kdbx.as_deref().and_then(|handle| {
                            crate::calc::keyring::list_keys_from_handle(handle)
                                .ok()
                                .and_then(|keys| keys.into_iter().find(|k| k.domain == su_domain))
                                .map(|k| k.password)
                        });
                        let password = host_config
                            .password_keyring_domain
                            .as_deref()
                            .and_then(|pw_domain| {
                                kdbx.as_deref().and_then(|handle| {
                                    crate::calc::keyring::list_keys_from_handle(handle)
                                        .ok()
                                        .and_then(|keys| {
                                            keys.into_iter().find(|k| k.domain == pw_domain)
                                        })
                                        .map(|k| k.password)
                                })
                            })
                            .or_else(|| host_config.password.clone());
                        self.edit_dialog.open(
                            host.to_string(),
                            host_config.host.clone(),
                            host_config.port,
                            password,
                            host_config.keyring_domain.clone(),
                            su_password,
                        );
                        dure_info!("Started editing host {}", host);
                    }
                }
                Err(e) => {
                    self.error_dialog
                        .open(tr!("ssh-error-load-config", {error: e.to_string()}));
                }
            }
        }
    }

    /// Handle edit host action from extracted dialog
    fn handle_edit_host(
        &mut self,
        profile: &Option<crate::calc::profile::ProfileContext>,
        original_host: String,
        host: String,
        port_str: String,
        use_password: bool,
        password_keyring_domain: Option<String>,
        use_private_key: bool,
        keyring_domain: Option<String>,
        su_keyring_domain: Option<String>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let port = match port_str.parse::<u16>() {
                Ok(p) => p,
                Err(e) => {
                    self.error_dialog.open(
                        tr!("ssh-error-invalid-port", {port: port_str, error: e.to_string()}),
                    );
                    return;
                }
            };

            match load_config(profile) {
                Ok((mut app_config, config_path)) => {
                    if let Some(host_config) = app_config
                        .ssh_hosts
                        .iter_mut()
                        .find(|h| h.host == original_host)
                    {
                        host_config.host = host.clone();
                        host_config.port = port;
                        host_config.password = None;
                        host_config.password_keyring_domain = if use_password {
                            password_keyring_domain
                        } else {
                            None
                        };
                        host_config.private_key_path = None;
                        host_config.keyring_domain = if use_private_key {
                            keyring_domain
                        } else {
                            None
                        };
                        host_config.su_keyring_domain = su_keyring_domain;

                        if let Err(e) = app_config.save(&config_path) {
                            self.error_dialog
                                .open(tr!("ssh-error-save-config", {error: e.to_string()}));
                            return;
                        }

                        self.loaded = false;
                        dure_info!("Saved changes to SSH host {}", host);
                    }
                }
                Err(e) => {
                    self.error_dialog
                        .open(tr!("ssh-error-load-config", {error: e.to_string()}));
                }
            }
        }
    }

    /// Handle remove dure action from extracted dialog
    fn handle_remove_dure(
        &mut self,
        _profile: &Option<crate::calc::profile::ProfileContext>,
        host: String,
        delete_data: bool,
        ui: &mut egui::Ui,
    ) {
        // Store action in temp data for processing in render_table (where vm is available)
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("ssh_remove_dure_pending"),
                (host.clone(), delete_data),
            );
        });
        dure_info!(
            "Scheduled remove Dure for {} (delete_data: {})",
            host,
            delete_data
        );
    }

    /// Reset edit dialog fields
    /// Load operation logs for SSH host from database
    fn load_operations_for_host(&mut self, host: &str) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::calc::db;
            use crate::storage::models::opslog::list_by_project;

            // Use SSH host as project_id for filtering
            if let Ok(mut conn) = std::panic::catch_unwind(db::establish_connection) {
                if let Ok(ops) = list_by_project(&mut conn, host, 50) {
                    if let Some(row) = self.rows.iter_mut().find(|r| r.host == host) {
                        row.drawer_state.set_operations(ops);
                    }
                } else {
                    dure_error!("Failed to load operations for host {}", host);
                }
            }
        }
    }

    /// Delete SSH host
    fn delete_host(&mut self, host: &str, profile: &Option<crate::calc::profile::ProfileContext>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            match load_config(profile) {
                Ok((mut app_config, config_path)) => {
                    app_config.ssh_hosts.retain(|h| h.host != host);

                    if let Err(e) = app_config.save(&config_path) {
                        self.error_dialog
                            .open(tr!("ssh-error-save-config", {error: e.to_string()}));
                        return;
                    }

                    dure_info!("SSH host '{}' deleted successfully", host);

                    self.loaded = false;
                }
                Err(e) => {
                    self.error_dialog
                        .open(tr!("ssh-error-load-config", {error: e.to_string()}));
                }
            }
        }
    }

    /// Render Install Dure dialog
    fn render_install_dure_dialog(
        &mut self,
        ui: &mut egui::Ui,
        _profile: &Option<crate::calc::profile::ProfileContext>,
    ) {
        if !self.show_install_dure_dialog {
            return;
        }

        use std::cell::Cell;

        let mut domain = self.install_dure_domain.clone();
        let mut image_tag = self.install_dure_image_tag.clone();
        let install_requested = Cell::new(false);
        let cancel_requested = Cell::new(false);

        let window_width = ui.ctx().viewport_rect().width();
        let window_height = ui.ctx().viewport_rect().height();

        dialog(
            "install_dure_dialog",
            "Install Dure",
            &mut self.show_install_dure_dialog,
        )
        .min_width(350.0)
        .max_width(window_width - 40.0)
        .max_height(window_height - 40.0)
        .scrollable(true)
        .content(|ui, open| {
            ui.label(format!("Install Dure on host: {}", self.install_dure_host));
            ui.add_space(12.0);

            ui.label("Domain (required):");
            ui.text_edit_singleline(&mut domain);
            if domain.is_empty() {
                ui.colored_label(egui::Color32::from_rgb(211, 47, 47), " Domain is required");
            }
            ui.add_space(8.0);

            ui.label("Image Tag:");
            ui.horizontal(|ui| {
                ui.radio_value(&mut image_tag, "latest".to_string(), "latest (production)");
                ui.radio_value(&mut image_tag, "test".to_string(), "test (development)");
            });
            ui.add_space(12.0);

            ui.separator();
            ui.add_space(8.0);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(MaterialButton::filled("Install")).clicked() {
                    install_requested.set(true);
                    *open = false;
                }
                if ui
                    .add(MaterialButton::outlined(tr!("button-cancel")))
                    .clicked()
                {
                    cancel_requested.set(true);
                    *open = false;
                }
            });
        })
        .show(ui.ctx());

        self.install_dure_domain = domain;
        self.install_dure_image_tag = image_tag;

        if install_requested.get() {
            if self.install_dure_domain.is_empty() {
                self.error_dialog.open("Domain is required".to_string());
                return;
            }

            // Build env_config
            use std::collections::HashMap;
            let mut env_config = HashMap::new();
            env_config.insert("DOMAIN".to_string(), self.install_dure_domain.clone());
            env_config.insert(
                "MYCART_IMAGE_TAG".to_string(),
                self.install_dure_image_tag.clone(),
            );

            // Extract username and hostname from SSH host (format: user@host)
            let (username, hostname) = if let Some(at_pos) = self.install_dure_host.rfind('@') {
                (
                    self.install_dure_host[..at_pos].to_string(),
                    self.install_dure_host[at_pos + 1..].to_string(),
                )
            } else {
                ("root".to_string(), self.install_dure_host.clone())
            };

            env_config.insert("username".to_string(), username);
            env_config.insert("host".to_string(), hostname);

            // Note: Actual installation will be handled via UI action trigger
            // Store state for the action handler to pick up
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("ssh_install_dure_pending"),
                    (self.install_dure_host.clone(), env_config),
                );
            });

            self.reset_install_dure_dialog();
        }

        if cancel_requested.get() {
            self.reset_install_dure_dialog();
        }
    }

    /// Reset install Dure dialog state
    fn reset_install_dure_dialog(&mut self) {
        self.install_dure_host = String::new();
        self.install_dure_domain = String::new();
        self.install_dure_image_tag = "latest".to_string();
    }
}

#[cfg(test)]
mod operation_state_tests {
    use super::*;

    #[test]
    fn test_operation_state_lifecycle() {
        let state = OperationState::start("test_op");

        match &state {
            OperationState::InProgress { operation, .. } => {
                assert_eq!(operation, "test_op");
            }
            _ => panic!("Expected InProgress state"),
        }

        let state = state.complete();

        match &state {
            OperationState::Completed { operation, .. } => {
                assert_eq!(operation, "test_op");
            }
            _ => panic!("Expected Completed state"),
        }
    }

    #[test]
    fn test_operation_state_failure() {
        let state = OperationState::start("failing_op");
        let state = state.fail("connection timeout");

        match &state {
            OperationState::Failed {
                operation, error, ..
            } => {
                assert_eq!(operation, "failing_op");
                assert_eq!(error, "connection timeout");
            }
            _ => panic!("Expected Failed state"),
        }
    }

    #[test]
    fn test_operation_state_reset() {
        let mut state = OperationState::start("test_op");
        state.reset();

        assert_eq!(state, OperationState::Idle);
    }

    #[test]
    fn test_ssh_check_result_creation() {
        let result = SshCheckResult {
            connected: true,
            error: None,
            checked_at: 1234567890,
        };

        assert!(result.connected);
        assert!(result.error.is_none());
        assert_eq!(result.checked_at, 1234567890);
    }

    #[test]
    fn test_ssh_check_result_with_error() {
        let result = SshCheckResult {
            connected: false,
            error: Some("Connection refused".to_string()),
            checked_at: 1234567890,
        };

        assert!(!result.connected);
        assert_eq!(result.error, Some("Connection refused".to_string()));
    }

    #[test]
    fn test_host_check_result_creation() {
        let result = HostCheckResult {
            installed: true,
            missing_packages: vec![],
            checked_at: 1234567890,
        };

        assert!(result.installed);
        assert!(result.missing_packages.is_empty());
        assert_eq!(result.checked_at, 1234567890);
    }

    #[test]
    fn test_host_check_result_with_missing_packages() {
        let result = HostCheckResult {
            installed: false,
            missing_packages: vec!["curl".to_string(), "jq".to_string()],
            checked_at: 1234567890,
        };

        assert!(!result.installed);
        assert_eq!(result.missing_packages.len(), 2);
        assert!(result.missing_packages.iter().any(|i| i == "curl"));
        assert!(result.missing_packages.iter().any(|i| i == "jq"));
    }

    #[test]
    fn test_docker_check_result_creation() {
        let result = DockerCheckResult {
            installed: true,
            version: Some("24.0.0".to_string()),
            checked_at: 1234567890,
        };

        assert!(result.installed);
        assert_eq!(result.version, Some("24.0.0".to_string()));
        assert_eq!(result.checked_at, 1234567890);
    }

    #[test]
    fn test_docker_check_result_no_version() {
        let result = DockerCheckResult {
            installed: false,
            version: None,
            checked_at: 1234567890,
        };

        assert!(!result.installed);
        assert!(result.version.is_none());
    }

    #[test]
    fn test_dure_check_result_creation() {
        let result = DureCheckResult {
            installed: true,
            running: true,
            services: vec!["api".to_string(), "worker".to_string()],
            containers: Vec::new(),
            checked_at: 1234567890,
        };

        assert!(result.installed);
        assert!(result.running);
        assert_eq!(result.services.len(), 2);
        assert!(result.services.iter().any(|i| i == "api"));
    }

    #[test]
    fn test_dure_check_result_not_running() {
        let result = DureCheckResult {
            installed: true,
            running: false,
            services: vec![],
            containers: Vec::new(),
            checked_at: 1234567890,
        };

        assert!(result.installed);
        assert!(!result.running);
        assert!(result.services.is_empty());
    }

    #[test]
    fn test_ssh_row_new_fields_initialized() {
        let drawer_state = DrawerState::new();
        let row = SshRow {
            host: "root@192.168.1.1".to_string(),
            port: 22,
            platform_id: None,
            keyring_domain: None,
            username: Some("root".to_string()),
            domain: Some("192.168.1.1".to_string()),
            ssh_connected: false,
            host_installed: false,
            docker_installed: false,
            dure_installed: false,
            ssh_private_key: None,
            drawer_open: false,
            drawer_state,
            operation_state: OperationState::Idle,
            last_ssh_check: None,
            last_host_check: None,
            last_docker_check: None,
            last_dure_check: None,
            tunnel_enabled: false,
            tunnel_local_port: None,
            tunnel_remote_host: None,
            tunnel_remote_port: None,
            tunnel_status: crate::viewmodel::ssh::TunnelStatus::Inactive,
            is_refreshing: false,
        };

        assert_eq!(row.host, "root@192.168.1.1");
        assert_eq!(row.port, 22);
        assert!(row.platform_id.is_none());
        assert_eq!(row.operation_state, OperationState::Idle);
        assert!(row.last_ssh_check.is_none());
        assert!(row.last_host_check.is_none());
        assert!(row.last_docker_check.is_none());
        assert!(row.last_dure_check.is_none());
    }

    #[test]
    fn test_ssh_row_with_check_results() {
        let drawer_state = DrawerState::new();
        let ssh_check = SshCheckResult {
            connected: true,
            error: None,
            checked_at: 1234567890,
        };
        let docker_check = DockerCheckResult {
            installed: true,
            version: Some("24.0.0".to_string()),
            checked_at: 1234567890,
        };

        let row = SshRow {
            host: "admin@192.168.1.1".to_string(),
            port: 22,
            platform_id: None,
            keyring_domain: None,
            username: Some("admin".to_string()),
            domain: Some("192.168.1.1".to_string()),
            ssh_connected: true,
            host_installed: false,
            docker_installed: true,
            dure_installed: false,
            ssh_private_key: None,
            drawer_open: false,
            drawer_state,
            operation_state: OperationState::Completed {
                operation: "ssh_check".to_string(),
                completed_at: 1234567890,
            },
            last_ssh_check: Some(ssh_check),
            last_host_check: None,
            last_docker_check: Some(docker_check),
            last_dure_check: None,
            tunnel_enabled: false,
            tunnel_local_port: None,
            tunnel_remote_host: None,
            tunnel_remote_port: None,
            tunnel_status: crate::viewmodel::ssh::TunnelStatus::Inactive,
            is_refreshing: false,
        };

        assert!(row.last_ssh_check.is_some());
        assert!(row.last_docker_check.is_some());
        assert!(row.last_host_check.is_none());
        assert!(row.last_dure_check.is_none());

        if let Some(ssh_check) = &row.last_ssh_check {
            assert!(ssh_check.connected);
        }
    }

    #[test]
    fn test_operation_state_transitions() {
        // Idle -> InProgress -> Completed
        let mut state = OperationState::start("check");
        assert!(matches!(state, OperationState::InProgress { .. }));

        state = state.complete();
        assert!(matches!(state, OperationState::Completed { .. }));

        // Can reset from Completed
        state.reset();
        assert_eq!(state, OperationState::Idle);
    }

    #[test]
    fn test_operation_state_fail_from_progress() {
        let state = OperationState::start("check");
        let state = state.fail("timeout");
        assert!(matches!(state, OperationState::Failed { .. }));
    }

    #[test]
    fn test_operation_state_complete_from_idle_is_noop() {
        let state = OperationState::Idle;
        let state = state.complete();
        // Should remain Idle since we can't transition from Idle
        assert_eq!(state, OperationState::Idle);
    }

    #[test]
    fn test_check_result_clone() {
        let result = SshCheckResult {
            connected: true,
            error: None,
            checked_at: 1234567890,
        };
        let cloned = result.clone();
        assert_eq!(result.connected, cloned.connected);
        assert_eq!(result.checked_at, cloned.checked_at);
    }

    #[test]
    fn test_operation_starts_with_in_progress_state() {
        // When operation button clicked, state should be InProgress
        let state = OperationState::start("Refresh");

        match state {
            OperationState::InProgress { operation, .. } => {
                assert_eq!(operation, "Refresh");
            }
            _ => panic!("Expected InProgress state when operation starts"),
        }
    }

    #[test]
    fn test_multiple_operations_tracked_by_name() {
        // Different operations should be distinguishable by name
        let refresh = OperationState::start("Refresh");
        let ssh_check = OperationState::start("SSH Check");

        match (&refresh, &ssh_check) {
            (
                OperationState::InProgress { operation: op1, .. },
                OperationState::InProgress { operation: op2, .. },
            ) => {
                assert_eq!(op1, "Refresh");
                assert_eq!(op2, "SSH Check");
                assert_ne!(op1, op2);
            }
            _ => panic!("Both should be InProgress"),
        }
    }

    #[test]
    fn test_operation_state_has_timestamp() {
        // InProgress state should include start timestamp
        let state = OperationState::start("Docker Install");

        match state {
            OperationState::InProgress { started_at, .. } => {
                // Timestamp should be recent (within last second)
                let now = chrono::Utc::now().timestamp();
                assert!(started_at <= now && started_at > now - 2);
            }
            _ => panic!("Expected InProgress state"),
        }
    }

    #[test]
    fn test_host_format_preserved_for_lookups() {
        // SshRow.host must preserve original "username@ip" format for config lookups
        let drawer_state = DrawerState::new();

        let row = SshRow {
            host: "root@35.212.193.170".to_string(),
            port: 22,
            platform_id: None,
            keyring_domain: None,
            username: Some("root".to_string()),
            domain: Some("35.212.193.170".to_string()),
            ssh_connected: false,
            host_installed: false,
            docker_installed: false,
            dure_installed: false,
            ssh_private_key: None,
            drawer_open: false,
            drawer_state,
            operation_state: OperationState::Idle,
            last_ssh_check: None,
            last_host_check: None,
            last_docker_check: None,
            last_dure_check: None,
            tunnel_enabled: false,
            tunnel_local_port: None,
            tunnel_remote_host: None,
            tunnel_remote_port: None,
            tunnel_status: crate::viewmodel::ssh::TunnelStatus::Inactive,
            is_refreshing: false,
        };

        // Host field must keep "username@ip" format (not just "ip")
        assert_eq!(row.host, "root@35.212.193.170");
        assert!(row.host.contains('@'));

        // Username and domain extracted correctly
        assert_eq!(row.username, Some("root".to_string()));
        assert_eq!(row.domain, Some("35.212.193.170".to_string()));
    }

    #[test]
    fn test_host_display_extraction() {
        // Display should show IP only (extracted from "username@ip")
        let host_full = "root@35.212.193.170";
        let host_display = if host_full.contains('@') {
            host_full.split('@').next_back().unwrap_or(host_full)
        } else {
            host_full
        };

        assert_eq!(host_display, "35.212.193.170");

        // Test without username
        let host_ip_only = "192.168.1.1";
        let host_display2 = if host_ip_only.contains('@') {
            host_ip_only.split('@').next_back().unwrap_or(host_ip_only)
        } else {
            host_ip_only
        };

        assert_eq!(host_display2, "192.168.1.1");
    }
}
