use crate::shadowrecomp;

pub(crate) struct FadeAlphaInputs {
    pub(crate) game_state_flags: u32,
    pub(crate) rendering_state: Option<u16>,
    pub(crate) level_select_countdown: u8,
    pub(crate) fade_counter: u8,
    pub(crate) coarse_load_state: Option<u8>,
    pub(crate) loading_active_latch: Option<u8>,
    pub(crate) loading_screen_state: Option<u8>,
    pub(crate) loading_fade_counter: Option<u8>,
    pub(crate) unload_delay_counter: Option<u32>,
    pub(crate) screen_fade_counter: Option<u8>,
    pub(crate) level_select_state: Option<u8>,
    pub(crate) level_select_fade_counter: Option<u8>,
    pub(crate) menu_fade_counter_1: Option<u8>,
    pub(crate) menu_fade_counter_2: Option<u8>,
    pub(crate) menu_fade_timer: Option<u8>,
}

/// Computes the current full-screen black overlay alpha from global fade state.
/// Reverse engineered from Render_UpdateScreenFade (English: pcdogs.exe + 0x5F80).
pub(crate) fn compute_black_overlay_alpha_fp12(inputs: &FadeAlphaInputs) -> u16 {
    let full_black_alpha = u32::from(shadowrecomp::FULL_BLACK_ALPHA_FP12);

    let direct_alpha = inputs
        .rendering_state
        .map_or(0, |alpha| alpha.min(shadowrecomp::FULL_BLACK_ALPHA_FP12));

    let mut fallback_alpha = 0;

    let loading_active = is_loading_active(inputs);
    let level_select_active = is_level_select_active(inputs);
    let transition_clear_active = is_transition_clear_active(inputs);

    // These transition states are known to force a full-black present even when sampled counters are between steps.
    if is_forced_full_black(inputs, transition_clear_active) {
        return shadowrecomp::FULL_BLACK_ALPHA_FP12;
    }

    let fade_counter = checked_counter_0_to_10(inputs.fade_counter);
    let level_select_fade_counter = inputs
        .level_select_fade_counter
        .and_then(checked_counter_0_to_10);

    let menu_fade_counter_1 = inputs.menu_fade_counter_1.and_then(checked_counter_0_to_10);
    let menu_fade_counter_2 = inputs.menu_fade_counter_2.and_then(checked_counter_0_to_10);
    let menu_fade_timer_signed = inputs.menu_fade_timer.map(|value| value as i8);

    let menu_transition_active = [menu_fade_counter_1, menu_fade_counter_2]
        .into_iter()
        .flatten()
        .any(|counter| counter != 0)
        || menu_fade_timer_signed.is_some_and(|counter| counter > 0);

    let input_fade_active =
        (inputs.game_state_flags & shadowrecomp::GAME_STATE_FLAG_SCRIPT_PAUSE_MODE) != 0;

    let load_fade_armed =
        (inputs.game_state_flags & shadowrecomp::GAME_STATE_FLAG_RECORDING_PLAYBACK) != 0;

    if let Some(counter) = fade_counter.filter(|counter| *counter != 0) {
        let base_alpha =
            ((u32::from(counter) * u32::from(shadowrecomp::FULL_BLACK_ALPHA_FP12)) / 10) as u16;
        let fade_counter_alpha = if input_fade_active {
            shadowrecomp::FULL_BLACK_ALPHA_FP12.saturating_sub(base_alpha)
        } else {
            base_alpha
        };

        fallback_alpha = fallback_alpha.max(fade_counter_alpha);
    }

    if let Some(counter) = inputs
        .screen_fade_counter
        .and_then(checked_counter_0_to_10)
        .filter(|counter| *counter != 0)
    {
        let screen_context_active = load_fade_armed
            || input_fade_active
            || loading_active
            || level_select_active
            || menu_transition_active;

        // The screen fade counter is reused by non-loading visuals,
        // so we only trust it during an active transition context.
        if screen_context_active {
            let clamped = u32::from(counter.min(10));
            let alpha = (((10 - clamped) * full_black_alpha) / 10) as u16;

            fallback_alpha = fallback_alpha.max(alpha);
        }
    }

    if loading_active
        && let (Some(state), Some(counter)) =
            (inputs.loading_screen_state, inputs.loading_fade_counter)
    {
        let loading_alpha = match state {
            1 => {
                let clamped = u32::from(counter.min(15));
                (((15 - clamped) * full_black_alpha) / 15) as u16
            }
            3 => {
                let clamped = u32::from(counter.min(15));
                ((clamped * full_black_alpha) / 15) as u16
            }
            _ => 0,
        };

        fallback_alpha = fallback_alpha.max(loading_alpha);
    }

    let level_select_alpha = match (inputs.level_select_state, level_select_fade_counter) {
        (Some(2), Some(counter)) => {
            // Level-select decrements the counter before render, so subtracting one matches the visible fade level.
            let shifted_counter = counter.min(10).saturating_sub(1);
            Some((((10 - u32::from(shifted_counter)) * full_black_alpha) / 10) as u16)
        }
        _ => None,
    };

    let menu_fade_counter_2_alpha =
        menu_fade_counter_2
            .filter(|counter| *counter != 0)
            .map(|counter| {
                let clamped = u32::from(counter.min(10));
                (((10 - clamped) * full_black_alpha) / 10) as u16
            });

    let menu_fade_timer_alpha = menu_fade_timer_signed
        .filter(|timer| *timer != 0)
        .map(interlevel_menu_timer_to_alpha_fp12);

    for alpha in [
        level_select_alpha,
        menu_fade_counter_1
            .filter(|counter| *counter != 0)
            .map(|counter| ((u32::from(counter.min(7)) * full_black_alpha) / 7) as u16),
        menu_fade_counter_2_alpha,
        menu_fade_timer_alpha,
    ]
    .into_iter()
    .flatten()
    {
        fallback_alpha = fallback_alpha.max(alpha);
    }

    if direct_alpha == 0 {
        fallback_alpha
    } else {
        direct_alpha
    }
}

