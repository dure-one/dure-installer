//! CLI module for Dure

use clap::{Parser, Subcommand};

pub mod commands;

#[derive(Parser)]
#[command(name = "dure")]
#[command(
    about = "Dure - Distributed E-commerce Platform",
    long_about = "Dure - Distributed E-commerce Platform\n\n\
                  Use 'dure --gui' to launch graphical interface\n\
                  Use 'dure profile login <name>' to load a profile\n\
                  Use 'dure help' to see all commands"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Profile management (create, delete, login, list)
    Profile {
        #[command(subcommand)]
        command: ProfileCommands,
    },
    /// Platform management (GCP)
    Platform {
        #[command(subcommand)]
        command: PlatformCommands,
    },
    /// Mycart site management (requires loaded profile)
    Mycart {
        #[command(subcommand)]
        command: MycartCommands,
    },
    /// DNS management (requires loaded profile)
    Dns {
        #[command(subcommand)]
        command: DnsCommands,
    },
    /// Key management (password manager)
    Key {
        #[command(subcommand)]
        command: KeyCommands,
    },
    /// SSH host management
    Ssh {
        #[command(subcommand)]
        command: SshCommands,
    },
    /// Audit trail management
    Audit {
        #[command(subcommand)]
        command: AuditCommands,
    },
    /// Profile config management
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
    /// Operation log management
    Operation {
        #[command(subcommand)]
        command: OperationCommands,
    },
}

// ==================== Audit ====================

#[derive(Subcommand)]
pub enum AuditCommands {
    /// Review action history (most recent 50 records)
    Status,
    /// Wipe all audit records (requires confirmation)
    Clear,
}

// ==================== Profile ====================

#[derive(Subcommand)]
pub enum ProfileCommands {
    /// List all available profiles
    List,
    /// Create a new profile
    Create {
        /// Profile name
        name: String,
        /// Profile password
        password: String,
    },
    /// Delete a profile
    Delete {
        /// Profile name to delete
        name: String,
    },
    /// Login to a profile (loads it for subsequent commands)
    Login {
        /// Profile name
        name: String,
        /// Profile password
        password: String,
    },
    /// Logout from current profile
    Logout,
}

// ==================== Platform ====================

#[derive(Subcommand)]
pub enum PlatformCommands {
    /// List all configured platforms
    List,
    /// Add a new GCP platform
    Add {
        /// Platform name
        name: String,
        /// GCP project ID (if omitted, lists available projects)
        #[arg(long = "gcp_project_id")]
        gcp_project_id: Option<String>,
    },
    /// Delete a platform from config
    Del {
        /// Platform name
        name: String,
    },
    /// Create and configure a new GCP VM
    Addvm {
        /// Platform name
        name: String,
        #[arg(long = "instance_name")]
        instance_name: String,
        /// Source image (Debian12 or Debian13)
        #[arg(long = "source_image", default_value = "Debian12")]
        source_image: String,
        /// Disk size (e.g. 20gb)
        #[arg(long = "disk_size", default_value = "20gb")]
        disk_size: String,
        /// Swap size (Auto or specific size)
        #[arg(long = "swap_size", default_value = "Auto")]
        swap_size: String,
        #[arg(long, default_value = "us-central1")]
        region: String,
        #[arg(long, default_value = "us-central1-a")]
        zone: String,
        #[arg(long = "machine_type", default_value = "e2-micro")]
        machine_type: String,
        /// External IP type (ephemeral or static)
        #[arg(long = "external_ip", default_value = "ephemeral")]
        external_ip: String,
    },
    /// Bind an existing VM instance to this platform
    Bindvm {
        /// Platform name
        name: String,
        /// VM instance name to bind
        #[arg(long = "instance_name")]
        instance_name: String,
    },
    /// List all VMs for a platform
    Listvm {
        /// Platform name
        name: String,
    },
    /// List all firewall rules for a platform
    Listfw {
        /// Platform name
        name: String,
    },
    /// Add firewall rule (not yet implemented)
    Addfw {
        /// Platform name
        name: String,
    },
    /// Delete firewall rule (not yet implemented)
    Delfw {
        /// Platform name
        name: String,
    },
    /// Edit firewall rule (not yet implemented)
    Editfw {
        /// Platform name
        name: String,
    },
    /// Restart the bound VM
    Restartvm {
        /// Platform name
        name: String,
    },
    /// Shutdown and delete the bound VM
    Delvm {
        /// Platform name
        name: String,
    },
}

