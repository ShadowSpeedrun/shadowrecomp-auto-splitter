use asr::{Address, Process, signature::Signature};
use bytemuck::Pod;

use crate::settings::Settings;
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

#[derive(Copy, Clone)]
/// Holds resolved addresses and offsets needed to read runtime game state.
pub struct MemoryLayout {
    pub game_time: Address,
    pub game_mode: Address,
    pub stage_action: Address,
    pub stage_completed: Address,
    pub stage_id: Address,
    pub boss_hp: Address,
    pub hud_status: Address,
    pub in_cutscene: Address,
}

#[derive(Copy, Clone, Default)]
/// Represents the current values used by autosplitter logic each tick.
pub struct MemoryState {
    pub game_time: f32,
    pub game_mode: u32,
    pub stage_action: u8,
    pub stage_completed: u8,
    pub stage_id: u16,
    pub boss_hp: f32,
    pub hud_status: u8,
    pub in_cutscene: u8,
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
) -> Option<MemoryLayout> {
    let game_time: Address = Address::new(0x10054DDC4);
    let game_mode: Address = Address::new(0x1005022A4);
    let stage_action: Address = Address::new(0x1005496C0);
    let stage_completed: Address = Address::new(0x1005496D5);
    let stage_id: Address = Address::new(0x10054DDD8);
    let boss_hp: Address = Address::new(0x1005595EC);
    let hud_status: Address = Address::new(0x10054DE78);
    let in_cutscene: Address = Address::new(0x10054C910);

    Some(MemoryLayout {
        game_time,
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        in_cutscene,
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

/// Reads the current game state values from memory using the resolved layout.
pub fn read_game_state(process: &Process, layout: &MemoryLayout) -> Option<MemoryState> {
    let game_time: f32 = read_value_safe::<f32>(process, layout.game_time)?;
    let game_mode = read_value_safe::<u32>(process, layout.game_mode)?;
    let stage_action= read_value_safe::<u8>(process, layout.stage_action)?;
    let stage_completed= read_value_safe::<u8>(process, layout.stage_completed)?;
    let stage_id  = read_value_safe::<u16>(process, layout.stage_id)?;
    let boss_hp: f32 = read_value_safe::<f32>(process, layout.boss_hp)?;
    let hud_status= read_value_safe::<u8>(process, layout.hud_status)?;
    let in_cutscene= read_value_safe::<u8>(process, layout.in_cutscene)?;
    
    Some(MemoryState {
        game_time,
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        in_cutscene,
    })
}
