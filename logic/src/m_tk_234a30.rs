//! FFX config menu: option callbacks, cursor navigation, and drawing.
use crate::prelude::*;

mod menu_config_item {
    pub const COUNT: u32 = 0x4;
    pub const SELECTION: u32 = 0x8;
    pub const ENABLED: u32 = 0xc;
    pub const INITIALIZE: u32 = 0x10;
    pub const APPLY: u32 = 0x14;
    pub const TITLE: u32 = 0x18;
    pub const OPTIONS: u32 = 0x1c;
}

mod flag_rec {
    pub const RECT: u32 = 0x0;
    pub const X08: u32 = 0x8;
    pub const X0C: u32 = 0xc;
    pub const X10: u32 = 0x10;
    pub const X14: u32 = 0x14;
    pub const SIZE: u32 = 0x18;
}

mod save_menu {
    pub const FLAGS: u32 = 0x0;
}

mod task {
    pub const STEP: u32 = 0x1c;
}

pub fn menu_config_load_layout(c: &mut Ctx) {
    if call::<i32>(c, F_FFXGetHddEnable, &[]) == 1 {
        call::<()>(c, F_TkMn2GetCommonPlate, &[
            g_TkMenuConfigRowPlate.into(),
            g_TkMenuConfigSeqRectCnameplt.into(),
            g_TkMenuConfigSeqColCnameplt0.into(),
            g_TkMenuConfigSeqColCnameplt1.into(),
            0xCC.into(),
            0xCD.into(),
        ]);
        let n = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuConfigSeqNumCnameplt.into()]);
        c.set_int(g_TkMenuConfigRowStepY, n);
    } else {
        call::<()>(c, F_TkMn2GetCommonPlate, &[
            g_TkMenuConfigRowPlate.into(),
            g_TkMenuConfigSeqRectCnamepltNonHdd.into(),
            g_TkMenuConfigSeqColCnameplt0.into(),
            g_TkMenuConfigSeqColCnameplt1.into(),
            0xCC.into(),
            0xCD.into(),
        ]);
        let n = call::<i32>(c, F_TkMn2SeqGetNum, &[g_TkMenuConfigSeqNumCnamepltNonHdd.into()]);
        c.set_int(g_TkMenuConfigRowStepY, n);
    }
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuConfigSeqRectCchoplt.into(), g_TkMenuConfigRowRect.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuConfigSeqRectCbline.into(), g_TkMenuConfigCbLineRect.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuConfigSeqRectCscroll.into(), g_TkMenuConfigScrollRect.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuConfigSeqPosCchoplt.into(), g_TkMenuConfigRowPos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuConfigSeqPosCname.into(), g_TkMenuConfigOptionPos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuConfigSeqPosCbline.into(), g_TkMenuConfigCbLinePos.into()]);
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMenuConfigSeqColCbline0.into()]);
    c.set_int(g_TkMenuConfigCbLineColor0, v);
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMenuConfigSeqColCbline1.into()]);
    c.set_int(g_TkMenuConfigCbLineColor1, v);
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMenuConfigSeqColHelpplt0.into()]);
    c.set_int(g_TkMenuConfigPlateColorA, v);
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMenuConfigSeqColHelpplt1.into()]);
    c.set_int(g_TkMenuConfigPlateColorB, v);
}

pub fn menu_config_get_sound_mode(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    c.set_int(o + menu_config_item::ENABLED, 1);
    if (c.int(p + save_menu::FLAGS) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
    call::<()>(c, F_TkRefreshSoundMode, &[]);
}

pub fn menu_config_set_sound_mode(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    match c.int(o + menu_config_item::SELECTION) {
        1 => {
            c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFF7F_u32 as i32);
            c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFFFE_u32 as i32);
        }
        _ => {
            c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFF7F_u32 as i32);
            c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 1);
        }
    }
    call::<()>(c, F_TkRefreshSoundMode, &[]);
}

