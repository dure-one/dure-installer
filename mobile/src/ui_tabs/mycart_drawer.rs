//! Mycart drawer UI with Status/Logs tabs

use eframe::egui;
use egui_i18n::tr;
use egui_material3::{tabs_primary, tabs_secondary};

use crate::api::mycart::{CrontabJob, MycartStats, SellerInfo};
use crate::ui_components::drawer::{
    drawer_tab_salt, log_view_key, show_log_body, show_text_body, LogRequest, StatusLine,
};
use crate::viewmodel::mycart::DrawerTab;

/// Action from drawer (passed back to parent)
#[derive(Debug, Clone)]
pub enum DrawerAction {
    ToggleCronjob { job_id: String, enabled: bool },
    SetCronjobInterval { job_id: String, interval: String },
}

/// Render the Mycart drawer with tabs (Phase 6: 6 tabs with config support)
pub fn render_drawer(
    ui: &mut egui::Ui,
    site: &str,
    stats: &Option<MycartStats>,
    seller: &Option<SellerInfo>,
    active_tab: &DrawerTab,
    on_tab_switch: &mut Option<DrawerTab>,
    logs: &Vec<String>,
    logs_loading: bool,
    operations: &[crate::storage::models::opslog::OperationLog],
    operations_loading: bool,
    mycart_logs: &std::collections::HashMap<String, Vec<String>>,
    mycart_loading: bool,
    mycart_config: &Option<String>,
    mycart_config_loading: bool,
    xmppproxy_logs: &std::collections::HashMap<String, Vec<String>>,
    xmppproxy_loading: bool,
    xmppproxy_config: &Option<String>,
    xmppproxy_config_loading: bool,
    fail2banrs_logs: &std::collections::HashMap<String, Vec<String>>,
    fail2banrs_loading: bool,
    fail2banrs_config: &Option<String>,
    fail2banrs_config_loading: bool,
    fail2banrs_nft: &Option<String>,
    fail2banrs_nft_loading: bool,
    login_ok: Option<bool>,
    mycart_ok: Option<bool>,
    xmpp_ok: Option<bool>,
    fail2ban_ok: Option<bool>,
) {
    // Tab bar (Phase 5: 6 tabs)
    let mut temp_selected = active_tab.to_index();
    ui.add(
        tabs_primary(&mut temp_selected)
            .id_salt(drawer_tab_salt("mycart_drawer_tabs", site))
            .height(32.0)
            .tab("Status")
            .tab("Logs")
            .tab("Operations")
            .tab("Mycart")
            .tab("XMPPProxy")
            .tab("Fail2BanRS"),
    );
    if temp_selected != active_tab.to_index() {
        *on_tab_switch = Some(DrawerTab::from_index(temp_selected));
    }

    ui.separator();

    // Content area
    egui::ScrollArea::vertical()
        .max_height(500.0)
        .show(ui, |ui| match active_tab {
            DrawerTab::Status => render_status_tab(
                ui,
                site,
                stats,
                seller,
                login_ok,
                mycart_ok,
                xmpp_ok,
                fail2ban_ok,
            ),
            DrawerTab::Logs => render_logs_tab(ui, logs, logs_loading, site),
            DrawerTab::Operations => {
                render_operations_tab(ui, operations, operations_loading, site)
            }
            DrawerTab::Mycart => render_mycart_tab(
                ui,
                site,
                mycart_logs,
                mycart_loading,
                mycart_config,
                mycart_config_loading,
            ),
            DrawerTab::XMPPProxy => render_xmppproxy_tab(
                ui,
                site,
                xmppproxy_logs,
                xmppproxy_loading,
                xmppproxy_config,
                xmppproxy_config_loading,
            ),
            DrawerTab::Fail2BanRS => render_fail2banrs_tab(
                ui,
                site,
                fail2banrs_logs,
                fail2banrs_loading,
                fail2banrs_config,
                fail2banrs_config_loading,
                fail2banrs_nft,
                fail2banrs_nft_loading,
            ),
        });
}

/// Render Logs tab (installer stdout logs filtered by site, mirroring platform)
fn render_logs_tab(ui: &mut egui::Ui, logs: &Vec<String>, loading: bool, site: &str) {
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
                egui::Id::new("drawer_action_refresh_logs"),
                site.to_string(),
            );
        });
    }

    if loading {
        ui.spinner();
        ui.label("Loading logs...");
        return;
    }

    crate::ui_components::drawer::LogsRenderer::new("Installer Logs")
        .key(site.to_string())
        .max_height(500.0)
        .show(ui, logs, egui::Id::new("mycart_drawer_logs_unused"));
}

