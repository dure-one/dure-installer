//! Ordered shell steps for installing Docker on a Debian host.

/// `(progress message, shell command)` in execution order.
///
/// `apt update` runs first so stale package indexes (404s on fresh images)
/// cannot break the `extrepo` install, and again after enabling the docker repo.
pub fn docker_install_steps() -> &'static [(&'static str, &'static str)] {
    &[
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
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmds() -> Vec<&'static str> {
        docker_install_steps().iter().map(|(_, c)| *c).collect()
    }

    #[test]
    fn apt_update_precedes_extrepo_install() {
        let c = cmds();
        let update = c.iter().position(|x| x.contains("apt update")).unwrap();
        let extrepo = c
            .iter()
            .position(|x| x.contains("install") && x.contains("extrepo"))
            .unwrap();
        assert!(update < extrepo, "{:?}", c);
    }

    #[test]
    fn apt_update_again_after_enabling_repo() {
        let c = cmds();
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
    fn services_started_last() {
        let c = cmds();
        assert!(c.last().unwrap().contains("systemctl start"));
    }
}
