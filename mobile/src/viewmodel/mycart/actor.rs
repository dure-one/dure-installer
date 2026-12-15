//! Mycart actor implementation
//! Phase 4: Cleaned up - handles crontab commands only

use super::commands::MycartCommand;
use super::events::MycartEvent;
use crate::calc::mycart;
use crate::calc::profile::ProfileContext;
use crate::config::AppConfig;
#[cfg(not(target_arch = "wasm32"))]
use crate::storage::models::opslog::NewOperationLog;
use crate::viewmodel::common::ViewModelEvent;
use crate::{dure_debug, dure_error, dure_info};
use smol::channel::{Receiver, Sender};

pub struct MycartActor {
    command_rx: Receiver<MycartCommand>,
    event_tx: Sender<ViewModelEvent>,
    base_url: String,
    auth_token: Option<String>,
    profile: Option<ProfileContext>,
}

impl MycartActor {
    pub fn new(
        command_rx: Receiver<MycartCommand>,
        event_tx: Sender<ViewModelEvent>,
        profile: Option<ProfileContext>,
    ) -> Self {
        Self {
            command_rx,
            event_tx,
            base_url: "https://mycart.dure.app/api/_".to_string(), // ponytail: placeholder URL
            auth_token: None,
            profile,
        }
    }

    fn get_config_path(&self) -> anyhow::Result<std::path::PathBuf> {
        self.profile
            .as_ref()
            .map(|p| p.config_file.clone())
            .ok_or_else(|| anyhow::anyhow!("No profile context"))
    }

    pub async fn run(mut self) {
        dure_info!("[MycartActor] Starting");

        while let Ok(command) = self.command_rx.recv().await {
            dure_debug!("[MycartActor] Received command: {:?}", command);

            if let Err(e) = self.handle_command(command).await {
                dure_error!("[MycartActor] Command error: {}", e);
                self.send_event(MycartEvent::Error {
                    operation: "command".to_string(),
                    error: e.to_string(),
                })
                .await;
            }
        }

        dure_info!("[MycartActor] Stopped");
    }

    async fn handle_command(&mut self, command: MycartCommand) -> anyhow::Result<()> {
        match command {
            MycartCommand::LoadStats { site_address } => self.load_stats(site_address).await,

            MycartCommand::LoadLogs {
                site_address,
                limit,
            } => self.load_logs(site_address, limit).await,

            MycartCommand::LoadOperations {
                site_address,
                limit,
            } => self.load_operations(site_address, limit).await,

            MycartCommand::LoadMycartLogs {
                site_address,
                limit,
                profile_kdbx,
            } => {
                self.load_mycart_logs(site_address, limit, profile_kdbx)
                    .await
            }

            MycartCommand::LoadXMPPProxyLogs {
                site_address,
                limit,
                profile_kdbx,
            } => {
                self.load_xmppproxy_logs(site_address, limit, profile_kdbx)
                    .await
            }

            MycartCommand::LoadFail2BanRSLogs {
                site_address,
                limit,
                profile_kdbx,
            } => {
                self.load_fail2banrs_logs(site_address, limit, profile_kdbx)
                    .await
            }

            MycartCommand::LoadMycartConfig {
                site_address,
                profile_kdbx,
            } => self.load_mycart_config(site_address, profile_kdbx).await,

            MycartCommand::LoadXMPPProxyConfig {
                site_address,
                profile_kdbx,
            } => self.load_xmppproxy_config(site_address, profile_kdbx).await,

            MycartCommand::LoadFail2BanRSConfig {
                site_address,
                profile_kdbx,
            } => {
                self.load_fail2banrs_config(site_address, profile_kdbx)
                    .await
            }

            MycartCommand::LoadFail2BanRSNFT {
                site_address,
                profile_kdbx,
            } => self.load_fail2banrs_nft(site_address, profile_kdbx).await,

            MycartCommand::Refresh {
                site_address,
                profile_kdbx,
            } => self.refresh(site_address, profile_kdbx).await,

            MycartCommand::ListCrontab { site_address } => self.list_crontab(site_address).await,

            MycartCommand::EnableCronjob {
                site_address,
                job_id,
            } => self.enable_cronjob(site_address, job_id).await,

            MycartCommand::DisableCronjob {
                site_address,
                job_id,
            } => self.disable_cronjob(site_address, job_id).await,

            MycartCommand::SetInterval {
                site_address,
                job_id,
                interval,
            } => self.set_interval(site_address, job_id, interval).await,

            MycartCommand::WriteEnvFile {
                site_address,
                env_content,
                profile_kdbx,
            } => {
                self.write_env_file(site_address, env_content, profile_kdbx)
                    .await
            }
        }
    }