/// Render Status tab
fn render_status_tab(
    ui: &mut egui::Ui,
    site: &str,
    stats: &Option<MycartStats>,
    seller: &Option<SellerInfo>,
    login_ok: Option<bool>,
    mycart_ok: Option<bool>,
    xmpp_ok: Option<bool>,
    fail2ban_ok: Option<bool>,
) {
    ui.add_space(8.0);

    // Site address
    StatusLine::new("Site", site).show(ui);

    // Check results (shown when refresh has been run)
    let check_text = |v: Option<bool>| match v {
        Some(true) => "Succeed",
        Some(false) => "Failed",
        None => "Not checked",
    };
    StatusLine::new("Login", check_text(login_ok)).show(ui);
    StatusLine::new("Check Mycart", check_text(mycart_ok)).show(ui);
    StatusLine::new("Check XMPPProxy", check_text(xmpp_ok)).show(ui);
    StatusLine::new("Check Fail2BanRS", check_text(fail2ban_ok)).show(ui);

    ui.add_space(8.0);

    if let Some(stats) = stats {
        StatusLine::new("Orders", &stats.orders_count.to_string()).show(ui);
        StatusLine::new("Products", &stats.products_count.to_string()).show(ui);
        StatusLine::new("Messages", &stats.messages_count.to_string()).show(ui);
    } else {
        StatusLine::new("Stats", "Not loaded").warning().show(ui);
    }

    ui.add_space(8.0);

    if let Some(seller) = seller {
        ui.label(egui::RichText::new("Seller Info").strong());
        StatusLine::new("Seller ID", &seller.seller_id).show(ui);
        StatusLine::new("Name", &seller.seller_name).show(ui);
        StatusLine::new("Email", &seller.email).show(ui);
        if let Some(phone) = &seller.phone {
            StatusLine::new("Phone", phone).show(ui);
        }
    }
}

/// Temp-data id carrying a pending "load older lines" request to the tab handler.
pub const OLDER_LOGS_REQUEST_ID: &str = "mycart_older_logs_request";

/// Ask the tab (which owns the view-model handle) to fetch `tail -n limit`
/// for `service` ("mycart" | "xmppproxy" | "fail2banrs") of `site`.
fn request_older_logs(ui: &egui::Ui, site: &str, service: &str, request: LogRequest) {
    log::info!("[logpage] {request:?} {service} logs for {site}");
    ui.data_mut(|d| {
        d.insert_temp(
            egui::Id::new(OLDER_LOGS_REQUEST_ID),
            (site.to_string(), service.to_string(), request),
        )
    });
}

/// Render Mycart tab with Config | stderr | stdout
fn render_mycart_tab(
    ui: &mut egui::Ui,
    site: &str,
    logs: &std::collections::HashMap<String, Vec<String>>,
    loading: bool,
    config: &Option<String>,
    config_loading: bool,
) {
    ui.heading("Mycart Service");

    // Sub-tabs: Config | stderr | stdout
    let mut active_subtab = ui
        .data(|d| d.get_temp::<usize>(egui::Id::new("mycart_subtab")))
        .unwrap_or(0);

    ui.add(
        tabs_secondary(&mut active_subtab)
            .id_salt(drawer_tab_salt("mycart_subtabs", site))
            .height(32.0)
            .tab("Config")
            .tab("stderr")
            .tab("stdout"),
    );
    ui.data_mut(|d| d.insert_temp(egui::Id::new("mycart_subtab"), active_subtab));

    ui.separator();

    match active_subtab {
        0 => {
            // Config
            if config_loading {
                ui.spinner();
                ui.label("Loading config...");
                return;
            }

            if let Some(config_text) = config {
                show_text_body(ui, &format!("mycart_config_{}", site), config_text, 500.0);
            } else {
                ui.label("No config loaded. Click 'Check Mycart' button to load config.");
            }
        }
        1 | 2 => {
            // stderr or stdout
            if loading {
                ui.spinner();
                ui.label("Loading logs...");
                return;
            }

            if logs.is_empty() {
                ui.label("No logs loaded. Click 'Check Mycart' button to load logs.");
                return;
            }

            let selected_file = if active_subtab == 1 {
                "stderr"
            } else {
                "stdout"
            };

            if let Some(lines) = logs.get(selected_file) {
                if let Some(request) = show_log_body(
                    ui,
                    &log_view_key("mycart", selected_file, site),
                    lines,
                    500.0,
                ) {
                    request_older_logs(ui, site, "mycart", request);
                }
            } else {
                ui.label(format!("No logs for {}", selected_file));
            }
        }
        _ => {}
    }
}

