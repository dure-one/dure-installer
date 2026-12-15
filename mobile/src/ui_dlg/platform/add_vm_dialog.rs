//! Add VM Dialog
//!
//! 3-step dialog for GCP Compute Engine VM creation:
//! 1. Configure Server (region, machine type, etc.)
//! 2. Create Server (VM instance creation)
//! 3. Complete (show connection info)
//!
//! # Operation Logging Integration
//!
//! The platform tab should monitor the dialog state and create/update operation logs:
//!
//! ```rust,ignore
//! // In platform tab update loop:
//! if dialog.is_creating_vm() && dialog.get_operation_log_id().is_none() {
//!     // Create operation log when VM creation starts
//!     let log = NewOperationLog::new(dialog.get_project_id(), "create_vm", "gcp");
//!     let log_id = create_log(conn, log)?;
//!     dialog.set_operation_log_id(log_id);
//! }
//!
//! // Check for completion
//! if dialog.vm_creation_completed() {
//!     if let Some(log_id) = dialog.get_operation_log_id() {
//!         update_log_status(conn, log_id, OperationStatus::Success, None)?;
//!     }
//! }
//!
//! // Check for failure
//! if let Some(error) = dialog.vm_creation_failed() {
//!     if let Some(log_id) = dialog.get_operation_log_id() {
//!         update_log_status(conn, log_id, OperationStatus::Failed, Some(error))?;
//!     }
//! }
//!
//! // Check if refresh needed
//! if dialog.needs_refresh() {
//!     // Trigger platform refresh to load new VM info
//!     refresh_platform_status();
//!     dialog.reset_refresh_flag();
//! }
//! ```

use crate::{dure_info, dure_warn};
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{
    dialog::DialogType, tokens::ColorRole, MaterialButton, MaterialDialog, MaterialTheme,
};
use poll_promise::Promise;
use serde::{Deserialize, Serialize};

use crate::api::gcp::compute::{Image, InstanceRequest, Metadata, MetadataItem};
use crate::api::gcp::oauth::OAuthResult;
use crate::api::gcp::GcpRestClient;
use crate::calc::gcp::{get_common_machine_types, Instance, MachineType, Region};
use crate::calc::keyring;
use crate::config::AppConfig;

#[cfg(not(target_arch = "wasm32"))]
use base64::Engine;

/// External IP option for VM creation
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq, Default)]
enum IpOption {
    #[default]
    Ephemeral,
    Reserved(usize), // Index into available_reserved_ips
}

/// Add VM dialog state machine
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub enum DialogState {
    ConfigureServer,
    CreatingServer,
    Complete,
    Error(String),
}

/// Add VM Dialog — 3-step GCP VM creation
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AddVmDialog {
    /// Current dialog state
    state: DialogState,

    /// Platform name (from parent)
    platform_name: String,

    /// OAuth result
    #[cfg_attr(feature = "serde", serde(skip))]
    oauth_result: Option<OAuthResult>,

    /// Selected project ID
    selected_project_id: String,

    /// Selected region
    selected_region: String,

    /// Selected zone
    selected_zone: String,

    /// Selected machine type
    selected_machine_type: String,

    /// Instance name
    instance_name: String,

    /// Created instance
    #[cfg_attr(feature = "serde", serde(skip))]
    created_instance: Option<Instance>,

    /// Available regions (cached)
    #[cfg_attr(feature = "serde", serde(skip))]
    available_regions: Vec<Region>,

    /// Available machine types (cached)
    #[cfg_attr(feature = "serde", serde(skip))]
    available_machine_types: Vec<MachineType>,

    /// Create promise (for async VM creation)
    #[cfg_attr(feature = "serde", serde(skip))]
    create_promise: Option<Promise<Result<Instance, String>>>,

    /// Progress messages
    #[cfg_attr(feature = "serde", serde(skip))]
    progress_log: Vec<String>,

    /// Show dialog
    show: bool,

    /// Selected source image (self_link URL)
    selected_image: String,

    /// Disk size in GB (user input as string)
    disk_size_gb: String,

    /// Optional swap size in GB (empty = automatic)
    swap_size_gb: String,

    /// Available images (cached after successful load)
    #[cfg_attr(feature = "serde", serde(skip))]
    available_images: Vec<Image>,

    /// Image loading promise
    #[cfg_attr(feature = "serde", serde(skip))]
    image_promise: Option<Promise<Result<Vec<Image>, String>>>,

    /// Retry count for image loading (max 3)
    image_retry_count: u32,

    /// Operation log ID for tracking create_vm operation
    #[cfg_attr(feature = "serde", serde(skip))]
    operation_log_id: Option<i64>,

    /// Flag indicating VM creation completed successfully (triggers refresh)
    #[cfg_attr(feature = "serde", serde(skip))]
    needs_refresh: bool,

    /// Flag to track if operation log has been updated (prevents repeated updates)
    #[cfg_attr(feature = "serde", serde(skip))]
    operation_log_updated: bool,

    /// Reserved IP selection
    #[cfg_attr(feature = "serde", serde(skip))]
    available_reserved_ips: Vec<crate::api::gcp::Address>,
    #[cfg_attr(feature = "serde", serde(skip))]
    selected_ip_option: IpOption,
    #[cfg_attr(feature = "serde", serde(skip))]
    last_fetched_region: Option<String>,

    /// Profile's keyring database handle
    #[cfg_attr(feature = "serde", serde(skip))]
    profile_kdbx_handle: Option<std::sync::Arc<keyring::DatabaseHandle>>,

    /// Profile config file path (used to save VMs/SSH hosts to the right profile)
    #[cfg_attr(feature = "serde", serde(skip))]
    profile_config_path: Option<std::path::PathBuf>,
}

impl Default for AddVmDialog {
    fn default() -> Self {
        // Generate default project ID with timestamp
        let default_project_id = format!("dure-{}", chrono::Utc::now().format("%Y%m%d-%H%M%S"));

        Self {
            state: DialogState::ConfigureServer,
            platform_name: String::new(),
            oauth_result: None,
            selected_project_id: default_project_id,
            selected_region: "us-central1".to_string(),
            selected_zone: "us-central1-a".to_string(),
            selected_machine_type: "e2-micro".to_string(),
            instance_name: "dure-server".to_string(),
            created_instance: None,
            available_regions: Vec::new(),
            available_machine_types: get_common_machine_types(),
            create_promise: None,
            progress_log: Vec::new(),
            show: false,
            selected_image: "projects/debian-cloud/global/images/family/debian-13".to_string(),
            disk_size_gb: "10".to_string(),
            swap_size_gb: String::new(), // Empty = auto
            available_images: Vec::new(),
            image_promise: None,
            image_retry_count: 0,
            operation_log_id: None,
            needs_refresh: false,
            operation_log_updated: false,
            available_reserved_ips: Vec::new(),
            selected_ip_option: IpOption::Ephemeral,
            last_fetched_region: None,
            profile_kdbx_handle: None,
            profile_config_path: None,
        }
    }
}

impl AddVmDialog {
    /// Create new dialog for a platform
    pub fn new(platform_name: String) -> Self {
        Self {
            platform_name: platform_name.clone(),
            instance_name: format!("{}-server", platform_name.to_lowercase().replace(' ', "-")),
            ..Default::default()
        }
    }

    /// Create dialog with platform context (OAuth + project already known)
    pub fn with_platform_context(
        platform_name: String,
        project_id: String,
        oauth_result: OAuthResult,
    ) -> Self {
        Self {
            platform_name,
            selected_project_id: project_id,
            oauth_result: Some(oauth_result),
            state: DialogState::ConfigureServer,
            ..Default::default()
        }
    }

    /// Set profile keyring handle (must be called before VM creation)
    pub fn set_profile_keyring(&mut self, handle: std::sync::Arc<keyring::DatabaseHandle>) {
        self.profile_kdbx_handle = Some(handle);
    }

    /// Set profile config file path (must be called before VM creation)
    pub fn set_profile_config_path(&mut self, path: std::path::PathBuf) {
        self.profile_config_path = Some(path);
    }

    /// Show the dialog
    pub fn show(&mut self) {
        self.show = true;
        if self.available_regions.is_empty() {
            self.load_regions();
        }
        self.progress_log.clear();
    }

    /// Hide the dialog
    pub fn hide(&mut self) {
        self.show = false;
    }

    /// Check if dialog is visible
    pub fn is_visible(&self) -> bool {
        self.show
    }

    /// Set operation log ID (called by parent when operation log is created)
    pub fn set_operation_log_id(&mut self, id: i64) {
        self.operation_log_id = Some(id);
    }

    /// Get project ID for operation logging
    pub fn get_project_id(&self) -> &str {
        &self.selected_project_id
    }

