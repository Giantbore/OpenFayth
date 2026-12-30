//! Yes/no prompt windows of the menu: open, close, control, draw and height.
use crate::prelude::*;

/// Fields of the menu task (struct Task).
mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL_STEP: u32 = 0x1c;
    pub const MESSAGE: u32 = 0x24;
    pub const STATE: u32 = 0x28;
    pub const RESULTS: u32 = 0x2c;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const SELECTION: u32 = 0x48;
    pub const PROMPT_FIRST: u32 = 0x58;
    pub const PROMPT_SECOND: u32 = 0x5c;
    pub const PROMPT_OFFSET_Y: u32 = 0x60;
    pub const PROMPT_WAIT_FOR_INPUT: u32 = 0x90;
    pub const PROMPT_STYLE: u32 = 0x94;
}

/// PLAY_SE(h): calls SndSepPlaySimple.
fn play_se(c: &mut Ctx, handle: u32) {
    call::<()>(c, F_SndSepPlaySimple, &[handle.into()]);
}

pub fn tk_menu_ctrl_ask_yes_no_window(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let held = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trig = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let st = c.int(o + task::STATE);
    match st {
        0 => {
            c.set_u16(o + task::SELECTION, 1);
            c.set_u8(o + task::SELECTION_STEP, 0);
            let next = if c.word(o + task::PROMPT_FIRST) != 0 {
                1
            } else if c.int(o + task::PROMPT_WAIT_FOR_INPUT) == 1 {
                2
            } else {
                3
            };
            c.set_int(o + task::STATE, next);
        }
        1 => {
            if (trig & 0x20) != 0 {
                play_se(c, 0x8000_0001);
                // Result of a confirmed choice.
                c.set_u8(o + task::SELECTION_STEP, 1);
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o + task::RESULTS, sel as u16);
                c.set_int(o + task::STATE, 5);
                return;
            }
            if (trig & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                // Cancel: result 1, selection set to 1.
                c.set_u8(o + task::SELECTION_STEP, 1);
                c.set_u16(o + task::RESULTS, 1);
                c.set_u16(o + task::SELECTION, 1);
                c.set_int(o + task::STATE, 7);
                return;
            }
            if (held & 0x5000) != 0 {
                play_se(c, 0x8000_0001);
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o + task::SELECTION, (sel == 0) as u16);
            }
        }
        2 => {
            if trig == 0 {
                return;
            }
            if c.u8(o + task::PLAY_SOUND) != 0 {
                play_se(c, 0x8000_0001);
            }
            c.set_int(o + task::STATE, 4);
        }
        3 => {
            c.set_int(o + task::STATE, 4);
        }
        4 => {
            c.set_u8(o + task::SELECTION_STEP, 1);
            let sel = c.i16(o + task::SELECTION);
            c.set_u16(o + task::RESULTS, sel as u16);
            c.set_int(o + task::STATE, 5);
        }
        6 => {
            c.set_u8(o + task::SELECTION_STEP, 1);
            c.set_u16(o + task::RESULTS, 1);
            c.set_u16(o + task::SELECTION, 1);
            c.set_int(o + task::STATE, 7);
        }
        _ => {}
    }
}

