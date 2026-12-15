//! Seller Info tab — business/legal identity management

use crate::{dure_error, dure_info};
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{data_table, MaterialButton};

use crate::config::SellerInfoConfig;
use crate::ui_dlg::seller_info::{SellerInfoAction, SellerInfoDialog};
use std::collections::HashMap;

#[cfg(not(target_arch = "wasm32"))]
use crate::calc::profile::ProfileContext;
#[cfg(not(target_arch = "wasm32"))]
use crate::config::AppConfig;

const BUTTON_VERTICAL_SPACING: f32 = 4.0;
const BUTTON_HORIZONTAL_SPACING: f32 = 4.0;

#[derive(Debug, Clone)]
enum SellerAction {
    Edit(String),   // seller id
    Delete(String), // seller id
}

/// Seller info tab state
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default)]
pub struct SellerInfoTab {
    #[cfg_attr(feature = "serde", serde(skip))]
    rows: Vec<SellerInfoConfig>,
    #[cfg_attr(feature = "serde", serde(skip))]
    loaded: bool,
    #[cfg_attr(feature = "serde", serde(skip))]
    seller_dialog: SellerInfoDialog,
    #[cfg_attr(feature = "serde", serde(skip))]
    delete_confirm_id: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip))]
    load_error: Option<String>,
    /// seller_id → domain name
    #[cfg_attr(feature = "serde", serde(skip))]
    domain_map: HashMap<String, String>,
}

