//! Platform actor implementation

use super::{DrawerRepository, PlatformCommand, PlatformEvent, VmInfo};
use crate::api::gcp::GcpRestClient;
use crate::calc::profile::ProfileContext;
use crate::config::AppConfig;
use crate::viewmodel::{runtime, ViewModelEvent};
use crate::{dure_debug, dure_error, dure_info, dure_warn};
use smol::channel::{Receiver, Sender};
use std::path::PathBuf;

pub struct PlatformActor {
    command_rx: Receiver<PlatformCommand>,
    event_tx: Sender<ViewModelEvent>,
    repository: DrawerRepository,
    profile: Option<ProfileContext>,
}

impl PlatformActor {
    pub fn new(
        command_rx: Receiver<PlatformCommand>,
        event_tx: Sender<ViewModelEvent>,
        profile: Option<ProfileContext>,
    ) -> Self {
        Self {
            command_rx,
            event_tx,
            repository: DrawerRepository::new(),
            profile,
        }
    }

    pub async fn run(mut self) {
        dure_info!("PlatformActor started");

        // Initialize repository (operation logs table)
        if let Err(e) = self.repository.init().await {
            dure_error!("PlatformActor: failed to initialize repository: {}", e);
        }

        loop {
            match self.command_rx.recv().await {
                Ok(cmd) => {
                    if let Err(e) = self.handle_command(cmd).await {
                        dure_error!("PlatformActor command failed: {}", e);
                    }
                }
                Err(_) => {
                    dure_info!("PlatformActor: channel closed, shutting down");
                    break;
                }
            }
        }
    }

    async fn handle_command(&mut self, cmd: PlatformCommand) -> anyhow::Result<()> {
        // Extract operation name for error reporting (before moving cmd)
        let operation = match &cmd {
            PlatformCommand::ListVMs { .. } => "list_vms",
            PlatformCommand::ScanExistingVMs { .. } => "scan_vms",
            PlatformCommand::CreateVM { .. } => "create_vm",
            PlatformCommand::DeleteVM { .. } => "delete_vm",
            PlatformCommand::CheckVmStaticIp { .. } => "check_vm_static_ip",
            PlatformCommand::RestartVM { .. } => "restart_vm",
            PlatformCommand::RegenerateVM { .. } => "regenerate_vm",
            PlatformCommand::UpdateFirewall { .. } => "update_firewall",
            PlatformCommand::FetchFirewallRules { .. } => "fetch_firewall_rules",
            PlatformCommand::CheckIpWhitelist { .. } => "check_ip_whitelist",
            PlatformCommand::UpdateFirewallRule { .. } => "update_firewall_rule",
            PlatformCommand::RemoveIpFromFirewall { .. } => "remove_ip_from_firewall",
            PlatformCommand::FlushFirewallRule { .. } => "flush_firewall_rule",
            PlatformCommand::CreateFirewallRule { .. } => "create_firewall_rule",
            PlatformCommand::DeleteFirewallRule { .. } => "delete_firewall_rule",
            PlatformCommand::FetchBilling { .. } => "fetch_billing",
            PlatformCommand::DiscoverBillingTable { .. } => "discover_billing_table",
            PlatformCommand::ListProjects { .. } => "list_projects",
            PlatformCommand::ListProjectsWithToken { .. } => "list_projects_with_token",
            PlatformCommand::SelectProject { .. } => "select_project",
            PlatformCommand::StartOAuth { .. } => "start_oauth",
            PlatformCommand::CompleteOAuth { .. } => "complete_oauth",
            PlatformCommand::AddPlatform { .. } => "add_platform",
            PlatformCommand::UpdatePlatformOAuth { .. } => "update_platform_oauth",
            PlatformCommand::DeletePlatform { .. } => "delete_platform",
            PlatformCommand::RefreshPlatform { .. } => "refresh_platform",
            PlatformCommand::RefreshAll => "refresh_all",
            PlatformCommand::CreateOperationLog { .. } => "create_operation_log",
            PlatformCommand::UpdateOperationLog { .. } => "update_operation_log",
        }
        .to_string();

        let result = match cmd {
            PlatformCommand::ListVMs {
                profile_config_path,
                platform_name,
            } => self.list_vms(profile_config_path, platform_name).await,
            PlatformCommand::ScanExistingVMs {
                profile_config_path,
                platform_name,
            } => {
                self.scan_existing_vms(profile_config_path, platform_name)
                    .await
            }
            PlatformCommand::CreateVM {
                platform_name,
                vm_name,
                zone,
                machine_type,
                source_image,
            } => {
                self.create_vm(platform_name, vm_name, zone, machine_type, source_image)
                    .await
            }
            PlatformCommand::DeleteVM {
                profile_config_path,
                platform_name,
                vm_name,
                zone,
                force,
                release_ip,
            } => {
                self.delete_vm(
                    profile_config_path,
                    platform_name,
                    vm_name,
                    zone,
                    force,
                    release_ip,
                )
                .await
            }
            PlatformCommand::CheckVmStaticIp {
                profile_config_path,
                platform_name,
                vm_name,
                zone,
                external_ip,
            } => {
                self.check_vm_static_ip(
                    profile_config_path,
                    platform_name,
                    vm_name,
                    zone,
                    external_ip,
                )
                .await
            }
            PlatformCommand::RestartVM {
                profile_config_path,
                platform_name,
                vm_name,
                zone,
            } => {
                self.restart_vm(profile_config_path, platform_name, vm_name, zone)
                    .await
            }
            PlatformCommand::RegenerateVM {
                profile_config_path,
                platform_name,
                vm_name,
                zone,
                profile_kdbx,
            } => {
                self.regenerate_vm(
                    profile_config_path,
                    platform_name,
                    vm_name,
                    zone,
                    profile_kdbx,
                )
                .await
            }
            PlatformCommand::UpdateFirewall {
                profile_config_path,
                platform_name,
                allow_ip,
            } => {
                self.update_firewall(profile_config_path, platform_name, allow_ip)
                    .await
            }
            PlatformCommand::FetchFirewallRules {
                profile_config_path,
                platform_name,
            } => {
                self.fetch_firewall_rules(profile_config_path, platform_name)
                    .await
            }
            PlatformCommand::CheckIpWhitelist {
                profile_config_path,
                platform_name,
            } => {
                self.check_ip_whitelist(profile_config_path, platform_name)
                    .await
            }
            PlatformCommand::UpdateFirewallRule {
                profile_config_path,
                platform_name,
                rule_name,
                add_ip,
            } => {
                self.update_firewall_rule(profile_config_path, platform_name, rule_name, add_ip)
                    .await
            }
            PlatformCommand::RemoveIpFromFirewall {
                profile_config_path,
                platform_name,
                rule_name,
                remove_ips,
            } => {
                self.remove_ip_from_firewall(
                    profile_config_path,
                    platform_name,
                    rule_name,
                    remove_ips,
                )
                .await
            }
            PlatformCommand::FlushFirewallRule {
                profile_config_path,
                platform_name,
                rule_name,
            } => {
                self.flush_firewall_rule(profile_config_path, platform_name, rule_name)
                    .await
            }
            PlatformCommand::CreateFirewallRule {
                profile_config_path,
                platform_name,
                rule_data,
            } => {
                self.create_firewall_rule(profile_config_path, platform_name, rule_data)
                    .await
            }
            PlatformCommand::DeleteFirewallRule {
                profile_config_path,
                platform_name,
                rule_name,
            } => {
                self.delete_firewall_rule(profile_config_path, platform_name, rule_name)
                    .await
            }
            PlatformCommand::FetchBilling {
                profile_config_path,
                platform_name,
                project_id,
                dataset,
                table,
            } => {
                self.fetch_billing(
                    profile_config_path,
                    platform_name,
                    project_id,
                    dataset,
                    table,
                )
                .await
            }
            PlatformCommand::DiscoverBillingTable {
                profile_config_path,
                platform_name,
                project_id,
            } => {
                self.discover_billing_table(profile_config_path, platform_name, project_id)
                    .await
            }
            PlatformCommand::ListProjects {
                profile_config_path,
                platform_name,
            } => self.list_projects(profile_config_path, platform_name).await,
            PlatformCommand::ListProjectsWithToken {
                access_token,
                temp_platform_id,
            } => {
                self.list_projects_with_token(access_token, temp_platform_id)
                    .await
            }
            PlatformCommand::SelectProject {
                profile_config_path,
                platform_name,
                project_id,
            } => {
                self.select_project(profile_config_path, platform_name, project_id)
                    .await
            }
            PlatformCommand::StartOAuth { platform_name } => self.start_oauth(platform_name).await,
            PlatformCommand::CompleteOAuth {
                platform_name,
                auth_code,
            } => self.complete_oauth(platform_name, auth_code).await,
            PlatformCommand::AddPlatform {
                profile_config_path,
                platform_type,
                oauth_access_token,
                oauth_refresh_token,
                oauth_token_expiry,
                connected_email,
                selected_project_id,
            } => {
                self.add_platform(
                    profile_config_path,
                    platform_type,
                    oauth_access_token,
                    oauth_refresh_token,
                    oauth_token_expiry,
                    connected_email,
                    selected_project_id,
                )
                .await
            }
            PlatformCommand::UpdatePlatformOAuth {
                profile_config_path,
                platform_name,
                oauth_access_token,
                oauth_refresh_token,
                oauth_token_expiry,
                connected_email,
            } => {
                self.update_platform_oauth(
                    profile_config_path,
                    platform_name,
                    oauth_access_token,
                    oauth_refresh_token,
                    oauth_token_expiry,
                    connected_email,
                )
                .await
            }
            PlatformCommand::DeletePlatform {
                profile_config_path,
                platform_name,
                delete_options,
            } => {
                self.delete_platform(profile_config_path, platform_name, delete_options)
                    .await
            }
            PlatformCommand::RefreshPlatform {
                profile_config_path,
                platform_name,
                profile_kdbx,
            } => {
                self.refresh_platform(profile_config_path, platform_name, profile_kdbx)
                    .await
            }
            PlatformCommand::CreateOperationLog {
                platform_name,
                operation_type,
                operation_subtype,
            } => {
                self.create_operation_log(platform_name, operation_type, operation_subtype)
                    .await
            }
            PlatformCommand::UpdateOperationLog {
                log_id,
                status,
                error_message,
            } => {
                self.update_operation_log(log_id, status, error_message)
                    .await
            }
            _ => {
                // Unimplemented commands
                Err(anyhow::anyhow!("Command not implemented: {:?}", cmd))
            }
        };

        if let Err(e) = result {
            self.send_error(&operation, e).await;
        }

        Ok(())
    }