    /// Check if refresh is needed after VM creation
    pub fn needs_refresh(&self) -> bool {
        self.needs_refresh
    }

    /// Reset refresh flag (called by parent after refresh)
    pub fn reset_refresh_flag(&mut self) {
        self.needs_refresh = false;
    }

    /// Get operation log ID if set
    pub fn get_operation_log_id(&self) -> Option<i64> {
        self.operation_log_id
    }

    /// Check if VM creation is in progress (for operation log tracking)
    pub fn is_creating_vm(&self) -> bool {
        matches!(self.state, DialogState::CreatingServer) && self.create_promise.is_some()
    }

    /// Check if VM creation just completed (state is Complete and operation log exists but not yet updated)
    pub fn vm_creation_completed(&self) -> bool {
        matches!(self.state, DialogState::Complete)
            && self.operation_log_id.is_some()
            && !self.operation_log_updated
    }

    /// Check if VM creation failed
    pub fn vm_creation_failed(&self) -> Option<String> {
        if let DialogState::Error(err) = &self.state {
            Some(err.clone())
        } else {
            None
        }
    }

    /// Mark operation log as updated (prevents repeated updates)
    pub fn mark_operation_log_updated(&mut self) {
        self.operation_log_updated = true;
    }

    fn state_step_index(&self) -> usize {
        match &self.state {
            DialogState::ConfigureServer => 0,
            DialogState::CreatingServer => 1,
            DialogState::Complete => 2,
            _ => 0,
        }
    }

    fn state_step_labels(&self) -> Vec<String> {
        vec![
            tr!("add-vm-step-configure"),
            tr!("add-vm-step-create"),
            tr!("add-vm-step-done"),
        ]
    }

    /// Render the dialog UI
    pub fn ui(&mut self, ctx: &egui::Context) {
        if !self.show {
            return;
        }

        // Copy bool so the closure can still capture &mut self.
        let mut open = self.show;
        let h = ctx.viewport_rect().height() * 0.8;
        let min_h = h * 0.6;
        let step_index = self.state_step_index();
        let step_labels = self.state_step_labels();

        MaterialDialog::new(
            egui::Id::new("add_vm_dialog"),
            tr!("add-vm-dialog-title"),
            &mut open,
        )
        .min_height(min_h)
        .max_height(h)
        .scrollable(true)
        .dialog_type(DialogType::Form)
        .content(|ui, _open| {
            // ── Step indicator ────────────────────
            let theme = MaterialTheme::of(ui.ctx());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, label) in step_labels.iter().enumerate() {
                    if i == step_index {
                        ui.add(MaterialButton::filled(label.as_str()));
                    } else {
                        ui.add(MaterialButton::text(label.as_str()));
                    }
                    if i + 1 < step_labels.len() {
                        ui.label(
                            egui::RichText::new("›")
                                .color(theme.color(ColorRole::OnSurfaceVariant)),
                        );
                    }
                }
            });
            ui.separator();