impl SellerInfoTab {
    pub fn reset_loaded(&mut self) {
        self.loaded = false;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        profile: Option<&ProfileContext>,
        _viewmodel: Option<&mut crate::viewmodel::ViewModel>,
    ) {
        let profile = match profile {
            Some(p) => p,
            None => {
                ui.centered_and_justified(|ui| {
                    ui.label(tr!("no-profile-selected"));
                });
                return;
            }
        };

        let config_path = profile.config_file.clone();

        if !self.loaded {
            let config = AppConfig::load_or_default(&config_path);
            self.rows = config.seller_infos.clone();
            self.domain_map = config
                .dns_domains
                .iter()
                .filter_map(|d| {
                    d.seller_info_id
                        .as_ref()
                        .map(|id| (id.clone(), d.domain.clone()))
                })
                .collect();
            self.loaded = true;
        }

        // --- Toolbar ---
        ui.horizontal(|ui| {
            if ui.add(MaterialButton::filled(tr!("add-seller"))).clicked() {
                let config = AppConfig::load_or_default(&config_path);
                let domains: Vec<String> = config
                    .dns_domains
                    .iter()
                    .map(|d| d.domain.clone())
                    .collect();
                self.seller_dialog.open_add(domains);
            }
        });

        ui.add_space(8.0);

        if let Some(err) = &self.load_error {
            ui.colored_label(egui::Color32::RED, err);
            ui.add_space(4.0);
        }

        // --- Data table ---
        if self.rows.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(tr!("no-sellers"));
            });
        } else {
            let table_id = egui::Id::new("seller_info_table");
            let available_width = ui.available_width();
            let actions_width = 120.0_f32;
            let col_width = ((available_width - actions_width) / 4.0).max(80.0);

            let mut table = data_table()
                .id(table_id)
                .allow_selection(false)
                .allow_drawer(false)
                .min_row_height(48.0)
                .column(&tr!("col-business-name"), col_width, false)
                .column(&tr!("col-representative"), col_width, false)
                .column(&tr!("col-reg-no"), col_width, false)
                .column(&tr!("col-domain"), col_width, false)
                .column(&tr!("col-operations"), actions_width, false);

            for row in self.rows.iter() {
                let id = row.id.clone();
                let business_name = row.business_name.clone();
                let representative = row.representative.clone();
                let reg_no = row.business_registration_no.clone();
                let domain = self.domain_map.get(&row.id).cloned().unwrap_or_default();
                let id_for_edit = id.clone();
                let id_for_delete = id.clone();

                table = table.row(move |r| {
                    r.cell_widget(move |ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(&business_name);
                        });
                    })
                    .cell_widget(move |ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(&representative);
                        });
                    })
                    .cell_widget(move |ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(&reg_no);
                        });
                    })
                    .cell_widget(move |ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.label(&domain);
                        });
                    })
                    .cell_widget(move |ui| {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = BUTTON_HORIZONTAL_SPACING;
                            if ui.add(MaterialButton::text(tr!("edit")).small()).clicked() {
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new("seller_pending_action"),
                                        SellerAction::Edit(id_for_edit.clone()),
                                    );
                                });
                            }
                            if ui
                                .add(MaterialButton::text(tr!("delete")).small())
                                .clicked()
                            {
                                ui.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new("seller_pending_action"),
                                        SellerAction::Delete(id_for_delete.clone()),
                                    );
                                });
                            }
                        });
                    })
                });
            }

            egui::ScrollArea::vertical()
                .id_salt("seller_info_vscroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    table.show(ui);
                });

            // Handle pending action
            if let Some(action) =
                ui.data(|d| d.get_temp::<SellerAction>(egui::Id::new("seller_pending_action")))
            {
                ui.data_mut(|d| d.remove::<SellerAction>(egui::Id::new("seller_pending_action")));
                match action {
                    SellerAction::Edit(id) => {
                        if let Some(seller) = self.rows.iter().find(|s| s.id == id).cloned() {
                            let config = AppConfig::load_or_default(&config_path);
                            let domains: Vec<String> = config
                                .dns_domains
                                .iter()
                                .map(|d| d.domain.clone())
                                .collect();
                            let linked = config
                                .dns_domains
                                .iter()
                                .find(|d| d.seller_info_id.as_deref() == Some(&seller.id))
                                .map(|d| d.domain.clone());
                            self.seller_dialog
                                .open_edit(&seller, domains, linked.as_deref());
                        }
                    }
                    SellerAction::Delete(id) => {
                        let config = AppConfig::load_or_default(&config_path);
                        let linked = config
                            .dns_domains
                            .iter()
                            .any(|d| d.seller_info_id.as_deref() == Some(&id));
                        if linked {
                            self.load_error = Some(tr!("seller-delete-linked"));
                        } else {
                            self.delete_confirm_id = Some(id);
                        }
                    }
                }
            }
        }

        // --- Delete confirm window ---
        if let Some(del_id) = self.delete_confirm_id.clone() {
            egui::Window::new(tr!("confirm-delete"))
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label(tr!("confirm-delete-seller"));
                    ui.horizontal(|ui| {
                        if ui.add(MaterialButton::text(tr!("cancel"))).clicked() {
                            self.delete_confirm_id = None;
                        }
                        if ui.add(MaterialButton::filled(tr!("delete"))).clicked() {
                            self.apply_delete(&del_id, &config_path);
                            self.delete_confirm_id = None;
                        }
                    });
                });
        }

        // --- Dialog ---
        match self.seller_dialog.show(ui.ctx()) {
            SellerInfoAction::Save {
                config: new_seller,
                domain,
            } => {
                self.apply_save(new_seller, domain, &config_path);
            }
            SellerInfoAction::Cancel | SellerInfoAction::None => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_save(
        &mut self,
        new_seller: SellerInfoConfig,
        domain: Option<String>,
        config_path: &std::path::PathBuf,
    ) {
        let mut config = AppConfig::load_or_default(config_path);

        if let Some(existing) = config
            .seller_infos
            .iter_mut()
            .find(|s| s.id == new_seller.id)
        {
            let created_at = existing.created_at;
            *existing = new_seller.clone();
            existing.created_at = created_at;
        } else {
            config.seller_infos.push(new_seller.clone());
        }

        // Update domain linkage: clear old link, set new one
        for d in config.dns_domains.iter_mut() {
            if d.seller_info_id.as_deref() == Some(&new_seller.id) {
                d.seller_info_id = None;
            }
        }
        if let Some(domain_name) = &domain {
            if let Some(d) = config
                .dns_domains
                .iter_mut()
                .find(|d| &d.domain == domain_name)
            {
                d.seller_info_id = Some(new_seller.id.clone());
            }
        }

        if let Err(e) = config.save(config_path) {
            dure_error!("Failed to save seller info: {}", e);
            self.load_error = Some(format!("Save failed: {e}"));
        } else {
            dure_info!("Seller info saved: {}", new_seller.business_name);
            self.rows = config.seller_infos;
            self.domain_map = config
                .dns_domains
                .iter()
                .filter_map(|d| {
                    d.seller_info_id
                        .as_ref()
                        .map(|id| (id.clone(), d.domain.clone()))
                })
                .collect();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_delete(&mut self, id: &str, config_path: &std::path::PathBuf) {
        let mut config = AppConfig::load_or_default(config_path);
        config.seller_infos.retain(|s| s.id != id);
        if let Err(e) = config.save(config_path) {
            dure_error!("Failed to delete seller info: {}", e);
            self.load_error = Some(format!("Delete failed: {e}"));
        } else {
            self.rows.retain(|s| s.id != id);
        }
    }
}
