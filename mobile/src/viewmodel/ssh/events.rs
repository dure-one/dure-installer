//! SSH actor events

#[cfg(not(target_arch = "wasm32"))]
use crate::config::DockerContainerConfig;
use crate::{dure_debug, dure_error, dure_info, dure_warn};

/// Drawer events for SSH operations
#[derive(Debug, Clone)]
pub enum DrawerEvent {
    #[doc(hidden)]
    _Placeholder,
}

#[derive(Debug, Clone)]
pub struct SshHostInfo {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
}

#[derive(Debug, Clone)]
pub struct DockerContainer {
    pub name: String,
    pub image: String,
    pub status: String,
}

/// Operation log entry
#[derive(Debug, Clone)]
pub struct OperationLog {
    pub id: i64,
    pub project_id: String,
    pub operation_type: String,
    pub status: String,
    pub started_at: i64,
    pub completed_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum SshEvent {
    // Host Events
    HostAdded {
        name: String,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },
    HostDeleted {
        name: String,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },
    HostsListed {
        hosts: Vec<SshHostInfo>,
    },
    ConnectionTested {
        name: String,
        success: bool,
        latency_ms: Option<u64>,
    },
    HostInitialized {
        name: String,
        success: bool,
    },

    // Docker Events
    DockerImagePulled {
        host_name: String,
        image: String,
    },
    DockerContainerStarted {
        host_name: String,
        container_name: String,
    },
    DockerContainerStopped {
        host_name: String,
        container_name: String,
    },
    DockerContainersListed {
        host_name: String,
        containers: Vec<DockerContainer>,
    },

    // Port Events
    PortOpened {
        host_name: String,
        port: u16,
        protocol: String,
    },
    PortClosed {
        host_name: String,
        port: u16,
        protocol: String,
    },
    PortsListed {
        host_name: String,
        open_ports: Vec<(u16, String)>,
    },

    // Docker Lifecycle Events
    DockerDaemonInstallRequired {
        host_name: String,
    },
    DockerDaemonInstalled {
        host_name: String,
    },
    DockerImageInstalled {
        host_name: String,
        container_name: String,
    },
    DockerContainerRemoved {
        host_name: String,
        container_name: String,
    },
    #[cfg(not(target_arch = "wasm32"))]
    DockerContainersListedNew {
        host_name: String,
        containers: Vec<DockerContainerConfig>,
    },

    // Ansible and Dure-WSS events removed (no longer supported)

    // Service Management Events
    LinuxStatusRetrieved {
        name: String,
        uptime: String,
        external_ip: String,
        load_average: String,
        memory_usage: String,
        disk_usage: String,
        top_processes: Vec<String>,
    },

    DockerInstalled {
        name: String,
    },
    DockerStatusRetrieved {
        name: String,
        installed: bool,
        running: bool,
    },
    DockerUninstalled {
        name: String,
    },

    // Ansible and WSS status events removed
    /// Host health check completed (TCP port check result)
    HostHealthChecked {
        name: String,
        is_alive: bool,
        latency_ms: Option<u64>,
    },

    /// Docker image inspection completed
    DockerImageInspected {
        image: String,
        tag: String,
        exposed_ports: Vec<u16>,
        env_vars: Vec<(String, String)>,
    },

    /// Docker containers removed (batch operation)
    DockerContainersRemoved {
        host_name: String,
        removed: Vec<String>,          // successfully removed
        failed: Vec<(String, String)>, // (container_name, error_message)
    },

    ServiceError {
        name: String,
        service: String,
        operation: String,
        error: String,
    },

    // Progress & Errors
    Progress {
        operation: String,
        progress: f32,
        status: String,
    },
    Error {
        operation: String,
        error: String,
    },

    // Operation events
    /// Refresh completed with status of all components
    RefreshCompleted {
        host: String,
        ssh_connected: bool,
        host_installed: bool,
        docker_installed: bool,
        dure_installed: bool,
        // Cache results
        ssh_error: Option<String>,
        host_missing_packages: Option<Vec<String>>,
        docker_version: Option<String>,
        dure_running: Option<bool>,
        dure_services: Option<Vec<String>>,
        // Raw drawer tab contents
        host_status_raw: Option<String>,
        docker_ps_raw: Option<String>,
        dure_containers: Vec<crate::calc::dure_mycart::DureContainer>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// SSH connection check completed
    SshCheckCompleted {
        host: String,
        connected: bool,
        error: Option<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Host packages check completed
    HostCheckCompleted {
        host: String,
        installed: bool,
        missing_packages: Vec<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Host packages installation completed
    HostInstallCompleted {
        host: String,
        success: bool,
        error: Option<String>,
    },

    /// Docker check completed
    DockerCheckCompleted {
        host: String,
        installed: bool,
        version: Option<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Docker installation completed
    DockerInstallCompleted {
        host: String,
        success: bool,
        error: Option<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Docker removal completed
    DockerRemoveCompleted {
        host: String,
        success: bool,
        error: Option<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Dure check completed
    DureCheckCompleted {
        host: String,
        installed: bool,
        running: bool,
        services: Vec<String>,
        containers: Vec<crate::calc::dure_mycart::DureContainer>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Dure installation completed
    DureInstallCompleted {
        host: String,
        success: bool,
        error: Option<String>,
        progress: Vec<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
        site_address: Option<String>,
        admin_email: Option<String>,
        admin_password: Option<String>,
    },

    /// Dure removal completed
    DureRemoveCompleted {
        host: String,
        success: bool,
        error: Option<String>,
        focus_tab: Option<crate::viewmodel::ssh::drawer_types::DrawerTab>,
    },

    /// Operation failed with error details
    OperationFailed {
        host: String,
        operation: String,
        error: String,
    },

    /// Host status raw output retrieved
    HostStatusRetrieved {
        host: String,
        raw_output: String,
    },

    /// Docker status raw output retrieved
    DockerStatusRawRetrieved {
        host: String,
        raw_output: String,
    },

    /// Dure compose logs retrieved
    DureComposeLogsRetrieved {
        host: String,
        logs: String,
    },

    /// Dure container logs retrieved (per-container)
    DureContainerLogsRetrieved {
        host: String,
        container_logs: std::collections::HashMap<String, Vec<String>>,
    },

    /// A longer tail of one container's log (merged into the held lines by the UI)
    DureContainerLogsChunk {
        host: String,
        container: String,
        logs: Vec<String>,
    },

    /// Drawer event passthrough
    Drawer(DrawerEvent),

    // Operation Logging Events
    /// Operation logs retrieved
    OperationLogsRetrieved {
        host: String,
        logs: Vec<OperationLog>,
    },

    // SSH Tunnel Events
    /// Tunnel enabled successfully
    TunnelEnabled {
        host: String,
        local_port: u16,
        remote_host: String,
        remote_port: u16,
    },
    /// Tunnel disabled successfully
    TunnelDisabled {
        host: String,
    },
    /// Tunnel status changed
    TunnelStatusChanged {
        host: String,
        status: TunnelStatus,
    },
    /// Tunnel operation failed
    TunnelError {
        host: String,
        error: String,
    },
}

/// SSH tunnel status
#[derive(Debug, Clone, PartialEq)]
pub enum TunnelStatus {
    /// Tunnel is active and accepting connections
    Active,
    /// Tunnel is inactive
    Inactive,
    /// Tunnel encountered an error
    Error(String),
}
