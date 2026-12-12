//! DNS CLI commands

use crate::api::cloudflare::dns::CloudflareClient;
use crate::api::cloudflare::oauth::CloudflareOAuthHandler;
use crate::calc::dns::RecordType;
use crate::calc::profile::ProfileContext;
use crate::config::{AppConfig, CloudPlatformConfig, DnsDomainConfig};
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

    println!(
        "{:<30} {:<12} {:<20} {}",
        "Domain", "Provider", "Platform", "Zone ID"
    );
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
    println!(" Authenticated");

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

    println!(" Zone: {} ({})", zone.name, zone.id);
    if !zone.name_servers.is_empty() {
        println!("  Nameservers: {}", zone.name_servers.join(", "));
    }

    let _ = cdn_mode; // CDN mode configured via GUI wizard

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
    println!(" Domain '{}' added", domain);

    Ok(())
}

/// Resolve VM external IP from config by platform_id
fn find_vm_ip(config: &AppConfig, platform_id: &str) -> Option<String> {
    platform_id_to_platform(config, platform_id)
        .and_then(|p| p.vms.first())
        .and_then(|v| v.external_ip.clone())
}

/// Find platform by name or gcp_selected_project_id
fn platform_id_to_platform<'a>(
    config: &'a AppConfig,
    platform_id: &str,
) -> Option<&'a CloudPlatformConfig> {
    config.platforms.iter().find(|p| {
        p.gcp_selected_project_id.as_deref() == Some(platform_id)
            || (!p.name.is_empty() && p.name == platform_id)
    })
}

/// Check nameserver propagation for domain via DNS-over-HTTPS
pub fn execute_dns_checkns(profile: &ProfileContext, domain: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);
    config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Domain '{}' not found in config. Add it with: dure-installer dns add {}",
                domain,
                domain
            )
        })?;

    println!("Nameserver check: {}", domain);
    println!();

    let records =
        crate::calc::dns::resolve_dns(&domain, RecordType::NS).context("DoH query failed")?;

    if records.is_empty() {
        println!(" No nameservers found (domain may not be delegated yet)");
        return Ok(());
    }

    let uses_cloudflare = records.iter().any(|r| {
        r.value
            .trim_end_matches('.')
            .ends_with(".ns.cloudflare.com")
    });

    println!("{} nameserver(s) found:", records.len());
    for r in &records {
        println!("  {}", r.value.trim_end_matches('.'));
    }
    println!();

    if uses_cloudflare {
        println!(" Cloudflare nameservers active");
    } else {
        println!(" Not using Cloudflare nameservers");
        println!("  Update your registrar's NS records to point to Cloudflare");
    }

    Ok(())
}

/// Check DNS settings against Cloudflare API and expected record presets
pub fn execute_dns_checksettings(
    profile: &ProfileContext,
    domain: String,
    cdn_mode: Option<String>,
) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let entry = config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| anyhow::anyhow!("Domain '{}' not found in config", domain))?;

    let token = entry.oauth_access_token.as_ref().ok_or_else(|| {
        anyhow::anyhow!(
            "No OAuth token for '{}'. Re-add domain: dure-installer dns add {}",
            domain,
            domain
        )
    })?;

    let zone_id = entry
        .zone_id
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("No zone ID for '{}'. Re-add domain.", domain))?;

    let platform_id = entry.platform_id.as_deref().unwrap_or("");
    let vm_ip = find_vm_ip(&config, platform_id).ok_or_else(|| {
        anyhow::anyhow!(
            "No VM IP for platform '{}'. Bind domain to a platform first.",
            platform_id
        )
    })?;

    println!("DNS settings check: {}", domain);
    println!("VM IP:  {}", vm_ip);
    println!();

    let client = CloudflareClient::new(token.clone());

    // Show current records
    let records = client
        .get_records(zone_id)
        .context("Failed to fetch DNS records from Cloudflare")?;

    let display: Vec<_> = records
        .iter()
        .filter(|r| matches!(r.record_type.to_uppercase().as_str(), "A" | "CNAME" | "SRV"))
        .collect();

    if display.is_empty() {
        println!("Current records: (none)");
    } else {
        println!("Current records ({}):", display.len());
        for r in &display {
            let proxied = if r.proxied { " [proxied]" } else { "" };
            println!(
                "  {:<40} {:<8} {}{}",
                r.name,
                r.record_type.to_uppercase(),
                r.content,
                proxied
            );
        }
    }
    println!();

    let is_cdn = cdn_mode.as_deref() == Some("behindcdn");

    if is_cdn {
        println!("Mode: Behind CDN (proxied A records)");
        match client.verify_cdn_records(zone_id, &domain, &vm_ip) {
            Ok(true) => println!(" CDN records correct"),
            Ok(false) => {
                println!(" CDN records incomplete. Expected:");
                println!("  {:<40} A       {} [proxied]", domain, vm_ip);
                println!(
                    "  {:<40} A       {} [proxied]",
                    format!("www.{}", domain),
                    vm_ip
                );
            }
            Err(e) => println!(" Check failed: {}", e),
        }
    } else {
        println!("Mode: Bare Host (full XMPP records)");
        match client.verify_default_xmpp_records(zone_id, &domain, &vm_ip) {
            Ok(true) => println!(" All XMPP records correct"),
            Ok(false) => {
                println!(" Records incomplete. Expected:");
                println!("  {:<40} A       {}", domain, vm_ip);
                println!("  {:<40} A       {}", format!("xmpp.{}", domain), vm_ip);
                println!("  {:<40} CNAME   {}", format!("www.{}", domain), domain);
                println!(
                    "  {:<40} SRV     5 5222 xmpp.{}",
                    format!("_xmpp-client._tcp.{}", domain),
                    domain
                );
                println!(
                    "  {:<40} SRV     5 5269 xmpp.{}",
                    format!("_xmpp-server._tcp.{}", domain),
                    domain
                );
                println!(
                    "  {:<40} SRV     5 5223 xmpp.{}",
                    format!("_xmpps-client._tcp.{}", domain),
                    domain
                );
                println!(
                    "  {:<40} SRV     5 5270 xmpp.{}",
                    format!("_xmpps-server._tcp.{}", domain),
                    domain
                );
                println!();
                println!(
                    "Run: dure-installer dns checksettings {} --cdn-mode behindcdn",
                    domain
                );
                println!("  to check CDN mode instead");
            }
            Err(e) => {
                if e.to_string().contains("401") || e.to_string().contains("authentication") {
                    println!(" Authentication failed — re-add domain to refresh token:");
                    println!("  dure-installer dns add {}", domain);
                } else {
                    println!(" Check failed: {}", e);
                }
            }
        }
    }

    Ok(())
}

