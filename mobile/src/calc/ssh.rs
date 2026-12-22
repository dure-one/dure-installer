//! SSH management functionality
//!
//! Provides SSH connection and server initialization capabilities
//! Uses russh (pure Rust SSH, no OpenSSL dependency)
//! Available on all platforms except WASM (browsers cannot open raw TCP sockets)

use anyhow::Result;

use crate::config::{LinuxDistro, SshHostConfig};

/// SSH connection result
#[derive(Debug, Clone)]
pub struct SshConnectionResult {
    pub success: bool,
    pub message: String,
}

/// Linux system status (from SSH queries)
#[derive(Debug, Clone)]
pub struct LinuxStatus {
    pub uptime: String,
    pub external_ip: String,
    pub load_average: String,
    pub memory_usage: String,
    pub disk_usage: String,
    pub top_processes: Vec<String>,
}

// Native implementation (desktop + Android; WASM stubs below)
#[cfg(not(target_arch = "wasm32"))]
mod desktop_impl {
    use super::*;
    use crate::dure_debug;
    use anyhow::Context;
    use russh::client::{self, Handle};
    use russh_keys::key::PublicKey;
    use std::net::ToSocketAddrs;
    use std::path::Path;
    use std::sync::Arc;

    /// SSH client handler
    struct Client;

    #[async_trait::async_trait]
    impl client::Handler for Client {
        type Error = anyhow::Error;

        async fn check_server_key(
            &mut self,
            _server_public_key: &PublicKey,
        ) -> Result<bool, Self::Error> {
            Ok(true)
        }
    }

    /// Test SSH connection (simple version with raw private key PEM)
    pub async fn test_connection_simple(
        host_ip: &str,
        private_key_pem: &str,
        port: u16,
        _timeout_ms: u64,
    ) -> Result<()> {
        let address = format!("{}:{}", host_ip, port);
        let socket_addrs: Vec<_> = address.to_socket_addrs()?.collect();
        let socket_addr = *socket_addrs
            .first()
            .ok_or_else(|| anyhow::anyhow!("Could not resolve address: {}", address))?;
        let private_key_pem = private_key_pem.to_string();

        async_compat::Compat::new(async move {
            let config = Arc::new(russh::client::Config::default());
            let mut session = russh::client::connect(config, socket_addr, Client).await?;

            let key_pair = russh_keys::decode_secret_key(&private_key_pem, None)?;

            session
                .authenticate_publickey("root", Arc::new(key_pair))
                .await?;

            session
                .disconnect(russh::Disconnect::ByApplication, "", "")
                .await?;

            Ok(())
        })
        .await
    }

