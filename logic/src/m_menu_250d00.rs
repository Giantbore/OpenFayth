//! Menu help screen control/draw and HDD menu entry helpers.
use crate::prelude::*;

mod task {
    pub const CONTROL_STEP: u32 = 28;
}

pub fn tk_menu_ctrl_help(c: &mut Ctx, o: u32) {
    call::<()>(c, F_TOMenuGetControlPad, &[]);
    call::<()>(c, F_TOMenuGetControlPadRep, &[]);
    call::<()>(c, F_TOMenuGetControlPadTrg, &[]);

    let step = c.int(o + task::CONTROL_STEP);
    match step {
        0 | 1 => {
            if step == 0 {
                c.set_int(o + task::CONTROL_STEP, 1);
            }
            let first_read_end = call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]);
            if first_read_end != 0 {
                let param = c.int(g_TkMenuHelpParam);
                if param == 0 {
                    let start_func = c.word(g_MenuHelpStartFunc);
                    call::<()>(c, start_func, &[1i32.into()]);
                    c.set_int(g_TkMenuHelpAppliedParam, 0);
                } else {
                    let start_func = c.word(g_MenuHelpStartFunc);
                    call::<()>(c, start_func, &[param.into()]);
                    let applied = c.int(g_TkMenuHelpParam);
                    c.set_int(g_TkMenuHelpAppliedParam, applied);
                }
                c.set_int(o + task::CONTROL_STEP, 2);
            }
        }
        2 | 3 => {
            if step == 2 {
                c.set_int(o + task::CONTROL_STEP, 3);
            }
            let step_func = c.word(g_MenuHelpStepFunc);
            call::<()>(c, step_func, &[]);
        }
        _ => {}
    }
}

pub fn tk_menu_help_draw_ext(c: &mut Ctx) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(
        c,
        F_TODrawBoxXYWHC2,
        &[
            0i32.into(),
            0i32.into(),
            0x200i32.into(),
            0x1A0i32.into(),
            0x80000000u32.into(),
            0x80000000u32.into(),
        ],
    );
    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
    let draw_func = c.word(g_MenuHelpDrawFunc);
    call::<()>(c, draw_func, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TODapsDraw, &[]);
}

pub fn hdd_menu_enter(c: &mut Ctx) {
    c.set_int(g_TkMenuHelpAppliedParam, 0);
    c.set_int(g_TkMenuHelpParamLow, 0);
    let enter_func = c.word(g_HddMenuEnterFunc);
    call::<()>(c, enter_func, &[]);
}

pub fn tk_menu_help_set_param(c: &mut Ctx, t: u32, v: i32) {
    c.set_int(g_TkMenuHelpParam, v & 0xFFFF);
    c.set_int(g_TkMenuHelpParamLow, v & 0xFFF);
    c.set_int(t + task::CONTROL_STEP, 0);
}

pub fn hdd_menu_func(c: &mut Ctx) {
    let func = c.word(g_HddMenuFunc);
    call::<()>(c, func, &[]);
}

pub fn to_menu_term_help(c: &mut Ctx) {
    let param_low = c.int(g_TkMenuHelpParamLow);
    if param_low == 3 {
        call::<()>(c, F_SndSepPlaySimple, &[0x8000006Cu32.into()]);
    } else {
        call::<()>(c, F_SndSepPlaySimple, &[0x80000004u32.into()]);
    }
    call::<()>(c, F_TkMenuMainSleepMenu, &[11i32.into()]);
    let applied = c.int(g_TkMenuHelpAppliedParam);
    if applied == 0 {
        call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
    }
    c.set_int(g_TkMenuHelpParamLow, 0);
}

game! {
    F_TkMenuCtrlHelp => tk_menu_ctrl_help(u32);
    F_TkMenuHelpDrawExt => tk_menu_help_draw_ext();
    F_HddMenuEnter => hdd_menu_enter();
    F_TkMenuHelpSetParam => tk_menu_help_set_param(u32, i32);
    F_HddMenuFunc => hdd_menu_func();
    F_TOMenuTermHelp => to_menu_term_help();
}
