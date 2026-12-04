//! Key management CLI commands

use crate::calc::keyring::list_keys;
use crate::calc::profile::ProfileContext;
use anyhow::Result;

/// List all keys in the current keyring
pub fn execute_key_list(profile: &ProfileContext, password: Option<String>) -> Result<()> {
    let kdbx_path = &profile.kdbx_path;
    let kpkey_path = &profile.kpkey_path;

    if !kdbx_path.exists() {
        println!("No keyring found for profile '{}'.", profile.name);
        println!();
        println!("Use the GUI to initialize the keyring: dure --gui → Key tab");
        return Ok(());
    }

    let keys = list_keys(kdbx_path, Some(kpkey_path), password.as_deref())?;

    if keys.is_empty() {
        println!("No keys found in keyring.");
        return Ok(());
    }

    println!("Keys ({} total):", keys.len());
    println!();
    println!("{:<30} {:<30} {}", "Domain", "Username", "Created");
    println!("{:-<70}", "");

    for key in &keys {
        let created = format_ts(key.created_at);
        println!(
            "{:<30} {:<30} {}",
            truncate(&key.domain, 28),
            truncate(&key.username, 28),
            created
        );
    }

    Ok(())
}

fn format_ts(ts: u64) -> String {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let dt = UNIX_EPOCH + Duration::from_secs(ts);
    let now = SystemTime::now();
    if let Ok(d) = now.duration_since(dt) {
        let days = d.as_secs() / 86400;
        return if days == 0 {
            "Today".to_string()
        } else if days == 1 {
            "Yesterday".to_string()
        } else if days < 7 {
            format!("{days}d ago")
        } else if days < 30 {
            format!("{}w ago", days / 7)
        } else if days < 365 {
            format!("{}mo ago", days / 30)
        } else {
            format!("{}y ago", days / 365)
        };
    }
    "Unknown".to_string()
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max - 1])
    }
}
