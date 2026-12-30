//! Battle help window: help text of the selected command, target or change, its frame, and the target info window.
use crate::prelude::*;

mod battle_text {
    // BattleText: name and help are BattleTextPair; parts[0].offset (u16) is at the start of each pair.
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
}

mod battle_action_data {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
}

mod battle_menu_window {
    pub const IS_TARGET: u32 = 0x2;
    pub const COMMAND_ID: u32 = 0xc;
    pub const ITEMS: u32 = 0x20;
    pub const CURSOR: u32 = 0x42;
    pub const SIZE: u32 = 0x134;
}

mod save_menu {
    pub const FLAGS: u32 = 0x0;
}

mod target_selection {
    pub const GROUP_MODE: u32 = 0x10;
    pub const SELECTED_MASK: u32 = 0xa8;
    pub const SELECTED_ID: u32 = 0x124;
}

/// g_TOBtlMenuWindowStack[g_BtlActionDepth]
fn menu_window(c: &Ctx) -> u32 {
    g_TOBtlMenuWindowStack.wrapping_add((c.i8(g_BtlActionDepth) as i32).wrapping_mul(battle_menu_window::SIZE as i32) as u32)
}

/// items[cursor] of the menu window `w`.
fn menu_item(c: &Ctx, w: u32) -> i16 {
    let items = c.word(w + battle_menu_window::ITEMS);
    let cursor = c.i16(w + battle_menu_window::CURSOR) as i32;
    c.i16(items.wrapping_add((cursor * 2) as u32))
}

fn get_save_menu(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_MsGetSaveMenu, &[])
}

/// Bit 10 of the save menu options: help window enabled.
fn help_enabled(c: &mut Ctx) -> bool {
    let save = get_save_menu(c);
    ((c.int(save + save_menu::FLAGS) >> 10) & 1) != 0
}

fn selected_target(c: &Ctx) -> u16 {
    c.u16(toTarget + target_selection::SELECTED_ID)
}

fn clear_help_mes(c: &mut Ctx) {
    call::<u32>(c, F_memset, &[g_TOBtlHelpMesText.into(), 0i32.into(), 0x80i32.into()]);
}

fn start_help_scene(c: &mut Ctx) {
    call::<i32>(c, F_TOSeqStartSceneNoErase, &[2i32.into(), g_TOBtlHelpWinSeqBhline.into()]);
}

fn stop_help_scene(c: &mut Ctx) {
    call::<i32>(c, F_TOSeqStopScene, &[2i32.into(), g_TOBtlHelpWinSeqBhline.into()]);
}

/// _TOGetMessageWH(0, text, g_TOBtlHelpMesWH, &g_TOBtlHelpMesHeight, 0, 0)
fn get_help_message_wh(c: &mut Ctx, text: u32) {
    call::<u32>(c, F__TOGetMessageWH, &[
        0i32.into(),
        text.into(),
        g_TOBtlHelpMesWH.into(),
        g_TOBtlHelpMesHeight.into(),
        0i32.into(),
        0i32.into(),
    ]);
}

pub fn to_btl_clear_help_text(c: &mut Ctx) {
    c.set_u8(g_TOBtlHelpWinOpenFlag, 0);
    clear_help_mes(c);
}

