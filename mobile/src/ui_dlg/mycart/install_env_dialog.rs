pub use super::install_env_dialog_stt::*;

use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, MaterialButton};
use std::cell::Cell;

impl InstallEnvDialog {
    pub fn show(&mut self, ctx: &egui::Context) -> InstallEnvAction {
        if !self.open {
            return InstallEnvAction::None;
        }

        let title = tr!("install-env-title", {site: &self.site_address});

        let apply_clicked = Cell::new(false);
        let cancel_clicked = Cell::new(false);

        // Snapshot state for the closure (can't borrow self inside content)
        let available_domains = self.available_domains.clone();
        let available_sellers = self.available_sellers.clone();
        let mut selected_domain_idx = self.selected_domain_idx;
        let mut selected_seller_idx = self.selected_seller_idx;
        let env_fields_snapshot: Vec<(String, String, bool)> = self
            .env_fields
            .iter()
            .map(|f| (f.key.clone(), f.value.clone(), f.enabled))
            .collect();
        let error = self.error.clone();
        let success = self.success;
        let applying = self.applying;

        dialog("install_env_dialog", &title, &mut self.open)
            .min_width(400.0)
            .content(|ui, _open| {
                egui::Grid::new("install_env_selectors")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(tr!("env-domain"));
                        egui::ComboBox::from_id_salt("env_domain_select")
                            .selected_text(
                                selected_domain_idx
                                    .map(|i| available_domains[i].as_str())
                                    .unwrap_or("— select —"),
                            )
                            .show_ui(ui, |ui| {
                                for (i, d) in available_domains.iter().enumerate() {
                                    if ui
                                        .selectable_label(selected_domain_idx == Some(i), d)
                                        .clicked()
                                    {
                                        selected_domain_idx = Some(i);
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label(tr!("env-seller"));
                        egui::ComboBox::from_id_salt("env_seller_select")
                            .selected_text(
                                selected_seller_idx
                                    .map(|i| available_sellers[i].1.as_str())
                                    .unwrap_or("— select —"),
                            )
                            .show_ui(ui, |ui| {
                                for (i, (_, name)) in available_sellers.iter().enumerate() {
                                    if ui
                                        .selectable_label(selected_seller_idx == Some(i), name)
                                        .clicked()
                                    {
                                        selected_seller_idx = Some(i);
                                    }
                                }
                            });
                        ui.end_row();
                    });

                if !env_fields_snapshot.is_empty() {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(tr!("env-fields-heading")).strong());
                    ui.add_space(4.0);

                    egui::ScrollArea::vertical()
                        .max_height(300.0)
                        .show(ui, |ui| {
                            for (key, _val, enabled) in &env_fields_snapshot {
                                if !enabled {
                                    continue;
                                }
                                ui.label(key);
                            }
                        });
                }

                if let Some(err) = &error {
                    ui.add_space(4.0);
                    ui.colored_label(egui::Color32::RED, err);
                }
                if success {
                    ui.add_space(4.0);
                    ui.colored_label(egui::Color32::GREEN, tr!("env-applied-ok"));
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(MaterialButton::text(tr!("cancel"))).clicked() {
                        cancel_clicked.set(true);
                    }
                    let label = if applying {
                        tr!("applying")
                    } else {
                        tr!("apply")
                    };
                    if ui.add(MaterialButton::filled(label)).clicked() && !applying {
                        apply_clicked.set(true);
                    }
                });
            })
            .show(ctx);

        // Write back combo selections
        self.selected_domain_idx = selected_domain_idx;
        self.selected_seller_idx = selected_seller_idx;

        if cancel_clicked.get() {
            self.close();
            return InstallEnvAction::Cancel;
        }

        if apply_clicked.get() {
            if self.selected_domain_idx.is_none() || self.selected_seller_idx.is_none() {
                self.error = Some(tr!("env-select-required"));
                return InstallEnvAction::None;
            }

            let domain = self.available_domains[self.selected_domain_idx.unwrap()].clone();
            let (seller_id, seller_name) =
                self.available_sellers[self.selected_seller_idx.unwrap()].clone();

            Self::set_env_field(&mut self.env_fields, "SITE_DOMAIN", &domain);
            Self::set_env_field(&mut self.env_fields, "SELLER_ID", &seller_id);
            Self::set_env_field(&mut self.env_fields, "SELLER_NAME", &seller_name);

            let env_content = crate::calc::env_parser::generate_env_file(&self.env_fields);
            self.applying = true;
            self.error = None;
            return InstallEnvAction::Apply {
                site_address: self.site_address.clone(),
                env_content,
            };
        }

        InstallEnvAction::None
    }

    fn set_env_field(fields: &mut Vec<crate::calc::env_parser::EnvField>, key: &str, value: &str) {
        if let Some(f) = fields.iter_mut().find(|f| f.key == key) {
            f.value = value.to_string();
            f.enabled = true;
        } else {
            fields.push(crate::calc::env_parser::EnvField::new(key, value));
        }
    }
}
