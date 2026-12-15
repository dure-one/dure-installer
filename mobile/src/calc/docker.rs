//! Docker management functionality
//!
//! Provides Docker Hub API integration and container lifecycle management

use crate::calc::ssh;
use crate::config::{DockerContainerConfig, SshHostConfig};
use crate::dure_info;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerImageMetadata {
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub exposed_ports: Vec<u16>,
    pub env_vars: Vec<String>,
}

/// Parse Docker image name into namespace and image
/// Examples: "nginx" -> ("library", "nginx")
///           "linuxserver/wireguard" -> ("linuxserver", "wireguard")
pub fn parse_docker_image(image: &str) -> Result<(&str, &str)> {
    if image.is_empty() {
        anyhow::bail!("Image name cannot be empty");
    }

    if let Some((namespace, name)) = image.split_once('/') {
        Ok((namespace, name))
    } else {
        // No slash = official image from library
        Ok(("library", image))
    }
}

/// Build docker run command (for testing and SSH execution)
pub fn build_docker_run_command(config: &DockerContainerConfig) -> String {
    let mut cmd = format!(
        "docker run -d --name {} --restart unless-stopped",
        config.name
    );

    // Add port mappings
    for (host_port, container_port) in &config.ports {
        cmd.push_str(&format!(" -p {}:{}", host_port, container_port));
    }

    // Add environment variables
    for (key, value) in &config.env {
        cmd.push_str(&format!(" -e {}={}", key, value));
    }

    // Add image
    cmd.push_str(&format!(" {}:{}", config.image, config.tag));

    cmd
}

/// Fetch image metadata from Docker Hub API
pub async fn fetch_docker_image_metadata(image: &str) -> Result<DockerImageMetadata> {
    let (namespace, name) = parse_docker_image(image)?;

    // Call Docker Hub API v2
    let url = format!(
        "https://hub.docker.com/v2/repositories/{}/{}",
        namespace, name
    );

    // TODO: This is a sync call in async context - needs async HTTP client or runtime::unblock
    // For now, using ureq synchronously
    let response: serde_json::Value = ureq::get(&url)
        .call()
        .context("Failed to fetch from Docker Hub")?
        .into_json()?;

    // Extract description
    let description = response["description"].as_str().unwrap_or("").to_string();

    // Note: tags require separate API call to /v2/repositories/{namespace}/{name}/tags
    // For now, return "latest" as default
    let tags = vec!["latest".to_string()];

    // Note: exposed_ports and env_vars require Dockerfile parsing or image inspection
    // Docker Hub API v2 doesn't expose this directly
    let exposed_ports = vec![];
    let env_vars = vec![];

    Ok(DockerImageMetadata {
        name: format!("{}/{}", namespace, name),
        description,
        tags,
        exposed_ports,
        env_vars,
    })
}

