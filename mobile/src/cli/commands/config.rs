//! Config CLI commands

use crate::calc::profile::ProfileContext;
use anyhow::Result;

/// Show current profile config file contents
pub fn execute_config_show(profile: &ProfileContext) -> Result<()> {
    let path = &profile.config_file;

    if !path.exists() {
        println!("No config found for profile '{}'.", profile.name);
        println!();
        println!("Config path: {}", path.display());
        return Ok(());
    }

    let contents = std::fs::read_to_string(path)?;
    println!("{}", contents);
    Ok(())
}
