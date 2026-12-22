//! SSH drawer UI with Status/Logs/Operations/Host/Docker/Dure tabs

use eframe::egui;
use egui_i18n::tr;
use egui_material3::{tabs_primary, tabs_secondary};

use crate::ui_components::drawer::{
    drawer_tab_salt, show_log_body, show_text_body, LogsRenderer, OperationsRenderer, StatusLine,
};
use crate::ui_tabs::ssh::{OperationState, SshRow};
use crate::viewmodel::ssh::{DrawerState, DrawerTab};

/// Temp-data id carrying a "load older container log lines" request to the ssh tab.
pub const OLDER_CONTAINER_LOGS_REQUEST_ID: &str = "ssh_older_container_logs_request";

/// Render the SSH drawer with tabs
pub fn render_drawer(
    ui: &mut egui::Ui,
    row: &SshRow,
    drawer_state: &DrawerState,
    on_tab_switch: &mut Option<DrawerTab>,
    current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) {
    // Tab bar (Material3 compact tabs)
    let mut temp_selected = drawer_state.active_tab.to_index();
    ui.add(
        tabs_primary(&mut temp_selected)
            .id_salt(drawer_tab_salt("ssh_drawer_tabs", &row.host))
            .height(32.0)
            .tab(&tr!("ssh-drawer-tab-status"))
            .tab(&tr!("ssh-drawer-tab-logs"))
            .tab(&tr!("ssh-drawer-tab-operations"))
            .tab(&tr!("ssh-drawer-tab-host"))
            .tab(&tr!("ssh-drawer-tab-docker"))
            .tab(&tr!("ssh-drawer-tab-dure")),
    );
    if temp_selected != drawer_state.active_tab.to_index() {
        *on_tab_switch = Some(DrawerTab::from_index(temp_selected));
    }

    ui.separator();

    // Content area (500px from recent commit)
    egui::ScrollArea::vertical()
        .max_height(500.0)
        .show(ui, |ui| match drawer_state.active_tab {
            DrawerTab::Status => render_status_tab(ui, row, current_profile_kdbx),
            DrawerTab::Logs => render_logs_tab(ui, drawer_state),
            DrawerTab::Operations => render_operations_tab(ui, drawer_state),
            DrawerTab::Host => render_host_tab(ui, drawer_state),
            DrawerTab::Docker => render_docker_tab(ui, drawer_state),
            DrawerTab::Dure => render_dure_tab(ui, &row.host, drawer_state),
        });
}

/// Extract IP/domain from "username@host" format
fn extract_ip_from_host(host: &str) -> &str {
    host.split('@').nth(1).unwrap_or(host)
}

