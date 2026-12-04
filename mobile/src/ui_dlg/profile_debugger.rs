//! Profile debugger dialog

pub use super::profile_debugger_stt::*;
use diesel::prelude::*;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::dialog;
use std::cell::Cell;

impl DlgDbDebugger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.open = true;
        self.data_loaded = false;
        self.config_loaded = false;
        self.keyring_loaded = false;
        self.error_message = None;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Reset key sequence (called on timeout)
    pub fn reset_sequence(&mut self) {
        self.key_sequence_count = 0;
        self.last_key_time = 0.0;
    }

    /// Load table list from database
    /// ponytail: Only show tables we actually support
    pub fn load_tables(&mut self, conn: &mut SqliteConnection) {
        // Hardcode supported tables instead of querying - simpler and avoids errors
        self.table_names = vec![
            "authenticated_devices".to_string(),
            "crypt_keys".to_string(),
            "sessions".to_string(),
            "sites".to_string(),
            "operations_log".to_string(),
            "audit_log".to_string(),
        ];

        if !self.table_names.is_empty() && self.selected_table.is_empty() {
            self.selected_table = self.table_names[0].clone();
        }
        self.error_message = None;
    }

    /// Load data from selected table using existing model functions
    /// ponytail: Reuse existing list_* functions from models - no new code needed
    pub fn load_table_data(&mut self, conn: &mut SqliteConnection) {
        if self.selected_table.is_empty() {
            return;
        }

        // Call existing model functions based on table name
        let result = match self.selected_table.as_str() {
            "authenticated_devices" => self.load_device_data(conn),
            "crypt_keys" => self.load_crypt_data(conn),
            "sessions" => self.load_session_data(conn),
            "sites" => self.load_site_data(conn),
            "operations_log" => self.load_opslog_data(conn),
            "audit_log" => self.load_audit_data(conn),
            "dns_records" => self.load_dns_data(conn),
            _ => {
                self.error_message = Some(format!("Unknown table: {}", self.selected_table));
                return;
            }
        };

        match result {
            Ok((cols, rows)) => {
                self.column_names = cols;
                self.table_data = rows;
                self.data_loaded = true;
                self.error_message = None;
            }
            Err(e) => {
                self.error_message = Some(e);
                self.table_data = vec![];
            }
        }
    }

    fn load_device_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::device;
        let devices = device::list_authenticated_devices(conn)
            .map_err(|e| format!("Failed to load devices: {}", e))?;

        let cols = vec![
            "device_id".to_string(),
            "public_key".to_string(),
            "session_id".to_string(),
            "authenticated_at".to_string(),
            "last_seen".to_string(),
        ];
        let rows = devices
            .into_iter()
            .map(|d| {
                vec![
                    d.device_id,
                    d.public_key,
                    d.session_id,
                    d.authenticated_at.to_string(),
                    d.last_seen.to_string(),
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_crypt_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::crypt;
        let keys = crypt::list_device_keys(conn)
            .map_err(|e| format!("Failed to load crypt keys: {}", e))?;

        let cols = vec![
            "device_id".to_string(),
            "private_key".to_string(),
            "public_key".to_string(),
            "created_at".to_string(),
        ];
        let rows = keys
            .into_iter()
            .map(|k| {
                vec![
                    k.device_id,
                    format!("{:?}", k.private_key),
                    format!("{:?}", k.public_key),
                    k.created_at.to_string(),
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_session_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::session;
        // Show sessions active in last 24 hours
        let sessions = session::list_active_sessions(conn, 24 * 3600)
            .map_err(|e| format!("Failed to load sessions: {}", e))?;

        let cols = vec![
            "session_id".to_string(),
            "domain".to_string(),
            "session_type".to_string(),
            "connected_at".to_string(),
            "last_seen".to_string(),
            "request_count".to_string(),
        ];
        let rows = sessions
            .into_iter()
            .map(|s| {
                vec![
                    s.session_id,
                    s.domain,
                    s.session_type,
                    s.connected_at.to_string(),
                    s.last_seen.to_string(),
                    s.request_count.to_string(),
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_site_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::site;
        let sites = site::list_sites(conn).map_err(|e| format!("Failed to load sites: {}", e))?;

        let cols = vec![
            "domain".to_string(),
            "public_key".to_string(),
            "status".to_string(),
            "last_seen".to_string(),
            "created_at".to_string(),
        ];
        let rows = sites
            .into_iter()
            .map(|s| {
                vec![
                    s.domain,
                    s.public_key,
                    s.status,
                    s.last_seen.map(|t| t.to_string()).unwrap_or_default(),
                    s.created_at.to_string(),
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_opslog_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::opslog;
        let logs = opslog::list_all(conn, 1000)
            .map_err(|e| format!("Failed to load operations: {}", e))?;

        let cols = vec![
            "id".to_string(),
            "operation_type".to_string(),
            "status".to_string(),
            "project_id".to_string(),
            "started_at".to_string(),
        ];
        let rows = logs
            .into_iter()
            .map(|op| {
                vec![
                    op.id.to_string(),
                    op.operation_type,
                    op.status,
                    op.project_id,
                    op.started_at.to_string(),
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_audit_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::storage::models::audit;
        let audits = audit::list_recent(conn, 1000)
            .map_err(|e| format!("Failed to load audit logs: {}", e))?;

        let cols = vec![
            "id".to_string(),
            "timestamp".to_string(),
            "actor_id".to_string(),
            "action".to_string(),
            "object".to_string(),
            "outcome".to_string(),
        ];
        let rows = audits
            .into_iter()
            .map(|a| {
                vec![
                    a.id.to_string(),
                    a.timestamp.to_string(),
                    a.actor_id,
                    a.action,
                    a.object,
                    a.outcome,
                ]
            })
            .collect();

        Ok((cols, rows))
    }

    fn load_dns_data(
        &self,
        conn: &mut SqliteConnection,
    ) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
        use crate::calc::dns::RecordType;
        use crate::storage::models::dns;
        // Get all A records as a sample (DNS cache is per-domain and type)
        // ponytail: Just show empty result - DNS cache needs specific domain
        let cols = vec![
            "domain".to_string(),
            "record_type".to_string(),
            "value".to_string(),
            "ttl".to_string(),
        ];
        let rows = vec![]; // Empty - DNS cache requires specific lookups

        Ok((cols, rows))
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        profile: Option<&crate::calc::profile::ProfileContext>,
        conn: Option<&mut SqliteConnection>,
        kdbx: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) {
        if !self.open {
            return;
        }

        let close_clicked = Cell::new(false);
        let mut open = true;

        let window_width = ctx.viewport_rect().width();
        let window_height = ctx.viewport_rect().height();

        let target_height = window_height * 0.75;

        dialog(
            "profile_debugger_window",
            "🔍 Profile Debugger (Hidden)",
            &mut open,
        )
        .min_width(500.0)
        .max_width(window_width - 80.0)
        .max_height(window_height * 0.8)
        .scrollable(false)
        .content(|ui, _open| {
            ui.label("⚠️ Hidden debug tool — Ctrl+Shift+D ×3 to open");
            ui.separator();

            // Tab bar
            use crate::ui_dlg::profile_debugger_stt::ProfileDebugTab;
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        self.active_tab == ProfileDebugTab::Config,
                        "📄 config.yml",
                    )
                    .clicked()
                {
                    self.active_tab = ProfileDebugTab::Config;
                }
                if ui
                    .selectable_label(
                        self.active_tab == ProfileDebugTab::Keyring,
                        "🔐 key.kdbx",
                    )
                    .clicked()
                {
                    self.active_tab = ProfileDebugTab::Keyring;
                    self.keyring_loaded = false;
                }
                if ui
                    .selectable_label(
                        self.active_tab == ProfileDebugTab::Database,
                        "🗄 data.db",
                    )
                    .clicked()
                {
                    self.active_tab = ProfileDebugTab::Database;
                }
            });
            ui.separator();

            match self.active_tab {
                ProfileDebugTab::Config => {
                    self.show_config_tab(ui, profile, target_height);
                }
                ProfileDebugTab::Keyring => {
                    self.show_keyring_tab(ui, kdbx, target_height);
                }
                ProfileDebugTab::Database => {
                    self.show_database_tab(ui, conn, target_height);
                }
            }
        })
        .primary_action(&tr!("close"), || {
            close_clicked.set(true);
        })
        .show(ctx);

        if !open || close_clicked.get() {
            self.close();
        }
    }

    fn show_config_tab(
        &mut self,
        ui: &mut egui::Ui,
        profile: Option<&crate::calc::profile::ProfileContext>,
        min_height: f32,
    ) {
        if !self.config_loaded {
            self.config_text = match profile {
                Some(p) => std::fs::read_to_string(&p.config_file)
                    .unwrap_or_else(|e| format!("// Error reading config: {}", e)),
                None => "// No profile loaded".to_string(),
            };
            self.config_loaded = true;
        }

        egui::ScrollArea::both()
            .min_scrolled_height(min_height)
            .max_height(ui.available_height().max(min_height))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::TextEdit::multiline(&mut self.config_text)
                        .font(egui::TextStyle::Monospace)
                        .code_editor()
                        .lock_focus(true)
                        .desired_width(f32::INFINITY),
                );
            });
    }

    fn show_keyring_tab(
        &mut self,
        ui: &mut egui::Ui,
        kdbx: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
        min_height: f32,
    ) {
        if !self.keyring_loaded {
            self.keyring_entries = match kdbx {
                Some(handle) => crate::calc::keyring::list_keys_from_handle(handle)
                    .unwrap_or_default(),
                None => vec![],
            };
            self.keyring_loaded = true;
        }

        if kdbx.is_none() {
            ui.label("❌ No keyring open (no profile loaded)");
            return;
        }

        ui.label(format!("{} entries", self.keyring_entries.len()));
        ui.add_space(4.0);

        egui::ScrollArea::both()
            .min_scrolled_height(min_height)
            .max_height(ui.available_height().max(min_height))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Grid::new("keyring_grid")
                    .striped(true)
                    .num_columns(4)
                    .min_col_width(80.0)
                    .show(ui, |ui| {
                        ui.strong("Domain");
                        ui.strong("Username");
                        ui.strong("SSH Key");
                        ui.strong("Notes");
                        ui.end_row();

                        for entry in &self.keyring_entries {
                            ui.label(&entry.domain);
                            ui.label(&entry.username);
                            ui.label(if entry.ssh_key.is_some() { "✓" } else { "—" });
                            ui.label(entry.notes.as_deref().unwrap_or("—"));
                            ui.end_row();
                        }
                    });
            });
    }

    fn show_database_tab(
        &mut self,
        ui: &mut egui::Ui,
        conn: Option<&mut SqliteConnection>,
        min_height: f32,
    ) {
        if let Some(err) = &self.error_message {
            ui.colored_label(
                egui_material3::theme::get_global_color("error"),
                format!("Error: {}", err),
            );
            ui.separator();
        }

        if let Some(conn) = conn {
            if self.table_names.is_empty() {
                self.load_tables(conn);
            }

            ui.horizontal(|ui| {
                ui.label("Table:");

                let prev_table = self.selected_table.clone();
                egui::ComboBox::from_id_salt("table_selector")
                    .selected_text(&self.selected_table)
                    .show_ui(ui, |ui| {
                        for table in &self.table_names {
                            ui.selectable_value(&mut self.selected_table, table.clone(), table);
                        }
                    });

                if prev_table != self.selected_table {
                    self.data_loaded = false;
                }

                if ui.button("🔄 Reload").clicked() {
                    self.data_loaded = false;
                }
            });

            ui.separator();

            if !self.data_loaded && !self.selected_table.is_empty() {
                self.load_table_data(conn);
            }

            if self.data_loaded {
                ui.label(format!(
                    "{} rows — {}",
                    self.table_data.len(),
                    self.selected_table
                ));

                egui::ScrollArea::both()
                    .min_scrolled_height(min_height)
                    .max_height(ui.available_height().max(min_height))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if self.table_data.is_empty() {
                            ui.label("No data in table");
                        } else {
                            egui::Grid::new("db_table_grid")
                                .striped(true)
                                .show(ui, |ui| {
                                    for col in &self.column_names {
                                        ui.strong(col);
                                    }
                                    ui.end_row();
                                    for row in &self.table_data {
                                        for cell in row {
                                            ui.label(cell);
                                        }
                                        ui.end_row();
                                    }
                                });
                        }
                    });
            }
        } else {
            ui.label("❌ No database connection (no profile loaded)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let dlg = DlgDbDebugger::new();
        assert!(!dlg.open);
    }

    #[test]
    fn test_open_close() {
        let mut dlg = DlgDbDebugger::new();
        assert!(!dlg.open);

        dlg.open();
        assert!(dlg.open);

        dlg.close();
        assert!(!dlg.open);
    }

    #[test]
    fn test_reset_sequence() {
        let mut dlg = DlgDbDebugger::new();
        dlg.key_sequence_count = 3;
        dlg.last_key_time = 100.0;

        dlg.reset_sequence();
        assert_eq!(dlg.key_sequence_count, 0);
        assert_eq!(dlg.last_key_time, 0.0);
    }
}
