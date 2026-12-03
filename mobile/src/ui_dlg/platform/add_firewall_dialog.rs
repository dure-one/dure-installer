pub use super::add_firewall_dialog_stt::*;
use crate::ui_tabs::platform::FirewallRule;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, linear_progress, MaterialButton, MaterialInput};
use std::cell::Cell;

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
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.platform.clear();
        self.form_data = FirewallRule::default();
        self.edit_idx = None;
        self.save_in_progress = false;
        self.save_error = None;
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
        let confirmed = Cell::new(false);
        let cancelled = Cell::new(false);

        // Validation error states
        let name_error = Cell::new(false);
        let network_error = Cell::new(false);
        let direction_error = Cell::new(false);
        let allowed_denied_error = Cell::new(false);

        let title = if is_edit {
            "Edit Firewall Rule"
        } else {
            &tr!("firewall-add-dialog-title")
        };

        let window_width = ctx.viewport_rect().width();

        dialog("add_firewall_dialog", title, &mut self.open)
            .min_width(600.0)
            .max_width((window_width * 0.8).min(600.0))
            .scrollable(true)
            .content(|ui, open| {
                ui.heading(title);
                ui.add_space(12.0);

                if self.save_in_progress {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add(linear_progress());
                        ui.label(if is_edit {
                            "Updating firewall rule..."
                        } else {
                            "Creating firewall rule..."
                        });
                    });
                    ui.add_space(8.0);
                }

                if let Some(ref error_msg) = self.save_error {
                    ui.add_space(8.0);
                    ui.label(format!("Error: {}", error_msg));
                    ui.add_space(8.0);
                }

                ui.add(
                    MaterialInput::filled(&mut self.form_data.name)
                        .label("Name (e.g., allow-ssh-from-office)")
                        .is_error(name_error.get())
                        .error_text("Name is required"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.form_data.network)
                        .label("Network (e.g., default)")
                        .is_error(network_error.get())
                        .error_text("Network is required"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.form_data.direction)
                        .label("Direction (INGRESS or EGRESS)")
                        .is_error(direction_error.get())
                        .error_text("Must be INGRESS or EGRESS"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.priority_str)
                        .label("Priority (e.g., 1000 - lower = higher priority)"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.src_ranges_str)
                        .label("Source IP Ranges (e.g., 203.0.113.0/24, 198.51.100.42/32)"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.dest_ranges_str)
                        .label("Destination Ranges (e.g., 0.0.0.0/0)"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.allowed_str)
                        .label("Allowed Protocols (e.g., tcp:22, tcp:80, tcp:443, icmp)")
                        .is_error(allowed_denied_error.get())
                        .error_text("Either allowed or denied rules required"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.denied_str)
                        .label("Denied Protocols (e.g., tcp:23 - optional)")
                        .is_error(allowed_denied_error.get()),
                );

                ui.add(
                    MaterialInput::filled(&mut self.src_tags_str)
                        .label("Source Tags (e.g., web-server, api-backend)"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.src_svc_str).label(
                        "Source Service Account (e.g., app@project.iam.gserviceaccount.com)",
                    ),
                );

                ui.add(
                    MaterialInput::filled(&mut self.target_tags_str)
                        .label("Target Tags (e.g., http-server, https-server)"),
                );

                ui.add(
                    MaterialInput::filled(&mut self.target_svc_str)
                        .label("Target Service Account (e.g., vm@project.iam.gserviceaccount.com)"),
                );

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button_text = if is_edit { "Save" } else { "Create" };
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

                        // Validate
                        let name_valid = !self.form_data.name.trim().is_empty();
                        let network_valid = !self.form_data.network.trim().is_empty();
                        let direction_valid = self.form_data.direction == "INGRESS"
                            || self.form_data.direction == "EGRESS";
                        let allowed_denied_valid = !self.form_data.allowed.is_empty()
                            || !self.form_data.denied.is_empty();

                        name_error.set(!name_valid);
                        network_error.set(!network_valid);
                        direction_error.set(!direction_valid);
                        allowed_denied_error.set(!allowed_denied_valid);

                        if name_valid && network_valid && direction_valid && allowed_denied_valid {
                            confirmed.set(true);
                        }
                    }
                    if ui.add(MaterialButton::outlined("Cancel")).clicked() {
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
