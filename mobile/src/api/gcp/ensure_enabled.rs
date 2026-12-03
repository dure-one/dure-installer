//! Pure helpers for enabling a GCP service and waiting for it to become ENABLED.

use anyhow::{anyhow, Result};
use std::time::{Duration, Instant};

/// True if a Service Usage `services.get` body reports `state == "ENABLED"`.
pub fn is_enabled_state(body: &serde_json::Value) -> bool {
    body["state"].as_str() == Some("ENABLED")
}

/// True if an API error body says the service is disabled / unused in the project.
pub fn is_service_disabled_error(body: &str) -> bool {
    body.contains("SERVICE_DISABLED")
        || body.contains("has not been used in project")
        || body.contains("it is disabled")
}

/// Ensure a service is enabled: check, enable if needed, then poll until enabled.
///
/// Closures keep this free of I/O so it can be unit tested.
pub fn ensure_enabled_with(
    mut is_enabled: impl FnMut() -> Result<bool>,
    enable: impl FnOnce() -> Result<()>,
    timeout: Duration,
    poll_interval: Duration,
) -> Result<()> {
    if is_enabled()? {
        return Ok(());
    }
    enable()?;

    let start = Instant::now();
    loop {
        if is_enabled()? {
            return Ok(());
        }
        if start.elapsed() >= timeout {
            return Err(anyhow!(
                "Service did not become enabled within {}s",
                timeout.as_secs()
            ));
        }
        std::thread::sleep(poll_interval);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::time::Duration;

    #[test]
    fn state_enabled_detected() {
        assert!(is_enabled_state(&serde_json::json!({"state":"ENABLED"})));
        assert!(!is_enabled_state(&serde_json::json!({"state":"DISABLED"})));
        assert!(!is_enabled_state(&serde_json::json!({})));
    }

    #[test]
    fn skips_enable_when_already_enabled() {
        let enables = Cell::new(0);
        let r = ensure_enabled_with(
            || Ok(true),
            || {
                enables.set(enables.get() + 1);
                Ok(())
            },
            Duration::from_millis(50),
            Duration::from_millis(1),
        );
        assert!(r.is_ok());
        assert_eq!(enables.get(), 0);
    }

    #[test]
    fn enables_then_polls_until_enabled() {
        let checks = Cell::new(0);
        let enables = Cell::new(0);
        let r = ensure_enabled_with(
            || {
                checks.set(checks.get() + 1);
                Ok(checks.get() >= 4)
            },
            || {
                enables.set(enables.get() + 1);
                Ok(())
            },
            Duration::from_secs(5),
            Duration::from_millis(1),
        );
        assert!(r.is_ok());
        assert_eq!(enables.get(), 1);
        assert!(checks.get() >= 4);
    }

    #[test]
    fn times_out_if_never_enabled() {
        let r = ensure_enabled_with(
            || Ok(false),
            || Ok(()),
            Duration::from_millis(20),
            Duration::from_millis(5),
        );
        assert!(r
            .unwrap_err()
            .to_string()
            .contains("did not become enabled"));
    }

    #[test]
    fn propagates_enable_failure() {
        let r = ensure_enabled_with(
            || Ok(false),
            || Err(anyhow::anyhow!("HTTP 403 denied")),
            Duration::from_millis(20),
            Duration::from_millis(5),
        );
        assert!(r.unwrap_err().to_string().contains("403"));
    }

    #[test]
    fn service_disabled_error_detected() {
        let body =
            r#"{"error":{"status":"PERMISSION_DENIED","details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        assert!(is_service_disabled_error(body));
        assert!(is_service_disabled_error(
            "Compute Engine API has not been used in project x before or it is disabled."
        ));
        assert!(!is_service_disabled_error("quota exceeded"));
    }
}
