//! Desktop entry point for Dure
//!
//! Mode selection logic:
//! - `--gui` flag: Runs GUI mode
//! - `--tray` flag: Runs tray mode
//! - `--silent` flag: Performs silent installation and exits (desktop only)
//! - `--uninstall` flag: Performs uninstallation and exits (desktop only)
//! - Terminal detected: Runs CLI mode
//! - Default (double-click): Runs tray mode
//!
//! Logging options:
//! - `--log [FILE]`: Enable file logging (defaults to dure.log if FILE not specified)

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![cfg(not(target_os = "android"))]

// On WASM the lib entry point (wasm_start) is used; provide a no-op main so the
// bin target still compiles.
#[cfg(target_arch = "wasm32")]
fn main() {
    dure::main_wasm::wasm_start();
}

#[cfg(not(target_arch = "wasm32"))]
use anyhow::Result;
#[cfg(not(target_arch = "wasm32"))]
// Logging provided by standard log crate
#[cfg(all(not(target_arch = "wasm32"), feature = "gui"))]
use dure::dure::DureApp;
use dure::{dure_error, dure_info};
#[cfg(not(feature = "gui"))]
use dure::dure_warn;
#[cfg(not(target_arch = "wasm32"))]
use std::io::IsTerminal;

// Default theme constant for startup (profile settings will override after login)
#[cfg(all(not(target_arch = "wasm32"), feature = "gui"))]
const THEME_DEFAULT: &str = include_str!("../resources/material-theme.json");

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<()> {
    // Parse command-line arguments FIRST to check for explicit mode flags and log configuration
    let args: Vec<String> = std::env::args().collect();

    // Check for --log argument
    let log_file = {
        let mut log_file_opt: Option<String> = None;
        let mut i = 0;
        while i < args.len() {
            if args[i] == "--log" {
                // Check if there's a value after --log
                if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    log_file_opt = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    // --log flag present but no value, use default
                    log_file_opt = Some("dure.log".to_string());
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        log_file_opt
    };

    // Initialize logger - conditional based on --log flag
    if let Some(log_path) = &log_file {
        // File-based logging with env_logger (no UI logs)
        let log_path = if log_path.is_empty() {
            "dure.log"
        } else {
            log_path.as_str()
        };

        let target = Box::new(
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_path)
                .unwrap_or_else(|e| {
                    eprintln!("Failed to open log file '{}': {}", log_path, e);
                    std::process::exit(1);
                }),
        );

        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
            .format(|buf, record| {
                use std::io::Write;
                writeln!(
                    buf,
                    "{} [{}] {}",
                    chrono::Local::now().format("%Y%m%dT%H%M%S"),
                    record.level(),
                    record.args()
                )
            })
            .target(env_logger::Target::Pipe(target))
            .init();

        dure_info!(
            "Dure v{} starting with file logging",
            env!("CARGO_PKG_VERSION")
        );
    } else {
        // Combined logger for UI + stdout (in-app log viewer)
        // Try to load log level from settings, default to INFO
        let log_level = if let Ok(config_dir) = dure::get_profiles_base_dir() {
            // Look for default profile settings
            let default_profile = config_dir.join("default").join("settings.yml");
            if default_profile.exists() {
                if let Ok(content) = std::fs::read_to_string(&default_profile) {
                    if let Ok(settings) = serde_yaml::from_str::<dure::Settings>(&content) {
                        settings.log_level.to_uppercase()
                    } else {
                        "INFO".to_string()
                    }
                } else {
                    "INFO".to_string()
                }
            } else {
                "INFO".to_string()
            }
        } else {
            "INFO".to_string()
        };

        let level_filter = match log_level.as_str() {
            "TRACE" => log::LevelFilter::Trace,
            "DEBUG" => log::LevelFilter::Debug,
            "INFO" => log::LevelFilter::Info,
            "WARN" => log::LevelFilter::Warn,
            "ERROR" => log::LevelFilter::Error,
            _ => log::LevelFilter::Info,
        };

        dure::log_capture::init_combined_logger(level_filter);
        dure_info!(
            "Dure {} starting",
            option_env!("DURE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"))
        );
    }

    // NOTE: Config and database are NOT loaded here - they are loaded after profile selection
    // See mobile/src/dure.rs profile login/create handlers for config/DB initialization

    // Verify binary attestation (if not disabled)
    // if !args.iter().any(|arg| arg == "--skip-attestation") {
    //     match std::env::current_exe() {
    //         Ok(exe_path) => {
    //             dure_info!("Verifying binary attestation for: {}", exe_path.display());
    //             match dure::attestation::verify_current_binary(
    //                 exe_path.to_str().unwrap_or(""),
    //                 "dure-one",  // TODO: Replace with actual org name
    //                 "dure",
    //             ) {
    //                 Ok(result) => {
    //                     dure_info!(" Binary attestation verified successfully");
    //                     dure_info!("  Digest: {}", result.digest);
    //                     dure_info!("  Repository: {}", result.repository);
    //                     dure_info!("  Attestations: {}", result.attestation_count);
    //                 }
    //                 Err(e) => {
    //                     dure_warn!(" Binary attestation verification failed: {}", e);
    //                     dure_warn!("  This may indicate the binary was not released through official channels");
    //                     // Continue execution but log the warning
    //                 }
    //             }
    //         }
    //         Err(e) => {
    //             dure_warn!("Failed to get current executable path: {}", e);
    //         }
    //     }
    // }

    // Initialize i18n EARLY (before any mode starts)
    if let Err(e) = dure::i18n::init_i18n("Auto") {
        dure_error!("Failed to initialize i18n: {}", e);
    }

    // Initialize global tray event handlers (one-time setup)
    #[cfg(all(
        feature = "tray-icon",
        not(any(target_os = "android", target_arch = "wasm32")),
        not(target_os = "openbsd")
    ))]
    dure::tray::init_tray_event_handlers();

    let force_gui = args.iter().any(|arg| arg == "--gui");
    let force_tray = args.iter().any(|arg| arg == "--tray");
    let silent_install = args.iter().any(|arg| arg == "--silent");
    let uninstall = args.iter().any(|arg| arg == "--uninstall");

    // Check if CLI arguments are provided (profile, platform, dns, ssh, etc.)
    // Note: Use --gui to launch graphical interface
    let has_cli_command =
        args.len() > 1 && !force_gui && !force_tray && !silent_install && !uninstall;

    // Handle uninstall mode (desktop only)
    if uninstall {
        dure_info!("Uninstall mode not implemented yet");
        println!("Uninstall mode not implemented yet");
        std::process::exit(0);
    }

    // Handle silent install mode (desktop only)
    if silent_install {
        dure_info!("Silent install mode not implemented yet");
        println!("Silent install mode not implemented yet");
        std::process::exit(0);
    }

    if has_cli_command {
        // CLI mode (arguments provided)
        dure_info!("Running in CLI mode (arguments detected)");
        #[cfg(not(target_arch = "wasm32"))]
        dure::cli::run_cli_mode()?;
    } else if force_gui {
        #[cfg(feature = "gui")]
        {
            // GUI mode (explicitly requested via --gui flag)
            dure_info!("Running in GUI mode (--gui flag)");

            // Note: Console window remains visible on Windows

            run_gui_mode()?;
        }
        #[cfg(not(feature = "gui"))]
        {
            eprintln!("Error: GUI support not compiled in this build.");
            eprintln!("Rebuild with: cargo build --features gui");
            std::process::exit(1);
        }
    } else if force_tray {
        #[cfg(all(
            feature = "tray-icon",
            not(any(target_os = "android", target_arch = "wasm32")),
            not(target_os = "openbsd")
        ))]
        {
            // Tray mode (explicitly requested via --tray flag)
            dure_info!("Running in tray mode (--tray flag)");

            // Note: Console window remains visible on Windows

            // Start tray mode on separate thread
            dure_info!("*** Starting tray mode on separate thread ***");
            let tray_handle = dure::tray::run_tray_mode()?;

            // Wait for tray actions
            loop {
                dure_info!("*** Waiting for tray action ***");
                match tray_handle.recv_action() {
                    Some(dure::tray::TrayExitAction::Quit) => {
                        dure_info!("*** Received Quit action, exiting application ***");
                        break;
                    }
                    Some(dure::tray::TrayExitAction::OpenGui) => {
                        dure_info!("*** Received OpenGui action, opening GUI window ***");
                        dure_info!("*** (Tray will continue running in background) ***");
                        run_gui_mode()?;
                        dure_info!("*** GUI closed ***");
                    }
                    None => {
                        dure_warn!("*** Tray thread ended unexpectedly ***");
                        break;
                    }
                }
            }

            dure_info!("*** Joining tray thread ***");
            tray_handle.join()?;
        }
        #[cfg(all(feature = "gui", target_os = "openbsd"))]
        {
            // Tray mode not available on OpenBSD - run GUI mode instead
            dure_info!("Tray mode not available on OpenBSD (--tray flag), running GUI mode");
            run_gui_mode()?;
        }
        #[cfg(all(not(feature = "tray-icon"), not(target_os = "openbsd")))]
        {
            eprintln!("Error: Tray support not compiled in this build.");
            eprintln!("Rebuild with: cargo build --features tray-icon");
            std::process::exit(1);
        }
    } else if std::io::stdout().is_terminal() {
        // Terminal mode - run CLI interface
        dure_info!("Running in CLI mode (terminal detected)");

        #[cfg(not(target_arch = "wasm32"))]
        dure::cli::run_cli_mode()?;
    } else {
        #[cfg(all(
            feature = "tray-icon",
            not(any(target_os = "android", target_arch = "wasm32")),
            not(target_os = "openbsd")
        ))]
        {
            // Tray mode (default for double-click on Windows - no terminal, no flags)
            dure_info!("Running in tray mode (default - no terminal detected)");

            // Note: Console window remains visible on Windows

            // Start tray mode on separate thread
            dure_info!("*** Starting tray mode on separate thread ***");
            let tray_handle = dure::tray::run_tray_mode()?;

            // Wait for tray actions
            loop {
                dure_info!("*** Waiting for tray action ***");
                match tray_handle.recv_action() {
                    Some(dure::tray::TrayExitAction::Quit) => {
                        dure_info!("*** Received Quit action, exiting application ***");
                        break;
                    }
                    Some(dure::tray::TrayExitAction::OpenGui) => {
                        dure_info!("*** Received OpenGui action, opening GUI window ***");
                        dure_info!("*** (Tray will continue running in background) ***");
                        run_gui_mode()?;
                        dure_info!("*** GUI closed ***");
                    }
                    None => {
                        dure_warn!("*** Tray thread ended unexpectedly ***");
                        break;
                    }
                }
            }

            dure_info!("*** Joining tray thread ***");
            tray_handle.join()?;
        }
        #[cfg(all(
            feature = "gui",
            not(feature = "tray-icon"),
            not(target_os = "openbsd")
        ))]
        {
            // Tray not available but GUI is - run GUI mode instead
            dure_info!("Tray mode not available (no terminal detected), running GUI mode");
            run_gui_mode()?;
        }
        #[cfg(all(feature = "gui", target_os = "openbsd"))]
        {
            // Tray mode not available on OpenBSD - run GUI mode instead
            dure_info!("Tray mode not available on OpenBSD, running GUI mode");
            run_gui_mode()?;
        }
        #[cfg(not(feature = "gui"))]
        {
            // No terminal, no GUI - fall back to CLI mode
            dure_warn!("No terminal detected and GUI not compiled in - falling back to CLI mode");
            eprintln!("Warning: Running in CLI mode (GUI not available)");
            eprintln!("For GUI support, rebuild with: cargo build --features gui");
            #[cfg(not(target_arch = "wasm32"))]
            dure::cli::run_cli_mode()?;
        }
    }

    Ok(())
}

