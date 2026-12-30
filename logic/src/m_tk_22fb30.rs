//! Limit menu: the Limit (overdrive) window and its ability list, the state machine that drives them, and the scene setup.
use crate::prelude::*;

/// Table of the menu list rows (MenuListRow, 4 bytes each).
const SYS_TBL: u32 = 0x01D5_7300;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    /// control.step and control.check share this word.
    pub const CONTROL_STEP: u32 = 0x1c;
    pub const CONTROL_CHECK: u32 = 0x1c;
    pub const START_ARG: u32 = 0x20;
    pub const STATE: u32 = 0x28;
    pub const RESULTS: u32 = 0x2c;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const FIRST_ROW: u32 = 0x32;
    pub const TARGET_ROW: u32 = 0x34;
    pub const GROUP: u32 = 0x36;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const OWNER: u32 = 0x3f;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
    pub const LEARN_PLAYER: u32 = 0x58;
    pub const LEARN_ACTIVE: u32 = 0x5c;
}

mod menu_list_row {
    pub const ID: u32 = 0;
    pub const B2: u32 = 2;
    pub const B3: u32 = 3;
}

mod command_entry {
    pub const ID: u32 = 2;
}

mod flag_rec {
    pub const RECT: u32 = 0;
}

/// Address of element `i` of an array of 32-bit values.
fn word_at(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(4))
}

/// Address of menu list row `i`.
fn list_row(i: i32) -> u32 {
    SYS_TBL.wrapping_add((i as u32).wrapping_mul(4))
}

fn play(c: &mut Ctx, handle: u32) {
    call::<()>(c, F_SndSepPlaySimple, &[handle.into()]);
}

/// `table[window->selection].id`, for the window kept in the global `global`.
fn selected_row_id(c: &Ctx, global: u32) -> i32 {
    let w = c.word(global);
    let sel = c.i16(w + task::SELECTION) as i32;
    c.u16(list_row(sel) + menu_list_row::ID) as i32
}

/// Clamps the selection to the last item.
fn clamp_selection(c: &mut Ctx, o: u32) {
    let sel = c.i16(o + task::SELECTION) as i32;
    let count = c.u16(o + task::ITEM_COUNT) as i32;
    if sel >= count {
        c.set_u16(o + task::SELECTION, (count - 1) as u16);
    }
}

pub fn tk_mn2_draw_sel_items_help(c: &mut Ctx, t: u32) {
    let mut r: u32 = 0;
    let sel = c.i16(t + task::SELECTION) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if sel < count {
        let e = list_row(sel);
        let id = c.u16(e + menu_list_row::ID);
        let b2 = c.u8(e + menu_list_row::B2);
        match b2 {
            18 => {
                if id != 0 {
                    r = call::<u32>(c, F_TkMn2GetItemHelp, &[id.into()]);
                }
            }
            11..=16 => {
                if id != 0 {
                    r = call::<u32>(c, F_TkMn2GetAbilityHelp, &[id.into()]);
                }
            }
            1 | 4 | 5 | 6 | 7 => {
                if id != 0 {
                    r = call::<u32>(c, F_TkMn2GetCommandHelp, &[id.into()]);
                }
            }
            2 => {
                if id != 0xF {
                    r = call::<u32>(c, F_MsGetMenuChrInfo, &[id.into(), 0i32.into()]);
                } else {
                    r = call::<u32>(c, F_TkMn2GetCommandHelp, &[0x30FFi32.into()]);
                }
            }
            3 => {
                let a = id as i32 + 0x1033;
                r = call::<u32>(c, F_TkMenuMenu1Help, &[a.into()]);
            }
            _ => {}
        }
    }
    call::<()>(c, F_TkMenuSetHelpMessage, &[r.into()]);
}

/// End of a downward scroll (transition finished): moves the cursor with the rows.
fn finish_scroll_back(c: &mut Ctx, o: u32) {
    c.set_u16(o + task::TRANSITION, 0);
    let sel = c.i16(o + task::SELECTION) as i32;
    let fr = c.i16(o + task::FIRST_ROW) as i32;
    let tg = c.i16(o + task::TARGET_ROW) as i32;
    c.set_u16(o + task::SELECTION, (sel - (fr - tg) * 2) as u16);
    let tg = c.i16(o + task::TARGET_ROW);
    c.set_u16(o + task::FIRST_ROW, tg as u16);
    tk_mn2_draw_sel_items_help(c, o);
    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[1i32.into()]);
}

