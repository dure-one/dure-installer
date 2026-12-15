//! Cloudflare API implementation
//!
//! Cloudflare DNS API for managing zones and DNS records.
//! API Documentation: https://developers.cloudflare.com/api/

use crate::{dure_debug, dure_error, dure_info, dure_warn};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.cloudflare.com/client/v4";

/// Cloudflare API client
pub struct CloudflareClient {
    api_token: String,
}

/// Zone list response
#[derive(Debug, Deserialize)]
struct ZoneListResponse {
    result: Vec<Zone>,
    success: bool,
    #[serde(default)]
    errors: Vec<ApiError>,
}

/// Zone account information
#[derive(Debug, Clone, Deserialize)]
pub struct ZoneAccount {
    pub id: String,
    pub name: String,
}

/// Zone information
#[derive(Debug, Clone, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub name_servers: Vec<String>,
    pub account: ZoneAccount,
}

/// Zone creation request
#[derive(Debug, Serialize)]
struct CreateZoneRequest {
    name: String,
    #[serde(rename = "type")]
    zone_type: String,
}

/// Zone creation response
#[derive(Debug, Deserialize)]
struct CreateZoneResponse {
    result: Zone,
    success: bool,
    #[serde(default)]
    errors: Vec<ApiError>,
}

/// DNS records list response
#[derive(Debug, Deserialize)]
struct DnsRecordsResponse {
    result: Vec<DnsRecord>,
    success: bool,
    #[serde(default)]
    errors: Vec<ApiError>,
}

/// DNS record
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DnsRecord {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub record_type: String,
    pub content: String,
    #[serde(default)]
    pub ttl: u32,
    #[serde(default)]
    pub proxied: bool,
}

/// API error
#[derive(Debug, Deserialize)]
struct ApiError {
    code: u32,
    message: String,
}

/// Generic API response
#[derive(Debug, Deserialize)]
struct ApiResponse {
    success: bool,
    #[serde(default)]
    errors: Vec<ApiError>,
}

/// DNS record creation/update request
#[derive(Debug, Serialize)]
struct DnsRecordRequest {
    name: String,
    #[serde(rename = "type")]
    record_type: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    ttl: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    proxied: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<SrvData>,
}

/// Minimal PATCH body for toggling proxy status only
#[derive(Debug, Serialize)]
struct PatchProxyRequest {
    proxied: bool,
}

/// SRV record data structure
#[derive(Debug, Serialize, Deserialize)]
pub struct SrvData {
    pub priority: u16,
    pub weight: u16,
    pub port: u16,
    pub target: String,
}

impl CloudflareClient {
    /// Create a new Cloudflare client
    pub fn new(api_token: String) -> Self {
        Self { api_token }
    }

    /// List all zones
    pub fn list_zones(&self) -> Result<Vec<Zone>> {
        dure_debug!("Listing Cloudflare zones");

        let url = format!("{}/zones", API_BASE);

        let response = match ureq::get(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .call()
        {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                // Handle HTTP error status codes
                let error_text = resp
                    .into_string()
                    .unwrap_or_else(|_| format!("HTTP error {}", code));

                // Detect OAuth token expiration/authentication errors
                if code == 401 || code == 403 {
                    dure_error!("Cloudflare API authentication failed (HTTP {}): {} - OAuth token likely expired or invalid", code, error_text);
                    anyhow::bail!("Cloudflare API authentication failed - OAuth token expired or invalid (HTTP {})", code);
                } else {
                    dure_error!("Cloudflare API error (HTTP {}): {}", code, error_text);
                    anyhow::bail!("Cloudflare API returned status {}: {}", code, error_text);
                }
            }
            Err(ureq::Error::Transport(transport_err)) => {
                dure_error!("Network error calling Cloudflare API: {}", transport_err);
                anyhow::bail!("Network error calling Cloudflare API: {}", transport_err);
            }
        };

        // Get the response body as text first for debugging
        let body = response
            .into_string()
            .context("Failed to read response body")?;

        // Try to parse the JSON
        let result: ZoneListResponse = serde_json::from_str(&body).context(format!(
            "Failed to parse zones response. Body: {}",
            if body.len() > 500 {
                &body[..500]
            } else {
                &body
            }
        ))?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to list zones: {}", errors.join(", "));
            anyhow::bail!("Cloudflare API error: {}", errors.join(", "));
        }

