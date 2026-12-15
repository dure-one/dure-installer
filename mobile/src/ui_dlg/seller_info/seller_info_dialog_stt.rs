use crate::config::SellerInfoConfig;

#[derive(Default)]
pub struct SellerInfoDialog {
    pub open: bool,
    pub edit_id: Option<String>, // None = Add mode
    // Form fields
    pub business_name: String,
    pub representative: String,
    pub business_phone: String,
    pub business_registration_no: String,
    pub business_address: String,
    pub remote_sales_reg_no: String,
    pub business_email: String,
    // Domain selector: list of available domain names, index of selected
    pub available_domains: Vec<String>,
    pub selected_domain_idx: Option<usize>,
    // Validation error shown inline
    pub error: Option<String>,
}

pub enum SellerInfoAction {
    /// Save succeeded. `domain` is the selected domain name (if any).
    Save {
        config: SellerInfoConfig,
        domain: Option<String>,
    },
    Cancel,
    None,
}

impl SellerInfoDialog {
    pub fn open_add(&mut self, available_domains: Vec<String>) {
        *self = Self::default();
        self.open = true;
        self.available_domains = available_domains;
    }

    pub fn open_edit(
        &mut self,
        seller: &SellerInfoConfig,
        available_domains: Vec<String>,
        linked_domain: Option<&str>,
    ) {
        self.open = true;
        self.edit_id = Some(seller.id.clone());
        self.business_name = seller.business_name.clone();
        self.representative = seller.representative.clone();
        self.business_phone = seller.business_phone.clone();
        self.business_registration_no = seller.business_registration_no.clone();
        self.business_address = seller.business_address.clone();
        self.remote_sales_reg_no = seller.remote_sales_reg_no.clone();
        self.business_email = seller.business_email.clone();
        self.available_domains = available_domains.clone();
        self.selected_domain_idx =
            linked_domain.and_then(|d| available_domains.iter().position(|s| s == d));
        self.error = None;
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }
}
