pub use super::add_firewall_dialog_stt::*;
use crate::ui_tabs::platform::FirewallRule;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, linear_progress, MaterialButton, MaterialInput};

const PORT_PROTOCOLS: &[&str] = &["tcp", "udp"];
const NO_PORT_PROTOCOLS: &[&str] = &["icmp", "esp", "ah", "sctp", "ipip", "all"];

fn validate_port_spec(port: &str) -> bool {
    let port = port.trim();
    if let Some((lo, hi)) = port.split_once('-') {
        matches!(
            (lo.trim().parse::<u16>(), hi.trim().parse::<u16>()),
            (Ok(lo), Ok(hi)) if lo <= hi
        )
    } else {
        port.parse::<u16>().is_ok()
    }
}

fn validate_protocol_entry(entry: &str) -> bool {
    let entry = entry.trim();
    if entry.is_empty() {
        return false;
    }
    let (proto, port_part) = entry
        .split_once(':')
        .map(|(p, v)| (p.trim(), Some(v.trim())))
        .unwrap_or((entry, None));
    let proto_lc = proto.to_lowercase();
    let is_port_proto = PORT_PROTOCOLS.contains(&proto_lc.as_str());
    let is_no_port_proto = NO_PORT_PROTOCOLS.contains(&proto_lc.as_str());
    let is_numeric = proto.parse::<u8>().is_ok();
    if !is_port_proto && !is_no_port_proto && !is_numeric {
        return false;
    }
    match port_part {
        None => true,
        Some(p) if p.is_empty() => false,
        Some(p) => (is_port_proto || is_numeric) && validate_port_spec(p),
    }
}

fn validate_protocol_entries(entries: &[String]) -> bool {
    entries.iter().all(|e| validate_protocol_entry(e))
}

