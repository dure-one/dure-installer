//! SSH host management CLI commands

use anyhow::{Context, Result};

use crate::calc::audit;
use crate::calc::profile::ProfileContext;
use crate::calc::ssh;
use crate::config::{AppConfig, SshHostConfig};

/// List all SSH hosts in profile config
pub fn execute_ssh_list(profile: &ProfileContext) -> Result<()> {
    let app_config = AppConfig::load_or_default_for_profile(profile);

    if app_config.ssh_hosts.is_empty() {
        println!("No SSH hosts configured.");
        println!();
        println!("Run 'dure-installer ssh add user@hostname' to add a host");
        return Ok(());
    }

    println!("{:<30} {:<6} {:<14} {}", "Host", "Port", "Auth", "Initialized");
    println!("{:-<70}", "");

    for host in &app_config.ssh_hosts {
        let auth = if host.private_key_path.is_some() {
            "private-key"
        } else if host.password.is_some() {
            "password"
        } else {
            "agent"
        };
        println!(
            "{:<30} {:<6} {:<14} {}",
            host.host,
            host.port,
            auth,
            if host.initialized { "yes" } else { "no" }
        );
    }

    println!();
    println!("Total: {}", app_config.ssh_hosts.len());

    Ok(())
}

/// Add SSH host to configuration
pub fn execute_ssh_add(
    profile: &ProfileContext,
    host: String,
    password: Option<String>,
    private_key: Option<String>,
    sudo_password: Option<String>,
    port: u16,
) -> Result<()> {
    let mut app_config = AppConfig::load_or_default_for_profile(profile);

    if app_config.ssh_hosts.iter().any(|h| h.host == host) {
        anyhow::bail!("SSH host '{}' already exists", host);
    }

    let private_key_path = private_key
        .as_ref()
        .map(|p| shellexpand::tilde(p).to_string());

    let ssh_host = SshHostConfig {
        host: host.clone(),
        password,
        private_key_path,
        su_keyring_domain: sudo_password,
        port,
        ..Default::default()
    };

    println!("Testing SSH connection to {}...", host);
    match smol::block_on(async { ssh::test_connection(&ssh_host, None).await }) {
        Ok(result) => {
            if result.success {
                println!(" Connection successful");
            } else {
                println!(" Warning: {}", result.message);
            }
        }
        Err(e) => {
            eprintln!(" Connection test failed: {}", e);
            println!("Host will be added anyway.");
        }
    }

    app_config.ssh_hosts.push(ssh_host);
    app_config.save_for_profile(profile)?;

    let _ = audit::push_cli_for_profile(profile, "system", "cli", "ssh add", &host);
    println!(" SSH host '{}' added successfully", host);

    Ok(())
}

/// Remove SSH host from configuration
pub fn execute_ssh_del(profile: &ProfileContext, host: String) -> Result<()> {
    let mut app_config = AppConfig::load_or_default_for_profile(profile);

    let initial_len = app_config.ssh_hosts.len();
    app_config.ssh_hosts.retain(|h| h.host != host);

    if app_config.ssh_hosts.len() == initial_len {
        anyhow::bail!("SSH host '{}' not found", host);
    }

    app_config.save_for_profile(profile)?;
    let _ = audit::push_cli_for_profile(profile, "system", "cli", "ssh del", &host);
    println!(" SSH host '{}' deleted successfully", host);

    Ok(())
}

/// Open profile keyring (keyfile-only, no password). Returns None silently on failure.
fn try_open_keyring(
    profile: &ProfileContext,
) -> Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>> {
    crate::calc::keyring::DatabaseHandle::open(
        profile.kdbx_path.clone(),
        profile.kpkey_path.clone(),
        None,
    )
    .ok()
    .map(std::sync::Arc::new)
}

/// Check all SSH hosts (connection + install + docker + dure + tunnel)
pub async fn execute_ssh_check(profile: &ProfileContext) -> Result<()> {
    let app_config = AppConfig::load_or_default_for_profile(profile);

    if app_config.ssh_hosts.is_empty() {
        println!("No SSH hosts configured.");
        return Ok(());
    }

    let keyring = try_open_keyring(profile);
    let keyring_ref = keyring.as_ref();

    for host in &app_config.ssh_hosts {
        println!("Checking {}...", host.host);

        match ssh::test_connection(host, keyring_ref).await {
            Ok(result) => {
                if result.success {
                    println!("  ✓ Connection: OK");
                } else {
                    println!("  ✗ Connection: {}", result.message);
                }
            }
            Err(e) => {
                println!("  ✗ Connection: {}", e);
            }
        }

        println!();
    }

    Ok(())
}