pub fn tk_mn2_ctrl_sel_items_window(c: &mut Ctx, o: u32) {
    let statep = o + task::STATE;
    let s5 = call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let s4 = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let mut s2 = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let mut state = c.int(statep);
    loop {
        match state {
            0 | 1 => {
                tk_mn2_draw_sel_items_help(c, o);
                c.set_int(statep, 2);
                return;
            }
            2 => {
                call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[1i32.into()]);
                if (s2 & s4) == 0 {
                    return;
                }
                c.set_int(statep, 3);
                state = 3;
                continue;
            }
            3 => {
                let mut row = (c.i16(o + task::SELECTION) as i32) >> 1;
                let maxrow = ((c.u16(o + task::ITEM_COUNT) as i32) + 1) >> 1;
                if (s2 & 0x20) != 0 {
                    if c.word(o + task::CONTROL_CHECK) != 0 {
                        let check = c.word(o + task::CONTROL_CHECK);
                        let sel = c.i16(o + task::SELECTION) as i32;
                        let step = c.i8(o + task::SELECTION_STEP) as i32;
                        let r = call::<i32>(c, check, &[o.into(), sel.into(), step.into()]);
                        if r < 0 {
                            return;
                        }
                        if r == 0 {
                            play(c, 0x8000_0003);
                            return;
                        }
                    }
                    if c.u8(o + task::PLAY_SOUND) != 0 {
                        play(c, 0x8000_0001);
                    }
                    c.set_int(statep, 12);
                    return;
                }
                if (s2 & 0x40) != 0 {
                    play(c, 0x8000_0004);
                    c.set_int(statep, 14);
                    return;
                }
                if (s2 & 0x8000) != 0 {
                    let sel = c.i16(o + task::SELECTION) as i32;
                    if (sel & 1) == 0 {
                        return;
                    }
                    play(c, 0x8000_0001);
                    let sel = c.i16(o + task::SELECTION) as i32;
                    c.set_u16(o + task::SELECTION, (sel & !1) as u16);
                    tk_mn2_draw_sel_items_help(c, o);
                    return;
                }
                if (s2 & 0x2000) != 0 {
                    let sel = c.i16(o + task::SELECTION) as i32;
                    if (sel & 1) != 0 {
                        return;
                    }
                    let count = c.u16(o + task::ITEM_COUNT) as i32;
                    if sel < count - 1 {
                        c.set_u16(o + task::SELECTION, (sel | 1) as u16);
                    } else {
                        if row == 0 {
                            return;
                        }
                        c.set_u16(o + task::SELECTION, (sel - 1) as u16);
                    }
                    play(c, 0x8000_0001);
                    tk_mn2_draw_sel_items_help(c, o);
                    return;
                }
                if (s4 & 1) != 0 && s5 == 1 && row > 0 {
                    let first = c.i16(o + task::FIRST_ROW) as i32;
                    let ext = c.u16(o + task::EXTENT) as i32;
                    let mut dst = first - ext;
                    if dst < 0 {
                        dst = 0;
                    }
                    if dst == first {
                        return;
                    }
                    c.set_u16(o + task::TARGET_ROW, dst as u16);
                    play(c, 0x8000_0001);
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[0i32.into()]);
                    state = 6;
                    continue;
                }
                if (s4 & 2) != 0 && s5 == 2 && row < maxrow - 1 {
                    let ext = c.u16(o + task::EXTENT) as i32;
                    let lim = maxrow - ext;
                    let first = c.i16(o + task::FIRST_ROW) as i32;
                    let mut dst = first + ext;
                    if dst >= lim {
                        dst = lim;
                        if dst < 0 {
                            dst = 0;
                        }
                    }
                    if dst == first {
                        return;
                    }
                    c.set_u16(o + task::TARGET_ROW, dst as u16);
                    play(c, 0x8000_0001);
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[0i32.into()]);
                    state = 10;
                    continue;
                }
                if (s4 & 0x1000) != 0 && row > 0 {
                    row -= 1;
                    play(c, 0x8000_0001);
                    let sel = c.i16(o + task::SELECTION) as i32;
                    c.set_u16(o + task::SELECTION, (sel - 2) as u16);
                    tk_mn2_draw_sel_items_help(c, o);
                    let first = c.i16(o + task::FIRST_ROW) as i32;
                    if row >= first {
                        return;
                    }
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[0i32.into()]);
                    state = 4;
                    continue;
                }
                if (s4 & 0x4000) != 0 && row < maxrow - 1 {
                    play(c, 0x8000_0001);
                    let sel = c.i16(o + task::SELECTION) as i32;
                    let count = c.u16(o + task::ITEM_COUNT) as i32;
                    if sel < count - 2 {
                        c.set_u16(o + task::SELECTION, (sel + 2) as u16);
                        row += 1;
                    } else {
                        c.set_u16(o + task::SELECTION, (sel + 1) as u16);
                        row += 1;
                    }
                    tk_mn2_draw_sel_items_help(c, o);
                    let first = c.i16(o + task::FIRST_ROW) as i32;
                    let ext = c.u16(o + task::EXTENT) as i32;
                    if row < first + ext {
                        return;
                    }
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[0i32.into()]);
                    state = 8;
                    continue;
                }
                return;
            }
            4 => {
                c.set_u16(o + task::TRANSITION, 0x1000);
                c.set_int(statep, 5);
                let v = (c.i16(o + task::FIRST_ROW) as i32 - 1) as u16;
                c.set_u16(o + task::FIRST_ROW, v);
                c.set_u16(o + task::TARGET_ROW, v);
                s2 = 0;
                state = 5;
                continue;
            }
            5 => {
                let tr = (c.i16(o + task::TRANSITION) as i32 - 0x333) as i16;
                c.set_u16(o + task::TRANSITION, tr as u16);
                if tr as i32 <= 0 || (s2 & 0x1000) != 0 {
                    s2 = 0;
                    finish_scroll_back(c, o);
                    c.set_int(statep, 3);
                    state = 3;
                    continue;
                }
                return;
            }
            6 => {
                c.set_u16(o + task::TRANSITION, 0x1000);
                c.set_int(statep, 7);
                state = 7;
                continue;
            }
            7 => {
                let tr = (c.i16(o + task::TRANSITION) as i32 - 0x111) as i16;
                c.set_u16(o + task::TRANSITION, tr as u16);
                if tr as i32 <= 0 {
                    s2 = 0;
                    finish_scroll_back(c, o);
                    c.set_int(statep, 3);
                    state = 3;
                    continue;
                }
                return;
            }
            8 => {
                c.set_u16(o + task::TRANSITION, (-0x1000i32) as u16);
                c.set_int(statep, 9);
                let v = (c.i16(o + task::FIRST_ROW) as i32 + 1) as u16;
                c.set_u16(o + task::FIRST_ROW, v);
                c.set_u16(o + task::TARGET_ROW, v);
                s2 = 0;
                state = 9;
                continue;
            }
            9 => {
                let tr = (c.i16(o + task::TRANSITION) as i32 + 0x333) as i16;
                c.set_u16(o + task::TRANSITION, tr as u16);
                if tr as i32 >= 0 || (s2 & 0x4000) != 0 {
                    c.set_u16(o + task::TRANSITION, 0);
                    let sel = c.i16(o + task::SELECTION) as i32;
                    let fr = c.i16(o + task::FIRST_ROW) as i32;
                    let tg = c.i16(o + task::TARGET_ROW) as i32;
                    c.set_u16(o + task::SELECTION, (sel + (tg - fr) * 2) as u16);
                    let tg = c.i16(o + task::TARGET_ROW);
                    c.set_u16(o + task::FIRST_ROW, tg as u16);
                    tk_mn2_draw_sel_items_help(c, o);
                    clamp_selection(c, o);
                    s2 = 0;
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[1i32.into()]);
                    c.set_int(statep, 3);
                    state = 3;
                    continue;
                }
                return;
            }
            10 => {
                c.set_u16(o + task::TRANSITION, (-0x1000i32) as u16);
                c.set_int(statep, 11);
                state = 11;
                continue;
            }
            11 => {
                let tr = (c.i16(o + task::TRANSITION) as i32 + 0x111) as i16;
                c.set_u16(o + task::TRANSITION, tr as u16);
                if tr as i32 >= 0 {
                    c.set_u16(o + task::TRANSITION, 0);
                    let sel = c.i16(o + task::SELECTION) as i32;
                    let fr = c.i16(o + task::FIRST_ROW) as i32;
                    let tg = c.i16(o + task::TARGET_ROW) as i32;
                    c.set_u16(o + task::SELECTION, (sel + (tg - fr) * 2) as u16);
                    let tg = c.i16(o + task::TARGET_ROW);
                    c.set_u16(o + task::FIRST_ROW, tg as u16);
                    clamp_selection(c, o);
                    s2 = 0;
                    tk_mn2_draw_sel_items_help(c, o);
                    call::<i32>(c, F_TkMenuSetPlayerSwitchEnabled, &[1i32.into()]);
                    c.set_int(statep, 3);
                    state = 3;
                    continue;
                }
                return;
            }
            12 => {
                let step = c.i8(o + task::SELECTION_STEP) as i32;
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o.wrapping_add(task::RESULTS).wrapping_add((step as u32).wrapping_mul(2)), sel as u16);
                c.set_u8(o + task::SELECTION_STEP, (step + 1) as u8);
                c.set_int(statep, 13);
                return;
            }
            14 => {
                let step = c.i8(o + task::SELECTION_STEP) as i32;
                c.set_u8(o + task::SELECTION_STEP, (step - 1) as u8);
                c.set_int(statep, 15);
                return;
            }
            _ => return,
        }
    }
}

