//! Platform command implementations

pub mod helpers;
pub mod list;

#[cfg(feature = "gui")]
pub mod billing;
#[cfg(feature = "gui")]
pub mod firewall;
#[cfg(feature = "gui")]
pub mod runner;
#[cfg(feature = "gui")]
pub mod vm;

#[cfg(test)]
mod tests;

pub use list::execute_platform_list;

use crate::calc::profile::ProfileContext;
use crate::config::{AppConfig, CloudPlatformConfig, VmInstance};
use anyhow::{anyhow, Result};

// ==================== Helpers ====================

fn find_platform<'a>(config: &'a AppConfig, name: &str) -> Option<&'a CloudPlatformConfig> {
    config
        .platforms
        .iter()
        .find(|p| p.name == name || p.gcp_selected_project_id.as_deref() == Some(name))
}

fn find_platform_mut<'a>(
    config: &'a mut AppConfig,
    name: &str,
) -> Option<&'a mut CloudPlatformConfig> {
    config
        .platforms
        .iter_mut()
        .find(|p| p.name == name || p.gcp_selected_project_id.as_deref() == Some(name))
}

fn platform_not_found(config: &AppConfig, name: &str) -> anyhow::Error {
    let available: Vec<_> = config
        .platforms
        .iter()
        .map(|p| {
            if !p.name.is_empty() {
                p.name.clone()
            } else {
                p.gcp_selected_project_id.as_deref().unwrap_or("?").to_string()
            }
        })
        .collect();
    if available.is_empty() {
        anyhow!("Platform '{}' not found. No platforms configured.", name)
    } else {
        anyhow!(
            "Platform '{}' not found.\n\nAvailable platforms:\n{}",
            name,
            available
                .iter()
                .map(|n| format!("  • {}", n))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}

// ==================== list / add / del ====================

/// Add a new GCP platform (runs OAuth flow to authenticate with Google)
pub fn execute_platform_add(
    profile: &ProfileContext,
    name: String,
    gcp_project_id: Option<String>,
) -> Result<()> {
    let mut config = AppConfig::load_or_default_for_profile(profile);

    if find_platform(&config, &name).is_some() {
        return Err(anyhow!("Platform '{}' already exists", name));
    }

    if gcp_project_id.is_none() {
        println!("No GCP project ID provided.");
        println!();
        println!("Run with project ID:");
        println!(
            "  dure-installer platform add {} --gcp_project_id <project_id>",
            name
        );
        println!();
        println!("Find your project ID at https://console.cloud.google.com");
        return Ok(());
    }

    // Run GCP OAuth flow to get credentials
    let oauth = crate::api::gcp::oauth::OAuthHandler::default();
    if oauth.client_id().is_empty() {
        println!("Warning: GCP OAuth credentials not compiled in.");
        println!("Platform added without authentication — use GUI to complete OAuth setup.");
        let platform = CloudPlatformConfig {
            name: name.clone(),
            platform_type: "gcp".to_string(),
            gcp_selected_project_id: gcp_project_id.clone(),
            ..Default::default()
        };
        config.platforms.push(platform);
        config.save_for_profile(profile)?;
        println!("✓ Platform '{}' added (unauthenticated)", name);
        return Ok(());
    }

    println!("Opening browser for GCP OAuth authentication...");
    println!("If the browser doesn't open, paste the URL shown into your browser.");
    println!();

    let oauth_result = oauth.run_oauth_flow()
        .map_err(|e| anyhow!("GCP OAuth failed: {}", e))?;

    let platform = CloudPlatformConfig {
        name: name.clone(),
        platform_type: "gcp".to_string(),
        gcp_selected_project_id: gcp_project_id.clone(),
        gcp_oauth_access_token: Some(oauth_result.access_token),
        gcp_oauth_refresh_token: Some(oauth_result.refresh_token),
        gcp_oauth_token_expiry: Some(oauth_result.expires_at as i64),
        ..Default::default()
    };

    config.platforms.push(platform);
    config.save_for_profile(profile)?;

    println!("✓ Platform '{}' added", name);
    if let Some(ref pid) = gcp_project_id {
        println!("  GCP project: {}", pid);
    }
    println!("  OAuth: authenticated");

    Ok(())
}

/// Delete a platform from config (no confirmation prompt)
pub fn execute_platform_del(profile: &ProfileContext, name: String) -> Result<()> {
    let mut config = AppConfig::load_or_default_for_profile(profile);

    let idx = config
        .platforms
        .iter()
        .position(|p| p.name == name || p.gcp_selected_project_id.as_deref() == Some(&name))
        .ok_or_else(|| platform_not_found(&config, &name))?;

    config.platforms.remove(idx);
    config.save_for_profile(profile)?;

    println!("✓ Platform '{}' deleted", name);
    Ok(())
}

// ==================== VM operations ====================

/// Create and configure a new GCP VM
pub async fn execute_platform_addvm(
    profile: &ProfileContext,
    name: String,
    instance_name: String,
    source_image: String,
    disk_size: String,
    _swap_size: String,
    _region: String,
    zone: String,
    machine_type: String,
    _external_ip: String,
) -> Result<()> {
    use crate::api::gcp::compute::{
        AccessConfig, AttachedDisk, InitializeParams, InstanceRequest, Metadata, MetadataItem,
        NetworkInterface,
    };
    use crate::api::gcp::GcpRestClient;
    use crate::calc::gcp::hosting;
    use crate::calc::keyring;
    use std::sync::Arc;

    let mut config = AppConfig::load_or_default_for_profile(profile);
    let not_found = platform_not_found(&config, &name);
    let platform = find_platform_mut(&mut config, &name).ok_or(not_found)?;

    let access_token = platform
        .gcp_oauth_access_token
        .as_ref()
        .ok_or_else(|| {
            anyhow!(
                "No GCP OAuth token for platform '{}'. Authenticate via GUI first.",
                name
            )
        })?
        .clone();

    let project_id = platform
        .gcp_selected_project_id
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP project selected for platform '{}'", name))?
        .clone();

    println!(
        "Creating VM '{}' in project '{}'...",
        instance_name, project_id
    );

    let image_path = match source_image.to_lowercase().as_str() {
        "debian13" => "projects/debian-cloud/global/images/family/debian-13",
        _ => "projects/debian-cloud/global/images/family/debian-12",
    };

    let disk_size_gb = disk_size
        .to_lowercase()
        .trim_end_matches("gb")
        .trim()
        .parse::<i64>()
        .unwrap_or(20);

    let (public_key, private_key_bytes) = hosting::generate_ssh_keypair()?;
    let keyring_domain = format!("gcp.{}.{}", project_id, instance_name);

    let handle = crate::calc::keyring::DatabaseHandle::open(
        profile.kdbx_path.clone(),
        profile.kpkey_path.clone(),
        None,
    )?;
    let handle = Arc::new(handle);
    keyring::add_key_to_handle(
        &handle,
        &keyring_domain,
        "root",
        "",
        Some(&private_key_bytes),
        Some(&format!("SSH key for GCP VM {}", instance_name)),
    )?;

    let client = GcpRestClient::new(access_token);
    let instance_req = InstanceRequest {
        name: instance_name.clone(),
        machine_type: format!("zones/{}/machineTypes/{}", zone, machine_type),
        disks: vec![AttachedDisk {
            boot: true,
            auto_delete: true,
            initialize_params: InitializeParams {
                source_image: image_path.to_string(),
                disk_size_gb: disk_size_gb.to_string(),
            },
        }],
        network_interfaces: vec![NetworkInterface {
            network: "global/networks/default".to_string(),
            access_configs: Some(vec![AccessConfig {
                type_: "ONE_TO_ONE_NAT".to_string(),
                name: "External NAT".to_string(),
                nat_ip: None,
                network_tier: Some("STANDARD".to_string()),
            }]),
        }],
        tags: None,
        metadata: Some(Metadata {
            items: vec![MetadataItem {
                key: "ssh-keys".to_string(),
                value: format!("root:{}", public_key),
            }],
        }),
    };

    let operation = client.create_instance(&project_id, &zone, &instance_req)?;
    println!("Waiting for VM creation...");
    client.wait_for_operation(&project_id, &zone, &operation.name, 120)?;

    let vm_detail = client.get_instance(&project_id, &zone, &instance_name)?;
    let external_ip = vm_detail
        .network_interfaces
        .first()
        .and_then(|ni| ni.access_configs.first())
        .and_then(|ac| ac.nat_ip.clone());
    let internal_ip = vm_detail
        .network_interfaces
        .first()
        .and_then(|ni| ni.network_ip.clone());

    platform.vms.push(VmInstance {
        name: instance_name.clone(),
        instance_id: vm_detail.id,
        zone: zone.clone(),
        gcp_region: zone
            .rsplitn(2, '-')
            .nth(1)
            .map(|s| s.to_string())
            .unwrap_or_else(|| zone.clone()),
        gcp_project_id: project_id,
        machine_type,
        status: vm_detail.status,
        external_ip: external_ip.clone(),
        internal_ip,
        gcp_billing_account: None,
        created_at: chrono::Utc::now().timestamp(),
        ssh_key_name: Some(keyring_domain),
    });

    config.save_for_profile(profile)?;

    println!("✓ VM '{}' created", instance_name);
    if let Some(ip) = external_ip {
        println!("  External IP: {}", ip);
    }

    Ok(())
}

/// Bind an existing VM instance to a platform
pub async fn execute_platform_bindvm(
    profile: &ProfileContext,
    name: String,
    instance_name: String,
) -> Result<()> {
    use crate::api::gcp::GcpRestClient;

    let mut config = AppConfig::load_or_default_for_profile(profile);
    let not_found = platform_not_found(&config, &name);
    let platform = find_platform_mut(&mut config, &name).ok_or(not_found)?;

    let access_token = platform
        .gcp_oauth_access_token
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP OAuth token. Authenticate via GUI first."))?
        .clone();

    let project_id = platform
        .gcp_selected_project_id
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP project selected"))?
        .clone();

    println!(
        "Binding VM '{}' to platform '{}'...",
        instance_name, name
    );

    let client = GcpRestClient::new(access_token);

    // Try common zones to find the instance
    // ponytail: brute-force zone search, improve with aggregated list API
    let common_zones = [
        "us-central1-a",
        "us-central1-b",
        "us-east1-b",
        "asia-northeast3-a",
        "europe-west1-b",
    ];
    let mut found = None;
    for z in &common_zones {
        if let Ok(inst) = client.get_instance(&project_id, z, &instance_name) {
            found = Some((z.to_string(), inst));
            break;
        }
    }

    let (zone, inst) = found.ok_or_else(|| {
        anyhow!(
            "VM '{}' not found in common zones. Bind via GUI: dure --gui → Platform tab",
            instance_name
        )
    })?;

    let external_ip = inst
        .network_interfaces
        .first()
        .and_then(|ni| ni.access_configs.first())
        .and_then(|ac| ac.nat_ip.clone());
    let internal_ip = inst
        .network_interfaces
        .first()
        .and_then(|ni| ni.network_ip.clone());

    // Extract short machine type from full path (zones/x/machineTypes/e2-micro → e2-micro)
    let machine_type_short = inst
        .machine_type
        .rsplit('/')
        .next()
        .unwrap_or(&inst.machine_type)
        .to_string();

    platform.vms.push(VmInstance {
        name: instance_name.clone(),
        instance_id: inst.id,
        zone: zone.clone(),
        gcp_region: zone
            .rsplitn(2, '-')
            .nth(1)
            .map(|s| s.to_string())
            .unwrap_or_else(|| zone.clone()),
        gcp_project_id: project_id,
        machine_type: machine_type_short,
        status: inst.status,
        external_ip: external_ip.clone(),
        internal_ip,
        gcp_billing_account: None,
        created_at: chrono::Utc::now().timestamp(),
        ssh_key_name: None,
    });

    config.save_for_profile(profile)?;

    println!("✓ VM '{}' bound to platform '{}'", instance_name, name);
    if let Some(ip) = external_ip {
        println!("  External IP: {}", ip);
    }

    Ok(())
}

/// List all VMs for a platform (from config)
pub async fn execute_platform_listvm(profile: &ProfileContext, name: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);
    let platform =
        find_platform(&config, &name).ok_or_else(|| platform_not_found(&config, &name))?;

    if platform.vms.is_empty() {
        println!("No VMs configured for platform '{}'.", name);
        println!(
            "Add one with: dure platform addvm {} --instance_name <name>",
            name
        );
        return Ok(());
    }

    println!("VMs for platform '{}':", name);
    println!();
    println!(
        "{:<25} {:<12} {:<18} {:<18} {}",
        "Name", "Status", "Machine Type", "Zone", "External IP"
    );
    println!("{:-<90}", "");

    for vm in &platform.vms {
        println!(
            "{:<25} {:<12} {:<18} {:<18} {}",
            vm.name,
            vm.status,
            vm.machine_type,
            vm.zone,
            vm.external_ip.as_deref().unwrap_or("-"),
        );
    }

    println!();
    println!("Total: {}", platform.vms.len());
    Ok(())
}

/// List all firewall rules for a platform (via GCP API)
pub async fn execute_platform_listfw(profile: &ProfileContext, name: String) -> Result<()> {
    use crate::api::gcp::GcpRestClient;

    let config = AppConfig::load_or_default_for_profile(profile);
    let platform =
        find_platform(&config, &name).ok_or_else(|| platform_not_found(&config, &name))?;

    let access_token = platform
        .gcp_oauth_access_token
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP OAuth token. Authenticate via GUI first."))?
        .clone();

    let project_id = platform
        .gcp_selected_project_id
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP project selected"))?
        .clone();

    let client = GcpRestClient::new(access_token);
    let rules = client.list_firewall_rules(&project_id)?;

    if rules.is_empty() {
        println!("No firewall rules found for project '{}'.", project_id);
        return Ok(());
    }

    println!(
        "Firewall rules for '{}' (project: {}):",
        name, project_id
    );
    println!();
    println!(
        "{:<35} {:<10} {:<10} {}",
        "Name", "Direction", "Priority", "Allowed"
    );
    println!("{:-<80}", "");

    for rule in &rules {
        let allowed: Vec<String> = rule
            .allowed
            .iter()
            .map(|a| {
                let ports = a
                    .ports
                    .as_ref()
                    .map(|p| p.join(","))
                    .unwrap_or_default();
                if ports.is_empty() {
                    a.ip_protocol.clone()
                } else {
                    format!("{}:{}", a.ip_protocol, ports)
                }
            })
            .collect();
        println!(
            "{:<35} {:<10} {:<10} {}",
            rule.name,
            rule.direction.as_deref().unwrap_or("-"),
            rule.priority.unwrap_or(1000),
            allowed.join(", "),
        );
    }

    println!();
    println!("Total: {}", rules.len());
    Ok(())
}

/// Stub for not-yet-implemented firewall operations
pub fn execute_platform_stub(
    _profile: &ProfileContext,
    name: String,
    action: &str,
) -> Result<()> {
    println!("'platform {}' for '{}' is not yet implemented.", action, name);
    println!("Use GUI: dure --gui → Platform tab");
    Ok(())
}

/// Restart the bound VM
pub async fn execute_platform_restartvm(profile: &ProfileContext, name: String) -> Result<()> {
    use crate::api::gcp::GcpRestClient;
    use crate::calc::gcp::hosting;

    let config = AppConfig::load_or_default_for_profile(profile);
    let platform =
        find_platform(&config, &name).ok_or_else(|| platform_not_found(&config, &name))?;

    let access_token = platform
        .gcp_oauth_access_token
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP OAuth token. Authenticate via GUI first."))?
        .clone();

    let vm = platform
        .vms
        .first()
        .ok_or_else(|| anyhow!("No VM bound to platform '{}'", name))?
        .clone();

    println!("Restarting VM '{}'...", vm.name);
    let client = GcpRestClient::new(access_token);
    let result = hosting::restart_vm(&client, &vm)?;
    println!("✓ {}", result);

    Ok(())
}

/// Shutdown and delete the bound VM
pub async fn execute_platform_delvm(profile: &ProfileContext, name: String) -> Result<()> {
    use crate::api::gcp::GcpRestClient;
    use crate::calc::gcp::hosting;

    let mut config = AppConfig::load_or_default_for_profile(profile);
    let not_found = platform_not_found(&config, &name);
    let platform = find_platform_mut(&mut config, &name).ok_or(not_found)?;

    let access_token = platform
        .gcp_oauth_access_token
        .as_ref()
        .ok_or_else(|| anyhow!("No GCP OAuth token. Authenticate via GUI first."))?
        .clone();

    let vm = platform
        .vms
        .first()
        .ok_or_else(|| anyhow!("No VM bound to platform '{}'", name))?
        .clone();

    println!("Deleting VM '{}'...", vm.name);
    let client = GcpRestClient::new(access_token);
    let result = hosting::delete_vm(&client, &vm)?;
    println!("✓ {}", result);

    platform.vms.retain(|v| v.name != vm.name);
    config.save_for_profile(profile)?;

    Ok(())
}