pub fn to_btl_ctrl_help_win(c: &mut Ctx) {
    if c.i16(g_TOBtlActiveChrIdx) == 0xFF {
        to_btl_close_help_win(c);
        return;
    }
    if (c.u16(g_TOMenuPadTrigger) & 0x100) != 0 {
        let save = get_save_menu(c);
        if ((c.int(save + save_menu::FLAGS) >> 10) & 1) == 0 {
            let save = get_save_menu(c);
            let flags = c.int(save + save_menu::FLAGS);
            c.set_int(save + save_menu::FLAGS, flags | 0x400);
        } else {
            let save = get_save_menu(c);
            let flags = c.int(save + save_menu::FLAGS);
            c.set_int(save + save_menu::FLAGS, flags & (0xFFFF_FBFFu32 as i32));
        }
    }
    let w = menu_window(c);
    if c.i8(w + battle_menu_window::IS_TARGET) == 0 {
        match c.u16(w + battle_menu_window::COMMAND_ID) {
            0x3002 | 0x3117 | 0x3118 => {
                let id = menu_item(c, w);
                if id == 0xFF {
                    to_btl_close_help_win(c);
                    return;
                }
                to_btl_set_change_help_mes(c, id as u32);
            }
            0x3024 | 0x302A | 0x3123 => {
                let s = call::<u32>(c, F_MsGetRomBtlText, &[0x3014i32.into(), 0i32.into()]);
                to_btl_set_direct_help_mes(c, s);
            }
            _ => {
                if menu_item(c, w) == 0xFF {
                    to_btl_close_help_win(c);
                    return;
                }
                let id = menu_item(c, w) as u16;
                to_btl_set_command_help_mes(c, id);
            }
        }
        to_btl_open_help_win(c);
        return;
    }
    if c.i8(w + battle_menu_window::IS_TARGET) == 1 {
        if c.u16(w + battle_menu_window::COMMAND_ID) == 0x3056 {
            if (c.int(toTarget + target_selection::SELECTED_MASK) & 0x38000) != 0 {
                let s = with_stack(c, 4, |c, slot| {
                    let com = call::<u32>(c, F_MsGetComData, &[0x30FFi32.into(), slot.into()]);
                    let base = c.word(slot);
                    base.wrapping_add(c.u16(com + battle_text::NAME) as u32)
                });
                to_btl_set_direct_help_mes(c, s);
            } else {
                let id = selected_target(c) as i32;
                to_btl_set_target_help_mes(c, id);
            }
            to_btl_open_help_win(c);
            return;
        }
        let group_mode = c.int(toTarget + target_selection::GROUP_MODE);
        if group_mode == 0 || group_mode == 3 {
            let id = selected_target(c) as i32;
            to_btl_set_target_help_mes(c, id);
            to_btl_open_help_win(c);
            return;
        }
    }
    to_btl_close_help_win(c);
}

pub fn to_btl_draw_help_win(c: &mut Ctx) {
    if help_enabled(c) {
        start_help_scene(c);
    } else {
        stop_help_scene(c);
    }
    if help_enabled(c) {
        if c.i8(g_TOBtlHelpWinOpenFlag) == 1 {
            call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
            let (x, y, w) = (c.i16(g_TOHelpWinX) as i32, c.i16(g_TOHelpWinY) as i32, c.i16(g_TOHelpWinW) as i32);
            let (c0, c1) = (c.int(g_TOHelpWinColor0), c.int(g_TOHelpWinColor1));
            call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[
                0x45i32.into(),
                0x46i32.into(),
                x.into(),
                y.into(),
                w.into(),
                (c0 as u32).into(),
                (c1 as u32).into(),
            ]);
            let (px, py, pw) = (c.i16(g_TOHelpPlateX) as i32, c.i16(g_TOHelpPlateY) as i32, c.i16(g_TOHelpPlateW) as i32);
            call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[
                6i32.into(),
                7i32.into(),
                px.into(),
                py.into(),
                pw.into(),
                0x4000_0000u32.into(),
                0x4000_0000u32.into(),
            ]);
            let shape_x = (c.i16(g_TOHelpWinX) as i32).wrapping_add(0x50);
            let shape_y = c.i16(g_TOHelpWinY) as i32;
            call::<()>(c, F_TOMkpShapeXY, &[0x3Ei32.into(), shape_x.into(), shape_y.into()]);
            call::<()>(c, F_TOMkpBaseMesFontLClut, &[
                0i32.into(),
                g_TOBtlHelpMesText.into(),
                0x28i32.into(),
                0xCi32.into(),
                0i32.into(),
            ]);
        }
    }
}

pub fn to_btl_open_help_win(c: &mut Ctx) {
    c.set_u8(g_TOBtlHelpWinOpenFlag, 1);
    if help_enabled(c) {
        start_help_scene(c);
    }
}