pub fn menu_config_get_bit8(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    c.set_int(o + menu_config_item::ENABLED, 1);
    if ((c.int(p + save_menu::FLAGS) >> 8) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_option1(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    let q = menu_config_get_row(c, 1);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x100);
        c.set_int(q + menu_config_item::ENABLED, 1);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFEFF_u32 as i32);
        c.set_int(q + menu_config_item::ENABLED, 0);
    }
}

pub fn menu_config_get_bit9(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    let flags = c.int(p + save_menu::FLAGS);
    c.set_int(o + menu_config_item::ENABLED, if ((flags >> 8) & 1) != 0 { 1 } else { 0 });
    if ((flags >> 9) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_bit9(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    c.set_int(o + menu_config_item::ENABLED, if (c.int(p + save_menu::FLAGS) >> 8) & 1 != 0 { 1 } else { 0 });
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x200);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFDFF_u32 as i32);
    }
}

pub fn menu_config_get_bit5(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    let flags = c.int(p + save_menu::FLAGS);
    if ((flags >> 5) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
    c.set_int(o + menu_config_item::ENABLED, 1);
    if ((flags >> 8) & 1) == 0 {
        c.set_int(o + menu_config_item::ENABLED, 0);
    }
}

pub fn menu_config_set_bit5(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x20);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFFDF_u32 as i32);
    }
}

pub fn menu_config_get_bit1(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 1) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 1);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 0);
    }
}

pub fn menu_config_set_bit1(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFFFD_u32 as i32);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 2);
    }
}

pub fn menu_config_get_bit10(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 10) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_bit10(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x400);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFBFF_u32 as i32);
    }
}

pub fn menu_config_get_bit11(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 11) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_bit11(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x800);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFF7FF_u32 as i32);
    }
}

pub fn menu_config_get_bit6(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 6) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_bit6(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x40);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFFBF_u32 as i32);
    }
}

pub fn menu_config_get_vibration(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 4) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
    call::<()>(c, F_TkSetControlerActuatorMode, &[]);
    let n = call::<i32>(c, F_TkGetControlerActuatorCount, &[0.into(), 0.into()]);
    c.set_int(o + menu_config_item::ENABLED, if n == 0 { 0 } else { 1 });
}

pub fn menu_config_set_vibration(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if c.int(o + menu_config_item::SELECTION) == 0 {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) | 0x10);
    } else {
        c.set_int(p + save_menu::FLAGS, c.int(p + save_menu::FLAGS) & 0xFFFFFFEF_u32 as i32);
    }
    call::<()>(c, F_TkSetControlerActuatorMode, &[]);
}

pub fn menu_config_get_english(c: &mut Ctx, o: u32) {
    if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 1 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
}

pub fn menu_config_set_english(c: &mut Ctx, o: u32) {
    if c.int(o + menu_config_item::SELECTION) == 0 {
        call::<()>(c, F_MsSetSaveConfigEnglish, &[1.into()]);
    } else {
        call::<()>(c, F_MsSetSaveConfigEnglish, &[0.into()]);
    }
}

pub fn menu_config_get_hdd(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    if ((c.int(p + save_menu::FLAGS) >> 13) & 1) != 0 {
        c.set_int(o + menu_config_item::SELECTION, 0);
    } else {
        c.set_int(o + menu_config_item::SELECTION, 1);
    }
    if call::<i32>(c, F_hdd_install_error_get, &[]) == 3 {
        c.set_int(o + menu_config_item::ENABLED, 0);
    } else {
        let r = call::<i32>(c, F_get_hdd_inst_info, &[]);
        c.set_int(o + menu_config_item::ENABLED, if r == 1 { r } else { 0 });
    }
}

pub fn menu_config_set_hdd(c: &mut Ctx, o: u32) {
    let p: u32 = call(c, F_MsGetSaveMenu, &[]);
    call::<u32>(c, F_TkGetFFXCofingAdrs, &[]);
    let f: i32 = if c.int(o + menu_config_item::SELECTION) == 0 { 1 } else { 0 };
    let flags = c.int(p + save_menu::FLAGS);
    c.set_int(p + save_menu::FLAGS, (flags & 0xFFFFDFFF_u32 as i32) | (f.wrapping_shl(13)));
    call::<()>(c, F_TkRefreshHDD, &[]);
}