/// Check HTTPS reachability — resolve domain A record and compare with VM IP
pub fn execute_dns_httpscheck(profile: &ProfileContext, domain: String) -> Result<()> {
    let config = AppConfig::load_or_default_for_profile(profile);

    let entry = config
        .dns_domains
        .iter()
        .find(|d| d.domain == domain)
        .ok_or_else(|| anyhow::anyhow!("Domain '{}' not found in config", domain))?;

    let platform_id = entry.platform_id.as_deref().unwrap_or("");
    let expected_ip = find_vm_ip(&config, platform_id);

    println!("HTTPS check: {}", domain);
    println!();

    let records =
        crate::calc::dns::resolve_dns(&domain, RecordType::A).context("DoH query failed")?;
    let resolved_ip = records.first().map(|r| r.value.clone());

    println!(
        "Resolved IP:  {}",
        resolved_ip.as_deref().unwrap_or("(none)")
    );
    println!(
        "Expected IP:  {}",
        expected_ip
            .as_deref()
            .unwrap_or("(unknown — no VM bound to platform)")
    );
    println!();

    match (&resolved_ip, &expected_ip) {
        (Some(r), Some(e)) if r == e => println!(" DNS resolves to correct VM"),
        (Some(r), Some(e)) => {
            println!(" IP mismatch — DNS points to {} but VM is {}", r, e);
            println!("  DNS may be cached. Wait for TTL or check nameserver propagation:");
            println!("  dure-installer dns checkns {}", domain);
        }
        (None, _) => {
            println!(" Domain does not resolve — check nameserver propagation first:");
            println!("  dure-installer dns checkns {}", domain);
        }
        (Some(_), None) => println!(" Resolves but no VM bound — cannot verify"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CloudPlatformConfig, VmInstance};

    fn make_config_with_platform(external_ip: Option<String>) -> AppConfig {
        let vm = VmInstance {
            name: "vm-1".to_string(),
            instance_id: "i-1".to_string(),
            zone: "us-central1-a".to_string(),
            gcp_region: "us-central1".to_string(),
            machine_type: "e2-micro".to_string(),
            status: "RUNNING".to_string(),
            external_ip,
            internal_ip: None,
            gcp_project_id: "proj-1".to_string(),
            gcp_billing_account: None,
            created_at: 0,
            ssh_key_name: None,
        };
        let platform = CloudPlatformConfig {
            name: "my-platform".to_string(),
            platform_type: "gcp".to_string(),
            gcp_selected_project_id: Some("proj-1".to_string()),
            vms: vec![vm],
            ..Default::default()
        };
        AppConfig {
            platforms: vec![platform],
            ..Default::default()
        }
    }

    #[test]
    fn find_vm_ip_by_name() {
        let config = make_config_with_platform(Some("1.2.3.4".to_string()));
        assert_eq!(
            find_vm_ip(&config, "my-platform"),
            Some("1.2.3.4".to_string())
        );
    }

    #[test]
    fn find_vm_ip_by_project_id() {
        let config = make_config_with_platform(Some("5.6.7.8".to_string()));
        assert_eq!(find_vm_ip(&config, "proj-1"), Some("5.6.7.8".to_string()));
    }

    #[test]
    fn find_vm_ip_no_vm() {
        let config = make_config_with_platform(None);
        assert_eq!(find_vm_ip(&config, "my-platform"), None);
    }

    #[test]
    fn find_vm_ip_unknown_platform() {
        let config = make_config_with_platform(Some("1.2.3.4".to_string()));
        assert_eq!(find_vm_ip(&config, "unknown"), None);
    }
}
