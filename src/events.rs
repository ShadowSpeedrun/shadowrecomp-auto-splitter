use asr::{Address, Process};

use crate::shadowrecomp::{
    BOSS_LEVEL_IDS, FULL_BLACK_ALPHA_FP12, GAME_STATE_FLAG_FADE_ACTIVE,
    GAME_STATE_FLAG_GAME_RUNNING, GAME_STATE_FLAG_LOAD_PENDING, GAME_STATE_FLAG_MENU_SAVE_GUI,
    GAME_STATE_FLAG_SCRIPT_PAUSE_MODE, MemoryLayout, MemoryState, PORTAL_ACTOR_TYPE,
};
use crate::settings::Settings;
use crate::util::{log_debug, log_info, read_value_at_offset_equals, read_value_safe};

/// Tracks per-run event state shared across tick evaluations.
pub(crate) struct EventState {
    last_level: i32,
    portal_split_fired: bool,
    c4_split_fired: bool,
}

/// Creates a new event tracker initialized for a fresh run with no active split flags.
pub(crate) fn init() -> EventState {
    EventState {
        last_level: -1,
        portal_split_fired: false,
        c4_split_fired: false,
    }
}

const GAME_STATE_FLAGS_REGENTS_CS: u32 =
    GAME_STATE_FLAG_GAME_RUNNING | GAME_STATE_FLAG_SCRIPT_PAUSE_MODE;

/// Returns true when gameplay transitions from pre-run state into level 1 gameplay.
pub(crate) fn should_start(old: &MemoryState, current: &MemoryState) -> bool {
    let was_regents_cutscene = old.level_id == 0
        && (old.game_state_flags & (GAME_STATE_FLAGS_REGENTS_CS)) == GAME_STATE_FLAGS_REGENTS_CS;

    let is_regents_gameplay = current.level_id == 0
        && (current.game_state_flags & GAME_STATE_FLAGS_REGENTS_CS) == GAME_STATE_FLAG_GAME_RUNNING;

    was_regents_cutscene && is_regents_gameplay
}

/// Updates tick-scoped derived state from the latest memory snapshot.
pub(crate) fn update(state: &mut EventState, current: &MemoryState) {
    if current.level_id < 0 {
        state.portal_split_fired = false;
    }

    if current.level_id != 19 {
        state.c4_split_fired = false;
    }

    if (0..=19).contains(&current.level_id) {
        if state.last_level != current.level_id {
            state.portal_split_fired = false;
        }

        state.last_level = current.level_id;
    }
}

/// Returns true when level-select reset behavior is enabled and a reset is due for this state.
pub(crate) fn should_reset(state: &mut EventState, level_id: i32, settings: &Settings) -> bool {
    if !settings.level_select_reset_enabled() {
        return false;
    }

    if state.last_level < 0 {
        return false;
    }

    if level_id != -1 {
        return false;
    }

    let should_reset = settings.level_auto_reset_enabled(state.last_level);

    if should_reset {
        log_info!(
            settings,
            "reset",
            "Reset (last_level={}, current_level={}).",
            state.last_level,
            level_id
        );
    }

    should_reset
}

/// Returns true when either boss or portal logic indicates the run should split.
pub(crate) fn should_split(
    state: &mut EventState,
    process: &Process,
    layout: &MemoryLayout,
    old: &MemoryState,
    current: &MemoryState,
    settings: &Settings,
) -> bool {
    if let Some(should_split) = attempt_boss_split(state, old, current, settings) {
        return should_split;
    }

    attempt_portal_split(state, process, layout, current.level_id, settings)
}

/// Cursed function to determine whether the game is in a loading state that should pause game time.
pub(crate) fn should_pause(
    old: &MemoryState,
    current: &MemoryState,
    settings: &Settings,
    unload_delay_recent: bool,
) -> bool {
    if !settings.remove_loads_enabled() {
        return false;
    }

    if current.level_select_countdown != 0 {
        // Level select has its own fade globals, so we would otherwise pause too early
        return false;
    }

    // Save-menu fades can be full black without representing a real level load.
    if (current.game_state_flags & GAME_STATE_FLAG_MENU_SAVE_GUI) != 0 {
        return false;
    }

    if unload_delay_recent {
        return true;
    }

    // Pause if the screen fade is opaque
    if matches!(
        current.screen_fade_duration, Some(value) if value != 0)
        && current.screen_fade_counter == Some(0)
        && (((old.game_state_flags | current.game_state_flags)
            & (GAME_STATE_FLAG_FADE_ACTIVE | GAME_STATE_FLAG_LOAD_PENDING))
            != 0)
    {
        return true;
    }

    let is_effectively_full_black = current.black_overlay_alpha_fp12 == FULL_BLACK_ALPHA_FP12;

    if !is_effectively_full_black {
        return false;
    }

    // Menu fade routine uses separate globals
    let is_menu_fade_active = matches!(current.menu_fade_counter_1, Some(value) if value != 0)
        || matches!(current.menu_fade_counter_2, Some(value) if value != 0)
        || matches!(current.menu_fade_timer, Some(value) if value != 0);

    // Pause if the loading screen is active or if we have a valid fade.
    current.load_state != 0
        || matches!(current.loading_active_latch, Some(value) if value != 0)
        || (matches!(current.unload_delay_counter, Some(value) if value != 0)
            && !is_menu_fade_active)
}

