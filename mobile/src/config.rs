//! Application configuration management
//!
//! Loads configuration from YAML file on desktop and Android platforms.
//! WASM platform uses defaults only.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// VM instance information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmInstance {
    pub name: String,
    pub instance_id: String,
    pub zone: String,
    pub gcp_region: String,
    pub machine_type: String,
    pub status: String,
    pub external_ip: Option<String>,
    pub internal_ip: Option<String>,
    pub gcp_project_id: String,
    pub gcp_billing_account: Option<String>,
    pub created_at: i64, // Unix timestamp
    #[serde(default)]
    pub ssh_key_name: Option<String>, // Keyring domain for SSH private key
}

/// Cloud platform configuration (GCP)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloudPlatformConfig {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub platform_type: String, // "gcp"

    // GCP specific
    pub gcp_oauth_access_token: Option<String>,
    pub gcp_oauth_refresh_token: Option<String>,
    pub gcp_oauth_token_expiry: Option<i64>, // Unix timestamp
    pub gcp_connected_email: Option<String>, // Connected Google account email
    pub gcp_selected_project_id: Option<String>, // Selected GCP project for this platform

    // Common fields
    pub api_token: Option<String>,
    pub service_account_json: Option<String>,

    // VM instances (for GCP)
    #[serde(default)]
    pub vms: Vec<VmInstance>,

    // Status cache fields (optional to avoid cluttering YAML when empty)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_total_project_count: Option<usize>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_vm_status: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_firewall_status: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_vm_external_ip: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_status_refresh: Option<i64>,

    // SSH connection test result cache (Task 6)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_ssh_connection_success: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_ssh_connection_message: Option<String>,

    // DNS wizard domain binding
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound_domain: Option<String>,

    // Re-authentication requirement flag (set when refresh_token is invalid/expired)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_reauth: Option<bool>,
}

/// Platform configuration (deprecated, use platforms list)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlatformConfig {
    pub name: String,
}

/// SSL certificate configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CertConfig {
    /// Email for Let's Encrypt notifications
    pub email: Option<String>,
    /// Accept Let's Encrypt Terms of Service (https://letsencrypt.org/documents/LE-SA-v1.4-April-3-2024.pdf)
    pub lego_tos_accepted: Option<bool>,
    /// Path to certificate file (.crt) - auto-updated by acme commands
    pub cert_path: Option<String>,
    /// Path to private key file (.key) - auto-updated by acme commands
    pub key_path: Option<String>,
    /// Path to issuer certificate (.issuer.crt) - auto-updated by acme commands
    pub issuer_path: Option<String>,
}

/// DNS provider credentials for Cloudflare
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CloudflareConfig {
    /// Cloudflare API Token (preferred) or Email
    pub api_token: Option<String>,
    /// Cloudflare Email (legacy, use with api_key)
    pub email: Option<String>,
    /// Cloudflare API Key (legacy, use with email)
    pub api_key: Option<String>,
}

/// DNS provider credentials for DuckDNS
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DuckDnsConfig {
    /// DuckDNS token
    pub token: Option<String>,
}

/// DNS provider credentials for Google Cloud DNS
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GoogleCloudConfig {
    /// GCP project ID
    pub project: Option<String>,
    /// Path to service account JSON file
    pub service_account_file: Option<String>,
    /// Service account to impersonate (optional)
    pub impersonate_service_account: Option<String>,
}

/// DNS provider credentials for Porkbun
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PorkbunConfig {
    /// Porkbun API Key
    pub api_key: Option<String>,
    /// Porkbun Secret API Key
    pub secret_api_key: Option<String>,
}

/// Domain configuration including SSL certificates
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DomainConfig {
    /// Primary domain name (e.g., "example.com" or "dure.app")
    pub name: String,

    /// DNS provider type: "cloudflare", "duckdns", "gcloud", or "porkbun"
    pub dns_provider: String,

    /// SSL certificate configuration
    #[serde(default)]
    pub cert: CertConfig,

    /// Cloudflare DNS provider credentials (if dns_provider = "cloudflare")
    #[serde(default)]
    pub cloudflare: CloudflareConfig,

    /// DuckDNS provider credentials (if dns_provider = "duckdns")
    #[serde(default)]
    pub duckdns: DuckDnsConfig,

    /// Google Cloud DNS provider credentials (if dns_provider = "gcloud")
    #[serde(default)]
    pub gcloud: GoogleCloudConfig,

    /// Porkbun DNS provider credentials (if dns_provider = "porkbun")
    #[serde(default)]
    pub porkbun: PorkbunConfig,
}

