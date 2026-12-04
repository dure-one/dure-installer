pub mod about;
pub mod about_stt;
pub mod clipboard_popup;
pub mod profile_debugger;
pub mod profile_debugger_stt;
pub mod dns;
pub mod domain;
pub mod mycart;
pub mod mycart_crontab;
pub mod platform;
pub mod profile_create;
pub mod profile_create_stt;
pub mod profile_delete;
pub mod profile_delete_stt;
pub mod profile_login;
pub mod profile_login_stt;
pub mod settings;
pub mod settings_stt;
pub mod site;
pub mod ssh;
pub mod uninstall_confirm;
pub mod uninstall_confirm_stt;
pub mod update;
pub mod update_stt;
// pub mod window;

#[cfg(not(target_arch = "wasm32"))]
pub mod platform_gcp;

#[cfg(not(target_arch = "wasm32"))]
pub mod dns_wizard;

pub use about_stt::*;
pub use profile_debugger_stt::*;
pub use profile_create_stt::*;
pub use profile_delete_stt::*;
pub use profile_login_stt::*;
pub use settings_stt::*;
pub use uninstall_confirm_stt::*;
pub use update_stt::*;
