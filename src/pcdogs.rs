use asr::{Address, Process, signature::Signature};
use bytemuck::Pod;

use crate::settings::Settings;
use crate::transitions::{FadeAlphaInputs, compute_black_overlay_alpha_fp12};
use crate::util::{
    define_sig_init, log_error, read_optional_value, read_value_at_signature, read_value_safe,
};

/// Known boss levels used for boss end cutscene split detection.
pub const BOSS_LEVEL_IDS: [i32; 3] = [4, 9, 14];

/// The actor type/ID for the end portal in each level.
pub const PORTAL_ACTOR_TYPE: u32 = 94;

pub const GAME_STATE_FLAG_GAME_RUNNING: u32 = 1u32 << 1;
pub const GAME_STATE_FLAG_UNLOAD_PENDING: u32 = 1u32 << 3;
pub const GAME_STATE_FLAG_SCRIPT_PAUSE_MODE: u32 = 1u32 << 4;
pub const GAME_STATE_FLAG_RECORDING_PLAYBACK: u32 = 1u32 << 5;

// AH byte
pub const GAME_STATE_FLAG_MENU_SAVE_GUI: u32 = 1u32 << 8;
pub const GAME_STATE_FLAG_CLEANUP_PENDING: u32 = 1u32 << 12;
pub const GAME_STATE_FLAG_FADE_ACTIVE: u32 = 1u32 << 13;
pub const GAME_STATE_FLAG_LOAD_PENDING: u32 = 1u32 << 14;

pub const FULL_BLACK_ALPHA_FP12: u16 = 0x1000;

#[derive(Copy, Clone)]
/// Holds resolved addresses and offsets needed to read runtime game state.
pub struct MemoryLayout {
    pub game_state_flags_ptr: Address,
    pub level_select_countdown_ptr: Address,
    pub rendering_state_ptr: Option<Address>,
    pub fade_counter_ptr: Address,
    pub screen_fade_duration_ptr: Option<Address>,
    pub screen_fade_counter_ptr: Option<Address>,
    pub level_select_state_ptr: Option<Address>,
    pub level_select_fade_counter_ptr: Option<Address>,
    pub menu_fade_counter_1_ptr: Option<Address>,
    pub menu_fade_counter_2_ptr: Option<Address>,
    pub menu_fade_timer_ptr: Option<Address>,
    pub level_end_ptr: Address,
    pub level_id_ptr: Address,
    pub level_data_ptr: Address,
    pub level_data_vars_offset: i64,
    pub c4_stage_offset: i64,
    pub first_entity_ptr: Address,
    pub load_state_ptr: Address,
    pub load_phase_ptr: Option<Address>,
    pub coarse_load_state_ptr: Option<Address>,
    pub loading_active_latch_ptr: Option<Address>,
    pub loading_screen_state_ptr: Option<Address>,
    pub loading_fade_counter_ptr: Option<Address>,
    pub loading_fade_delay_ptr: Option<Address>,
    pub unload_delay_counter_ptr: Option<Address>,
    pub portal_actor_type_offset: i64,
    pub portal_animation_offset: i64,
}

#[derive(Copy, Clone, Default)]
/// Represents the current values used by autosplitter logic each tick.
pub struct MemoryState {
    pub game_state_flags: u32,
    pub level_select_countdown: u8,
    pub rendering_state: Option<u16>,
    pub black_overlay_alpha_fp12: u16,
    pub fade_counter: u8,
    pub screen_fade_duration: Option<u8>,
    pub screen_fade_counter: Option<u8>,
    pub level_select_state: Option<u8>,
    pub level_select_fade_counter: Option<u8>,
    pub menu_fade_counter_1: Option<u8>,
    pub menu_fade_counter_2: Option<u8>,
    pub menu_fade_timer: Option<u8>,
    pub level_end: i32,
    pub level_id: i32,
    pub boss_stage: i32,
    pub load_state: u8,
    pub coarse_load_state: Option<u8>,
    pub loading_active_latch: Option<u8>,
    pub loading_screen_state: Option<u8>,
    pub loading_fade_counter: Option<u8>,
    pub loading_fade_delay: Option<u32>,
    pub unload_delay_counter: Option<u32>,
}