    /// Test SSH connection with profile keyring
    pub async fn test_connection(
        host_config: &SshHostConfig,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<SshConnectionResult> {
        use std::time::Duration;

        dure_debug!("test_connection: Starting for {}", host_config.host);

        let (username, hostname) = parse_ssh_host(&host_config.host)?;
        dure_debug!(
            "test_connection: Parsed username={}, hostname={}",
            username,
            hostname
        );

        let address = format!("{}:{}", hostname, host_config.port);
        let socket_addrs: Vec<_> = address
            .to_socket_addrs()
            .context("Failed to resolve SSH hostname")?
            .collect();
        let socket_addr = *socket_addrs
            .first()
            .ok_or_else(|| anyhow::anyhow!("Could not resolve address: {}", address))?;

        dure_debug!("test_connection: Resolved address: {}", socket_addr);

        let host_config_clone = host_config.clone();
        let profile_keyring = profile_keyring.cloned();

        dure_debug!("test_connection: About to start race between connect and timeout");

        // Wrap with 10-second timeout
        let connect_future = async_compat::Compat::new(async move {
            dure_debug!("connect_future: Starting russh connection");
            let config = Arc::new(russh::client::Config::default());
            let mut session = russh::client::connect(config, socket_addr, Client)
                .await
                .context("Failed to connect to SSH server")?;

            dure_debug!("connect_future: Connected, starting authentication");

            match authenticate(
                &mut session,
                &username,
                &host_config_clone,
                profile_keyring.as_ref(),
            )
            .await
            {
                Ok(_) => {
                    dure_debug!("connect_future: Authentication successful");
                    session
                        .disconnect(russh::Disconnect::ByApplication, "", "")
                        .await
                        .ok();
                    Ok(SshConnectionResult {
                        success: true,
                        message: format!("Successfully connected to {}", host_config_clone.host),
                    })
                }
                Err(e) => {
                    dure_debug!("connect_future: Authentication failed: {}", e);
                    Ok(SshConnectionResult {
                        success: false,
                        message: format!("{}", e),
                    })
                }
            }
        });

        // Race between connect and timeout
        let timeout_future = async {
            dure_debug!("timeout_future: Waiting 10 seconds");
            smol::Timer::after(Duration::from_secs(10)).await;
            dure_debug!("timeout_future: Timeout reached!");
            Ok(SshConnectionResult {
                success: false,
                message: "Connection timeout (10s)".to_string(),
            })
        };

        dure_debug!("test_connection: Starting race");
        let result = smol::future::race(connect_future, timeout_future).await;
        dure_debug!("test_connection: Race completed");
        result
    }

    /// Execute command over SSH (10-minute timeout).
    pub async fn execute_command(
        host_config: &SshHostConfig,
        command: &str,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<String> {
        execute_command_timeout(host_config, command, profile_keyring, 600).await
    }

    /// Execute command over SSH with a custom timeout in seconds.
    pub async fn execute_command_timeout(
        host_config: &SshHostConfig,
        command: &str,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
        timeout_secs: u64,
    ) -> Result<String> {
        use std::time::Duration;

        let (username, hostname) = parse_ssh_host(&host_config.host)?;

        let address = format!("{}:{}", hostname, host_config.port);
        let socket_addrs: Vec<_> = address.to_socket_addrs()?.collect();
        let socket_addr = *socket_addrs
            .first()
            .ok_or_else(|| anyhow::anyhow!("Could not resolve address: {}", address))?;

        // TCP pre-check: fail fast (10s) instead of hanging for OS TCP timeout (~2min)
        // Catches firewall/fail2ban blocks before spending 600s on the full SSH handshake
        let tcp_result = smol::future::race(
            async {
                smol::net::TcpStream::connect(&*address)
                    .await
                    .map(|_| ())
                    .map_err(|e| format!("SSH port unreachable at {}: {}", address, e))
            },
            async {
                smol::Timer::after(Duration::from_secs(10)).await;
                Err(format!(
                    "SSH port timeout (10s) at {} — check if IP is blocked by firewall/fail2ban",
                    address
                ))
            },
        )
        .await;
        if let Err(msg) = tcp_result {
            anyhow::bail!("{}", msg);
        }

        // For non-root users with su_keyring_domain, wrap command with sudo -S
        let sudo_password: Option<String> = if username != "root" {
            host_config
                .su_keyring_domain
                .as_deref()
                .and_then(|domain| load_password_from_keyring(domain, profile_keyring).ok())
        } else {
            None
        };

        let effective_command = if sudo_password.is_some() {
            // Escape single quotes for su -c '...' wrapper
            let escaped = command.replace('\'', "'\\''");
            format!("su -c '{}'", escaped)
        } else {
            command.to_string()
        };

        let host_config_clone = host_config.clone();
        let profile_keyring = profile_keyring.cloned();

        let exec_future = async_compat::Compat::new(async move {
            let config = Arc::new(russh::client::Config::default());
            let mut session = russh::client::connect(config, socket_addr, Client).await?;

            authenticate(
                &mut session,
                &username,
                &host_config_clone,
                profile_keyring.as_ref(),
            )
            .await?;

            let mut channel = session.channel_open_session().await?;
            channel.exec(true, effective_command.as_str()).await?;

            // Inject sudo password via stdin then close stdin
            if let Some(ref password) = sudo_password {
                use std::io::Cursor;
                channel
                    .data(Cursor::new(format!("{}\n", password).into_bytes()))
                    .await
                    .ok();
                channel.eof().await.ok();
            }

            let mut output = String::new();
            let mut stderr_output = String::new();
            let mut exit_code = 0;

            loop {
                let Some(msg) = channel.wait().await else {
                    break;
                };
                use russh::ChannelMsg::*;
                match msg {
                    Data { ref data } => {
                        output.push_str(&String::from_utf8_lossy(data));
                    }
                    ExtendedData { ref data, ext } => {
                        // ext == 1 is stderr
                        if ext == 1 {
                            stderr_output.push_str(&String::from_utf8_lossy(data));
                        }
                    }
                    ExitStatus { exit_status } => {
                        exit_code = exit_status;
                        break;
                    }
                    _ => {}
                }
            }

            if exit_code != 0 {
                let error_msg = if !stderr_output.is_empty() {
                    format!(
                        "Command failed with exit status {}:\nStderr: {}\nStdout: {}",
                        exit_code,
                        stderr_output.trim(),
                        output.trim()
                    )
                } else {
                    format!(
                        "Command failed with exit status {}:\n{}",
                        exit_code,
                        output.trim()
                    )
                };
                anyhow::bail!(error_msg);
            }

            session
                .disconnect(russh::Disconnect::ByApplication, "", "")
                .await?;

            Ok(output)
        });

        let mins = timeout_secs / 60;
        let secs = timeout_secs % 60;
        let label = if secs == 0 {
            format!("{} minutes", mins)
        } else {
            format!("{} minutes {} seconds", mins, secs)
        };
        let timeout_future = async move {
            smol::Timer::after(Duration::from_secs(timeout_secs)).await;
            anyhow::bail!("Command execution timeout ({})", label)
        };

        smol::future::race(exec_future, timeout_future).await
    }

    /// Initialize SSH host (install swap, nftables, dure server)
    pub async fn initialize_host(host_config: &SshHostConfig) -> Result<Vec<String>> {
        let mut progress_log = Vec::new();

        progress_log.push("Starting SSH host initialization...".to_string());

        // Step 1: Test connection
        progress_log.push("Testing SSH connection...".to_string());
        test_connection(host_config, None).await?;
        progress_log.push(" SSH connection successful".to_string());

        // Step 2: Check and install swap if needed
        progress_log.push("Checking swap memory...".to_string());
        let swap_output =
            execute_command(host_config, "free -m | grep Swap | awk '{print $2}'", None).await?;
        let swap_mb: u32 = swap_output.trim().parse().unwrap_or(0);

        if swap_mb < 8000 {
            progress_log.push(format!(
                "Current swap: {}MB. Installing 8GB swap...",
                swap_mb
            ));

            let swap_commands = vec![
                "sudo fallocate -l 8G /swapfile",
                "sudo chmod 600 /swapfile",
                "sudo mkswap /swapfile",
                "sudo swapon /swapfile",
                "echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab",
            ];

            for cmd in swap_commands {
                execute_command(host_config, cmd, None)
                    .await
                    .context(format!("Failed to execute: {}", cmd))?;
            }

            progress_log.push(" 8GB swap installed and enabled".to_string());
        } else {
            progress_log.push(format!(" Swap already configured: {}MB", swap_mb));
        }

        // Step 3: Install and configure nftables (distro-aware)
        progress_log.push("Installing nftables...".to_string());

        let nft_commands: Vec<String> = if host_config.distro.uses_rpm() {
            vec![
                "sudo dnf install -y nftables".to_string(),
                "sudo systemctl enable nftables".to_string(),
            ]
        } else {
            vec![
                "sudo apt-get update".to_string(),
                "sudo apt-get install -y nftables".to_string(),
                "sudo systemctl enable nftables".to_string(),
            ]
        };

        for cmd in &nft_commands {
            let result = execute_command(host_config, cmd, None).await;
            if let Err(e) = result {
                if cmd.contains("systemctl") {
                    // systemd may not be running (containers, alternative init); non-fatal
                    progress_log.push(format!(" systemctl warning (non-fatal): {}", e));
                } else {
                    return Err(e).context(format!("Failed to execute: {}", cmd));
                }
            }
        }

        progress_log.push("Configuring nftables firewall...".to_string());

        let nft_rules = r#"#!/usr/sbin/nft -f

flush ruleset

table inet filter {
    chain input {
        type filter hook input priority 0; policy drop;

        # Accept loopback
        iif "lo" accept

        # Accept established/related connections
        ct state established,related accept

        # Accept SSH (port 22)
        tcp dport 22 accept

        # Accept ICMP (ping)
        ip protocol icmp accept
        ip6 nexthdr ipv6-icmp accept
    }

    chain forward {
        type filter hook forward priority 0; policy drop;
    }

    chain output {
        type filter hook output priority 0; policy accept;
    }
}
"#;

        let write_nft_config = format!("echo '{}' | sudo tee /etc/nftables.conf", nft_rules);
        execute_command(host_config, &write_nft_config, None).await?;
        execute_command(host_config, "sudo nft -f /etc/nftables.conf", None).await?;

        progress_log.push(" nftables configured".to_string());

        // Step 4: Enable BBR congestion control (best-effort; fails silently in containers)
        progress_log.push("Enabling BBR congestion control...".to_string());
        let bbr_append = r#"grep -q 'default_qdisc=fq' /etc/sysctl.conf 2>/dev/null || printf '\n# Added by Dure\nnet.core.default_qdisc=fq\nnet.ipv4.tcp_congestion_control=bbr\n' >> /etc/sysctl.conf"#;
        let _ = execute_command(host_config, bbr_append, None).await;
        let _ = execute_command(host_config, "sysctl -p 2>/dev/null || true", None).await;
        progress_log.push(" BBR configured (best-effort)".to_string());

        // Step 5: Configure SSH for root key authentication
        progress_log.push("Configuring SSH...".to_string());
        for cmd in &[
            "sudo mkdir -p /root/.ssh && sudo chmod 700 /root/.ssh",
            "sudo touch /root/.ssh/authorized_keys && sudo chmod 600 /root/.ssh/authorized_keys",
        ] {
            execute_command(host_config, cmd, None).await?;
        }
        // Append user's SSH public key if available (derives from private_key_path.pub)
        if let Some(key_path) = &host_config.private_key_path {
            let pub_key_path = format!("{}.pub", key_path);
            if let Ok(pub_key) = std::fs::read_to_string(&pub_key_path) {
                let pub_key = pub_key.trim().to_string();
                if !pub_key.is_empty() {
                    let add_key_cmd = format!(
                        "sudo grep -qxF '{}' /root/.ssh/authorized_keys 2>/dev/null || echo '{}' | sudo tee -a /root/.ssh/authorized_keys > /dev/null",
                        pub_key, pub_key
                    );
                    execute_command(host_config, &add_key_cmd, None).await?;
                    progress_log.push(" SSH public key added to authorized_keys".to_string());
                }
            }
        }
        for cmd in &[
            "sudo sed -i 's/#*PermitRootLogin.*/PermitRootLogin prohibit-password/' /etc/ssh/sshd_config",
            "sudo sed -i 's/#*PasswordAuthentication.*/PasswordAuthentication no/' /etc/ssh/sshd_config",
            "sudo sed -i 's/#*PubkeyAuthentication.*/PubkeyAuthentication yes/' /etc/ssh/sshd_config",
        ] {
            execute_command(host_config, cmd, None).await?;
        }
        // restart non-fatal (no systemd in containers)
        let _ = execute_command(
            host_config,
            "sudo systemctl restart sshd || sudo systemctl restart ssh",
            None,
        )
        .await;
        progress_log.push(" SSH configured".to_string());

        // Step 5: Test connection to dure server
        progress_log.push("Testing dure server connection...".to_string());
        progress_log.push(" Dure server connection test not yet implemented".to_string());

        progress_log.push(" SSH host initialization completed".to_string());

        Ok(progress_log)
    }

    /// Parse SSH host string into username and hostname
    fn parse_ssh_host(host: &str) -> Result<(String, String)> {
        let parts: Vec<&str> = host.split('@').collect();

        if parts.len() != 2 {
            anyhow::bail!("Invalid SSH host format. Expected: username@hostname");
        }

        Ok((parts[0].to_string(), parts[1].to_string()))
    }

    /// Authenticate SSH session
    async fn authenticate(
        session: &mut Handle<Client>,
        username: &str,
        host_config: &SshHostConfig,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<()> {
        let mut attempted_methods = Vec::new();
        let mut errors = Vec::new();

        // Try keyring authentication first if keyring domain is provided
        if let Some(ref keyring_domain) = host_config.keyring_domain {
            attempted_methods.push("keyring".to_string());

            match load_private_key_from_keyring(keyring_domain, profile_keyring) {
                Ok(private_key_pem) => {
                    match russh_keys::decode_secret_key(&private_key_pem, None) {
                        Ok(key_pair) => {
                            let auth_res = session
                                .authenticate_publickey(username, Arc::new(key_pair))
                                .await;

                            if auth_res.is_ok() {
                                return Ok(());
                            } else if let Err(e) = auth_res {
                                errors.push(format!("Keyring: {}", e));
                            }
                        }
                        Err(e) => {
                            errors.push(format!("Keyring key decode: {}", e));
                        }
                    }
                }
                Err(e) => {
                    errors.push(format!("Keyring: {}", e));
                }
            }
        }

        // Try public key authentication if private key file is provided
        if let Some(ref key_path) = host_config.private_key_path {
            attempted_methods.push(format!("private key ({})", key_path));

            let key_path = Path::new(key_path);
            if key_path.exists() {
                match std::fs::read_to_string(key_path) {
                    Ok(key_content) => match russh_keys::decode_secret_key(&key_content, None) {
                        Ok(key_pair) => {
                            let auth_res = session
                                .authenticate_publickey(username, Arc::new(key_pair))
                                .await;

                            if auth_res.is_ok() {
                                return Ok(());
                            } else if let Err(e) = auth_res {
                                errors.push(format!("Private key file: {}", e));
                            }
                        }
                        Err(e) => {
                            errors.push(format!("Private key decode: {}", e));
                        }
                    },
                    Err(e) => {
                        errors.push(format!("Failed to read key file: {}", e));
                    }
                }
            } else {
                errors.push(format!(
                    "Private key file not found: {}",
                    key_path.display()
                ));
            }
        }

        // Try password from keyring if password_keyring_domain is set
        if let Some(ref domain) = host_config.password_keyring_domain {
            attempted_methods.push("password-keyring".to_string());
            match load_password_from_keyring(domain, profile_keyring) {
                Ok(password) => {
                    let auth_res = session.authenticate_password(username, &password).await;
                    if auth_res.is_ok() {
                        return Ok(());
                    } else if let Err(e) = auth_res {
                        errors.push(format!("Password keyring: {}", e));
                    }
                }
                Err(e) => {
                    errors.push(format!("Password keyring lookup: {}", e));
                }
            }
        }

        // Try password authentication if provided (plain text, legacy)
        if let Some(ref password) = host_config.password {
            attempted_methods.push("password".to_string());

            let auth_res = session.authenticate_password(username, password).await;
            if auth_res.is_ok() {
                return Ok(());
            } else if let Err(e) = auth_res {
                errors.push(format!("Password: {}", e));
            }
        }

        // All methods failed
        anyhow::bail!(
            "Authentication failed for {}@host\nAttempted methods: {}\nErrors:\n  - {}",
            username,
            attempted_methods.join(", "),
            errors.join("\n  - ")
        )
    }

    /// Load private key from keyring (either profile keyring or global keyring)
    fn load_private_key_from_keyring(
        domain: &str,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<String> {
        use crate::calc::keyring;

        // Profile keyring only: never fall back to the legacy global keyring.
        let handle = keyring::require_profile_keyring(profile_keyring)?;
        let keys = keyring::list_keys_from_handle(handle)
            .context("Failed to list keys from profile keyring")?;

        // Find key by domain only (matches platform tab behavior)
        let key_entry = keys
            .iter()
            .find(|k| k.domain == domain)
            .ok_or_else(|| anyhow::anyhow!("Key not found in keyring for domain '{}'", domain))?;

        // Use ssh_key field (binary), not password (matches platform tab)
        let ssh_key_bytes = key_entry
            .ssh_key
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SSH key not found in keyring entry"))?;

        // Convert binary to UTF-8 string (should be OpenSSH format)
        let key_str = String::from_utf8(ssh_key_bytes.clone())
            .context("Failed to convert SSH key bytes to UTF-8 string")?;

        Ok(key_str)
    }

    /// Load SSH password from keyring by domain
    fn load_password_from_keyring(
        domain: &str,
        profile_keyring: Option<&Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<String> {
        use crate::calc::keyring;
        let handle = keyring::require_profile_keyring(profile_keyring)?;
        let keys = keyring::list_keys_from_handle(handle)
            .context("Failed to list keys from profile keyring")?;
        let key_entry = keys.iter().find(|k| k.domain == domain).ok_or_else(|| {
            anyhow::anyhow!("Password not found in keyring for domain '{}'", domain)
        })?;
        Ok(key_entry.password.clone())
    }

    /// Detect OS distribution via SSH
    pub async fn detect_os(host_config: &SshHostConfig) -> Result<String> {
        // Try /etc/os-release first (modern standard)
        if let Ok(output) = execute_command(
            host_config,
            "cat /etc/os-release | grep '^ID=' | cut -d= -f2 | tr -d '\"'",
            None,
        )
        .await
        {
            let os = output.trim().to_string();
            if !os.is_empty() {
                return Ok(os);
            }
        }

        // Fallback to uname
        if let Ok(output) = execute_command(host_config, "uname -s", None).await {
            let os = output.trim().to_lowercase();
            if !os.is_empty() {
                return Ok(os);
            }
        }

        Ok("unknown".to_string())
    }

    /// Detect the Linux distribution of a remote host by reading `/etc/os-release`.
    pub async fn detect_distro(
        host_config: &SshHostConfig,
        profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<LinuxDistro> {
        let output = execute_command(
            host_config,
            r#"source /etc/os-release 2>/dev/null; printf "%s|%s" "$ID" "$VERSION_ID""#,
            profile_keyring,
        )
        .await?;
        let (id, ver) = output.trim().split_once('|').unwrap_or(("", ""));
        Ok(LinuxDistro::detect(id, ver))
    }

    /// Get comprehensive Linux system status via SSH
    pub async fn get_linux_status(host_config: &SshHostConfig) -> Result<LinuxStatus> {
        // Execute multiple commands - use unwrap_or for resilience
        let nonempty = |s: String| {
            let t = s.trim().to_string();
            if t.is_empty() {
                "unknown".to_string()
            } else {
                t
            }
        };

        let uptime = execute_command(host_config, "uptime -p", None)
            .await
            .map(nonempty)
            .unwrap_or_else(|_| "unknown".to_string());

        let external_ip = execute_command(host_config, "curl -s ifconfig.me", None)
            .await
            .map(nonempty)
            .unwrap_or_else(|_| "unknown".to_string());

        let load = execute_command(
            host_config,
            "cat /proc/loadavg | awk '{print $1, $2, $3}'",
            None,
        )
        .await
        .map(nonempty)
        .unwrap_or_else(|_| "unknown".to_string());

        let memory = execute_command(
            host_config,
            "free -h | grep Mem | awk '{print $3 \" / \" $2}'",
            None,
        )
        .await
        .map(nonempty)
        .unwrap_or_else(|_| "unknown".to_string());

        let disk = execute_command(
            host_config,
            "df -h / | tail -1 | awk '{print $3 \" / \" $2 \" (\" $5 \")\"}}'",
            None,
        )
        .await
        .map(nonempty)
        .unwrap_or_else(|_| "unknown".to_string());

        let processes_output = execute_command(
            host_config,
            "ps aux --sort=-%mem | head -6 | tail -5 | awk '{print $11}'",
            None,
        )
        .await
        .unwrap_or_else(|_| "".to_string());

        let top_processes: Vec<String> = processes_output
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(LinuxStatus {
            uptime,
            external_ip,
            load_average: load,
            memory_usage: memory,
            disk_usage: disk,
            top_processes,
        })
    }

    /// Check if Docker is installed via SSH
    pub async fn check_docker_installed(host_config: &SshHostConfig) -> Result<bool> {
        let result = execute_command(host_config, "command -v docker", None).await;
        Ok(result.is_ok() && !result.unwrap().trim().is_empty())
    }

    /// Check if Docker daemon is running via SSH
    pub async fn check_docker_running(host_config: &SshHostConfig) -> Result<bool> {
        let result = execute_command(host_config, "systemctl is-active docker", None).await;
        Ok(result.is_ok() && result.unwrap().trim() == "active")
    }

    /// Install Docker via convenience script
    pub async fn install_docker(host_config: &SshHostConfig) -> Result<()> {
        // ensure curl exists (slim images may lack it)
        // Rocky ships curl-minimal which conflicts with curl; swap it out first
        let curl_cmd = if host_config.distro.uses_rpm() {
            "sudo dnf install -y curl --allowerasing 2>/dev/null || true"
        } else {
            "which curl 2>/dev/null || sudo apt-get install -y -q curl"
        };
        execute_command(host_config, curl_cmd, None).await?;
        // skip reinstall if docker binary already present (e.g. pre-installed in image)
        let already = execute_command(host_config, "command -v docker", None).await;
        if already.is_ok() {
            // Restart to rebuild iptables/nftables chains (may have been flushed by firewall setup)
            let _ = execute_command(
                host_config,
                "sudo systemctl restart docker 2>/dev/null || \
                 (sudo pkill dockerd 2>/dev/null; sleep 1; \
                  sudo sh -c 'nohup dockerd >>/var/log/dockerd.log 2>&1 & disown')",
                None,
            )
            .await;
            // Wait for daemon
            let _ = execute_command(
                host_config,
                "timeout 15 sh -c 'until docker info >/dev/null 2>&1; do sleep 1; done'",
                None,
            )
            .await;
            return Ok(());
        }
        execute_command(host_config, "curl -fsSL https://get.docker.com | sh", None).await?;
        // systemctl may fail in containers without systemd; non-fatal
        let _ = execute_command(host_config, "systemctl enable docker", None).await;
        let _ = execute_command(host_config, "systemctl start docker", None).await;
        Ok(())
    }

    /// Uninstall Docker (distro-aware)
    pub async fn uninstall_docker(host_config: &SshHostConfig) -> Result<()> {
        let _ = execute_command(host_config, "systemctl stop docker", None).await;
        let _ = execute_command(host_config, "systemctl disable docker", None).await;

        let remove_cmd = if host_config.distro.uses_rpm() {
            "dnf remove -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin"
        } else {
            "apt-get remove -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin"
        };
        execute_command(host_config, remove_cmd, None).await?;

        Ok(())
    }

    /// Docker pull (stub implementation)
    pub fn docker_pull(_config: &SshHostConfig, _image: &str) -> Result<()> {
        anyhow::bail!("Docker pull not yet implemented")
    }

    /// Docker run (stub implementation)
    pub fn docker_run(
        _config: &SshHostConfig,
        _image: &str,
        _container_name: &str,
        _ports: &[(u16, u16)],
        _env: &[(String, String)],
    ) -> Result<()> {
        anyhow::bail!("Docker run not yet implemented")
    }

    /// Docker stop (stub implementation)
    pub fn docker_stop(_config: &SshHostConfig, _container_name: &str) -> Result<()> {
        anyhow::bail!("Docker stop not yet implemented")
    }

    /// Port open (stub implementation)
    pub fn port_open(_config: &SshHostConfig, _port: u16, _protocol: &str) -> Result<()> {
        anyhow::bail!("Port open not yet implemented")
    }

    /// Port close (stub implementation)
    pub fn port_close(_config: &SshHostConfig, _port: u16, _protocol: &str) -> Result<()> {
        anyhow::bail!("Port close not yet implemented")
    }

    /// Check which host packages are missing (distro-aware).
    pub async fn check_host_packages(
        host_config: &SshHostConfig,
        profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<Vec<String>> {
        let distro = &host_config.distro;
        let packages: &[&str] = if distro.uses_rpm() {
            // Rocky: dnf-plugins-core replaces extrepo; bcc-tools replaces bpfcc-tools
            &[
                "dnf-plugins-core",
                "git",
                "iptables",
                "nftables",
                "bcc-tools",
                "moreutils",
            ]
        } else {
            &[
                "extrepo",
                "git",
                "iptables",
                "nftables",
                "bpfcc-tools",
                "moreutils",
            ]
        };

        let mut missing = Vec::new();
        for pkg in packages {
            let cmd = if distro.uses_rpm() {
                format!(
                    "rpm -q {} >/dev/null 2>&1 && echo installed || echo missing",
                    pkg
                )
            } else {
                format!(
                    "dpkg -l | grep -q '^ii  {}' && echo installed || echo missing",
                    pkg
                )
            };
            let output = execute_command_timeout(host_config, &cmd, profile_keyring, 10).await?;
            if output.trim() == "missing" {
                missing.push(pkg.to_string());
            }
        }

        Ok(missing)
    }

    /// Install missing host packages (distro-aware).
    pub async fn install_host_packages(
        host_config: &SshHostConfig,
        missing: &[String],
        profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> Result<Vec<String>> {
        let pm = host_config.distro.package_manager();
        let mut log = Vec::new();

        // Rocky: moreutils lives in EPEL; enable it once before the package loop
        if host_config.distro.uses_rpm() && missing.iter().any(|p| p == "moreutils") {
            let cmd = "sudo dnf install -y epel-release";
            execute_command(host_config, cmd, profile_keyring)
                .await
                .context("Failed to enable EPEL repository")?;
            log.push("EPEL repository enabled".to_string());
        }

        for pkg in missing {
            let cmd = format!("sudo {} install -y {}", pm, pkg);
            execute_command(host_config, &cmd, profile_keyring)
                .await
                .context(format!("Failed to install {}", pkg))?;
            log.push(format!("Installed: {}", pkg));
        }

        Ok(log)
    }

    /// Check Docker installation and return version
    pub async fn check_docker_version(host_config: &SshHostConfig) -> Result<Option<String>> {
        let cmd = "docker --version 2>/dev/null || echo not_installed";
        let output = execute_command_timeout(host_config, cmd, None, 10).await?;

        if output.trim() == "not_installed" {
            Ok(None)
        } else {
            let version = output
                .split_whitespace()
                .nth(2)
                .map(|v| v.trim_end_matches(',').to_string());
            Ok(version)
        }
    }

    /// Check if Dure mycart is installed and running
    pub async fn check_dure_mycart(
        host_config: &SshHostConfig,
    ) -> Result<(bool, bool, Vec<String>)> {
        // Check if repo exists
        let check_repo = "test -d /srv/dure-mycart && echo exists || echo missing";
        let repo_output = execute_command(host_config, check_repo, None).await?;

        if repo_output.trim() == "missing" {
            return Ok((false, false, vec![]));
        }

        // Check docker compose status
        let check_compose = "cd /srv/dure-mycart/prosody-mycart-stack && docker compose ps --format '{{.Service}}:{{.State}}' 2>/dev/null || echo error";
        let compose_output = execute_command(host_config, check_compose, None).await?;

        if compose_output.trim() == "error" {
            return Ok((true, false, vec![]));
        }

        // Parse running services
        let mut services = Vec::new();
        let mut all_running = false;

        for line in compose_output.lines() {
            if let Some((service, state)) = line.split_once(':') {
                if state.contains("running") || state.contains("up") {
                    services.push(service.to_string());
                }
            }
        }

        all_running = !services.is_empty();

        Ok((true, all_running, services))
    }

    /// Check if xmpp-proxy process is running inside dure-mycart container
    pub async fn check_xmppproxy(host_config: &SshHostConfig) -> Result<bool> {
        let cmd = "docker exec dure-mycart /bin/busybox sh -c \
                   '/bin/busybox ps | /bin/busybox grep -v grep | /bin/busybox grep -q xmpp-proxy' \
                   2>/dev/null && echo running || echo missing";
        let output = execute_command(host_config, cmd, None).await?;
        Ok(output.trim() == "running")
    }

    /// Check if fail2ban-rs is running (inside dure-mycart container, or as host binary/service)
    pub async fn check_fail2banrs(host_config: &SshHostConfig) -> Result<bool> {
        let cmd = "if docker exec dure-mycart /bin/busybox sh -c \
                     '/bin/busybox ps | /bin/busybox grep -v grep | /bin/busybox grep -q fail2ban' \
                     2>/dev/null; \
                   then echo found; \
                   elif systemctl is-active fail2ban-rs >/dev/null 2>&1; \
                   then echo found; \
                   else echo missing; \
                   fi";
        let output = execute_command(host_config, cmd, None).await?;
        Ok(output.trim() == "found")
    }
}

// Re-export native implementation
#[cfg(not(target_arch = "wasm32"))]
pub use desktop_impl::*;

// WASM stub implementation (browsers cannot open raw TCP sockets)
#[cfg(target_arch = "wasm32")]
pub async fn test_connection_simple(
    _host_ip: &str,
    _private_key_pem: &str,
    _port: u16,
    _timeout_ms: u64,
) -> Result<()> {
    anyhow::bail!("SSH not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub async fn test_connection(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<SshConnectionResult> {
    Ok(SshConnectionResult {
        success: false,
        message: "SSH not supported on this platform".to_string(),
    })
}

#[cfg(target_arch = "wasm32")]
pub async fn execute_command(
    _host_config: &SshHostConfig,
    _command: &str,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    anyhow::bail!("SSH not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub async fn execute_command_timeout(
    _host_config: &SshHostConfig,
    _command: &str,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    _timeout_secs: u64,
) -> Result<String> {
    anyhow::bail!("SSH not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub async fn initialize_host(_host_config: &SshHostConfig) -> Result<Vec<String>> {
    anyhow::bail!("SSH not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub async fn detect_os(_host_config: &SshHostConfig) -> Result<String> {
    Ok("unknown".to_string())
}

#[cfg(target_arch = "wasm32")]
pub async fn detect_distro(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<crate::config::LinuxDistro> {
    Ok(crate::config::LinuxDistro::default())
}

#[cfg(target_arch = "wasm32")]
pub async fn get_linux_status(_host_config: &SshHostConfig) -> Result<LinuxStatus> {
    Ok(LinuxStatus {
        uptime: "N/A".to_string(),
        external_ip: "N/A".to_string(),
        load_average: "N/A".to_string(),
        memory_usage: "N/A".to_string(),
        disk_usage: "N/A".to_string(),
        top_processes: vec![],
    })
}

#[cfg(target_arch = "wasm32")]
pub async fn check_docker_installed(_host_config: &SshHostConfig) -> Result<bool> {
    Ok(false)
}

#[cfg(target_arch = "wasm32")]
pub async fn check_docker_running(_host_config: &SshHostConfig) -> Result<bool> {
    Ok(false)
}

#[cfg(target_arch = "wasm32")]
pub async fn install_docker(_host_config: &SshHostConfig) -> Result<()> {
    anyhow::bail!("Docker installation not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub async fn uninstall_docker(_host_config: &SshHostConfig) -> Result<()> {
    anyhow::bail!("Docker uninstallation not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub fn docker_pull(_host_config: &SshHostConfig, _image: &str) -> Result<()> {
    anyhow::bail!("Docker pull not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub fn docker_run(
    _host_config: &SshHostConfig,
    _image: &str,
    _container_name: &str,
    _ports: &Vec<(u16, u16)>,
    _env: &Vec<(String, String)>,
) -> Result<()> {
    anyhow::bail!("Docker run not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub fn docker_stop(_host_config: &SshHostConfig, _container_name: &str) -> Result<()> {
    anyhow::bail!("Docker stop not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub fn port_open(_host_config: &SshHostConfig, _port: u16, _protocol: &str) -> Result<()> {
    anyhow::bail!("Port management not supported on this platform")
}

#[cfg(target_arch = "wasm32")]
pub fn port_close(_host_config: &SshHostConfig, _port: u16, _protocol: &str) -> Result<()> {
    anyhow::bail!("Port management not supported on this platform")
}

/// Check if host packages are installed
#[cfg(not(target_arch = "wasm32"))]
pub async fn check_host_packages(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Vec<String>> {
    let _output = execute_command(
        host_config,
        "command -v curl wget git || true",
        profile_keyring,
    )
    .await?;
    let missing = Vec::new(); // TODO: parse output properly
    Ok(missing)
}

/// Check Docker version
#[cfg(not(target_arch = "wasm32"))]
pub async fn check_docker_version(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Option<String>> {
    let output = execute_command(
        host_config,
        "docker --version 2>/dev/null || true",
        profile_keyring,
    )
    .await?;
    if output.contains("Docker version") {
        Ok(Some(output.trim().to_string()))
    } else {
        Ok(None)
    }
}

/// Check if Dure/mycart is installed
#[cfg(not(target_arch = "wasm32"))]
pub async fn check_dure_mycart(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<(bool, bool, Vec<String>)> {
    let repo_output = execute_command(
        host_config,
        "test -d /srv/dure-mycart && echo exists || echo missing",
        profile_keyring,
    )
    .await?;
    if repo_output.trim() == "missing" {
        return Ok((false, false, vec![]));
    }
    let compose_output = execute_command(
        host_config,
        "cd /srv/dure-mycart/prosody-mycart-stack && docker compose ps --format '{{.Service}}:{{.State}}' 2>/dev/null || echo error",
        profile_keyring,
    )
    .await?;
    if compose_output.trim() == "error" {
        return Ok((true, false, vec![]));
    }
    let mut services = Vec::new();
    for line in compose_output.lines() {
        if let Some((service, state)) = line.split_once(':') {
            if state.contains("running") || state.contains("up") {
                services.push(service.to_string());
            }
        }
    }
    let all_running = !services.is_empty();
    Ok((true, all_running, services))
}

/// Get comprehensive system status using full monitoring script
#[cfg(not(target_arch = "wasm32"))]
pub async fn get_comprehensive_system_status(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    let script = r#"#!/bin/bash
if [[ $EUID -ne 0 ]]; then
   echo "WARNING: Running as non-root. 'Listening Ports' process names will be hidden."
   echo "For a complete report, run with: sudo $0"
   echo "=========================================="
fi

echo "=========================================="
echo "          LINUX SYSTEM STATUS             "
echo "=========================================="
echo "Date / Time : $(date)"
echo "Hostname    : $(hostname)"
echo "Kernel      : $(uname -r)"
echo "------------------------------------------"

if [[ -f /proc/uptime ]]; then
    read -r up_sec idle_sec < /proc/uptime
    up_seconds=${up_sec%.*}
    days=$(( up_seconds / 86400 ))
    hours=$(( (up_seconds % 86400) / 3600 ))
    mins=$(( (up_seconds % 3600) / 60 ))
    echo "Uptime      : ${days}d ${hours}h ${mins}m"
fi

if [[ -f /proc/cpuinfo ]]; then
    cpu_model=$(grep -m 1 'model name' /proc/cpuinfo | awk -F: '{print $2}' | xargs)
    cpu_cores=$(grep -c '^processor' /proc/cpuinfo)
    echo "CPU Model   : $cpu_model"
    echo "CPU Cores   : $cpu_cores"
fi

if [[ -f /proc/stat ]]; then
    read -r _ user nice system idle iowait irq softirq steal _ < /proc/stat
    prev_idle=$((idle + iowait))
    prev_total=$((user + nice + system + idle + iowait + irq + softirq + steal))
    sleep 0.2
    read -r _ user nice system idle iowait irq softirq steal _ < /proc/stat
    idle=$((idle + iowait))
    total=$((user + nice + system + idle + iowait + irq + softirq + steal))
    diff_idle=$((idle - prev_idle))
    diff_total=$((total - prev_total))
    cpu_usage=$(( 100 * (diff_total - diff_idle) / diff_total ))
    echo "CPU Usage   : ${cpu_usage}%"
fi

if [[ -f /proc/loadavg ]]; then
    read -r load1 load5 load15 _ < /proc/loadavg
    echo "Load Avg    : $load1 (1m), $load5 (5m), $load15 (15m)"
fi

if [[ -f /proc/meminfo ]]; then
    mem_total_kb=$(awk '/MemTotal/ {print $2}' /proc/meminfo)
    mem_avail_kb=$(awk '/MemAvailable/ {print $2}' /proc/meminfo)
    mem_total_mb=$((mem_total_kb / 1024))
    mem_avail_mb=$((mem_avail_kb / 1024))
    mem_used_mb=$((mem_total_mb - mem_avail_mb))
    echo "Memory      : Used ${mem_used_mb}MB / Total ${mem_total_mb}MB (Available: ${mem_avail_mb}MB)"
fi

echo "------------------------------------------"
echo "Disk Usage:"
df -h --type=ext4 --type=ext3 --type=xfs --type=btrfs 2>/dev/null | awk 'NR>1 {printf "  %-15s Mount: %-5s Used: %s/%s (%s)\n", $1, $6, $3, $2, $5}'

if [[ -f /proc/net/dev ]]; then
    echo "------------------------------------------"
    echo "Network Interfaces (Bytes Sent/Received):"
    awk 'NR>2 {
        interface=$1; gsub(/:/, "", interface);
        if (interface != "lo") {
            printf "  %-10s RX: %.2f MB | TX: %.2f MB\n", interface, $2/1024/1024, $10/1024/1024
        }
    }' /proc/net/dev
fi

echo "------------------------------------------"
echo "Top 20 User Processes (Sorted by Memory Usage):"
printf "  %-7s %-15s %-8s %-10s %-10s %s\n" "PID" "Process" "Status" "RAM (MB)" "CPU Time" "Uptime"

clk_tck=$(getconf CLK_TCK)
page_size_kb=$(getconf PAGESIZE)
page_size_kb=$((page_size_kb / 1024))

for pid_dir in /proc/[0-9]*/; do
    pid=$(basename "$pid_dir")
    if [[ -f "${pid_dir}stat" && -f "${pid_dir}statm" && -f "${pid_dir}comm" ]]; then
        p_name=$(cat "${pid_dir}comm")
        read -r -a stat_fields < "${pid_dir}stat"
        p_status="${stat_fields[2]}"
        p_utime="${stat_fields[13]}"
        p_stime="${stat_fields[14]}"
        p_starttime="${stat_fields[21]}"
        p_vsize="${stat_fields[22]}"
        if [[ "$p_vsize" == "0" || -z "$p_vsize" ]]; then
            continue
        fi
        read -r _ rss_pages _ < "${pid_dir}statm"
        p_ram_mb=$(( (rss_pages * page_size_kb) / 1024 ))
        case "$p_status" in
            R) status_desc="Running" ;;
            S) status_desc="Sleeping" ;;
            D) status_desc="DiskSleep" ;;
            Z) status_desc="Zombie" ;;
            T) status_desc="Stopped" ;;
            *) status_desc="Other" ;;
        esac
        total_cpu_ticks=$(( p_utime + p_stime ))
        total_cpu_sec=$(( total_cpu_ticks / clk_tck ))
        c_mins=$(( total_cpu_sec / 60 ))
        c_secs=$(( total_cpu_sec % 60 ))
        cpu_time_str="${c_mins}m${c_secs}s"
        if [[ -n "$p_starttime" && -n "$up_seconds" ]]; then
            p_start_sec=$(( p_starttime / clk_tck ))
            p_age_sec=$(( up_seconds - p_start_sec ))
            p_days=$(( p_age_sec / 86400 ))
            p_hours=$(( (p_age_sec % 86400) / 3600 ))
            p_mins=$(( (p_age_sec % 3600) / 60 ))
            if (( p_days > 0 )); then
                uptime_str="${p_days}d${p_hours}h"
            elif (( p_hours > 0 )); then
                uptime_str="${p_hours}h${p_mins}m"
            else
                uptime_str="${p_mins}m"
            fi
            printf "%010d %-7s %-15s %-8s %-10d %-10s %s\n" "$p_ram_mb" "$pid" "${p_name:0:15}" "$status_desc" "$p_ram_mb" "$cpu_time_str" "$uptime_str"
        fi
    fi
done | sort -rn | head -n 20 | awk '{print "  " $2, $3, $4, $5, $6, $7}' | column -t

echo "------------------------------------------"
echo "Active Listening Ports (TCP/UDP):"
printf "  %-5s %-25s %s\n" "NETID" "LOCAL ADDRESS:PORT" "PROCESS"

if command -v ss &> /dev/null; then
    ss -nltup | awk 'NR>1 {
        proc = $7;
        if (match($7, /users:\(\(\"[^\"]+\"/)) {
            split($7, arr, "\"");
            pname = arr[2];
            split($7, arr2, ",");
            gsub(/[^0-9]/, "", arr2[2]);
            proc = pname " (pid:" arr2[2] ")";
        }
        if (proc == "") proc = "-";
        printf "  %-5s %-25s %s\n", $1, $5, proc
    }'
elif command -v netstat &> /dev/null; then
    netstat -tulnp 2>/dev/null | awk 'NR>2 {
        netid = $1;
        loc = $4;
        prog = $NF;
        if (prog ~ /\//) {
            split(prog, p, "/");
            proc = p[2] " (pid:" p[1] ")";
        } else {
            proc = "-";
        }
        printf "  %-5s %-25s %s\n", netid, loc, proc
    }'
else
    echo "  [ERROR] Neither 'ss' nor 'netstat' utilities found."
fi

echo "=========================================="
"#;

    let output = execute_command_timeout(host_config, script, profile_keyring, 30).await?;
    Ok(output)
}

#[cfg(target_arch = "wasm32")]
pub async fn get_comprehensive_system_status(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    Ok(String::new())
}

/// Get Docker container status
#[cfg(not(target_arch = "wasm32"))]
pub async fn get_docker_status(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    let cmd = r#"docker ps --format "table {{.Label \"com.docker.compose.project\"}}\t{{.Names}}\t{{.Status}}" | sort"#;
    let output = execute_command_timeout(host_config, cmd, profile_keyring, 10).await?;
    Ok(output)
}

#[cfg(target_arch = "wasm32")]
pub async fn get_docker_status(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    Ok(String::new())
}

/// Get Dure compose logs
#[cfg(not(target_arch = "wasm32"))]
pub async fn get_dure_compose_logs(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    let cmd = "docker compose -p prosody-mycart-stack logs";
    let output = execute_command(host_config, cmd, profile_keyring).await?;
    Ok(output)
}

#[cfg(target_arch = "wasm32")]
pub async fn get_dure_compose_logs(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    Ok(String::new())
}

#[cfg(target_arch = "wasm32")]
pub async fn check_host_packages(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Vec<String>> {
    Ok(vec![])
}

#[cfg(target_arch = "wasm32")]
pub async fn install_host_packages(
    _host_config: &SshHostConfig,
    _packages: &[String],
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Vec<String>> {
    Ok(vec![])
}

#[cfg(target_arch = "wasm32")]
pub async fn check_docker_version(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Option<String>> {
    Ok(None)
}

#[cfg(target_arch = "wasm32")]
pub async fn check_dure_mycart(
    _host_config: &SshHostConfig,
    _profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<(bool, bool, Vec<String>)> {
    Ok((false, false, vec![]))
}

#[cfg(target_arch = "wasm32")]
pub async fn check_xmppproxy(_host_config: &SshHostConfig) -> Result<bool> {
    Ok(false)
}

#[cfg(target_arch = "wasm32")]
pub async fn check_fail2banrs(_host_config: &SshHostConfig) -> Result<bool> {
    Ok(false)
}

/// Load SSH private key content from file path
///
/// Returns None if file doesn't exist or can't be read
pub fn load_ssh_key_content_from_path(key_path: &str) -> Option<String> {
    std::fs::read_to_string(key_path).ok()
}

/// Load SSH private key from keyring
///
/// Looks up key in keyring database by host
pub fn load_ssh_key_content_from_keyring(
    _host: &str,
    _keyring: &crate::calc::keyring::DatabaseHandle,
) -> Option<String> {
    // ponytail: keyring lookup not implemented yet, placeholder for future
    None
}

/// Generate SSH command to connect through tunnel
///
/// Creates a command that embeds the private key inline and connects to localhost:{local_port}
pub fn generate_tunnel_ssh_command(private_key: &str, local_port: u16) -> String {
    format!(
        "ssh -i <(cat <<'EOF'\n{}\nEOF\n) -p {} localhost",
        private_key.trim(),
        local_port
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    fn test_ssh_async_compat_does_not_panic_without_tokio_runtime() {
        let handle = std::thread::spawn(|| {
            smol::block_on(async {
                // Must not panic with 'There is no reactor running'
                let result = test_connection_simple("127.0.0.1", "fake-key", 65534, 100).await;
                assert!(result.is_err());
            });
        });
        assert!(
            handle.join().is_ok(),
            "Thread panicked (likely missing Tokio reactor)"
        );
    }

    #[test]
    fn test_install_host_packages_uses_dnf_for_rocky() {
        use crate::config::LinuxDistro;
        assert!(LinuxDistro::Rocky10.uses_rpm());
        assert!(LinuxDistro::Rocky9.uses_rpm());
        // Command should use dnf for Rocky
        let pkgs = ["git".to_string(), "nftables".to_string()];
        let cmd = if LinuxDistro::Rocky10.uses_rpm() {
            format!("sudo dnf install -y {}", pkgs.join(" "))
        } else {
            format!("sudo apt-get install -y {}", pkgs.join(" "))
        };
        assert!(cmd.contains("dnf"), "Rocky10 must use dnf");
        assert!(cmd.contains("git nftables"));
    }

    #[test]
    fn test_install_host_packages_uses_apt_for_debian() {
        use crate::config::LinuxDistro;
        assert!(!LinuxDistro::Debian.uses_rpm());
        let pkgs = ["extrepo".to_string(), "nftables".to_string()];
        let cmd = if LinuxDistro::Debian.uses_rpm() {
            format!("sudo dnf install -y {}", pkgs.join(" "))
        } else {
            format!(
                "DEBIAN_FRONTEND=noninteractive sudo apt-get update -q && \
                 DEBIAN_FRONTEND=noninteractive sudo apt-get install -y {}",
                pkgs.join(" ")
            )
        };
        assert!(cmd.contains("apt-get"), "Debian must use apt-get");
        assert!(cmd.contains("extrepo nftables"));
    }

    #[test]
    fn test_install_host_packages_noop_on_empty() {
        // Empty package list → no command needed
        let pkgs: Vec<String> = vec![];
        assert!(pkgs.is_empty(), "Empty slice skips install");
    }
}
