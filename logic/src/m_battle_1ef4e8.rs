//! Battle native script helpers (effect waits, status effects, command/effect signals, debug).

use crate::prelude::*;

mod btl_chr {
    pub const NORMAL_EFFECT_COUNT: u32 = 0xAD2;
    pub const HIT_EFFECT_COUNT: u32 = 0xAD3;
    pub const STONE_EFFECT_DONE: u32 = 0xAD7;
}

pub fn native_70bc_btl_wait_nom_eff(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let r = call::<i32>(
        c,
        F_Battle_FirstSelectedActor,
        &[battle_id.into(), v.into(), 0i32.into(), 1i32.into()],
    );
    c.set_int(p, r);
    r
}

pub fn native_70bc_btl_wait_nom_eff_poll(c: &mut Ctx, _ctx: u32, p: u32) -> i32 {
    let mut r: i32 = 5;
    let chr = call::<u32>(c, F_MsGetChr, &[c.int(p).into()]);
    if c.u8(chr + btl_chr::NORMAL_EFFECT_COUNT) != 0 {
        r = 0;
    }
    r
}

pub fn native_70d1_btl_get_nom_eff(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let actor = call::<i32>(
        c,
        F_Battle_FirstSelectedActor,
        &[battle_id.into(), v.into(), 0i32.into(), 1i32.into()],
    );
    let chr = call::<u32>(c, F_MsGetChr, &[actor.into()]);
    c.u8(chr + btl_chr::NORMAL_EFFECT_COUNT) as i32
}

pub fn native_7063_btl_wait_hit_effect(c: &mut Ctx, ctx: u32) -> i32 {
    let mut r: i32 = 5;
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let chr = call::<u32>(c, F_MsGetChr, &[battle_id.into()]);
    if c.u8(chr + btl_chr::HIT_EFFECT_COUNT) != 0 {
        r = 0;
    }
    r
}

pub fn native_70bd_btl_wait_hit_eff(c: &mut Ctx, a: u32, p: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let r = call::<i32>(
        c,
        F_Battle_FirstSelectedActor,
        &[battle_id.into(), v.into(), 0i32.into(), 1i32.into()],
    );
    c.set_int(p, r);
    r
}

pub fn native_70bd_btl_wait_hit_eff_poll(c: &mut Ctx, _ctx: u32, p: u32) -> i32 {
    let mut r: i32 = 5;
    let chr = call::<u32>(c, F_MsGetChr, &[c.int(p).into()]);
    if c.u8(chr + btl_chr::HIT_EFFECT_COUNT) != 0 {
        r = 0;
    }
    r
}

pub fn native_70d2_btl_get_hit_eff(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let actor = call::<i32>(
        c,
        F_Battle_FirstSelectedActor,
        &[battle_id.into(), v.into(), 0i32.into(), 1i32.into()],
    );
    let chr = call::<u32>(c, F_MsGetChr, &[actor.into()]);
    c.u8(chr + btl_chr::HIT_EFFECT_COUNT) as i32
}

pub fn native_7060_btl_set_stat_eff(c: &mut Ctx, ctx: u32) -> i32 {
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(battle_id_addr);
    if id != 0xFF {
        call::<()>(c, F_MsStatusEffectCheck, &[(id as i32).into()]);
    }
    0
}

pub fn native_7061_btl_clear_stat_eff(c: &mut Ctx, ctx: u32) -> i32 {
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(battle_id_addr);
    if id != 0xFF {
        call::<i32>(c, F_MsStatusEffectClear, &[(id as i32).into()]);
    }
    0
}

pub fn native_70ef_btl_set_eff_signal(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let actor = call::<i32>(
        c,
        F_Battle_FirstSelectedActor,
        &[battle_id.into(), y.into(), 0i32.into(), 1i32.into()],
    );
    call::<()>(c, F_MsEffectSendSignal, &[actor.into(), x.into()]);
    0
}

pub fn native_7104_btl_set_command_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_MsComBufAdd, &[z.into(), y.into(), x.into()])
}

pub fn native_7105_btl_wait_stone(c: &mut Ctx, ctx: u32) -> i32 {
    let mut r: i32 = 5;
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    let chr = call::<u32>(c, F_MsGetChr, &[battle_id.into()]);
    if c.u8(chr + btl_chr::STONE_EFFECT_DONE) == 0 {
        r = 0;
    }
    r
}

pub fn native_7116_btl_set_summon_defense_effect(c: &mut Ctx, a: u32) -> i32 {
    let battle_id_addr = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(battle_id_addr) as i32;
    call::<i32>(c, F_MsEffectSetGuard, &[battle_id.into()])
}

pub fn native_9000_debug_print(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_printf, &[g_AtelTestPrintMsg.into()]);
    0
}

pub fn ms_native_get_build_date_string(_c: &mut Ctx) -> u32 {
    g_MsNativeBuildDateString
}

game! {
    F_Native_70bc_btlWaitNomEff => native_70bc_btl_wait_nom_eff(u32, u32, u32) -> i32;
    F_Native_70bc_btlWaitNomEff_Poll => native_70bc_btl_wait_nom_eff_poll(u32, u32) -> i32;
    F_Native_70d1_btlGetNomEff => native_70d1_btl_get_nom_eff(u32, u32, u32) -> i32;
    F_Native_7063_btlWaitHitEffect => native_7063_btl_wait_hit_effect(u32) -> i32;
    F_Native_70bd_btlWaitHitEff => native_70bd_btl_wait_hit_eff(u32, u32, u32) -> i32;
    F_Native_70bd_btlWaitHitEff_Poll => native_70bd_btl_wait_hit_eff_poll(u32, u32) -> i32;
    F_Native_70d2_btlGetHitEff => native_70d2_btl_get_hit_eff(u32, u32, u32) -> i32;
    F_Native_7060_btlSetStatEff => native_7060_btl_set_stat_eff(u32) -> i32;
    F_Native_7061_btlClearStatEff => native_7061_btl_clear_stat_eff(u32) -> i32;
    F_Native_70ef_btlSetEffSignal => native_70ef_btl_set_eff_signal(u32, u32, u32) -> i32;
    F_Native_7104_btlSetCommandEffect => native_7104_btl_set_command_effect(u32, u32, u32) -> i32;
    F_Native_7105_btlWaitStone => native_7105_btl_wait_stone(u32) -> i32;
    F_Native_7116_btlSetSummonDefenseEffect => native_7116_btl_set_summon_defense_effect(u32) -> i32;
    F_Native_9000_DebugPrint => native_9000_debug_print() -> i32;
    F_MsNativeGetBuildDateString => ms_native_get_build_date_string() -> u32;
}