// Contains the address of the level end flag.
define_sig_init!(
    init_level_end_ptr,
    LEVEL_END_PTR_SIG,
    9,
    "A1 ?? ?? ?? ?? 85 C0 75 0C",
    1,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the level data structure for the currently loaded level.
define_sig_init!(
    init_level_data_ptr,
    LEVEL_DATA_PTR_SIG,
    9,
    "8B 0D ?? ?? ?? ?? 33 C0 89",
    2,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the level ID flag.
define_sig_init!(
    init_level_id_ptr,
    LEVEL_ID_PTR_SIG,
    13,
    "83 3D ?? ?? ?? ?? 17 0F 85 ?? ?? ?? ??",
    2,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the first entity in the loaded actor linked list.
define_sig_init!(
    init_first_entity_ptr,
    FIRST_ENTITY_PTR_SIG,
    8,
    "BF ?? ?? ?? ?? 8B 37 85",
    1,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the global load state variable.
define_sig_init!(
    init_load_state_ptr,
    LOAD_STATE_PTR_SIG,
    12,
    "80 3D ?? ?? ?? ?? 03 75 ?? 32 C0 C3",
    2,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the unload delay counter used during menu/load transitions.
define_sig_init!(
    init_unload_delay_counter_ptr,
    UNLOAD_DELAY_COUNTER_PTR_SIG,
    27,
    "8B 0D ?? ?? ?? ?? 85 C9 74 07 49 89 0D ?? ?? ?? ?? A1 ?? ?? ?? ?? A9 08 10 00 00",
    2,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the global input/system flags bitfield.
define_sig_init!(
    init_game_state_flags_ptr,
    GAME_STATE_FLAGS_PTR_SIG,
    13,
    "A1 ?? ?? ?? ?? 80 CC 50 A3 ?? ?? ?? ??",
    1,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the global level-select countdown byte.
define_sig_init!(
    init_level_select_countdown_ptr,
    LEVEL_SELECT_COUNTDOWN_PTR_SIG,
    13,
    "C6 05 ?? ?? ?? ?? 0A A1 ?? ?? ?? ?? 80",
    2,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the load phase variable used as a fallback for load state reads.
define_sig_init!(
    init_load_phase_ptr,
    LOAD_PHASE_PTR_SIG,
    28,
    "50 50 ?? E8 ?? ?? ?? ?? 83 C4 0C A3 ?? ?? ?? ?? 8B ?? C7 05 ?? ?? ?? ?? 01 00 00 00",
    20,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the coarse loading state variable used by load transition logic.
define_sig_init!(
    init_coarse_load_state_ptr,
    COARSE_LOAD_STATE_PTR_SIG,
    26,
    "8A C1 C3 90 90 90 90 90 90 90 90 90 90 90 90 90 0F BE 05 ?? ?? ?? ?? 83 F8 ??",
    19,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of a loading transition latch updated around scene fades.
define_sig_init!(
    init_loading_active_latch_ptr,
    LOADING_ACTIVE_LATCH_PTR_SIG,
    24,
    "A0 ?? ?? ?? ?? 84 C0 74 ?? FE C8 B9 0A 00 00 00 A2 ?? ?? ?? ?? 0F BE C0",
    1,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the global rendering fade level/state word.
define_sig_init!(
    init_rendering_state_ptr,
    RENDERING_STATE_PTR_SIG,
    16,
    "66 81 3D ?? ?? ?? ?? 00 10 7D ?? A1 ?? ?? ?? ??",
    3,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the loading screen state variable (0-3).
define_sig_init!(
    init_loading_screen_state_ptr,
    LOADING_SCREEN_STATE_PTR_SIG,
    14,
    "A0 ?? ?? ?? ?? 53 33 DB 3A C3 75 61 6A 18",
    1,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the address of the loading screen fade counter variable (0-15).
define_sig_init!(
    init_loading_fade_counter_ptr,
    LOADING_FADE_COUNTER_PTR_SIG,
    14,
    "FE C0 3C 0F A2 ?? ?? ?? ?? 7D ?? 0F BE D0",
    5,
    u32,
    Address,
    |raw| Address::new(raw as u64)
);

// Contains the level data offset (int8_t) to the level vars area.
define_sig_init!(
    init_level_data_vars_offset,
    LEVEL_DATA_VARS_OFFSET_SIG,
    10,
    "8B 43 ?? 85 C0 74 0B 8B 0D ??",
    2,
    i8,
    i64,
    i64::from
);

// Contains the var offset (uint8_t) to the phase var in Cruella 4.
define_sig_init!(
    init_c4_stage_offset,
    LEVEL_DATA_VARS_C4_STAGE_OFFSET_SIG,
    10,
    "8B 7A ?? 8D 34 49 0F BF ?? ??",
    2,
    i8,
    i64,
    i64::from
);

// Contains the offset actor offset (uint8_t) to the actor type field.
define_sig_init!(
    init_portal_actor_type_offset,
    ACTOR_TYPE_OFFSET_SIG,
    14,
    "?? 83 79 ?? 00 74 ?? 66 83 79 ?? 00 74 ??",
    3,
    i8,
    i64,
    i64::from
);

// Contains the actor offset (uint32_t) to the "is animating" flag.
define_sig_init!(
    init_portal_animation_offset,
    ACTOR_ANIMATING_OFFSET_SIG,
    16,
    "8B 8E ?? ?? ?? ?? 8B 96 ?? ?? ?? ?? 80 CC 08 89",
    2,
    i32,
    i64,
    i64::from
);

/// Builds all required addresses and offsets from process signatures.
pub fn build_memory_layout(
    process: &Process,
    module: (Address, u64),
    settings: &Settings,
) -> Option<MemoryLayout> {
    // TODO: Dynamically resolve remaining offsets
    let game_state_flags_ptr = init_game_state_flags_ptr(process, module, settings)?;
    let level_select_countdown_ptr = init_level_select_countdown_ptr(process, module, settings)?;
    let rendering_state_ptr = init_rendering_state_ptr(process, module, settings);
    let fade_counter_ptr = game_state_flags_ptr.add_signed(-0x4754);
    let level_end_ptr = init_level_end_ptr(process, module, settings)?;
    let level_data_ptr = init_level_data_ptr(process, module, settings)?;
    let level_id_ptr = init_level_id_ptr(process, module, settings)?;
    let first_entity_ptr = init_first_entity_ptr(process, module, settings)?;
    let load_state_ptr = init_load_state_ptr(process, module, settings)?;
    let load_phase_ptr = init_load_phase_ptr(process, module, settings);
    let coarse_load_state_ptr = init_coarse_load_state_ptr(process, module, settings);
    let loading_active_latch_ptr = init_loading_active_latch_ptr(process, module, settings);
    let loading_screen_state_ptr = init_loading_screen_state_ptr(process, module, settings);
    let loading_fade_counter_ptr = init_loading_fade_counter_ptr(process, module, settings);
    let loading_fade_delay_ptr = loading_screen_state_ptr.map(|address| address.add(0x20));
    let unload_delay_counter_ptr = init_unload_delay_counter_ptr(process, module, settings);
    let screen_fade_duration_ptr = loading_active_latch_ptr.map(|address| address.add_signed(-3));
    let screen_fade_counter_ptr = loading_active_latch_ptr.map(|address| address.add_signed(-2));
    let level_select_state_ptr = loading_screen_state_ptr.map(|address| address.add(1));
    let level_select_fade_counter_ptr = loading_screen_state_ptr.map(|address| address.add(3));
    let menu_fade_counter_1_ptr =
        loading_screen_state_ptr.map(|address| address.add_signed(-0x107));
    let menu_fade_counter_2_ptr =
        loading_screen_state_ptr.map(|address| address.add_signed(-0x106));
    let menu_fade_timer_ptr = loading_screen_state_ptr.map(|address| address.add(0x17));
    let level_data_vars_offset = init_level_data_vars_offset(process, module, settings)?;
    let c4_stage_offset = init_c4_stage_offset(process, module, settings)?;
    let portal_actor_type_offset = init_portal_actor_type_offset(process, module, settings)?;
    let portal_animation_offset = init_portal_animation_offset(process, module, settings)?;

    Some(MemoryLayout {
        game_state_flags_ptr,
        level_select_countdown_ptr,
        rendering_state_ptr,
        fade_counter_ptr,
        screen_fade_duration_ptr,
        screen_fade_counter_ptr,
        level_select_state_ptr,
        level_select_fade_counter_ptr,
        menu_fade_counter_1_ptr,
        menu_fade_counter_2_ptr,
        menu_fade_timer_ptr,
        level_end_ptr,
        level_id_ptr,
        level_data_ptr,
        level_data_vars_offset,
        c4_stage_offset,
        first_entity_ptr,
        load_state_ptr,
        load_phase_ptr,
        coarse_load_state_ptr,
        loading_active_latch_ptr,
        loading_screen_state_ptr,
        loading_fade_counter_ptr,
        loading_fade_delay_ptr,
        unload_delay_counter_ptr,
        portal_actor_type_offset,
        portal_animation_offset,
    })
}

/// Reads a typed value at a signature-relative offset and logs an error when discovery fails.
fn read_sig_value<T: Pod, const N: usize>(
    process: &Process,
    module: (Address, u64),
    signature: &Signature<N>,
    signature_offset: u64,
    _settings: &Settings,
    step: &str,
) -> Option<T> {
    read_value_at_signature(process, module, signature, signature_offset).or_else(|| {
        log_error!(
            "memory",
            "Memory layout discovery failed at {} (base={:#X}, size={:#X}).",
            step,
            module.0.value(),
            module.1
        );

        None
    })
}

/// Resolves the address of the boss stage variable in Cruella 4's level data.
fn resolve_c4_boss_stage_ptr(process: &Process, layout: &MemoryLayout) -> Option<Address> {
    let to_addr = |raw: u32| Address::new(raw as u64);

    let level_data_vars_ptr = to_addr(read_value_safe::<u32>(process, layout.level_data_ptr)?)
        .add_signed(layout.level_data_vars_offset);

    Some(
        to_addr(read_value_safe::<u32>(process, level_data_vars_ptr)?)
            .add_signed(layout.c4_stage_offset),
    )
}

/// Reads the current game state values from memory using the resolved layout.
pub fn read_game_state(process: &Process, layout: &MemoryLayout) -> Option<MemoryState> {
    let game_state_flags = read_value_safe::<u32>(process, layout.game_state_flags_ptr)?;
    let level_select_countdown = read_value_safe::<u8>(process, layout.level_select_countdown_ptr)?;
    let rendering_state = read_optional_value::<u16>(process, layout.rendering_state_ptr);
    let fade_counter = read_value_safe::<u8>(process, layout.fade_counter_ptr).unwrap_or(0);
    let screen_fade_duration = read_optional_value::<u8>(process, layout.screen_fade_duration_ptr);
    let screen_fade_counter = read_optional_value::<u8>(process, layout.screen_fade_counter_ptr);
    let level_select_state = read_optional_value::<u8>(process, layout.level_select_state_ptr);
    let level_select_fade_counter =
        read_optional_value::<u8>(process, layout.level_select_fade_counter_ptr);
    let menu_fade_counter_1 = read_optional_value::<u8>(process, layout.menu_fade_counter_1_ptr);
    let menu_fade_counter_2 = read_optional_value::<u8>(process, layout.menu_fade_counter_2_ptr);
    let menu_fade_timer = read_optional_value::<u8>(process, layout.menu_fade_timer_ptr);
    let level_end = read_value_safe::<i32>(process, layout.level_end_ptr)?;
    let level_id = read_value_safe::<i32>(process, layout.level_id_ptr)?;
    let load_state = read_value_safe::<u8>(process, layout.load_state_ptr)?;
    let coarse_load_state = read_optional_value::<u8>(process, layout.coarse_load_state_ptr);
    let loading_active_latch = read_optional_value::<u8>(process, layout.loading_active_latch_ptr);
    let loading_screen_state = read_optional_value::<u8>(process, layout.loading_screen_state_ptr);
    let loading_fade_counter = read_optional_value::<u8>(process, layout.loading_fade_counter_ptr);
    let loading_fade_delay = read_optional_value::<u32>(process, layout.loading_fade_delay_ptr);
    let unload_delay_counter = read_optional_value::<u32>(process, layout.unload_delay_counter_ptr);
    let black_overlay_alpha_fp12 = compute_black_overlay_alpha_fp12(&FadeAlphaInputs {
        game_state_flags,
        rendering_state,
        level_select_countdown,
        fade_counter,
        coarse_load_state,
        loading_active_latch,
        loading_screen_state,
        loading_fade_counter,
        unload_delay_counter,
        screen_fade_counter,
        level_select_state,
        level_select_fade_counter,
        menu_fade_counter_1,
        menu_fade_counter_2,
        menu_fade_timer,
    });

    let boss_stage = if level_id == 19 {
        read_optional_value::<i32>(process, resolve_c4_boss_stage_ptr(process, layout)).unwrap_or(0)
    } else {
        0
    };

    Some(MemoryState {
        game_state_flags,
        level_select_countdown,
        rendering_state,
        black_overlay_alpha_fp12,
        fade_counter,
        screen_fade_duration,
        screen_fade_counter,
        level_select_state,
        level_select_fade_counter,
        menu_fade_counter_1,
        menu_fade_counter_2,
        menu_fade_timer,
        level_end,
        level_id,
        boss_stage,
        load_state,
        coarse_load_state,
        loading_active_latch,
        loading_screen_state,
        loading_fade_counter,
        loading_fade_delay,
        unload_delay_counter,
    })
}