    /// Helper to get config file path (Desktop)
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    fn get_config_path() -> anyhow::Result<PathBuf> {
        Ok(crate::get_app_config_dir()?.join("config.yml"))
    }

    /// Helper to get config file path (Android)
    #[cfg(target_os = "android")]
    fn get_config_path() -> anyhow::Result<PathBuf> {
        Ok(PathBuf::from(
            "/data/data/app.dure.installer/files/config.yml",
        ))
    }

    /// Helper to get config file path (WASM)
    #[cfg(target_arch = "wasm32")]
    fn get_config_path() -> anyhow::Result<PathBuf> {
        Ok(PathBuf::from(".dure/config.yml"))
    }

    /// Helper to load platform config by name
    #[cfg(not(target_arch = "wasm32"))]
    fn load_platform_config(
        platform_name: &str,
    ) -> anyhow::Result<(crate::config::CloudPlatformConfig, PathBuf)> {
        let config_path = Self::get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        dure_info!(
            depth = 2,
            "Looking for platform with project_id: {}",
            platform_name
        );
        dure_info!(
            depth = 2,
            "Found {} platforms in config",
            config.platforms.len()
        );
        for (idx, p) in config.platforms.iter().enumerate() {
            dure_info!(
                depth = 2,
                "Platform {}: type={}, project_id={:?}",
                idx,
                p.platform_type,
                p.gcp_selected_project_id
            );
        }

        let platform = config
            .platforms
            .into_iter()
            .find(|p| p.gcp_selected_project_id.as_deref() == Some(platform_name))
            .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?;
        Ok((platform, config_path))
    }

    async fn list_vms(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
    ) -> anyhow::Result<()> {
        self.send_progress("list_vms", 0.1, "Checking authentication...")
            .await;

        // Get valid access token (refreshes if expired) from profile config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        self.send_progress("list_vms", 0.2, "Loading platform config...")
            .await;

        // Load platform config
        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        self.send_progress("list_vms", 0.5, "Fetching VMs from GCP...")
            .await;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        // List all instances using aggregated API (much faster)
        let all_instances = runtime::unblock({
            let project_id = project_id.clone();
            move || -> anyhow::Result<Vec<crate::api::gcp::compute::Instance>> {
                let client = GcpRestClient::new(access_token);
                client.list_instances_aggregated(&project_id)
            }
        })
        .await?;

        // Convert to VmInfo
        let vm_infos: Vec<VmInfo> = all_instances
            .into_iter()
            .map(|vm| {
                let external_ip = vm.external_ip();
                VmInfo {
                    name: vm.name,
                    project_id: project_id.clone(),
                    zone: vm.zone,
                    external_ip,
                    status: vm.status,
                }
            })
            .collect();

        self.send_event(PlatformEvent::VMsListed {
            platform_name,
            vms: vm_infos,
        })
        .await;

        Ok(())
    }

    async fn scan_existing_vms(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
    ) -> anyhow::Result<()> {
        // Start scan_existing_vms operation (CUD operation - binds VMs to config)
        let log_id = self
            .start_operation("bind_vm", &platform_name, true)
            .await?;

        self.send_progress("scan_existing_vms", 0.1, "Checking authentication...")
            .await;

        // Get valid access token (refreshes if expired) from profile-specific config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        self.send_progress("scan_existing_vms", 0.2, "Loading platform config...")
            .await;
        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Loading platform configuration..."
        );

        // Load platform config from profile-specific path
        let project_id = runtime::unblock({
            let platform_name = platform_name.clone();
            let config_path = profile_config_path.clone();
            move || -> anyhow::Result<String> {
                let config = AppConfig::load_or_default(&config_path);
                let platform = config
                    .platforms
                    .iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?;
                let project_id = platform
                    .gcp_selected_project_id
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;
                Ok(project_id)
            }
        })
        .await?;

