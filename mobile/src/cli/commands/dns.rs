//! DNS CLI commands

use crate::calc::profile::ProfileContext;
use crate::config::AppConfig;
use anyhow::Result;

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

/// Add a DNS domain (requires Cloudflare browser OAuth — CLI stub)
pub fn execute_dns_add(
    _profile: &ProfileContext,
    domain: String,
    platform_name: Option<String>,
    cdn_mode: Option<String>,
) -> Result<()> {
    println!("DNS add requires Cloudflare OAuth authentication via browser.");
    println!();
    println!("Domain:   {}", domain);
    if let Some(p) = &platform_name {
        println!("Platform: {}", p);
    }
    if let Some(m) = &cdn_mode {
        println!("CDN mode: {}", m);
    }
    println!();
    println!("Please use the GUI to add DNS domains: dure --gui → DNS tab → Add domain");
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
