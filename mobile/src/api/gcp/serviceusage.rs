//! GCP Service Usage API module
//!
//! Handles enabling and checking GCP service APIs.

use crate::{dure_debug, dure_error, dure_info, dure_warn};
use anyhow::Result;

use super::ensure_enabled::{ensure_enabled_with, is_enabled_state};
use super::{GcpRestClient, GCP_SERVICE_USAGE_API_BASE};

/// Compute Engine service name
pub const COMPUTE_SERVICE: &str = "compute.googleapis.com";

/// Public Certificate Authority API service name
pub const PUBLICCA_SERVICE: &str = "publicca.googleapis.com";

/// Max time to wait for a freshly enabled service to report ENABLED
const ENABLE_TIMEOUT_SECS: u64 = 120;
const ENABLE_POLL_SECS: u64 = 3;

// ============================================================================
// API Methods on GcpRestClient
// ============================================================================

impl GcpRestClient {
    /// Enable a GCP service API
    ///
    /// # Arguments
    /// * `project_id` - The GCP project ID
    /// * `service` - The service name (e.g., "bigquery.googleapis.com")
    ///
    /// # Example
    /// ```no_run
    /// # use dure::api::gcp::GcpRestClient;
    /// let client = GcpRestClient::new("token".to_string());
    /// client.enable_service("my-project", "bigquery.googleapis.com")?;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    pub fn enable_service(&self, project_id: &str, service: &str) -> Result<()> {
        let url = format!(
            "{}/projects/{}/services/{}:enable",
            GCP_SERVICE_USAGE_API_BASE, project_id, service
        );

        let response = self.post(&url, "{}")?;
        let status = response.status();

        if status == 200 || status == 201 {
            Ok(())
        } else {
            let body = response.into_string().unwrap_or_default();
            Err(anyhow::anyhow!(
                "Failed to enable service {}: HTTP {} - {}",
                service,
                status,
                body
            ))
        }
    }

    /// Check if a GCP service API is enabled
    ///
    /// # Arguments
    /// * `project_id` - The GCP project ID
    /// * `service` - The service name (e.g., "bigquery.googleapis.com")
    pub fn is_service_enabled(&self, project_id: &str, service: &str) -> Result<bool> {
        let url = format!(
            "{}/projects/{}/services/{}",
            GCP_SERVICE_USAGE_API_BASE, project_id, service
        );

        let response = self.get(&url)?;
        let body: serde_json::Value = response.into_json()?;

        Ok(is_enabled_state(&body))
    }

    /// Enable a service if needed and block until it reports ENABLED.
    ///
    /// Needs OAuth scope `cloud-platform` (or `service.management`) and an
    /// account with `serviceusage.services.enable` (e.g. Owner/Editor).
    pub fn ensure_service_enabled(&self, project_id: &str, service: &str) -> Result<()> {
        ensure_enabled_with(
            || match self.is_service_enabled(project_id, service) {
                Ok(enabled) => Ok(enabled),
                // Compute (etc.) not yet used: serviceusage may 403/404 on get; treat as disabled
                Err(e) => {
                    dure_debug!("Service state check failed for {}: {}", service, e);
                    Ok(false)
                }
            },
            || {
                dure_info!("Enabling {} for project {}...", service, project_id);
                self.enable_service(project_id, service)
            },
            std::time::Duration::from_secs(ENABLE_TIMEOUT_SECS),
            std::time::Duration::from_secs(ENABLE_POLL_SECS),
        )
    }
}
