//! Mycart sign-in helpers (pure, no network).
//!
//! Backend `POST /api/sign/in` returns
//! `{"success":true,"message":"Signed in","result":{"access_token":"..","expires_at":N}}`
//! and sets the refresh token in an HttpOnly `token` cookie scoped to
//! `/api/sign/refresh`. Older servers returned the JWT as a plain string `result`.

use anyhow::{anyhow, Result};

/// URL of the sign-in endpoint for a (normalized) site host.
pub fn sign_in_url(site: &str) -> String {
    format!("https://{}/api/sign/in", site)
}

/// Parse a sign-in response body.
///
/// * `Ok(Some(token))` - signed in, access token returned
/// * `Ok(None)` - server reported `success: false` (bad credentials)
/// * `Err(_)` - malformed body or success without a token
pub fn parse_sign_in_response(body: &str) -> Result<Option<String>> {
    let value: serde_json::Value =
        serde_json::from_str(body).map_err(|e| anyhow!("Failed to parse response: {}", e))?;

    if value.get("success").and_then(|v| v.as_bool()) != Some(true) {
        return Ok(None);
    }

    // New format: result.access_token. Legacy: result is the token string.
    let token = match value.get("result") {
        Some(serde_json::Value::String(s)) => Some(s.as_str()),
        Some(obj) => obj.get("access_token").and_then(|t| t.as_str()),
        None => None,
    };

    match token {
        Some(t) if !t.is_empty() => Ok(Some(t.to_string())),
        _ => Err(anyhow!("No token in response")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_parses_new_access_token_object() {
        let body = r#"{"success":true,"message":"Signed in","result":{"access_token":"abc.def.ghi","expires_at":1780000000}}"#;
        assert_eq!(
            parse_sign_in_response(body).unwrap(),
            Some("abc.def.ghi".to_string())
        );
    }

    #[test]
    fn sign_in_parses_legacy_string_result() {
        let body = r#"{"success":true,"message":"ok","result":"legacy.jwt"}"#;
        assert_eq!(
            parse_sign_in_response(body).unwrap(),
            Some("legacy.jwt".to_string())
        );
    }

    #[test]
    fn sign_in_failure_flag_means_invalid_credentials() {
        let body = r#"{"success":false,"message":"wrong user email address or password"}"#;
        assert_eq!(parse_sign_in_response(body).unwrap(), None);
    }

    #[test]
    fn sign_in_success_without_token_is_error() {
        let body = r#"{"success":true,"message":"Signed in","result":{"expires_at":1}}"#;
        assert!(parse_sign_in_response(body).is_err());
    }

    #[test]
    fn sign_in_empty_token_is_error() {
        let body = r#"{"success":true,"message":"x","result":{"access_token":""}}"#;
        assert!(parse_sign_in_response(body).is_err());
    }

    #[test]
    fn sign_in_garbage_is_error() {
        assert!(parse_sign_in_response("<html>").is_err());
    }

    #[test]
    fn sign_in_url_uses_https_and_host() {
        assert_eq!(
            sign_in_url("getonthe.top"),
            "https://getonthe.top/api/sign/in"
        );
    }
}
