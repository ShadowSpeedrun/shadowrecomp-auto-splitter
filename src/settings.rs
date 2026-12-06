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

    // Remove Loads (Game Time)
    #[default = true]
    remove_loads: bool,

    // Reset on Exit to Level Select
    #[heading_level = 2]
    _reset_from_levels: asr::settings::gui::Title,

    // If true, the timer will always reset when exiting to the level select menu.
    reset_from_all_levels: bool,

    // Regent's Park
    reset_from_regents_park: bool,

    // Toy Store
    reset_from_toy_store: bool,

    // Piccadilly
    reset_from_piccadilly: bool,

    // Big Ben
    reset_from_big_ben: bool,

    // Cruella I
    reset_from_cruella_1: bool,

    // Royal Museum
    reset_from_royal_museum: bool,

    // The Underground
    reset_from_the_underground: bool,

    // Carnival
    reset_from_carnival: bool,

    // Lumber Mill
    reset_from_lumber_mill: bool,

    // Cruella II
    reset_from_cruella_2: bool,

    // Countryside
    reset_from_countryside: bool,

    // Barnyard
    reset_from_barnyard: bool,

    // Ice Festival
    reset_from_ice_festival: bool,

    // Ancient Castle
    reset_from_ancient_castle: bool,

    // Cruella III
    reset_from_cruella_3: bool,

    // Spooky Forest
    reset_from_spooky_forest: bool,

    // Hedge Maze
    reset_from_hedge_maze: bool,

    // De Vil Manor
    reset_from_de_vil_manor: bool,

    // Toy Factory
    reset_from_toy_factory: bool,

    // Cruella 4
    reset_from_cruella_4: bool,
}

impl Settings {
    /// Returns whether debug logging is enabled in the current settings.
    pub(crate) fn debug_logging_enabled(&self) -> bool {
        self.debug_logging
    }

    /// Returns whether game time should pause during loading screens.
    pub(crate) fn remove_loads_enabled(&self) -> bool {
        self.remove_loads
    }

    /// Returns whether level-select reset handling is enabled in the current settings.
    pub(crate) fn level_select_reset_enabled(&self) -> bool {
        self.reset_from_all_levels || self.reset_from_levels().into_iter().any(|enabled| enabled)
    }

    /// Returns whether automatic resets are enabled for the given level identifier.
    pub(crate) fn level_auto_reset_enabled(&self, level_id: i32) -> bool {
        if self.reset_from_all_levels {
            return true;
        }

        usize::try_from(level_id)
            .ok()
            .and_then(|idx| self.reset_from_levels().get(idx).copied())
            .unwrap_or(false)
    }

    /// Returns the per-level menu-exit reset toggles in order.
    fn reset_from_levels(&self) -> [bool; 20] {
        [
            self.reset_from_regents_park,
            self.reset_from_toy_store,
            self.reset_from_piccadilly,
            self.reset_from_big_ben,
            self.reset_from_cruella_1,
            self.reset_from_royal_museum,
            self.reset_from_the_underground,
            self.reset_from_carnival,
            self.reset_from_lumber_mill,
            self.reset_from_cruella_2,
            self.reset_from_countryside,
            self.reset_from_barnyard,
            self.reset_from_ice_festival,
            self.reset_from_ancient_castle,
            self.reset_from_cruella_3,
            self.reset_from_spooky_forest,
            self.reset_from_hedge_maze,
            self.reset_from_de_vil_manor,
            self.reset_from_toy_factory,
            self.reset_from_cruella_4,
        ]
    }
}
