use asr::{timer, Address, Process};

use crate::shadowrecomp::{MemoryLayout, MemoryState, BOSS_CUTSCENE_EVENT_IDS, BOSS_LEVEL_IDS};
use crate::settings::Settings;
use crate::util::{log_debug, log_info, read_value_safe};

/// Tracks per-run event state shared across tick evaluations.
pub(crate) struct EventState {
    boss_split_condition: bool
}

/// Creates a new event tracker initialized for a fresh run with no active split flags.
pub(crate) fn init() -> EventState {
    EventState {
        boss_split_condition: false
    }
}

/// Returns true when gameplay transitions from pre-run state into level 1 gameplay.
pub(crate) fn should_start(old: &MemoryState, current: &MemoryState, settings: &Settings) -> bool {
    if (settings.is_auto_start_enabled()
        && ((current.game_mode == 1 || current.game_mode == 6)
        && old.game_mode != 1) ) {
        return true;
    }
    false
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

    let mut will_split = false;
    //If we are in a boss stage, we will split of boss death which happens before stage complete.
    if BOSS_LEVEL_IDS.contains(&current.stage_id) {
        if (current.boss_hp == 0f32 && old.boss_hp != 0f32) {
            state.boss_split_condition = true;
        }
        // HUD Status is not guaranteed on same frame for Diablon, so this cannot be part of the above check
        if (state.boss_split_condition && (current.hud_status == 0 && old.hud_status != 0)) {
            will_split = true;
        }
    }
    else if (current.stage_completed == 1 && old.stage_completed == 0) {
        will_split = true;
    }

    if(will_split)
    {
        //Clean up variables for next split
        state.boss_split_condition = false;
    }

    will_split
}

/// Cursed function to determine whether the game is in a loading state that should pause game time.
pub(crate) fn should_pause(
    old: &MemoryState,
    current: &MemoryState,
    settings: &Settings,
) -> bool {
    let action = parse_stage_action(current.stage_action);

    //If we are in a cutscene before a boss, don't unpause the timer.
    if current.event_active == 1 && BOSS_CUTSCENE_EVENT_IDS.contains(&current.event_id)
    {
        return true;
    }

    //Default to pausing if we are not actively playing the game.
    let mut should_pause = action != StageAction::PlayAction;

    //If we are in a boss level, don't pause if an event cutscene is playing, unless it's after the fight.
    if BOSS_LEVEL_IDS.contains(&current.stage_id)
    {
        should_pause &= !(action == StageAction::EventAction);
        should_pause |= action == StageAction::EventAction && current.boss_hp == 0f32;
    }

    should_pause
}

pub(crate) fn should_reset(
    old: &MemoryState,
    current: &MemoryState,
    settings: &Settings,
) -> bool {
    let mut auto_reset = settings.is_auto_reset_enabled() //Setting needs to be on.
        && ((current.game_mode != 1 && old.game_mode == 1) //Leaving Story Mode
        || (current.game_mode != 6 && old.game_mode == 6)); //Leaving Expert Mode*/

    //If we are going to auto-reset, make sure we are not auto-resetting when the timer is ended if the runner doesn't want to.
    if auto_reset && !settings.is_auto_reset_ended_enabled()
    {
        auto_reset &= timer::state() != timer::TimerState::Ended;
    }

    auto_reset
}

#[derive(PartialEq)]
enum StageAction
{
    Maintain, //0 = maintain | no string name, maintains last executed action
    Unknown, //1 ???  | no string name, is maintain value while in the menus
    InitAction, //2| freezes player state, timer. Other object animations are alive.
    PlayAction, //3| Player has control, normal gameplay
    EventAction, //4| switches to nearest EventCamera, sets state to Event
    PauseAction,//5
    GoalAction,//6
    RestartAction, //7| Restart level completely
    ContinueAction,// 8| Restart to last checkpoint state
    DeadAction,//9
    SaveAction,//10
    TryAgainAction,//11 | Blackout/Continue? screen
    ShowAction,//12 | 2PIntroAnimation Event trigger
    FlashbackAction,// 13| Same as Event, but exclusive to Library mode (has additional B button action); calls 16
    Result2PAction,// 14| 2P win/loss/timeup text at end of 2P Battlemode match
    TimeupAction,// 15| Presumably for levels with timer restriction, calls 7 if triggered.
    EndAction,//16
}
fn parse_stage_action(action_int: u8) -> StageAction
{
    match action_int
    {
        0 => StageAction::Maintain,
        1 => StageAction::Unknown,
        2 => StageAction::InitAction,
        3 => StageAction::PlayAction,
        4 => StageAction::EventAction,
        5 => StageAction::PauseAction,
        6 => StageAction::GoalAction,
        7 => StageAction::RestartAction,
        8 => StageAction::ContinueAction,
        9 => StageAction::DeadAction,
        10 => StageAction::SaveAction,
        11 => StageAction::TryAgainAction,
        12 => StageAction::ShowAction,
        13 => StageAction::FlashbackAction,
        14 => StageAction::Result2PAction,
        15 => StageAction::TimeupAction,
        16 => StageAction::EndAction,
        _ => StageAction::Unknown,
    }
}
