pub use super::dns_settings_dialog_stt::*;
use crate::ui_dlg::dns_wizard::CdnMode;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, radio_list_tile, MaterialButton};
use std::cell::Cell;

impl DnsSettingsDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, result: Option<(SettingsCheckResult, Vec<String>)>) {
        self.open = true;
        self.result = result;
        // Reset mode-change tracking on each open so first render auto-applies
        self.last_cdn_mode = None;
        self.dns_verified = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.result = None;
        self.operation_log.clear();
        self.records_auto_detected = false;
    }

    pub fn show(&mut self, ctx: &egui::Context) -> DnsSettingsAction {
        if !self.open {
            return DnsSettingsAction::None;
        }

        // Auto-detect CDN mode from fetched records once per open
        if !self.records_auto_detected {
            if let Some((check_result, _)) = &self.result {
                if !check_result.fetched_records.is_empty() {
                    self.cdn_mode =
                        Some(detect_cdn_mode_from_records(&check_result.fetched_records));
                    self.records_auto_detected = true;
                }
            }
        }

        // Mode-change reset (mirrors dns_wizard step4)
        if self.last_cdn_mode != self.cdn_mode {
            self.last_cdn_mode = self.cdn_mode;
            self.dns_verified = None;
        }

        let auth_clicked = Cell::new(false);
        let setup_clicked = Cell::new(false);
        let already_matches = self
            .result
            .as_ref()
            .map(|(r, _)| {
                // Trust the check's own verdict first
                if !r.records_valid {
                    return false;
                }
                if r.fetched_records.is_empty() {
                    return false;
                }
                if !records_match_mode(&r.fetched_records, self.cdn_mode()) {
                    return false;
                }
                // IP must match current vm_ip
                if let Some(expected_ip) = &self.vm_ip {
                    let ip_ok = r
                        .fetched_records
                        .iter()
                        .filter(|rec| rec.record_type == "A")
                        .any(|rec| &rec.value == expected_ip);
                    if !ip_ok {
                        return false;
                    }
                }
                // biz TXT must match (if seller info is linked)
                if let Some(expected_txt) = &self.biz_txt {
                    let txt_ok = r
                        .fetched_records
                        .iter()
                        .filter(|rec| {
                            rec.record_type == "TXT" && rec.value.starts_with("dure-biz-kr=")
                        })
                        .any(|rec| &rec.value == expected_txt);
                    if !txt_ok {
                        return false;
                    }
                }
                true
            })
            .unwrap_or(false);

        let window_width = ctx.viewport_rect().width();
        let window_height = ctx.viewport_rect().height();

        dialog(
            "dns_settings_check_dialog",
            &tr!("dns-settings-dialog-title"),
            &mut self.open,
        )
        .min_width(350.0)
        .max_width(window_width - 120.0)
        .max_height(window_height - 120.0)
        .scrollable(true)
        .content(|ui, _open| {
            // Auth button — shown when no OAuth token available
            if !self.has_oauth_token {
                ui.add_space(4.0);
                if ui
                    .add(MaterialButton::filled(tr!("dns-settings-auth-button")))
                    .clicked()
                {
                    auth_clicked.set(true);
                }
                ui.add_space(8.0);
            }

            // Current (as-is) DNS records
            if let Some((check_result, _)) = &self.result {
                if !check_result.fetched_records.is_empty() {
                    ui.label("Current DNS Records:");
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical()
                        .id_source("dns_settings_current_records")
                        .max_height(150.0)
                        .show(ui, |ui| {
                            for record in &check_result.fetched_records {
                                if record.record_type == "TXT"
                                    && !record.value.starts_with("dure-biz-kr=")
                                {
                                    continue;
                                }
                                let proxied = if record.proxied { " [proxied]" } else { "" };
                                ui.monospace(format!(
                                    "{:<30} {:<8} {}{}",
                                    record.name, record.record_type, record.value, proxied
                                ));
                            }
                        });
                    ui.add_space(8.0);
                }
            }

            // CDN mode selector
            ui.add(
                radio_list_tile(&mut self.cdn_mode, CdnMode::BehindCdn)
                    .title("Behind CDN")
                    .subtitle("Proxied A records only — hides server IP, XMPP won't work"),
            );
            ui.add(
                radio_list_tile(&mut self.cdn_mode, CdnMode::BareHost)
                    .title("Bare Host")
                    .subtitle("Full XMPP records, fail2ban/WAF protection, server IP exposed"),
            );
            ui.add_space(4.0);

            // To-be record preview
            ui.label("After Setup:");
            ui.add_space(2.0);
            ui.group(|ui| {
                if let (Some(ip), Some(domain)) = (&self.vm_ip, &self.domain) {
                    let ip = ip.clone();
                    let domain = domain.clone();
                    match self.cdn_mode.unwrap_or(CdnMode::BehindCdn) {
                        CdnMode::BehindCdn => {
                            ui.monospace(format!("{}    A    {} proxied=true", domain, ip));
                            ui.monospace(format!("www.{}    A    {} proxied=true", domain, ip));
                        }
                        CdnMode::BareHost => {
                            ui.monospace(format!("{}    A    {} (GCP SERVER)", domain, ip));
                            ui.monospace(format!("xmpp.{}    A    {} (GCP SERVER)", domain, ip));
                            ui.monospace(format!("www.{}    CNAME    {}", domain, domain));
                            ui.monospace(format!("_xmpp-client    SRV    5 5222 xmpp.{}", domain));
                            ui.monospace(format!("_xmpp-server    SRV    5 5269 xmpp.{}", domain));
                            ui.monospace(format!("_xmpps-client    SRV    5 5223 xmpp.{}", domain));
                            ui.monospace(format!("_xmpps-server    SRV    5 5270 xmpp.{}", domain));
                        }
                    }
                    if let Some(txt) = &self.biz_txt {
                        ui.monospace(format!("{}    TXT    {}", domain, txt));
                    }
                }
            });

            ui.add_space(8.0);

            if self.has_oauth_token
                && ui
                    .add_enabled(
                        !already_matches,
                        MaterialButton::filled(tr!("dns-settings-setup-button")),
                    )
                    .clicked()
            {
                setup_clicked.set(true);
            }

            // Operation log
            if !self.operation_log.is_empty() {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(tr!("dns-settings-op-log-label"));
                ui.group(|ui| {
                    for entry in &self.operation_log {
                        ui.label(entry);
                    }
                });
            }
        })
        .action(tr!("close"), || {})
        .show(ctx);

        if auth_clicked.get() {
            if let Some(domain) = self.domain.clone() {
                DnsSettingsAction::Authenticate { domain }
            } else {
                DnsSettingsAction::None
            }
        } else if setup_clicked.get() {
            DnsSettingsAction::SetupDns
        } else if !self.open {
            self.close();
            DnsSettingsAction::Close
        } else {
            DnsSettingsAction::None
        }
    }
}
