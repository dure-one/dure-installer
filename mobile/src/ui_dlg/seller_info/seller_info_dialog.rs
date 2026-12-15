pub use super::seller_info_dialog_stt::*;

use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, select, MaterialButton, MaterialInput, SelectVariant};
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

        let error = self.error.clone();
        let available_domains = self.available_domains.clone();

        // Convert to select space: 0 = "none", i+1 = domain[i]
        let domain_select = Cell::new(Some(
            self.selected_domain_idx.map(|i| i + 1).unwrap_or(0),
        ));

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
                let mut v = business_name.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-business-name")));
                business_name.set(v);
                ui.add_space(8.0);

                let mut v = representative.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-representative")));
                representative.set(v);
                ui.add_space(8.0);

                let mut v = business_registration_no.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-reg-no")));
                business_registration_no.set(v);
                ui.add_space(8.0);

                let mut v = business_phone.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-phone")));
                business_phone.set(v);
                ui.add_space(8.0);

                let mut v = business_address.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-address")));
                business_address.set(v);
                ui.add_space(8.0);

                let mut v = remote_sales_reg_no.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-remote-sales-reg")));
                remote_sales_reg_no.set(v);
                ui.add_space(8.0);

                let mut v = business_email.take();
                ui.add(MaterialInput::outlined(&mut v).label(tr!("seller-email")));
                business_email.set(v);

                if !available_domains.is_empty() {
                    ui.add_space(8.0);
                    let mut v = domain_select.get();
                    let w = ui.available_width();
                    let mut sel = select(&mut v)
                        .variant(SelectVariant::Outlined)
                        .label(tr!("seller-domain"))
                        .width(w)
                        .option(0, "— none —");
                    for (i, domain) in available_domains.iter().enumerate() {
                        sel = sel.option(i + 1, domain.as_str());
                    }
                    ui.add(sel);
                    domain_select.set(v);
                }

                if let Some(err) = &error {
                    ui.add_space(4.0);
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

        self.business_name = business_name.into_inner();
        self.representative = representative.into_inner();
        self.business_registration_no = business_registration_no.into_inner();
        self.business_phone = business_phone.into_inner();
        self.business_address = business_address.into_inner();
        self.remote_sales_reg_no = remote_sales_reg_no.into_inner();
        self.business_email = business_email.into_inner();
        self.selected_domain_idx = domain_select.get().and_then(|i| {
            if i == 0 {
                None
            } else {
                Some(i - 1)
            }
        });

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