#[cfg(all(not(target_arch = "wasm32"), feature = "gui"))]
fn show_opengl_instructions() {
    eprintln!("\nUnable to start the Dure graphical interface.");
    eprintln!("The window system or Mesa/OpenGL driver may be unavailable.");
    eprintln!("Install or reinstall a Mesa/OpenGL driver, then restart Dure:");

    #[cfg(target_os = "linux")]
    {
        eprintln!("  Debian/Ubuntu: sudo apt install mesa-utils libgl1-mesa-dri");
        eprintln!("  Fedora/RHEL:   sudo dnf install mesa-dri-drivers mesa-libGL");
        eprintln!("  Arch Linux:    sudo pacman -S mesa mesa-utils");
    }

    #[cfg(target_os = "openbsd")]
    eprintln!("  OpenBSD:       doas pkg_add mesa mesa-demos");

    #[cfg(target_os = "windows")]
    eprintln!("  Windows:       install the latest GPU driver or a Mesa3D OpenGL 2.0+ driver");

    #[cfg(target_os = "macos")]
    eprintln!("  macOS:         install the latest graphics driver and macOS updates");

    #[cfg(any(target_os = "linux", target_os = "openbsd"))]
    eprintln!("Also verify that DISPLAY is set in a graphical X11 login session.");

    eprintln!("On a terminal-only system, run Dure without --gui to use CLI mode.\n");
}