/// Returns a 10-step fade counter when it is in range.
fn checked_counter_0_to_10(counter: u8) -> Option<u8> {
    (counter <= 10).then_some(counter)
}

/// Reverse engineered from Level_UpdateInterLevelMenu (English: pcdogs.exe + 0x2D900).
fn interlevel_menu_timer_to_alpha_fp12(timer: i8) -> u16 {
    let full_black_alpha = u32::from(shadowrecomp::FULL_BLACK_ALPHA_FP12);

    if timer > 0 {
        let shifted_counter = (timer as u8).min(10).saturating_sub(1);
        return (((10 - u32::from(shifted_counter)) * full_black_alpha) / 10) as u16;
    }

    if timer < 0 {
        let magnitude = (-(i16::from(timer))).clamp(0, 6) as u32;
        return ((magnitude * full_black_alpha) / 7) as u16;
    }

    0
}

fn is_loading_active(inputs: &FadeAlphaInputs) -> bool {
    let loading_latch_active = inputs.loading_active_latch.is_some_and(|value| value != 0);
    let loading_screen_active = matches!(inputs.loading_screen_state, Some(1..=3));
    let coarse_loading_active = matches!(inputs.coarse_load_state, Some(1..=9));

    coarse_loading_active || loading_latch_active || loading_screen_active
}

fn is_level_select_active(inputs: &FadeAlphaInputs) -> bool {
    let select_state_active = matches!(inputs.level_select_state, Some(2 | 3));
    let select_countdown_active =
        inputs.level_select_countdown != 0 && matches!(inputs.level_select_state, Some(1..=3));

    select_state_active || select_countdown_active
}

