//! Ordered shell steps for installing Docker on a Linux host.

use crate::config::LinuxDistro;

static DEBIAN_STEPS: &[(&str, &str)] = &[
    ("Updating package lists...", "apt update -y"),
    ("Installing extrepo...", "apt install -y extrepo"),
    (
        "Enabling docker-ce in extrepo...",
        "extrepo enable docker-ce",
    ),
    ("Updating package lists (docker repo)...", "apt update -y"),
    ("Installing docker-ce...", "apt install -y docker-ce"),
    (
        "Enabling containerd and docker...",
        "systemctl enable containerd docker",
    ),
    (
        "Starting containerd and docker...",
        "systemctl start containerd docker",
    ),
];

static ROCKY_STEPS: &[(&str, &str)] = &[
    ("Installing dnf-plugins-core...", "dnf install -y dnf-plugins-core"),
    (
        "Adding Docker repo...",
        "dnf config-manager --add-repo https://download.docker.com/linux/centos/docker-ce.repo",
    ),
    (
        "Importing Docker GPG key...",
        "rpm --import https://download.docker.com/linux/centos/gpg",
    ),
    (
        "Waiting for RPM lock...",
        "timeout 300 bash -c 'while fuser /var/lib/rpm/.rpm.lock 2>/dev/null; do sleep 5; done' && echo lock_free",
    ),
    (
        "Excluding container dirs from SELinux scan...",
        "mkdir -p /var/lib/docker /var/lib/containers && grep -qxF '/var/lib/docker' /etc/selinux/fixfiles_exclude_dirs 2>/dev/null || printf '/var/lib/docker\\n/var/lib/containers\\n' >> /etc/selinux/fixfiles_exclude_dirs",
    ),
    (
        "Installing docker-ce (killing restorecon at 2/4/6/8 min to avoid SELinux hang)...",
        "bash -c 'dnf install -y --setopt=max_parallel_downloads=10 --setopt=timeout=180 docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin & DNF_PID=$!; for i in 1 2 3 4; do sleep 120; kill -9 $(pgrep restorecon) 2>/dev/null; kill -0 $DNF_PID 2>/dev/null || break; done; wait $DNF_PID'",
    ),
    (
        "Enabling Docker units...",
        "systemctl enable containerd docker docker.socket",
    ),
    ("Starting containerd...", "systemctl start containerd"),
    (
        "Starting Docker socket and daemon...",
        "systemctl start docker.socket && systemctl start docker",
    ),
    (
        "Waiting for Docker socket...",
        "timeout 30 bash -c 'until [ -S /var/run/docker.sock ]; do sleep 1; done' && echo docker_ready",
    ),
];

/// Returns `(progress message, shell command)` pairs in execution order for the given distro.
/// Unknown distro falls back to Debian steps.
pub fn docker_install_steps(distro: &LinuxDistro) -> &'static [(&'static str, &'static str)] {
    if distro.uses_rpm() {
        ROCKY_STEPS
    } else {
        DEBIAN_STEPS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn debian_cmds() -> Vec<&'static str> {
        docker_install_steps(&LinuxDistro::Debian)
            .iter()
            .map(|(_, c)| *c)
            .collect()
    }

    fn rocky_cmds(distro: LinuxDistro) -> Vec<&'static str> {
        docker_install_steps(&distro)
            .iter()
            .map(|(_, c)| *c)
            .collect()
    }

    // --- Debian ---

    #[test]
    fn apt_update_precedes_extrepo_install() {
        let c = debian_cmds();
        let update = c.iter().position(|x| x.contains("apt update")).unwrap();
        let extrepo = c
            .iter()
            .position(|x| x.contains("install") && x.contains("extrepo"))
            .unwrap();
        assert!(update < extrepo, "{:?}", c);
    }

    #[test]
    fn apt_update_again_after_enabling_repo() {
        let c = debian_cmds();
        let enable = c.iter().position(|x| x.contains("extrepo enable")).unwrap();
        let docker = c
            .iter()
            .position(|x| x.contains("install -y docker-ce"))
            .unwrap();
        assert!(c[enable + 1..docker]
            .iter()
            .any(|x| x.contains("apt update")));
    }

    #[test]
    fn debian_services_started_last() {
        let c = debian_cmds();
        assert!(c.last().unwrap().contains("systemctl start"));
    }

    // --- Rocky ---

    #[test]
    fn rocky_steps_use_dnf() {
        for distro in [LinuxDistro::Rocky9, LinuxDistro::Rocky10] {
            let c = rocky_cmds(distro);
            for cmd in &c {
                assert!(
                    cmd.contains("dnf")
                        || cmd.contains("rpm")
                        || cmd.contains("systemctl")
                        || cmd.contains("timeout")
                        || cmd.contains("bash")
                        || cmd.contains("mkdir")
                        || cmd.contains("grep")
                        || cmd.contains("printf"),
                    "unexpected command in Rocky steps: {}",
                    cmd
                );
            }
        }
    }

    #[test]
    fn rocky_steps_no_extrepo() {
        for distro in [LinuxDistro::Rocky9, LinuxDistro::Rocky10] {
            let c = rocky_cmds(distro);
            assert!(
                !c.iter().any(|x| x.contains("extrepo")),
                "Rocky steps must not use extrepo"
            );
        }
    }

    #[test]
    fn rocky_socket_wait_is_last() {
        for distro in [LinuxDistro::Rocky9, LinuxDistro::Rocky10] {
            let c = rocky_cmds(distro);
            assert!(
                c.last().unwrap().contains("docker.sock"),
                "last Rocky step must wait for docker socket"
            );
        }
    }

    #[test]
    fn rocky_socket_unit_enabled() {
        for distro in [LinuxDistro::Rocky9, LinuxDistro::Rocky10] {
            let c = rocky_cmds(distro);
            assert!(
                c.iter().any(|x| x.contains("docker.socket")),
                "Rocky steps must enable/start docker.socket"
            );
        }
    }

    #[test]
    fn unknown_distro_falls_back_to_debian() {
        let unknown = docker_install_steps(&LinuxDistro::Unknown);
        let debian = docker_install_steps(&LinuxDistro::Debian);
        assert_eq!(unknown, debian);
    }
}