impl AddFirewallDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, platform: String, form_data: FirewallRule, edit_idx: Option<usize>) {
        self.platform = platform;
        self.src_ranges_str = form_data.source_ranges.join(", ");
        self.dest_ranges_str = form_data.dest_ranges.join(", ");
        self.allowed_str = form_data.allowed.join(", ");
        self.denied_str = form_data.denied.join(", ");
        self.src_tags_str = form_data.source_tags.join(", ");
        self.src_svc_str = form_data.source_service_accounts.join(", ");
        self.target_tags_str = form_data.target_tags.join(", ");
        self.target_svc_str = form_data.target_service_accounts.join(", ");
        self.priority_str = form_data.priority.to_string();
        self.form_data = form_data;
        self.edit_idx = edit_idx;
        self.save_in_progress = false;
        self.save_error = None;
        self.name_error = false;
        self.network_error = false;
        self.direction_error = false;
        self.allowed_denied_error = false;
        self.allowed_format_error = false;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.platform.clear();
        self.form_data = FirewallRule::default();
        self.edit_idx = None;
        self.save_in_progress = false;
        self.save_error = None;
        self.name_error = false;
        self.network_error = false;
        self.direction_error = false;
        self.allowed_denied_error = false;
        self.src_ranges_str.clear();
        self.dest_ranges_str.clear();
        self.allowed_str.clear();
        self.denied_str.clear();
        self.src_tags_str.clear();
        self.src_svc_str.clear();
        self.target_tags_str.clear();
        self.target_svc_str.clear();
        self.priority_str.clear();
    }

    pub fn show(&mut self, ctx: &egui::Context) -> AddFirewallAction {
        if !self.open {
            return AddFirewallAction::None;
        }

        let is_edit = self.edit_idx.is_some();
        let confirmed = std::cell::Cell::new(false);
        let cancelled = std::cell::Cell::new(false);

        let title: String = if is_edit {
            tr!("platform-firewall-edit-title")
        } else {
            tr!("firewall-add-dialog-title")
        };

        let window_width = ctx.viewport_rect().width();

        dialog("add_firewall_dialog", &title, &mut self.open)
            .min_width(600.0)
            .max_width((window_width * 0.8).min(600.0))
            .scrollable(true)
            .content(|ui, open| {
                ui.heading(&title);
                ui.add_space(12.0);

                if self.save_in_progress {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add(linear_progress());
                        ui.label(if is_edit {
                            tr!("platform-firewall-updating")
                        } else {
                            tr!("platform-firewall-creating")
                        });
                    });
                    ui.add_space(8.0);
                }

                if let Some(ref error_msg) = self.save_error {
                    ui.add_space(8.0);
                    ui.label(format!("Error: {}", error_msg));
                    ui.add_space(8.0);
                }

                if ui
                    .add(
                        MaterialInput::filled(&mut self.form_data.name)
                            .label(tr!("platform-firewall-field-name"))
                            .helper_text(tr!("platform-firewall-field-name-hint"))
                            .is_error(self.name_error)
                            .error_text(tr!("platform-firewall-field-name-error")),
                    )
                    .changed()
                {
                    self.name_error = false;
                }

                if ui
                    .add(
                        MaterialInput::filled(&mut self.form_data.network)
                            .label(tr!("platform-firewall-field-network"))
                            .helper_text(tr!("platform-firewall-field-network-hint"))
                            .is_error(self.network_error)
                            .error_text(tr!("platform-firewall-field-network-error")),
                    )
                    .changed()
                {
                    self.network_error = false;
                }

                if ui
                    .add(
                        MaterialInput::filled(&mut self.form_data.direction)
                            .label(tr!("platform-firewall-field-direction"))
                            .helper_text(tr!("platform-firewall-field-direction-hint"))
                            .is_error(self.direction_error)
                            .error_text(tr!("platform-firewall-field-direction-error")),
                    )
                    .changed()
                {
                    self.direction_error = false;
                }

                ui.add(
                    MaterialInput::filled(&mut self.priority_str)
                        .label(tr!("platform-firewall-field-priority")),
                );

                ui.add(
                    MaterialInput::filled(&mut self.src_ranges_str)
                        .label(tr!("platform-firewall-field-src-ranges")),
                );

                ui.add(
                    MaterialInput::filled(&mut self.dest_ranges_str)
                        .label(tr!("platform-firewall-field-dest-ranges")),
                );

                let allowed_has_error = self.allowed_denied_error || self.allowed_format_error;
                let allowed_error_msg = if self.allowed_format_error {
                    tr!("platform-firewall-field-allowed-format-error")
                } else {
                    tr!("platform-firewall-field-allowed-error")
                };
                if ui
                    .add(
                        MaterialInput::filled(&mut self.allowed_str)
                            .label(tr!("platform-firewall-field-allowed"))
                            .helper_text(tr!("platform-firewall-field-allowed-hint"))
                            .is_error(allowed_has_error)
                            .error_text(allowed_error_msg),
                    )
                    .changed()
                {
                    self.allowed_denied_error = false;
                    self.allowed_format_error = false;
                }

                if ui
                    .add(
                        MaterialInput::filled(&mut self.denied_str)
                            .label(tr!("platform-firewall-field-denied"))
                            .helper_text(tr!("platform-firewall-field-denied-hint"))
                            .is_error(self.allowed_denied_error || self.allowed_format_error),
                    )
                    .changed()
                {
                    self.allowed_denied_error = false;
                    self.allowed_format_error = false;
                }

                ui.add(
                    MaterialInput::filled(&mut self.src_tags_str)
                        .label(tr!("platform-firewall-field-src-tags")),
                );

                ui.add(
                    MaterialInput::filled(&mut self.src_svc_str)
                        .label(tr!("platform-firewall-field-src-svc")),
                );

                ui.add(
                    MaterialInput::filled(&mut self.target_tags_str)
                        .label(tr!("platform-firewall-field-target-tags")),
                );

                ui.add(
                    MaterialInput::filled(&mut self.target_svc_str)
                        .label(tr!("platform-firewall-field-target-svc")),
                );

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button_text = if is_edit {
                        tr!("save")
                    } else {
                        tr!("button-create")
                    };
                    let save_button =
                        MaterialButton::filled(button_text).enabled(!self.save_in_progress);
                    if ui.add(save_button).clicked() {
                        // Parse string inputs into form_data
                        if let Ok(val) = self.priority_str.parse::<u32>() {
                            self.form_data.priority = val;
                        }
                        self.form_data.source_ranges = self
                            .src_ranges_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.dest_ranges = self
                            .dest_ranges_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.allowed = self
                            .allowed_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.denied = self
                            .denied_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.source_tags = self
                            .src_tags_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.source_service_accounts = self
                            .src_svc_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.target_tags = self
                            .target_tags_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        self.form_data.target_service_accounts = self
                            .target_svc_str
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();

                        // Validate — write to struct so errors persist next frame
                        let name_valid = !self.form_data.name.trim().is_empty();
                        let network_valid = !self.form_data.network.trim().is_empty();
                        let direction_valid = self.form_data.direction == "INGRESS"
                            || self.form_data.direction == "EGRESS";
                        let allowed_denied_valid =
                            !self.form_data.allowed.is_empty() || !self.form_data.denied.is_empty();

                        let proto_format_valid = validate_protocol_entries(&self.form_data.allowed)
                            && validate_protocol_entries(&self.form_data.denied);

                        self.name_error = !name_valid;
                        self.network_error = !network_valid;
                        self.direction_error = !direction_valid;
                        self.allowed_denied_error = !allowed_denied_valid;
                        self.allowed_format_error = !proto_format_valid;

                        if name_valid
                            && network_valid
                            && direction_valid
                            && allowed_denied_valid
                            && proto_format_valid
                        {
                            confirmed.set(true);
                        }
                    }
                    if ui.add(MaterialButton::outlined(tr!("cancel"))).clicked() {
                        cancelled.set(true);
                        *open = false;
                    }
                });
            })
            .show(ctx);

        if confirmed.get() {
            let result = AddFirewallAction::Save {
                rule_data: self.form_data.clone(),
                edit_idx: self.edit_idx,
            };
            // Don't close yet - wait for save completion event
            result
        } else if cancelled.get() {
            self.close();
            AddFirewallAction::Cancel
        } else if !self.open {
            self.close();
            AddFirewallAction::Cancel
        } else {
            AddFirewallAction::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_tabs::platform::FirewallRule;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_validate_protocol_entries_empty_slice_valid() {
        assert!(validate_protocol_entries(&[]));
    }

    #[test]
    fn test_validate_protocol_entries_protocol_only_valid() {
        assert!(validate_protocol_entries(&strs(&["icmp"])));
        assert!(validate_protocol_entries(&strs(&["tcp"])));
        assert!(validate_protocol_entries(&strs(&["udp"])));
    }

    #[test]
    fn test_validate_protocol_entries_protocol_port_valid() {
        assert!(validate_protocol_entries(&strs(&["tcp:22"])));
        assert!(validate_protocol_entries(&strs(&["udp:53"])));
        assert!(validate_protocol_entries(&strs(&["tcp:0"])));
        assert!(validate_protocol_entries(&strs(&["tcp:65535"])));
    }

    #[test]
    fn test_validate_protocol_entries_mixed_valid() {
        assert!(validate_protocol_entries(&strs(&[
            "tcp:22", "udp:53", "icmp"
        ])));
    }

    #[test]
    fn test_validate_protocol_entries_empty_port_invalid() {
        assert!(!validate_protocol_entries(&strs(&["tcp:"])));
        assert!(!validate_protocol_entries(&strs(&["udp:"])));
    }

    #[test]
    fn test_validate_protocol_entries_whitespace_port_invalid() {
        assert!(!validate_protocol_entries(&strs(&["tcp: "])));
        assert!(!validate_protocol_entries(&strs(&["tcp:  "])));
    }

    #[test]
    fn test_validate_protocol_entries_one_bad_invalidates_all() {
        assert!(!validate_protocol_entries(&strs(&["tcp:22", "tcp:"])));
        assert!(!validate_protocol_entries(&strs(&["icmp", "udp:"])));
    }

    #[test]
    fn test_validate_protocol_entries_all_valid() {
        assert!(validate_protocol_entries(&strs(&["all"])));
        assert!(validate_protocol_entries(&strs(&["esp"])));
        assert!(validate_protocol_entries(&strs(&["ah"])));
        assert!(validate_protocol_entries(&strs(&["sctp"])));
        assert!(validate_protocol_entries(&strs(&["ipip"])));
    }

    #[test]
    fn test_validate_protocol_entries_iana_numeric_valid() {
        assert!(validate_protocol_entries(&strs(&["1"]))); // ICMP
        assert!(validate_protocol_entries(&strs(&["6"]))); // TCP
        assert!(validate_protocol_entries(&strs(&["17"]))); // UDP
        assert!(validate_protocol_entries(&strs(&["255"]))); // max
        assert!(validate_protocol_entries(&strs(&["0"]))); // min
    }

    #[test]
    fn test_validate_protocol_entries_port_range_valid() {
        assert!(validate_protocol_entries(&strs(&["tcp:80-443"])));
        assert!(validate_protocol_entries(&strs(&["udp:67-69"])));
        assert!(validate_protocol_entries(&strs(&["tcp:0-65535"])));
    }

    #[test]
    fn test_validate_protocol_entries_numeric_with_port_valid() {
        assert!(validate_protocol_entries(&strs(&["6:80"])));
        assert!(validate_protocol_entries(&strs(&["17:53"])));
    }

    #[test]
    fn test_validate_protocol_entries_unknown_protocol_invalid() {
        assert!(!validate_protocol_entries(&strs(&["badproto"])));
        assert!(!validate_protocol_entries(&strs(&["http"])));
        assert!(!validate_protocol_entries(&strs(&["256"]))); // out of IANA range
    }

    #[test]
    fn test_validate_protocol_entries_port_on_no_port_protocol_invalid() {
        assert!(!validate_protocol_entries(&strs(&["icmp:80"])));
        assert!(!validate_protocol_entries(&strs(&["esp:443"])));
        assert!(!validate_protocol_entries(&strs(&["all:80"])));
    }

    #[test]
    fn test_validate_protocol_entries_invalid_port_numbers() {
        assert!(!validate_protocol_entries(&strs(&["tcp:65536"]))); // out of range
        assert!(!validate_protocol_entries(&strs(&["tcp:abc"]))); // non-numeric
        assert!(!validate_protocol_entries(&strs(&["tcp:443-80"]))); // reversed range
    }

    #[test]
    fn test_validate_protocol_entries_case_insensitive() {
        assert!(validate_protocol_entries(&strs(&["TCP:22"])));
        assert!(validate_protocol_entries(&strs(&["ICMP"])));
        assert!(validate_protocol_entries(&strs(&["Udp:53"])));
    }

    #[test]
    fn test_edit_firewall_fields_populated() {
        let mut dlg = AddFirewallDialog::default();
        let rule = FirewallRule {
            name: "allow-ssh".to_string(),
            network: "default".to_string(),
            direction: "INGRESS".to_string(),
            priority: 500,
            source_ranges: vec!["10.0.0.1/32".to_string(), "10.0.0.2/32".to_string()],
            allowed: vec!["tcp:22".to_string()],
            ..Default::default()
        };
        dlg.open("my-platform".to_string(), rule, Some(2));
        assert_eq!(dlg.form_data.name, "allow-ssh");
        assert_eq!(dlg.priority_str, "500");
        assert_eq!(dlg.src_ranges_str, "10.0.0.1/32, 10.0.0.2/32");
        assert_eq!(dlg.allowed_str, "tcp:22");
        assert_eq!(dlg.edit_idx, Some(2));
    }
}