// ==================== DNS ====================

#[derive(Subcommand)]
pub enum DnsCommands {
    /// List all DNS entries in profile config
    List,
    /// Add DNS domain via Cloudflare OAuth
    Add {
        /// Registered domain name
        domain: String,
        /// Platform name
        #[arg(long = "platform_name")]
        platform_name: Option<String>,
        /// CDN mode (behindcdn or barehost)
        #[arg(long = "cdn_mode")]
        cdn_mode: Option<String>,
    },
    /// Check nameserver propagation for domain
    Checkns {
        /// Domain name
        domain: String,
    },
    /// Check DNS settings for domain
    Checksettings {
        /// Domain name
        domain: String,
        /// CDN mode: behindcdn or barehost (default: barehost)
        #[arg(long = "cdn-mode")]
        cdn_mode: Option<String>,
    },
    /// Check HTTPS configuration for domain
    Httpscheck {
        /// Domain name
        domain: String,
    },
}

// ==================== Key ====================

#[derive(Subcommand)]
pub enum KeyCommands {
    /// List all keys in the current keyring
    List {
        /// Master password for the keyring (prompted if omitted)
        #[arg(long)]
        password: Option<String>,
    },
}

// ==================== Mycart ====================

#[derive(Subcommand)]
pub enum MycartCommands {
    /// Add a new mycart site
    Add {
        /// Site address (domain)
        address: String,
        /// Admin email
        #[arg(long = "admin_email")]
        admin_email: String,
        /// Admin password
        #[arg(long = "admin_password")]
        admin_password: String,
        /// Platform name (optional)
        #[arg(long = "platform_name")]
        platform_name: Option<String>,
        /// SSH host (optional)
        #[arg(long = "ssh_host")]
        ssh_host: Option<String>,
    },
    /// Delete a mycart site
    Delete {
        /// Site address to delete
        address: String,
    },
    /// List all mycart sites
    List,
    /// Get site crontab jobs
    Crontab {
        /// Site address
        address: String,
    },
    /// Check mycart service status (config + logs)
    Checkmycart {
        /// Site address
        address: String,
    },
    /// Check XMPP proxy status (config + logs)
    Checkxmppproxy {
        /// Site address
        address: String,
    },
    /// Check fail2ban ruleset (config + nft list + logs)
    Checkfail2banrs {
        /// Site address
        address: String,
    },
}

// ==================== SSH ====================

#[derive(Subcommand)]
pub enum SshCommands {
    /// List all SSH hosts in profile config
    List,
    /// Add SSH host to configuration
    Add {
        /// SSH connection string (user@hostname or user@hostname:port)
        host: String,
        /// SSH password
        #[arg(long)]
        password: Option<String>,
        /// Path to private key file
        #[arg(long = "private_key")]
        private_key: Option<String>,
        /// Sudo password
        #[arg(long = "sudo_password")]
        sudo_password: Option<String>,
        /// SSH port (default: 22)
        #[arg(long, default_value = "22")]
        port: u16,
    },
    /// Remove SSH host from configuration
    Delete {
        /// SSH connection string (user@hostname)
        host: String,
    },
    /// Check all SSH hosts (connection + install + docker + dure + tunnel)
    Check,
    /// SSH tunnel (stub)
    Tunnel {
        /// SSH connection string
        host: String,
    },
    /// Check SSH host connectivity
    Checkhost {
        /// SSH connection string
        host: String,
    },
    /// Check Docker installation on host
    Checkdocker {
        /// SSH connection string
        host: String,
    },
    /// Install host base packages (swap, nftables)
    Installhost {
        /// SSH connection string
        host: String,
    },
    /// Install Docker on host
    Installdocker {
        /// SSH connection string
        host: String,
    },
    /// Remove Docker from host
    Removedocker {
        /// SSH connection string
        host: String,
    },
    /// Check dure installation on host
    Checkdure {
        /// SSH connection string
        host: String,
    },
    /// Install dure on host
    Installdure {
        /// SSH connection string
        host: String,
    },
    /// Remove dure from host
    Removedure {
        /// SSH connection string
        host: String,
    },
}

// ==================== Config ====================

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Show current profile config
    Show,
}

// ==================== Operation ====================

#[derive(Subcommand)]
pub enum OperationCommands {
    /// List all operation logs
    List,
}

// ==================== Helpers ====================