fn is_transition_clear_active(inputs: &FadeAlphaInputs) -> bool {
    const TRANSITION_CLEAR_FLAGS: u32 =
        shadowrecomp::GAME_STATE_FLAG_UNLOAD_PENDING | shadowrecomp::GAME_STATE_FLAG_CLEANUP_PENDING;

    let unload_delay_active = inputs.unload_delay_counter.is_some_and(|value| value != 0);

    let transition_flags_active = (inputs.game_state_flags & TRANSITION_CLEAR_FLAGS) != 0
        || matches!(inputs.coarse_load_state, Some(8));

    unload_delay_active && transition_flags_active
}

fn is_forced_full_black(inputs: &FadeAlphaInputs, transition_clear_active: bool) -> bool {
    let loading_screen_active = matches!(inputs.loading_screen_state, Some(1..=3));

    let level_select_fade_out = inputs.level_select_state == Some(3);

    let level_select_countdown_fade =
        inputs.level_select_countdown != 0 && matches!(inputs.level_select_state, Some(2));

    loading_screen_active
        || level_select_fade_out
        || level_select_countdown_fade
        || transition_clear_active
}

#[cfg(test)]
mod tests {
    use super::{
        FadeAlphaInputs, compute_black_overlay_alpha_fp12, interlevel_menu_timer_to_alpha_fp12,
    };
    use crate::shadowrecomp;

    fn base_inputs() -> FadeAlphaInputs {
        FadeAlphaInputs {
            game_state_flags: 0,
            rendering_state: None,
            level_select_countdown: 0,
            fade_counter: 0,
            coarse_load_state: None,
            loading_active_latch: None,
            loading_screen_state: None,
            loading_fade_counter: None,
            unload_delay_counter: None,
            screen_fade_counter: None,
            level_select_state: None,
            level_select_fade_counter: None,
            menu_fade_counter_1: None,
            menu_fade_counter_2: None,
            menu_fade_timer: None,
        }
    }

    #[test]
    fn loading_forces_black() {
        let mut inputs = base_inputs();
        inputs.loading_screen_state = Some(1);

        let alpha = compute_black_overlay_alpha_fp12(&inputs);

        assert_eq!(alpha, shadowrecomp::FULL_BLACK_ALPHA_FP12);
    }

    #[test]
    fn direct_alpha_wins() {
        let mut inputs = base_inputs();
        inputs.rendering_state = Some(0x0200);
        inputs.fade_counter = 10;

        let alpha = compute_black_overlay_alpha_fp12(&inputs);

        assert_eq!(alpha, 0x0200);
    }

    #[test]
    fn fade_counter_fallback() {
        let mut inputs = base_inputs();
        inputs.fade_counter = 5;

        let alpha = compute_black_overlay_alpha_fp12(&inputs);

        assert_eq!(alpha, 0x0800);
    }

    #[test]
    fn pause_inverts_fade() {
        let mut inputs = base_inputs();
        inputs.game_state_flags = shadowrecomp::GAME_STATE_FLAG_SCRIPT_PAUSE_MODE;
        inputs.fade_counter = 2;

        let alpha = compute_black_overlay_alpha_fp12(&inputs);

        assert_eq!(alpha, 3277);
    }

    #[test]
    fn select_state2_shift() {
        let mut inputs = base_inputs();
        inputs.level_select_state = Some(2);
        inputs.level_select_fade_counter = Some(5);

        let alpha = compute_black_overlay_alpha_fp12(&inputs);

        assert_eq!(alpha, 2457);
    }

    #[test]
    fn menu_timer_alpha_map() {
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(0), 0);
        assert_eq!(
            interlevel_menu_timer_to_alpha_fp12(1),
            shadowrecomp::FULL_BLACK_ALPHA_FP12
        );
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(10), 409);
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(12), 409);
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(-1), 585);
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(-6), 3510);
        assert_eq!(interlevel_menu_timer_to_alpha_fp12(-9), 3510);
    }
}