        self.send_progress("scan_existing_vms", 0.5, "Scanning VMs from all zones...")
            .await;
        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Scanning VMs from all zones..."
        );

        // List instances from ALL zones in one API call (fast!)
        let all_instances = runtime::unblock({
            let project_id = project_id.clone();
            let access_token = access_token.clone();
            move || -> anyhow::Result<Vec<crate::api::gcp::compute::Instance>> {
                let client = GcpRestClient::new(access_token);
                client.list_instances_aggregated(&project_id)
            }
        })
        .await?;

        self.send_progress("scan_existing_vms", 0.7, "Converting VM data...")
            .await;
        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Converting VM data..."
        );

        // Convert to VmInstance and save to profile-specific config
        let vm_count = runtime::unblock({
            let platform_name = platform_name.clone();
            let config_path = profile_config_path;
            move || -> anyhow::Result<usize> {
                let mut app_config = crate::config::AppConfig::load_or_default(&config_path);

                // Find the platform
                let platform = app_config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?;

                // Clear existing VMs
                platform.vms.clear();

                // Convert GCP Instances to VmInstance
                for instance in all_instances {
                    // Extract zone name from full zone URL
                    let zone = instance
                        .zone
                        .split('/')
                        .next_back()
                        .unwrap_or(&instance.zone)
                        .to_string();

                    // Extract region from zone (e.g., "us-central1-a" -> "us-central1")
                    let region = zone
                        .rsplit_once('-')
                        .map(|x| x.0)
                        .unwrap_or(&zone)
                        .to_string();

                    // Extract machine type from full URL
                    let machine_type = instance
                        .machine_type
                        .split('/')
                        .next_back()
                        .unwrap_or(&instance.machine_type)
                        .to_string();

                    let vm = crate::config::VmInstance {
                        name: instance.name.clone(),
                        instance_id: instance.id.clone(),
                        zone: zone.clone(),
                        gcp_region: region,
                        machine_type,
                        status: instance.status.clone(),
                        external_ip: instance.external_ip(),
                        internal_ip: instance.internal_ip(),
                        gcp_project_id: project_id.clone(),
                        gcp_billing_account: None, // Not available from instance data
                        created_at: chrono::Utc::now().timestamp(),
                        ssh_key_name: Some(format!("gcp.{}.{}", platform_name, instance.name)),
                    };

                    platform.vms.push(vm);
                }

                let vm_count = platform.vms.len();

                // Save config
                app_config.save(&config_path)?;

                dure_info!(
                    depth = 1,
                    project_id = &platform_name,
                    "Scanned and saved {} VMs to config",
                    vm_count
                );

                Ok(vm_count)
            }
        })
        .await?;

        self.send_progress(
            "scan_existing_vms",
            1.0,
            &format!("Scanned {} VMs", vm_count),
        )
        .await;

        // End operation successfully
        self.end_operation_success("bind_vm", &platform_name, log_id)
            .await?;

        self.send_event(PlatformEvent::VMsScanned {
            platform_name,
            vm_count,
        })
        .await;

        Ok(())
    }

    async fn create_vm(
        &mut self,
        platform_name: String,
        vm_name: String,
        zone: String,
        _machine_type: String,
        source_image: Option<String>,
    ) -> anyhow::Result<()> {
        // Start create_vm operation (CUD operation, with history)
        let log_id = self
            .start_operation("create_vm", &platform_name, true)
            .await?;

        self.send_progress("create_vm", 0.0, "Starting VM creation...")
            .await;

        let result: anyhow::Result<String> = async {
            let platform = runtime::unblock({
                let platform_name = platform_name.clone();
                move || Self::load_platform_config(&platform_name).map(|(p, _)| p)
            })
            .await?;

            let project_id = platform
                .gcp_selected_project_id
                .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;
            let access_token = platform
                .gcp_oauth_access_token
                .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;

            self.send_progress("create_vm", 0.3, "Creating VM instance...")
                .await;
            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Creating VM '{}' in zone '{}'...",
                vm_name,
                zone
            );

            let external_ip = runtime::unblock({
                let vm_name_clone = vm_name.clone();
                move || -> anyhow::Result<String> {
                    let client = GcpRestClient::new(access_token);

                    // Make sure Compute Engine API is enabled (first VM in a project)
                    client.ensure_service_enabled(
                        &project_id,
                        crate::api::gcp::serviceusage::COMPUTE_SERVICE,
                    )?;

                    // Create instance request with selected image (default debian-12)
                    let mut instance_req = crate::api::gcp::compute::InstanceRequest::debian_micro(
                        vm_name_clone.clone(),
                        zone.clone(),
                    );
                    if let Some(img) = source_image {
                        instance_req.disks[0].initialize_params.source_image = img;
                    }

                    let operation = client.create_instance(&project_id, &zone, &instance_req)?;

                    // Wait for operation to complete
                    let op_name = operation
                        .name
                        .split('/')
                        .next_back()
                        .unwrap_or(&operation.name);
                    client.wait_for_operation(&project_id, &zone, op_name, 120)?;

                    // Get instance details to fetch external IP
                    let instance = client.get_instance(&project_id, &zone, &vm_name_clone)?;
                    Ok(instance
                        .external_ip()
                        .unwrap_or_else(|| "pending".to_string()))
                }
            })
            .await?;

            Ok(external_ip)
        }
        .await;

        match result {
            Ok(external_ip) => {
                dure_info!(
                    depth = 1,
                    project_id = &platform_name,
                    "VM '{}' created successfully",
                    vm_name
                );
                self.end_operation_success("create_vm", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::VMCreated {
                    platform_name,
                    vm_name,
                    external_ip,
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("create_vm", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn delete_vm(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        vm_name: String,
        zone: String,
        force: bool,
        release_ip: Option<(String, String)>,
    ) -> anyhow::Result<()> {
        // Start delete_vm operation (CUD operation, with history)
        let log_id = self
            .start_operation("delete_vm", &platform_name, true)
            .await?;

        self.send_progress("delete_vm", 0.5, "Deleting VM...").await;

        let config = AppConfig::load_or_default(&profile_config_path);
        let platform = config
            .platforms
            .iter()
            .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
            .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?
            .clone();

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;
        let access_token = platform
            .gcp_oauth_access_token
            .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;

        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Deleting VM '{}' in zone '{}' (force={})...",
            vm_name,
            zone,
            force
        );

        let result = runtime::unblock({
            let vm_name_clone = vm_name.clone();
            let project_id_clone = project_id.clone();
            let release_ip_clone = release_ip.clone();
            move || -> anyhow::Result<()> {
                let client = GcpRestClient::new(access_token);
                let operation =
                    client.delete_instance(&project_id_clone, &zone, &vm_name_clone, force)?;

                // Wait for deletion to complete
                let op_name = operation
                    .name
                    .split('/')
                    .next_back()
                    .unwrap_or(&operation.name);
                client.wait_for_operation(&project_id_clone, &zone, op_name, 120)?;

                // Release static IP AFTER VM deletion is confirmed complete.
                // Doing this before wait_for_operation returns triggers GCP's
                // resourceInUseByAnotherResource error and the IP leaks.
                if let Some((region, address_name)) = release_ip_clone {
                    if let Err(e) = client.delete_address(&project_id_clone, &region, &address_name)
                    {
                        // ponytail: log & continue — VM is already gone, IP release is best-effort.
                        // Upgrade path: return a partial-success event if users need explicit UI feedback.
                        dure_warn!(
                            depth = 1,
                            project_id = &project_id_clone,
                            "Failed to release static IP {}: {}",
                            address_name,
                            e
                        );
                    } else {
                        dure_info!(
                            depth = 1,
                            project_id = &project_id_clone,
                            "Released static IP address: {}",
                            address_name
                        );
                    }
                }
                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                // End operation successfully
                self.end_operation_success("delete_vm", &platform_name, log_id)
                    .await?;

                self.send_event(PlatformEvent::VMDeleted {
                    platform_name,
                    vm_name,
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;

                Ok(())
            }
            Err(e) => {
                // End operation with error
                let _ = self
                    .end_operation_failed("delete_vm", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn restart_vm(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        vm_name: String,
        zone: String,
    ) -> anyhow::Result<()> {
        // Start restart_vm operation (CUD operation, with history)
        let log_id = self
            .start_operation("restart_vm", &platform_name, true)
            .await?;

        self.send_progress("restart_vm", 0.5, "Restarting VM...")
            .await;

        let config = AppConfig::load_or_default(&profile_config_path);
        let platform = config
            .platforms
            .iter()
            .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
            .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?
            .clone();

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;
        let access_token = platform
            .gcp_oauth_access_token
            .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;

        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Restarting VM '{}' in zone '{}'...",
            vm_name,
            zone
        );

        let result = runtime::unblock({
            let vm_name_clone = vm_name.clone();
            move || -> anyhow::Result<()> {
                let client = GcpRestClient::new(access_token);
                let operation = client.reset_instance(&project_id, &zone, &vm_name_clone)?;

                // Wait for reset to complete
                let op_name = operation
                    .name
                    .split('/')
                    .next_back()
                    .unwrap_or(&operation.name);
                client.wait_for_operation(&project_id, &zone, op_name, 120)?;
                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                dure_info!(
                    depth = 1,
                    project_id = &platform_name,
                    "VM {} restarted successfully",
                    vm_name
                );
                // End operation successfully
                self.end_operation_success("restart_vm", &platform_name, log_id)
                    .await?;

                self.send_event(PlatformEvent::VMRestarted {
                    platform_name,
                    vm_name,
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;

                Ok(())
            }
            Err(e) => {
                // End operation with error
                let _ = self
                    .end_operation_failed("restart_vm", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn check_vm_static_ip(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        vm_name: String,
        zone: String,
        external_ip: String,
    ) -> anyhow::Result<()> {
        // Get access token from profile config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path).await?;

        // Extract region from zone (e.g., "us-central1-a" -> "us-central1")
        let region = zone
            .rsplit_once('-')
            .map(|x| x.0)
            .unwrap_or(&zone)
            .to_string();

        // Check if IP is static
        let (has_static_ip, ip_address, ip_name) = runtime::unblock({
            let external_ip = external_ip.clone();
            let platform_name = platform_name.clone();
            move || -> anyhow::Result<(bool, Option<String>, Option<String>)> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                let addresses = client.list_addresses(&platform_name, &region)?;

                // Find address matching this IP
                if let Some(addr) = addresses.iter().find(|a| a.address == external_ip) {
                    Ok((true, Some(addr.address.clone()), Some(addr.name.clone())))
                } else {
                    Ok((false, None, None))
                }
            }
        })
        .await?;

        self.send_event(PlatformEvent::VmStaticIpChecked {
            platform_name,
            vm_name,
            has_static_ip,
            ip_address,
            ip_name,
        })
        .await;

        Ok(())
    }

    async fn regenerate_vm(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        vm_name: String,
        zone: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        self.send_progress("regenerate_vm", 0.3, "Regenerating VM...")
            .await;

        // Load platform config from profile-specific path
        let config = AppConfig::load_or_default(&profile_config_path);
        let platform = config
            .platforms
            .iter()
            .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
            .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?
            .clone();

        // Require profile DatabaseHandle (profile must be logged in)
        let handle = profile_kdbx.ok_or_else(|| {
            anyhow::anyhow!("Profile not logged in. Please login to your profile first.")
        })?;

        self.send_progress("regenerate_vm", 0.6, "Calling GCP API...")
            .await;

        // Regenerate VM using profile keyring
        let message = runtime::unblock({
            let mut platform = platform.clone();
            let zone = zone.clone();
            let handle = handle.clone();
            move || {
                let access_token = platform
                    .gcp_oauth_access_token
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;
                let client = GcpRestClient::new(access_token);
                crate::calc::gcp::hosting::regenerate_vm(&client, &mut platform, &zone, &handle)
            }
        })
        .await?;

        self.send_event(PlatformEvent::VMRegenerated {
            platform_name,
            vm_name,
            message,
        })
        .await;

        Ok(())
    }

    async fn update_firewall(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        allow_ip: String,
    ) -> anyhow::Result<()> {
        // Start update_firewall operation (CUD operation, with history)
        let log_id = self
            .start_operation("update_firewall", &platform_name, true)
            .await?;

        self.send_progress("update_firewall", 0.3, "Checking authentication...")
            .await;

        // Get valid access token (refreshes if expired)
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        self.send_progress("update_firewall", 0.5, "Updating firewall rules...")
            .await;

        // Get project ID
        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            move || Self::load_platform_config(&platform_name).map(|(p, _)| p)
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        self.log_to_tab(
            &platform_name,
            crate::viewmodel::logs::LogLevel::Info,
            format!("Adding IP {} to firewall whitelist...", allow_ip),
        );
        dure_info!(
            depth = 1,
            project_id = &project_id,
            "Starting firewall update for project '{}', IP: {}",
            project_id,
            allow_ip
        );

        // Execute firewall update
        let result = runtime::unblock({
            let allow_ip = allow_ip.clone();
            let project_id = project_id.clone();
            move || -> anyhow::Result<()> {
                let client = GcpRestClient::new(access_token);
                client.add_ip_to_firewall(&project_id, &allow_ip)?;
                Ok(())
            }
        })
        .await;

        // Log operation result
        match &result {
            Ok(_) => {
                self.end_operation_success("update_firewall", &platform_name, log_id)
                    .await?;
                dure_info!(
                    depth = 1,
                    project_id = &project_id,
                    "Firewall updated successfully for project '{}'",
                    project_id
                );
                self.send_event(PlatformEvent::FirewallUpdated {
                    platform_name,
                    whitelisted_ip: allow_ip,
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("update_firewall", &platform_name, log_id, e)
                    .await;
                dure_error!(
                    " Firewall update failed for project '{}': {}",
                    project_id,
                    format!("{:#}", e)
                );
            }
        }

        result
    }

    /// Helper: Format allowed/denied rules from GCP format to "protocol:port" strings
    fn format_allowed_denied(rules: &[crate::api::gcp::compute::FirewallAllowed]) -> Vec<String> {
        rules
            .iter()
            .flat_map(|rule| {
                let protocol = &rule.ip_protocol;
                if let Some(ports) = &rule.ports {
                    ports
                        .iter()
                        .map(|port| format!("{}:{}", protocol, port))
                        .collect()
                } else {
                    vec![protocol.clone()]
                }
            })
            .collect()
    }

    /// Helper: Extract network name from full GCP network URL
    fn extract_network_name(network_url: &Option<String>) -> String {
        network_url
            .as_ref()
            .and_then(|url| url.split('/').next_back())
            .unwrap_or("default")
            .to_string()
    }

    async fn fetch_firewall_rules(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
    ) -> anyhow::Result<()> {
        self.send_progress("fetch_firewall_rules", 0.3, "Fetching current IP...")
            .await;

        // Get current IP
        let current_ip = runtime::unblock(crate::api::gcp::get_current_ip).await?;

        self.send_progress("fetch_firewall_rules", 0.5, "Fetching firewall rules...")
            .await;

        // Get valid access token from profile config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        // Get project ID
        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        // Fetch firewall rules
        let rules = runtime::unblock({
            let project_id = project_id.clone();
            let current_ip = current_ip.clone();
            move || -> anyhow::Result<Vec<crate::viewmodel::platform::FullFirewallRule>> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                let gcp_rules = client.list_firewall_rules(&project_id)?;

                let rules = gcp_rules
                    .into_iter()
                    .map(|rule| {
                        let allows_ssh = rule.allowed.iter().any(|a| {
                            let proto = a.ip_protocol.to_lowercase();
                            (proto == "tcp"
                                && a.ports
                                    .as_ref()
                                    .is_some_and(|ports| ports.iter().any(|p| p == "22")))
                                || proto == "all"
                        });

                        let source_ranges = rule.source_ranges.clone().unwrap_or_default();
                        let ip_included =
                            crate::api::gcp::ip_in_ranges(&current_ip, &source_ranges);

                        crate::viewmodel::platform::FullFirewallRule {
                            name: rule.name.clone(),
                            network: Self::extract_network_name(&rule.network),
                            direction: rule.direction.unwrap_or_else(|| "INGRESS".to_string()),
                            priority: rule.priority.unwrap_or(1000),
                            source_ranges,
                            dest_ranges: rule.destination_ranges.unwrap_or_default(),
                            allowed: Self::format_allowed_denied(&rule.allowed),
                            denied: Self::format_allowed_denied(&rule.denied),
                            source_tags: rule.source_tags.unwrap_or_default(),
                            source_service_accounts: rule
                                .source_service_accounts
                                .unwrap_or_default(),
                            target_tags: rule.target_tags.unwrap_or_default(),
                            target_service_accounts: rule
                                .target_service_accounts
                                .unwrap_or_default(),
                            ip_included,
                            allows_ssh,
                        }
                    })
                    .collect();

                Ok(rules)
            }
        })
        .await?;

        self.send_event(PlatformEvent::FirewallRulesFetched {
            platform_name,
            rules,
            current_ip,
        })
        .await;

        Ok(())
    }

    async fn check_ip_whitelist(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
    ) -> anyhow::Result<()> {
        // Get current IP
        let current_ip = runtime::unblock(crate::api::gcp::get_current_ip).await?;

        // Get valid access token from profile config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        // Get project ID
        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        // Check if IP is whitelisted
        let whitelisted = runtime::unblock({
            let project_id = project_id.clone();
            let current_ip = current_ip.clone();
            move || -> anyhow::Result<bool> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                client.check_ip_whitelisted(&project_id, &current_ip)
            }
        })
        .await?;

        self.send_event(PlatformEvent::IpWhitelistChecked {
            platform_name,
            whitelisted,
            current_ip,
        })
        .await;

        Ok(())
    }

    async fn update_firewall_rule(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        rule_name: String,
        add_ip: String,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("edit_firewall_rule", &platform_name, true)
            .await?;

        self.send_progress("update_firewall_rule", 0.5, "Updating firewall rule...")
            .await;

        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        // Update the specific firewall rule
        let result = runtime::unblock({
            let project_id = project_id.clone();
            let rule_name = rule_name.clone();
            let add_ip = add_ip.clone();
            move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                let rules = client.list_firewall_rules(&project_id)?;

                let rule = rules
                    .iter()
                    .find(|r| r.name == rule_name)
                    .ok_or_else(|| anyhow::anyhow!("Firewall rule '{}' not found", rule_name))?;

                let mut updated_ranges = rule.source_ranges.clone().unwrap_or_default();
                let ip_cidr = format!("{}/32", add_ip);

                if !updated_ranges.contains(&ip_cidr) {
                    updated_ranges.push(ip_cidr);

                    let body = serde_json::json!({
                        "sourceRanges": updated_ranges,
                    });

                    let url = format!(
                        "{}/projects/{}/global/firewalls/{}",
                        crate::api::gcp::GCP_COMPUTE_API_BASE,
                        project_id,
                        rule_name
                    );

                    let response = client.patch(&url, &body.to_string())?;
                    let status = response.status();

                    if status != 200 && status != 202 {
                        let response_text = response.into_string().unwrap_or_default();
                        return Err(anyhow::anyhow!(
                            "Failed to update firewall rule (status {}): {}",
                            status,
                            response_text
                        ));
                    }
                }

                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                self.end_operation_success("edit_firewall_rule", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::FirewallRuleUpdated {
                    platform_name,
                    rule_name,
                    operation: "add_ip".to_string(),
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("edit_firewall_rule", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn remove_ip_from_firewall(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        rule_name: String,
        remove_ips: Vec<String>,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("edit_firewall_rule", &platform_name, true)
            .await?;

        self.send_progress("remove_ip_from_firewall", 0.5, "Removing IPs...")
            .await;

        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        let result = runtime::unblock({
            let project_id = project_id.clone();
            let rule_name = rule_name.clone();
            move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                let rules = client.list_firewall_rules(&project_id)?;

                let rule = rules
                    .iter()
                    .find(|r| r.name == rule_name)
                    .ok_or_else(|| anyhow::anyhow!("Firewall rule '{}' not found", rule_name))?;

                let mut updated_ranges = rule.source_ranges.clone().unwrap_or_default();
                updated_ranges.retain(|ip| !remove_ips.contains(ip));

                let body = serde_json::json!({
                    "sourceRanges": updated_ranges,
                });

                let url = format!(
                    "{}/projects/{}/global/firewalls/{}",
                    crate::api::gcp::GCP_COMPUTE_API_BASE,
                    project_id,
                    rule_name
                );

                let response = client.patch(&url, &body.to_string())?;
                let status = response.status();

                if status != 200 && status != 202 {
                    let response_text = response.into_string().unwrap_or_default();
                    return Err(anyhow::anyhow!(
                        "Failed to update firewall rule (status {}): {}",
                        status,
                        response_text
                    ));
                }

                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                self.end_operation_success("edit_firewall_rule", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::FirewallRuleUpdated {
                    platform_name,
                    rule_name,
                    operation: "remove_ip".to_string(),
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("edit_firewall_rule", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn flush_firewall_rule(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        rule_name: String,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("edit_firewall_rule", &platform_name, true)
            .await?;

        self.send_progress("flush_firewall_rule", 0.5, "Flushing firewall rule...")
            .await;

        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        let result = runtime::unblock({
            let project_id = project_id.clone();
            let rule_name = rule_name.clone();
            move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);

                let body = serde_json::json!({
                    "sourceRanges": Vec::<String>::new(),
                });

                let url = format!(
                    "{}/projects/{}/global/firewalls/{}",
                    crate::api::gcp::GCP_COMPUTE_API_BASE,
                    project_id,
                    rule_name
                );

                let response = client.patch(&url, &body.to_string())?;
                let status = response.status();

                if status != 200 && status != 202 {
                    let response_text = response.into_string().unwrap_or_default();
                    return Err(anyhow::anyhow!(
                        "Failed to flush firewall rule (status {}): {}",
                        status,
                        response_text
                    ));
                }

                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                self.end_operation_success("edit_firewall_rule", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::FirewallRuleUpdated {
                    platform_name,
                    rule_name,
                    operation: "flush".to_string(),
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("edit_firewall_rule", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn create_firewall_rule(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        rule_data: super::FirewallRuleData,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("add_firewall_rule", &platform_name, true)
            .await?;

        self.send_progress("create_firewall_rule", 0.3, "Creating firewall rule...")
            .await;

        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        let rule_name = rule_data.name.clone();

        let result = runtime::unblock({
            let project_id = project_id.clone();
            move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);

                // Convert FirewallRuleData to GCP FirewallRequest
                let mut allowed = Vec::new();
                for rule_str in &rule_data.allowed {
                    if rule_str.is_empty() {
                        continue;
                    }
                    let parts: Vec<&str> = rule_str.split(':').collect();
                    if parts.len() == 2 {
                        allowed.push(crate::api::gcp::compute::FirewallAllowed {
                            ip_protocol: parts[0].to_string(),
                            ports: Some(vec![parts[1].to_string()]),
                        });
                    } else {
                        allowed.push(crate::api::gcp::compute::FirewallAllowed {
                            ip_protocol: rule_str.to_string(),
                            ports: None,
                        });
                    }
                }

                let network_name = if rule_data.network.is_empty() {
                    "default".to_string()
                } else {
                    rule_data.network.clone()
                };
                let firewall_request = crate::api::gcp::compute::FirewallRequest {
                    name: rule_data.name,
                    description: Some("Created via Dure".to_string()),
                    network: format!("global/networks/{}", network_name),
                    direction: rule_data.direction,
                    priority: rule_data.priority,
                    target_tags: rule_data.target_tags,
                    allowed,
                    source_ranges: rule_data.source_ranges,
                    dest_ranges: rule_data.dest_ranges,
                };

                client.create_firewall(&project_id, &firewall_request)?;
                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                self.end_operation_success("add_firewall_rule", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::FirewallRuleUpdated {
                    platform_name,
                    rule_name,
                    operation: "create".to_string(),
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("add_firewall_rule", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn delete_firewall_rule(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        rule_name: String,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("delete_firewall_rule", &platform_name, true)
            .await?;

        self.send_progress("delete_firewall_rule", 0.3, "Deleting firewall rule...")
            .await;

        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path.clone())
                .await?;

        let platform = runtime::unblock({
            let platform_name = platform_name.clone();
            let profile_config_path = profile_config_path.clone();
            move || {
                let config = AppConfig::load_or_default(&profile_config_path);
                config
                    .platforms
                    .into_iter()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))
            }
        })
        .await?;

        let project_id = platform
            .gcp_selected_project_id
            .ok_or_else(|| anyhow::anyhow!("No GCP project selected"))?;

        let result = runtime::unblock({
            let project_id = project_id.clone();
            let rule_name = rule_name.clone();
            move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                client.delete_firewall(&project_id, &rule_name)?;
                Ok(())
            }
        })
        .await;

        match result {
            Ok(_) => {
                self.end_operation_success("delete_firewall_rule", &platform_name, log_id)
                    .await?;
                self.send_event(PlatformEvent::FirewallRuleUpdated {
                    platform_name,
                    rule_name,
                    operation: "delete".to_string(),
                    focus_tab: Some(crate::viewmodel::platform::DrawerTab::Logs),
                })
                .await;
                Ok(())
            }
            Err(e) => {
                let _ = self
                    .end_operation_failed("delete_firewall_rule", &platform_name, log_id, &e)
                    .await;
                Err(e)
            }
        }
    }

    async fn fetch_billing(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        project_id: String,
        dataset: String,
        table: String,
    ) -> anyhow::Result<()> {
        let log_id = self
            .start_operation("fetch_billing", &platform_name, false)
            .await?;

        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "fetch_billing: platform={}, project={}, dataset={}, table={}",
            platform_name,
            project_id,
            dataset,
            table
        );

        self.send_progress("fetch_billing", 0.3, "Checking authentication...")
            .await;

        // Get valid access token (refreshes if expired) from profile-specific config
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path).await?;
        dure_debug!("[ACTOR] Got valid access token");

        self.send_progress("fetch_billing", 0.5, "Fetching billing data...")
            .await;

        let records = runtime::unblock(
            move || -> anyhow::Result<Vec<crate::api::gcp::bigquery::BillingRecord>> {
                dure_debug!("[ACTOR] Calling BigQuery API...");
                let client = GcpRestClient::new(access_token);
                let result = client.get_current_month_billing(&project_id, &dataset, &table);
                match &result {
                    Ok(records) => dure_info!(
                        depth = 2,
                        "BigQuery returned {} billing records",
                        records.len()
                    ),
                    Err(e) => dure_error!(depth = 2, "BigQuery API failed: {}", e),
                }
                result
            },
        )
        .await?;

        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "Sending BillingFetched event with {} records",
            records.len()
        );
        self.send_event(PlatformEvent::BillingFetched {
            platform_name: platform_name.clone(),
            records,
        })
        .await;
        dure_info!(
            depth = 1,
            project_id = &platform_name,
            "BillingFetched event sent for platform '{}'",
            platform_name
        );

        self.end_operation_success("fetch_billing", &platform_name, log_id)
            .await?;

        Ok(())
    }

    async fn discover_billing_table(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        project_id: String,
    ) -> anyhow::Result<()> {
        // Get access token from profile config (already validated during OAuth)
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path).await?;

        // Discover billing table
        let (dataset, table) = runtime::unblock({
            move || -> anyhow::Result<(String, String)> {
                let client = crate::api::gcp::GcpRestClient::new(access_token);
                client.discover_billing_table(&project_id)
            }
        })
        .await?;

        self.send_event(PlatformEvent::BillingTableDiscovered {
            platform_name,
            dataset,
            table,
        })
        .await;

        Ok(())
    }

    async fn list_projects(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
    ) -> anyhow::Result<()> {
        self.send_progress("list_projects", 0.2, "Checking authentication...")
            .await;

        // Get valid access token (refreshes if expired)
        let (access_token, _) =
            Self::get_valid_access_token_from_config(&platform_name, profile_config_path).await?;

        self.send_progress("list_projects", 0.4, "Fetching GCP projects...")
            .await;

        self.send_progress("list_projects", 0.6, "Retrieving project list...")
            .await;

        // Fetch projects from GCP
        let project_list = runtime::unblock({
            move || {
                let client = GcpRestClient::new(access_token);
                client.list_projects(None)
            }
        })
        .await?;

        // Convert to (id, name) tuples
        let projects: Vec<(String, String)> = project_list
            .projects
            .into_iter()
            .map(|p| {
                let name = p.display_name().to_string();
                (p.id().to_string(), name)
            })
            .collect();

        self.send_event(PlatformEvent::ProjectsListed {
            platform_name,
            projects,
        })
        .await;

        Ok(())
    }

    async fn list_projects_with_token(
        &mut self,
        access_token: String,
        temp_platform_id: String,
    ) -> anyhow::Result<()> {
        self.send_progress("list_projects", 0.4, "Fetching GCP projects...")
            .await;

        // Fetch projects from GCP using provided token (no config lookup)
        let project_list = runtime::unblock({
            move || {
                let client = GcpRestClient::new(access_token);
                client.list_projects(None)
            }
        })
        .await?;

        // Convert to (id, name) tuples
        let projects: Vec<(String, String)> = project_list
            .projects
            .into_iter()
            .map(|p| {
                let name = p.display_name().to_string();
                (p.id().to_string(), name)
            })
            .collect();

        self.send_event(PlatformEvent::ProjectsListed {
            platform_name: temp_platform_id,
            projects,
        })
        .await;

        Ok(())
    }

    async fn select_project(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        project_id: String,
    ) -> anyhow::Result<()> {
        self.send_progress("select_project", 0.5, "Updating project selection...")
            .await;

        // Update config
        runtime::unblock({
            let platform_name = platform_name.clone();
            let project_id = project_id.clone();
            let config_path = profile_config_path;
            move || -> anyhow::Result<()> {
                let mut config = AppConfig::load_or_default(&config_path);

                if let Some(platform) = config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_ref() == Some(&platform_name))
                {
                    platform.gcp_selected_project_id = Some(project_id.clone());
                    config.save(&config_path)?;
                } else {
                    return Err(anyhow::anyhow!("Platform '{}' not found", platform_name));
                }

                Ok(())
            }
        })
        .await?;

        self.send_event(PlatformEvent::ProjectSelected {
            platform_name,
            project_id,
        })
        .await;

        Ok(())
    }

    async fn start_oauth(&mut self, platform_name: String) -> anyhow::Result<()> {
        self.send_progress("start_oauth", 0.2, "Starting OAuth flow...")
            .await;

        // TODO: OAuth flow requires browser interaction and is complex
        // The current implementation uses poll_promise with run_oauth_flow()
        // which handles: auth URL generation, browser launch, callback server,
        // token exchange, and user info fetching all in one blocking operation.
        //
        // For now, return a placeholder URL. The UI should continue using
        // poll_promise for OAuth until this is properly refactored.
        let auth_url = "https://accounts.google.com/o/oauth2/auth?...".to_string();

        self.send_event(PlatformEvent::OAuthStarted {
            platform_name,
            auth_url,
        })
        .await;

        Ok(())
    }

    async fn complete_oauth(
        &mut self,
        platform_name: String,
        _auth_code: String,
    ) -> anyhow::Result<()> {
        self.send_progress("complete_oauth", 0.3, "Completing OAuth...")
            .await;

        // TODO: OAuth completion is handled by run_oauth_flow() in the current implementation
        // which runs a callback server and exchanges the auth code for tokens.
        // This needs proper refactoring to work with the actor pattern.
        //
        // For now, return a placeholder. The UI should continue using poll_promise.
        let email = "user@example.com".to_string();

        self.send_event(PlatformEvent::OAuthCompleted {
            platform_name,
            email,
        })
        .await;

        Ok(())
    }

    async fn add_platform(
        &mut self,
        profile_config_path: PathBuf,
        platform_type: String,
        oauth_access_token: Option<String>,
        oauth_refresh_token: Option<String>,
        oauth_token_expiry: Option<i64>,
        connected_email: Option<String>,
        selected_project_id: Option<String>,
    ) -> anyhow::Result<()> {
        self.send_progress("add_platform", 0.5, "Adding platform...")
            .await;

        runtime::unblock({
            let platform_type = platform_type.clone();
            let selected_project_id = selected_project_id.clone();
            let config_path = profile_config_path;
            move || -> anyhow::Result<()> {
                let mut app_config = crate::config::AppConfig::load_or_default(&config_path);

                // Check if platform already exists (by project_id)
                if let Some(ref project_id) = selected_project_id {
                    if app_config
                        .platforms
                        .iter()
                        .any(|p| p.gcp_selected_project_id.as_ref() == Some(project_id))
                    {
                        anyhow::bail!("Platform with project '{}' already exists", project_id);
                    }
                }

                // Get project_id for audit before moving selected_project_id
                let project_id_for_audit = selected_project_id
                    .as_deref()
                    .unwrap_or("unknown")
                    .to_string();

                // Create new platform
                let platform = crate::config::CloudPlatformConfig {
                    platform_type: platform_type.clone(),
                    gcp_oauth_access_token: oauth_access_token,
                    gcp_oauth_refresh_token: oauth_refresh_token,
                    gcp_oauth_token_expiry: oauth_token_expiry,
                    gcp_connected_email: connected_email,
                    gcp_selected_project_id: selected_project_id,
                    api_token: None,
                    service_account_json: None,
                    vms: Vec::new(),
                    cached_total_project_count: None,
                    cached_vm_status: None,
                    cached_firewall_status: None,
                    cached_vm_external_ip: None,
                    last_status_refresh: None,
                    cached_ssh_connection_success: None,
                    cached_ssh_connection_message: None,
                    bound_domain: None,
                    needs_reauth: Some(false),
                    name: String::new(),
                };

                // Add to config
                app_config.platforms.push(platform);

                // Save config
                app_config.save(&config_path)?;

                // Record audit event
                let _ = crate::calc::audit::push_gui(
                    "system",
                    "desktop",
                    "platform add",
                    &project_id_for_audit,
                );

                Ok(())
            }
        })
        .await?;

        self.send_progress("add_platform", 1.0, "Platform added")
            .await;

        self.send_event(PlatformEvent::PlatformAdded {
            platform_name: selected_project_id.unwrap_or_default(),
            platform_type,
        })
        .await;

        Ok(())
    }

    async fn update_platform_oauth(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        oauth_access_token: String,
        oauth_refresh_token: String,
        oauth_token_expiry: i64,
        connected_email: String,
    ) -> anyhow::Result<()> {
        self.send_progress("update_platform_oauth", 0.5, "Updating OAuth tokens...")
            .await;

        let connected_email_for_event = connected_email.clone();

        runtime::unblock({
            let platform_name = platform_name.clone();
            let config_path = profile_config_path;
            move || -> anyhow::Result<()> {
                let mut app_config = crate::config::AppConfig::load_or_default(&config_path);

                // Find existing platform
                let platform = app_config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_ref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?;

                // Update OAuth tokens
                platform.gcp_oauth_access_token = Some(oauth_access_token);
                platform.gcp_oauth_refresh_token = Some(oauth_refresh_token);
                platform.gcp_oauth_token_expiry = Some(oauth_token_expiry);
                platform.gcp_connected_email = Some(connected_email);
                platform.needs_reauth = Some(false);

                // Save config
                app_config.save(&config_path)?;

                // Record audit event
                let _ = crate::calc::audit::push_gui(
                    "system",
                    "desktop",
                    "platform oauth update",
                    &platform_name,
                );

                Ok(())
            }
        })
        .await?;

        self.send_progress("update_platform_oauth", 1.0, "OAuth tokens updated")
            .await;

        self.send_event(PlatformEvent::PlatformOAuthUpdated {
            platform_name,
            connected_email: connected_email_for_event,
        })
        .await;

        Ok(())
    }

    async fn delete_platform(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        delete_options: crate::viewmodel::platform::DeleteOptions,
    ) -> anyhow::Result<()> {
        // Only get access token if we need to delete cloud resources
        let needs_cloud_access = delete_options.delete_vms || delete_options.delete_project;

        let access_token = if needs_cloud_access {
            self.send_progress("delete_platform", 0.2, "Checking authentication...")
                .await;

            // Get valid access token (refreshes if expired) from profile config
            match Self::get_valid_access_token_from_config(
                &platform_name,
                profile_config_path.clone(),
            )
            .await
            {
                Ok((token, _)) => Some(token),
                Err(e) => {
                    // If token refresh fails (e.g., expired refresh token), we can still
                    // delete the local config, but can't delete cloud resources
                    if needs_cloud_access {
                        return Err(anyhow::anyhow!(
                            "Cannot delete cloud resources without valid authentication.\n\
                             Your tokens have expired. To delete VMs/project from GCP:\n\
                             1. Reconnect your Google account first\n\
                             2. Then delete the platform\n\n\
                             Or uncheck 'Delete VMs' and 'Delete Project' to only remove local config.\n\n\
                             Error: {}", e
                        ));
                    }
                    None
                }
            }
        } else {
            None
        };

        self.send_progress("delete_platform", 0.25, "Preparing deletion...")
            .await;

        // Get platform data only if we need to delete cloud resources
        let (project_id, vms) = if delete_options.delete_vms || delete_options.delete_project {
            runtime::unblock({
                let platform_name = platform_name.clone();
                let config_path = profile_config_path.clone();
                move || -> anyhow::Result<(String, Vec<crate::config::VmInstance>)> {
                    let app_config = crate::config::AppConfig::load_or_default(&config_path);

                    // Find platform
                    // Handle "unknown" case: UI uses "unknown" when gcp_selected_project_id is None
                    let platform = if platform_name == "unknown" {
                        app_config
                            .platforms
                            .iter()
                            .find(|p| p.gcp_selected_project_id.is_none())
                            .ok_or_else(|| {
                                anyhow::anyhow!("Platform with no project_id not found")
                            })?
                    } else {
                        app_config
                            .platforms
                            .iter()
                            .find(|p| p.gcp_selected_project_id.as_ref() == Some(&platform_name))
                            .ok_or_else(|| {
                                anyhow::anyhow!("Platform '{}' not found", platform_name)
                            })?
                    };

                    let project_id = platform
                        .gcp_selected_project_id
                        .clone()
                        .ok_or_else(|| anyhow::anyhow!("No project selected for platform"))?;
                    let vms = platform.vms.clone();

                    Ok((project_id, vms))
                }
            })
            .await?
        } else {
            // No cloud operations needed, skip platform data retrieval
            (platform_name.clone(), Vec::new())
        };

        // Delete VMs from GCP if requested
        if delete_options.delete_vms && !vms.is_empty() {
            self.send_progress("delete_platform", 0.5, "Deleting VMs from GCP...")
                .await;

            let token = access_token
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Access token required but not available"))?;

            for vm in &vms {
                let vm_name = vm.name.clone();
                let vm_name_for_error = vm_name.clone();
                let zone = vm.zone.clone();
                let token = token.clone();
                let proj_id = project_id.clone();

                runtime::unblock(move || -> anyhow::Result<()> {
                    let client = crate::api::gcp::GcpRestClient::new(token);
                    client.delete_instance(&proj_id, &zone, &vm_name, false)?;
                    Ok(())
                })
                .await
                .map_err(|e| {
                    anyhow::anyhow!("Failed to delete VM '{}': {}", vm_name_for_error, e)
                })?;
            }
        }

        // Delete GCP project if requested
        if delete_options.delete_project {
            self.send_progress("delete_platform", 0.75, "Deleting GCP project...")
                .await;

            let token = access_token
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Access token required but not available"))?;
            let token = token.clone();
            let proj_id = project_id.clone();

            runtime::unblock(move || -> anyhow::Result<()> {
                let client = crate::api::gcp::GcpRestClient::new(token);
                client.delete_project(&proj_id)?;
                Ok(())
            })
            .await
            .map_err(|e| anyhow::anyhow!("Failed to delete project '{}': {}", project_id, e))?;
        }

        // Remove from local config
        let vm_count = runtime::unblock({
            let platform_name = platform_name.clone();
            let config_path = profile_config_path;
            move || -> anyhow::Result<usize> {
                let mut app_config = crate::config::AppConfig::load_or_default(&config_path);

                // Find and remove platform
                // Handle "unknown" case: UI uses "unknown" when gcp_selected_project_id is None
                let platform_idx = if platform_name == "unknown" {
                    // Search for first platform with no project_id
                    app_config
                        .platforms
                        .iter()
                        .position(|p| p.gcp_selected_project_id.is_none())
                        .ok_or_else(|| anyhow::anyhow!("Platform with no project_id not found"))?
                } else {
                    // Normal case: search by project_id
                    app_config
                        .platforms
                        .iter()
                        .position(|p| p.gcp_selected_project_id.as_ref() == Some(&platform_name))
                        .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?
                };

                let platform = app_config.platforms.remove(platform_idx);
                let vm_count = platform.vms.len();

                // Save config
                app_config.save(&config_path)?;

                // Record audit event
                let _ = crate::calc::audit::push_gui(
                    "system",
                    "desktop",
                    "platform delete",
                    &format!("{} ({} VMs)", platform_name, vm_count),
                );

                Ok(vm_count)
            }
        })
        .await?;

        self.send_progress("delete_platform", 1.0, "Platform deleted")
            .await;

        self.send_event(PlatformEvent::PlatformDeleted {
            platform_name,
            vm_count,
        })
        .await;

        Ok(())
    }

    /// Helper to get a valid access token, refreshing if expired
    #[cfg(not(target_arch = "wasm32"))]
    async fn get_valid_access_token(platform_name: &str) -> anyhow::Result<(String, PathBuf)> {
        runtime::unblock({
            let platform_name = platform_name.to_string();
            move || -> anyhow::Result<(String, PathBuf)> {
                let config_path = Self::get_config_path()?;
                let mut config = AppConfig::load_or_default(&config_path);

                dure_info!(depth = 2, "[get_valid_access_token] Looking for platform: {}", platform_name);
                dure_info!(depth = 2, "[get_valid_access_token] Config has {} platforms", config.platforms.len());

                let platform = config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?;

                // Check if we have tokens
                let access_token = platform
                    .gcp_oauth_access_token
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;
                let refresh_token = platform
                    .gcp_oauth_refresh_token
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("No refresh token available"))?;

                // Check if token is expired (with 5 minute buffer)
                let now = chrono::Utc::now().timestamp();
                let expiry = platform.gcp_oauth_token_expiry.unwrap_or(0);
                let needs_refresh = expiry <= now + 300; // Refresh if expires in < 5 minutes

                if needs_refresh {
                    dure_info!(depth = 2, "Access token expired or expiring soon, refreshing...");

                    // Get OAuth credentials
                    let oauth_handler = crate::api::gcp::oauth::OAuthHandler::default();

                    // Refresh the token
                    match crate::api::gcp::oauth::refresh_access_token(
                        oauth_handler.client_id(),
                        oauth_handler.client_secret(),
                        refresh_token,
                    ) {
                        Ok(oauth_result) => {
                            // Update platform config with new token
                            platform.gcp_oauth_access_token = Some(oauth_result.access_token.clone());
                            platform.gcp_oauth_token_expiry = Some(oauth_result.expires_at as i64);
                            platform.needs_reauth = Some(false); // Clear flag on successful refresh
                            // Keep the existing refresh token (it doesn't change)

                            // Save config
                            config.save(&config_path)?;

                            dure_info!(depth = 2, "Access token refreshed successfully");
                            Ok((oauth_result.access_token, config_path))
                        }
                        Err(e) => {
                            use crate::api::gcp::oauth::TokenRefreshError;

                            // Check if the error is due to expired/revoked refresh token
                            if matches!(e, TokenRefreshError::InvalidGrant(_)) {
                                dure_error!("Refresh token has expired or been revoked. Setting needs_reauth flag...");

                                // Set needs_reauth flag
                                platform.needs_reauth = Some(true);

                                // Save config with needs_reauth flag
                                config.save(&config_path)?;

                                return Err(anyhow::anyhow!(
                                    "Your Google Cloud authentication has expired. Please re-authenticate:\n\
                                     1. Click the 'Re-auth' button in the Platform tab\n\
                                     2. Sign in with Google again\n\
                                     3. Grant permissions to Dure\n\n\
                                     This happens when refresh tokens expire after 6 months of inactivity or are revoked."
                                ));
                            }

                            // Other refresh errors - propagate as-is
                            Err(anyhow::anyhow!("Token refresh failed: {}", e))
                        }
                    }
                } else {
                    Ok((access_token.clone(), config_path))
                }
            }
        })
        .await
    }

    /// Helper to get a valid access token from a specific config file, refreshing if expired
    #[cfg(not(target_arch = "wasm32"))]
    async fn get_valid_access_token_from_config(
        platform_name: &str,
        config_path: PathBuf,
    ) -> anyhow::Result<(String, PathBuf)> {
        runtime::unblock({
            let platform_name = platform_name.to_string();
            move || -> anyhow::Result<(String, PathBuf)> {
                let mut config = AppConfig::load_or_default(&config_path);

                let platform = config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                    .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found in profile config", platform_name))?;

                // Check if we have tokens
                let access_token = platform
                    .gcp_oauth_access_token
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("Not authenticated with GCP"))?;
                let refresh_token = platform
                    .gcp_oauth_refresh_token
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("No refresh token available"))?;

                // Check if token is expired (with 5 minute buffer)
                let now = chrono::Utc::now().timestamp();
                let expiry = platform.gcp_oauth_token_expiry.unwrap_or(0);
                let needs_refresh = expiry <= now + 300; // Refresh if expires in < 5 minutes

                if needs_refresh {
                    dure_info!(depth = 2, "Access token expired or expiring soon, refreshing...");

                    // Get OAuth credentials
                    let oauth_handler = crate::api::gcp::oauth::OAuthHandler::default();

                    // Refresh the token
                    match crate::api::gcp::oauth::refresh_access_token(
                        oauth_handler.client_id(),
                        oauth_handler.client_secret(),
                        refresh_token,
                    ) {
                        Ok(oauth_result) => {
                            // Update platform config with new token
                            platform.gcp_oauth_access_token = Some(oauth_result.access_token.clone());
                            platform.gcp_oauth_token_expiry = Some(oauth_result.expires_at as i64);
                            platform.needs_reauth = Some(false); // Clear flag on successful refresh
                            // Keep the existing refresh token (it doesn't change)

                            // Save config
                            config.save(&config_path)?;

                            dure_info!(depth = 2, "Access token refreshed successfully");
                            Ok((oauth_result.access_token, config_path))
                        }
                        Err(e) => {
                            use crate::api::gcp::oauth::TokenRefreshError;

                            // Check if the error is due to expired/revoked refresh token
                            if matches!(e, TokenRefreshError::InvalidGrant(_)) {
                                dure_error!("Refresh token has expired or been revoked. Setting needs_reauth flag...");

                                // Set needs_reauth flag
                                platform.needs_reauth = Some(true);

                                // Save config with needs_reauth flag
                                config.save(&config_path)?;

                                return Err(anyhow::anyhow!(
                                    "Your Google Cloud authentication has expired. Please re-authenticate:\n\
                                     1. Click the 'Re-auth' button in the Platform tab\n\
                                     2. Sign in with Google again\n\
                                     3. Grant permissions to Dure\n\n\
                                     This happens when refresh tokens expire after 6 months of inactivity or are revoked."
                                ));
                            }

                            // Other refresh errors - propagate as-is
                            Err(anyhow::anyhow!("Token refresh failed: {}", e))
                        }
                    }
                } else {
                    Ok((access_token.clone(), config_path))
                }
            }
        })
        .await
    }

    async fn refresh_platform(
        &mut self,
        profile_config_path: PathBuf,
        platform_name: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
        {
            // Start refresh operation (Read operation, no history)
            let log_id = self
                .start_operation("refresh", &platform_name, false)
                .await?;

            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Refreshing platform: {}",
                platform_name
            );

            // Load platform config from profile-specific path
            let config = AppConfig::load_or_default(&profile_config_path);
            let platform = config
                .platforms
                .iter()
                .find(|p| p.gcp_selected_project_id.as_deref() == Some(&platform_name))
                .ok_or_else(|| anyhow::anyhow!("Platform '{}' not found", platform_name))?
                .clone();

            // Step 1: Check VM status
            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Checking VM status..."
            );
            let vm_status = self.check_vm_status(&platform).await;

            // Step 2: Check firewall status
            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Checking firewall status..."
            );
            let firewall_status = self.check_firewall_status(&platform).await;

            // Step 3: Test SSH connection
            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Testing SSH connection..."
            );
            let ssh_status = self
                .test_ssh_connection(&platform, &profile_config_path, profile_kdbx.as_ref())
                .await;

            // Step 4: Fetch project count and cache to profile-specific config
            dure_info!(
                depth = 1,
                project_id = &platform_name,
                "Fetching project count..."
            );
            let project_count = self
                .fetch_and_cache_project_count(&profile_config_path, &platform_name, &platform)
                .await;

            // End refresh operation
            self.end_operation_success("refresh", &platform_name, log_id)
                .await?;

            // Send RefreshCompleted event - focus Status tab
            self.send_event(PlatformEvent::RefreshCompleted {
                platform_name: platform_name.clone(),
                vm_status,
                firewall_status,
                ssh_status,
                project_count,
                focus_tab: Some(crate::viewmodel::platform::DrawerTab::Status),
            })
            .await;

            Ok(())
        }

        #[cfg(any(target_os = "android", target_arch = "wasm32"))]
        {
            Err(anyhow::anyhow!("Refresh not supported on this platform"))
        }
    }

    async fn check_vm_status(
        &self,
        platform: &crate::config::CloudPlatformConfig,
    ) -> super::VmStatus {
        use super::VmStatus;

        // Get project ID
        let project_id = match &platform.gcp_selected_project_id {
            Some(id) => id,
            None => {
                return VmStatus {
                    exists: false,
                    name: None,
                    zone: None,
                    external_ip: None,
                    status: None,
                };
            }
        };

        // Get access token
        let access_token = match &platform.gcp_oauth_access_token {
            Some(token) => token.clone(),
            None => {
                dure_warn!("No valid access token for VM check");
                return VmStatus {
                    exists: false,
                    name: None,
                    zone: None,
                    external_ip: None,
                    status: None,
                };
            }
        };

        // Create GCP client
        let client = crate::api::gcp::GcpRestClient::new(access_token);

        // List VMs (use aggregated to check all zones)
        match client.list_instances_aggregated(project_id) {
            Ok(instances) => {
                if let Some(vm) = instances.first() {
                    // Extract external IP from network interfaces
                    let external_ip = vm
                        .network_interfaces
                        .first()
                        .and_then(|ni| ni.access_configs.first())
                        .and_then(|ac| ac.nat_ip.clone());

                    // Extract zone from full zone path (e.g., "zones/us-central1-a" -> "us-central1-a")
                    let zone = vm.zone.split('/').next_back().map(|s| s.to_string());

                    VmStatus {
                        exists: true,
                        name: Some(vm.name.clone()),
                        zone,
                        external_ip,
                        status: Some(vm.status.clone()),
                    }
                } else {
                    // No VMs found
                    VmStatus {
                        exists: false,
                        name: None,
                        zone: None,
                        external_ip: None,
                        status: None,
                    }
                }
            }
            Err(e) => {
                dure_error!("Failed to list VMs: {}", e);
                VmStatus {
                    exists: false,
                    name: None,
                    zone: None,
                    external_ip: None,
                    status: None,
                }
            }
        }
    }

    async fn check_firewall_status(
        &self,
        platform: &crate::config::CloudPlatformConfig,
    ) -> super::FirewallStatus {
        use super::FirewallStatus;

        // Get project ID
        let project_id = match &platform.gcp_selected_project_id {
            Some(id) => id,
            None => {
                return FirewallStatus {
                    whitelisted: false,
                    current_ip: None,
                };
            }
        };

        // Get access token
        let access_token = match &platform.gcp_oauth_access_token {
            Some(token) => token.clone(),
            None => {
                dure_warn!("No valid access token for firewall check");
                return FirewallStatus {
                    whitelisted: false,
                    current_ip: None,
                };
            }
        };

        // Get current external IP
        let current_ip = match crate::api::gcp::get_current_ip() {
            Ok(ip) => {
                dure_info!(
                    depth = 2,
                    project_id = project_id,
                    "Firewall check: client IP = {}",
                    ip
                );
                ip
            }
            Err(e) => {
                dure_warn!("Failed to get current IP: {}", e);
                return FirewallStatus {
                    whitelisted: false,
                    current_ip: None,
                };
            }
        };

        // Create GCP client
        let client = crate::api::gcp::GcpRestClient::new(access_token);

        // Check ONLY direct IP access (ignore IAP - this app uses direct SSH)
        dure_info!(
            depth = 2,
            project_id = project_id,
            "Firewall check: checking if {} is whitelisted for direct SSH...",
            current_ip
        );

        // Check if current IP is whitelisted (direct access)
        match client.check_ip_whitelisted(project_id, &current_ip) {
            Ok(whitelisted) => {
                dure_info!(
                    depth = 2,
                    project_id = project_id,
                    "Firewall check result: whitelisted={}, ip={}",
                    whitelisted,
                    current_ip
                );
                FirewallStatus {
                    whitelisted,
                    current_ip: Some(current_ip),
                }
            }
            Err(e) => {
                dure_error!("Failed to check firewall: {}", e);
                FirewallStatus {
                    whitelisted: false,
                    current_ip: Some(current_ip),
                }
            }
        }
    }

    async fn test_ssh_connection(
        &self,
        platform: &crate::config::CloudPlatformConfig,
        _profile_config_path: &std::path::Path,
        profile_kdbx: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> super::SshStatus {
        use super::SshStatus;

        // Get project ID for logging
        let project_id = platform
            .gcp_selected_project_id
            .as_deref()
            .unwrap_or("__global__");

        // Get VM info
        let (external_ip, keyring_domain) = match platform.vms.first() {
            Some(vm) => {
                let ip = match &vm.external_ip {
                    Some(ip) => {
                        dure_info!(
                            depth = 2,
                            project_id = project_id,
                            "SSH test: VM external IP = {}",
                            ip
                        );
                        ip.clone()
                    }
                    None => {
                        return SshStatus {
                            connected: false,
                            error: Some("No external IP configured".to_string()),
                        };
                    }
                };
                (ip, vm.ssh_key_name.clone())
            }
            None => {
                return SshStatus {
                    connected: false,
                    error: Some("No VM configured".to_string()),
                };
            }
        };

        // Test SSH connection
        #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
        {
            // Clone Arc for move into closure (convert Option<&Arc> to Option<Arc>)
            let profile_keyring = profile_kdbx.cloned();

            // Build SSH host config
            let host_config = crate::config::SshHostConfig {
                host: format!("root@{}", external_ip),
                keyring_domain,
                ..Default::default()
            };

            // Run test connection with profile keyring
            let _project_id_clone = project_id.to_string();
            let _project_id_clone2 = project_id.to_string();
            match runtime::unblock(move || {
                smol::block_on(async {
                    crate::calc::ssh::test_connection(&host_config, profile_keyring.as_ref()).await
                })
            })
            .await
            {
                Ok(_) => {
                    dure_info!(
                        depth = 2,
                        project_id = &project_id_clone,
                        "SSH test: connected = true"
                    );
                    SshStatus {
                        connected: true,
                        error: None,
                    }
                }
                Err(e) => {
                    dure_info!(
                        depth = 2,
                        project_id = &project_id_clone2,
                        "SSH test: connected = false, error = {}",
                        e
                    );
                    SshStatus {
                        connected: false,
                        error: Some(format!("Connection failed: {}", e)),
                    }
                }
            }
        }

        #[cfg(any(target_os = "android", target_arch = "wasm32"))]
        {
            SshStatus {
                connected: false,
                error: Some("SSH test not supported on this platform".to_string()),
            }
        }
    }

    async fn fetch_and_cache_project_count(
        &self,
        profile_config_path: &PathBuf,
        platform_name: &str,
        platform: &crate::config::CloudPlatformConfig,
    ) -> Option<usize> {
        // Get access token
        let access_token = match &platform.gcp_oauth_access_token {
            Some(token) => token.clone(),
            None => {
                dure_warn!("No valid access token for project count fetch");
                return None;
            }
        };

        // Fetch project list from GCP
        let _platform_name_clone = platform_name.to_string();
        let project_count = match runtime::unblock(move || {
            let client = crate::api::gcp::GcpRestClient::new(access_token);
            client.list_projects(None)
        })
        .await
        {
            Ok(project_list) => {
                let count = project_list.projects.len();
                dure_info!(
                    depth = 2,
                    project_id = &platform_name_clone,
                    "Fetched project count: {}",
                    count
                );
                Some(count)
            }
            Err(e) => {
                dure_warn!("Failed to fetch project count: {}", e);
                None
            }
        };

        // Cache to profile-specific config if we got a count
        if let Some(count) = project_count {
            let platform_name = platform_name.to_string();
            let config_path = profile_config_path.clone();
            let _ = runtime::unblock(move || -> anyhow::Result<()> {
                let mut config = crate::config::AppConfig::load_or_default(&config_path);

                if let Some(platform) = config
                    .platforms
                    .iter_mut()
                    .find(|p| p.gcp_selected_project_id.as_ref() == Some(&platform_name))
                {
                    platform.cached_total_project_count = Some(count);
                    platform.last_status_refresh = Some(chrono::Utc::now().timestamp());
                    config.save(&config_path)?;
                    dure_info!(
                        depth = 2,
                        project_id = &platform_name,
                        "Cached project count: {}",
                        count
                    );
                }

                Ok(())
            })
            .await;
        }

        project_count
    }

    async fn send_progress(&self, operation: &str, progress: f32, status: &str) {
        let _ = self
            .event_tx
            .send(ViewModelEvent::Platform(PlatformEvent::Progress {
                operation: operation.to_string(),
                progress,
                status: status.to_string(),
            }))
            .await;
    }

    async fn send_event(&self, event: PlatformEvent) {
        let _ = self.event_tx.send(ViewModelEvent::Platform(event)).await;
    }

    async fn send_error(&self, operation: &str, error: anyhow::Error) {
        let _ = self
            .event_tx
            .send(ViewModelEvent::Platform(PlatformEvent::Error {
                operation: operation.to_string(),
                error: format!("{:#}", error),
            }))
            .await;
    }

    /// Write log to Logs tab (classified by platform_name)
    fn log_to_tab(
        &self,
        platform_name: &str,
        level: crate::viewmodel::logs::LogLevel,
        message: impl Into<String>,
    ) {
        crate::viewmodel::logs::append_log(Some(platform_name.to_string()), level, message.into());
    }

    /// Start operation with optional history logging
    /// Returns log_id for CUD operations, None for Read operations
    async fn start_operation(
        &mut self,
        op_name: &str,
        platform_name: &str,
        is_cud: bool,
    ) -> anyhow::Result<Option<i64>> {
        // Always log to Logs tab
        self.log_to_tab(
            platform_name,
            crate::viewmodel::logs::LogLevel::Info,
            format!("▶ Starting {}", op_name),
        );

        // Only log to Operations history if CUD operation
        if is_cud {
            let log_id = self
                .repository
                .log_operation(platform_name, op_name, "gcp", None)
                .await?;
            Ok(Some(log_id))
        } else {
            Ok(None)
        }
    }

    /// End operation successfully
    async fn end_operation_success(
        &mut self,
        op_name: &str,
        platform_name: &str,
        log_id: Option<i64>,
    ) -> anyhow::Result<()> {
        // Always log to Logs tab
        self.log_to_tab(
            platform_name,
            crate::viewmodel::logs::LogLevel::Info,
            format!(" {} completed", op_name),
        );

        // Mark history if CUD operation
        if let Some(id) = log_id {
            self.repository.mark_success(id).await?;
        }
        Ok(())
    }

    /// End operation with error
    async fn end_operation_failed(
        &mut self,
        op_name: &str,
        platform_name: &str,
        log_id: Option<i64>,
        error: &anyhow::Error,
    ) -> anyhow::Result<()> {
        let error_msg = format!("{:#}", error);

        // Always log to Logs tab
        self.log_to_tab(
            platform_name,
            crate::viewmodel::logs::LogLevel::Error,
            format!(" {} failed: {}", op_name, error_msg),
        );

        // Mark history if CUD operation
        if let Some(id) = log_id {
            self.repository.mark_failed(id, &error_msg).await?;
        }
        Ok(())
    }

    /// Create operation log entry
    async fn create_operation_log(
        &mut self,
        platform_name: String,
        operation_type: String,
        operation_subtype: String,
    ) -> anyhow::Result<()> {
        let platform_name_clone = platform_name.clone();
        let operation_type_clone = operation_type.clone();

        let log_id = runtime::unblock(move || -> anyhow::Result<i64> {
            use crate::calc::db;
            use crate::storage::models::opslog::NewOperationLog;

            let mut conn = db::establish_connection();
            let log = NewOperationLog::new(
                &platform_name_clone,
                &operation_type_clone,
                &operation_subtype,
            );
            let log_id = crate::storage::models::opslog::create_log(&mut conn, log)?;

            Ok(log_id)
        })
        .await?;

        self.send_event(PlatformEvent::OperationLogCreated {
            platform_name,
            log_id,
            operation_type,
        })
        .await;

        Ok(())
    }

    /// Update operation log status
    async fn update_operation_log(
        &mut self,
        log_id: i64,
        status: String,
        error_message: Option<String>,
    ) -> anyhow::Result<()> {
        let status_clone = status.clone();

        runtime::unblock(move || -> anyhow::Result<()> {
            use crate::calc::db;
            use crate::storage::models::opslog::OperationStatus;

            let mut conn = db::establish_connection();

            // Parse status string to enum
            let status_enum = match status_clone.as_str() {
                "success" => OperationStatus::Success,
                "failed" => OperationStatus::Failed,
                _ => OperationStatus::Running,
            };

            crate::storage::models::opslog::update_log_status(
                &mut conn,
                log_id,
                status_enum,
                error_message,
            )?;

            Ok(())
        })
        .await?;

        self.send_event(PlatformEvent::OperationLogUpdated { log_id, status })
            .await;

        Ok(())
    }
}
