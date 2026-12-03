// internet <-- api --> <-- calc --> ui

pub mod ehttp_cache;

// Desktop-only (X11 desktop environment detection)
#[cfg(not(target_arch = "wasm32"))]
pub mod desktop;

// Platform-independent HTTP APIs
pub mod cloudflare;
pub mod gcp;
pub mod github;
pub mod mycart;
pub mod mycart_auth;
pub mod ns_duckdns;
pub mod ns_gcp;
pub mod ns_porkbun;