pub fn tk_menu_restart_window(c: &mut Ctx, o: u32) {
    if o != 0 {
        c.set_u8(o + task::SELECTION_STEP, 0);
        c.set_int(o + task::STATE, 1);
    }
}

pub fn menu_limit_mode_window_ctrl(c: &mut Ctx, o: u32) {
    if c.i8(o + task::SELECTION_STEP) == 0 {
        tk_mn2_ctrl_sel_items_window(c, o);
    }
}

pub fn menu_sel_list_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, idx: i32, mode: i32) {
    let mut y = y;
    if mode == 0 {
        let tr = c.i16(t + task::TRANSITION) as i32;
        y -= tr / 128;
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if idx < 0 || idx >= count {
        return;
    }
    call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 0x10i32.into()]);
    let o0 = c.i16(g_TkMenuWeaponAbilityIconOfs) as i32;
    let o1 = c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32;
    call::<()>(c, F_TkMn2DrawShapeXY, &[(x + o0 + 0x58).into(), (y + o1).into(), 0xD7i32.into()]);
    let e = list_row(idx);
    let b2 = c.u8(e + menu_list_row::B2);
    let b3 = c.u8(e + menu_list_row::B3);
    if b3 != 0 {
        match b2 {
            1 => {
                let id = c.u16(e + menu_list_row::ID) as i32;
                call::<()>(c, F_TkMenuDrawMenuCommand, &[id.into(), x.into(), y.into(), 0i32.into()]);
            }
            2 => {
                let id = c.u16(e + menu_list_row::ID) as i32;
                let mes = call::<u32>(c, F_AtelGetSummonNameforFinalBattleSelector, &[id.into()]);
                call::<()>(c, F_TkMn2DrawMesL, &[(x + 0xC).into(), (y + 1).into(), mes.into(), 0i32.into()]);
            }
            3 => {
                let id = c.u16(e + menu_list_row::ID) as i32;
                let mes = call::<u32>(c, F_TkMenuMenu1Mes, &[(id + 0x1033).into()]);
                call::<()>(c, F_TkMn2DrawMesL, &[(x + 0x1D).into(), (y + 1).into(), mes.into(), 0i32.into()]);
            }
            _ => {}
        }
    }
}