pub fn menu_config_get_row(c: &mut Ctx, i: i32) -> u32 {
    let list = c.word(g_TkMenuConfigRowList);
    c.word(list.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn menu_config_cursor_prev(c: &mut Ctx) {
    loop {
        let cur = c.u8(g_TkMenuConfigCursor).wrapping_sub(1);
        c.set_u8(g_TkMenuConfigCursor, cur);
        if (cur as i8) < 0 {
            let rows = c.int(g_TkMenuConfigRows);
            c.set_u8(g_TkMenuConfigCursor, rows.wrapping_sub(1) as u8);
        }
        let idx = c.i8(g_TkMenuConfigCursor) as i32;
        let list = c.word(g_TkMenuConfigRowList);
        let row = c.word(list.wrapping_add((idx as u32).wrapping_mul(4)));
        if c.int(row + menu_config_item::ENABLED) == 1 {
            break;
        }
    }
}

pub fn menu_config_cursor_next(c: &mut Ctx) {
    loop {
        let cur = c.u8(g_TkMenuConfigCursor) as i32;
        let next = cur.wrapping_add(1);
        c.set_u8(g_TkMenuConfigCursor, next as u8);
        if ((next as u8) as i8) as i32 >= c.int(g_TkMenuConfigRows) {
            c.set_u8(g_TkMenuConfigCursor, 0);
        }
        let idx = c.i8(g_TkMenuConfigCursor) as i32;
        let list = c.word(g_TkMenuConfigRowList);
        let row = c.word(list.wrapping_add((idx as u32).wrapping_mul(4)));
        if c.int(row + menu_config_item::ENABLED) == 1 {
            break;
        }
    }
}

pub fn tk_menu_ctrl_config(c: &mut Ctx, t: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as u32;
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as u32;
    if call::<i32>(c, F_TkGetControlerActuatorCount, &[0.into(), 0.into()]) == 0 {
        c.set_int(g_TkMenuConfigVibrationItemEnabled, 0);
        menu_config_cursor_next(c);
        menu_config_cursor_prev(c);
    } else {
        c.set_int(g_TkMenuConfigVibrationItemEnabled, 1);
    }
    let step_p = t + task::STEP;
    match c.int(step_p) {
        0 => c.set_int(step_p, 1),
        1 => c.set_int(step_p, 2),
        2 => c.set_int(step_p, 3),
        3 => {
            if (rep & 0x1000) != 0 {
                call::<()>(c, F_SndSepPlaySimple, &[0x80000001_u32.into()]);
                menu_config_cursor_prev(c);
            } else if (rep & 0x4000) != 0 {
                call::<()>(c, F_SndSepPlaySimple, &[0x80000001_u32.into()]);
                menu_config_cursor_next(c);
            } else {
                if (trg & 0x8000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000001_u32.into()]);
                    let idx = c.i8(g_TkMenuConfigCursor) as i32;
                    let list = c.word(g_TkMenuConfigRowList);
                    let r = c.word(list.wrapping_add((idx as u32).wrapping_mul(4)));
                    let sel = c.int(r + menu_config_item::SELECTION).wrapping_sub(1);
                    c.set_int(r + menu_config_item::SELECTION, sel);
                    if sel < 0 {
                        let count = c.int(r + menu_config_item::COUNT);
                        c.set_int(r + menu_config_item::SELECTION, count.wrapping_sub(1));
                    }
                    let apply = c.word(r + menu_config_item::APPLY);
                    call::<()>(c, apply, &[r.into()]);
                }
                if (trg & 0x2000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x80000001_u32.into()]);
                    let idx = c.i8(g_TkMenuConfigCursor) as i32;
                    let list = c.word(g_TkMenuConfigRowList);
                    let r = c.word(list.wrapping_add((idx as u32).wrapping_mul(4)));
                    let sel = c.int(r + menu_config_item::SELECTION).wrapping_add(1);
                    c.set_int(r + menu_config_item::SELECTION, sel);
                    if sel >= c.int(r + menu_config_item::COUNT) {
                        c.set_int(r + menu_config_item::SELECTION, 0);
                    }
                    let apply = c.word(r + menu_config_item::APPLY);
                    call::<()>(c, apply, &[r.into()]);
                }
                if (trg & 0x40) != 0 {
                    c.set_int(step_p, 4);
                }
            }
        }
        4 => {
            if c.int(g_TkMenuConfigEnglish) != call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) {
                c.set_int(step_p, 6);
            } else {
                call::<()>(c, F_SndSepPlaySimple, &[0x80000004_u32.into()]);
                c.set_int(step_p, 5);
            }
        }
        5 => c.set_int(step_p, 11),
        6 => {
            let msg = call::<u32>(c, F_TkMenuConfigMes, &[0x22.into()]);
            let win = call::<u32>(c, F_MenuSubCmd_OpenC, &[msg.into(), 0.into(), 0.into()]);
            c.set_word(g_TkMenuConfigWindows, win);
            let lang = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
            call::<()>(c, F_TOSwapInternationalEnvInit, &[lang.into()]);
            c.set_int(step_p, 7);
        }
        7 => {
            if call::<i32>(c, F_TOSwapInternationalEnvExecNonBlock, &[]) == 1 {
                c.set_int(step_p, 8);
            }
        }
        8 => {
            let lang = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
            call::<()>(c, F_TOSwapInternationalEnvInitMenu, &[lang.into()]);
            c.set_int(step_p, 9);
        }
        9 => {
            if call::<i32>(c, F_TOSwapInternationalEnvExecMenu, &[]) == 1 {
                c.set_int(step_p, 10);
            }
        }
        10 => {
            call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
            c.set_int(step_p, 11);
        }
        11 => {
            call::<()>(c, F_TkMenuMainSleepMenu, &[10.into()]);
            call::<()>(c, F_TkMenuMainActiveMenu, &[1.into(), 0.into()]);
            call::<()>(c, F_TOClearAllEntries, &[]);
        }
        _ => {}
    }
}