/// Load active profile from environment or .active file
#[cfg(not(target_arch = "wasm32"))]
fn load_active_profile() -> anyhow::Result<crate::calc::profile::ProfileContext> {
    use crate::calc::profile::ProfileManager;

    if let Ok(profile_name) = std::env::var("DURE_PROFILE") {
        return crate::calc::profile::ProfileContext::new(profile_name);
    }

    if let Some(profile_name) = ProfileManager::get_active_profile()? {
        return crate::calc::profile::ProfileContext::new(profile_name);
    }

    anyhow::bail!(
        "No profile loaded. Please run 'dure profile login <name>' first.\n\
         Or set DURE_PROFILE environment variable."
    )
}

// ==================== Dispatch ====================

#[cfg(not(target_arch = "wasm32"))]
pub fn run_cli_mode() -> anyhow::Result<()> {
    use crate::calc::profile::ProfileManager;

    let cli = Cli::parse();

    match cli.command {
        Commands::Profile { command } => match command {
            ProfileCommands::List => {
                commands::profile::execute_profile_list()?;
            }
            ProfileCommands::Create { name, password } => {
                commands::profile::execute_profile_create(name, password)?;
            }
            ProfileCommands::Delete { name } => {
                commands::profile::execute_profile_delete(name)?;
            }
            ProfileCommands::Login { name, password } => {
                let profile = commands::profile::execute_profile_login(name, password)?;
                ProfileManager::set_active_profile(&profile.name)?;
                println!("✓ Profile '{}' loaded", profile.name);
                println!();
                println!("You can now run commands like:");
                println!("  dure ssh list");
                println!("  dure platform list");
                println!("  dure mycart list");
            }
            ProfileCommands::Logout => {
                commands::profile::execute_profile_logout()?;
            }
        },

        cmd => {
            let profile = load_active_profile()?;
            match cmd {
                Commands::Profile { .. } => unreachable!(),

                Commands::Audit { command } => match command {
                    AuditCommands::Status => {
                        commands::audit::execute_audit_status(&profile)?;
                    }
                    AuditCommands::Clear => {
                        commands::audit::execute_audit_clear(&profile)?;
                    }
                },

                Commands::Operation { command } => match command {
                    OperationCommands::List => {
                        commands::audit::execute_audit_status(&profile)?;
                    }
                },

                Commands::Config { command } => match command {
                    ConfigCommands::Show => {
                        commands::config::execute_config_show(&profile)?;
                    }
                },

                Commands::Dns { command } => match command {
                    DnsCommands::List => {
                        commands::dns::execute_dns_list(&profile)?;
                    }
                    DnsCommands::Add {
                        domain,
                        platform_name,
                        cdn_mode,
                    } => {
                        commands::dns::execute_dns_add(&profile, domain, platform_name, cdn_mode)?;
                    }
                    DnsCommands::Checkns { domain } => {
                        commands::dns::execute_dns_checkns(&profile, domain)?;
                    }
                    DnsCommands::Checksettings { domain, cdn_mode } => {
                        commands::dns::execute_dns_checksettings(&profile, domain, cdn_mode)?;
                    }
                    DnsCommands::Httpscheck { domain } => {
                        commands::dns::execute_dns_httpscheck(&profile, domain)?;
                    }
                },

                Commands::Mycart { command } => match command {
                    MycartCommands::Add {
                        address,
                        admin_email,
                        admin_password,
                        platform_name,
                        ssh_host,
                    } => {
                        smol::block_on(commands::mycart::add_mycart_site(
                            &profile,
                            address,
                            admin_email,
                            admin_password,
                            platform_name,
                            ssh_host,
                        ))?;
                    }
                    MycartCommands::Delete { address } => {
                        commands::mycart::delete_mycart_site(&profile, address)?;
                    }
                    MycartCommands::List => {
                        commands::mycart::list_mycart_sites(&profile)?;
                    }
                    MycartCommands::Crontab { address } => {
                        smol::block_on(commands::mycart::get_site_crontab(&profile, address))?;
                    }
                    MycartCommands::Checkmycart { address } => {
                        smol::block_on(commands::mycart::check_mycart(&profile, address))?;
                    }
                    MycartCommands::Checkxmppproxy { address } => {
                        smol::block_on(commands::mycart::check_xmpp_proxy(&profile, address))?;
                    }
                    MycartCommands::Checkfail2banrs { address } => {
                        smol::block_on(commands::mycart::check_fail2ban_rs(&profile, address))?;
                    }
                },

                Commands::Key { command } => match command {
                    KeyCommands::List { password } => {
                        commands::keyring::execute_key_list(&profile, password)?;
                    }
                },

                Commands::Platform { command } => match command {
                    PlatformCommands::List => {
                        commands::platform::execute_platform_list(&profile)?;
                    }
                    PlatformCommands::Add {
                        name,
                        gcp_project_id,
                    } => {
                        commands::platform::execute_platform_add(
                            &profile,
                            name,
                            gcp_project_id,
                        )?;
                    }
                    PlatformCommands::Del { name } => {
                        commands::platform::execute_platform_del(&profile, name)?;
                    }
                    PlatformCommands::Addvm {
                        name,
                        instance_name,
                        source_image,
                        disk_size,
                        swap_size,
                        region,
                        zone,
                        machine_type,
                        external_ip,
                    } => {
                        smol::block_on(commands::platform::execute_platform_addvm(
                            &profile,
                            name,
                            instance_name,
                            source_image,
                            disk_size,
                            swap_size,
                            region,
                            zone,
                            machine_type,
                            external_ip,
                        ))?;
                    }
                    PlatformCommands::Bindvm {
                        name,
                        instance_name,
                    } => {
                        smol::block_on(commands::platform::execute_platform_bindvm(
                            &profile,
                            name,
                            instance_name,
                        ))?;
                    }
                    PlatformCommands::Listvm { name } => {
                        smol::block_on(commands::platform::execute_platform_listvm(
                            &profile, name,
                        ))?;
                    }
                    PlatformCommands::Listfw { name } => {
                        smol::block_on(commands::platform::execute_platform_listfw(
                            &profile, name,
                        ))?;
                    }
                    PlatformCommands::Addfw { name } => {
                        commands::platform::execute_platform_stub(&profile, name, "addfw")?;
                    }
                    PlatformCommands::Delfw { name } => {
                        commands::platform::execute_platform_stub(&profile, name, "delfw")?;
                    }
                    PlatformCommands::Editfw { name } => {
                        commands::platform::execute_platform_stub(&profile, name, "editfw")?;
                    }
                    PlatformCommands::Restartvm { name } => {
                        smol::block_on(commands::platform::execute_platform_restartvm(
                            &profile, name,
                        ))?;
                    }
                    PlatformCommands::Delvm { name } => {
                        smol::block_on(commands::platform::execute_platform_delvm(
                            &profile, name,
                        ))?;
                    }
                },

                Commands::Ssh { command } => match command {
                    SshCommands::List => {
                        commands::ssh::execute_ssh_list(&profile)?;
                    }
                    SshCommands::Add {
                        host,
                        password,
                        private_key,
                        sudo_password,
                        port,
                    } => {
                        commands::ssh::execute_ssh_add(
                            &profile,
                            host,
                            password,
                            private_key,
                            sudo_password,
                            port,
                        )?;
                    }
                    SshCommands::Delete { host } => {
                        commands::ssh::execute_ssh_del(&profile, host)?;
                    }
                    SshCommands::Check => {
                        smol::block_on(commands::ssh::execute_ssh_check(&profile))?;
                    }
                    SshCommands::Tunnel { host } => {
                        commands::ssh::execute_ssh_stub(&profile, &host, "tunnel")?;
                    }
                    SshCommands::Checkhost { host } => {
                        smol::block_on(commands::ssh::execute_ssh_checkhost(&profile, host))?;
                    }
                    SshCommands::Checkdocker { host } => {
                        smol::block_on(commands::ssh::execute_ssh_checkdocker(&profile, host))?;
                    }
                    SshCommands::Installhost { host } => {
                        smol::block_on(commands::ssh::execute_ssh_installhost(&profile, host))?;
                    }
                    SshCommands::Installdocker { host } => {
                        smol::block_on(commands::ssh::execute_ssh_installdocker(&profile, host))?;
                    }
                    SshCommands::Removedocker { host } => {
                        smol::block_on(commands::ssh::execute_ssh_removedocker(&profile, host))?;
                    }
                    SshCommands::Checkdure { host } => {
                        smol::block_on(commands::ssh::execute_ssh_checkdure(&profile, host))?;
                    }
                    SshCommands::Installdure { host } => {
                        smol::block_on(commands::ssh::execute_ssh_installdure(&profile, host))?;
                    }
                    SshCommands::Removedure { host } => {
                        smol::block_on(commands::ssh::execute_ssh_removedure(&profile, host))?;
                    }
                },
            }
        }
    }

    Ok(())
}