/// DNS domain entry for DNS management table
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DnsDomainConfig {
    /// DNS provider (e.g., "cloudflare")
    pub provider: String,
    /// Domain name (e.g., "example.com")
    pub domain: String,
    /// Zone ID from provider (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<String>,
    /// Account ID from provider (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Platform ID binding (GCP project ID, optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform_id: Option<String>,

    // Cloudflare OAuth tokens (similar to GCP pattern in CloudPlatformConfig)
    // ponytail: Plain YAML storage (like GCP), upgrade to keyring when critical
    /// OAuth access token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_access_token: Option<String>,
    /// OAuth refresh token
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_refresh_token: Option<String>,
    /// OAuth token expiry (Unix timestamp)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_token_expiry: Option<u64>,

    // Cached check results (like SSH tab pattern)
    /// Last NS server check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_ns_check: Option<crate::ui_tabs::dns::NsCheckResult>,
    /// Last DNS settings check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_settings_check: Option<crate::ui_tabs::dns::SettingsCheckResult>,
    /// Last HTTPS connection check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_https_check: Option<crate::ui_tabs::dns::HttpsCheckResult>,
    /// Linked seller info ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seller_info_id: Option<String>,
}

/// Mycart site configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MycartSiteConfig {
    /// Site address (e.g., "dure.co")
    pub site_address: String,
    /// Admin email address
    pub email: String,
    /// Encrypted password (base64 encoded)
    pub encrypted_password: String,
    /// JWT token for API access
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jwt_token: Option<String>,
    /// Creation timestamp
    pub created_at: u64,
    /// Last update timestamp
    pub updated_at: u64,
    /// Linked platform ID (GCP project ID)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform_id: Option<String>,
    /// Linked SSH host (IP or hostname)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ssh_host: Option<String>,
}

/// Seller (business) information for legal/compliance requirements
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SellerInfoConfig {
    /// Unique ID (UUID v4)
    pub id: String,
    /// Business/trade name
    pub business_name: String,
    /// Legal representative name
    pub representative: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub business_phone: String,
    /// Business registration number
    pub business_registration_no: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub business_address: String,
    /// Remote sales registration number (통신판매업신고번호)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub remote_sales_reg_no: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub business_email: String,
    pub created_at: u64,
    pub updated_at: u64,
}

/// Linux distribution variant for a remote SSH host
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxDistro {
    #[default]
    Unknown,
    Debian,
    Rocky9,
    Rocky10,
}

impl LinuxDistro {
    /// Parse `/etc/os-release` ID and VERSION_ID fields into a distro variant.
    pub fn detect(id: &str, version_id: &str) -> Self {
        match id.trim_matches('"') {
            "debian" => Self::Debian,
            "rocky" if version_id.starts_with('9') => Self::Rocky9,
            "rocky" if version_id.starts_with("10") => Self::Rocky10,
            _ => Self::Unknown,
        }
    }

    /// Package manager command (`apt` or `dnf`). Unknown falls back to apt.
    pub fn package_manager(&self) -> &'static str {
        match self {
            Self::Rocky9 | Self::Rocky10 => "dnf",
            _ => "apt",
        }
    }

    /// Whether the host uses RPM-based package tooling.
    pub fn uses_rpm(&self) -> bool {
        matches!(self, Self::Rocky9 | Self::Rocky10)
    }
}

#[cfg(test)]
mod distro_tests {
    use super::LinuxDistro;

    #[test]
    fn detect_rocky9() {
        assert_eq!(LinuxDistro::detect("rocky", "9.3"), LinuxDistro::Rocky9);
    }

    #[test]
    fn detect_rocky10() {
        assert_eq!(LinuxDistro::detect("rocky", "10.0"), LinuxDistro::Rocky10);
    }

    #[test]
    fn detect_debian() {
        assert_eq!(LinuxDistro::detect("debian", "13"), LinuxDistro::Debian);
    }

    #[test]
    fn detect_unknown_falls_back() {
        assert_eq!(LinuxDistro::detect("arch", ""), LinuxDistro::Unknown);
        assert_eq!(LinuxDistro::detect("", ""), LinuxDistro::Unknown);
    }

    #[test]
    fn rocky_uses_dnf() {
        assert_eq!(LinuxDistro::Rocky9.package_manager(), "dnf");
        assert_eq!(LinuxDistro::Rocky10.package_manager(), "dnf");
    }