pub fn menu_config_draw_cursor(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    call::<()>(c, F_TkMn2DrawHandCursor, &[a.into(), b.into(), cc.into()]);
}

pub fn menu_config_draw_option_row(c: &mut Ctx, x: i32, y: i32, idx: i32) {
    with_stack(c, flag_rec::SIZE, |c, p| {
        for i in 0u32..6 {
            let off = i.wrapping_mul(4);
            let w = c.word(g_TkMenuConfigRowPlate.wrapping_add(off));
            c.set_word(p.wrapping_add(off), w);
        }
        let cfg = menu_config_get_row(c, idx);
        let rect1 = c.i16(p + flag_rec::RECT + 2) as i32;
        c.set_u16(p + flag_rec::RECT + 2, rect1.wrapping_add(y) as i16 as u16);
        let rect0 = c.i16(p + flag_rec::RECT) as i32;
        c.set_u16(p + flag_rec::RECT, rect0.wrapping_add(x) as i16 as u16);
        let step_y = c.int(g_TkMenuConfigRowStepY);
        let rect1 = c.i16(p + flag_rec::RECT + 2) as i32;
        let add = idx.wrapping_mul(step_y.wrapping_sub(5));
        c.set_u16(p + flag_rec::RECT + 2, rect1.wrapping_add(add) as i16 as u16);
        call::<()>(c, F_TkMn2DrawCommonPlateR, &[p.into()]);

        let mut sx = c.i16(p + flag_rec::RECT) as i32 + c.i16(g_TkMenuConfigOptionPos) as i32;
        let mut sy = c.i16(p + flag_rec::RECT + 2) as i32 + c.i16(g_TkMenuConfigOptionPos + 2) as i32;
        let title = c.u16(cfg + menu_config_item::TITLE) as i32;
        let mes = call::<u32>(c, F_TkMenuConfigMes, &[title.into()]);
        call::<()>(c, F_TkMn2DrawMesL, &[sx.into(), sy.into(), mes.into(), 0.into()]);
        if idx == c.i8(g_TkMenuConfigCursor) as i32 {
            menu_config_draw_cursor(c, sx, sy, 0);
        }

        let rect0 = c.i16(p + flag_rec::RECT) as i32;
        c.set_u16(p + flag_rec::RECT, (rect0.wrapping_add(c.i16(g_TkMenuConfigRowPos) as i32)) as i16 as u16);
        let rect1 = c.i16(p + flag_rec::RECT + 2) as i32;
        c.set_u16(p + flag_rec::RECT + 2, (rect1.wrapping_add(c.i16(g_TkMenuConfigRowPos + 2) as i32)) as i16 as u16);
        c.set_u16(p + flag_rec::RECT + 4, c.i16(g_TkMenuConfigRowRect + 4) as u16);
        c.set_u16(p + flag_rec::RECT + 6, c.i16(g_TkMenuConfigRowRect + 6) as u16);
        c.set_int(p + flag_rec::X08, c.int(g_TkMenuConfigPlateColorA));
        c.set_int(p + flag_rec::X0C, c.int(g_TkMenuConfigPlateColorB));
        c.set_int(p + flag_rec::X10, 0xD8);
        c.set_int(p + flag_rec::X14, 0xD9);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[p.into()]);

        let dim: i32 = if c.int(cfg + menu_config_item::ENABLED) == 0 { 1 } else { 0 };
        let mut i = 0;
        while i < c.int(cfg + menu_config_item::COUNT) {
            let msg = c.u16(cfg + menu_config_item::OPTIONS + (i as u32).wrapping_mul(4)) as i32;
            let count = c.int(cfg + menu_config_item::COUNT);
            sx = c.i16(p + flag_rec::RECT) as i32
                + (i.wrapping_add(1)).wrapping_mul(c.i16(g_TkMenuConfigRowRect + 4) as i32)
                    .wrapping_div(count.wrapping_add(1));
            sy = c.i16(p + flag_rec::RECT + 2) as i32 + c.i16(g_TkMenuConfigRowPos + 2) as i32;
            let str_ = call::<u32>(c, F_TkMenuConfigMes, &[msg.into()]);
            let w = call::<u16>(c, F_TkMn2StringWidth, &[str_.into()]) as i32;
            sx = sx.wrapping_sub(w.wrapping_div(2));
            call::<()>(c, F_TkMn2DrawMesL, &[sx.into(), sy.into(), str_.into(), dim.into()]);
            if i == c.int(cfg + menu_config_item::SELECTION) && c.int(cfg + menu_config_item::ENABLED) != 0 {
                call::<()>(c, F_TkMn2DrawEntryBar, &[idx.into(), sx.into(), sy.into(), w.into()]);
            }
            if idx == c.i8(g_TkMenuConfigCursor) as i32 && i == c.int(cfg + menu_config_item::SELECTION) {
                let help = call::<u32>(c, F_TkMenuConfigHelp, &[msg.into()]);
                call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
            }
            i = i.wrapping_add(1);
        }
    });
}

