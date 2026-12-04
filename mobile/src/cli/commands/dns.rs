//! DNS CLI commands

use crate::api::cloudflare::dns::CloudflareClient;
use crate::api::cloudflare::oauth::CloudflareOAuthHandler;
use crate::calc::profile::ProfileContext;
use crate::config::{AppConfig, DnsDomainConfig};
use anyhow::{Context, Result};

/// List all DNS domains in profile config
pub fn execute_dns_list(profile: &ProfileContext) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    if config.dns_domains.is_empty() {
        println!("No DNS domains configured.");
        println!();
        println!("Add a domain with: dure dns add <domain> --platform_name <name>");
        return Ok(());
    }

    println!("DNS Domains:");
    println!();
    println!("{:<30} {:<12} {:<20} {}", "Domain", "Provider", "Platform", "Zone ID");
    println!("{:-<80}", "");

    for d in &config.dns_domains {
        println!(
            "{:<30} {:<12} {:<20} {}",
            d.domain,
            d.provider,
            d.platform_id.as_deref().unwrap_or("-"),
            d.zone_id.as_deref().unwrap_or("-"),
        );
    }

    println!();
    println!("Total: {}", config.dns_domains.len());
    Ok(())
}

/// Add a DNS domain via Cloudflare browser OAuth
pub fn execute_dns_add(
    profile: &ProfileContext,
    domain: String,
    platform_name: Option<String>,
    cdn_mode: Option<String>,
) -> Result<()> {
    let mut config = AppConfig::load_or_default_for_profile(profile);

    if config.dns_domains.iter().any(|d| d.domain == domain) {
        anyhow::bail!("Domain '{}' already configured", domain);
    }

    println!("Opening browser for Cloudflare OAuth...");
    let oauth = CloudflareOAuthHandler::new()
        .run_oauth_flow()
        .context("Cloudflare OAuth failed")?;
    println!("✓ Authenticated");

    println!("Fetching zones...");
    let zones = CloudflareClient::new(oauth.access_token.clone())
        .list_zones()
        .context("Failed to list Cloudflare zones")?;

    let zone = zones
        .into_iter()
        .find(|z| z.name == domain || domain.ends_with(&format!(".{}", z.name)))
        .ok_or_else(|| {
            anyhow::anyhow!(
                "No Cloudflare zone found for '{}'. Add the domain to Cloudflare first.",
                domain
            )
        })?;

    println!("✓ Zone: {} ({})", zone.name, zone.id);
    if !zone.name_servers.is_empty() {
        println!("  Nameservers: {}", zone.name_servers.join(", "));
    }

    let _ = cdn_mode; // stored via GUI wizard

    let entry = DnsDomainConfig {
        provider: "cloudflare".to_string(),
        domain: domain.clone(),
        zone_id: Some(zone.id),
        account_id: Some(zone.account.id),
        platform_id: platform_name,
        oauth_access_token: Some(oauth.access_token),
        oauth_refresh_token: oauth.refresh_token,
        oauth_token_expiry: Some(oauth.expires_at),
        last_ns_check: None,
        last_settings_check: None,
        last_https_check: None,
    };

    config.dns_domains.push(entry);
    config.save_for_profile(profile)?;
    println!("✓ Domain '{}' added", domain);

    Ok(())
}

/// Check nameserver propagation for domain
pub fn execute_dns_checkns(profile: &ProfileContext, domain: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let entry = config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| anyhow::anyhow!("Domain '{}' not found in config", domain))?;

    println!("Nameserver check: {}", domain);
    println!();

    if let Some(ref result) = entry.last_ns_check {
        println!("Last check result:");
        println!("{:#?}", result);
    } else {
        println!("No cached NS check result.");
        println!("Run via GUI to populate: dure --gui → DNS tab → Check NS");
    }

    Ok(())
}

/// Check DNS settings for domain
pub fn execute_dns_checksettings(profile: &ProfileContext, domain: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let entry = config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| anyhow::anyhow!("Domain '{}' not found in config", domain))?;

    println!("DNS settings check: {}", domain);
    println!();

    if let Some(ref result) = entry.last_settings_check {
        println!("Last check result:");
        println!("{:#?}", result);
    } else {
        println!("No cached settings check result.");
        println!("Run via GUI to populate: dure --gui → DNS tab → Check Settings");
    }

    Ok(())
}

/// Check HTTPS configuration for domain
pub fn execute_dns_httpscheck(profile: &ProfileContext, domain: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let entry = config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| anyhow::anyhow!("Domain '{}' not found in config", domain))?;

    println!("HTTPS check: {}", domain);
    println!();

    if let Some(ref result) = entry.last_https_check {
        println!("Last check result:");
        println!("{:#?}", result);
    } else {
        println!("No cached HTTPS check result.");
        println!("Run via GUI to populate: dure --gui → DNS tab → Check HTTPS");
    }

    Ok(())
}