pub fn tk_menu_draw_ask_yes_no_window(c: &mut Ctx, o: u32) {
    let mut w2: i32 = 0;
    let message = c.word(o + task::MESSAGE);
    let mut w = call::<i32>(c, F_TkMenuDraw1612WidthHeight, &[message.into(), 0i32.into()]);
    let mut h2 = ((w as u32) >> 16) as i32;
    w &= 0xFFFF;
    let h = h2;
    if c.word(o + task::PROMPT_FIRST) != 0 {
        h2 = h.wrapping_add(0x26);
        let first = c.word(o + task::PROMPT_FIRST);
        let a = call::<i32>(c, F_TkMenuDraw1612WidthHeight, &[first.into(), 0i32.into()]) & 0xFFFF;
        let second = c.word(o + task::PROMPT_SECOND);
        let b = call::<i32>(c, F_TkMenuDraw1612WidthHeight, &[second.into(), 0i32.into()]) & 0xFFFF;
        w2 = b;
        if b < a {
            w2 = a;
        }
    }
    let tmp = 0xC6i32.wrapping_sub(h2) / 2;
    let x = 0x1DCi32.wrapping_sub(w) / 2;
    let mut y = tmp.wrapping_add(c.int(o + task::PROMPT_OFFSET_Y));
    let framed = call::<i32>(
        c,
        F_TkMenuDrawWindow1612,
        &[x.into(), y.into(), w.wrapping_add(0x24).into(), h2.wrapping_add(0xA).into()],
    );
    if framed != 0 {
        y = y.wrapping_add(5);
        let message = c.word(o + task::MESSAGE);
        call::<()>(
            c,
            F_TkMenuDrawEasyMes1612WithMacro,
            &[message.into(), 0i32.into(), x.wrapping_add(0x12).into(), y.into()],
        );
        if c.word(o + task::PROMPT_FIRST) != 0 {
            let x2 = 0x1DCi32.wrapping_sub(w2) / 2;
            let y0 = y.wrapping_add(h);
            let mut y2 = y0.wrapping_add(8);
            let first = c.word(o + task::PROMPT_FIRST);
            call::<()>(c, F_TkMenuDrawEasyMes1612, &[first.into(), x2.into(), y2.into()]);
            if c.i16(o + task::SELECTION) == 0 {
                call::<()>(c, F_TkMenuDrawSp30, &[x2.into(), y2.into(), w2.into()]);
            }
            y2 = y0.wrapping_add(0x17);
            let second = c.word(o + task::PROMPT_SECOND);
            call::<()>(c, F_TkMenuDrawEasyMes1612, &[second.into(), x2.into(), y2.into()]);
            if c.i16(o + task::SELECTION) != 0 {
                call::<()>(c, F_TkMenuDrawSp30, &[x2.into(), y2.into(), w2.into()]);
            }
        }
    }
    call::<()>(c, F_TkMenuDrawScissorClear, &[]);
}

pub fn tk_menu_ask_yes_no_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn tk_menu_open_ask_yes_no_window_main(c: &mut Ctx, arg0: u32, arg1: u32, arg2: u32, arg3: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TkMenuAskYesNoWindow, t);
    c.set_word(t + task::UPDATE, F_TkMenuCtrlAskYesNoWindow);
    c.set_word(t + task::DRAW, F_TkMenuDrawAskYesNoWindow);
    c.set_word(t + task::CAN_CLOSE, F_TkMenuAskYesNoWindowCanClose);
    c.set_word(t + task::ON_REGISTER, 0);
    c.set_int(t + task::CONTROL_STEP, 0);
    c.set_u16(t + task::ITEM_COUNT, 2);
    c.set_u16(t + task::SELECTION, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u16(t + task::EXTENT, 2);
    let layer = if arg1 != 0 { 2 } else { 3 };
    c.set_u8(t + task::LAYER, layer);
    c.set_word(t + task::MESSAGE, arg0);
    c.set_word(t + task::PROMPT_FIRST, arg1);
    c.set_word(t + task::PROMPT_SECOND, arg2);
    c.set_int(t + task::PROMPT_OFFSET_Y, arg3);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn tk_menu_close_ask_yes_no_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuAskYesNoWindow);
    if w != 0 {
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuAskYesNoWindow, 0);
    }
}

pub fn tk_menu_open_ask_yes_no_window(c: &mut Ctx, a0: u32, a1: u32, a2: u32) -> u32 {
    tk_menu_open_ask_yes_no_window_main(c, a0, a1, a2, 0)
}

pub fn tk_menu_open_ask_yes_no_window2(c: &mut Ctx, a0: u32, a1: u32, a2: u32, a3: i32) -> u32 {
    tk_menu_open_ask_yes_no_window_main(c, a0, a1, a2, a3)
}

pub fn tk_menu_get_ask_yes_no_window(c: &mut Ctx) -> u32 {
    c.word(g_TkMenuAskYesNoWindow)
}

