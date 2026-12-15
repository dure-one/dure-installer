//! DNS drawer UI with Status/Logs/Operations tabs

use eframe::egui;
use egui_i18n::tr;
use egui_material3::tabs_primary;

use crate::ui_components::drawer::{drawer_tab_salt, LogsRenderer, OperationsRenderer, StatusLine};
use crate::ui_tabs::dns::{DnsDomainRow, DnsDrawerState, DnsDrawerTab};

/// Render the DNS drawer with tabs
pub fn render_drawer(
    ui: &mut egui::Ui,
    row: &DnsDomainRow,
    drawer_state: &DnsDrawerState,
    on_tab_switch: &mut Option<DnsDrawerTab>,
) {
    // Per-row salt: tab widget ids are derived from the salt only, so it must be unique per row
    let row_key = format!("{}:{}", row.provider, row.domain);

    // Tab bar (Material3 compact tabs)
    let mut temp_selected = drawer_state.active_tab.to_index();
    ui.add(
        tabs_primary(&mut temp_selected)
            .id_salt(drawer_tab_salt("dns_drawer_tabs", &row_key))
            .height(32.0)
            .tab(&tr!("dns-drawer-tab-status"))
            .tab(&tr!("dns-drawer-tab-logs"))
            .tab(&tr!("dns-drawer-tab-operations")),
    );
    if temp_selected != drawer_state.active_tab.to_index() {
        *on_tab_switch = Some(DnsDrawerTab::from_index(temp_selected));
    }

    ui.separator();

    // Content area
    egui::ScrollArea::vertical()
        .max_height(400.0)
        .show(ui, |ui| match drawer_state.active_tab {
            DnsDrawerTab::Status => render_status_tab(ui, row),
            DnsDrawerTab::Logs => render_logs_tab(ui, drawer_state, &row.domain),
            DnsDrawerTab::Operations => render_operations_tab(ui, drawer_state, &row.domain),
        });
}

/// Render Status tab
fn render_status_tab(ui: &mut egui::Ui, row: &DnsDomainRow) {
    ui.add_space(8.0);

    // Domain
    StatusLine::new(&tr!("dns-status-domain"), &row.domain).show(ui);

    // Provider (with account_id if available)
    let provider_display = if let Some(account_id) = &row.account_id {
        format!("{}({})", row.provider, account_id)
    } else {
        row.provider.clone()
    };
    StatusLine::new(&tr!("dns-status-provider"), &provider_display).show(ui);

    ui.add_space(8.0);
    use egui_material3::theme::get_global_color;
    ui.label(
        egui::RichText::new(tr!("dns-status-platform-binding"))
            .strong()
            .color(get_global_color("onSurface")),
    );
    ui.separator();

    // Platform info
    if let Some(platform_id) = &row.platform_id {
        StatusLine::new(&tr!("dns-status-platform-id"), platform_id).show(ui);
    } else {
        StatusLine::new(&tr!("dns-status-platform-id"), &tr!("dns-status-not-bound"))
            .warning()
            .show(ui);
    }

    if let Some(platform_name) = &row.platform_name {
        StatusLine::new(&tr!("dns-status-platform"), platform_name).show(ui);
    }

    if let Some(vm_name) = &row.vm_name {
        StatusLine::new(&tr!("dns-status-vm-name"), vm_name).show(ui);
    }

    if let Some(vm_ip) = &row.vm_external_ip {
        StatusLine::new(&tr!("dns-status-vm-ip"), vm_ip).show(ui);
    }

    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(tr!("dns-status-check-status"))
            .strong()
            .color(get_global_color("onSurface")),
    );
    ui.separator();

    // NS Check Status
    if let Some(check) = &row.last_ns_check {
        if check.uses_cloudflare {
            let ns_list = check.nameservers.join(", ");
            StatusLine::new(
                &tr!("dns-status-ns-check"),
                &tr!("dns-status-using-cloudflare", {nameservers: ns_list}),
            )
            .show(ui);
        } else {
            let mut msg = tr!("dns-status-not-using-cloudflare").to_string();
            if let Some(err) = &check.error {
                msg.push_str(&format!(" - Error: {}", err));
            }
            let mut line = StatusLine::new(&tr!("dns-status-ns-check"), &msg);
            if check.error.is_some() {
                line = line.error();
            } else {
                line = line.warning();
            }
            line.show(ui);
        }
    } else {
        StatusLine::new(&tr!("dns-status-ns-check"), &tr!("dns-status-not-checked")).show(ui);
    }

    // Settings Check Status
    if let Some(check) = &row.last_settings_check {
        if check.records_valid {
            StatusLine::new(
                &tr!("dns-status-settings-check"),
                &tr!("dns-status-all-records-configured"),
            )
            .show(ui);
        } else {
            let list = check.missing_records.join(", ");
            let mut msg =
                tr!("dns-status-missing-records", {count: check.missing_records.len(), list: list})
                    .to_string();
            if let Some(err) = &check.error {
                msg.push_str(&format!(" - Error: {}", err));
            }
            StatusLine::new(&tr!("dns-status-settings-check"), &msg)
                .warning()
                .show(ui);
        }
    } else {
        StatusLine::new(
            &tr!("dns-status-settings-check"),
            &tr!("dns-status-not-checked"),
        )
        .show(ui);
    }

    // HTTPS Check Status
    if let Some(check) = &row.last_https_check {
        if check.resolves_to_vm {
            let mut msg = if let Some(ip) = &check.resolved_ip {
                tr!("dns-status-resolves-to-vm", {ip: ip.clone()}).to_string()
            } else {
                tr!("dns-status-resolves-correctly").to_string()
            };
            if let Some(err) = &check.error {
                msg.push_str(&format!(" - Error: {}", err));
            }
            StatusLine::new(&tr!("dns-status-https-check"), &msg).show(ui);
        } else {
            let mut msg = if let (Some(resolved), Some(expected)) =
                (&check.resolved_ip, &check.expected_ip)
            {
                tr!("dns-status-resolves-mismatch", {resolved: resolved.clone(), expected: expected.clone()}).to_string()
            } else {
                tr!("dns-status-not-resolve-to-vm").to_string()
            };
            if let Some(err) = &check.error {
                msg.push_str(&format!(" - Error: {}", err));
            }
            StatusLine::new(&tr!("dns-status-https-check"), &msg)
                .warning()
                .show(ui);
        }
    } else {
        StatusLine::new(
            &tr!("dns-status-https-check"),
            &tr!("dns-status-not-checked"),
        )
        .show(ui);
    }
}

