//! Tab modules for the main application UI

// Infrastructure management tabs (active on all platforms)
pub mod dns; // New DNS tab with Cloudflare OAuth
pub mod dns_drawer; // DNS drawer with tabs
pub mod mycart; // Mycart admin management
pub mod mycart_drawer; // Mycart drawer with Status/Logs tabs
pub mod platform;
pub mod platform_drawer;
pub mod seller_info; // Seller/business identity management
pub mod ssh;
pub mod ssh_drawer;

// E-commerce tabs (disabled)
// pub mod channel;
// pub mod client;
// pub mod dm;
// pub mod email;
// pub mod members;
// pub mod orders;
// pub mod products;
// pub mod roles;

/// Enum representing all available tabs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum Tab {
    Platform,
    SellerInfo,
    Dns,
    Ssh,
    Mycart,
}

impl Tab {
    pub fn name(&self) -> &'static str {
        match self {
            Tab::Platform => "Platform",
            Tab::SellerInfo => "Seller Info",
            Tab::Dns => "DNS",
            Tab::Ssh => "SSH",
            Tab::Mycart => "Dure-Mycart",
        }
    }

    pub fn all() -> Vec<Tab> {
        vec![
            Tab::Platform,
            Tab::SellerInfo,
            Tab::Dns,
            Tab::Ssh,
            Tab::Mycart,
        ]
    }
}