    async fn send_event(&self, event: MycartEvent) {
        let _ = self.event_tx.send(ViewModelEvent::Mycart(event)).await;
    }

    // Phase 4: Handler implementations for existing UI commands (stub for now)
    async fn load_stats(&mut self, site_address: String) -> anyhow::Result<()> {
        // ponytail: placeholder - actual implementation needs JWT token from config
        dure_debug!("[MycartActor] Would load stats for {}", site_address);
        self.send_event(MycartEvent::StatsLoaded {
            site_address,
            stats: None,
        })
        .await;
        Ok(())
    }

    // Phase 5: Installer logs handler (stdout filtered by site)
    async fn load_logs(&mut self, site_address: String, _limit: usize) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading installer logs for {}", site_address);
        // ponytail: needs LogActor integration - placeholder returns empty
        self.send_event(MycartEvent::LogsLoaded {
            site_address,
            logs: Vec::new(),
        })
        .await;
        Ok(())
    }

    // Phase 5: SSH server log handlers
    async fn load_mycart_logs(
        &mut self,
        site_address: String,
        limit: usize,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading Mycart logs for {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        dure_debug!(
            "[MycartActor] Site found: ssh_host={:?}, platform_id={:?}",
            site.ssh_host,
            site.platform_id
        );

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        dure_info!("[MycartActor] Using SSH host: {}", host_config.host);

        let logs = mycart::get_duremycart_logs(host_config, limit, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::MycartLogsLoaded { site_address, logs })
            .await;

        Ok(())
    }

    async fn load_xmppproxy_logs(
        &mut self,
        site_address: String,
        limit: usize,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading XMPPProxy logs for {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        dure_info!("[MycartActor] Using SSH host: {}", host_config.host);

        let logs = mycart::get_xmppproxy_logs(host_config, limit, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::XMPPProxyLogsLoaded { site_address, logs })
            .await;

        Ok(())
    }

    async fn load_fail2banrs_logs(
        &mut self,
        site_address: String,
        limit: usize,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading Fail2BanRS logs for {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        dure_info!("[MycartActor] Using SSH host: {}", host_config.host);

        let logs = mycart::get_fail2banrs_logs(host_config, limit, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::Fail2BanRSLogsLoaded { site_address, logs })
            .await;

        Ok(())
    }

    // Phase 6: Config file loaders
    async fn load_mycart_config(
        &mut self,
        site_address: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading Mycart config for {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        let config_content = mycart::get_mycart_config(host_config, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::MycartConfigLoaded {
            site_address,
            config: config_content,
        })
        .await;

        Ok(())
    }

    async fn load_xmppproxy_config(
        &mut self,
        site_address: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!(
            "[MycartActor] Loading XMPPProxy config for {}",
            site_address
        );

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        let config_content =
            mycart::get_xmppproxy_config(host_config, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::XMPPProxyConfigLoaded {
            site_address,
            config: config_content,
        })
        .await;

        Ok(())
    }

    async fn load_fail2banrs_config(
        &mut self,
        site_address: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!(
            "[MycartActor] Loading Fail2BanRS config for {}",
            site_address
        );

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        let config_content =
            mycart::get_fail2banrs_config(host_config, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::Fail2BanRSConfigLoaded {
            site_address,
            config: config_content,
        })
        .await;

        Ok(())
    }

    async fn load_fail2banrs_nft(
        &mut self,
        site_address: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!(
            "[MycartActor] Loading Fail2BanRS NFT rules for {}",
            site_address
        );

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        let nft_rules = mycart::get_fail2banrs_nft(host_config, profile_kdbx.as_ref()).await?;

        self.send_event(MycartEvent::Fail2BanRSNFTLoaded {
            site_address,
            nft_rules,
        })
        .await;

        Ok(())
    }

    // Phase 5: Operations handler (SQLite-based)
    async fn load_operations(&mut self, site_address: String, limit: i64) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Loading operations for {}", site_address);

        match mycart::load_site_operations(&site_address, limit) {
            Ok(operations) => {
                dure_info!("[MycartActor] Loaded {} operations", operations.len());
                self.send_event(MycartEvent::OperationsLoaded {
                    site_address,
                    operations,
                })
                .await;
                Ok(())
            }
            Err(e) => {
                dure_error!("[MycartActor] Failed to load operations: {}", e);
                Err(e)
            }
        }
    }

    async fn write_env_file(
        &mut self,
        site_address: String,
        env_content: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Writing .env for {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);
        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;
        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host for site: {}", site_address))?;

        // Escape the content for single-quoted heredoc
        let escaped = env_content.replace('\'', "'\\''");
        let cmd = format!(
            "mkdir -p /srv/dure-mycart/prosody-mycart-stack && printf '%s' '{}' > /srv/dure-mycart/prosody-mycart-stack/.env",
            escaped
        );

        match crate::calc::ssh::execute_command(host_config, &cmd, profile_kdbx.as_ref()).await {
            Ok(_) => {
                dure_info!("[MycartActor] .env written for {}", site_address);
                self.send_event(MycartEvent::EnvFileWritten {
                    site_address,
                    ok: true,
                    error: None,
                })
                .await;
            }
            Err(e) => {
                dure_error!("[MycartActor] .env write failed: {}", e);
                self.send_event(MycartEvent::EnvFileWritten {
                    site_address,
                    ok: false,
                    error: Some(e.to_string()),
                })
                .await;
            }
        }
        Ok(())
    }

    // Phase 4: Crontab management handlers
    async fn list_crontab(&mut self, site_address: String) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Listing crontab for {}", site_address);

        let config_path = self.get_config_path()?;

        match mycart::get_site_crontab(&config_path, &site_address).await {
            Ok(jobs) => {
                dure_info!("[MycartActor] Loaded {} crontab jobs", jobs.len());
                self.send_event(MycartEvent::CrontabLoaded { site_address, jobs })
                    .await;
                Ok(())
            }
            Err(e) => {
                dure_error!("[MycartActor] Failed to load crontab: {}", e);
                self.send_event(MycartEvent::Error {
                    operation: format!("list_crontab:{}", site_address),
                    error: e.to_string(),
                })
                .await;
                Ok(())
            }
        }
    }

    async fn enable_cronjob(&mut self, site_address: String, job_id: String) -> anyhow::Result<()> {
        dure_info!(
            depth = 1,
            project_id = &site_address,
            "[MycartActor] Enabling cronjob {} for {}",
            job_id,
            site_address
        );

        let jwt_token = self
            .auth_token
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No auth token"))?;

        match mycart::set_crontab_enabled(&site_address, jwt_token, &job_id, true).await {
            Ok(()) => {
                dure_info!(
                    depth = 1,
                    project_id = &site_address,
                    "[MycartActor] Enabled cronjob {}",
                    job_id
                );
                #[cfg(not(target_arch = "wasm32"))]
                if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                    let _ = crate::storage::models::opslog::create_log(
                        &mut conn,
                        NewOperationLog::mycart(&site_address, "enable_cronjob", "mycart_api")
                            .details(format!("job_id={}", job_id)),
                    );
                }
                Ok(())
            }
            Err(e) => {
                dure_error!(
                    project_id = &site_address,
                    "[MycartActor] Failed to enable cronjob: {}",
                    e
                );
                Err(e)
            }
        }
    }

    async fn disable_cronjob(
        &mut self,
        site_address: String,
        job_id: String,
    ) -> anyhow::Result<()> {
        dure_info!(
            depth = 1,
            project_id = &site_address,
            "[MycartActor] Disabling cronjob {} for {}",
            job_id,
            site_address
        );

        let jwt_token = self
            .auth_token
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No auth token"))?;

        match mycart::set_crontab_enabled(&site_address, jwt_token, &job_id, false).await {
            Ok(()) => {
                dure_info!(
                    depth = 1,
                    project_id = &site_address,
                    "[MycartActor] Disabled cronjob {}",
                    job_id
                );
                #[cfg(not(target_arch = "wasm32"))]
                if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                    let _ = crate::storage::models::opslog::create_log(
                        &mut conn,
                        NewOperationLog::mycart(&site_address, "disable_cronjob", "mycart_api")
                            .details(format!("job_id={}", job_id)),
                    );
                }
                Ok(())
            }
            Err(e) => {
                dure_error!(
                    project_id = &site_address,
                    "[MycartActor] Failed to disable cronjob: {}",
                    e
                );
                Err(e)
            }
        }
    }

    async fn refresh(
        &mut self,
        site_address: String,
        profile_kdbx: Option<std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
    ) -> anyhow::Result<()> {
        dure_info!("[MycartActor] Refreshing site {}", site_address);

        let config_path = self.get_config_path()?;
        let config = AppConfig::load_or_default(&config_path);

        let site = config
            .mycart_sites
            .iter()
            .find(|s| s.site_address == site_address)
            .ok_or_else(|| anyhow::anyhow!("Site not found: {}", site_address))?;

        let host_config = mycart::resolve_ssh_host_for_site(&config, site)
            .ok_or_else(|| anyhow::anyhow!("No SSH host found for site: {}", site_address))?;

        // 1. Login check via API POST /api/sign/in
        let password = crate::calc::crypt::decode_base64(&site.encrypted_password)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default();
        let login_ok =
            crate::api::mycart::login_and_get_token(&site.site_address, &site.email, &password)
                .await
                .map(|opt| opt.is_some())
                .unwrap_or(false);
        dure_info!("[MycartActor] Check Login: {}", login_ok);
        self.send_event(MycartEvent::LoginChecked {
            site_address: site_address.clone(),
            ok: login_ok,
        })
        .await;

        // 2-4. Container + process checks (only if login succeeded)
        if login_ok {
            let mycart_ok = match crate::calc::dure_mycart::check_dure_mycart(
                host_config,
                profile_kdbx.as_ref(),
            )
            .await
            {
                Ok((_, containers)) => {
                    // Stack is "up" if any container is running
                    containers
                        .iter()
                        .any(|c| c.status.contains("Up") || c.status.contains("running"))
                }
                Err(e) => {
                    dure_error!("[MycartActor] Container check failed: {}", e);
                    false
                }
            };
            dure_info!("[MycartActor] Check Mycart: {}", mycart_ok);
            self.send_event(MycartEvent::MycartChecked {
                site_address: site_address.clone(),
                ok: mycart_ok,
            })
            .await;

            // Always run process checks when login succeeds — pgrep fails gracefully if container absent
            let (xmpp_ok, fail2ban_ok) = crate::calc::dure_mycart::check_dure_service_processes(
                host_config,
                profile_kdbx.as_ref(),
            )
            .await
            .unwrap_or((false, false));
            dure_info!(
                "[MycartActor] Check XMPPProxy: {}, Fail2BanRS: {}",
                xmpp_ok,
                fail2ban_ok
            );
            self.send_event(MycartEvent::XMPPProxyChecked {
                site_address: site_address.clone(),
                ok: xmpp_ok,
            })
            .await;
            self.send_event(MycartEvent::Fail2BanRSChecked {
                site_address: site_address.clone(),
                ok: fail2ban_ok,
            })
            .await;

            // Populate service tabs (logs + config)
            let limit = crate::calc::log_merge::LOG_CHUNK;
            let _ = self
                .load_mycart_logs(site_address.clone(), limit, profile_kdbx.clone())
                .await;
            let _ = self
                .load_mycart_config(site_address.clone(), profile_kdbx.clone())
                .await;
            let _ = self
                .load_xmppproxy_logs(site_address.clone(), limit, profile_kdbx.clone())
                .await;
            let _ = self
                .load_xmppproxy_config(site_address.clone(), profile_kdbx.clone())
                .await;
            let _ = self
                .load_fail2banrs_logs(site_address.clone(), limit, profile_kdbx.clone())
                .await;
            let _ = self
                .load_fail2banrs_config(site_address.clone(), profile_kdbx.clone())
                .await;
            let _ = self
                .load_fail2banrs_nft(site_address.clone(), profile_kdbx.clone())
                .await;
        }

        self.send_event(MycartEvent::RefreshCompleted { site_address })
            .await;

        Ok(())
    }

    async fn set_interval(
        &mut self,
        site_address: String,
        job_id: String,
        interval: String,
    ) -> anyhow::Result<()> {
        dure_info!(
            depth = 1,
            project_id = &site_address,
            "[MycartActor] Setting cronjob {} interval to '{}' for {}",
            job_id,
            interval,
            site_address
        );

        let jwt_token = self
            .auth_token
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No auth token"))?;

        match mycart::set_crontab_interval(&site_address, jwt_token, &job_id, &interval).await {
            Ok(()) => {
                dure_info!(
                    depth = 1,
                    project_id = &site_address,
                    "[MycartActor] Updated cronjob {} interval",
                    job_id
                );
                #[cfg(not(target_arch = "wasm32"))]
                if let Ok(mut conn) = crate::calc::db::establish_connection_result() {
                    let _ = crate::storage::models::opslog::create_log(
                        &mut conn,
                        NewOperationLog::mycart(&site_address, "set_interval", "mycart_api")
                            .details(format!("job_id={},interval={}", job_id, interval)),
                    );
                }
                Ok(())
            }
            Err(e) => {
                dure_error!(
                    project_id = &site_address,
                    "[MycartActor] Failed to update cronjob interval: {}",
                    e
                );
                Err(e)
            }
        }
    }
}