pub fn to_btl_close_help_win(c: &mut Ctx) {
    c.set_u8(g_TOBtlHelpWinOpenFlag, 0);
    if help_enabled(c) {
        stop_help_scene(c);
    }
}

pub fn to_btl_set_command_help_mes(c: &mut Ctx, id: u16) {
    let s = with_stack(c, 4, |c, slot| {
        let text = call::<u32>(c, F_MsGetComData, &[id.into(), slot.into()]);
        let base = c.word(slot);
        base.wrapping_add(c.u16(text + battle_text::HELP) as u32)
    });
    get_help_message_wh(c, s);
    clear_help_mes(c);
    call::<u32>(c, F_strcpy, &[g_TOBtlHelpMesText.into(), s.into()]);
    get_help_message_wh(c, g_TOBtlHelpMesText);
}

pub fn to_btl_set_target_help_mes(c: &mut Ctx, id: i32) {
    if id == 0xFF {
        return;
    }
    with_stack(c, 0x30, |c, b0| {
        let b1 = b0 + 0x10;
        let b2 = b0 + 0x20;
        let t = call::<u32>(c, F_MsMenuGetText, &[1i32.into(), 0x1047i32.into(), 0i32.into()]);
        call::<u32>(c, F_strcpy, &[b0.into(), t.into()]);
        let t = call::<u32>(c, F_MsMenuGetText, &[1i32.into(), 0x1048i32.into(), 0i32.into()]);
        call::<u32>(c, F_strcpy, &[b1.into(), t.into()]);
        let t = call::<u32>(c, F_MsMenuGetText, &[1i32.into(), 0x1049i32.into(), 0i32.into()]);
        call::<u32>(c, F_strcpy, &[b2.into(), t.into()]);
        clear_help_mes(c);
        let name = call::<u32>(c, F_MsGetRamChrName, &[id.into()]);
        if id >= 0x14 {
            let kind = call::<u8>(c, F_MsGetRamChrIconType, &[id.into()]);
            if kind == 0x14 {
                let sub = call::<u8>(c, F_MsGetRamChrIconNumber, &[id.into()]);
                if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
                    c.set_u8(g_TOBtlHelpMesText, 0x2C);
                    c.set_u8(g_TOBtlHelpMesText + 1, (sub as i32 + 0x30) as u8);
                    c.set_u8(g_TOBtlHelpMesText + 2, 0);
                } else {
                    c.set_u8(g_TOBtlHelpMesText, (sub as i32 + 0x50) as u8);
                    c.set_u8(g_TOBtlHelpMesText + 1, 0);
                }
                call::<u32>(c, F_strcat, &[g_TOBtlHelpMesText.into(), b2.into()]);
            }
            if kind == 0x15 {
                call::<u32>(c, F_strcpy, &[g_TOBtlHelpMesText.into(), b0.into()]);
                call::<u32>(c, F_strcat, &[g_TOBtlHelpMesText.into(), b2.into()]);
            }
            if kind == 0x16 {
                let n = call::<u8>(c, F_MsGetRamChrIconNumber, &[id.into()]);
                let v = c.u8(b1 + 1).wrapping_add(n);
                c.set_u8(b1 + 1, v);
                call::<u32>(c, F_strcpy, &[g_TOBtlHelpMesText.into(), b0.into()]);
                call::<u32>(c, F_strcat, &[g_TOBtlHelpMesText.into(), b1.into()]);
                call::<u32>(c, F_strcat, &[g_TOBtlHelpMesText.into(), b2.into()]);
            }
        }
        call::<u32>(c, F_strcat, &[g_TOBtlHelpMesText.into(), name.into()]);
        get_help_message_wh(c, g_TOBtlHelpMesText);
    });
}