pub fn menu_sel_list_draw_rows(c: &mut Ctx, a: u32, b: i32, page: i32, x: i32, y: i32) {
    let mut r = page * 2 - 1;
    let mut l = page * 2 - 2;
    let mut y = y + c.i16(g_TkMenuSelListRowPos + 2) as i32;
    for _ in 0..9 {
        let row_x = c.i16(g_TkMenuSelListRowPos) as i32;
        menu_sel_list_draw_row(c, a, x + row_x, y, l, b);
        l += 2;
        let right_x = c.i16(g_TkMenuSelListRightColPos) as i32;
        menu_sel_list_draw_row(c, a, x + right_x, y, r, b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y += 0x20;
        r += 2;
    }
}

pub fn menu_sel_list_draw_cursor(c: &mut Ctx, t: u32, a1: i32, a2: i32) {
    let right_y = c.i16(g_TkMenuSelListRightColPos + 2) as i32;
    let sel = c.i16(t + task::SELECTION) as i32;
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let y = right_y + a2 + (((sel >> 1) - first) << 5);
    let x = if (sel & 1) != 0 {
        let right_x = c.i16(g_TkMenuSelListRightColPos) as i32;
        a1 + right_x
    } else {
        let row_x = c.i16(g_TkMenuSelListRowPos) as i32;
        a1 + row_x
    };
    call::<()>(c, F_TkMn2DrawHandCursor, &[x.into(), y.into(), 0i32.into()]);
}

pub fn menu_sel_list_draw_list(c: &mut Ctx, t: u32, unused: i32) {
    let y = c.i16(g_TkMenuSelListRightColPos + 2) as i32;
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let target = c.i16(t + task::TARGET_ROW) as i32;
    if first == target {
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xE0i32.into(), 0i32.into(), tr.into()]);
        let f = c.i16(t + task::FIRST_ROW) as i32;
        menu_sel_list_draw_rows(c, t, 0, f, 0, -0x20);
    } else {
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xE0i32.into(), 1i32.into(), tr.into()]);
        let f = c.i16(t + task::FIRST_ROW) as i32;
        menu_sel_list_draw_rows(c, t, 1, f, 0, -0x20);
        let tr = c.i16(t + task::TRANSITION) as i32;
        call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0xE0i32.into(), 2i32.into(), tr.into()]);
        let tg = c.i16(t + task::TARGET_ROW) as i32;
        let tr = c.i16(t + task::TRANSITION) as i32;
        let dy = -(tr * 0xE0) / 0x1000 - 0x20;
        menu_sel_list_draw_rows(c, t, 2, tg, 0, dy);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let bx = c.i16(g_TkMenuSelListScrollBarRect) as i32;
    let by = c.i16(g_TkMenuSelListScrollBarRect + 2) as i32;
    let bw = c.i16(g_TkMenuSelListScrollBarRect + 4) as i32;
    let bh = c.i16(g_TkMenuSelListScrollBarRect + 6) as i32;
    let fr = c.i16(t + task::FIRST_ROW) as i32;
    let ext = c.u16(t + task::EXTENT) as i32;
    let count = (c.u16(t + task::ITEM_COUNT) as i32 + 1) >> 1;
    call::<()>(
        c,
        F_TkMn2DrawVertBar,
        &[bx.into(), by.into(), bw.into(), bh.into(), fr.into(), ext.into(), count.into()],
    );
    let step = c.i8(t + task::SELECTION_STEP) as i32;
    if step >= 0 {
        menu_sel_list_draw_cursor(c, t, 0xC, 1);
    }
}

pub fn menu_limit_window_draw(c: &mut Ctx, t: u32) {
    let k = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    with_stack(c, 4, |c, scratch| {
        let st = call::<u32>(c, F_MsMenuStatusNum, &[0i32.into(), scratch.into()]);
        let off = call::<i32>(c, F_TkMenuGetCommandOffset, &[st.into(), 5i32.into(), k.into(), 0x48i32.into()]);
        let e = st.wrapping_add((off as u32).wrapping_mul(4));
        call::<()>(c, F_TkMenuDrawKick, &[]);
        call::<()>(c, F_TkMenuDrawKick, &[]);
        call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
        call::<()>(c, F_TkMn2DrawInitPacket, &[]);
        if c.int(t + task::LEARN_ACTIVE) != 0 {
            call::<()>(c, F_TkMn2DrawRectPlate, &[g_TkMenuLimitWindowPlate.into()]);
            let id = c.u16(e + command_entry::ID);
            let name = call::<u32>(c, F_TkMn2GetCommandName, &[id.into()]);
            c.set_word(scratch, name);
            let text = c.word(scratch);
            let w = call::<u16>(c, F_TkMn2StringWidth, &[text.into()]) as i32;
            let plate_x = c.i16(g_TkMenuLimitWindowPlate + flag_rec::RECT) as i32;
            let plate_y = c.i16(g_TkMenuLimitWindowPlate + flag_rec::RECT + 2) as i32;
            let plate_w = c.i16(g_TkMenuLimitWindowPlate + flag_rec::RECT + 4) as i32;
            let x = plate_x + (plate_w - w) / 2;
            let y = plate_y + 4;
            let text = c.word(scratch);
            call::<()>(c, F_TkMn2DrawMesL, &[x.into(), y.into(), text.into(), 0i32.into()]);
        } else {
            let fx = c.i16(g_TkMenuLimitFrameRect) as i32;
            let fy = c.i16(g_TkMenuLimitFrameRect + 2) as i32;
            call::<()>(c, F_TkMn2DrawSheetCellPlate, &[fx.into(), fy.into(), 0i32.into()]);
        }
        menu_sel_list_draw_list(c, t, k);
        call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
    });
}