    #[test]
    fn debian_and_unknown_use_apt() {
        assert_eq!(LinuxDistro::Debian.package_manager(), "apt");
        assert_eq!(LinuxDistro::Unknown.package_manager(), "apt");
    }

    #[test]
    fn rpm_flags() {
        assert!(LinuxDistro::Rocky9.uses_rpm());
        assert!(LinuxDistro::Rocky10.uses_rpm());
        assert!(!LinuxDistro::Debian.uses_rpm());
        assert!(!LinuxDistro::Unknown.uses_rpm());
    }
}

/// SSH host configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshHostConfig {
    /// SSH connection string (e.g., "username@dure.com")
    pub host: String,
    /// Optional password for authentication (plain text, legacy — prefer password_keyring_domain)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// Keyring domain for SSH password stored in kdbx (e.g., "ssh_pw.user@host")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_keyring_domain: Option<String>,
    /// Optional path to private key file
    pub private_key_path: Option<String>,
    /// Optional keyring domain for private key (e.g., "gcp.platform.vm-name")
    #[serde(default)]
    pub keyring_domain: Option<String>,
    /// Optional keyring domain for su/sudo password (e.g., "su.root@1.2.3.4")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub su_keyring_domain: Option<String>,
    /// SSH port (default: 22)
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    /// Initialization status
    #[serde(default)]
    pub initialized: bool,
    /// Last connection status
    #[serde(skip)]
    pub last_status: Option<String>,
    /// Platform ID - links to platform's project ID (gcp_selected_project_id, etc.)
    #[serde(default, alias = "platform_name")] // backward compat: read old field name
    pub platform_id: Option<String>,

    /// Docker containers installed on this host
    #[serde(default)]
    pub docker_containers: Vec<DockerContainerConfig>,

    // Cached check results
    /// Last SSH connection check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_ssh_check: Option<crate::ui_tabs::ssh::SshCheckResult>,
    /// Last host packages check result
    #[cfg(feature = "gui")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        alias = "last_base_check"
    )]
    pub last_host_check: Option<crate::ui_tabs::ssh::HostCheckResult>,
    /// Last Docker check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_docker_check: Option<crate::ui_tabs::ssh::DockerCheckResult>,
    /// Last Dure service check result
    #[cfg(feature = "gui")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_dure_check: Option<crate::ui_tabs::ssh::DureCheckResult>,

    // SSH Tunnel configuration
    /// Enable SSH tunnel for this host
    #[serde(default)]
    pub tunnel_enabled: bool,
    /// Local port for tunnel (e.g., 8080)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel_local_port: Option<u16>,
    /// Remote host to forward to (e.g., "127.0.0.1" or "example.com")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel_remote_host: Option<String>,
    /// Remote port to forward to (e.g., 80, 443)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tunnel_remote_port: Option<u16>,
    /// Detected Linux distribution (auto-populated on first Refresh/CheckHost)
    #[serde(default)]
    pub distro: LinuxDistro,
}

fn default_ssh_port() -> u16 {
    22
}

/// Docker container configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContainerConfig {
    /// Unique instance name (e.g., "wireguard-us")
    pub name: String,
    /// Docker Hub image (e.g., "linuxserver/wireguard")
    pub image: String,
    /// Image tag (e.g., "latest", "v1.2.3")
    pub tag: String,
    /// Port mappings (host_port, container_port)
    pub ports: Vec<(u16, u16)>,
    /// Environment variables
    pub env: Vec<(String, String)>,
    /// Container status (running, stopped, error)
    pub status: String,
}