/// Install Docker daemon — runs all distro steps sequentially.
/// Prefer the actor's inline loop for real-time progress; use this for call sites
/// that cannot stream step messages.
pub async fn install_docker_daemon(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<()> {
    // If docker binary already exists, skip package install steps.
    // Rocky Linux SELinux fixfiles post-install can take 30-50 min; a prior timed-out
    // attempt may have left the packages installed with fixfiles still running.
    let already_installed = is_docker_installed(host_config).await.unwrap_or(false);

    for (_, cmd) in super::docker_steps::docker_install_steps(&host_config.distro) {
        if already_installed && is_package_install_cmd(cmd) {
            continue;
        }
        run_docker_step(host_config, cmd, profile_keyring).await?;
    }
    Ok(())
}

/// Returns true for commands that install packages (dnf install / apt install).
fn is_package_install_cmd(cmd: &str) -> bool {
    let c = cmd.trim_start();
    c.starts_with("dnf install") || c.starts_with("apt install") || c.starts_with("apt-get install")
}

/// Execute a single Docker installation step on the remote host.
/// Package install commands get a 40-minute timeout due to SELinux fixfiles post-install
/// on Rocky Linux (relabels all changed file contexts, can take 30-50 min).
pub async fn run_docker_step(
    host_config: &SshHostConfig,
    command: &str,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<()> {
    let timeout = if is_package_install_cmd(command) { 900 } else { 600 };
    ssh::execute_command_timeout(host_config, command, profile_keyring, timeout).await?;
    Ok(())
}

/// Detect package manager from host distro field.
async fn detect_package_manager(host_config: &SshHostConfig) -> Result<String> {
    Ok(host_config.distro.package_manager().to_string())
}

/// Detect which Docker package is installed (distro-aware).
async fn detect_docker_package(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<String> {
    dure_info!(" Detecting Docker package type...");

    if host_config.distro.uses_rpm() {
        // RPM: use rpm -q
        for pkg in &["docker-ce", "docker"] {
            let cmd = format!(
                "rpm -q {} >/dev/null 2>&1 && echo found || echo missing",
                pkg
            );
            if let Ok(out) = ssh::execute_command(host_config, &cmd, profile_keyring).await {
                if out.trim() == "found" {
                    dure_info!("   Found RPM package: {}", pkg);
                    return Ok(pkg.to_string());
                }
            }
        }
    } else {
        // dpkg: check docker-ce, docker.io, docker (in order)
        for pkg in &["docker-ce", "docker.io", "docker"] {
            let cmd = format!("dpkg -l | grep -q {} && echo found || echo missing", pkg);
            if let Ok(out) = ssh::execute_command(host_config, &cmd, profile_keyring).await {
                if out.trim() == "found" {
                    dure_info!("   Found dpkg package: {}", pkg);
                    return Ok(pkg.to_string());
                }
            }
        }
    }

    anyhow::bail!("No Docker package found")
}

/// Remove Docker daemon from remote host
pub async fn remove_docker_daemon(
    host_config: &SshHostConfig,
    profile_keyring: Option<&std::sync::Arc<crate::calc::keyring::DatabaseHandle>>,
) -> Result<Vec<String>> {
    let mut progress = Vec::new();

    progress.push("Stopping Docker service...".to_string());
    let _ = ssh::execute_command(host_config, "sudo systemctl stop docker", profile_keyring).await;
    let _ = ssh::execute_command(
        host_config,
        "sudo systemctl stop docker.socket",
        profile_keyring,
    )
    .await;

    progress.push("Disabling Docker service...".to_string());
    let _ = ssh::execute_command(
        host_config,
        "sudo systemctl disable docker docker.socket",
        profile_keyring,
    )
    .await;

    let has_dnf = ssh::execute_command(host_config, "which dnf", profile_keyring)
        .await
        .is_ok();
    let remove_cmd = if has_dnf {
        "sudo dnf remove -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin docker-ce-rootless-extras".to_string()
    } else {
        // dpkg: detect which variant is installed
        progress.push("Detecting Docker package...".to_string());
        let docker_pkg = detect_docker_package(host_config, profile_keyring).await?;
        progress.push(format!("Found Docker package: {}", docker_pkg));
        let pkgs = match docker_pkg.as_str() {
            "docker-ce" => "docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin docker-ce-rootless-extras",
            "docker.io" => "docker.io containerd runc",
            _ => "docker docker-engine docker.io containerd runc",
        };
        format!("sudo apt-get purge -y {}", pkgs)
    };

    progress.push("Removing Docker packages...".to_string());
    progress.push(format!("Running: {}", remove_cmd));

    match ssh::execute_command(host_config, &remove_cmd, profile_keyring).await {
        Ok(output) => {
            progress.push(format!("Remove output: {}", output.trim()));
        }
        Err(e) => {
            progress.push(format!("Remove failed: {}", e));
            return Err(e);
        }
    }

    // apt needs explicit autoremove; dnf handles orphans automatically
    if !has_dnf {
        progress.push("Running autoremove...".to_string());
        match ssh::execute_command(host_config, "sudo apt-get autoremove -y", profile_keyring).await
        {
            Ok(output) => progress.push(format!("Autoremove output: {}", output.trim())),
            Err(e) => progress.push(format!("Autoremove failed (non-fatal): {}", e)),
        }
    }

    progress.push("Removing Docker data directories...".to_string());
    let _ = ssh::execute_command(host_config, "sudo rm -rf /var/lib/docker", profile_keyring).await;
    let _ = ssh::execute_command(
        host_config,
        "sudo rm -rf /var/lib/containerd",
        profile_keyring,
    )
    .await;

    progress.push("Docker removed successfully".to_string());

    Ok(progress)
}

/// Check if Docker is installed and running
pub async fn is_docker_installed(host_config: &SshHostConfig) -> Result<bool> {
    match ssh::execute_command(host_config, "which docker", None).await {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// Pull and run Docker container
pub async fn run_docker_container(
    host_config: &SshHostConfig,
    config: &DockerContainerConfig,
) -> Result<String> {
    // Pull image
    let pull_cmd = format!("docker pull {}:{}", config.image, config.tag);
    ssh::execute_command(host_config, &pull_cmd, None).await?;

    // Build and execute docker run command
    let run_cmd = build_docker_run_command(config);
    ssh::execute_command(host_config, &run_cmd, None).await
}

/// Stop and remove Docker container
pub async fn remove_docker_container(
    host_config: &SshHostConfig,
    container_name: &str,
) -> Result<String> {
    // Stop container (ignore errors if already stopped)
    let stop_cmd = format!("docker stop {}", container_name);
    let _ = ssh::execute_command(host_config, &stop_cmd, None).await;

    // Remove container
    let rm_cmd = format!("docker rm {}", container_name);
    ssh::execute_command(host_config, &rm_cmd, None).await
}

/// List running containers
pub async fn list_docker_containers(
    host_config: &SshHostConfig,
) -> Result<Vec<DockerContainerConfig>> {
    let output = ssh::execute_command(
        host_config,
        "docker ps -a --format '{{.Names}}|{{.Image}}|{{.Status}}'",
        None,
    )
    .await?;

    let mut containers = Vec::new();
    for line in output.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 3 {
            let (image, tag) = parts[1].split_once(':').unwrap_or((parts[1], "latest"));
            containers.push(DockerContainerConfig {
                name: parts[0].to_string(),
                image: image.to_string(),
                tag: tag.to_string(),
                ports: vec![], // Would need docker inspect to get ports
                env: vec![],
                status: parts[2].to_string(),
            });
        }
    }

    Ok(containers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_docker_image_with_namespace() {
        let result = parse_docker_image("linuxserver/wireguard");
        assert_eq!(result.unwrap(), ("linuxserver", "wireguard"));
    }

    #[test]
    fn test_parse_docker_image_official() {
        let result = parse_docker_image("nginx");
        assert_eq!(result.unwrap(), ("library", "nginx"));
    }

    #[test]
    fn test_parse_docker_image_empty() {
        let result = parse_docker_image("");
        assert!(result.is_err());
    }

    #[test]
    fn test_build_docker_run_command() {
        let config = DockerContainerConfig {
            name: "test-container".to_string(),
            image: "nginx".to_string(),
            tag: "latest".to_string(),
            ports: vec![(8080, 80), (8443, 443)],
            env: vec![
                ("ENV_KEY".to_string(), "value".to_string()),
                ("ANOTHER".to_string(), "test".to_string()),
            ],
            status: "running".to_string(),
        };

        let cmd = build_docker_run_command(&config);

        assert!(cmd.contains("docker run -d"));
        assert!(cmd.contains("--name test-container"));
        assert!(cmd.contains("--restart unless-stopped"));
        assert!(cmd.contains("-p 8080:80"));
        assert!(cmd.contains("-p 8443:443"));
        assert!(cmd.contains("-e ENV_KEY=value"));
        assert!(cmd.contains("-e ANOTHER=test"));
        assert!(cmd.contains("nginx:latest"));
    }
}