#[cfg(all(not(target_arch = "wasm32"), feature = "gui"))]
fn run_gui_mode() -> Result<()> {
    // eframe may panic before it can return a window initialization error.
    {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic_info| {
            default_hook(panic_info);
            show_opengl_instructions();
        }));
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([dure::ui_components::table_layout::MIN_WINDOW_WIDTH, 300.0])
            .with_title(egui_i18n::tr!("app-title-full"))
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!(
                    "../app/src/main/play_store_512.png"
                ))
                .expect("Failed to load icon"),
            ),
        ..Default::default()
    };

    let result = eframe::run_native(
        egui_i18n::tr!("app-title-full").as_ref(),
        options,
        Box::new(|cc| {
            dure_info!("Creating Dure app instance");

            // Load Material3 theme system
            use egui_material3::theme::{
                load_fonts, load_theme_from_json_str, load_themes, setup_local_fonts_from_bytes,
            };

            // Load default theme at startup (profile settings will override this after login)
            dure_info!("Loading default Material theme (profile settings will apply after login)");

            // Load the default theme from JSON string
            if let Err(e) = load_theme_from_json_str(THEME_DEFAULT) {
                dure_error!("Failed to load default theme: {}", e);
            }

            // Prepare local fonts including Material Symbols (using include_bytes!)
            setup_local_fonts_from_bytes(
                "MaterialSymbolsOutlined",
                include_bytes!("../resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf"),
            );
            setup_local_fonts_from_bytes(
                "NotoSansKr",
                include_bytes!("../resources/noto-sans-kr.ttf"),
            );

            // Install image loaders
            egui_extras::install_image_loaders(&cc.egui_ctx);

            // Load fonts and themes
            load_fonts(&cc.egui_ctx);
            load_themes();

            // Update window background with theme colors
            use egui_material3::theme::update_window_background;
            update_window_background(&cc.egui_ctx);

            Ok(Box::<DureApp>::default())
        }),
    );

    if result.is_err() {
        show_opengl_instructions();
    }

    result.map_err(|error| anyhow::anyhow!("eframe error: {error}"))?;

    Ok(())
}
