use crate::ui_dlg::settings_stt::*;
use crate::Settings;
use eframe::egui;
use egui_i18n::tr;
use egui_material3::{
    dialog, get_global_theme, MaterialCheckbox, MaterialSelect, Segment, SegmentedButton, ThemeMode,
};
use sys_locale::get_locale;

impl DlgSettings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.save_clicked = false;
        self.theme_to_apply = None;
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    fn detect_system_language() -> String {
        match get_locale().as_deref() {
            Some("ko_KR") | Some("ko-KR") | Some("ko") => "ko-KR".to_string(),
            Some("en_US") | Some("en-US") | Some("en_GB") | Some("en-GB") | Some("en") | _ => {
                "en-US".to_string()
            }
        }
    }

    fn theme_mode_to_string(mode: ThemeMode) -> String {
        match mode {
            ThemeMode::Light => "Light".to_string(),
            ThemeMode::Dark => "Dark".to_string(),
            ThemeMode::Auto => "Auto".to_string(),
        }
    }

    fn string_to_theme_mode(s: &str) -> ThemeMode {
        match s {
            "Light" => ThemeMode::Light,
            "Dark" => ThemeMode::Dark,
            _ => ThemeMode::Auto,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, settings: &mut Settings) {
        if !self.open {
            return;
        }

        self.save_clicked = false;
        self.theme_to_apply = None;

        let window_width = ctx.viewport_rect().width();
        let window_height = ctx.viewport_rect().height();

        dialog("settings_dialog", &tr!("settings"), &mut self.open)
            .min_width(350.0)
            .max_width(window_width - 120.0)
            .max_height(window_height - 120.0)
            .scrollable(true)
            .content(|ui, _open| {
                egui::ScrollArea::horizontal()
                    .id_salt("settings_hscroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.heading(tr!("settings"));
                        ui.add_space(8.0);

                        // Language
                        let mut lang_idx: Option<usize> = Some(match settings.language.as_str() {
                            "en-US" => 1,
                            "ko-KR" => 2,
                            _ => 0,
                        });
                        ui.add(
                            MaterialSelect::new(&mut lang_idx)
                                .label(tr!("language"))
                                .option(0, "Auto")
                                .option(1, "English")
                                .option(2, "한국어")
                                .id_salt("lang_select"),
                        );
                        if let Some(idx) = lang_idx {
                            let new_lang = match idx {
                                1 => "en-US",
                                2 => "ko-KR",
                                _ => "Auto",
                            };
                            if new_lang != settings.language {
                                settings.language = new_lang.to_string();
                                let to_apply = if idx == 0 {
                                    Self::detect_system_language()
                                } else {
                                    new_lang.to_string()
                                };
                                egui_i18n::set_language(&to_apply);
                            }
                        }

                        ui.add_space(8.0);

                        // Color Mode
                        let current_mode = get_global_theme()
                            .lock()
                            .map(|t| t.theme_mode)
                            .unwrap_or(ThemeMode::Auto);
                        let mut mode_idx = match current_mode {
                            ThemeMode::Light => 0usize,
                            ThemeMode::Auto => 1,
                            ThemeMode::Dark => 2,
                        };
                        ui.horizontal(|ui| {
                            ui.label(tr!("color-mode"));
                            ui.add(
                                SegmentedButton::single(&mut mode_idx)
                                    .segment(Segment::new(tr!("light-mode")))
                                    .segment(Segment::new(tr!("auto-mode")))
                                    .segment(Segment::new(tr!("dark-mode"))),
                            );
                        });
                        let new_mode = match mode_idx {
                            0 => ThemeMode::Light,
                            2 => ThemeMode::Dark,
                            _ => ThemeMode::Auto,
                        };
                        if new_mode != current_mode {
                            if let Ok(mut theme) = get_global_theme().lock() {
                                theme.theme_mode = new_mode;
                            }
                            settings.theme_mode = Self::theme_mode_to_string(new_mode);
                        }

                        ui.add_space(8.0);

                        // Theme (Material Colors)
                        let mut theme_idx: Option<usize> =
                            Some(match settings.theme_name.as_str() {
                                "leafgreen" => 1,
                                "verysoftblue" => 2,
                                "deepcrimson" => 3,
                                "goldenboy" => 4,
                                "terracotta" => 5,
                                "oceanblue" => 6,
                                _ => 0,
                            });
                        ui.add(
                            MaterialSelect::new(&mut theme_idx)
                                .label(tr!("theme-mode"))
                                .option(0, "Default")
                                .option(1, "Leaf Green")
                                .option(2, "Very Soft Blue")
                                .option(3, "Deep Crimson")
                                .option(4, "Golden Boy")
                                .option(5, "Terracotta")
                                .option(6, "Ocean Blue")
                                .id_salt("theme_select"),
                        );
                        if let Some(idx) = theme_idx {
                            let new_name = match idx {
                                1 => "leafgreen",
                                2 => "verysoftblue",
                                3 => "deepcrimson",
                                4 => "goldenboy",
                                5 => "terracotta",
                                6 => "oceanblue",
                                _ => "default",
                            };
                            if new_name != settings.theme_name {
                                settings.theme_name = new_name.to_string();
                                self.theme_to_apply = Some(new_name.to_string());
                            }
                        }

                        ui.add_space(8.0);

                        // Text Style Override Selector
                        let all_text_styles: Vec<egui::TextStyle> = ui.style().text_styles();
                        let current_override = ui.style().override_text_style.clone();
                        let mut style_idx: Option<usize> = current_override
                            .as_ref()
                            .and_then(|s| all_text_styles.iter().position(|t| t == s));
                        let mut style_select = MaterialSelect::new(&mut style_idx)
                            .label(tr!("text-style"))
                            .placeholder("None")
                            .id_salt("text_style_select");
                        for (i, style) in all_text_styles.iter().enumerate() {
                            style_select = style_select.option(i, style.to_string());
                        }
                        ui.add(style_select);
                        let new_style = style_idx.and_then(|i| all_text_styles.get(i).cloned());
                        ui.ctx()
                            .style_mut(|s| s.override_text_style = new_style.clone());
                        let style_string = new_style.map(|s| s.to_string()).unwrap_or_default();
                        if style_string != settings.override_text_style {
                            settings.override_text_style = style_string;
                        }

                        ui.add_space(8.0);

                        // Show Logs and Log Level
                        use crate::LogLevel;
                        let current_level = LogLevel::from_str(&settings.log_level);
                        let mut level_idx = match current_level {
                            LogLevel::Error => 0usize,
                            LogLevel::Warn => 1,
                            LogLevel::Info => 2,
                            LogLevel::Debug => 3,
                            LogLevel::Trace => 4,
                        };
                        ui.horizontal(|ui| {
                            ui.label(tr!("show-logs"));
                            ui.add(
                                SegmentedButton::single(&mut level_idx)
                                    .segment(Segment::new("ERROR"))
                                    .segment(Segment::new("WARN"))
                                    .segment(Segment::new("INFO"))
                                    .segment(Segment::new("DEBUG"))
                                    .segment(Segment::new("TRACE")),
                            );
                        });
                        let new_level = match level_idx {
                            0 => LogLevel::Error,
                            1 => LogLevel::Warn,
                            2 => LogLevel::Info,
                            3 => LogLevel::Debug,
                            _ => LogLevel::Trace,
                        };
                        let level_changed = new_level != current_level;
                        if level_changed {
                            settings.log_level = new_level.as_str().to_string();
                            #[cfg(not(target_arch = "wasm32"))]
                            crate::log_capture::update_log_level(&settings.log_level);
                        }

                        ui.add_space(4.0);

                        let show_logs_changed = ui
                            .add(MaterialCheckbox::new(&mut settings.show_logs, tr!("show")))
                            .changed();
                        if show_logs_changed {
                            crate::dure_info!(
                                " Show Logs checkbox toggled: show_logs={}",
                                settings.show_logs
                            );
                        }

                        #[cfg(not(target_arch = "wasm32"))]
                        if show_logs_changed || level_changed {
                            crate::log_capture::update_log_settings(
                                settings.show_logs,
                                LogLevel::from_str(&settings.log_level),
                            );
                        }

                        ui.add_space(8.0);
                    });
            })
            .action(tr!("cancel"), || {})
            .primary_action(tr!("ok"), || {
                self.save_clicked = true;
            })
            .show(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dlg_settings_open_close() {
        let mut dlg = DlgSettings::new();
        dlg.open();
        assert!(dlg.open);
        assert!(!dlg.save_clicked);

        dlg.close();
        assert!(!dlg.open);
    }

    #[test]
    fn test_detect_system_language() {
        let lang = DlgSettings::detect_system_language();
        assert!(lang == "en-US" || lang == "ko-KR");
    }

    #[test]
    fn test_theme_mode_to_string() {
        assert_eq!(DlgSettings::theme_mode_to_string(ThemeMode::Light), "Light");
        assert_eq!(DlgSettings::theme_mode_to_string(ThemeMode::Dark), "Dark");
        assert_eq!(DlgSettings::theme_mode_to_string(ThemeMode::Auto), "Auto");
    }

    #[test]
    fn test_string_to_theme_mode() {
        assert!(matches!(
            DlgSettings::string_to_theme_mode("Light"),
            ThemeMode::Light
        ));
        assert!(matches!(
            DlgSettings::string_to_theme_mode("Dark"),
            ThemeMode::Dark
        ));
        assert!(matches!(
            DlgSettings::string_to_theme_mode("Auto"),
            ThemeMode::Auto
        ));
        assert!(matches!(
            DlgSettings::string_to_theme_mode("Invalid"),
            ThemeMode::Auto
        ));
    }

    #[test]
    fn test_theme_selector_integration() {
        use crate::Settings;

        let mut settings = Settings::default();
        assert_eq!(settings.theme_name, "default");

        // User-friendly theme names
        settings.theme_name = "leafgreen".to_string();
        assert_eq!(settings.theme_name, "leafgreen");

        settings.theme_name = "verysoftblue".to_string();
        assert_eq!(settings.theme_name, "verysoftblue");

        settings.theme_name = "deepcrimson".to_string();
        assert_eq!(settings.theme_name, "deepcrimson");

        settings.theme_name = "goldenboy".to_string();
        assert_eq!(settings.theme_name, "goldenboy");

        settings.theme_name = "terracotta".to_string();
        assert_eq!(settings.theme_name, "terracotta");

        settings.theme_name = "oceanblue".to_string();
        assert_eq!(settings.theme_name, "oceanblue");
    }

    #[test]
    fn test_color_mode_and_theme_mode_separate() {
        use crate::Settings;

        let mut settings = Settings::default();

        // Color Mode (Light/Dark/Auto) should be separate from Theme Mode (colors)
        settings.theme_mode = "Dark".to_string();
        settings.theme_name = "leafgreen".to_string();

        assert_eq!(settings.theme_mode, "Dark"); // Window color scheme
        assert_eq!(settings.theme_name, "leafgreen"); // Material color theme

        // Both can be changed independently
        settings.theme_mode = "Light".to_string();
        assert_eq!(settings.theme_mode, "Light");
        assert_eq!(settings.theme_name, "leafgreen"); // Theme name unchanged
    }
}
