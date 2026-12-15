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
    pub records_auto_detected: bool,
    /// Pre-computed TXT record content for linked seller info (e.g. "dure-biz-kr=<z85>")
    pub biz_txt: Option<String>,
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
            cdn_mode: Some(CdnMode::BehindCdn),
            last_cdn_mode: None,
            dns_verified: None,
            records_auto_detected: false,
            biz_txt: None,
        }
    }
}

impl DnsSettingsDialog {
    pub fn cdn_mode(&self) -> CdnMode {
        self.cdn_mode.unwrap_or(CdnMode::BehindCdn)
    }
}

pub fn detect_cdn_mode_from_records(records: &[DnsRecordDisplay]) -> CdnMode {
    let has_srv = records.iter().any(|r| r.record_type == "SRV");
    let any_proxied = records.iter().any(|r| r.proxied);
    if has_srv {
        CdnMode::BareHost
    } else if any_proxied {
        CdnMode::BehindCdn
    } else {
        CdnMode::BehindCdn
    }
}

pub fn records_match_mode(records: &[DnsRecordDisplay], mode: CdnMode) -> bool {
    let detected = detect_cdn_mode_from_records(records);
    detected == mode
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
    fn test_dialog_cdn_mode_defaults_behind_cdn() {
        let dialog = DnsSettingsDialog::default();
        assert_eq!(dialog.cdn_mode(), CdnMode::BehindCdn);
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

        if dialog.last_cdn_mode != dialog.cdn_mode {
            dialog.last_cdn_mode = dialog.cdn_mode;
            dialog.dns_verified = None;
        }

        assert_eq!(dialog.dns_verified, Some(true));
    }

    #[test]
    fn test_detect_cdn_mode_proxied_a_records() {
        let records = vec![DnsRecordDisplay {
            name: "example.com".into(),
            record_type: "A".into(),
            value: "1.2.3.4".into(),
            proxied: true,
        }];
        assert_eq!(detect_cdn_mode_from_records(&records), CdnMode::BehindCdn);
    }

    #[test]
    fn test_detect_cdn_mode_srv_records() {
        let records = vec![DnsRecordDisplay {
            name: "_xmpp-client".into(),
            record_type: "SRV".into(),
            value: "5 5222 xmpp.example.com".into(),
            proxied: false,
        }];
        assert_eq!(detect_cdn_mode_from_records(&records), CdnMode::BareHost);
    }

    #[test]
    fn test_records_match_mode_behind_cdn() {
        let records = vec![DnsRecordDisplay {
            name: "example.com".into(),
            record_type: "A".into(),
            value: "1.2.3.4".into(),
            proxied: true,
        }];
        assert!(records_match_mode(&records, CdnMode::BehindCdn));
        assert!(!records_match_mode(&records, CdnMode::BareHost));
    }
}