/// Returns true once when a portal entity starts its animation sequence
/// i.e. When you enter it.
fn attempt_portal_split(
    state: &mut EventState,
    process: &Process,
    layout: &MemoryLayout,
    level_id: i32,
    settings: &Settings,
) -> bool {
    if state.portal_split_fired {
        return false;
    }

    let Some(mut entity_ptr) = read_value_safe::<u32>(process, layout.first_entity_ptr) else {
        log_debug!(
            settings,
            "split",
            "Portal list pointer was unreadable (level_id={}).",
            level_id
        );
        return false;
    };

    // Arbitrary upper bound for extra confidence
    for _ in 0..256 {
        if entity_ptr == 0 {
            break;
        }

        let entity_addr = Address::new(entity_ptr as u64);

        let Some(is_portal) = read_value_at_offset_equals::<u32>(
            process,
            entity_addr,
            layout.portal_actor_type_offset,
            PORTAL_ACTOR_TYPE,
        ) else {
            log_debug!(
                settings,
                "split",
                "Portal actor type was unreadable (level_id={}, entity={:#X}).",
                level_id,
                entity_addr.value()
            );
            return false;
        };

        if !is_portal {
            let Some(next_entity_ptr) =
                read_next_entity_ptr_or_log(process, entity_addr, level_id, settings)
            else {
                return false;
            };

            entity_ptr = next_entity_ptr;
            continue;
        }

        let Some(is_animating) = read_value_at_offset_equals::<u32>(
            process,
            entity_addr,
            layout.portal_animation_offset,
            1,
        ) else {
            log_debug!(
                settings,
                "split",
                "Portal animation flag was unreadable (level_id={}, entity={:#X}).",
                level_id,
                entity_addr.value()
            );
            return false;
        };

        if !is_animating {
            let Some(next_entity_ptr) =
                read_next_entity_ptr_or_log(process, entity_addr, level_id, settings)
            else {
                return false;
            };

            entity_ptr = next_entity_ptr;
            continue;
        }

        log_info!(
            settings,
            "split",
            "Portal animation started (level_id={}, entity={:#X}).",
            level_id,
            entity_addr.value()
        );
        state.portal_split_fired = true;
        return true;
    }

    false
}

fn read_next_entity_ptr_or_log(
    process: &Process,
    entity_addr: Address,
    level_id: i32,
    settings: &Settings,
) -> Option<u32> {
    let Some(next_entity_ptr) = read_value_safe::<u32>(process, entity_addr) else {
        log_debug!(
            settings,
            "split",
            "Next entity pointer was unreadable (level_id={}, entity={:#X}).",
            level_id,
            entity_addr.value()
        );
        return None;
    };

    Some(next_entity_ptr)
}

/// Returns true when boss progression requires a split and None when boss logic is not applicable.
fn attempt_boss_split(
    state: &mut EventState,
    old: &MemoryState,
    current: &MemoryState,
    settings: &Settings,
) -> Option<bool> {
    // Special handling for Cruella 4 so we can split on the final shot hitting
    if old.level_id == 19 || current.level_id == 19 {
        // I'm sorry.
        if state.c4_split_fired {
            return Some(false);
        }

        let Some(reason) = determine_c4_split_reason(old, current) else {
            return Some(false);
        };

        log_info!(
            settings,
            "split",
            "Boss transition (reason={:#?}, level_id={}, old_end={}, new_end={}, old_stage={}, new_stage={}).",
            reason,
            current.level_id,
            old.level_end,
            current.level_end,
            old.boss_stage,
            current.boss_stage
        );

        state.c4_split_fired = true;

        return Some(true);
    }

    if !BOSS_LEVEL_IDS.contains(&current.level_id) {
        return None;
    }

    let is_boss_end_transition =
        old.level_id == current.level_id && old.level_end == 0 && current.level_end == 1;

    if !is_boss_end_transition {
        return Some(false);
    }

    log_info!(
        settings,
        "split",
        "Boss transition (level_id={}, old_end={}, new_end={}, old_stage={}, new_stage={}).",
        current.level_id,
        old.level_end,
        current.level_end,
        old.boss_stage,
        current.boss_stage
    );

    Some(true)
}

#[derive(Debug, Clone, Copy)]
enum C4SplitReason {
    Stage,
}

fn determine_c4_split_reason(old: &MemoryState, current: &MemoryState) -> Option<C4SplitReason> {
    let is_final_orb_transition = old.level_id == 19
        && current.level_id == 19
        && old.boss_stage == 2
        && current.boss_stage == 3;

    if is_final_orb_transition {
        return Some(C4SplitReason::Stage);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::{C4SplitReason, determine_c4_split_reason, should_start};
    use crate::shadowrecomp::{
        GAME_STATE_FLAG_GAME_RUNNING, GAME_STATE_FLAG_SCRIPT_PAUSE_MODE, MemoryState,
    };

    fn base_state() -> MemoryState {
        MemoryState::default()
    }

    #[test]
    fn regents_transition_starts() {
        let mut old = base_state();
        old.level_id = 0;
        old.game_state_flags = GAME_STATE_FLAG_GAME_RUNNING | GAME_STATE_FLAG_SCRIPT_PAUSE_MODE;

        let mut current = base_state();
        current.level_id = 0;
        current.game_state_flags = GAME_STATE_FLAG_GAME_RUNNING;

        assert!(should_start(&old, &current));
    }

    #[test]
    fn c4_stage_reason() {
        let mut old = base_state();
        old.level_id = 19;
        old.level_end = 0;
        old.boss_stage = 2;

        let mut current = base_state();
        current.level_id = 19;
        current.level_end = 0;
        current.boss_stage = 3;

        let reason = determine_c4_split_reason(&old, &current);

        assert!(matches!(reason, Some(C4SplitReason::Stage)));
    }
}