pub fn menu_limit_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn func_00230828(_c: &mut Ctx) -> i32 {
    -1
}

pub fn menu_limit_window_init(c: &mut Ctx, o: u32) {
    c.set_int(o + task::STATE, 0);
}

pub fn tk_menu_limit_clear_window(c: &mut Ctx) {
    let t = c.word(g_TkMenuLimitWindow);
    if t != 0 {
        c.set_int(t + task::STATE, 0);
        c.set_u8(t + task::SELECTION_STEP, 0);
    }
}

pub fn tk_menu_limit_clear_window2(c: &mut Ctx) {
    let t = c.word(g_TkMenuLimitModeWindow);
    if t != 0 {
        c.set_int(t + task::STATE, 0);
        c.set_u8(t + task::SELECTION_STEP, 0);
    }
}

pub fn tk_menu_limit_close_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuLimitWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuLimitWindow, 0);
    }
}

pub fn tk_menu_limit_close_window2(c: &mut Ctx) {
    let w = c.word(g_TkMenuLimitModeWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuLimitModeWindow, 0);
    }
}

fn menu_limit_init_window(c: &mut Ctx, t: u32, player: i32, owner: i32) {
    c.set_int(t + task::LEARN_PLAYER, player);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, F_MenuLimit_ModeWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuLimit_WindowDraw);
    c.set_word(t + task::CAN_CLOSE, F_MenuLimit_WindowCanClose);
    c.set_u8(t + task::LAYER, 1);
    c.set_u8(t + task::OWNER, owner as u8);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u8(t + task::SELECTION_STEP, 0xff);
    c.set_word(t + task::ON_REGISTER, F_MenuLimit_WindowInit);
}

pub fn menu_limit_open_window(c: &mut Ctx, player: i32) {
    let w = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    menu_limit_init_window(c, w, player, 2);
    c.set_int(w + task::LEARN_ACTIVE, 1);
    let n = call::<i32>(c, F_TkMn2GetListMax, &[]);
    c.set_u16(w + task::ITEM_COUNT, n as u16);
    c.set_u8(w + task::GROUP, 3);
    c.set_u16(w + task::EXTENT, 7);
    c.set_u8(w + task::PLAY_SOUND, 1);
    call::<()>(c, F_TkMenuMainRegistWindow, &[w.into()]);
    c.set_word(g_TkMenuLimitWindow, w);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene14.into()]);
}

pub fn menu_limit_open_mode_window(c: &mut Ctx, player: i32) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    call::<()>(c, F_TkMn2RefreshList, &[1i32.into()]);
    c.set_int(t + task::CONTROL_STEP, 0);
    menu_limit_init_window(c, t, player, 2);
    c.set_int(t + task::LEARN_ACTIVE, 0);
    let n = call::<i32>(c, F_TkMn2GetListMax, &[]);
    c.set_u16(t + task::ITEM_COUNT, n as u16);
    c.set_u8(t + task::GROUP, 3);
    c.set_u16(t + task::EXTENT, 7);
    c.set_u8(t + task::PLAY_SOUND, 0);
    let fr = c.word(word_at(g_TkMenuLimitScrolls, player)) as u16;
    c.set_u16(t + task::FIRST_ROW, fr);
    c.set_u16(t + task::TARGET_ROW, fr);
    let sel = c.word(word_at(g_TkMenuLimitCursors, player)) as u16;
    c.set_u16(t + task::SELECTION, sel);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    c.set_word(g_TkMenuLimitModeWindow, t);
}

/// Switches the player of a limit window: saves its scroll and cursor, changes player, reloads the list.
fn switch_player(c: &mut Ctx, window: u32, scrolls: u32, cursors: u32, refresh: i32, next: bool) {
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    play(c, 0x8000_0004);
    let w = c.word(window);
    let v = c.i16(w + task::FIRST_ROW) as i32;
    c.set_int(word_at(scrolls, p), v);
    let w = c.word(window);
    let v = c.i16(w + task::SELECTION) as i32;
    c.set_int(word_at(cursors, p), v);
    if next {
        call::<()>(c, F_TkMenuSetNextPlayer, &[]);
    } else {
        call::<()>(c, F_TkMenuSetPrevPlayer, &[]);
    }
    let p = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    call::<()>(c, F_TkMn2RefreshList, &[refresh.into()]);
    let w = c.word(window);
    if w != 0 {
        let n = call::<i32>(c, F_TkMn2GetListMax, &[]);
        let w = c.word(window);
        c.set_u16(w + task::ITEM_COUNT, n as u16);
        let v = c.int(word_at(scrolls, p)) as u16;
        let w = c.word(window);
        c.set_u16(w + task::FIRST_ROW, v);
        let v = c.int(word_at(scrolls, p)) as u16;
        let w = c.word(window);
        c.set_u16(w + task::TARGET_ROW, v);
        let v = c.int(word_at(cursors, p)) as u16;
        let w = c.word(window);
        c.set_u16(w + task::SELECTION, v);
        let w = c.word(window);
        tk_mn2_draw_sel_items_help(c, w);
    }
}

