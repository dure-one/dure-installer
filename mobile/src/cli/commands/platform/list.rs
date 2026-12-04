//! List and show commands for platforms

use crate::calc::profile::ProfileContext;
use crate::cli::commands::platform::helpers::*;
use crate::config::AppConfig;
use anyhow::{anyhow, Result};
use std::path::PathBuf;

/// Get config file path
fn get_config_path() -> Result<PathBuf> {
    Ok(crate::get_app_config_dir()?.join("config.yml"))
}

/// Load application config for profile
fn load_config(profile: &ProfileContext) -> Result<AppConfig> {
    Ok(AppConfig::load_or_default_for_profile(profile))
}

/// Format platform list for display
pub fn format_platform_list(config: &AppConfig) -> String {
    if config.platforms.is_empty() {
        return "No platforms configured\n\nAdd a platform with: dure platform add <name> <type>"
            .to_string();
    }

    let mut output = String::new();
    output.push_str("Platform Status:\n");
    output.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    output.push_str(&format!("{:<20} {:<8} {}\n", "Name", "Type", "Steps"));
    output.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    for platform in &config.platforms {
        let steps = format_steps(platform);
        let display_name = if !platform.name.is_empty() {
            platform.name.as_str()
        } else {
            platform.gcp_selected_project_id.as_deref().unwrap_or("(no project)")
        };
        output.push_str(&format!(
            "{:<20} {:<8} {}\n",
            display_name,
            platform.platform_type.to_uppercase(),
            steps.chars().take(50).collect::<String>()
        ));
    }

    output.push_str("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    output.push_str(&format!(
        "\nSteps: Connected → Project → VM → Firewall → SSH\n"
    ));
    output.push_str(&format!("\nTotal platforms: {}\n", config.platforms.len()));
    output.push_str("\nUse 'dure platform <name>' to see details and available actions.\n");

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
    let output = format_platform_list(&config);
    println!("{}", output);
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
    let config = load_config(profile)?;

    if config.platforms.is_empty() {
        println!("No platforms configured");
        println!();
        println!("Add a platform with: dure platform add <name>");
        println!("Example: dure platform add my-gcp --type gcp");
        return Ok(());
    }

    // Show summary list
    println!("Platform Summary:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("{:<20} {:<8} {}", "Name", "Type", "Steps");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    for platform in &config.platforms {
        let steps = format_steps(platform);
        let display_name = if !platform.name.is_empty() {
            platform.name.as_str()
        } else {
            platform.gcp_selected_project_id.as_deref().unwrap_or("(no project)")
        };
        println!(
            "{:<20} {:<8} {}",
            display_name,
            platform.platform_type.to_uppercase(),
            steps.chars().take(50).collect::<String>()
        );
    }

    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("\nSteps: Connected → Project → VM → Firewall → SSH");
    println!("\nTotal platforms: {}", config.platforms.len());
    println!();

    // Show details for each platform
    for (idx, platform) in config.platforms.iter().enumerate() {
        if idx > 0 {
            println!();
        }

        let display_name = if !platform.name.is_empty() {
            platform.name.as_str()
        } else {
            platform.gcp_selected_project_id.as_deref().unwrap_or("(no project)")
        };
        let project_id = display_name;
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("Platform: {}", project_id);
        println!("Type: {}", platform.platform_type.to_uppercase());
        println!();

        println!("Connection Steps:");
        let steps = format_steps(platform);
        for step in steps.split("→") {
            println!("  {}", step.trim());
        }
        println!();

        println!("Details:");
        let details = format_drawer_content(platform);
        for line in details.lines() {
            println!("  {}", line);
        }
        println!();

        println!("Available Actions:");
        println!("  dure platform {} <action>", project_id);
        println!();
        println!("  Actions:");
        if platform.vms.is_empty() {
            println!("    add-vm    - Add a new VM");
        } else {
            println!("    add-vm    - Add a new VM (disabled: VM exists)");
        }
        println!("    firewall  - Update firewall rules");
        if !platform.vms.is_empty() {
            println!("    restart   - Restart VM");
            println!("    del-vm    - Delete VM");
        }
        if platform.gcp_selected_project_id.is_some() {
            println!("    billing   - Show billing information");
        }
        println!("    delete    - Delete platform");
    }

    Ok(())
}
