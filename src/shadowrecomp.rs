use asr::{Address, Process, signature::Signature};
use bytemuck::Pod;

use crate::settings::Settings;
use crate::util::{
    define_sig_init, log_error, read_optional_value, read_value_at_signature, read_value_safe,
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

#[derive(Copy, Clone)]
/// Holds resolved addresses and offsets needed to read runtime game state.
pub struct MemoryLayout {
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
    pub game_mode: u32,
    pub stage_action: u8,
    pub stage_completed: u8,
    pub stage_id: u16,
    pub boss_hp: f32,
    pub hud_status: u8,
    pub in_cutscene: u8,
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
    let in_cutscene: Address = Address::new(0x10054C910);

    Some(MemoryLayout {
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        in_cutscene,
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
    let in_cutscene= read_value_safe::<u8>(process, layout.in_cutscene)?;
    
    Some(MemoryState {
        game_mode,
        stage_action,
        stage_completed,
        stage_id,
        boss_hp,
        hud_status,
        in_cutscene,
    })
}
