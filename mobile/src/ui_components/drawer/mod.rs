//! Shared drawer components for Platform, SSH, and future tabs

mod log_window;
mod logs_renderer;
mod operations_renderer;
mod single_line;
mod status_utils;
mod tab_bar;
mod tab_salt;

pub use logs_renderer::{
    finish_log_fetch, log_view_key, show_log_body, show_text_body, LogsRenderer,
};
pub use log_window::LogRequest;
pub use operations_renderer::OperationsRenderer;
pub use single_line::single_line;
pub use status_utils::{format_elapsed, staleness_color, StatusLine};
pub use tab_bar::{DrawerTabTrait, TabBar};
pub use tab_salt::drawer_tab_salt;