pub fn to_btl_set_change_help_mes(c: &mut Ctx, id: u32) {
    if id < 18 || id == 0x30FF {
        clear_help_mes(c);
        let mut text: u32 = 0;
        if id < 8 {
            text = call::<u32>(c, F_MsGetMenuChrInfo, &[id.into(), 0i32.into()]);
        }
        if id.wrapping_sub(8) < 10 {
            text = call::<u32>(c, F_MsGetMenuChrInfo, &[id.into(), 0i32.into()]);
        }
        if id == 0x30FF {
            text = with_stack(c, 4, |c, slot| {
                let command = call::<u32>(c, F_MsGetComData, &[0x30FFi32.into(), slot.into()]);
                let base = c.word(slot);
                base.wrapping_add(c.u16(command + battle_action_data::HELP) as u32)
            });
        }
        call::<u32>(c, F_strcpy, &[g_TOBtlHelpMesText.into(), text.into()]);
        get_help_message_wh(c, g_TOBtlHelpMesText);
    }
}

pub fn to_btl_set_direct_help_mes(c: &mut Ctx, s: u32) {
    if s != 0 {
        clear_help_mes(c);
        call::<u32>(c, F_strcpy, &[g_TOBtlHelpMesText.into(), s.into()]);
        get_help_message_wh(c, g_TOBtlHelpMesText);
    }
}

pub fn to_btl_init_info_win(c: &mut Ctx) {
    c.set_u8(g_TOBtlInfoWinOpen, 0);
    c.set_u16(g_TOBtlInfoWinLastTarget, 0xFF);
}

pub fn to_btl_ctrl_info_win(c: &mut Ctx) {
    let w = menu_window(c);
    if c.i8(w + battle_menu_window::IS_TARGET) != 1 {
        c.set_u8(g_TOBtlInfoWinOpen, 0);
        return;
    }
    let look = call::<i32>(c, F_MsMenuCheckLook, &[]);
    let sel = selected_target(c);
    if look == -1 && (sel >= 0x14 && sel < 0x1C) && call::<i32>(c, F_MsMenuCheckChrLook, &[sel.into()]) == 1 {
        if c.u16(g_TOBtlInfoWinLastTarget) != selected_target(c) {
            let id = selected_target(c);
            call::<()>(c, F_TOBtlSetInfoWinParam, &[(id as i32).into()]);
            let now = selected_target(c);
            c.set_u16(g_TOBtlInfoWinLastTarget, now);
        }
        c.set_u8(g_TOBtlInfoWinOpen, 1);
    } else {
        c.set_u8(g_TOBtlInfoWinOpen, 0);
    }
    let id = selected_target(c);
    if call::<i32>(c, F_MsMenuCheckChrLive, &[id.into()]) == 1 {
        let sel = selected_target(c);
        if sel >= 0x14 && sel < 0x1C {
            if c.u16(g_TOBtlInfoWinLastTarget) != selected_target(c) {
                let id = selected_target(c);
                call::<()>(c, F_TOBtlSetInfoWinParam, &[(id as i32).into()]);
                let now = selected_target(c);
                c.set_u16(g_TOBtlInfoWinLastTarget, now);
            }
            c.set_u8(g_TOBtlInfoWinOpen, 1);
        }
    }
}

game! {
    F_TOBtlClearHelpText => to_btl_clear_help_text();
    F_TOBtlCtrlHelpWin => to_btl_ctrl_help_win();
    F_TOBtlDrawHelpWin => to_btl_draw_help_win();
    F_TOBtlOpenHelpWin => to_btl_open_help_win();
    F_TOBtlCloseHelpWin => to_btl_close_help_win();
    F_TOBtlSetCommandHelpMes => to_btl_set_command_help_mes(u16);
    F_TOBtlSetTargetHelpMes => to_btl_set_target_help_mes(i32);
    F_TOBtlSetChangeHelpMes => to_btl_set_change_help_mes(u32);
    F_TOBtlSetDirectHelpMes => to_btl_set_direct_help_mes(u32);
    F_TOBtlInitInfoWin => to_btl_init_info_win();
    F_TOBtlCtrlInfoWin => to_btl_ctrl_info_win();
}
