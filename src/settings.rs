use asr::settings::Gui;

#[derive(Gui)]
/// Stores all user-configurable autosplitter options exposed by the settings UI.
pub struct Settings {
    // General
    #[heading_level = 2]
    _general_settings: asr::settings::gui::Title,

    // Debug Logging
    #[default = false]
    debug_logging: bool,

    #[heading_level = 2]
    _auto_start_settings: asr::settings::gui::Title,

    // Reset Timer on Exit to menu from Story
    #[default = true]
    auto_start_enabled: bool,

    #[heading_level = 2]
    _auto_reset_settings: asr::settings::gui::Title,

    // Reset Timer on Exit to menu from Story
    #[default = true]
    auto_reset_enabled: bool,

    // Reset Timer even if run is finished
    #[default = false]
    when_auto_reset_enabled_reset_when_timer_finished: bool,
}

impl Settings {
    /// Returns whether debug logging is enabled in the current settings.
    pub(crate) fn debug_logging_enabled(&self) -> bool {
        self.debug_logging
    }


    /// Returns the per-level menu-exit reset toggles in order.
    pub(crate) fn is_auto_reset_enabled(&self) -> bool {
        self.auto_reset_enabled
    }

    pub(crate) fn is_auto_reset_ended_enabled(&self) -> bool {
        self.auto_reset_enabled && self.when_auto_reset_enabled_reset_when_timer_finished
    }

    pub(crate) fn is_auto_start_enabled(&self) -> bool {
        self.auto_start_enabled
    }
}