pub fn tk_menu_ctrl_limit(c: &mut Ctx, a0: u32) {
    let statep = a0 + task::CONTROL_STEP;
    let s6 = call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let s5 = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let mut state = c.int(statep);
    loop {
        match state {
            0 => {
                c.set_int(statep, 7);
                c.set_int(statep, 3);
                state = 3;
                continue;
            }
            1 => {
                c.set_int(statep, 3);
                state = 3;
                continue;
            }
            2 => {
                call::<()>(c, F_TkMenuRestartSubCmdWindow2, &[]);
                c.set_int(statep, 3);
                state = 3;
                continue;
            }
            3 => {
                let m = c.word(g_TkMenuSubCmdWindow0);
                let s2 = c.i16(m + task::SELECTION) as i32;
                let s7 = c.i8(m + task::SELECTION_STEP) as i32;
                match s2 {
                    0 => {
                        let p = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                        if c.word(g_TkMenuLimitWindow) == 0 {
                            menu_limit_open_window(c, p);
                            let w = c.word(g_TkMenuLimitWindow);
                            c.set_u8(w + task::SELECTION_STEP, 0xff);
                        } else {
                            call::<()>(c, F_TkMn2RefreshList, &[0i32.into()]);
                        }
                        let n = call::<i32>(c, F_TkMn2GetListMax, &[]);
                        let w = c.word(g_TkMenuLimitWindow);
                        c.set_u16(w + task::ITEM_COUNT, n as u16);
                        let v = c.int(word_at(g_TkMenuLimitListScrolls, p)) as u16;
                        let w = c.word(g_TkMenuLimitWindow);
                        c.set_u16(w + task::FIRST_ROW, v);
                        let v = c.int(word_at(g_TkMenuLimitListScrolls, p)) as u16;
                        let w = c.word(g_TkMenuLimitWindow);
                        c.set_u16(w + task::TARGET_ROW, v);
                        let v = c.int(word_at(g_TkMenuLimitListCursors, p)) as u16;
                        let w = c.word(g_TkMenuLimitWindow);
                        c.set_u16(w + task::SELECTION, v);
                        tk_menu_limit_close_window2(c);
                    }
                    1 => {
                        let p = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                        if c.word(g_TkMenuLimitModeWindow) == 0 {
                            menu_limit_open_mode_window(c, p);
                            let w = c.word(g_TkMenuLimitModeWindow);
                            c.set_u8(w + task::SELECTION_STEP, 0xff);
                        } else {
                            call::<()>(c, F_TkMn2RefreshList, &[1i32.into()]);
                        }
                        let n = call::<i32>(c, F_TkMn2GetListMax, &[]);
                        let w = c.word(g_TkMenuLimitModeWindow);
                        c.set_u16(w + task::ITEM_COUNT, n as u16);
                        let v = c.word(word_at(g_TkMenuLimitScrolls, p)) as u16;
                        let w = c.word(g_TkMenuLimitModeWindow);
                        c.set_u16(w + task::FIRST_ROW, v);
                        let v = c.word(word_at(g_TkMenuLimitScrolls, p)) as u16;
                        let w = c.word(g_TkMenuLimitModeWindow);
                        c.set_u16(w + task::TARGET_ROW, v);
                        let v = c.word(word_at(g_TkMenuLimitCursors, p)) as u16;
                        let w = c.word(g_TkMenuLimitModeWindow);
                        c.set_u16(w + task::SELECTION, v);
                        tk_menu_limit_close_window(c);
                    }
                    _ => {}
                }
                if s7 > 0 {
                    match s2 {
                        0 => {
                            state = 8;
                            continue;
                        }
                        1 => {
                            state = 4;
                            continue;
                        }
                        _ => {}
                    }
                }
                if s7 < 0 {
                    state = 10;
                    continue;
                }
                return;
            }
            4 => {
                tk_menu_limit_clear_window2(c);
                c.set_int(statep, 6);
                state = 5;
                continue;
            }
            5 => {
                tk_menu_limit_clear_window2(c);
                c.set_int(statep, 6);
                state = 6;
                continue;
            }
            6 => {
                if c.word(g_TkMenuLimitModeWindow) != 0 {
                    let p2 = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                    let w = c.word(g_TkMenuLimitModeWindow);
                    let step = c.i8(w + task::SELECTION_STEP) as i32;
                    if step > 0 {
                        call::<i32>(c, F_printf, &[g_TkMenuLimitSndOverdriveMsg.into()]);
                        let od = call::<i32>(c, F_TkMn2GetOverDriveType, &[p2.into()]);
                        let id = selected_row_id(c, g_TkMenuLimitModeWindow);
                        if od != id {
                            let od2 = call::<i32>(c, F_TkMn2GetOverDriveType, &[p2.into()]);
                            let id2 = selected_row_id(c, g_TkMenuLimitModeWindow);
                            call::<i32>(c, F_printf, &[g_TkMenuLimitSrcDstFmt.into(), od2.into(), id2.into()]);
                            play(c, 0x8000_0064);
                        } else {
                            play(c, 0x8000_0003);
                        }
                        call::<()>(c, F_TkMn2RefreshList, &[1i32.into()]);
                        let id3 = selected_row_id(c, g_TkMenuLimitModeWindow);
                        call::<()>(c, F_TkMn2SetOverDriveId, &[p2.into(), id3.into()]);
                        tk_menu_limit_clear_window2(c);
                        return;
                    }
                    let w = c.word(g_TkMenuLimitModeWindow);
                    let step = c.i8(w + task::SELECTION_STEP) as i32;
                    if step < 0 {
                        let w = c.word(g_TkMenuLimitModeWindow);
                        let v = c.i16(w + task::FIRST_ROW) as i32;
                        c.set_int(word_at(g_TkMenuLimitScrolls, p2), v);
                        let w = c.word(g_TkMenuLimitModeWindow);
                        let v = c.i16(w + task::SELECTION) as i32;
                        c.set_int(word_at(g_TkMenuLimitCursors, p2), v);
                        c.set_int(statep, 2);
                        return;
                    }
                }
                if call::<i32>(c, F_TkMenuGetPlayerListMax, &[]) < 2 {
                    return;
                }
                if call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) == 0 {
                    return;
                }
                if (s5 & 4) != 0 && s6 == 4 {
                    switch_player(c, g_TkMenuLimitModeWindow, g_TkMenuLimitScrolls, g_TkMenuLimitCursors, 1, false);
                    return;
                }
                if (s5 & 8) != 0 && s6 == 8 {
                    switch_player(c, g_TkMenuLimitModeWindow, g_TkMenuLimitScrolls, g_TkMenuLimitCursors, 1, true);
                    return;
                }
                return;
            }
            7 => {
                tk_menu_limit_clear_window(c);
                c.set_int(statep, 9);
                state = 8;
                continue;
            }
            8 => {
                tk_menu_limit_clear_window(c);
                c.set_int(statep, 9);
                state = 9;
                continue;
            }
            9 => {
                let w = c.word(g_TkMenuLimitWindow);
                if w != 0 && c.i8(w + task::SELECTION_STEP) != 0 {
                    let p2 = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                    let w = c.word(g_TkMenuLimitWindow);
                    let v = c.i16(w + task::FIRST_ROW) as i32;
                    c.set_int(word_at(g_TkMenuLimitListScrolls, p2), v);
                    let w = c.word(g_TkMenuLimitWindow);
                    let v = c.i16(w + task::SELECTION) as i32;
                    c.set_int(word_at(g_TkMenuLimitListCursors, p2), v);
                    let w = c.word(g_TkMenuLimitWindow);
                    c.set_u8(w + task::SELECTION_STEP, 0xff);
                    c.set_int(statep, 2);
                    return;
                }
                if call::<i32>(c, F_TkMenuGetPlayerListMax, &[]) < 2 {
                    return;
                }
                if call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) == 0 {
                    return;
                }
                if (s5 & 4) != 0 && s6 == 4 {
                    switch_player(c, g_TkMenuLimitWindow, g_TkMenuLimitListScrolls, g_TkMenuLimitListCursors, 0, false);
                    return;
                }
                if (s5 & 8) != 0 && s6 == 8 {
                    switch_player(c, g_TkMenuLimitWindow, g_TkMenuLimitListScrolls, g_TkMenuLimitListCursors, 0, true);
                    return;
                }
                return;
            }
            10 => {
                c.set_int(statep, 11);
                state = 11;
                continue;
            }
            11 => {
                c.set_int(statep, 12);
                state = 12;
                continue;
            }
            12 => {
                call::<()>(c, F_TkMenuMainSleepMenu, &[0x15i32.into()]);
                call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
                return;
            }
            _ => return,
        }
    }
}