/// Render Status tab
fn render_status_tab(
    ui: &mut egui::Ui,
    row: &SshRow,
    current_profile_kdbx: &Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) {
    use crate::ui_components::ActionMenu;

    ui.add_space(8.0);

    // IP + connection status
    let conn_text = match &row.last_ssh_check {
        Some(r) if r.connected => tr!("ssh-drawer-status-connected"),
        Some(r) => {
            tr!("ssh-drawer-status-cant-connect", {error: r.error.as_deref().unwrap_or("unknown")})
        }
        None => tr!("ssh-drawer-status-not-checked"),
    };
    StatusLine::new(
        &tr!("ssh-drawer-status-ip"),
        format!("{}, {}", row.host, conn_text),
    )
    .show(ui);

    // Check Host
    let host_text = match &row.last_host_check {
        Some(_) if row.host_installed => tr!("ssh-drawer-status-succeed"),
        Some(_) => tr!("ssh-drawer-status-failed-simple"),
        None => tr!("ssh-drawer-status-not-checked"),
    };
    StatusLine::new(&tr!("ssh-drawer-check-host"), host_text).show(ui);

    // Check Docker
    let docker_text = match &row.last_docker_check {
        Some(_) if row.docker_installed => tr!("ssh-drawer-status-succeed"),
        Some(_) => tr!("ssh-drawer-status-failed-simple"),
        None => tr!("ssh-drawer-status-not-checked"),
    };
    StatusLine::new(&tr!("ssh-drawer-check-docker"), docker_text).show(ui);

    // Check Dure
    let dure_text = match &row.last_dure_check {
        Some(_) if row.dure_installed => tr!("ssh-drawer-status-succeed"),
        Some(_) => tr!("ssh-drawer-status-failed-simple"),
        None => tr!("ssh-drawer-status-not-checked"),
    };
    StatusLine::new(&tr!("ssh-drawer-check-dure"), dure_text).show(ui);

    // SSH Tunnel Status
    if row.tunnel_enabled {
        let tunnel_info = if let (Some(local_port), Some(remote_host), Some(remote_port)) = (
            row.tunnel_local_port,
            &row.tunnel_remote_host,
            row.tunnel_remote_port,
        ) {
            format!("localhost:{} → {}:{}", local_port, remote_host, remote_port)
        } else {
            tr!("ssh-drawer-tunnel-incomplete")
        };

        // Show tunnel status and SSH button inline
        ui.horizontal(|ui| {
            let mut tunnel_line = StatusLine::new(&tr!("ssh-drawer-tunnel"), &tunnel_info);
            tunnel_line = match &row.tunnel_status {
                crate::viewmodel::ssh::TunnelStatus::Active => tunnel_line,
                crate::viewmodel::ssh::TunnelStatus::Inactive => tunnel_line.warning(),
                crate::viewmodel::ssh::TunnelStatus::Error(_err) => tunnel_line.error(),
            };
            tunnel_line.show(ui);

            // SSH action menu inline (match platform tab pattern)
            if matches!(
                row.tunnel_status,
                crate::viewmodel::ssh::TunnelStatus::Active
            ) {
                // Extract IP from host string
                let external_ip = extract_ip_from_host(&row.host);

                if let (Some(platform_id), Some(keyring_domain), Some(local_port)) = (
                    &row.platform_id,
                    &row.keyring_domain,
                    row.tunnel_local_port,
                ) {
                    // Cache key to avoid repeated loads
                    let cache_key = format!("ssh_key_{}_{}", platform_id, keyring_domain);
                    let cache_id = egui::Id::new(&cache_key);

                    let cached_key: Option<String> = ui.data(|d| d.get_temp(cache_id));

                    let private_key = if let Some(key) = cached_key {
                        Some(key)
                    } else if let Some(handle) = current_profile_kdbx {
                        let (loaded_key, _) = crate::ui_tabs::platform::load_ssh_key_from_keyring(
                            platform_id,
                            &Some(keyring_domain.clone()),
                            &Some(handle.clone()),
                        );

                        if let Some(ref key) = loaded_key {
                            ui.data_mut(|d| d.insert_temp(cache_id, key.clone()));
                        }

                        loaded_key
                    } else {
                        None
                    };

                    if let Some(private_key) = private_key {
                        // SSH command via tunnel: connect to localhost:port
                        let ssh_command = format!(
                            "K=$(mktemp) && cat > $K <<'EOF'\n{}\nEOF\nchmod 600 $K && ssh -i $K -p {} root@localhost && rm $K",
                            private_key.trim(),
                            local_port
                        );

                        let mut menu = ActionMenu::new("SSH");
                        menu.add_action(&tr!("ssh-drawer-menu-copy-ssh"));
                        menu.add_action(&tr!("ssh-drawer-menu-copy-key"));
                        menu.add_action(&tr!("ssh-drawer-menu-copy-ip"));

                        if let Some(action_idx) = menu.show(ui) {
                            let text_to_copy = match action_idx {
                                0 => ssh_command.as_str(),
                                1 => private_key.as_str(),
                                2 => external_ip,
                                _ => return,
                            };
                            ui.ctx().copy_text(text_to_copy.to_string());
                        }
                    } else {
                        // No key available - show warning (match platform pattern)
                    StatusLine::new(
                        &tr!("ssh-drawer-ssh-key-label"),
                        &tr!("ssh-drawer-ssh-not-found"),
                    )
                    .warning()
                    .show(ui);
                }
            }
        }
        });

        // Show error if present
        if let crate::viewmodel::ssh::TunnelStatus::Error(err) = &row.tunnel_status {
            ui.label(format!("  Error: {}", err));
        }
    } else {
        StatusLine::new("Tunnel", "Disabled").show(ui);
    }

    ui.add_space(8.0);

    // Operation State
    match &row.operation_state {
        OperationState::InProgress {
            operation,
            started_at,
        } => {
            let elapsed = chrono::Utc::now().timestamp() - started_at;
            StatusLine::new(
                &tr!("ssh-drawer-status-operation"),
                &tr!("ssh-op-in-progress-text", {operation: operation.clone(), seconds: elapsed}),
            )
            .show(ui);
        }
        OperationState::Failed {
            operation, error, ..
        } => {
            StatusLine::new(
                &tr!("ssh-drawer-status-last-operation"),
                &tr!("ssh-op-failed-text", {operation: operation.clone()}),
            )
            .error()
            .show(ui);
            ui.label(format!("  Error: {}", error));
        }
        OperationState::Completed {
            operation,
            completed_at,
        } => {
            let ago = chrono::Utc::now().timestamp() - completed_at;
            StatusLine::new(
                &tr!("ssh-drawer-status-last-operation"),
                &tr!("ssh-op-completed-ago", {operation: operation.clone(), seconds: ago}),
            )
            .show(ui);
        }
        OperationState::Idle => {}
    }

    // Copy admin password from keyring
    if let Some(handle) = current_profile_kdbx {
        let ip = extract_ip_from_host(&row.host);
        let key = format!("mycart_admin@{}", ip);
        let pw = crate::calc::keyring::list_keys_from_handle(handle)
            .ok()
            .and_then(|keys| keys.into_iter().find(|k| k.domain == key))
            .map(|k| k.password);
        ui.add_space(4.0);
        let hover = match &pw {
            Some(_) => format!("Copy mycart admin password for {}", ip),
            None => {
                "No admin password stored yet. Use 'Random PW' during installation.".to_string()
            }
        };
        if ui
            .add_enabled(pw.is_some(), egui::Button::new("Copy Admin Password"))
            .on_hover_text(hover)
            .on_disabled_hover_text(
                "No admin password stored yet. Use 'Random PW' during installation.",
            )
            .clicked()
        {
            if let Some(pw) = pw {
                ui.ctx().copy_text(pw);
            }
        }
    }

    // SSH action menu: load actual key content from keyring, fallback to reading file at path
    let private_key_content: Option<String> =
        if let (Some(platform_id), Some(keyring_domain), Some(handle)) = (
            &row.platform_id,
            &row.keyring_domain,
            current_profile_kdbx,
        ) {
            let (loaded_key, _) = crate::ui_tabs::platform::load_ssh_key_from_keyring(
                platform_id,
                &Some(keyring_domain.clone()),
                &Some(handle.clone()),
            );
            loaded_key
        } else {
            row.ssh_private_key
                .as_deref()
                .and_then(|path| std::fs::read_to_string(path).ok())
        };

    if let Some(private_key) = &private_key_content {
        ui.add_space(8.0);

        let ip = extract_ip_from_host(&row.host);
        let ssh_command = format!(
            "K=$(mktemp) && cat > $K <<'EOF'\n{}\nEOF\nchmod 600 $K && ssh -i $K root@{} && rm $K",
            private_key.trim(),
            ip
        );

        let mut menu = ActionMenu::new("SSH");
        menu.add_action("Copy SSH Command");
        menu.add_action("Copy Private Key");
        menu.add_action("Copy IP Address");

        if let Some(action_idx) = menu.show(ui) {
            let text_to_copy = match action_idx {
                0 => ssh_command.as_str(),
                1 => private_key.as_str(),
                2 => ip,
                _ => return,
            };

            ui.ctx().copy_text(text_to_copy.to_string());
        }
    }
}

