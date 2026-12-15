use crate::calc::env_parser::EnvField;

#[derive(Default)]
pub struct InstallEnvDialog {
    pub open: bool,
    pub site_address: String,
    // Selectors populated from AppConfig on open
    pub available_domains: Vec<String>,
    pub selected_domain_idx: Option<usize>,
    pub available_sellers: Vec<(String, String)>, // (id, display_name)
    pub selected_seller_idx: Option<usize>,
    // Env fields parsed from .env.example (or empty if not yet fetched)
    pub env_fields: Vec<EnvField>,
    pub applying: bool,
    pub error: Option<String>,
    pub success: bool,
}

pub enum InstallEnvAction {
    Apply {
        site_address: String,
        env_content: String,
    },
    Cancel,
    None,
}

impl InstallEnvDialog {
    pub fn open(
        &mut self,
        site_address: String,
        available_domains: Vec<String>,
        available_sellers: Vec<(String, String)>,
        env_fields: Vec<EnvField>,
    ) {
        *self = Self::default();
        self.open = true;
        self.site_address = site_address;
        self.available_domains = available_domains;
        self.available_sellers = available_sellers;
        self.env_fields = env_fields;
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }
}