pub fn tk_menu_ctrl_yes_no_window(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let held = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trig = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let st = c.int(o + task::STATE);
    match st {
        0 => {
            c.set_u16(o + task::SELECTION, 1);
            c.set_u8(o + task::SELECTION_STEP, 0);
            let next = if c.word(o + task::PROMPT_FIRST) != 0 {
                1
            } else if c.int(o + task::PROMPT_WAIT_FOR_INPUT) == 1 {
                2
            } else {
                3
            };
            c.set_int(o + task::STATE, next);
        }
        1 => {
            if (trig & 0x20) != 0 {
                if c.u8(o + task::PLAY_SOUND) != 0 {
                    play_se(c, 0x8000_0001);
                }
                // Result of a confirmed choice.
                c.set_u8(o + task::SELECTION_STEP, 1);
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o + task::RESULTS, sel as u16);
                c.set_int(o + task::STATE, 5);
                return;
            }
            if (trig & 0x40) != 0 {
                play_se(c, 0x8000_0004);
                // Cancel: result 1, selection step -1.
                c.set_u16(o + task::RESULTS, 1);
                c.set_u8(o + task::SELECTION_STEP, (-1i8) as u8);
                c.set_int(o + task::STATE, 7);
                return;
            }
            if (held & 0x5000) != 0 {
                play_se(c, 0x8000_0001);
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o + task::SELECTION, (sel == 0) as u16);
            }
        }
        2 => {
            if trig == 0 {
                return;
            }
            play_se(c, 0x8000_0001);
            c.set_int(o + task::STATE, 4);
        }
        3 => {
            c.set_int(o + task::STATE, 4);
        }
        4 => {
            c.set_u8(o + task::SELECTION_STEP, 1);
            let sel = c.i16(o + task::SELECTION);
            c.set_u16(o + task::RESULTS, sel as u16);
            c.set_int(o + task::STATE, 5);
        }
        6 => {
            c.set_u16(o + task::RESULTS, 1);
            c.set_u8(o + task::SELECTION_STEP, (-1i8) as u8);
            c.set_int(o + task::STATE, 7);
        }
        _ => {}
    }
}

pub fn tk_menu_get_yes_no_window_height(c: &mut Ctx, t: u32) -> i32 {
    with_stack(c, 8, |c, p| {
        let message = c.word(t + task::MESSAGE);
        let _: u32 = call(
            c,
            F__TOGetMessageWH,
            &[0i32.into(), message.into(), p.into(), (p + 4).into(), 0i32.into(), 0i32.into()],
        );
        let mut h = c.int(p + 4);
        if c.word(t + task::PROMPT_FIRST) != 0 {
            h = h.wrapping_add(0x30);
        }
        h = h.wrapping_add(0x10);
        if c.int(t + task::PROMPT_STYLE) != 0 {
            h = h.wrapping_add(0xA);
            if h < 30 {
                h = 30;
            }
        }
        h
    })
}

game! {
    F_TkMenuCtrlAskYesNoWindow => tk_menu_ctrl_ask_yes_no_window(u32);
    F_TkMenuDrawAskYesNoWindow => tk_menu_draw_ask_yes_no_window(u32);
    F_TkMenuAskYesNoWindowCanClose => tk_menu_ask_yes_no_window_can_close(u32) -> i32;
    F_TkMenuOpenAskYesNoWindowMain => tk_menu_open_ask_yes_no_window_main(u32, u32, u32, i32) -> u32;
    F_TkMenuCloseAskYesNoWindow => tk_menu_close_ask_yes_no_window();
    F_TkMenuOpenAskYesNoWindow => tk_menu_open_ask_yes_no_window(u32, u32, u32) -> u32;
    F_TkMenuOpenAskYesNoWindow2 => tk_menu_open_ask_yes_no_window2(u32, u32, u32, i32) -> u32;
    F_TkMenuGetAskYesNoWindow => tk_menu_get_ask_yes_no_window() -> u32;
    F_TOMenuCtrlYesNoWindow => tk_menu_ctrl_yes_no_window(u32);
    F_TkMenuGetYesNoWindowHeight => tk_menu_get_yes_no_window_height(u32) -> i32;
}