/// Render Logs tab (stdout logs filtered by SSH host)
fn render_logs_tab(ui: &mut egui::Ui, drawer_state: &DrawerState) {
    let host_key = drawer_state.ssh_host.clone().unwrap_or_default();
    let renderer = LogsRenderer::new(&tr!("ssh-logs-title"))
        .key(host_key.clone())
        .refresh_interval(1); // 1 second auto-refresh

    let refresh_id = egui::Id::new("ssh_drawer_action_refresh_logs").with(&host_key);
    renderer.show(ui, &drawer_state.logs, refresh_id);
}

/// Render Operations tab (operation logs from SQLite)
fn render_operations_tab(ui: &mut egui::Ui, drawer_state: &DrawerState) {
    ui.heading(tr!("drawer-operation-history"));
    ui.add_space(8.0);

    let salt = drawer_state.ssh_host.as_deref().unwrap_or("ssh");
    let renderer = OperationsRenderer::new().max_height(400.0).id_salt(salt);
    renderer.show(ui, &drawer_state.operations);
}

/// Render Host tab (system information)
fn render_host_tab(ui: &mut egui::Ui, drawer_state: &DrawerState) {
    if let Some(raw_output) = &drawer_state.host_status_raw {
        show_text_body(
            ui,
            &format!(
                "ssh_host_{}",
                drawer_state.ssh_host.as_deref().unwrap_or_default()
            ),
            raw_output,
            480.0,
        );
    } else {
        ui.label(tr!("ssh-host-placeholder"));
    }
}