            // ── Current step body ───────────────────────────────────────
            match self.state.clone() {
                DialogState::ConfigureServer => self.render_configure_server(ui),
                DialogState::CreatingServer => self.render_creating_server(ui),
                DialogState::Complete => self.render_complete(ui),
                DialogState::Error(err) => self.render_error(ui, &err),
            }
        })
        .show(ctx);

        // X button close: apply only if dialog itself requested close.
        // Internal hide() calls set self.show directly — don't overwrite them.
        if !open {
            self.show = false;
        }
    }

    fn render_configure_server(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr!("add-vm-configure-heading"));
        ui.add_space(8.0);

        // Start image loading if not started
        if self.image_promise.is_none() && self.available_images.is_empty() {
            self.start_image_loading();
        }

        // Check promise result
        if let Some(promise) = &self.image_promise {
            if let Some(result) = promise.ready() {
                match result {
                    Ok(images) => {
                        self.available_images = images.clone();
                        self.image_promise = None;
                        // Auto-select latest image
                        if let Some(latest) = self.available_images.first() {
                            self.selected_image = latest.self_link.clone();
                        }
                    }
                    Err(_) if self.image_retry_count < 3 => {
                        // Retry with exponential backoff
                        self.image_retry_count += 1;
                        std::thread::sleep(std::time::Duration::from_secs(
                            2_u64.pow(self.image_retry_count),
                        ));
                        self.start_image_loading();
                    }
                    Err(_) => {
                        // Use fallback
                        self.available_images = get_fallback_images();
                        self.image_promise = None;
                    }
                }
            }
        }

        // Instance name with validation
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-instance-name"));
            ui.text_edit_singleline(&mut self.instance_name);

            // Show validation hint
            if !self.instance_name.is_empty() {
                let is_valid = self.validate_instance_name(&self.instance_name);
                if is_valid {
                    ui.label(tr!("add-vm-name-valid"));
                } else {
                    ui.colored_label(
                        egui_material3::theme::get_global_color("error"),
                        tr!("add-vm-name-invalid"),
                    );
                }
            }
        });

        ui.add_space(8.0);

        // Source Image selection
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-source-image"));
            let selected_display = if self.image_promise.is_some() {
                if self.image_retry_count > 0 {
                    format!("⏳ Retrying... ({}/3)", self.image_retry_count)
                } else {
                    tr!("add-vm-loading-images")
                }
            } else if let Some(img) = self
                .available_images
                .iter()
                .find(|img| img.self_link == self.selected_image)
            {
                img.display_name()
            } else {
                "Debian 13 (default)".to_string()
            };

            egui::ComboBox::from_id_salt("image_combo")
                .selected_text(&selected_display)
                .width(350.0)
                .show_ui(ui, |ui| {
                    for img in &self.available_images {
                        ui.selectable_value(
                            &mut self.selected_image,
                            img.self_link.clone(),
                            img.display_name(),
                        );
                    }
                });
        });

        ui.add_space(8.0);

        // Disk Size input
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-disk-size"));
            ui.add(egui::TextEdit::singleline(&mut self.disk_size_gb).desired_width(80.0));
            ui.colored_label(
                egui_material3::theme::get_global_color("onSurfaceVariant"),
                tr!("add-vm-disk-min"),
            );
        });

        // Validation
        if let Err(e) = validate_disk_size(&self.disk_size_gb) {
            ui.colored_label(
                egui_material3::theme::get_global_color("error"),
                format!(" {}", e),
            );
        }

        ui.add_space(8.0);

        // Swap size input (optional)
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-swap-size"));
            ui.add(
                egui::TextEdit::singleline(&mut self.swap_size_gb)
                    .desired_width(80.0)
                    .hint_text(tr!("add-vm-swap-auto-hint")),
            );
            ui.colored_label(
                egui_material3::theme::get_global_color("onSurfaceVariant"),
                tr!("add-vm-swap-hint"),
            );
        });

        // Validation
        if !self.swap_size_gb.is_empty() {
            if let Err(e) = validate_swap_size(&self.swap_size_gb) {
                ui.colored_label(
                    egui_material3::theme::get_global_color("error"),
                    format!(" {}", e),
                );
            }
        }

        ui.add_space(8.0);

        // Region selection
        let prev_region = self.selected_region.clone();
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-region"));
            // Find current region to show friendly name
            let selected_display = self
                .available_regions
                .iter()
                .find(|r| r.name == self.selected_region)
                .map(|r| format!("{} ({})", r.name, r.location))
                .unwrap_or_else(|| self.selected_region.clone());

            egui::ComboBox::from_id_salt("region_combo")
                .selected_text(&selected_display)
                .show_ui(ui, |ui| {
                    for region in &self.available_regions {
                        ui.selectable_value(
                            &mut self.selected_region,
                            region.name.clone(),
                            format!("{} ({})", region.name, region.location),
                        );
                    }
                });
        });

        // Reset zone if region changed
        if prev_region != self.selected_region {
            if let Some(region) = self
                .available_regions
                .iter()
                .find(|r| r.name == self.selected_region)
            {
                if let Some(first_zone) = region.zones.first() {
                    self.selected_zone = first_zone.clone();
                }
            }
        }

        // Zone selection (based on selected region)
        if let Some(region) = self
            .available_regions
            .iter()
            .find(|r| r.name == self.selected_region)
        {
            ui.horizontal(|ui| {
                ui.label(tr!("add-vm-zone"));
                egui::ComboBox::from_id_salt("zone_combo")
                    .selected_text(&self.selected_zone)
                    .show_ui(ui, |ui| {
                        for zone in &region.zones {
                            ui.selectable_value(&mut self.selected_zone, zone.clone(), zone);
                        }
                    });
            });
        }

        ui.add_space(8.0);

        // Machine type selection
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-machine-type"));
            egui::ComboBox::from_id_salt("machine_type_combo")
                .selected_text(&self.selected_machine_type)
                .show_ui(ui, |ui| {
                    for machine_type in &self.available_machine_types {
                        ui.selectable_value(
                            &mut self.selected_machine_type,
                            machine_type.name.clone(),
                            format!("{} - {}", machine_type.name, machine_type.description),
                        );
                    }
                });
        });

        ui.add_space(8.0);

        // Fetch reserved IPs when region is selected — once per region.
        // Set last_fetched_region on BOTH success and error so an empty list
        // or a failing API call doesn't refetch every frame.
        if let Some(selected_region) = self
            .available_regions
            .iter()
            .find(|r| r.name == self.selected_region)
        {
            if self.last_fetched_region.as_ref() != Some(&selected_region.name) {
                if let Some(oauth) = &self.oauth_result {
                    use crate::api::gcp::GcpRestClient;
                    let client = GcpRestClient::new(oauth.access_token.clone());

                    match client.list_addresses(&self.selected_project_id, &selected_region.name) {
                        Ok(addresses) => {
                            dure_info!(
                                "=== Fetched {} addresses for region {} ===",
                                addresses.len(),
                                selected_region.name
                            );
                            for addr in &addresses {
                                dure_info!(
                                    "  Address: {} = {} (status: {}, type: {})",
                                    addr.name,
                                    addr.address,
                                    addr.status,
                                    addr.address_type
                                );
                            }
                            self.available_reserved_ips = addresses
                                .into_iter()
                                .filter(|a| a.status == "RESERVED" && a.address_type == "EXTERNAL")
                                .collect();
                            dure_info!(
                                "  Filtered to {} RESERVED+EXTERNAL addresses",
                                self.available_reserved_ips.len()
                            );
                        }
                        Err(e) => {
                            dure_warn!(
                                "Failed to list reserved IPs for region {}: {}",
                                selected_region.name,
                                e
                            );
                            self.available_reserved_ips.clear();
                        }
                    }
                    // Mark region attempted regardless of outcome; prevents per-frame refetch.
                    self.last_fetched_region = Some(selected_region.name.clone());
                }
            }
        }

        // External IP selection
        ui.horizontal(|ui| {
            ui.label(tr!("add-vm-external-ip"));
            let ephemeral_label = tr!("add-vm-ip-ephemeral");
            egui::ComboBox::from_label("")
                .selected_text(match &self.selected_ip_option {
                    IpOption::Ephemeral => ephemeral_label.clone(),
                    IpOption::Reserved(idx) => {
                        if *idx < self.available_reserved_ips.len() {
                            let addr = &self.available_reserved_ips[*idx];
                            format!("Reserved: {} ({})", addr.address, addr.name)
                        } else {
                            ephemeral_label.clone()
                        }
                    }
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.selected_ip_option,
                        IpOption::Ephemeral,
                        ephemeral_label,
                    );

                    for (idx, addr) in self.available_reserved_ips.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.selected_ip_option,
                            IpOption::Reserved(idx),
                            format!("Reserved: {} ({})", addr.address, addr.name),
                        );
                    }
                });
        });

        if !self.available_reserved_ips.is_empty() {
            ui.add_space(4.0);
            if ui
                .add(MaterialButton::text(tr!("button-manage-ips")).small())
                .clicked()
            {
                let url = format!(
                    "https://console.cloud.google.com/networking/addresses/list?project={}",
                    self.selected_project_id
                );
                let _ = webbrowser::open(&url);
            }
            ui.add_space(16.0);
        }

        let can_create = !self.instance_name.is_empty()
            && self.validate_instance_name(&self.instance_name)
            && !self.selected_region.is_empty()
            && !self.selected_zone.is_empty()
            && !self.selected_machine_type.is_empty()
            && validate_disk_size(&self.disk_size_gb).is_ok()
            && (self.swap_size_gb.is_empty() || validate_swap_size(&self.swap_size_gb).is_ok())
            && self.image_promise.is_none();

        if !can_create {
            ui.label(tr!("add-vm-complete-all-fields"));
            ui.add_space(8.0);
        }

        // Right-bottom aligned buttons
        ui.with_layout(egui::Layout::right_to_left(egui::Align::BOTTOM), |ui| {
            if ui
                .add(MaterialButton::outlined(tr!("button-cancel")))
                .clicked()
            {
                self.hide();
            }

            ui.add_enabled_ui(can_create, |ui| {
                if ui
                    .add(MaterialButton::outlined(tr!("button-create-server")))
                    .clicked()
                {
                    self.start_server_creation();
                }
            });
        });
    }

    fn render_creating_server(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr!("add-vm-creating-heading"));
        ui.add_space(8.0);

        ui.spinner();
        ui.label(tr!("add-vm-creating-wait"));

        ui.add_space(8.0);
        ui.colored_label(
            egui_material3::theme::get_global_color("onSurfaceVariant"),
            tr!("add-vm-creating-time"),
        );

        ui.add_space(16.0);

        // Show progress log
        egui::ScrollArea::vertical()
            .max_height(200.0)
            .show(ui, |ui| {
                for log in &self.progress_log {
                    ui.label(log);
                }
            });

        // Check for creation promise result
        if let Some(promise) = &self.create_promise {
            if let Some(result) = promise.ready() {
                match result {
                    Ok(instance) => {
                        self.created_instance = Some(instance.clone());
                        // Save to config NOW — before needs_refresh triggers load_rows.
                        // render_complete runs after load_rows in the same frame, so
                        // deferring save_vm_to_config there causes load_rows to see no VM.
                        self.save_vm_to_config();
                        self.progress_log
                            .push(" Server created successfully!".to_string());
                        self.state = DialogState::Complete;
                        self.create_promise = None;
                        // Signal that refresh is needed
                        self.needs_refresh = true;
                    }
                    Err(e) => {
                        self.state = DialogState::Error(e.clone());
                        self.create_promise = None;
                    }
                }
            }
        }
    }

    fn render_complete(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr!("add-vm-complete-heading"));
        ui.add_space(8.0);

        if let Some(instance) = &self.created_instance {
            // Check if instance is actually running
            let is_running = instance.status.to_uppercase() == "RUNNING";

            if is_running {
                ui.colored_label(
                    egui::Color32::from_rgb(76, 175, 80), // Success green
                    tr!("add-vm-complete-running"),
                );
            } else {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 193, 7), // Warning amber
                    format!(
                        "⏳ Instance status: {} (waiting for RUNNING)",
                        instance.status
                    ),
                );
            }

            ui.add_space(12.0);

            ui.group(|ui| {
                ui.set_width(ui.available_width());

                ui.label(format!(" Instance Name: {}", instance.name));
                ui.label(format!("🆔 Instance ID: {}", instance.id));
                ui.label(format!("️  Machine Type: {}", instance.machine_type));
                ui.label(format!(" Zone: {}", instance.zone));

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                let status_color = if is_running {
                    egui::Color32::from_rgb(76, 175, 80) // Success green
                } else {
                    egui::Color32::from_rgb(255, 193, 7) // Warning amber
                };
                ui.colored_label(status_color, format!(" Status: {}", instance.status));

                if let Some(ip) = &instance.external_ip {
                    ui.colored_label(
                        egui_material3::theme::get_global_color("primary"),
                        format!(" External IP: {}", ip),
                    );

                    // SSH command hint
                    ui.add_space(4.0);
                    ui.label(format!(" SSH: ssh root@{}", ip));
                } else {
                    ui.label(" External IP: (assigning...)");
                }

                if let Some(internal_ip) = &instance.internal_ip {
                    ui.label(format!(" Internal IP: {}", internal_ip));
                }
            });

            // Fallback: save again if the promise-time save failed (no-op if already saved).
            self.save_vm_to_config();

            ui.add_space(12.0);

            ui.label(tr!("add-vm-next-steps"));
            if !is_running {
                ui.label("  1. ⏳ Wait for instance to reach RUNNING status");
            }
            ui.label(format!("  •  {}", tr!("add-vm-next-step-ssh")));
            ui.label(format!("  •  {}", tr!("add-vm-next-step-firewall")));
            ui.label(format!("  •  {}", tr!("add-vm-next-step-app")));

            ui.add_space(8.0);
            ui.label(tr!("add-vm-view-console"));
            ui.hyperlink_to(
                format!(
                    "https://console.cloud.google.com/compute/instances?project={}",
                    self.selected_project_id
                ),
                format!(
                    "https://console.cloud.google.com/compute/instances?project={}",
                    self.selected_project_id
                ),
            );
        } else {
            ui.colored_label(
                egui_material3::theme::get_global_color("error"),
                tr!("add-vm-no-instance-info"),
            );
            ui.label(tr!("add-vm-creation-failed-hint"));
        }

        ui.add_space(16.0);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::BOTTOM), |ui| {
            if ui
                .add(MaterialButton::outlined(tr!("button-close")))
                .clicked()
            {
                self.hide();
            }
        });
    }

    /// Save VM instance to config
    fn save_vm_to_config(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(instance) = &self.created_instance {
                if let Ok((mut app_config, config_path)) = self.load_config_file() {
                    // Find the platform
                    if let Some(platform) = app_config
                        .platforms
                        .iter_mut()
                        .find(|p| p.gcp_selected_project_id.as_ref() == Some(&self.platform_name))
                    {
                        // Check if VM already exists
                        if platform.vms.iter().any(|vm| vm.instance_id == instance.id) {
                            return; // Already saved
                        }

                        // Extract region from zone (e.g., "us-central1-a" -> "us-central1")
                        let region = self
                            .selected_zone
                            .rsplit_once('-')
                            .map(|x| x.0)
                            .unwrap_or(&self.selected_zone)
                            .to_string();

                        // Fetch billing account name
                        let billing_account_name = if let Some(oauth) = &self.oauth_result {
                            use crate::api::gcp::GcpRestClient;
                            let client = GcpRestClient::new(oauth.access_token.clone());

                            match client.list_billing_accounts() {
                                Ok(list) => {
                                    if let Some(ba) = list.billing_accounts.first() {
                                        // Extract billing account ID from name (e.g., "billingAccounts/012345-ABCDEF-678901" -> "012345-ABCDEF-678901")
                                        let account_id = ba
                                            .name
                                            .strip_prefix("billingAccounts/")
                                            .unwrap_or(&ba.name)
                                            .to_string();

                                        self.progress_log.push(format!(
                                            " Found billing account: {} ({})",
                                            ba.display_name, account_id
                                        ));
                                        Some(account_id)
                                    } else {
                                        self.progress_log
                                            .push(" No billing accounts found".to_string());
                                        None
                                    }
                                }
                                Err(e) => {
                                    self.progress_log
                                        .push(format!(" Failed to fetch billing account: {}", e));
                                    None
                                }
                            }
                        } else {
                            self.progress_log.push(
                                " No OAuth token available for billing account fetch".to_string(),
                            );
                            None
                        };

                        // Create VM instance entry
                        let ssh_key_name = format!("gcp.{}.{}", self.platform_name, instance.name);
                        let vm = crate::config::VmInstance {
                            name: instance.name.clone(),
                            instance_id: instance.id.clone(),
                            zone: self.selected_zone.clone(),
                            gcp_region: region,
                            machine_type: self.selected_machine_type.clone(),
                            status: instance.status.clone(),
                            external_ip: instance.external_ip.clone(),
                            internal_ip: instance.internal_ip.clone(),
                            gcp_project_id: self.selected_project_id.clone(),
                            gcp_billing_account: billing_account_name,
                            created_at: chrono::Utc::now().timestamp(),
                            ssh_key_name: Some(ssh_key_name.clone()),
                        };

                        // Add VM to platform
                        platform.vms.push(vm);

                        // Add SSH host entry if external IP is available
                        if let Some(external_ip) = &instance.external_ip {
                            let ssh_host = crate::config::SshHostConfig {
                                host: format!("root@{}", external_ip),
                                keyring_domain: Some(ssh_key_name.clone()),
                                private_key_path: None,
                                initialized: true,
                                platform_id: Some(self.platform_name.clone()),
                                ..Default::default()
                            };

                            // Check if SSH host already exists
                            if !app_config.ssh_hosts.iter().any(|h| h.host == ssh_host.host) {
                                app_config.ssh_hosts.push(ssh_host);
                                self.progress_log
                                    .push(format!(" SSH host added: root@{}", external_ip));
                            }
                        } else {
                            self.progress_log
                                .push(" No external IP, SSH host not added".to_string());
                        }

                        // Save config
                        if let Err(e) = app_config.save(&config_path) {
                            self.progress_log
                                .push(format!(" Failed to save VM to config: {}", e));
                        } else {
                            self.progress_log.push(" VM saved to config".to_string());
                        }
                    }
                }
            }
        }
    }

    fn render_error(&mut self, ui: &mut egui::Ui, error: &str) {
        ui.heading(tr!("add-vm-error-heading"));
        ui.add_space(8.0);

        // Check for specific API not enabled errors
        let is_compute_api_error =
            error.contains("Compute Engine API") && error.contains("is not enabled");

        if is_compute_api_error {
            // Extract project ID from error message
            let project_id = if let Some(pos) = error.find("project '") {
                let start = pos + 9; // Length of "project '"
                error[start..]
                    .find('\'')
                    .map(|end_pos| &error[start..start + end_pos])
            } else {
                None
            };

            ui.colored_label(
                egui::Color32::from_rgb(255, 193, 7), // Warning amber
                error.split('\n').next().unwrap_or(error),
            );

            ui.add_space(12.0);

            ui.label(tr!("add-vm-fix-one-time"));
            ui.add_space(4.0);

            if let Some(proj_id) = project_id {
                let enable_url = format!(
                    "https://console.developers.google.com/apis/api/compute.googleapis.com/overview?project={}",
                    proj_id
                );

                ui.label(format!("1. {}", tr!("add-vm-enable-api-step1")));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.link(&enable_url).clicked() {
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let _ = webbrowser::open(&enable_url);
                        }
                    }
                });
            } else {
                ui.label(format!("1. {}", tr!("add-vm-enable-api-step1")));
            }

            ui.add_space(4.0);
            ui.label(format!("2. {}", tr!("add-vm-enable-api-step2")));
            ui.add_space(4.0);
            ui.label(format!("3. {}", tr!("add-vm-enable-api-step3")));
            ui.add_space(4.0);
            ui.label(format!("4. {}", tr!("add-vm-enable-api-step4")));

            ui.add_space(12.0);
            ui.colored_label(
                egui_material3::theme::get_global_color("onSurfaceVariant"),
                tr!("add-vm-enable-api-note"),
            );

            ui.add_space(16.0);

            ui.horizontal(|ui| {
                if ui
                    .add(MaterialButton::filled(tr!("button-back-configure")))
                    .clicked()
                {
                    self.state = DialogState::ConfigureServer;
                }

                if ui
                    .add(MaterialButton::outlined(tr!("button-close")))
                    .clicked()
                {
                    self.hide();
                }
            });
        } else {
            // Generic error display
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    ui.colored_label(egui_material3::theme::get_global_color("error"), error);
                });

            ui.add_space(16.0);

            ui.horizontal(|ui| {
                if ui
                    .add(MaterialButton::text(tr!("add-vm-start-over")))
                    .clicked()
                {
                    self.state = DialogState::ConfigureServer;
                    self.progress_log.clear();

                    // Reset server configuration fields
                    self.selected_region = String::new();
                    self.selected_zone = String::new();
                    self.selected_machine_type = String::new();
                    self.instance_name = String::new();
                    self.available_regions = Vec::new();
                    self.available_machine_types = Vec::new();
                }

                if ui
                    .add(MaterialButton::outlined(tr!("button-close")))
                    .clicked()
                {
                    self.hide();
                }
            });
        }
    }

    /// Get config file path
    #[cfg(not(target_arch = "wasm32"))]
    fn get_config_path(&self) -> Result<std::path::PathBuf, String> {
        if let Some(ref p) = self.profile_config_path {
            return Ok(p.clone());
        }
        crate::get_app_config_dir()
            .map(|d| d.join("config.yml"))
            .map_err(|e| e.to_string())
    }

    /// Load config file
    #[cfg(not(target_arch = "wasm32"))]
    fn load_config_file(&self) -> Result<(AppConfig, std::path::PathBuf), String> {
        let config_path = self.get_config_path()?;
        let app_config = AppConfig::load_or_default(&config_path);
        Ok((app_config, config_path))
    }

    /// Map GCP region name to human-readable location
    fn map_region_to_location(region_name: &str) -> String {
        match region_name {
            // Americas
            "us-west1" => "Oregon, USA",
            "us-west2" => "Los Angeles, USA",
            "us-west3" => "Salt Lake City, USA",
            "us-west4" => "Las Vegas, USA",
            "us-central1" => "Iowa, USA",
            "us-east1" => "South Carolina, USA",
            "us-east4" => "Northern Virginia, USA",
            "us-east5" => "Columbus, USA",
            "northamerica-northeast1" => "Montreal, Canada",
            "northamerica-northeast2" => "Toronto, Canada",
            "southamerica-east1" => "São Paulo, Brazil",
            "southamerica-west1" => "Santiago, Chile",

            // Europe
            "europe-west1" => "Belgium",
            "europe-west2" => "London, UK",
            "europe-west3" => "Frankfurt, Germany",
            "europe-west4" => "Netherlands",
            "europe-west6" => "Zurich, Switzerland",
            "europe-west8" => "Milan, Italy",
            "europe-west9" => "Paris, France",
            "europe-central2" => "Warsaw, Poland",
            "europe-north1" => "Finland",
            "europe-southwest1" => "Madrid, Spain",

            // Asia Pacific
            "asia-east1" => "Taiwan",
            "asia-east2" => "Hong Kong",
            "asia-northeast1" => "Tokyo, Japan",
            "asia-northeast2" => "Osaka, Japan",
            "asia-northeast3" => "Seoul, South Korea",
            "asia-south1" => "Mumbai, India",
            "asia-south2" => "Delhi, India",
            "asia-southeast1" => "Singapore",
            "asia-southeast2" => "Jakarta, Indonesia",
            "australia-southeast1" => "Sydney, Australia",
            "australia-southeast2" => "Melbourne, Australia",

            // Middle East
            "me-west1" => "Tel Aviv, Israel",
            "me-central1" => "Doha, Qatar",

            // Africa
            "africa-south1" => "Johannesburg, South Africa",

            // Default fallback
            _ => region_name,
        }
        .to_string()
    }

    fn load_regions(&mut self) {
        if let Some(oauth) = &self.oauth_result {
            let client = GcpRestClient::new(oauth.access_token.clone());

            match client.list_regions(&self.selected_project_id) {
                Ok(region_list) => {
                    self.available_regions = region_list
                        .items
                        .into_iter()
                        .map(|r| Region {
                            name: r.name.clone(),
                            location: Self::map_region_to_location(&r.name),
                            zones: r
                                .zones
                                .iter()
                                .filter_map(|z| z.split('/').next_back().map(String::from))
                                .collect(),
                        })
                        .collect();

                    self.progress_log
                        .push(format!(" Loaded {} regions", self.available_regions.len()));
                }
                Err(e) => {
                    // Check if it's a "not found" error for a newly created project
                    let error_msg = e.to_string();
                    let is_new_project_not_ready = error_msg.contains("404")
                        || error_msg.contains("NOT_FOUND")
                        || error_msg.contains("was not found");

                    if is_new_project_not_ready {
                        self.progress_log.push(
                            "ℹ Project not fully ready yet - using default regions".to_string(),
                        );
                    } else {
                        self.progress_log
                            .push(format!(" Failed to load regions: {}", e));
                    }

                    // Fallback to static list
                    self.available_regions = vec![
                        Region {
                            name: "us-central1".to_string(),
                            location: "Iowa, USA".to_string(),
                            zones: vec!["us-central1-a".to_string(), "us-central1-b".to_string()],
                        },
                        Region {
                            name: "us-east1".to_string(),
                            location: "South Carolina, USA".to_string(),
                            zones: vec!["us-east1-b".to_string(), "us-east1-c".to_string()],
                        },
                        Region {
                            name: "asia-northeast3".to_string(),
                            location: "Seoul, South Korea".to_string(),
                            zones: vec!["asia-northeast3-a".to_string()],
                        },
                    ];

                    self.progress_log.push(format!(
                        " Using {} default regions",
                        self.available_regions.len()
                    ));
                }
            }
        }
    }

    /// Start async image loading
    fn start_image_loading(&mut self) {
        let access_token = self
            .oauth_result
            .as_ref()
            .map(|o| o.access_token.clone())
            .unwrap_or_default();

        self.image_promise = Some(Promise::spawn_thread("load_gcp_images", move || {
            let client = GcpRestClient::new(access_token);
            client
                .list_debian_ubuntu_images()
                .map_err(|e| e.to_string())
        }));
    }

    fn start_server_creation(&mut self) {
        self.state = DialogState::CreatingServer;
        self.progress_log.push("Creating server...".to_string());

        let project_id = self.selected_project_id.clone();
        let zone = self.selected_zone.clone();
        let instance_name = self.instance_name.clone();
        let machine_type = self.selected_machine_type.clone();
        let platform_name = self.platform_name.clone();
        let source_image = self.selected_image.clone();
        let disk_size_gb = self.disk_size_gb.clone();
        let swap_size_gb = self.swap_size_gb.clone();

        // Capture IP selection and network tier
        let (selected_nat_ip, selected_network_tier) = match &self.selected_ip_option {
            IpOption::Ephemeral => {
                dure_info!(" Static IP selection: Ephemeral (auto-assigned)");
                (None, Some("STANDARD".to_string()))
            }
            IpOption::Reserved(idx) => {
                dure_info!(
                    " Static IP selection: Reserved index={}, available_ips={}",
                    idx,
                    self.available_reserved_ips.len()
                );
                if *idx < self.available_reserved_ips.len() {
                    let addr = &self.available_reserved_ips[*idx];
                    let ip = addr.address.clone();
                    let tier = addr.network_tier.clone();
                    dure_info!(
                        " Using static IP: {} ({}) with tier: {:?}",
                        ip,
                        addr.name,
                        tier
                    );
                    (Some(ip), tier)
                } else {
                    dure_warn!(
                        " Static IP index out of bounds: {} >= {}",
                        idx,
                        self.available_reserved_ips.len()
                    );
                    (None, None)
                }
            }
        };

        let access_token = self
            .oauth_result
            .as_ref()
            .map(|o| o.access_token.clone())
            .unwrap_or_default();

        // Clone profile keyring handle to move into thread
        let kdbx_handle = match &self.profile_kdbx_handle {
            Some(h) => h.clone(),
            None => {
                self.state = DialogState::Error(
                    "No profile keyring loaded. Please select a profile first.".to_string(),
                );
                return;
            }
        };

        self.create_promise = Some(Promise::spawn_thread("gcp_create_vm", move || {
            let client = GcpRestClient::new(access_token);

            // First use of a project: Compute Engine API is usually disabled. Enable it.
            client
                .ensure_service_enabled(&project_id, crate::api::gcp::serviceusage::COMPUTE_SERVICE)
                .map_err(|e| format!("Failed to enable Compute Engine API: {}", e))?;

            // Create firewall rule if it doesn't exist
            Self::ensure_firewall_exists(&client, &project_id)
                .map_err(|e| format!("Failed to ensure firewall: {}", e))?;

            // Generate SSH key pair for this instance
            let (ssh_private_key, ssh_public_key, _raw_private, _raw_public) =
                Self::generate_ssh_key_pair()
                    .map_err(|e| format!("Failed to generate SSH key: {}", e))?;

            // Store private key in profile's keyring
            Self::store_ssh_key_in_keyring(
                &instance_name,
                &platform_name,
                &ssh_private_key,
                &kdbx_handle,
            )
            .map_err(|e| format!("Failed to store SSH key: {}", e))?;

            // Create instance request with startup script
            let mut instance_req =
                InstanceRequest::debian_micro(instance_name.clone(), zone.clone());

            // Customize machine type if not default
            if machine_type != "e2-micro" {
                instance_req.machine_type = format!("zones/{}/machineTypes/{}", zone, machine_type);
            }

            // Apply custom image and disk size
            instance_req.disks[0].initialize_params.source_image = source_image;
            instance_req.disks[0].initialize_params.disk_size_gb = disk_size_gb;

            // Generate and add startup script metadata
            let swap_size = if swap_size_gb.is_empty() {
                None
            } else {
                Some(validate_swap_size(&swap_size_gb).unwrap()) // Already validated
            };
            let startup_script = Self::generate_startup_script(&ssh_public_key, swap_size);
            instance_req.metadata = Some(Metadata {
                items: vec![MetadataItem {
                    key: "startup-script".to_string(),
                    value: startup_script,
                }],
            });

            // Update network interface with selected IP and network tier
            use crate::api::gcp::compute::AccessConfig;
            instance_req.network_interfaces[0].access_configs = Some(vec![AccessConfig {
                type_: "ONE_TO_ONE_NAT".to_string(),
                name: "External NAT".to_string(),
                nat_ip: selected_nat_ip.clone(),
                network_tier: selected_network_tier.clone(),
            }]);

            dure_info!(
                " Network config: nat_ip = {:?}, network_tier = {:?}",
                selected_nat_ip,
                selected_network_tier
            );

            // Create the instance
            let operation = client
                .create_instance(&project_id, &zone, &instance_req)
                .map_err(|e| format!("Failed to create instance: {}", e))?;

            // Wait for operation to complete (10 minute timeout)
            let result = client
                .wait_for_operation(&project_id, &zone, &operation.name, 600)
                .map_err(|e| format!("Operation failed: {}", e))?;

            if let Some(error) = result.error {
                return Err(format!("Creation failed: {:?}", error.errors));
            }

            // Get instance details
            let instance = client
                .get_instance(&project_id, &zone, &instance_name)
                .map_err(|e| format!("Failed to get instance: {}", e))?;

            // Extract IPs before moving other fields
            let external_ip = instance.external_ip();
            let internal_ip = instance.internal_ip();

            // Convert to our Instance type
            Ok(Instance {
                id: instance.id,
                name: instance.name,
                machine_type: instance.machine_type,
                zone: instance.zone,
                status: instance.status,
                external_ip,
                internal_ip,
                creation_timestamp: String::new(),
            })
        }));
    }

    /// Ensure Dure firewall rule exists
    fn ensure_firewall_exists(client: &GcpRestClient, project_id: &str) -> Result<(), String> {
        const FIREWALL_NAME: &str = "dure";
        const FIREWALL_TAG: &str = "dure";

        // Check if firewall already exists
        match client.list_firewalls(project_id, Some(FIREWALL_NAME)) {
            Ok(response) => {
                if response.items.is_some() && !response.items.unwrap().is_empty() {
                    // Firewall already exists
                    return Ok(());
                }
            }
            Err(_) => {
                // Error listing, will try to create anyway
            }
        }

        // Create firewall rule
        use crate::api::gcp::compute::{FirewallAllowed, FirewallRequest};

        let firewall_req = FirewallRequest {
            name: FIREWALL_NAME.to_string(),
            description: Some("Dure VM access - allows all traffic".to_string()),
            network: "global/networks/default".to_string(),
            direction: "INGRESS".to_string(),
            priority: 1000,
            target_tags: vec![FIREWALL_TAG.to_string()],
            allowed: vec![FirewallAllowed {
                ip_protocol: "all".to_string(),
                ports: None,
            }],
            source_ranges: vec!["0.0.0.0/0".to_string()],
            dest_ranges: vec![],
        };

        client
            .create_firewall(project_id, &firewall_req)
            .map_err(|e| format!("Failed to create firewall: {}", e))?;

        Ok(())
    }

    /// Generate Ed25519 SSH key pair
    /// Returns (private_key_pem, public_key_openssh, raw_private, raw_public)
    fn generate_ssh_key_pair() -> Result<(String, String, Vec<u8>, Vec<u8>), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use ed25519_dalek::SigningKey;
            use rand::rngs::OsRng;

            let signing_key = SigningKey::generate(&mut OsRng);
            let verifying_key = signing_key.verifying_key();

            let private_key_bytes = signing_key.to_bytes().to_vec();
            let public_key_bytes = verifying_key.to_bytes().to_vec();

            // Convert to SSH format
            let private_key =
                Self::ed25519_to_openssh_private(&private_key_bytes, &public_key_bytes)?;
            let public_key = Self::ed25519_to_openssh_public(&public_key_bytes)?;

            Ok((private_key, public_key, private_key_bytes, public_key_bytes))
        }

        #[cfg(target_arch = "wasm32")]
        {
            Err("SSH key generation not supported on WASM".to_string())
        }
    }

    /// Convert Ed25519 private key to OpenSSH format
    fn ed25519_to_openssh_private(private_key: &[u8], public_key: &[u8]) -> Result<String, String> {
        // Proper OpenSSH private key format (RFC 4253 + OpenSSH extensions)
        // Reference: https://github.com/openssh/openssh-portable/blob/master/PROTOCOL.key

        // Ed25519 private key can be 32 bytes (seed) or 64 bytes (seed + public)
        let private_seed = if private_key.len() == 64 {
            // Take first 32 bytes if 64 bytes provided
            &private_key[0..32]
        } else if private_key.len() == 32 {
            private_key
        } else {
            return Err(format!(
                "Ed25519 private key must be 32 or 64 bytes, got {}",
                private_key.len()
            ));
        };

        if public_key.len() != 32 {
            return Err(format!(
                "Ed25519 public key must be 32 bytes, got {}",
                public_key.len()
            ));
        }

        let mut key_data = Vec::new();

        // Magic bytes "openssh-key-v1\0"
        key_data.extend_from_slice(b"openssh-key-v1\0");

        // Cipher name (none = unencrypted)
        Self::write_string(&mut key_data, b"none");

        // KDF name (none)
        Self::write_string(&mut key_data, b"none");

        // KDF options (empty string)
        Self::write_string(&mut key_data, b"");

        // Number of keys (1)
        key_data.extend_from_slice(&1u32.to_be_bytes());

        // Public key blob
        let mut public_blob = Vec::new();
        Self::write_string(&mut public_blob, b"ssh-ed25519");
        Self::write_string(&mut public_blob, public_key);
        Self::write_string(&mut key_data, &public_blob);

        // Private key section
        let mut private_section = Vec::new();

        // Check bytes (random, repeated)
        let check = 0x12345678u32;
        private_section.extend_from_slice(&check.to_be_bytes());
        private_section.extend_from_slice(&check.to_be_bytes());

        // Key type
        Self::write_string(&mut private_section, b"ssh-ed25519");

        // Public key
        Self::write_string(&mut private_section, public_key);

        // Private key (64 bytes: 32 private seed + 32 public for Ed25519)
        let mut full_private = Vec::new();
        full_private.extend_from_slice(private_seed);
        full_private.extend_from_slice(public_key);
        Self::write_string(&mut private_section, &full_private);

        // Comment
        Self::write_string(&mut private_section, b"dure-vm-key");

        // Padding to block size (8 bytes for unencrypted)
        let padding_len = 8 - (private_section.len() % 8);
        for i in 1..=padding_len {
            private_section.push(i as u8);
        }

        // Write private section length and data
        Self::write_string(&mut key_data, &private_section);

        // Base64 encode and wrap in PEM format
        let encoded = base64::engine::general_purpose::STANDARD.encode(&key_data);

        // Split into 70-character lines
        let mut pem = String::from("-----BEGIN OPENSSH PRIVATE KEY-----\n");
        for chunk in encoded.as_bytes().chunks(70) {
            pem.push_str(std::str::from_utf8(chunk).unwrap());
            pem.push('\n');
        }
        pem.push_str("-----END OPENSSH PRIVATE KEY-----\n");

        Ok(pem)
    }

    /// Helper to write a string with length prefix (SSH string format)
    fn write_string(buf: &mut Vec<u8>, data: &[u8]) {
        buf.extend_from_slice(&(data.len() as u32).to_be_bytes());
        buf.extend_from_slice(data);
    }

    /// Convert Ed25519 public key to OpenSSH format
    fn ed25519_to_openssh_public(public_key: &[u8]) -> Result<String, String> {
        if public_key.len() != 32 {
            return Err(format!(
                "Ed25519 public key must be 32 bytes, got {}",
                public_key.len()
            ));
        }

        // OpenSSH public key format: ssh-ed25519 <base64-encoded-blob> comment
        // The blob contains: algorithm-name-length | algorithm-name | key-length | key-bytes
        let mut blob = Vec::new();

        // Write algorithm name with length prefix
        Self::write_string(&mut blob, b"ssh-ed25519");

        // Write public key with length prefix
        Self::write_string(&mut blob, public_key);

        // Base64 encode the blob
        let encoded = base64::engine::general_purpose::STANDARD.encode(&blob);

        Ok(format!("ssh-ed25519 {} dure-vm-key", encoded))
    }

    /// Store SSH private key in keyring
    fn store_ssh_key_in_keyring(
        instance_name: &str,
        platform_name: &str,
        private_key: &str,
        kdbx_handle: &std::sync::Arc<keyring::DatabaseHandle>,
    ) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let domain = format!("gcp.{}.{}", platform_name, instance_name);
            let username = "root";
            let key_bytes = private_key.as_bytes();

            // Delete all existing entries for this domain (cleans up duplicates accumulated
            // before this fix), then add one fresh entry. Using update+add instead would
            // update the first entry while rev().find() reads the last — different slots
            // when duplicates exist, causing the stale key to be returned.
            let _ = keyring::delete_key_from_handle(kdbx_handle, &domain);
            keyring::add_key_to_handle(
                kdbx_handle,
                &domain,
                username,
                "",
                Some(key_bytes),
                Some("GCP VM SSH private key"),
            )
            .map_err(|e| format!("Failed to store SSH key: {}", e))?;

            Ok(())
        }

        #[cfg(target_arch = "wasm32")]
        {
            Err("Keyring not supported on WASM".to_string())
        }
    }

    /// Generate startup script for VM initialization
    fn generate_startup_script(ssh_public_key: &str, swap_size_gb: Option<u32>) -> String {
        // Generate swap section based on user input or automatic detection
        let swap_section = if let Some(size) = swap_size_gb {
            // User-specified swap size
            if size == 0 {
                "echo \"Swap disabled by user configuration\"".to_string()
            } else {
                format!(
                    r#"# User-specified swap size: {}GB
SWAP_SIZE_GB={}
echo "Creating user-specified ${{SWAP_SIZE_GB}}GB swap..."

# Try fallocate first, fall back to dd
if fallocate -l "${{SWAP_SIZE_GB}}G" /swapfile 2>/dev/null; then
    echo "Created ${{SWAP_SIZE_GB}}GB swap with fallocate"
elif dd if=/dev/zero of=/swapfile bs=1G count=$SWAP_SIZE_GB 2>/dev/null; then
    echo "Created ${{SWAP_SIZE_GB}}GB swap with dd"
else
    echo "WARNING: Failed to create swap file, continuing without swap..."
fi

# Only configure swap if file was created successfully
if [ -f /swapfile ] && [ -s /swapfile ]; then
    chmod 600 /swapfile
    mkswap /swapfile
    swapon /swapfile
    echo '/swapfile none swap sw 0 0' >> /etc/fstab
    echo "Swap added successfully: ${{SWAP_SIZE_GB}}GB"
fi"#,
                    size, size
                )
            }
        } else {
            // Automatic swap detection (existing logic)
            r#"# Add swap if memory is less than 8GB
TOTAL_MEM_KB=$(grep MemTotal /proc/meminfo | awk '{print $2}')
TOTAL_MEM_GB=$((TOTAL_MEM_KB / 1024 / 1024))
DISK_AVAIL_GB=$(df -BG / | awk 'NR==2 {print $4}' | sed 's/G//')

if [ $TOTAL_MEM_GB -lt 8 ]; then
    # Determine swap size based on available disk space
    # Reserve 2GB for system, use the rest for swap (up to 8GB max)
    if [ $DISK_AVAIL_GB -gt 10 ]; then
        SWAP_SIZE_GB=8
    elif [ $DISK_AVAIL_GB -gt 4 ]; then
        SWAP_SIZE_GB=$((DISK_AVAIL_GB - 4))
    else
        echo "Insufficient disk space (${DISK_AVAIL_GB}GB available), skipping swap"
        SWAP_SIZE_GB=0
    fi

    if [ $SWAP_SIZE_GB -gt 0 ]; then
        echo "Total memory is ${TOTAL_MEM_GB}GB, disk available ${DISK_AVAIL_GB}GB"
        echo "Creating ${SWAP_SIZE_GB}GB swap..."

        # Try fallocate first, fall back to dd
        if fallocate -l "${SWAP_SIZE_GB}G" /swapfile 2>/dev/null; then
            echo "Created ${SWAP_SIZE_GB}GB swap with fallocate"
        elif dd if=/dev/zero of=/swapfile bs=1G count=$SWAP_SIZE_GB 2>/dev/null; then
            echo "Created ${SWAP_SIZE_GB}GB swap with dd"
        else
            echo "WARNING: Failed to create swap file, continuing without swap..."
        fi

        # Only configure swap if file was created successfully
        if [ -f /swapfile ] && [ -s /swapfile ]; then
            chmod 600 /swapfile
            mkswap /swapfile
            swapon /swapfile
            echo '/swapfile none swap sw 0 0' >> /etc/fstab
            echo "Swap added successfully: ${SWAP_SIZE_GB}GB"
        fi
    fi
else
    echo "Memory is ${TOTAL_MEM_GB}GB, no swap needed"
fi"#
            .to_string()
        };

        format!(
            r#"#!/bin/bash
# Don't exit on errors - we want SSH config to run even if swap fails
set -uo pipefail

# Log output
exec &> /var/log/dure-startup.log
echo "Starting Dure VM initialization at $(date)"

# Enable BBR congestion control
echo "Enabling BBR..."
cat >> /etc/sysctl.conf << 'EOF'

# Added by Dure
net.core.default_qdisc=fq
net.ipv4.tcp_congestion_control=bbr
EOF
sysctl -p

{swap_section}

# Configure SSH for root access with key authentication
echo "Configuring SSH..."

# Create .ssh directory for root
mkdir -p /root/.ssh
chmod 700 /root/.ssh

# Add SSH public key to authorized_keys (append to preserve GCP Console SSH access)
touch /root/.ssh/authorized_keys
chmod 600 /root/.ssh/authorized_keys
echo "{}" >> /root/.ssh/authorized_keys

# Configure sshd
sed -i 's/#*PermitRootLogin.*/PermitRootLogin prohibit-password/' /etc/ssh/sshd_config
sed -i 's/#*PasswordAuthentication.*/PasswordAuthentication no/' /etc/ssh/sshd_config
sed -i 's/#*PubkeyAuthentication.*/PubkeyAuthentication yes/' /etc/ssh/sshd_config

# Restart sshd
systemctl restart sshd || systemctl restart ssh

echo "Dure VM initialization completed at $(date)"
"#,
            ssh_public_key
        )
    }

    /// Validate GCP project ID
    /// Rules: 6-30 characters, lowercase letters, digits, hyphens, start with letter
    fn validate_project_id(&self, id: &str) -> bool {
        if id.is_empty() || id.len() < 6 || id.len() > 30 {
            return false;
        }

        // Must start with a lowercase letter
        if !id
            .chars()
            .next()
            .map(|c| c.is_ascii_lowercase())
            .unwrap_or(false)
        {
            return false;
        }

        // Can only contain lowercase letters, digits, and hyphens
        id.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }

    /// Validate GCP instance name
    /// Rules: 1-63 characters, lowercase letters, numbers, hyphens, start with letter
    fn validate_instance_name(&self, name: &str) -> bool {
        if name.is_empty() || name.len() > 63 {
            return false;
        }

        // Must start with a lowercase letter
        if !name
            .chars()
            .next()
            .map(|c| c.is_ascii_lowercase())
            .unwrap_or(false)
        {
            return false;
        }

        // Can only contain lowercase letters, numbers, and hyphens
        name.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

/// Validate disk size (10 GB minimum, 65536 GB maximum)
fn validate_disk_size(input: &str) -> Result<u32, String> {
    let size = input
        .parse::<u32>()
        .map_err(|_| "Must be a valid number".to_string())?;

    if size < 10 {
        return Err("Minimum disk size is 10 GB".to_string());
    }

    if size > 65536 {
        return Err("Maximum disk size is 65536 GB".to_string());
    }

    Ok(size)
}

/// Validate swap size input
///
/// Returns parsed value in GB, or error message.
/// Empty string returns Ok(0) meaning automatic detection.
fn validate_swap_size(input: &str) -> Result<u32, String> {
    if input.is_empty() {
        return Ok(0); // 0 means auto
    }

    let size = input
        .parse::<u32>()
        .map_err(|_| "Must be a number".to_string())?;

    if size > 32 {
        return Err("Maximum 32 GB".to_string());
    }

    Ok(size)
}

/// Get fallback images when API call fails
fn get_fallback_images() -> Vec<Image> {
    vec![
        Image {
            name: "debian-13-latest".to_string(),
            description: Some("Debian 13 (Bookworm) - latest".to_string()),
            self_link: "projects/debian-cloud/global/images/family/debian-13".to_string(),
            creation_timestamp: chrono::Utc::now().to_rfc3339(),
            architecture: Some("X86_64".to_string()),
            family: Some("debian-13".to_string()),
            deprecated: None,
        },
        Image {
            name: "ubuntu-2404-lts-latest".to_string(),
            description: Some("Ubuntu 24.04 LTS - latest".to_string()),
            self_link: "projects/ubuntu-os-cloud/global/images/family/ubuntu-2404-lts".to_string(),
            creation_timestamp: chrono::Utc::now().to_rfc3339(),
            architecture: Some("X86_64".to_string()),
            family: Some("ubuntu-2404-lts".to_string()),
            deprecated: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_project_id() {
        let dialog = AddVmDialog::new("test-platform".to_string());

        // Valid project IDs
        assert!(dialog.validate_project_id("my-project"));
        assert!(dialog.validate_project_id("project123"));
        assert!(dialog.validate_project_id("a".repeat(30).as_str()));

        // Invalid: too short
        assert!(!dialog.validate_project_id("short"));

        // Invalid: too long
        assert!(!dialog.validate_project_id(&"a".repeat(31)));

        // Invalid: doesn't start with letter
        assert!(!dialog.validate_project_id("123project"));
        assert!(!dialog.validate_project_id("-project"));

        // Invalid: uppercase
        assert!(!dialog.validate_project_id("MyProject"));

        // Invalid: special characters
        assert!(!dialog.validate_project_id("my_project"));
        assert!(!dialog.validate_project_id("my.project"));
    }

    #[test]
    fn test_validate_instance_name() {
        let dialog = AddVmDialog::new("test-platform".to_string());

        // Valid instance names
        assert!(dialog.validate_instance_name("my-instance"));
        assert!(dialog.validate_instance_name("instance123"));
        assert!(dialog.validate_instance_name("a"));

        // Invalid: empty
        assert!(!dialog.validate_instance_name(""));

        // Invalid: too long
        assert!(!dialog.validate_instance_name(&"a".repeat(64)));

        // Invalid: doesn't start with letter
        assert!(!dialog.validate_instance_name("123instance"));

        // Invalid: uppercase
        assert!(!dialog.validate_instance_name("MyInstance"));
    }

    #[test]
    fn test_write_string() {
        let mut buf = Vec::new();
        AddVmDialog::write_string(&mut buf, b"test");

        // Should write length (4 bytes) + data
        assert_eq!(buf.len(), 8);
        assert_eq!(&buf[0..4], &[0, 0, 0, 4]); // Length = 4 in big-endian
        assert_eq!(&buf[4..8], b"test");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_ed25519_to_openssh_public() {
        // Valid 32-byte public key
        let public_key = vec![1u8; 32];
        let result = AddVmDialog::ed25519_to_openssh_public(&public_key);

        assert!(result.is_ok());
        let ssh_key = result.unwrap();

        // Should start with "ssh-ed25519 "
        assert!(ssh_key.starts_with("ssh-ed25519 "));

        // Should end with " dure-vm-key"
        assert!(ssh_key.ends_with(" dure-vm-key"));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_ed25519_to_openssh_public_invalid_length() {
        // Invalid key length (not 32 bytes)
        let public_key = vec![1u8; 30];
        let result = AddVmDialog::ed25519_to_openssh_public(&public_key);

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be 32 bytes"));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_ed25519_to_openssh_private() {
        // Valid keys (32-byte private, 32-byte public)
        let private_key = vec![1u8; 32];
        let public_key = vec![2u8; 32];

        let result = AddVmDialog::ed25519_to_openssh_private(&private_key, &public_key);

        assert!(result.is_ok());
        let ssh_key = result.unwrap();

        // Should start with PEM header
        assert!(ssh_key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));

        // Should end with PEM footer
        assert!(ssh_key.ends_with("-----END OPENSSH PRIVATE KEY-----\n"));

        // Should contain base64 data
        assert!(ssh_key.contains('\n'));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_ed25519_to_openssh_private_64byte_key() {
        // Valid 64-byte private key (should use first 32 bytes)
        let private_key = vec![1u8; 64];
        let public_key = vec![2u8; 32];

        let result = AddVmDialog::ed25519_to_openssh_private(&private_key, &public_key);

        assert!(result.is_ok());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_ed25519_to_openssh_private_invalid_lengths() {
        // Invalid private key length
        let private_key = vec![1u8; 30];
        let public_key = vec![2u8; 32];

        let result = AddVmDialog::ed25519_to_openssh_private(&private_key, &public_key);
        assert!(result.is_err());

        // Invalid public key length
        let private_key = vec![1u8; 32];
        let public_key = vec![2u8; 30];

        let result = AddVmDialog::ed25519_to_openssh_private(&private_key, &public_key);
        assert!(result.is_err());
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_generate_ssh_key_pair() {
        // Test Ed25519 SSH key generation using ed25519-dalek

        let result = AddVmDialog::generate_ssh_key_pair();

        // Should succeed
        assert!(
            result.is_ok(),
            "Failed to generate SSH key pair: {:?}",
            result
        );

        let (private_key, public_key, raw_private, raw_public) = result.unwrap();

        // Check private key format
        assert!(private_key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
        assert!(private_key.ends_with("-----END OPENSSH PRIVATE KEY-----\n"));

        // Check public key format
        assert!(public_key.starts_with("ssh-ed25519 "));
        assert!(public_key.ends_with(" dure-vm-key"));

        // Check raw key lengths
        assert_eq!(raw_public.len(), 32, "Public key should be 32 bytes");
        assert_eq!(raw_private.len(), 32, "Private key seed should be 32 bytes");
    }

    #[test]
    #[cfg(target_arch = "wasm32")]
    fn test_generate_ssh_key_pair_wasm() {
        let result = AddVmDialog::generate_ssh_key_pair();

        // Should fail on WASM
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("not supported on WASM"));
    }

    #[test]
    fn test_generate_startup_script() {
        let ssh_key = "ssh-ed25519 AAAAC3... test@example.com";
        let script = AddVmDialog::generate_startup_script(ssh_key, None); // None = automatic swap

        // Should be a bash script
        assert!(script.starts_with("#!/bin/bash"));

        // Should contain the SSH key
        assert!(script.contains(ssh_key));

        // Should set up SSH
        assert!(script.contains("mkdir -p /root/.ssh"));
        assert!(script.contains("authorized_keys"));

        // Should create swap
        assert!(script.contains("swap"));
    }

    #[test]
    fn test_validate_disk_size() {
        // Valid sizes
        assert!(validate_disk_size("10").is_ok());
        assert_eq!(validate_disk_size("10").unwrap(), 10);
        assert!(validate_disk_size("100").is_ok());
        assert!(validate_disk_size("65536").is_ok());

        // Invalid: too small
        assert_eq!(
            validate_disk_size("9").unwrap_err(),
            "Minimum disk size is 10 GB"
        );

        // Invalid: too large
        assert_eq!(
            validate_disk_size("65537").unwrap_err(),
            "Maximum disk size is 65536 GB"
        );

        // Invalid: not a number
        assert_eq!(
            validate_disk_size("abc").unwrap_err(),
            "Must be a valid number"
        );
        assert!(validate_disk_size("").is_err());
        assert!(validate_disk_size("-5").is_err());
    }

    #[test]
    fn test_with_platform_context() {
        use crate::api::gcp::oauth::OAuthResult;

        let oauth = OAuthResult {
            access_token: "test-token".to_string(),
            refresh_token: "test-refresh".to_string(),
            expires_at: 12345,
            email: None,
        };

        let dialog = AddVmDialog::with_platform_context(
            "TestPlatform".to_string(),
            "test-project".to_string(),
            oauth.clone(),
        );

        assert_eq!(dialog.platform_name, "TestPlatform");
        assert_eq!(dialog.selected_project_id, "test-project");
        assert!(dialog.oauth_result.is_some());
        assert_eq!(
            std::mem::discriminant(&dialog.state),
            std::mem::discriminant(&DialogState::ConfigureServer)
        );
    }

    #[test]
    fn test_show_loads_regions_if_empty() {
        use crate::api::gcp::oauth::OAuthResult;

        let oauth = OAuthResult {
            access_token: "test".to_string(),
            refresh_token: "test".to_string(),
            expires_at: 12345,
            email: None,
        };

        let mut dialog =
            AddVmDialog::with_platform_context("Test".to_string(), "project".to_string(), oauth);

        // State starts at ConfigureServer
        assert_eq!(
            std::mem::discriminant(&dialog.state),
            std::mem::discriminant(&DialogState::ConfigureServer)
        );

        dialog.show();

        // State should remain ConfigureServer
        assert_eq!(
            std::mem::discriminant(&dialog.state),
            std::mem::discriminant(&DialogState::ConfigureServer)
        );
    }

    #[test]
    fn test_get_fallback_images() {
        let images = get_fallback_images();

        assert_eq!(images.len(), 2);

        // Check Debian image
        assert_eq!(images[0].family.as_deref(), Some("debian-13"));
        assert_eq!(
            images[0].self_link,
            "projects/debian-cloud/global/images/family/debian-13"
        );

        // Check Ubuntu image
        assert_eq!(images[1].family.as_deref(), Some("ubuntu-2404-lts"));
        assert_eq!(
            images[1].self_link,
            "projects/ubuntu-os-cloud/global/images/family/ubuntu-2404-lts"
        );
    }

    #[test]
    fn test_validate_swap_size_empty() {
        assert_eq!(validate_swap_size(""), Ok(0));
    }

    #[test]
    fn test_validate_swap_size_valid_numbers() {
        assert_eq!(validate_swap_size("0"), Ok(0));
        assert_eq!(validate_swap_size("4"), Ok(4));
        assert_eq!(validate_swap_size("8"), Ok(8));
        assert_eq!(validate_swap_size("16"), Ok(16));
        assert_eq!(validate_swap_size("32"), Ok(32));
    }

    #[test]
    fn test_validate_swap_size_too_large() {
        assert!(validate_swap_size("33").is_err());
        assert!(validate_swap_size("100").is_err());
    }

    #[test]
    fn test_validate_swap_size_non_numeric() {
        assert!(validate_swap_size("abc").is_err());
        assert!(validate_swap_size("4.5").is_err());
        assert!(validate_swap_size("-1").is_err());
    }
}