pub fn menu_config_draw_rows(c: &mut Ctx, _unused: i32) {
    let mut i = 0;
    while i < c.int(g_TkMenuConfigRows) {
        menu_config_draw_option_row(c, 0, 0, i);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        i = i.wrapping_add(1);
    }
}

pub fn menu_config_draw(c: &mut Ctx, a0: i32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    menu_config_draw_rows(c, a0);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_config_select_row_list(c: &mut Ctx) {
    if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 {
        if call::<i32>(c, F_FFXGetHddEnable, &[]) == 1 {
            c.set_int(g_TkMenuConfigRows, 10);
            c.set_word(g_TkMenuConfigRowList, g_TkMenuConfigRowListJpHdd);
        } else {
            c.set_int(g_TkMenuConfigRows, 9);
            c.set_word(g_TkMenuConfigRowList, g_TkMenuConfigRowListJpNoHdd);
        }
    } else {
        if call::<i32>(c, F_FFXGetHddEnable, &[]) == 1 {
            c.set_int(g_TkMenuConfigRows, 9);
            c.set_word(g_TkMenuConfigRowList, g_TkMenuConfigRowListOtherLangHdd);
        } else {
            c.set_int(g_TkMenuConfigRows, 8);
            c.set_word(g_TkMenuConfigRowList, g_TkMenuConfigRowListOtherLangNoHdd);
        }
    }
    menu_config_load_layout(c);
}

pub fn menu_config_open(c: &mut Ctx, task: u32) {
    let lang = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
    c.set_int(g_TkMenuConfigEnglish, lang);
    c.set_int(task + task::STEP, 0);
    c.set_u8(g_TkMenuConfigCursor, 0);
    let mut i = 0;
    while i < c.int(g_TkMenuConfigRows) {
        let list = c.word(g_TkMenuConfigRowList);
        let record = c.word(list.wrapping_add((i as u32).wrapping_mul(4)));
        let init = c.word(record + menu_config_item::INITIALIZE);
        call::<()>(c, init, &[record.into()]);
        i = i.wrapping_add(1);
    }
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuConfigSeqScene4.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuConfigSeqScene17.into()]);
}