/// Render XMPPProxy tab with Config | stderr | stdout
fn render_xmppproxy_tab(
    ui: &mut egui::Ui,
    site: &str,
    logs: &std::collections::HashMap<String, Vec<String>>,
    loading: bool,
    config: &Option<String>,
    config_loading: bool,
) {
    ui.heading("XMPPProxy Service");

    // Sub-tabs: Config | stderr | stdout
    let mut active_subtab = ui
        .data(|d| d.get_temp::<usize>(egui::Id::new("xmppproxy_subtab")))
        .unwrap_or(0);

    ui.add(
        tabs_secondary(&mut active_subtab)
            .id_salt(drawer_tab_salt("xmppproxy_subtabs", site))
            .height(32.0)
            .tab("Config")
            .tab("stderr")
            .tab("stdout"),
    );
    ui.data_mut(|d| d.insert_temp(egui::Id::new("xmppproxy_subtab"), active_subtab));

    ui.separator();

    match active_subtab {
        0 => {
            // Config
            if config_loading {
                ui.spinner();
                ui.label("Loading config...");
                return;
            }

            if let Some(config_text) = config {
                show_text_body(
                    ui,
                    &format!("xmppproxy_config_{}", site),
                    config_text,
                    500.0,
                );
            } else {
                ui.label("No config loaded. Click 'Check XMPPProxy' button to load config.");
            }
        }
        1 | 2 => {
            // stderr or stdout
            if loading {
                ui.spinner();
                ui.label("Loading logs...");
                return;
            }

            if logs.is_empty() {
                ui.label("No logs loaded. Click 'Check XMPPProxy' button to load logs.");
                return;
            }

            let selected_file = if active_subtab == 1 {
                "stderr"
            } else {
                "stdout"
            };

            if let Some(lines) = logs.get(selected_file) {
                if let Some(request) = show_log_body(
                    ui,
                    &log_view_key("xmppproxy", selected_file, site),
                    lines,
                    500.0,
                ) {
                    request_older_logs(ui, site, "xmppproxy", request);
                }
            } else {
                ui.label(format!("No logs for {}", selected_file));
            }
        }
        _ => {}
    }
}

/// Render Fail2BanRS tab with Config | NFT | stderr | stdout
fn render_fail2banrs_tab(
    ui: &mut egui::Ui,
    site: &str,
    logs: &std::collections::HashMap<String, Vec<String>>,
    loading: bool,
    config: &Option<String>,
    config_loading: bool,
    nft: &Option<String>,
    nft_loading: bool,
) {
    ui.heading("Fail2BanRS Service");

    // Sub-tabs: Config | NFT | stderr | stdout
    let mut active_subtab = ui
        .data(|d| d.get_temp::<usize>(egui::Id::new("fail2banrs_subtab")))
        .unwrap_or(0);

    ui.add(
        tabs_secondary(&mut active_subtab)
            .id_salt(drawer_tab_salt("fail2banrs_subtabs", site))
            .height(32.0)
            .tab("Config")
            .tab("NFT")
            .tab("stderr")
            .tab("stdout"),
    );
    ui.data_mut(|d| d.insert_temp(egui::Id::new("fail2banrs_subtab"), active_subtab));

    ui.separator();

    match active_subtab {
        0 => {
            // Config
            if config_loading {
                ui.spinner();
                ui.label("Loading config...");
                return;
            }

            if let Some(config_text) = config {
                show_text_body(
                    ui,
                    &format!("fail2banrs_config_{}", site),
                    config_text,
                    500.0,
                );
            } else {
                ui.label("No config loaded. Click 'Check Fail2BanRS' button to load config.");
            }
        }
        1 => {
            // NFT
            if nft_loading {
                ui.spinner();
                ui.label("Loading nftables rules...");
                return;
            }

            if let Some(nft_text) = nft {
                show_text_body(
                    ui,
                    &format!("{}_nft_{}", "fail2banrs", site),
                    nft_text,
                    500.0,
                );
            } else {
                ui.label("No nftables rules loaded. Click 'Check Fail2BanRS' button to load.");
            }
        }
        2 | 3 => {
            // stderr or stdout
            if loading {
                ui.spinner();
                ui.label("Loading logs...");
                return;
            }

            if logs.is_empty() {
                ui.label("No logs loaded. Click 'Check Fail2BanRS' button to load logs.");
                return;
            }

            let selected_file = if active_subtab == 2 {
                "stderr"
            } else {
                "stdout"
            };

            if let Some(lines) = logs.get(selected_file) {
                if let Some(request) = show_log_body(
                    ui,
                    &log_view_key("fail2banrs", selected_file, site),
                    lines,
                    500.0,
                ) {
                    request_older_logs(ui, site, "fail2banrs", request);
                }
            } else {
                ui.label(format!("No logs for {}", selected_file));
            }
        }
        _ => {}
    }
}

/// Render Operations tab showing operation history (Phase 5: mirroring platform pattern)
fn render_operations_tab(
    ui: &mut egui::Ui,
    operations: &[crate::storage::models::opslog::OperationLog],
    loading: bool,
    site: &str,
) {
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
                site.to_string(),
            );
        });
    }

    ui.add_space(8.0);

    if loading {
        ui.spinner();
        ui.label("Loading operations...");
        return;
    }

    ui.heading(tr!("drawer-operation-history"));
    ui.add_space(8.0);

    let renderer = crate::ui_components::drawer::OperationsRenderer::new()
        .max_height(500.0)
        .id_salt(site);
    renderer.show(ui, operations);
}
