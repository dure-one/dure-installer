//! Dure logging infrastructure.
//!
//! Provides custom macros for consistent console and in-app log routing.

// Helper function for routing logs to actor (only available with gui feature)
#[cfg(feature = "gui")]
pub fn log_to_actor(
    host_id: Option<String>,
    level: crate::viewmodel::logs::LogLevel,
    message: String,
) {
    let id_str = host_id.as_deref().unwrap_or("<context>");
    log::trace!(
        "[LOG_ROUTE] Routing log to actor - host_id='{}', level={:?}, msg='{}'",
        id_str,
        level,
        message
    );
    crate::viewmodel::logs::append_log(host_id, level, message);
}

// Non-WASM platforms: use standard log crate
#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! dure_info {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::info!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Info, _msg);
        }
    };
    (depth = $depth:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::info!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Info, _msg);
        }
    };
    (project_id = $project_id:expr, $($arg:tt)*) => {
        {
            log::info!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Info, format!($($arg)*));
        }
    };
    ($($arg:tt)*) => {
        {
            log::info!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Info, format!($($arg)*));
        }
    };
}

#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! dure_trace {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::trace!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Trace, _msg);
        }
    };
    (depth = $depth:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::trace!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Trace, _msg);
        }
    };
    (project_id = $project_id:expr, $($arg:tt)*) => {
        {
            log::trace!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Trace, format!($($arg)*));
        }
    };
    ($($arg:tt)*) => {
        {
            log::trace!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Trace, format!($($arg)*));
        }
    };
}

#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! dure_debug {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::debug!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Debug, _msg);
        }
    };
    (depth = $depth:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::debug!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Debug, _msg);
        }
    };
    (project_id = $project_id:expr, $($arg:tt)*) => {
        {
            log::debug!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Debug, format!($($arg)*));
        }
    };
    ($($arg:tt)*) => {
        {
            log::debug!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Debug, format!($($arg)*));
        }
    };
}

#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! dure_warn {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::warn!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Warn, _msg);
        }
    };
    (depth = $depth:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::warn!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Warn, _msg);
        }
    };
    (project_id = $project_id:expr, $($arg:tt)*) => {
        {
            log::warn!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Warn, format!($($arg)*));
        }
    };
    ($($arg:tt)*) => {
        {
            log::warn!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Warn, format!($($arg)*));
        }
    };
}

#[cfg(not(target_family = "wasm"))]
#[macro_export]
macro_rules! dure_error {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::error!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Error, _msg);
        }
    };
    (depth = $depth:expr, $($arg:tt)*) => {
        {
            let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
            log::error!("{}", _msg);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Error, _msg);
        }
    };
    (project_id = $project_id:expr, $($arg:tt)*) => {
        {
            log::error!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Error, format!($($arg)*));
        }
    };
    ($($arg:tt)*) => {
        {
            log::error!($($arg)*);
            #[cfg(feature = "gui")]
            $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Error, format!($($arg)*));
        }
    };
}

// WASM platform: use web_sys::console
// Macro helper: formats depth indent + message, calls console fn, routes to actor.
// Each `depth = N` arm prepends N*2 spaces to both the console output and the actor message.

#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! dure_info {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::log_1(&format!("[INFO] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Info, _msg);
    }};
    (depth = $depth:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::log_1(&format!("[INFO] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Info, _msg);
    }};
    (project_id = $project_id:expr, $($arg:tt)*) => {{
        web_sys::console::log_1(&format!("[INFO] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Info, format!($($arg)*));
    }};
    ($($arg:tt)*) => {{
        web_sys::console::log_1(&format!("[INFO] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Info, format!($($arg)*));
    }};
}

#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! dure_trace {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::debug_1(&format!("[TRACE] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Trace, _msg);
    }};
    (depth = $depth:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::debug_1(&format!("[TRACE] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Trace, _msg);
    }};
    (project_id = $project_id:expr, $($arg:tt)*) => {{
        web_sys::console::debug_1(&format!("[TRACE] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Trace, format!($($arg)*));
    }};
    ($($arg:tt)*) => {{
        web_sys::console::debug_1(&format!("[TRACE] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Trace, format!($($arg)*));
    }};
}

#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! dure_debug {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::debug_1(&format!("[DEBUG] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Debug, _msg);
    }};
    (depth = $depth:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::debug_1(&format!("[DEBUG] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Debug, _msg);
    }};
    (project_id = $project_id:expr, $($arg:tt)*) => {{
        web_sys::console::debug_1(&format!("[DEBUG] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Debug, format!($($arg)*));
    }};
    ($($arg:tt)*) => {{
        web_sys::console::debug_1(&format!("[DEBUG] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Debug, format!($($arg)*));
    }};
}

#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! dure_warn {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::warn_1(&format!("[WARN] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Warn, _msg);
    }};
    (depth = $depth:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::warn_1(&format!("[WARN] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Warn, _msg);
    }};
    (project_id = $project_id:expr, $($arg:tt)*) => {{
        web_sys::console::warn_1(&format!("[WARN] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Warn, format!($($arg)*));
    }};
    ($($arg:tt)*) => {{
        web_sys::console::warn_1(&format!("[WARN] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Warn, format!($($arg)*));
    }};
}

#[cfg(target_family = "wasm")]
#[macro_export]
macro_rules! dure_error {
    (depth = $depth:expr, project_id = $project_id:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::error_1(&format!("[ERROR] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Error, _msg);
    }};
    (depth = $depth:expr, $($arg:tt)*) => {{
        let _msg = format!("{}{}", "  ".repeat($depth as usize), format!($($arg)*));
        web_sys::console::error_1(&format!("[ERROR] {}", _msg).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Error, _msg);
    }};
    (project_id = $project_id:expr, $($arg:tt)*) => {{
        web_sys::console::error_1(&format!("[ERROR] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(Some($project_id.to_string()), $crate::viewmodel::logs::LogLevel::Error, format!($($arg)*));
    }};
    ($($arg:tt)*) => {{
        web_sys::console::error_1(&format!("[ERROR] {}", format!($($arg)*)).into());
        #[cfg(feature = "gui")]
        $crate::logging::log_to_actor(None, $crate::viewmodel::logs::LogLevel::Error, format!($($arg)*));
    }};
}
