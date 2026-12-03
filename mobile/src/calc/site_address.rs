//! Validation / normalization of a mycart site address (bare hostname).

use anyhow::{bail, Result};

const MAX_HOST_LEN: usize = 253;
const MAX_LABEL_LEN: usize = 63;

/// Normalize user input into a bare lowercase hostname.
///
/// Accepts an optional single `http://` / `https://` prefix and trailing `/`.
/// Rejects ports, paths, userinfo, single-label names and invalid labels.
pub fn normalize_site_address(input: &str) -> Result<String> {
    let trimmed = input.trim();
    let host = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    let host = host.strip_suffix('/').unwrap_or(host).to_ascii_lowercase();

    if host.is_empty() {
        bail!("Site address is empty");
    }
    if host.len() > MAX_HOST_LEN {
        bail!("Site address is too long");
    }

    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 {
        bail!("Site address must be a domain like example.com");
    }
    for label in labels {
        let valid = !label.is_empty()
            && label.len() <= MAX_LABEL_LEN
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !valid {
            bail!(
                "Invalid site address '{}': use a domain like example.com",
                input.trim()
            );
        }
    }
    Ok(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_domain_ok() {
        assert_eq!(
            normalize_site_address("getonthe.top").unwrap(),
            "getonthe.top"
        );
    }

    #[test]
    fn strips_scheme_slash_whitespace_and_case() {
        assert_eq!(
            normalize_site_address("  https://GetOnThe.top/ ").unwrap(),
            "getonthe.top"
        );
        assert_eq!(normalize_site_address("http://a.b.co").unwrap(), "a.b.co");
    }

    #[test]
    fn rejects_invalid() {
        for bad in [
            "",
            "   ",
            "https://",
            "nodot",
            "a..b",
            "-a.com",
            "a-.com",
            "a b.com",
            "exa_mple.com",
            "a.com/path",
            "a.com?x=1",
            "user@a.com",
            "https://https://a.com",
            "a.com:8080",
            ".a.com",
            "a.com.",
        ] {
            assert!(
                normalize_site_address(bad).is_err(),
                "should reject {:?}",
                bad
            );
        }
    }

    #[test]
    fn rejects_too_long() {
        let label = "a".repeat(64);
        assert!(normalize_site_address(&format!("{}.com", label)).is_err());
        let long = format!("{}.com", vec!["abcdefghi"; 30].join("."));
        assert!(normalize_site_address(&long).is_err());
    }
}