/// Render Docker tab
fn render_docker_tab(ui: &mut egui::Ui, drawer_state: &DrawerState) {
    if let Some(raw_output) = &drawer_state.docker_ps_raw {
        show_text_body(
            ui,
            &format!(
                "ssh_docker_{}",
                drawer_state.ssh_host.as_deref().unwrap_or_default()
            ),
            raw_output,
            480.0,
        );
    } else {
        ui.label(tr!("ssh-docker-placeholder"));
    }
}

/// Render Dure tab with per-container subtabs
fn render_dure_tab(ui: &mut egui::Ui, row_host: &str, drawer_state: &DrawerState) {
    if drawer_state.dure_containers.is_empty() {
        ui.label(tr!("ssh-dure-placeholder"));
        return;
    }

    ui.vertical(|ui| {
        // Sub-tab bar: Status + one tab per container
        let mut active_subtab = drawer_state.dure_active_subtab;
        let mut tab_builder = tabs_secondary(&mut active_subtab)
            // Keyed by the row's own host: drawer_state.ssh_host may be unset,
            // which would give every row the same salt.
            .id_salt(drawer_tab_salt("dure_subtabs", row_host))
            .height(32.0)
            .tab("Status");

        for container in &drawer_state.dure_containers {
            tab_builder = tab_builder.tab(&container.name);
        }

        ui.add(tab_builder);

        // Store selected tab in temp data if changed
        if active_subtab != drawer_state.dure_active_subtab {
            if let Some(ref host) = drawer_state.ssh_host {
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("dure_subtab_selection").with(host),
                        (host.clone(), active_subtab),
                    );
                });
            }
        }

        ui.separator();
        ui.add_space(8.0);

        // Content based on selected sub-tab
        let focus_applied = if active_subtab == 0 {
            // Tab 0: Container status table
            render_dure_status_subtab(ui, drawer_state)
        } else {
            // Tab 1+: Per-container logs
            let container_index = active_subtab - 1;
            if let Some(container) = drawer_state.dure_containers.get(container_index) {
                render_dure_container_logs_subtab(ui, drawer_state, &container.name)
            } else {
                ui.label("Container not found");
                false
            }
        };

        // Signal focus applied via temp data
        if focus_applied {
            if let Some(ref host) = drawer_state.ssh_host {
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("dure_subtab_focus_applied").with(host),
                        host.clone(),
                    );
                });
            }
        }
    });
}

/// Render Status sub-tab: container status table
fn render_dure_status_subtab(ui: &mut egui::Ui, drawer_state: &DrawerState) -> bool {
    ui.heading("Container Status");
    ui.add_space(8.0);

    let grid_response = egui::Grid::new("dure_containers_grid")
        .striped(true)
        .show(ui, |ui| {
            ui.strong("Name");
            ui.strong("Status");
            ui.strong("Image");
            ui.end_row();

            for container in &drawer_state.dure_containers {
                ui.label(&container.name);
                ui.label(&container.status);
                ui.label(&container.image);
                ui.end_row();
            }
        })
        .response;

    if drawer_state.dure_subtab_should_focus {
        grid_response.request_focus();
        return true;
    }
    false
}

/// Render container logs sub-tab
fn render_dure_container_logs_subtab(
    ui: &mut egui::Ui,
    drawer_state: &DrawerState,
    container_name: &str,
) -> bool {
    ui.heading(format!("Logs: {}", container_name));
    ui.add_space(8.0);

    if let Some(logs) = drawer_state.dure_container_logs.get(container_name) {
        let host = drawer_state.ssh_host.as_deref().unwrap_or_default();
        if let Some(request) = show_log_body(
            ui,
            &crate::ui_components::drawer::log_view_key("dure", container_name, host),
            logs,
            400.0,
        ) {
            log::info!("[logpage] {request:?} {container_name} logs for {host}");
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(OLDER_CONTAINER_LOGS_REQUEST_ID),
                    (
                        host.to_string(),
                        container_name.to_string(),
                        request.limit(),
                    ),
                )
            });
        }

        if drawer_state.dure_subtab_should_focus {
            return true;
        }
    } else {
        ui.label("No logs available");
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_ip_from_host() {
        assert_eq!(
            extract_ip_from_host("root@35.212.193.170"),
            "35.212.193.170"
        );
        assert_eq!(extract_ip_from_host("ubuntu@dure.co"), "dure.co");
        assert_eq!(extract_ip_from_host("35.212.193.170"), "35.212.193.170");
        assert_eq!(extract_ip_from_host("admin@192.168.1.1"), "192.168.1.1");
    }
}
