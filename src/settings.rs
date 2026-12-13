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

    // Reset Timer on Exit to menu from Story
    #[default = true]
    auto_start_enabled: bool,
    
    // Reset Timer on Exit to menu from Story
    #[default = true]
    auto_reset_enabled: bool,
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
    pub(crate) fn is_auto_start_enabled(&self) -> bool {
        self.auto_start_enabled
    }
}