/// SSH tunnel (stub)
pub fn execute_ssh_stub(
    _profile: &ProfileContext,
    host: &str,
    action: &str,
) -> Result<()> {
    println!("'ssh {}' for '{}' is not yet implemented.", action, host);
    println!("Use the GUI: dure --gui → SSH tab");
    Ok(())
}

/// Check SSH host connectivity
pub async fn execute_ssh_checkhost(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;
    let keyring = try_open_keyring(profile);
    let keyring_ref = keyring.as_ref();

    println!("Checking SSH connectivity: {}", host);
    match ssh::test_connection(&host_config, keyring_ref).await {
        Ok(result) => {
            if result.success {
                println!("✓ Connected");
            } else {
                println!("✗ {}", result.message);
            }
        }
        Err(e) => println!("✗ {}", e),
    }

    // Check host packages
    match ssh::check_host_packages(&host_config, keyring_ref).await {
        Ok(missing) if missing.is_empty() => println!("✓ All base packages installed"),
        Ok(missing) => println!("✗ Missing packages: {}", missing.join(", ")),
        Err(e) => println!("✗ Package check failed: {}", e),
    }

    Ok(())
}

/// Check Docker installation on host
pub async fn execute_ssh_checkdocker(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Checking Docker on: {}", host);

    match ssh::check_docker_version(&host_config, None).await {
        Ok(Some(version)) => println!("✓ Docker installed: {}", version),
        Ok(None) => println!("✗ Docker not installed"),
        Err(e) => println!("✗ Docker check failed: {}", e),
    }

    match ssh::check_docker_running(&host_config).await {
        Ok(true) => println!("✓ Docker daemon running"),
        Ok(false) => println!("✗ Docker daemon not running"),
        Err(e) => println!("✗ Docker status check failed: {}", e),
    }

    Ok(())
}

/// Install host base packages (swap, nftables)
pub async fn execute_ssh_installhost(profile: &ProfileContext, host: String) -> Result<()> {
    let mut app_config = AppConfig::load_or_default_for_profile(profile);
    let host_config = app_config
        .ssh_hosts
        .iter_mut()
        .find(|h| h.host == host)
        .context(format!("SSH host '{}' not found", host))?;

    println!("Installing base packages on: {}", host);
    let log = ssh::initialize_host(host_config).await?;
    for line in &log {
        println!("{}", line);
    }

    host_config.initialized = true;
    app_config.save_for_profile(profile)?;
    println!("✓ Host initialization complete");
    Ok(())
}

/// Install Docker on host
pub async fn execute_ssh_installdocker(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Installing Docker on: {}", host);
    ssh::install_docker(&host_config).await?;
    println!("✓ Docker installed");
    Ok(())
}

/// Remove Docker from host
pub async fn execute_ssh_removedocker(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Removing Docker from: {}", host);
    let output = ssh::execute_command(
        &host_config,
        "sudo apt-get remove -y docker-ce docker-ce-cli containerd.io docker-compose-plugin 2>&1",
        None,
    )
    .await?;
    println!("{}", output);
    println!("✓ Docker removed");
    Ok(())
}

/// Check dure installation on host
pub async fn execute_ssh_checkdure(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Checking dure on: {}", host);
    let (installed, all_running, services) =
        ssh::check_dure_mycart(&host_config, None).await?;

    if installed {
        println!("✓ Dure installed");
    } else {
        println!("✗ Dure not installed");
    }

    if all_running {
        println!("✓ All services running");
    } else if !services.is_empty() {
        println!("⚠ Running services: {}", services.join(", "));
    } else {
        println!("✗ No dure services running");
    }

    Ok(())
}

/// Install dure on host
pub async fn execute_ssh_installdure(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Installing dure on: {}", host);
    let output = ssh::execute_command(
        &host_config,
        "cd /dure && git pull && docker compose pull && docker compose up -d 2>&1",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("Failed: {e}"));
    println!("{}", output);
    Ok(())
}

/// Remove dure from host
pub async fn execute_ssh_removedure(profile: &ProfileContext, host: String) -> Result<()> {
    let host_config = find_host(profile, &host)?;

    println!("Removing dure from: {}", host);
    let output = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose down 2>&1 && sudo rm -rf /dure 2>&1",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("Failed: {e}"));
    println!("{}", output);
    println!("✓ Dure removed");
    Ok(())
}

/// Find SSH host config by host string
fn find_host(profile: &ProfileContext, host: &str) -> Result<SshHostConfig> {
    let config = AppConfig::load_or_default_for_profile(profile);
    config
        .ssh_hosts
        .into_iter()
        .find(|h| h.host == host)
        .ok_or_else(|| anyhow::anyhow!("SSH host '{}' not found", host))
}