pub fn menu_config_stop_scenes(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuConfigSeqScene4.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMenuConfigSeqScene17.into()]);
}

pub fn menu_config_remove_nop(c: &mut Ctx) {}

game! {
    F_MenuConfig_LoadLayout => menu_config_load_layout();
    F_MenuConfig_GetSoundMode => menu_config_get_sound_mode(u32);
    F_MenuConfig_SetSoundMode => menu_config_set_sound_mode(u32);
    F_MenuConfig_GetBit8 => menu_config_get_bit8(u32);
    F_MenuConfig_SetOption1 => menu_config_set_option1(u32);
    F_MenuConfig_GetBit9 => menu_config_get_bit9(u32);
    F_MenuConfig_SetBit9 => menu_config_set_bit9(u32);
    F_MenuConfig_GetBit5 => menu_config_get_bit5(u32);
    F_MenuConfig_SetBit5 => menu_config_set_bit5(u32);
    F_MenuConfig_GetBit1 => menu_config_get_bit1(u32);
    F_MenuConfig_SetBit1 => menu_config_set_bit1(u32);
    F_MenuConfig_GetBit10 => menu_config_get_bit10(u32);
    F_MenuConfig_SetBit10 => menu_config_set_bit10(u32);
    F_MenuConfig_GetBit11 => menu_config_get_bit11(u32);
    F_MenuConfig_SetBit11 => menu_config_set_bit11(u32);
    F_MenuConfig_GetBit6 => menu_config_get_bit6(u32);
    F_MenuConfig_SetBit6 => menu_config_set_bit6(u32);
    F_MenuConfig_GetVibration => menu_config_get_vibration(u32);
    F_MenuConfig_SetVibration => menu_config_set_vibration(u32);
    F_MenuConfig_GetEnglish => menu_config_get_english(u32);
    F_MenuConfig_SetEnglish => menu_config_set_english(u32);
    F_MenuConfig_GetHdd => menu_config_get_hdd(u32);
    F_MenuConfig_SetHdd => menu_config_set_hdd(u32);
    F_MenuConfig_GetRow => menu_config_get_row(i32) -> u32;
    F_MenuConfig_CursorPrev => menu_config_cursor_prev();
    F_MenuConfig_CursorNext => menu_config_cursor_next();
    F_TkMenuCtrlConfig => tk_menu_ctrl_config(u32);
    F_MenuConfig_DrawCursor => menu_config_draw_cursor(i32, i32, i32);
    F_MenuConfig_DrawOptionRow => menu_config_draw_option_row(i32, i32, i32);
    F_MenuConfig_DrawRows => menu_config_draw_rows(i32);
    F_MenuConfig_Draw => menu_config_draw(i32);
    F_MenuConfig_SelectRowList => menu_config_select_row_list();
    F_MenuConfig_Open => menu_config_open(u32);
    F_MenuConfig_StopScenes => menu_config_stop_scenes();
    F_MenuConfig_RemoveNop => menu_config_remove_nop();
}