pub fn menu_limit_draw(c: &mut Ctx) {
    let k = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let ix = c.i16(g_TkMenuLimitIconPos) as i32;
    let iy = c.i16(g_TkMenuLimitIconPos + 2) as i32;
    call::<()>(c, F_TkMn2DrawChrStatusPlate, &[ix.into(), iy.into(), k.into()]);
    let px = c.i16(g_TkMenuLimitPageRect) as i32;
    let py = c.i16(g_TkMenuLimitPageRect + 2) as i32;
    call::<()>(c, F_DrawLimitPageOverDrive, &[px.into(), py.into(), k.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_limit_load_layout(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuLimitSeqPos4nameplt.into(), g_TkMenuLimitIconPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuLimitSeqRect2lgplt.into(), g_TkMenuLimitPageRect.into()]);
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMenuLimitWindowPlate.into(),
            g_TkMenuLimitSeqRectLwplt.into(),
            g_TkMenuLimitSeqColLwplt0.into(),
            g_TkMenuLimitSeqColLwplt1.into(),
            0i32.into(),
            0i32.into(),
        ],
    );
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuLimitSeqPos2llplt.into(), g_TkMenuSelListRowPos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMenuLimitSeqPos2lrplt.into(), g_TkMenuSelListRightColPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuLimitSeqRectLscroll.into(), g_TkMenuSelListScrollBarRect.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMenuLimitSeqRectLmojiplt.into(), g_TkMenuLimitFrameRect.into()]);
}

pub fn menu_limit_init_scene(c: &mut Ctx) {
    menu_limit_load_layout(c);
}

