//! Field-script opcode handlers (random, worker enable/disable, battle/save status).
use crate::prelude::*;

mod actor {
    pub const FLAGS34: u32 = 0x34;
}

mod actor_flags {
    pub const ENABLED: u32 = 1 << 1;
}

pub fn native_00a6_random(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let k = if n > 0 { n } else { 1i32 };
    let r = call::<i32>(c, F_brnd, &[2i32.into()]);
    let prod = call::<i64>(c, F___muldi3, &[((r as u16) as i64).into(), (k as i64).into()]);
    (prod >> 16) as i32
}

pub fn native_00a9_random16(c: &mut Ctx) -> i32 {
    let r = call::<i32>(c, F_brnd, &[2i32.into()]);
    r & 0xFFFF
}

pub fn native_00a7_worker_disable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let t = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let flags = c.word(t + actor::FLAGS34);
    c.set_word(t + actor::FLAGS34, flags & !actor_flags::ENABLED);
    0
}

pub fn native_00a8_worker_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let t = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let flags = c.word(t + actor::FLAGS34);
    c.set_word(t + actor::FLAGS34, flags | actor_flags::ENABLED);
    1
}

pub fn native_00aa_set_battle_status(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetBattleStatus, &[v.into()]);
    v
}

pub fn native_00da_get_battle_status(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetBattleStatus, &[])
}

pub fn native_00e2_set_battle_status_sys(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_SetSaveEvent13Bit1, &[v.into()]);
    v
}

pub fn native_00e1_get_battle_status_sys(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_AtelGetBattleStatusSys, &[])
}

pub fn native_00ac_set_save_dic_value(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetSaveLocationArea, &[v.into()]);
    v
}

pub fn native_00ad_set_save_dic_index(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetSaveDicIndex, &[v.into()]);
    v
}

pub fn native_00ae_get_save_dic(c: &mut Ctx) -> i32 {
    call::<u16>(c, F_AtelGetPlaceId, &[]) as i32
}

pub fn native_00af_set_battle_scene_group(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetBattleSceneGroup, &[v.into()]);
    v
}

pub fn native_00b0_get_battle_scene_group(c: &mut Ctx) -> i32 {
    call::<u8>(c, F_AtelGetBattleSceneGroup, &[]) as i32
}

game! {
    F_Native_00a6_Random => native_00a6_random(u32, u32, u32) -> i32;
    F_Native_00a9_Random16 => native_00a9_random16() -> i32;
    F_Native_00a7_WorkerDisable => native_00a7_worker_disable(u32, u32, u32) -> i32;
    F_Native_00a8_WorkerEnable => native_00a8_worker_enable(u32, u32, u32) -> i32;
    F_Native_00aa_SetBattleStatus => native_00aa_set_battle_status(u32, u32, u32) -> i32;
    F_Native_00da_GetBattleStatus => native_00da_get_battle_status() -> i32;
    F_Native_00e2_SetBattleStatusSys => native_00e2_set_battle_status_sys(u32, u32, u32) -> i32;
    F_Native_00e1_GetBattleStatusSys => native_00e1_get_battle_status_sys() -> i32;
    F_Native_00ac_SetSaveDicValue => native_00ac_set_save_dic_value(u32, u32, u32) -> i32;
    F_Native_00ad_SetSaveDicIndex => native_00ad_set_save_dic_index(u32, u32, u32) -> i32;
    F_Native_00ae_GetSaveDic => native_00ae_get_save_dic() -> i32;
    F_Native_00af_SetBattleSceneGroup => native_00af_set_battle_scene_group(u32, u32, u32) -> i32;
    F_Native_00b0_GetBattleSceneGroup => native_00b0_get_battle_scene_group() -> i32;
}
