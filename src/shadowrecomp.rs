use asr::{Address, Process, signature::Signature};
use bytemuck::Pod;

use crate::settings::Settings;
use crate::util::{
    define_sig_init, log_error, read_value_safe,
};

/// Known boss levels used for boss end cutscene split detection.
pub const BOSS_LEVEL_IDS: [u16; 17] =
    [
         210, //Black Bull LH
         310, //Egg Breaker CC
         410, //Heavy Dog
         411, //Egg Breaker MM
         412, //Black Bull DR
         510, //Blue Falcon
         511, //Egg Breaker IJ
         610, //Black Doom GUN
         611, //Sonic And Diablon GUN
         612, //Egg Dealer BC
         613, //Sonic And Diablon BC
         614, //Egg Dealer LH
         615, //Egg Dealer CF
         616, //Black Doom CF
         617, //Black Doom FH
         618, //Sonic And Diablon FH
         710 //Devil Doom
    ];

/// Known boss levels used for boss end cutscene split detection.
pub const BOSS_CUTSCENE_EVENT_IDS: [u16; 17] =
    [
        2201, //Black Bull LH
        3011, //Egg Breaker CC
        4111, //Heavy Dog
        4311, //Egg Breaker MM
        4411, //Black Bull DR
        5011, //Blue Falcon
        5211, //Egg Breaker IJ
        7001, //Sonic And Diablon GUN
        7101, //Black Doom GUN
        7201, //Sonic And Diablon BC
        7301, //Egg Dealer BC
        7401, //Egg Dealer LH (Solo)
        7501, //Egg Dealer LH (Omega)
        7601, //Egg Dealer CF
        7701, //Black Doom CF
        7801, //Sonic And Diablon FH
        7901  //Black Doom FH
    ];

#[derive(Copy, Clone)]
/// Holds resolved addresses and offsets needed to read runtime game state.
pub struct MemoryLayout {
    pub game_mode: Address,
    pub stage_action: Address,
    pub stage_completed: Address,
    pub stage_id: Address,
    pub boss_hp: Address,
    pub hud_status: Address,
    pub event_id: Address,
    pub event_active: Address
}

#[derive(Copy, Clone, Default)]
/// Represents the current values used by autosplitter logic each tick.
pub struct MemoryState {
    pub game_mode: u32,
    pub stage_action: u8,
    pub stage_completed: u8,
    pub stage_id: u16,
    pub boss_hp: f32,
    pub hud_status: u8,
    pub event_id: u16,
    pub event_active: u8
}

/// Builds all required addresses and offsets from process signatures.
pub fn build_memory_layout(
    process: &Process,
    module: (Address, u64),
) -> Option<MemoryLayout> {
    let game_mode: Address = Address::new(0x1005022A4);
    let stage_action: Address = Address::new(0x1005496C0);
    let stage_completed: Address = Address::new(0x1005496D5);
    let stage_id: Address = Address::new(0x10054DDD8);
    let boss_hp: Address = Address::new(0x1005595EC);
    let hud_status: Address = Address::new(0x10054DE78);
    let event_id: Address = Address::new(0x10054D4B0);
    let event_active: Address = Address::new(0x10054D481);

    Some(MemoryLayout {
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        event_id,
        event_active
    })
}

/// Reads the current game state values from memory using the resolved layout.
pub fn read_game_state(process: &Process, layout: &MemoryLayout) -> Option<MemoryState> {
    let game_mode = read_value_safe::<u32>(process, layout.game_mode)?;
    let stage_action= read_value_safe::<u8>(process, layout.stage_action)?;
    let stage_completed= read_value_safe::<u8>(process, layout.stage_completed)?;
    let stage_id  = read_value_safe::<u16>(process, layout.stage_id)?;
    let boss_hp: f32 = read_value_safe::<f32>(process, layout.boss_hp)?;
    let hud_status= read_value_safe::<u8>(process, layout.hud_status)?;
    let event_id= read_value_safe::<u16>(process, layout.event_id)?;
    let event_active= read_value_safe::<u8>(process, layout.event_active)?;
    
    Some(MemoryState {
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        event_id,
        event_active
    })
}
