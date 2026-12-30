//! Atel native script functions 0x023a-0x025a: sound, pause and soft-reset flags, HDD and save-menu options,
//! message windows, language mode and message speed.
use crate::prelude::*;

mod actor {
    pub const CHARACTERS: u32 = 0xaf4;
    pub const MODEL_IDS: u32 = 0xb04;
    pub const ATTACHMENT_MASK: u32 = 0xb14;
    pub const FLAGS38: u32 = 0x38;
}

mod ev_game {
    pub const F210_W: u32 = 0x210;
}

mod mes_win {
    pub const EXTRA_TYPE_FLAGS: u32 = 0x28;
}

mod save_menu {
    pub const OPTIONS_FLAGS: u32 = 0x0;
    pub const OPTIONS_MASK: u32 = 0x0;
}

mod atel_op {
    pub const ARGS_V0: u32 = 0x0;
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

pub fn native_023a_set_dolby(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetDolby, &[v.into()]);
    1
}

pub fn native_023d_set_start_game(c: &mut Ctx) -> i32 {
    call::<()>(c, F_MsSetSaveStartGame, &[]);
    call::<i32>(c, F_MsBattleReadData, &[]);
    call::<i32>(c, F_TkCdReadSync, &[0i32.into()]);
    1
}

pub fn native_023e_sep_lock(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_SndSepLock, &[v.into()]);
    v
}

pub fn native_023f_set_shape_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_AtelSetShapeEnable, &[v.into()]);
    v
}

pub fn native_0240_set_weapon_invisible(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    if x != 0 {
        x = 1;
    }
    call::<()>(c, F_MsChangeWeaponInvisible, &[y.into(), x.into()]);
    x
}

pub fn native_0241_set_pause_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let w = c.int(g + ev_game::F210_W);
    c.set_int(g + ev_game::F210_W, (w & !8) | (on << 3));
    on
}

pub fn native_024d_set_soft_reset_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let g = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let w = c.int(g + ev_game::F210_W);
    c.set_int(g + ev_game::F210_W, (w & !0x40) | (on << 6));
    on
}

pub fn native_0242_get_hdd_status(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_get_hdd_inst_info, &[])
}

pub fn native_0243_get_hdd_install_error(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_hdd_install_error_get, &[])
}

pub fn native_0244_chr_field_mode_update(c: &mut Ctx) -> i32 {
    call::<()>(c, F_op_et_chr_field_mode_update, &[]);
    1
}

pub fn native_0245_et_bind_default_set_bit11(c: &mut Ctx) -> i32 {
    call::<()>(c, F_EtBindDefault_setBit11, &[]);
    1
}

pub fn native_0246_et_bind_default_clear_bit13(c: &mut Ctx) -> i32 {
    call::<()>(c, F_EtBindDefault_clearBit13, &[]);
    1
}

pub fn native_0247_et_bind_default_set_bit13(c: &mut Ctx) -> i32 {
    call::<()>(c, F_EtBindDefault_setBit13, &[]);
    1
}

pub fn native_0248_et_bind_default_clear_bit12(c: &mut Ctx) -> i32 {
    call::<()>(c, F_EtBindDefault_clearBit12, &[]);
    1
}

pub fn native_0249_et_bind_default_set_bit12(c: &mut Ctx) -> i32 {
    call::<()>(c, F_EtBindDefault_setBit12, &[]);
    1
}

pub fn native_024a_set_hdd_config(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    let flags = menu + save_menu::OPTIONS_MASK;
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let v = c.word(flags);
    c.set_word(flags, (v & !0x2000) | ((on as u32) << 13));
    call::<()>(c, F_TkRefreshHDD, &[]);
    on
}

pub fn native_024b_chr_set_hide_event(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut x = pop_int(c, a, ctx);
    let i = pop_int(c, a, ctx);
    if x != 0 {
        x = 1;
    }
    let mask = c.u16(a + actor::ATTACHMENT_MASK) as i32;
    if (mask.wrapping_shr(i as u32) & 1) != 0 {
        let index = i as u32;
        if c.u16(a + actor::MODEL_IDS + index.wrapping_mul(2)) != 0xff {
            let chr = c.word(a + actor::CHARACTERS + index.wrapping_mul(4));
            if chr != 0 {
                call::<i32>(c, F_Ch_SetHideEvent, &[chr.into(), x.into()]);
            }
        }
    }
    x
}

pub fn native_024c_force_disable_hide(c: &mut Ctx, a: u32) -> i32 {
    let raw = c.int(a + actor::FLAGS38);
    c.set_int(a + actor::FLAGS38, raw | 0x1000);
    1
}

pub fn native_0253_get_lang(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_FFXGetLang, &[])
}

pub fn native_0255_save_menu_get_bits1415(c: &mut Ctx) -> i32 {
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    (c.int(menu + save_menu::OPTIONS_FLAGS) >> 14) & 3
}

