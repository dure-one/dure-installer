//! List and show commands for platforms

use crate::calc::profile::ProfileContext;
use crate::cli::commands::platform::helpers::*;
use crate::config::AppConfig;
use anyhow::{anyhow, Result};

fn load_config(profile: &ProfileContext) -> Result<AppConfig> {
    Ok(AppConfig::load_or_default_for_profile(profile))
}

fn platform_display_name(p: &crate::config::CloudPlatformConfig) -> &str {
    if !p.name.is_empty() {
        p.name.as_str()
    } else {
        p.gcp_selected_project_id.as_deref().unwrap_or("(no project)")
    }
}

/// Format platform list for display (DNS-list style)
pub fn format_platform_list(config: &AppConfig) -> String {
    if config.platforms.is_empty() {
        return "No platforms configured.\n\nAdd a platform with: dure-installer platform add <name> --gcp_project_id <id>"
            .to_string();
    }

    let mut output = String::new();
    output.push_str(&format!(
        "{:<24} {:<6} {:<22} {:<24} {}\n",
        "Name", "Type", "VM", "SSH Host", "DNS Domain"
    ));
    output.push_str(&format!("{:-<90}\n", ""));

    for platform in &config.platforms {
        let name = platform_display_name(platform);

        let vm = platform
            .vms
            .first()
            .map(|v| v.name.as_str())
            .unwrap_or("-");

        // platform_id in SSH/DNS configs stores gcp_selected_project_id or name — match either
        let project_id = platform.gcp_selected_project_id.as_deref().unwrap_or("");
        let matches_platform = |pid: Option<&str>| {
            pid == Some(project_id) || (!platform.name.is_empty() && pid == Some(platform.name.as_str()))
        };

        let ssh = config
            .ssh_hosts
            .iter()
            .find(|h| matches_platform(h.platform_id.as_deref()))
            .map(|h| h.host.as_str())
            .unwrap_or("-");

        let dns = config
            .dns_domains
            .iter()
            .find(|d| matches_platform(d.platform_id.as_deref()))
            .map(|d| d.domain.as_str())
            .unwrap_or("-");

        output.push_str(&format!(
            "{:<24} {:<6} {:<22} {:<24} {}\n",
            name,
            platform.platform_type.to_uppercase(),
            vm,
            ssh,
            dns,
        ));
    }

    output.push('\n');
    output.push_str(&format!("Total: {}\n", config.platforms.len()));
    output
}

/// Format platform show output
pub fn format_platform_show(config: &AppConfig, name: &str) -> Result<String> {
    let platform = config
        .platforms
        .iter()
        .find(|p| p.gcp_selected_project_id.as_ref() == Some(&name.to_string()))
        .ok_or_else(|| {
            let available: Vec<_> = config
                .platforms
                .iter()
                .filter_map(|p| p.gcp_selected_project_id.as_ref())
                .collect();
            anyhow!(
                "Platform '{}' not found\n\nAvailable platforms:\n{}",
                name,
                available
                    .iter()
                    .map(|n| format!("  • {}", n))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        })?;

    let mut output = String::new();
    let project_id = platform
        .gcp_selected_project_id
        .as_deref()
        .unwrap_or("(no project)");
    output.push_str(&format!("Platform: {}\n", project_id));
    output.push_str(&format!(
        "Type: {}\n",
        platform.platform_type.to_uppercase()
    ));
    output.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n\n");

    output.push_str("Connection Steps:\n");
    let steps = format_steps(platform);
    for step in steps.split("→") {
        output.push_str(&format!("  {}\n", step.trim()));
    }
    output.push('\n');

    output.push_str("Details:\n");
    let details = format_drawer_content(platform);
    for line in details.lines() {
        output.push_str(&format!("  {}\n", line));
    }
    output.push('\n');

    output.push_str("Available Actions:\n");
    output.push_str("  refresh   - Refresh platform data\n");
    if platform.vms.is_empty() {
        output.push_str("  addvm     - Add a new VM\n");
    } else {
        output.push_str("  addvm     - Add a new VM (disabled: VM already exists)\n");
    }
    output.push_str("  firewall  - Update firewall rules\n");
    if !platform.vms.is_empty() {
        output.push_str("  restart   - Restart VM\n");
        output.push_str("  delvm     - Delete VM\n");
    }
    if platform.gcp_selected_project_id.is_some() {
        output.push_str("  billing   - Show billing information\n");
    }
    output.push_str("  delete    - Delete platform\n");
    output.push_str(&format!("\nRun: dure platform {} <action>\n", name));

    Ok(output)
}

/// Execute platform list command
pub fn execute_platform_list(profile: &ProfileContext) -> Result<()> {
    let config = load_config(profile)?;
    print!("{}", format_platform_list(&config));
    Ok(())
}

/// Execute platform show command
pub fn execute_platform_show(profile: &ProfileContext, name: String) -> Result<()> {
    let config = load_config(profile)?;
    let output = format_platform_show(&config, &name)?;
    println!("{}", output);
    Ok(())
}

/// Execute combined platform list and show (default when no subcommand)
pub fn execute_platform_combined(profile: &ProfileContext) -> Result<()> {
    execute_platform_list(profile)
}