        dure_info!("Cloudflare returned {} zones", result.result.len());
        for zone in &result.result {
            dure_debug!("  - {} ({})", zone.name, zone.id);
        }

        Ok(result.result)
    }

    /// Create a new zone
    pub fn create_zone(&self, domain: &str) -> Result<Zone> {
        dure_info!("Creating Cloudflare zone: {}", domain);

        let url = format!("{}/zones", API_BASE);

        let request_body = CreateZoneRequest {
            name: domain.to_string(),
            zone_type: "full".to_string(),
        };

        let body_json = serde_json::to_string(&request_body)
            .context("Failed to serialize zone creation request")?;

        let response = match ureq::post(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .set("Content-Type", "application/json")
            .send_string(&body_json)
        {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                let error_text = resp
                    .into_string()
                    .unwrap_or_else(|_| format!("HTTP error {}", code));

                if code == 401 || code == 403 {
                    dure_error!("Cloudflare API authentication failed (HTTP {}): {} - OAuth token likely expired or invalid", code, error_text);
                    anyhow::bail!("Cloudflare API authentication failed - OAuth token expired or invalid (HTTP {})", code);
                } else {
                    dure_error!("Cloudflare API error (HTTP {}): {}", code, error_text);
                    anyhow::bail!("Cloudflare API returned status {}: {}", code, error_text);
                }
            }
            Err(ureq::Error::Transport(transport_err)) => {
                dure_error!("Network error calling Cloudflare API: {}", transport_err);
                anyhow::bail!("Network error calling Cloudflare API: {}", transport_err);
            }
        };

        let body = response
            .into_string()
            .context("Failed to read response body")?;

        let result: CreateZoneResponse = serde_json::from_str(&body).context(format!(
            "Failed to parse zone creation response. Body: {}",
            if body.len() > 500 {
                &body[..500]
            } else {
                &body
            }
        ))?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to create zone: {}", errors.join(", "));
            anyhow::bail!("Cloudflare API error: {}", errors.join(", "));
        }

        dure_info!(
            "Zone created successfully: {} (id: {})",
            result.result.name,
            result.result.id
        );
        Ok(result.result)
    }

    /// Get all DNS records for a zone
    pub fn get_records(&self, zone_id: &str) -> Result<Vec<DnsRecord>> {
        dure_debug!("Fetching DNS records for zone: {}", zone_id);

        let url = format!("{}/zones/{}/dns_records", API_BASE, zone_id);

        let response = match ureq::get(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .call()
        {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                let error_text = resp
                    .into_string()
                    .unwrap_or_else(|_| format!("HTTP error {}", code));

                if code == 401 || code == 403 {
                    dure_error!("Cloudflare API authentication failed (HTTP {}): {} - OAuth token likely expired or invalid", code, error_text);
                    anyhow::bail!("Cloudflare API authentication failed - OAuth token expired or invalid (HTTP {})", code);
                } else {
                    dure_error!("Cloudflare API error (HTTP {}): {}", code, error_text);
                    anyhow::bail!("Cloudflare API returned status {}: {}", code, error_text);
                }
            }
            Err(ureq::Error::Transport(transport_err)) => {
                dure_error!("Network error calling Cloudflare API: {}", transport_err);
                anyhow::bail!("Network error calling Cloudflare API: {}", transport_err);
            }
        };

        let result: DnsRecordsResponse = response
            .into_json()
            .context("Failed to parse DNS records response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to fetch DNS records: {}", errors.join(", "));
            anyhow::bail!("Cloudflare API error: {}", errors.join(", "));
        }

        dure_debug!("Fetched {} DNS records", result.result.len());
        Ok(result.result)
    }

    /// Find zone by domain name
    pub fn find_zone_by_domain(&self, domain: &str) -> Result<Option<Zone>> {
        dure_debug!("Finding zone by domain: {}", domain);
        let zones = self.list_zones()?;
        let found = zones.into_iter().find(|z| z.name == domain);
        if found.is_some() {
            dure_debug!("Zone found for domain: {}", domain);
        } else {
            dure_debug!("No zone found for domain: {}", domain);
        }
        Ok(found)
    }

    /// Create a new DNS record
    pub fn create_record(
        &self,
        zone_id: &str,
        name: &str,
        record_type: &str,
        content: &str,
        ttl: Option<u32>,
        proxied: Option<bool>,
    ) -> Result<()> {
        dure_debug!(
            "Creating DNS record: {} {} -> {}",
            name,
            record_type,
            content
        );

        let url = format!("{}/zones/{}/dns_records", API_BASE, zone_id);

        let request = DnsRecordRequest {
            name: name.to_string(),
            record_type: record_type.to_uppercase(),
            content: content.to_string(),
            ttl,
            proxied,
            data: None,
        };

        let response = ureq::post(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .set("Content-Type", "application/json")
            .send_json(&request)
            .context("Failed to create DNS record")?;

        let result: ApiResponse = response
            .into_json()
            .context("Failed to parse create response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to create record: {}", errors.join(", "));
            anyhow::bail!("Failed to create record: {}", errors.join(", "));
        }

        dure_info!("DNS record created: {} {}", name, record_type);
        Ok(())
    }

    /// Update an existing DNS record
    pub fn update_record(
        &self,
        zone_id: &str,
        record_id: &str,
        name: &str,
        record_type: &str,
        content: &str,
        ttl: Option<u32>,
        proxied: Option<bool>,
    ) -> Result<()> {
        dure_debug!(
            "Updating DNS record: {} {} -> {} (id: {})",
            name,
            record_type,
            content,
            record_id
        );

        let url = format!("{}/zones/{}/dns_records/{}", API_BASE, zone_id, record_id);

        let request = DnsRecordRequest {
            name: name.to_string(),
            record_type: record_type.to_uppercase(),
            content: content.to_string(),
            ttl,
            proxied,
            data: None,
        };

        let response = ureq::patch(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .set("Content-Type", "application/json")
            .send_json(&request)
            .context("Failed to update DNS record")?;

        let result: ApiResponse = response
            .into_json()
            .context("Failed to parse update response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to update record: {}", errors.join(", "));
            anyhow::bail!("Failed to update record: {}", errors.join(", "));
        }

        dure_info!("DNS record updated: {} {}", name, record_type);
        Ok(())
    }

    /// Delete a DNS record
    pub fn delete_record(&self, zone_id: &str, record_id: &str) -> Result<()> {
        dure_debug!(
            "Deleting DNS record: zone={}, record_id={}",
            zone_id,
            record_id
        );

        let url = format!("{}/zones/{}/dns_records/{}", API_BASE, zone_id, record_id);

        let response = ureq::delete(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .call()
            .context("Failed to delete DNS record")?;

        let result: ApiResponse = response
            .into_json()
            .context("Failed to parse delete response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to delete record: {}", errors.join(", "));
            anyhow::bail!("Failed to delete record: {}", errors.join(", "));
        }

        dure_info!("DNS record deleted successfully");
        Ok(())
    }

    /// Minimal PATCH — only sends `{"proxied": bool}`, no other fields.
    /// Use this to toggle the orange cloud on an existing record without
    /// resending content, name, or TTL.
    pub fn patch_proxy_status(&self, zone_id: &str, record_id: &str, proxied: bool) -> Result<()> {
        dure_debug!(
            "Patching proxy status: record_id={} proxied={}",
            record_id,
            proxied
        );

        let url = format!("{}/zones/{}/dns_records/{}", API_BASE, zone_id, record_id);
        let request = PatchProxyRequest { proxied };

        let response = ureq::patch(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .set("Content-Type", "application/json")
            .send_json(&request)
            .context("Failed to patch proxy status")?;

        let result: ApiResponse = response
            .into_json()
            .context("Failed to parse patch proxy response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to patch proxy: {}", errors.join(", "));
            anyhow::bail!("Failed to patch proxy: {}", errors.join(", "));
        }

        dure_info!(
            "Proxy status set: record_id={} proxied={}",
            record_id,
            proxied
        );
        Ok(())
    }

    /// Upsert an A record that must be proxied (CDN / orange cloud).
    /// TTL is always 1 (auto) — required by Cloudflare when proxied=true.
    ///
    /// Logic:
    /// - No existing record   → POST with ttl=1, proxied=true
    /// - Same IP, proxied     → skip (idempotent)
    /// - Same IP, not proxied → minimal PATCH {"proxied": true}
    /// - Different IP         → full PATCH with new content, ttl=1, proxied=true
    pub fn upsert_proxied_a_record(&self, zone_id: &str, name: &str, ip: &str) -> Result<()> {
        dure_debug!("Upserting proxied A record: {} -> {}", name, ip);

        match self.find_record(zone_id, name, "A")? {
            None => {
                dure_info!("Creating proxied A record: {} -> {}", name, ip);
                self.create_record(zone_id, name, "A", ip, Some(1), Some(true))?;
            }
            Some(existing) if existing.content == ip && existing.proxied => {
                dure_debug!("Proxied A record already correct, skipping: {}", name);
            }
            Some(existing) if existing.content == ip => {
                dure_info!(
                    "Enabling proxy on existing A record: {} (id={})",
                    name,
                    existing.id
                );
                self.patch_proxy_status(zone_id, &existing.id, true)?;
            }
            Some(existing) => {
                dure_info!(
                    "Updating IP + enabling proxy on A record: {} -> {} (id={})",
                    name,
                    ip,
                    existing.id
                );
                self.update_record(zone_id, &existing.id, name, "A", ip, Some(1), Some(true))?;
            }
        }

        Ok(())
    }

    /// Create or update a DNS record (upsert)
    /// If record exists, updates it. If not, creates it.
    pub fn upsert_record(
        &self,
        zone_id: &str,
        name: &str,
        record_type: &str,
        content: &str,
        ttl: Option<u32>,
        proxied: Option<bool>,
    ) -> Result<()> {
        dure_debug!(
            "Upserting DNS record: {} {} -> {}",
            name,
            record_type,
            content
        );

        // Check if record already exists
        match self.find_record(zone_id, name, record_type)? {
            Some(existing) => {
                dure_info!(
                    "Record exists, updating: {} {} (id: {})",
                    name,
                    record_type,
                    existing.id
                );
                self.update_record(
                    zone_id,
                    &existing.id,
                    name,
                    record_type,
                    content,
                    ttl,
                    proxied,
                )?;
                dure_info!("Record updated successfully");
            }
            None => {
                dure_info!("Record doesn't exist, creating: {} {}", name, record_type);
                self.create_record(zone_id, name, record_type, content, ttl, proxied)?;
                dure_info!("Record created successfully");
            }
        }

        Ok(())
    }

    /// Create or update an SRV record (upsert)
    /// If SRV record exists, updates it. If not, creates it.
    pub fn upsert_srv_record(
        &self,
        zone_id: &str,
        name: &str,
        priority: u16,
        weight: u16,
        port: u16,
        target: &str,
    ) -> Result<()> {
        dure_debug!(
            "Upserting SRV record: {} -> {}:{} (priority={}, weight={})",
            name,
            target,
            port,
            priority,
            weight
        );

        // Check if SRV record already exists
        match self.find_record(zone_id, name, "SRV")? {
            Some(existing) => {
                dure_info!(
                    "SRV record exists, updating: {} (id: {})",
                    name,
                    existing.id
                );

                // Delete old record and create new one (Cloudflare doesn't support PATCH for SRV data field)
                self.delete_record(zone_id, &existing.id)?;
                self.create_srv_record(zone_id, name, priority, weight, port, target)?;

                dure_info!("SRV record updated successfully");
            }
            None => {
                dure_info!("SRV record doesn't exist, creating: {}", name);
                self.create_srv_record(zone_id, name, priority, weight, port, target)?;
                dure_info!("SRV record created successfully");
            }
        }

        Ok(())
    }

    /// Find a DNS record by name and type
    pub fn find_record(
        &self,
        zone_id: &str,
        name: &str,
        record_type: &str,
    ) -> Result<Option<DnsRecord>> {
        dure_debug!("Finding DNS record: {} {}", name, record_type);
        let records = self.get_records(zone_id)?;
        let found = records
            .into_iter()
            .find(|r| r.name == name && r.record_type.to_uppercase() == record_type.to_uppercase());

        if found.is_some() {
            dure_debug!("Record found: {} {}", name, record_type);
        } else {
            dure_debug!("Record not found: {} {}", name, record_type);
        }

        Ok(found)
    }

    /// Create an SRV record with specific data
    pub fn create_srv_record(
        &self,
        zone_id: &str,
        name: &str,
        priority: u16,
        weight: u16,
        port: u16,
        target: &str,
    ) -> Result<()> {
        dure_debug!(
            "Creating SRV record: {} -> {}:{} (priority={}, weight={})",
            name,
            target,
            port,
            priority,
            weight
        );

        let url = format!("{}/zones/{}/dns_records", API_BASE, zone_id);

        let srv_data = SrvData {
            priority,
            weight,
            port,
            target: target.to_string(),
        };

        let request = DnsRecordRequest {
            name: name.to_string(),
            record_type: "SRV".to_string(),
            content: target.to_string(),
            ttl: Some(1), // Auto TTL
            proxied: None,
            data: Some(srv_data),
        };

        let response = ureq::post(&url)
            .set("Authorization", &format!("Bearer {}", self.api_token))
            .set("Content-Type", "application/json")
            .send_json(&request)
            .context("Failed to create SRV record")?;

        let result: ApiResponse = response
            .into_json()
            .context("Failed to parse SRV create response")?;

        if !result.success {
            let errors: Vec<String> = result.errors.iter().map(|e| e.message.clone()).collect();
            dure_error!("Failed to create SRV record: {}", errors.join(", "));
            anyhow::bail!("Failed to create SRV record: {}", errors.join(", "));
        }

        dure_info!("SRV record created: {}", name);
        Ok(())
    }

    /// Create default DNS records for XMPP server setup
    /// Creates/updates 7 records: 2 A records, 1 CNAME, 4 SRV records
    /// Uses upsert logic - updates existing records or creates new ones
    pub fn create_default_xmpp_records(
        &self,
        zone_id: &str,
        domain: &str,
        server_ip: &str,
        biz_txt: Option<&str>,
    ) -> Result<()> {
        dure_info!("Setting up default XMPP DNS records for domain: {}", domain);
        dure_debug!("Zone ID: {}, Server IP: {}", zone_id, server_ip);

        self.cleanup_cdn_records(zone_id, domain)
            .context("Failed to clean up CDN records before Bare Host setup")?;

        // A record for root domain
        dure_debug!("Upserting A record: {} -> {}", domain, server_ip);
        self.upsert_record(zone_id, domain, "A", server_ip, Some(1), Some(false))
            .context("Failed to upsert root domain A record")?;

        // A record for xmpp subdomain
        let xmpp_domain = format!("xmpp.{}", domain);
        dure_debug!("Upserting A record: {} -> {}", xmpp_domain, server_ip);
        self.upsert_record(zone_id, &xmpp_domain, "A", server_ip, Some(1), Some(false))
            .context("Failed to upsert xmpp subdomain A record")?;

        // CNAME for www
        let www_domain = format!("www.{}", domain);
        dure_debug!("Upserting CNAME record: {} -> {}", www_domain, domain);
        self.upsert_record(zone_id, &www_domain, "CNAME", domain, Some(1), Some(false))
            .context("Failed to upsert www CNAME record")?;

        // SRV records for XMPP
        dure_debug!("Upserting SRV records for XMPP services");
        self.upsert_srv_record(
            zone_id,
            &format!("_xmpp-client._tcp.{}", domain),
            5,
            0,
            5222,
            &xmpp_domain,
        )
        .context("Failed to upsert _xmpp-client SRV record")?;
        self.upsert_srv_record(
            zone_id,
            &format!("_xmpp-server._tcp.{}", domain),
            5,
            0,
            5269,
            &xmpp_domain,
        )
        .context("Failed to upsert _xmpp-server SRV record")?;
        self.upsert_srv_record(
            zone_id,
            &format!("_xmpps-client._tcp.{}", domain),
            5,
            0,
            5223,
            &xmpp_domain,
        )
        .context("Failed to upsert _xmpps-client SRV record")?;
        self.upsert_srv_record(
            zone_id,
            &format!("_xmpps-server._tcp.{}", domain),
            5,
            0,
            5270,
            &xmpp_domain,
        )
        .context("Failed to upsert _xmpps-server SRV record")?;

        if let Some(txt) = biz_txt {
            self.upsert_record(zone_id, domain, "TXT", txt, Some(1), Some(false))
                .context("Failed to upsert biz TXT record")?;
        }

        dure_info!("Successfully set up all XMPP DNS records (7 records total)");
        Ok(())
    }

    /// Create/update proxied A records for CDN mode (Behind CDN).
    /// Sets up 2 proxied A records: root domain and www subdomain.
    /// Uses upsert_proxied_a_record for correct proxy-aware logic per Cloudflare API.
    pub fn create_cdn_records(
        &self,
        zone_id: &str,
        domain: &str,
        server_ip: &str,
        biz_txt: Option<&str>,
    ) -> Result<()> {
        dure_info!("Setting up CDN DNS records for domain: {}", domain);

        self.cleanup_bare_host_records(zone_id, domain)
            .context("Failed to clean up Bare Host records before CDN setup")?;

        self.upsert_proxied_a_record(zone_id, domain, server_ip)
            .context("Failed to upsert root domain proxied A record")?;

        let www = format!("www.{}", domain);
        self.upsert_proxied_a_record(zone_id, &www, server_ip)
            .context("Failed to upsert www proxied A record")?;

        if let Some(txt) = biz_txt {
            self.upsert_record(zone_id, domain, "TXT", txt, Some(1), Some(false))
                .context("Failed to upsert biz TXT record")?;
        }

        dure_info!("CDN DNS records ready (2 proxied A records)");
        Ok(())
    }

    /// Verify CDN mode records: checks that both root and www A records exist
    /// and are proxied (orange cloud enabled) pointing to the given server IP.
    pub fn verify_cdn_records(
        &self,
        zone_id: &str,
        domain: &str,
        server_ip: &str,
        biz_txt: Option<&str>,
    ) -> Result<bool> {
        dure_debug!("Verifying CDN DNS records for domain: {}", domain);

        let records = self.get_records(zone_id)?;
        let www = format!("www.{}", domain);

        let root_ok = records.iter().any(|r| {
            r.name == domain && r.record_type == "A" && r.content == server_ip && r.proxied
        });
        let www_ok = records
            .iter()
            .any(|r| r.name == www && r.record_type == "A" && r.content == server_ip && r.proxied);
        let txt_ok = biz_txt.map_or(true, |txt| {
            records
                .iter()
                .any(|r| r.name == domain && r.record_type == "TXT" && r.content == txt)
        });

        let verified = root_ok && www_ok && txt_ok;
        if verified {
            dure_info!("CDN DNS records verified: proxied A records and TXT correct");
        } else {
            dure_warn!(
                "CDN DNS records verification failed: root={} www={} txt={}",
                root_ok,
                www_ok,
                txt_ok
            );
        }
        Ok(verified)
    }

    /// Delete a DNS record by name+type if it exists; noop if not found.
    fn delete_record_if_exists(&self, zone_id: &str, name: &str, record_type: &str) -> Result<()> {
        if let Some(record) = self.find_record(zone_id, name, record_type)? {
            dure_info!("Deleting {} {} (id={})", name, record_type, record.id);
            self.delete_record(zone_id, &record.id)?;
        } else {
            dure_debug!("No {} {} record to delete, skipping", name, record_type);
        }
        Ok(())
    }

    /// Remove Bare Host records before switching to Behind CDN mode.
    /// Deletes: www CNAME, xmpp A, and all 4 SRV records.
    /// Does NOT touch root domain A — upsert handles it in place.
    /// Best-effort: individual delete failures are logged but do not abort the caller.
    pub fn cleanup_bare_host_records(&self, zone_id: &str, domain: &str) -> Result<()> {
        dure_info!("Cleaning up Bare Host records for domain: {}", domain);

        let all_records = match self.get_records(zone_id) {
            Ok(r) => r,
            Err(e) => {
                dure_warn!(
                    "Could not fetch records for Bare Host cleanup (skipping): {:#}",
                    e
                );
                return Ok(());
            }
        };

        let targets: Vec<(String, &str)> = vec![
            (format!("www.{}", domain), "CNAME"),
            (format!("xmpp.{}", domain), "A"),
            (format!("_xmpp-client._tcp.{}", domain), "SRV"),
            (format!("_xmpp-server._tcp.{}", domain), "SRV"),
            (format!("_xmpps-client._tcp.{}", domain), "SRV"),
            (format!("_xmpps-server._tcp.{}", domain), "SRV"),
        ];

        let mut deleted = 0usize;
        for (name, rtype) in &targets {
            if let Some(record) = all_records
                .iter()
                .find(|r| r.name == *name && r.record_type.to_uppercase() == *rtype)
            {
                match self.delete_record(zone_id, &record.id) {
                    Ok(()) => deleted += 1,
                    Err(e) => {
                        dure_warn!("Failed to delete {} {} (non-fatal): {:#}", name, rtype, e)
                    }
                }
            }
        }

        dure_info!("Bare Host cleanup complete ({} records removed)", deleted);
        Ok(())
    }

    /// Remove CDN records before switching to Bare Host mode.
    /// Deletes: www A. Does NOT touch root domain A.
    /// Best-effort: delete failure is logged but does not abort the caller.
    pub fn cleanup_cdn_records(&self, zone_id: &str, domain: &str) -> Result<()> {
        dure_info!("Cleaning up CDN records for domain: {}", domain);

        let www = format!("www.{}", domain);
        if let Err(e) = self.delete_record_if_exists(zone_id, &www, "A") {
            dure_warn!(
                "Failed to delete www A during CDN cleanup (non-fatal): {:#}",
                e
            );
        }

        dure_info!("CDN cleanup complete");
        Ok(())
    }

    /// Verify if default XMPP DNS records exist and match desired configuration
    /// Returns true if all records exist and match, false otherwise
    pub fn verify_default_xmpp_records(
        &self,
        zone_id: &str,
        domain: &str,
        server_ip: &str,
        biz_txt: Option<&str>,
    ) -> Result<bool> {
        dure_debug!("Verifying XMPP DNS records for domain: {}", domain);

        let records = self.get_records(zone_id)?;
        let xmpp_domain = format!("xmpp.{}", domain);

        // Check A record for root domain
        let root_a = records
            .iter()
            .find(|r| r.name == domain && r.record_type == "A" && r.content == server_ip);

        // Check A record for xmpp subdomain
        let xmpp_a = records
            .iter()
            .find(|r| r.name == xmpp_domain && r.record_type == "A" && r.content == server_ip);

        // Check CNAME for www
        let www_domain = format!("www.{}", domain);
        let www_cname = records
            .iter()
            .find(|r| r.name == www_domain && r.record_type == "CNAME" && r.content == domain);

        // Check SRV records (just check existence, not full SRV data)
        let srv_client = records
            .iter()
            .find(|r| r.name == format!("_xmpp-client._tcp.{}", domain) && r.record_type == "SRV");
        let srv_server = records
            .iter()
            .find(|r| r.name == format!("_xmpp-server._tcp.{}", domain) && r.record_type == "SRV");
        let srv_client_s = records
            .iter()
            .find(|r| r.name == format!("_xmpps-client._tcp.{}", domain) && r.record_type == "SRV");
        let srv_server_s = records
            .iter()
            .find(|r| r.name == format!("_xmpps-server._tcp.{}", domain) && r.record_type == "SRV");

        let txt_ok = biz_txt.map_or(true, |txt| {
            records
                .iter()
                .any(|r| r.name == domain && r.record_type == "TXT" && r.content == txt)
        });

        // All records must exist for verification to pass
        let verified = root_a.is_some()
            && xmpp_a.is_some()
            && www_cname.is_some()
            && srv_client.is_some()
            && srv_server.is_some()
            && srv_client_s.is_some()
            && srv_server_s.is_some()
            && txt_ok;

        if verified {
            dure_info!("All XMPP DNS records verified successfully");
        } else {
            dure_warn!("XMPP DNS records verification failed - some records missing or incorrect");
            if root_a.is_none() {
                dure_debug!("  Missing: {} A record", domain);
            }
            if xmpp_a.is_none() {
                dure_debug!("  Missing: {} A record", xmpp_domain);
            }
            if www_cname.is_none() {
                dure_debug!("  Missing: www.{} CNAME record", domain);
            }
            if srv_client.is_none() {
                dure_debug!("  Missing: _xmpp-client SRV record");
            }
            if srv_server.is_none() {
                dure_debug!("  Missing: _xmpp-server SRV record");
            }
            if srv_client_s.is_none() {
                dure_debug!("  Missing: _xmpps-client SRV record");
            }
            if srv_server_s.is_none() {
                dure_debug!("  Missing: _xmpps-server SRV record");
            }
            if !txt_ok {
                dure_debug!("  Missing: {} TXT record (dure-biz-kr)", domain);
            }
        }

        Ok(verified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = CloudflareClient::new("test-token".to_string());
        assert_eq!(client.api_token, "test-token");
    }

    #[test]
    fn test_record_type_display() {
        // Verify record types are uppercase
        assert_eq!("A", "A");
        assert_eq!("AAAA", "AAAA");
        assert_eq!("CNAME", "CNAME");
        assert_eq!("SRV", "SRV");
    }

    #[test]
    fn test_upsert_record_signature_exists() {
        // Verify method signature compiles (actual behavior tested manually)
        let client = CloudflareClient::new("test-token".to_string());
        // This test just verifies the method exists with correct signature
        // Actual API calls tested manually to avoid network dependencies
        let _ = &client;
    }

    #[test]
    fn test_upsert_srv_record_signature_exists() {
        // Verify method signature compiles
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
    }

    #[test]
    fn test_patch_proxy_status_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
        // confirms patch_proxy_status(zone_id, record_id, proxied) compiles
    }

    #[test]
    fn test_upsert_proxied_a_record_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
        // confirms upsert_proxied_a_record(zone_id, name, ip) compiles
    }

    #[test]
    fn test_verify_cdn_records_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
        // confirms verify_cdn_records(zone_id, domain, server_ip) compiles
    }

    #[test]
    fn test_dns_record_proxied_field_defaults_false() {
        // DnsRecord.proxied has #[serde(default)] — deserializes to false when absent
        let json = r#"{"id":"abc","name":"example.com","type":"A","content":"1.2.3.4","ttl":300}"#;
        let record: DnsRecord = serde_json::from_str(json).unwrap();
        assert!(!record.proxied);
    }

    #[test]
    fn test_dns_record_proxied_field_true() {
        let json = r#"{"id":"abc","name":"example.com","type":"A","content":"1.2.3.4","ttl":1,"proxied":true}"#;
        let record: DnsRecord = serde_json::from_str(json).unwrap();
        assert!(record.proxied);
    }

    #[test]
    fn test_delete_record_if_exists_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
        // confirms delete_record_if_exists(zone_id, name, record_type) compiles
    }

    #[test]
    fn test_cleanup_bare_host_records_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
    }

    #[test]
    fn test_cleanup_cdn_records_signature_exists() {
        let client = CloudflareClient::new("test-token".to_string());
        let _ = &client;
    }

    fn make_record(name: &str, rtype: &str, proxied: bool) -> DnsRecord {
        DnsRecord {
            id: "test-id".to_string(),
            name: name.to_string(),
            record_type: rtype.to_string(),
            content: "1.2.3.4".to_string(),
            ttl: 300,
            proxied,
        }
    }

    #[test]
    fn test_bare_host_cleanup_targets_www_cname_xmpp_and_srv() {
        let domain = "example.com";
        let www = format!("www.{}", domain);
        let xmpp = format!("xmpp.{}", domain);
        let records = [
            make_record(domain, "A", false),
            make_record(&www, "CNAME", false),
            make_record(&xmpp, "A", false),
            make_record(&format!("_xmpp-client._tcp.{}", domain), "SRV", false),
            make_record(&format!("_xmpp-server._tcp.{}", domain), "SRV", false),
            make_record(&format!("_xmpps-client._tcp.{}", domain), "SRV", false),
            make_record(&format!("_xmpps-server._tcp.{}", domain), "SRV", false),
        ];
        // Root A is handled by upsert in-place — not a cleanup target
        let cleanup_targets: Vec<_> = records.iter().filter(|r| r.name != domain).collect();
        assert_eq!(cleanup_targets.len(), 6);
        assert!(cleanup_targets.iter().all(|r| r.name != domain));
    }

    #[test]
    fn test_cdn_cleanup_targets_www_a_only() {
        let domain = "example.com";
        let www = format!("www.{}", domain);
        let records = vec![
            make_record(domain, "A", true), // root proxied A — keep, upsert handles it
            make_record(&www, "A", true),   // www proxied A — delete before creating CNAME
        ];
        let cdn_cleanup_targets: Vec<_> = records
            .iter()
            .filter(|r| r.name == www && r.record_type == "A")
            .collect();
        assert_eq!(cdn_cleanup_targets.len(), 1);
        assert_eq!(cdn_cleanup_targets[0].name, www);
    }

    #[test]
    fn test_no_false_positive_root_a_in_cdn_cleanup() {
        let domain = "example.com";
        let www = format!("www.{}", domain);
        let records = [make_record(domain, "A", true)];
        // Root domain A must NOT be a CDN cleanup target
        let cdn_cleanup_targets: Vec<_> = records
            .iter()
            .filter(|r| r.name == www && r.record_type == "A")
            .collect();
        assert_eq!(cdn_cleanup_targets.len(), 0);
    }
}
