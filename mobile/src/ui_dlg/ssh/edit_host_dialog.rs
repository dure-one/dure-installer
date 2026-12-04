pub use super::edit_host_dialog_stt::*;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog, MaterialInput};
use std::cell::Cell;

const IMPORT_KEY_SENTINEL: &str = "$import";

impl EditHostDialog {
    pub fn new() -> Self {
        Self {
            port: "22".to_string(),
            ..Default::default()
        }
    }

    pub fn open(
        &mut self,
        original_host: String,
        host: String,
        port: u16,
        password: Option<String>,
        keyring_domain: Option<String>,
    ) {
        self.original_host = original_host;
        self.host = host;
        self.port = port.to_string();
        self.use_password = password.is_some();
        self.password = password.unwrap_or_default();
        self.use_private_key = keyring_domain.is_some();
        self.selected_key_domain = keyring_domain.unwrap_or_default();
        self.available_key_domains.clear();
        self.domains_loaded = false;
        self.import_error = None;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.original_host.clear();
        self.host.clear();
        self.port = "22".to_string();
        self.use_password = false;
        self.password.clear();
        self.use_private_key = false;
        self.selected_key_domain.clear();
        self.available_key_domains.clear();
        self.domains_loaded = false;
        self.import_error = None;
        #[cfg(feature = "gui")]
        {
            self.file_dialog = None;
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        kdbx: Option<&crate::calc::keyring::DatabaseHandle>,
    ) -> EditHostAction {
        if !self.open {
            return EditHostAction::None;
        }

        let save_requested = Cell::new(false);
        let cancel_requested = Cell::new(false);

        let window_width = ctx.viewport_rect().width();
        let window_height = ctx.viewport_rect().height();

        // Load domains once per dialog open
        if self.use_private_key && !self.domains_loaded {
            if let Some(handle) = kdbx {
                self.available_key_domains =
                    crate::calc::keyring::list_keys_from_handle(handle)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|e| e.domain)
                        .collect();
                // Ensure current domain is in the list
                if !self.selected_key_domain.is_empty()
                    && !self.available_key_domains.contains(&self.selected_key_domain)
                {
                    self.available_key_domains
                        .insert(0, self.selected_key_domain.clone());
                }
            }
            self.domains_loaded = true;
        }

        dialog(
            "edit_ssh_host_dialog",
            &tr!("ssh-dialog-edit-title"),
            &mut self.open,
        )
        .min_width(350.0)
        .max_width(window_width - 120.0)
        .max_height(window_height - 120.0)
        .scrollable(true)
        .content(|ui, _open| {
            ui.label(tr!("ssh-dialog-edit-heading"));
            ui.add_space(8.0);

            ui.add(
                MaterialInput::outlined(&mut self.host).label(&tr!("ssh-dialog-add-host-label")),
            );
            ui.add_space(8.0);

            ui.add(
                MaterialInput::outlined(&mut self.port).label(&tr!("ssh-dialog-add-port-label")),
            );
            ui.add_space(8.0);

            ui.checkbox(&mut self.use_password, &tr!("ssh-dialog-add-use-password"));
            if self.use_password {
                ui.add(
                    MaterialInput::outlined(&mut self.password)
                        .label(&tr!("ssh-dialog-add-password-label"))
                        .password(true),
                );
            }
            ui.add_space(8.0);

            let prev_use_key = self.use_private_key;
            ui.checkbox(&mut self.use_private_key, &tr!("ssh-dialog-add-use-key"));
            if self.use_private_key && !prev_use_key {
                self.domains_loaded = false;
            }

            if self.use_private_key {
                if let Some(err) = &self.import_error.clone() {
                    ui.colored_label(egui::Color32::RED, err);
                }

                let selected_label = if self.selected_key_domain.is_empty() {
                    "— select key —".to_string()
                } else {
                    self.selected_key_domain.clone()
                };

                egui::ComboBox::from_id_salt("edit_ssh_key_combo")
                    .selected_text(&selected_label)
                    .width(ui.available_width() - 8.0)
                    .show_ui(ui, |ui| {
                        for domain in &self.available_key_domains.clone() {
                            ui.selectable_value(
                                &mut self.selected_key_domain,
                                domain.clone(),
                                domain,
                            );
                        }
                        if ui
                            .selectable_value(
                                &mut self.selected_key_domain,
                                IMPORT_KEY_SENTINEL.to_string(),
                                "📂 Import key...",
                            )
                            .clicked()
                        {
                            #[cfg(feature = "gui")]
                            self.file_dialog
                                .get_or_insert_with(egui_file_dialog::FileDialog::new)
                                .pick_file();
                        }
                    });

                #[cfg(feature = "gui")]
                if let Some(ref mut fd) = self.file_dialog {
                    fd.update(ctx);
                    if let Some(path) = fd.take_picked() {
                        match std::fs::read(&path) {
                            Ok(key_bytes) => {
                                let domain = format!("ssh.{}", self.host);
                                if let Some(handle) = kdbx {
                                    // Try update first (replace), then insert if new
                                    let result = crate::calc::keyring::update_key_to_handle(
                                        handle,
                                        &domain,
                                        "ssh",
                                        "",
                                        Some(&key_bytes),
                                        None,
                                    )
                                    .or_else(|_| {
                                        crate::calc::keyring::add_key_to_handle(
                                            handle,
                                            &domain,
                                            "ssh",
                                            "",
                                            Some(&key_bytes),
                                            None,
                                        )
                                    });
                                    match result {
                                        Ok(_) => {
                                            if !self.available_key_domains.contains(&domain) {
                                                self.available_key_domains.push(domain.clone());
                                            }
                                            self.selected_key_domain = domain;
                                            self.import_error = None;
                                        }
                                        Err(e) => {
                                            self.import_error =
                                                Some(format!("Failed to save key: {}", e));
                                            self.selected_key_domain.clear();
                                        }
                                    }
                                } else {
                                    self.import_error =
                                        Some("No profile open — open a profile first.".to_string());
                                    self.selected_key_domain.clear();
                                }
                            }
                            Err(e) => {
                                self.import_error = Some(format!("Failed to read file: {}", e));
                                self.selected_key_domain.clear();
                            }
                        }
                        self.file_dialog = None;
                    }
                }
            }
        })
        .action(tr!("button-cancel"), || {
            cancel_requested.set(true);
        })
        .primary_action(tr!("button-save"), || {
            save_requested.set(true);
        })
        .show(ctx);

        if save_requested.get() {
            let keyring_domain = if self.use_private_key
                && !self.selected_key_domain.is_empty()
                && self.selected_key_domain != IMPORT_KEY_SENTINEL
            {
                Some(self.selected_key_domain.clone())
            } else {
                None
            };
            let result = EditHostAction::Save {
                original_host: self.original_host.clone(),
                host: self.host.clone(),
                port: self.port.clone(),
                use_password: self.use_password,
                password: self.password.clone(),
                use_private_key: self.use_private_key,
                keyring_domain,
            };
            self.close();
            result
        } else if cancel_requested.get() || !self.open {
            self.close();
            EditHostAction::Cancel
        } else {
            EditHostAction::None
        }
    }
}
