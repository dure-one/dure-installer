use crate::ui_dlg::dns_wizard::CdnMode;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct DnsRecordDisplay {
    pub name: String,
    pub record_type: String,
    pub value: String,
    #[serde(default)]
    pub proxied: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SettingsCheckResult {
    pub checked_at: i64,
    pub records_valid: bool,
    pub missing_records: Vec<String>,
    pub error: Option<String>,
    #[serde(default)]
    pub fetched_records: Vec<DnsRecordDisplay>,
}

pub struct DnsSettingsDialog {
    pub open: bool,
    pub result: Option<(SettingsCheckResult, Vec<String>)>,
    pub domain: Option<String>,
    pub has_oauth_token: bool,
    pub vm_ip: Option<String>,
    pub operation_log: Vec<String>,
    pub cdn_mode: Option<CdnMode>,
    pub last_cdn_mode: Option<CdnMode>,
    pub dns_verified: Option<bool>,
}

impl Default for DnsSettingsDialog {
    fn default() -> Self {
        Self {
            open: false,
            result: None,
            domain: None,
            has_oauth_token: false,
            vm_ip: None,
            operation_log: Vec::new(),
            cdn_mode: Some(CdnMode::BareHost),
            last_cdn_mode: None,
            dns_verified: None,
        }
    }
}

impl DnsSettingsDialog {
    pub fn cdn_mode(&self) -> CdnMode {
        self.cdn_mode.unwrap_or(CdnMode::BareHost)
    }
}

pub enum DnsSettingsAction {
    Authenticate { domain: String },
    SetupDns,
    Close,
    None,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dialog_cdn_mode_defaults_bare_host() {
        let dialog = DnsSettingsDialog::default();
        assert_eq!(dialog.cdn_mode(), CdnMode::BareHost);
    }

    #[test]
    fn test_dialog_cdn_mode_accessor_returns_set_mode() {
        let mut dialog = DnsSettingsDialog::default();
        dialog.cdn_mode = Some(CdnMode::BehindCdn);
        assert_eq!(dialog.cdn_mode(), CdnMode::BehindCdn);
    }

    #[test]
    fn test_dialog_mode_change_resets_dns_verified() {
        let mut dialog = DnsSettingsDialog::default();
        dialog.dns_verified = Some(true);
        dialog.last_cdn_mode = Some(CdnMode::BareHost);

        // Simulate mode change
        dialog.cdn_mode = Some(CdnMode::BehindCdn);
        if dialog.last_cdn_mode != dialog.cdn_mode {
            dialog.last_cdn_mode = dialog.cdn_mode;
            dialog.dns_verified = None;
        }

        assert_eq!(dialog.dns_verified, None);
        assert_eq!(dialog.last_cdn_mode, Some(CdnMode::BehindCdn));
    }

    #[test]
    fn test_dialog_no_reset_when_mode_unchanged() {
        let mut dialog = DnsSettingsDialog::default();
        dialog.dns_verified = Some(true);
        dialog.last_cdn_mode = Some(CdnMode::BareHost);
        dialog.cdn_mode = Some(CdnMode::BareHost);

        // Simulate the reset check — should NOT reset
        if dialog.last_cdn_mode != dialog.cdn_mode {
            dialog.last_cdn_mode = dialog.cdn_mode;
            dialog.dns_verified = None;
        }

        assert_eq!(dialog.dns_verified, Some(true));
    }
}