pub fn menu_limit_open(c: &mut Ctx, a0: u32, a1: i32) {
    c.set_int(a0 + task::START_ARG, a1);
    c.set_int(a0 + task::CONTROL_STEP, 0);
    for i in 0..16 {
        c.set_int(word_at(g_TkMenuLimitListScrolls, i), 0);
        c.set_int(word_at(g_TkMenuLimitListCursors, i), 0);
    }
    let cur = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
    let max = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
    for i in 0..max {
        call::<()>(c, F_TkMenuSetCurrentPlayerPos, &[i.into()]);
        let p = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[i.into()]);
        let od = call::<u8>(c, F_TkMn2GetOverDriveId, &[p.into()]) as i32;
        call::<()>(c, F_TkMn2RefreshList, &[1i32.into()]);
        let cnt = call::<i32>(c, F_TkMn2GetListMax, &[]);
        c.set_int(word_at(g_TkMenuLimitCursors, p), 0);
        let mut table = SYS_TBL;
        let mut j = 0;
        while j < cnt {
            if od == c.u16(table + menu_list_row::ID) as i32 {
                c.set_int(word_at(g_TkMenuLimitCursors, p), j);
                break;
            }
            j += 1;
            table = table.wrapping_add(4);
        }
        c.set_int(word_at(g_TkMenuLimitScrolls, p), 0);
        let cursor = c.int(word_at(g_TkMenuLimitCursors, p));
        if cursor >= 7 {
            let row = cursor / 2;
            let maxrow = (cnt + 1) / 2;
            c.set_int(word_at(g_TkMenuLimitScrolls, p), row - 3);
            if row + 4 >= maxrow {
                c.set_int(word_at(g_TkMenuLimitScrolls, p), maxrow - 7);
                let v = c.int(word_at(g_TkMenuLimitScrolls, p));
                if v < 0 {
                    c.set_int(word_at(g_TkMenuLimitScrolls, p), 0);
                }
            }
        } else {
            c.set_int(word_at(g_TkMenuLimitScrolls, p), 0);
        }
    }
    call::<()>(c, F_TkMenuSetCurrentPlayerPos, &[cur.into()]);
    call::<()>(c, F_TkMn2RefreshList, &[0i32.into()]);
    with_stack(c, 16, |c, arr| {
        // arr: the labels (arr[0], arr[1]) then the help texts (arr[2], arr[3]), as 32-bit pointers.
        let m0 = call::<u32>(c, F_TOMenuGetStatusMes, &[2i32.into()]);
        c.set_word(arr, m0);
        let m1 = call::<u32>(c, F_TOMenuGetStatusMes, &[3i32.into()]);
        c.set_word(arr + 4, m1);
        let h0 = call::<u32>(c, F_TOMenuGetStatusHelp, &[2i32.into()]);
        c.set_word(arr + 8, h0);
        let h1 = call::<u32>(c, F_TOMenuGetStatusHelp, &[3i32.into()]);
        c.set_word(arr + 12, h1);
        call::<()>(
            c,
            F_TkMenuOpenSubCmdWindowStdWidth,
            &[0u32.into(), arr.into(), (arr + 8).into(), 2i32.into(), 0i32.into()],
        );
        call::<()>(c, F_MenuSubCmd_CenterOpen, &[]);
        let player = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
        menu_limit_open_window(c, player);
        call::<()>(c, F_TkMenuSetSubCmdWindowCursor, &[0i32.into()]);
        call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene0.into()]);
        call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene14.into()]);
    });
}

pub fn menu_limit_close_all(c: &mut Ctx) {
    call::<()>(c, F_TkMenuCloseSubCmdWindow, &[]);
    tk_menu_limit_close_window(c);
    tk_menu_limit_close_window2(c);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMenuLimitSeqScene14.into()]);
}

pub fn menu_limit_remove_nop(_c: &mut Ctx) {}

game! {
    F_TkMn2DrawSelItemsHelp => tk_mn2_draw_sel_items_help(u32);
    F_TkMn2CtrlSelItemsWindow => tk_mn2_ctrl_sel_items_window(u32);
    F_TkMenuRestartWindow => tk_menu_restart_window(u32);
    F_MenuLimit_ModeWindowCtrl => menu_limit_mode_window_ctrl(u32);
    F_MenuSelList_DrawRow => menu_sel_list_draw_row(u32, i32, i32, i32, i32);
    F_MenuSelList_DrawRows => menu_sel_list_draw_rows(u32, i32, i32, i32, i32);
    F_MenuSelList_DrawCursor => menu_sel_list_draw_cursor(u32, i32, i32);
    F_MenuSelList_DrawList => menu_sel_list_draw_list(u32, i32);
    F_MenuLimit_WindowDraw => menu_limit_window_draw(u32);
    F_MenuLimit_WindowCanClose => menu_limit_window_can_close(u32) -> i32;
    F_func_00230828 => func_00230828() -> i32;
    F_MenuLimit_WindowInit => menu_limit_window_init(u32);
    F_TkMenuLimitClearWindow => tk_menu_limit_clear_window();
    F_TkMenuLimitClearWindow2 => tk_menu_limit_clear_window2();
    F_TkMenuLimitCloseWindow => tk_menu_limit_close_window();
    F_TkMenuLimitCloseWindow2 => tk_menu_limit_close_window2();
    F_MenuLimit_OpenWindow => menu_limit_open_window(i32);
    F_MenuLimit_OpenModeWindow => menu_limit_open_mode_window(i32);
    F_TkMenuCtrlLimit => tk_menu_ctrl_limit(u32);
    F_MenuLimit_Draw => menu_limit_draw();
    F_MenuLimit_InitScene => menu_limit_init_scene();
    F_MenuLimit_Open => menu_limit_open(u32, i32);
    F_MenuLimit_CloseAll => menu_limit_close_all();
    F_MenuLimit_RemoveNop => menu_limit_remove_nop();
    F_MenuLimit_LoadLayout => menu_limit_load_layout();
}
