pub use super::seller_info_dialog_stt::*;

use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, MaterialButton};
use std::cell::Cell;

impl SellerInfoDialog {
    pub fn show(&mut self, ctx: &egui::Context) -> SellerInfoAction {
        if !self.open {
            return SellerInfoAction::None;
        }

        let title = if self.edit_id.is_some() {
            tr!("edit-seller-info-title")
        } else {
            tr!("add-seller-info-title")
        };

        let save_clicked = Cell::new(false);
        let cancel_clicked = Cell::new(false);

        // Snapshot immutable state for closure
        let error = self.error.clone();
        let available_domains = self.available_domains.clone();
        let mut selected_domain_idx = self.selected_domain_idx;

        // Mutable form fields: use Cells for interior mutability
        let business_name = Cell::new(self.business_name.clone());
        let representative = Cell::new(self.representative.clone());
        let business_registration_no = Cell::new(self.business_registration_no.clone());
        let business_phone = Cell::new(self.business_phone.clone());
        let business_address = Cell::new(self.business_address.clone());
        let remote_sales_reg_no = Cell::new(self.remote_sales_reg_no.clone());
        let business_email = Cell::new(self.business_email.clone());

        dialog("seller_info_dialog", &title, &mut self.open)
            .min_width(400.0)
            .content(|ui, _open| {
                egui::Grid::new("seller_info_form")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(tr!("seller-business-name"));
                        let mut v = business_name.take();
                        ui.text_edit_singleline(&mut v);
                        business_name.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-representative"));
                        let mut v = representative.take();
                        ui.text_edit_singleline(&mut v);
                        representative.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-reg-no"));
                        let mut v = business_registration_no.take();
                        ui.text_edit_singleline(&mut v);
                        business_registration_no.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-phone"));
                        let mut v = business_phone.take();
                        ui.text_edit_singleline(&mut v);
                        business_phone.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-address"));
                        let mut v = business_address.take();
                        ui.text_edit_singleline(&mut v);
                        business_address.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-remote-sales-reg"));
                        let mut v = remote_sales_reg_no.take();
                        ui.text_edit_singleline(&mut v);
                        remote_sales_reg_no.set(v);
                        ui.end_row();

                        ui.label(tr!("seller-email"));
                        let mut v = business_email.take();
                        ui.text_edit_singleline(&mut v);
                        business_email.set(v);
                        ui.end_row();

                        if !available_domains.is_empty() {
                            ui.label(tr!("seller-domain"));
                            egui::ComboBox::from_id_salt("seller_domain_select")
                                .selected_text(
                                    selected_domain_idx
                                        .map(|i| available_domains[i].as_str())
                                        .unwrap_or("— none —"),
                                )
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(selected_domain_idx.is_none(), "— none —")
                                        .clicked()
                                    {
                                        selected_domain_idx = None;
                                    }
                                    for (i, domain) in available_domains.iter().enumerate() {
                                        if ui
                                            .selectable_label(
                                                selected_domain_idx == Some(i),
                                                domain,
                                            )
                                            .clicked()
                                        {
                                            selected_domain_idx = Some(i);
                                        }
                                    }
                                });
                            ui.end_row();
                        }
                    });

                if let Some(err) = &error {
                    ui.colored_label(egui::Color32::RED, err);
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(MaterialButton::text(tr!("cancel"))).clicked() {
                        cancel_clicked.set(true);
                    }
                    if ui.add(MaterialButton::filled(tr!("save"))).clicked() {
                        save_clicked.set(true);
                    }
                });
            })
            .show(ctx);

        // Write back form fields
        self.business_name = business_name.into_inner();
        self.representative = representative.into_inner();
        self.business_registration_no = business_registration_no.into_inner();
        self.business_phone = business_phone.into_inner();
        self.business_address = business_address.into_inner();
        self.remote_sales_reg_no = remote_sales_reg_no.into_inner();
        self.business_email = business_email.into_inner();
        self.selected_domain_idx = selected_domain_idx;

        if cancel_clicked.get() {
            self.close();
            return SellerInfoAction::Cancel;
        }

        if save_clicked.get() {
            if self.business_name.trim().is_empty()
                || self.representative.trim().is_empty()
                || self.business_registration_no.trim().is_empty()
            {
                self.error = Some(tr!("seller-required-fields-error"));
                return SellerInfoAction::None;
            }

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            let id = self
                .edit_id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

            let config = crate::config::SellerInfoConfig {
                id,
                business_name: self.business_name.trim().to_string(),
                representative: self.representative.trim().to_string(),
                business_phone: self.business_phone.trim().to_string(),
                business_registration_no: self.business_registration_no.trim().to_string(),
                business_address: self.business_address.trim().to_string(),
                remote_sales_reg_no: self.remote_sales_reg_no.trim().to_string(),
                business_email: self.business_email.trim().to_string(),
                created_at: if self.edit_id.is_some() { 0 } else { now },
                updated_at: now,
            };

            let domain = self
                .selected_domain_idx
                .map(|i| self.available_domains[i].clone());

            self.close();
            return SellerInfoAction::Save { config, domain };
        }

        SellerInfoAction::None
    }
}
