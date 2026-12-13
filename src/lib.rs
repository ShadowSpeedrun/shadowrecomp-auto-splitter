#![no_std]

#[global_allocator]
static ALLOC: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

mod events;
mod shadowrecomp;
pub(crate) mod settings;
mod util;
use asr::settings::Gui;
use asr::{future::{next_tick, retry}, time, timer, Address, Process, ProcessId};
use asr::time::{Duration, Time};
use asr::timer::TimerState;
use crate::util::{log_error, log_info, read_optional_value, read_value_safe};

// Evil but this is a limitation of asr when sandboxing
const PROCESS_NAMES: [&str; 1] = ["ShadowRecomp.exe"];

asr::async_main!(stable);
asr::panic_handler!();

/// Runs the autosplitter loop by attaching to the game process, polling memory each tick, and driving timer actions.
async fn main() {
    let mut settings = settings::Settings::register();

    loop {
        let process = retry(|| PROCESS_NAMES.into_iter().find_map(Process::attach)).await;

        process
            .until_closes(async {
                let (module_base, module_size) =
                    retry(|| get_module_range_case_insensitive(&process)).await;

                let layout = match shadowrecomp::build_memory_layout(
                    &process,
                    (module_base, module_size),
                ) {
                    Some(layout) => layout,
                    None => {
                        log_error!(
                            "process",
                            "Memory layout build failed (base={:#X}, size={:#X}).",
                            module_base.value(),
                            module_size
                        );
                        return;
                    }
                };

                let mut tick_state = TickState::new();

                loop {
                    tick(&process, &layout, &mut settings, &mut tick_state).await;
                }
            })
            .await;
    }
}

struct TickState {
    previous: Option<shadowrecomp::MemoryState>,
    event_state: events::EventState,
    was_paused: bool,
    game_time_initialized: bool,
    recent_unload_delay_frames: u8,
}

impl TickState {
    fn new() -> Self {
        Self {
            previous: None,
            event_state: events::init(),
            was_paused: false,
            game_time_initialized: false,
            recent_unload_delay_frames: 0,
        }
    }
}

/// Performs a single "tick".
async fn tick(
    process: &Process,
    layout: &shadowrecomp::MemoryLayout,
    settings: &mut settings::Settings,
    state: &mut TickState,
) {
    settings.update();

    //Create the current game state, if unable to, clear out data and end the tick. Try again.
    let Some(current) = shadowrecomp::read_game_state(process, layout) else {
        state.previous = None;
        state.recent_unload_delay_frames = 0;
        next_tick().await;
        return;
    };

    //events::update(&mut state.event_state, &current);

    // Auto-reset if needed
    //if /*matches!(timer::state(), timer::TimerState::Running | timer::TimerState::Paused) && */
    //events::should_reset(&mut state.event_state, state.previous.as_ref().unwrap_or(&current), &current, settings)

    let old = state.previous.as_ref().unwrap_or(&current);
    if (settings.is_auto_reset_enabled() //Setting needs to be on.
        && ((current.game_mode != 1 && old.game_mode == 1) //Leaving Story Mode
        || (current.game_mode != 6 && old.game_mode == 6))) //Leaving Expert Mode*/
    {
        log_info!(settings, "Timer", "Attempting Restart");
        timer::reset();
        state.game_time_initialized = false;
        state.was_paused = false;
        state.recent_unload_delay_frames = 0;
    }

    // Pause game time if needed
    let is_paused = events::should_pause(
        state.previous.as_ref().unwrap_or(&current),
        &current,
        settings,
    );

    let timer_state = timer::state();

    // Clean up game time if needed
    if matches!(
        timer_state,
        timer::TimerState::NotRunning | timer::TimerState::Ended
    ) {
        state.game_time_initialized = false;
        state.was_paused = false;
        state.recent_unload_delay_frames = 0;
    }

    let started_now = timer_state == timer::TimerState::NotRunning
        && matches!(state.previous, Some(old) if events::should_start(&old, &current, &settings));

    // Start timer if needed
    if started_now {
        timer::start();
        //log_info!(settings, "timer", "Started (id={}).", current.level_id);
    }

    // Initialize game time if needed
    let needs_game_time_init =
        started_now || (timer_state == timer::TimerState::Running && !state.game_time_initialized);

    if needs_game_time_init {
        initialize_game_time(is_paused, settings);
        state.game_time_initialized = true;
        state.was_paused = is_paused;
    }

    // Pause/resume game time if needed
    let can_update_pause = matches!(
        timer_state,
        timer::TimerState::Running | timer::TimerState::Paused
    );

    if !needs_game_time_init && can_update_pause && is_paused != state.was_paused {
        if is_paused {
            timer::pause_game_time();
        } else {
            timer::resume_game_time();
            // log_info!(
            //     settings,
            //     "timer",
            //     "Resumed (id={}, load={}).",
            //     current.level_id,
            //     current.load_state
            // );
        }

        state.was_paused = is_paused;
    }

    // Split if needed
    if let Some(old) = state.previous
        && events::should_split(
            &mut state.event_state,
            process,
            layout,
            &old,
            &current,
            settings,
        )
    {
        timer::split();

        /*log_info!(
            settings,
            "timer",
            "Split (id={}, level_end={}, boss_stage={}).",
            current.level_id,
            current.level_end,
            current.boss_stage
        );*/
    }

    //Set the previous game state based on the current game state for the next tick.
    state.previous = Some(current);
    next_tick().await;
}

fn advance_unload_delay_window(
    recent_unload_delay_frames: u8,
    unload_delay_counter: Option<u32>,
) -> u8 {
    if unload_delay_counter.is_some_and(|value| value > 0) {
        3
    } else {
        recent_unload_delay_frames.saturating_sub(1)
    }
}

/// Initializes game time to zero and applies the requested paused or running state.
fn initialize_game_time(is_paused: bool, settings: &settings::Settings) {
    timer::set_game_time(asr::time::Duration::ZERO);

    if is_paused {
        timer::pause_game_time();
    } else {
        timer::resume_game_time();
    }

    log_info!(
        settings,
        "timer",
        "Game time initialized (paused={}).",
        is_paused
    );
}

/// Resolves the loaded game module range by trying all supported executable name casings.
fn get_module_range_case_insensitive(process: &Process) -> Option<(Address, u64)> {
    PROCESS_NAMES
        .into_iter()
        .find_map(|name| process.get_module_range(name).ok())
}

#[cfg(test)]
mod tests {
    use super::advance_unload_delay_window;

    #[test]
    fn unload_delay_window_lifecycle() {
        let frames_after_hit = advance_unload_delay_window(0, Some(2));
        let one_tick_later = advance_unload_delay_window(frames_after_hit, Some(0));
        let two_ticks_later = advance_unload_delay_window(one_tick_later, None);
        let three_ticks_later = advance_unload_delay_window(two_ticks_later, Some(0));
        let rearmed = advance_unload_delay_window(three_ticks_later, Some(7));

        assert_eq!(frames_after_hit, 3);
        assert_eq!(one_tick_later, 2);
        assert_eq!(two_ticks_later, 1);
        assert_eq!(three_ticks_later, 0);
        assert_eq!(rearmed, 3);
    }
}