impl Default for SshHostConfig {
    fn default() -> Self {
        Self {
            host: String::new(),
            password: None,
            password_keyring_domain: None,
            private_key_path: None,
            keyring_domain: None,
            port: default_ssh_port(),
            initialized: false,
            last_status: None,
            platform_id: None,
            docker_containers: Vec::new(),
            #[cfg(feature = "gui")]
            last_ssh_check: None,
            #[cfg(feature = "gui")]
            last_host_check: None,
            #[cfg(feature = "gui")]
            last_docker_check: None,
            #[cfg(feature = "gui")]
            last_dure_check: None,
            tunnel_enabled: false,
            tunnel_local_port: None,
            tunnel_remote_host: None,
            tunnel_remote_port: None,
            su_keyring_domain: None,
            distro: LinuxDistro::Unknown,
        }
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServerConfig {
    pub web_provider: String,
    pub web_provider_token: String,
    pub db_provider: String,
    /// Enable TLS/SSL for HTTPS and WSS (default: true for production, false for development)
    #[serde(default = "default_use_tls")]
    pub use_tls: bool,
    /// Enable HTTP request/response debug logging (default: false)
    #[serde(default)]
    pub debug_http: bool,
}

fn default_use_tls() -> bool {
    true
}

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub platform: PlatformConfig,
    #[serde(default)]
    pub platforms: Vec<CloudPlatformConfig>,
    #[serde(default)]
    pub domain: DomainConfig,
    #[serde(default)]
    pub dns_domains: Vec<DnsDomainConfig>,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub ssh_hosts: Vec<SshHostConfig>,
    #[serde(default)]
    pub mycart_sites: Vec<MycartSiteConfig>,
    #[serde(default)]
    pub seller_infos: Vec<SellerInfoConfig>,
}

impl AppConfig {
    /// Load configuration from file
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(path: &PathBuf) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: AppConfig = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration from file or return default
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_or_default(path: &PathBuf) -> Self {
        Self::load(path).unwrap_or_default()
    }

    /// Save configuration to file
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self, path: &PathBuf) -> anyhow::Result<()> {
        let yaml = serde_yaml::to_string(self)?;
        std::fs::write(path, yaml)?;
        Ok(())
    }

    /// WASM always uses default (no file system access)
    #[cfg(target_arch = "wasm32")]
    pub fn load_or_default(_path: &PathBuf) -> Self {
        Self::default()
    }

    /// Android-specific defaults (no filesystem access for config.yml)
    #[cfg(target_os = "android")]
    pub fn default_android() -> Self {
        Self::default()
    }

    // ============================================================================
    // Profile-aware config methods
    // ============================================================================

    /// Load configuration for a specific profile
    ///
    /// Uses the profile's config.yml path for loading.
    ///
    /// # Example
    /// ```ignore
    /// use mobile::calc::profile::ProfileContext;
    /// use mobile::config::AppConfig;
    ///
    /// let profile = ProfileContext::new("my-profile")?;
    /// let config = AppConfig::load_for_profile(&profile)?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_for_profile(
        profile: &crate::calc::profile::ProfileContext,
    ) -> anyhow::Result<Self> {
        Self::load(&profile.config_file)
    }

    /// Load configuration for a profile or return default
    ///
    /// Profile-aware version of `load_or_default()`. Uses the profile's
    /// config.yml path.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_or_default_for_profile(profile: &crate::calc::profile::ProfileContext) -> Self {
        Self::load_for_profile(profile).unwrap_or_default()
    }

    /// Save configuration for a specific profile
    ///
    /// Uses the profile's config.yml path for saving.
    ///
    /// # Example
    /// ```ignore
    /// use mobile::calc::profile::ProfileContext;
    /// use mobile::config::AppConfig;
    ///
    /// let profile = ProfileContext::new("my-profile")?;
    /// let mut config = AppConfig::load_or_default_for_profile(&profile);
    /// // Modify config...
    /// config.save_for_profile(&profile)?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_for_profile(
        &self,
        profile: &crate::calc::profile::ProfileContext,
    ) -> anyhow::Result<()> {
        self.save(&profile.config_file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cloud_platform_config_with_selected_project() {
        let config = CloudPlatformConfig {
            platform_type: "gcp".to_string(),
            gcp_selected_project_id: Some("dure".to_string()),
            gcp_connected_email: None,
            gcp_oauth_access_token: None,
            gcp_oauth_refresh_token: None,
            gcp_oauth_token_expiry: None,
            api_token: None,
            service_account_json: None,
            vms: vec![],
            ..Default::default()
        };

        assert_eq!(config.gcp_selected_project_id, Some("dure".to_string()));
    }

    #[test]
    fn test_config_serialization_with_selected_project() {
        let config = CloudPlatformConfig {
            platform_type: "gcp".to_string(),
            gcp_selected_project_id: Some("project-123".to_string()),
            gcp_connected_email: None,
            gcp_oauth_access_token: None,
            gcp_oauth_refresh_token: None,
            gcp_oauth_token_expiry: None,
            api_token: None,
            service_account_json: None,
            vms: vec![],
            ..Default::default()
        };

        let yaml = serde_yaml::to_string(&config).unwrap();
        assert!(yaml.contains("gcp_selected_project_id: project-123"));

        let deserialized: CloudPlatformConfig = serde_yaml::from_str(&yaml).unwrap();
        assert_eq!(
            deserialized.gcp_selected_project_id,
            Some("project-123".to_string())
        );
    }
}
