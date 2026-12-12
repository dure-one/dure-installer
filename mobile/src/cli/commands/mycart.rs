//! Mycart CLI commands

use crate::calc::mycart;
use crate::calc::profile::ProfileContext;
use crate::calc::ssh;
use crate::config::AppConfig;
use anyhow::{Context, Result};

/// Add a new mycart site
pub async fn add_mycart_site(
    profile: &ProfileContext,
    address: String,
    admin_email: String,
    admin_password: String,
    platform_name: Option<String>,
    ssh_host: Option<String>,
) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let platform_name = match platform_name {
        Some(p) => p,
        None => {
            let available: Vec<_> = config
                .platforms
                .iter()
                .map(|p| {
                    if !p.name.is_empty() {
                        p.name.as_str()
                    } else {
                        p.gcp_selected_project_id.as_deref().unwrap_or("(unknown)")
                    }
                })
                .collect();
            anyhow::bail!(
                "--platform_name is required.\nAvailable platforms:\n{}",
                if available.is_empty() {
                    "  (none — add a platform first with: dure-installer platform add)".to_string()
                } else {
                    available
                        .iter()
                        .map(|n| format!("  • {}", n))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            );
        }
    };

    let ssh_host = match ssh_host {
        Some(h) => h,
        None => {
            let available: Vec<_> = config.ssh_hosts.iter().map(|h| h.host.as_str()).collect();
            anyhow::bail!(
                "--ssh_host is required.\nAvailable SSH hosts:\n{}",
                if available.is_empty() {
                    "  (none — add a host first with: dure-installer ssh add user@host)".to_string()
                } else {
                    available
                        .iter()
                        .map(|h| format!("  • {}", h))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            );
        }
    };

    println!("Adding mycart site: {}", address);

    mycart::add_mycart_site(
        &profile.config_file,
        &address,
        &admin_email,
        &admin_password,
        Some(&platform_name),
        Some(&ssh_host),
    )
    .await
    .context("Failed to add mycart site")?;

    println!(" Mycart site '{}' added successfully", address);
    Ok(())
}

/// Delete a mycart site (errors on nonexistent site)
pub fn delete_mycart_site(profile: &ProfileContext, address: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    if !config
        .mycart_sites
        .iter()
        .any(|s| s.site_address == address)
    {
        anyhow::bail!("Mycart site '{}' not found", address);
    }

    mycart::delete_mycart_site(&profile.config_file, &address)
        .context("Failed to delete mycart site")?;

    println!(" Mycart site '{}' deleted", address);
    Ok(())
}

/// List all mycart sites
pub fn list_mycart_sites(profile: &ProfileContext) -> Result<()> {
    let sites = mycart::list_mycart_sites(&profile.config_file)?;

    if sites.is_empty() {
        println!("No mycart sites configured.");
        println!();
        println!("Run 'dure-installer mycart add <address> --admin_email <email> --admin_password <pw>' to add a site");
        return Ok(());
    }

    println!(
        "{:<30} {:<26} {:<20} {}",
        "Address", "Email", "Platform", "SSH Host"
    );
    println!("{:-<90}", "");

    for site in &sites {
        println!(
            "{:<30} {:<26} {:<20} {}",
            site.site_address,
            site.email,
            site.platform_id.as_deref().unwrap_or("-"),
            site.ssh_host.as_deref().unwrap_or("-"),
        );
    }

    println!();
    println!("Total: {}", sites.len());

    Ok(())
}

/// Get site crontab
pub async fn get_site_crontab(profile: &ProfileContext, address: String) -> Result<()> {
    println!("Fetching crontab for {}...", address);

    let crontab = mycart::get_site_crontab(&profile.config_file, &address)
        .await
        .context("Failed to get site crontab")?;

    println!();
    println!("Crontab:");
    println!("{}", serde_json::to_string_pretty(&crontab)?);

    Ok(())
}

/// Check mycart service: config + last 200 lines of stderr/stdout
pub async fn check_mycart(profile: &ProfileContext, address: String) -> Result<()> {
    let host_config = find_ssh_host_for_site(profile, &address)?;

    println!("=== Mycart config ===");
    let cfg = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose config 2>&1 || echo '(config unavailable)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", cfg);

    println!();
    println!("=== Mycart logs (last 200 lines) ===");
    let logs = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose logs --tail=200 mycart 2>&1 || journalctl -u mycart -n 200 --no-pager 2>&1 || echo '(no logs)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", logs);

    Ok(())
}

/// Check XMPP proxy service: config + last 200 lines of stderr/stdout
pub async fn check_xmpp_proxy(profile: &ProfileContext, address: String) -> Result<()> {
    let host_config = find_ssh_host_for_site(profile, &address)?;

    println!("=== XMPP proxy config ===");
    let cfg = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose config 2>&1 || echo '(config unavailable)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", cfg);

    println!();
    println!("=== XMPP proxy logs (last 200 lines) ===");
    let logs = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose logs --tail=200 prosody 2>&1 || journalctl -u prosody -n 200 --no-pager 2>&1 || echo '(no logs)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", logs);

    Ok(())
}

/// Check fail2ban ruleset: config + nft list ruleset + last 200 lines of logs
pub async fn check_fail2ban_rs(profile: &ProfileContext, address: String) -> Result<()> {
    let host_config = find_ssh_host_for_site(profile, &address)?;

    println!("=== nft ruleset ===");
    let nft = ssh::execute_command(
        &host_config,
        "nft list ruleset 2>&1 || echo '(nft unavailable)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", nft);

    println!();
    println!("=== fail2ban config ===");
    let cfg = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose config 2>&1 || echo '(config unavailable)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", cfg);

    println!();
    println!("=== fail2ban logs (last 200 lines) ===");
    let logs = ssh::execute_command(
        &host_config,
        "cd /dure && docker compose logs --tail=200 fail2ban 2>&1 || journalctl -u fail2ban -n 200 --no-pager 2>&1 || echo '(no logs)'",
        None,
    )
    .await
    .unwrap_or_else(|e| format!("SSH error: {e}"));
    println!("{}", logs);

    Ok(())
}

/// Find the SSH host config for a mycart site
fn find_ssh_host_for_site(
    profile: &ProfileContext,
    address: &str,
) -> Result<crate::config::SshHostConfig> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let site = config
        .mycart_sites
        .iter()
        .find(|s| s.site_address == address)
        .ok_or_else(|| anyhow::anyhow!("Mycart site '{}' not found", address))?;

    let ssh_host_str = site
        .ssh_host
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("No SSH host configured for site '{}'", address))?;

    config
        .ssh_hosts
        .iter()
        .find(|h| h.host == ssh_host_str)
        .cloned()
        .ok_or_else(|| {
            anyhow::anyhow!(
                "SSH host '{}' not found in config. Add it with: dure ssh add {}",
                ssh_host_str,
                ssh_host_str
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::profile::ProfileManager;
    use std::sync::MutexGuard;
    use tempfile::TempDir;

    fn setup_test_env() -> Result<(MutexGuard<'static, ()>, TempDir, ProfileContext)> {
        let lock = crate::calc::profile::PROFILE_TEST_MUTEX
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let temp = TempDir::new()?;
        let profiles_base = temp.path().join(".config").join("dure_installer");
        std::fs::create_dir_all(&profiles_base)?;
        std::env::set_var("DURE_TEST_PROFILES_DIR", &profiles_base);
        std::env::set_var("HOME", temp.path());
        let profile = ProfileManager::create_profile("test", "pass")?;
        Ok((lock, temp, profile))
    }

    #[test]
    fn test_mycart_list_empty() {
        let (_lock, _temp, profile) = setup_test_env().unwrap();
        let result = list_mycart_sites(&profile);
        assert!(result.is_ok());
    }

    #[test]
    fn test_mycart_delete_nonexistent_errors() {
        let (_lock, _temp, profile) = setup_test_env().unwrap();
        let result = delete_mycart_site(&profile, "nonexistent.com".to_string());
        assert!(result.is_err(), "deleting nonexistent site should fail");
    }
}