pub fn native_0254_save_menu_set_bits1415(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    let flags = menu + save_menu::OPTIONS_MASK;
    let v = pop_int(c, a, ctx);
    let old = c.word(flags);
    c.set_word(flags, (old & !0xc000) | (((v & 3) as u32) << 14));
    call::<()>(c, F_AbmapBuildInitialSave, &[g_SaveAbilityMap.into()]);
    v
}

pub fn native_0256_msg_win_set_flag28(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let win = call::<u32>(c, F_AtelGetMesWinWork, &[v.into()]);
    c.set_int(win + mes_win::EXTRA_TYPE_FLAGS, 0x8000);
    v
}

pub fn native_0257_msg_win_clear_field28(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let win = call::<u32>(c, F_AtelGetMesWinWork, &[v.into()]);
    c.set_int(win + mes_win::EXTRA_TYPE_FLAGS, 0);
    v
}

pub fn native_0258_set_english_mode(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let on = (pop_int(c, a, ctx) != 0) as i32;
    let current = call::<i32>(c, F_TkGetSaveConfigEnglish, &[]);
    if on != current {
        c.set_int(op + atel_op::ARGS_V0, 0);
        call::<()>(c, F_MsSetSaveConfigEnglish, &[on.into()]);
        let now = call::<i32>(c, F_TkGetSaveConfigEnglish, &[]);
        call::<()>(c, F_TOSwapInternationalEnvInit, &[now.into()]);
    } else {
        c.set_int(op + atel_op::ARGS_V0, -1);
    }
}

pub fn native_0258_set_english_mode_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = 0;
    if c.int(op + atel_op::ARGS_V0) == 0 {
        if call::<i32>(c, F_TOSwapInternationalEnvExec, &[]) != 0 {
            r = 5;
            c.set_int(op + atel_op::ARGS_V0, -1);
        }
    } else {
        r = 5;
    }
    r
}

pub fn native_0259_set_scale(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let f = pop_float(c, a, ctx);
    let speed = pop_int(c, a, ctx);
    call::<()>(c, F_TkSetMessageSpeed, &[speed.into(), f.into()]);
    f
}

pub fn native_025a_get_asia_mode(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_TkGetAsiaMode, &[])
}

game! {
    F_Native_023a_SetDolby => native_023a_set_dolby(u32, u32, u32) -> i32;
    F_Native_023d_SetStartGame => native_023d_set_start_game() -> i32;
    F_Native_023e_SepLock => native_023e_sep_lock(u32, u32, u32) -> i32;
    F_Native_023f_SetShapeEnable => native_023f_set_shape_enable(u32, u32, u32) -> i32;
    F_Native_0240_SetWeaponInvisible => native_0240_set_weapon_invisible(u32, u32, u32) -> i32;
    F_Native_0241_SetPauseEnable => native_0241_set_pause_enable(u32, u32, u32) -> i32;
    F_Native_024d_SetSoftResetEnable => native_024d_set_soft_reset_enable(u32, u32, u32) -> i32;
    F_Native_0242_GetHddStatus => native_0242_get_hdd_status() -> i32;
    F_Native_0243_GetHddInstallError => native_0243_get_hdd_install_error() -> i32;
    F_Native_0244_ChrFieldModeUpdate => native_0244_chr_field_mode_update() -> i32;
    F_Native_0245_EtBindDefaultSetBit11 => native_0245_et_bind_default_set_bit11() -> i32;
    F_Native_0246_EtBindDefaultClearBit13 => native_0246_et_bind_default_clear_bit13() -> i32;
    F_Native_0247_EtBindDefaultSetBit13 => native_0247_et_bind_default_set_bit13() -> i32;
    F_Native_0248_EtBindDefaultClearBit12 => native_0248_et_bind_default_clear_bit12() -> i32;
    F_Native_0249_EtBindDefaultSetBit12 => native_0249_et_bind_default_set_bit12() -> i32;
    F_Native_024a_SetHddConfig => native_024a_set_hdd_config(u32, u32, u32) -> i32;
    F_Native_024b_ChrSetHideEvent => native_024b_chr_set_hide_event(u32, u32, u32) -> i32;
    F_Native_024c_ForceDisableHide => native_024c_force_disable_hide(u32) -> i32;
    F_Native_0253_GetLang => native_0253_get_lang() -> i32;
    F_Native_0255_SaveMenuGetBits1415 => native_0255_save_menu_get_bits1415() -> i32;
    F_Native_0254_SaveMenuSetBits1415 => native_0254_save_menu_set_bits1415(u32, u32, u32) -> i32;
    F_Native_0256_MsgWinSetFlag28 => native_0256_msg_win_set_flag28(u32, u32, u32) -> i32;
    F_Native_0257_MsgWinClearField28 => native_0257_msg_win_clear_field28(u32, u32, u32) -> i32;
    F_Native_0258_SetEnglishMode => native_0258_set_english_mode(u32, u32, u32);
    F_Native_0258_SetEnglishMode_Poll => native_0258_set_english_mode_poll(u32, u32) -> i32;
    F_Native_0259_SetScale => native_0259_set_scale(u32, u32, u32) -> f32;
    F_Native_025a_GetAsiaMode => native_025a_get_asia_mode() -> i32;
}