/// Render Logs tab
fn render_logs_tab(ui: &mut egui::Ui, drawer_state: &DnsDrawerState, domain: &str) {
    // Auto-refresh every 2s
    let refresh_id = egui::Id::new("drawer_logs_last_refresh");
    let now = std::time::Instant::now();
    let should_refresh = ui.data(|d| {
        d.get_temp::<std::time::Instant>(refresh_id)
            .map(|last| now.duration_since(last).as_secs() >= 2)
            .unwrap_or(true)
    });

    if should_refresh {
        ui.data_mut(|d| {
            d.insert_temp(refresh_id, now);
            d.insert_temp(
                egui::Id::new("dns_drawer_action_refresh_logs"),
                domain.to_string(),
            );
        });
    }

    let renderer = LogsRenderer::new(&tr!("dns-logs-heading"))
        .key(domain.to_string())
        .max_height(400.0)
        .refresh_interval(2);

    let refresh_id = ui.id().with("dns_logs_refresh");
    renderer.show(ui, &drawer_state.logs, refresh_id);
}

/// Render Operations tab
fn render_operations_tab(ui: &mut egui::Ui, drawer_state: &DnsDrawerState, domain: &str) {
    // Auto-refresh every 2s
    let refresh_id = egui::Id::new("drawer_ops_last_refresh");
    let now = std::time::Instant::now();
    let should_refresh = ui.data(|d| {
        d.get_temp::<std::time::Instant>(refresh_id)
            .map(|last| now.duration_since(last).as_secs() >= 2)
            .unwrap_or(true)
    });

    if should_refresh {
        ui.data_mut(|d| {
            d.insert_temp(refresh_id, now);
            d.insert_temp(
                egui::Id::new("drawer_action_refresh_operations"),
                domain.to_string(),
            );
        });
    }

    ui.heading(tr!("drawer-operation-history"));
    ui.add_space(8.0);

    if drawer_state.loading {
        ui.spinner();
        ui.label("Loading operations...");
        return;
    }

    let renderer = OperationsRenderer::new().max_height(400.0).id_salt(domain);
    renderer.show(ui, &drawer_state.operations);
}
