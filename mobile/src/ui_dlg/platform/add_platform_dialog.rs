pub use super::add_platform_dialog_stt::*;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{dialog::DialogType, MaterialButton, MaterialDialog};
use std::cell::Cell;

impl AddPlatformDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, platform_type: String) {
        self.open = true;
        self.platform_type = platform_type;
        self.reauth_mode = false;
        self.existing_project_id.clear();
        self.needs_step_reset = true;
    }

    pub fn open_reauth(&mut self, existing_project_id: String, existing_email: Option<String>) {
        self.open = true;
        self.reauth_mode = true;
        self.existing_project_id = existing_project_id;
        self.existing_email = existing_email;
        self.oauth_account_mismatch = None;
        self.needs_step_reset = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.oauth_url = None;
        self.oauth_result = None;
        self.oauth_promise = None;
        self.connected_email = None;
        self.project_list.clear();
        self.selected_project = None;
        self.create_new = false;
        self.new_project_id.clear();
        self.reauth_mode = false;
        self.existing_project_id.clear();
        self.existing_email = None;
        self.oauth_account_mismatch = None;
    }

    pub fn show(&mut self, ctx: &egui::Context) -> AddPlatformAction {
        if !self.open {
            return AddPlatformAction::None;
        }

        let connect_clicked = Cell::new(false);
        let finish_clicked = Cell::new(false);

        let title = if self.reauth_mode {
            tr!("reauth-platform-title")
        } else {
            tr!("add-platform-title")
        };

        let wizard_id = egui::Id::new("add_platform_wizard");
        if self.needs_step_reset {
            ctx.data_mut(|d| d.insert_temp(wizard_id.with("step"), 0usize));
            self.needs_step_reset = false;
        }
        let current_step: usize = ctx.data(|d| d.get_temp(wizard_id.with("step")).unwrap_or(0));

        let can_next = if self.reauth_mode {
            match current_step {
                0 => self.connected_email.is_some(),
                _ => true,
            }
        } else {
            match current_step {
                1 => self.connected_email.is_some(),
                2 => self.selected_project.is_some() || !self.new_project_id.is_empty(),
                _ => true,
            }
        };

        // Clone read-only values so they can be captured by multiple closures
        // without conflicting with the mutable field captures below.
        let connected_email = self.connected_email.clone();
        let oauth_waiting = self.oauth_promise.is_some();
        let oauth_url = self.oauth_url.clone();
        let existing_project_id = self.existing_project_id.clone();
        let project_count = self.project_list.len();

        let step_count = if self.reauth_mode { 2usize } else { 3usize };
        let is_last_step = current_step + 1 >= step_count;
        let step_key = wizard_id.with("step");
        let ctx_next = ctx.clone();

        let mut open = self.open;

        let mut dialog = MaterialDialog::new(wizard_id, title, &mut open)
            .dialog_type(DialogType::Form)
            .content(|ui, _open| {
                if self.reauth_mode {
                    match current_step {
                        0 => render_connect_step(
                            ui,
                            &connected_email,
                            oauth_waiting,
                            &oauth_url,
                            &connect_clicked,
                        ),
                        _ => {
                            if let Some(email) = &connected_email {
                                ui.colored_label(
                                    egui::Color32::from_rgb(76, 175, 80),
                                    format!("Connected as: {}", email),
                                );
                                ui.add_space(8.0);
                            }
                            ui.label(format!("Project: {}", existing_project_id));
                        }
                    }
                } else {
                    match current_step {
                        0 => {
                            ui.label(tr!("platform-add-configure"));
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(tr!("platform-add-type"));
                                egui::ComboBox::from_id_salt("platform_type_combo")
                                    .selected_text(&self.platform_type)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.platform_type,
                                            "gcp".to_string(),
                                            "GCP (Google Cloud Platform)",
                                        );
                                    });
                            });
                        }
                        1 => render_connect_step(
                            ui,
                            &connected_email,
                            oauth_waiting,
                            &oauth_url,
                            &connect_clicked,
                        ),
                        _ => {
                            ui.label(tr!("platform-add-project"));
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut self.create_new, false, "Select Existing");
                                ui.radio_value(&mut self.create_new, true, "Create New");
                            });
                            ui.add_space(8.0);
                            if self.create_new {
                                ui.label(tr!("platform-add-project-id"));
                                ui.add_space(4.0);
                                ui.text_edit_singleline(&mut self.new_project_id);
                                ui.add_space(4.0);
                                ui.colored_label(
                                    egui_material3::theme::get_global_color("onSurfaceVariant"),
                                    "Project ID must be 6-30 characters, lowercase letters, digits, hyphens",
                                );
                            } else {
                                ui.label(format!("Select Project ({} available):", project_count));
                                ui.add_space(4.0);
                                egui::ScrollArea::vertical()
                                    .max_height(200.0)
                                    .show(ui, |ui| {
                                        for (idx, (project_id, project_name)) in
                                            self.project_list.iter().enumerate()
                                        {
                                            let is_selected = self.selected_project == Some(idx);
                                            if ui
                                                .selectable_label(
                                                    is_selected,
                                                    format!("{} ({})", project_name, project_id),
                                                )
                                                .clicked()
                                            {
                                                self.selected_project = Some(idx);
                                            }
                                        }
                                    });
                            }
                        }
                    }
                }
            });

        let close_clicked = Cell::new(false);
        if current_step == 0 {
            dialog = dialog.text_action(&tr!("close"), || close_clicked.set(true));
        } else {
            let ctx_back = ctx.clone();
            dialog = dialog.text_action("Back", move || {
                ctx_back.data_mut(|d| {
                    let s: usize = d.get_temp(step_key).unwrap_or(0);
                    if s > 0 {
                        d.insert_temp(step_key, s - 1);
                    }
                });
            });
        }

        if is_last_step {
            dialog = dialog.filled_action("Finish", || finish_clicked.set(true));
        } else if can_next {
            dialog = dialog.filled_action("Next", move || {
                ctx_next.data_mut(|d| {
                    let s: usize = d.get_temp(step_key).unwrap_or(0);
                    d.insert_temp(step_key, s + 1);
                });
            });
        } else {
            dialog = dialog.filled_tonal_action("Next", || {});
        }

        dialog.show(ctx);
        self.open = open;

        if close_clicked.get() {
            self.close();
            return AddPlatformAction::Cancel;
        }

        if connect_clicked.get() {
            return AddPlatformAction::Connect;
        }

        if finish_clicked.get() {
            if let Some(oauth_result) = self.oauth_result.clone() {
                let project_id = if self.reauth_mode {
                    self.existing_project_id.clone()
                } else if self.create_new {
                    self.new_project_id.clone()
                } else if let Some(idx) = self.selected_project {
                    self.project_list
                        .get(idx)
                        .map(|(id, _)| id.clone())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                let platform_type = self.platform_type.clone();
                self.close();
                return AddPlatformAction::Add {
                    platform_type,
                    project_id,
                    oauth_result,
                };
            }
        }

        if !self.open {
            self.close();
            return AddPlatformAction::Cancel;
        }

        AddPlatformAction::None
    }
}

fn render_connect_step(
    ui: &mut egui::Ui,
    connected_email: &Option<String>,
    oauth_waiting: bool,
    oauth_url: &Option<String>,
    connect_clicked: &Cell<bool>,
) {
    if let Some(email) = connected_email {
        ui.colored_label(
            egui::Color32::from_rgb(76, 175, 80),
            format!("Connected as: {}", email),
        );
    } else if oauth_waiting {
        ui.spinner();
        ui.label(tr!("platform-add-oauth-waiting"));
        ui.label(tr!("platform-add-oauth-complete"));
    } else {
        ui.label("OAuth connection required");
        ui.add_space(4.0);
        if ui
            .add(MaterialButton::outlined(tr!("platform-add-oauth-connect")))
            .clicked()
        {
            connect_clicked.set(true);
        }
        if let Some(url) = oauth_url {
            ui.add_space(8.0);
            ui.label(tr!("platform-add-oauth-url"));
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height(60.0)
                .show(ui, |ui| {
                    ui.monospace(url);
                });
        }
    }
}
