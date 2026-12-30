//! Yes/No prompt window and sub-command menu windows: draw, control, and open/close helpers.
use crate::prelude::*;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const RESULTS: u32 = 0x2c;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const GROUP: u32 = 0x36;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const TRANSITION_STEP: u32 = 0x38;
    pub const EXTENT: u32 = 0x3a;
    pub const CHOICE_SPACING: u32 = 0x3c;
    pub const LAYER: u32 = 0x3e;
    pub const OWNER: u32 = 0x3f;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SWITCH_MODE: u32 = 0x44;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
    pub const X: u32 = 0x4a;
    pub const Y: u32 = 0x4c;
    pub const WIDTH: u32 = 0x4e;
    pub const MESSAGE: u32 = 0x24;
    pub const DATA: u32 = 0x58;
}

mod prompt {
    pub const FIRST: u32 = 0x0;
    pub const SECOND: u32 = 0x4;
    pub const OFFSET_Y: u32 = 0x8;
    pub const WAIT_FOR_INPUT: u32 = 0x38;
    pub const STYLE: u32 = 0x3c;
}

mod choice {
    pub const LABEL: u32 = 0x0;
    pub const HELP: u32 = 0x4;
    pub const WIDTH: u32 = 0x8;
    pub const STRIDE: u32 = 0xc;
}

mod list_data {
    pub const CURSOR_OFFSET: u32 = 0x38;
    pub const HIDE_PLATE: u32 = 0x3c;
}

fn prompt_of(t: u32) -> u32 {
    t + task::DATA
}

fn choice_ptr(t: u32, index: i32) -> u32 {
    t + task::DATA + (index as u32) * choice::STRIDE
}

fn choice_label(c: &Ctx, t: u32, index: i32) -> u32 {
    c.word(choice_ptr(t, index) + choice::LABEL)
}
fn choice_help(c: &Ctx, t: u32, index: i32) -> u32 {
    c.word(choice_ptr(t, index) + choice::HELP)
}
fn set_choice_label(c: &mut Ctx, t: u32, index: i32, v: u32) {
    c.set_word(choice_ptr(t, index) + choice::LABEL, v);
}
fn set_choice_help(c: &mut Ctx, t: u32, index: i32, v: u32) {
    c.set_word(choice_ptr(t, index) + choice::HELP, v);
}
fn choice_width(c: &Ctx, t: u32, index: i32) -> i32 {
    c.int(choice_ptr(t, index) + choice::WIDTH)
}
fn set_choice_width(c: &mut Ctx, t: u32, index: i32, v: i32) {
    c.set_int(choice_ptr(t, index) + choice::WIDTH, v);
}

fn play_se(c: &mut Ctx, h: i32) {
    call::<()>(c, F_SndSepPlaySimple, &[h.into()]);
}

pub fn to_menu_draw_yes_no_window(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);

    let msg = c.word(t + task::MESSAGE);
    let (mut w, mut h) = with_stack(c, 16, |c, sp| {
        c.set_u16(sp, 0);
        c.set_u16(sp + 2, 0);
        call::<u32>(
            c,
            F__TOGetMessageWH,
            &[
                0i32.into(),
                msg.into(),
                sp.into(),
                (sp + 2).into(),
                0i32.into(),
                0i32.into(),
            ],
        );
        (c.i16(sp) as i32, c.i16(sp + 2) as i32)
    });
    let h0 = h;
    let mut icon_dx: i32 = 0;
    let mut icon_dy: i32 = 0;
    let mut max_w: i32 = 0;
    let mut text_dx: i32 = 8;
    let mut text_dy: i32 = 8;

    let p = prompt_of(t);
    let first = c.word(p + prompt::FIRST);
    if first != 0 {
        let w0 = call::<i32>(c, F_TkMenuDraw1612WidthHeight, &[first.into(), 0i32.into()]) as u16;
        let second = c.word(p + prompt::SECOND);
        let w1 = call::<i32>(c, F_TkMenuDraw1612WidthHeight, &[second.into(), 0i32.into()]) as i16;
        h += 0x30;
        max_w = w1 as i32;
        if (w1 as i32) < (w0 as i32) {
            max_w = w0 as i16 as i32;
        }
    }

    w += 0x10;
    h += 0x10;
    let style = c.int(p + prompt::STYLE);
    if style != 0 {
        w += 0x24;
        icon_dx = 8;
        icon_dy = 8;
        text_dx = 0x2C;
        text_dy = 0xD;
        h += 0xA;
        if h < 0x1E {
            h = 0x1E;
        }
    }

    let wx = (0x200 - w) / 2;
    let offset_y = c.int(p + prompt::OFFSET_Y);
    let wy = (0x1A0 - h) / 2 + offset_y;
    call::<()>(c, F_TOMkpWindowPlain, &[wx.into(), wy.into(), w.into(), h.into()]);

    let mut x = wx + icon_dx;
    let mut y = wy + icon_dy;
    if style == 1 {
        call::<()>(c, F_TOMkpShapeXY, &[0xF3i32.into(), x.into(), y.into()]);
    }
    if style == 2 {
        call::<i32>(c, F_TOSeqStartScene, &[1i32.into(), g_TOMenuYesNoSeqScene7.into()]);
        call::<()>(
            c,
            F_TOSeqSetScenePosByName,
            &[1i32.into(), g_TOMenuYesNoSeqScene7.into(), wx.into(), wy.into()],
        );
    }

    x = wx + text_dx;
    y = wy + text_dy;
    call::<()>(c, F_TOMkpBaseMesFontL, &[0i32.into(), msg.into(), x.into(), y.into()]);

    let first = c.word(p + prompt::FIRST);
    if first != 0 {
        x = (0x200 - max_w) / 2;
        let wy2 = y + h0;
        y = wy2 + 8;
        let second = c.word(p + prompt::SECOND);
        call::<i32>(c, F_TOMkpBaseMesFontPlain, &[first.into(), x.into(), y.into()]);
        let selection = c.i16(t + task::SELECTION) as i32;
        if selection == 0 {
            call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), x.into(), y.into()]);
        }
        y = wy2 + 0x1A;
        call::<i32>(c, F_TOMkpBaseMesFontPlain, &[second.into(), x.into(), y.into()]);
        let selection = c.i16(t + task::SELECTION) as i32;
        if selection != 0 {
            call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), x.into(), y.into()]);
        }
    }

    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
}

pub fn to_menu_yes_no_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_sub_cmd_open_main(c: &mut Ctx, text: u32, a: u32, b: u32, offset_y: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TOMenuYesNoWindow, t);
    c.set_word(t + task::ON_REGISTER, 0);
    c.set_int(t + task::CONTROL, 0);
    c.set_word(t + task::UPDATE, F_TOMenuCtrlYesNoWindow);
    c.set_word(t + task::DRAW, F_TOMenuDrawYesNoWindow);
    c.set_word(t + task::CAN_CLOSE, F_TOMenuYesNoWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, 2);
    c.set_u16(t + task::SELECTION, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u16(t + task::EXTENT, 2);
    c.set_u8(t + task::PLAY_SOUND, 1);
    if a != 0 {
        c.set_u8(t + task::LAYER, 2);
    } else {
        c.set_u8(t + task::LAYER, 3);
    }
    c.set_word(t + task::MESSAGE, text);
    let p = prompt_of(t);
    c.set_word(p + prompt::FIRST, a);
    c.set_word(p + prompt::SECOND, b);
    c.set_int(p + prompt::OFFSET_Y, offset_y);
    c.set_int(p + prompt::WAIT_FOR_INPUT, 1);
    c.set_int(p + prompt::STYLE, 1);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_sub_cmd_open_main_a(c: &mut Ctx, text: u32, a: u32, b: u32, offset_y: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TOMenuYesNoWindow, t);
    c.set_word(t + task::ON_REGISTER, 0);
    c.set_int(t + task::CONTROL, 0);
    c.set_word(t + task::UPDATE, F_TOMenuCtrlYesNoWindow);
    c.set_word(t + task::DRAW, F_TOMenuDrawYesNoWindow);
    c.set_word(t + task::CAN_CLOSE, F_TOMenuYesNoWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, 2);
    c.set_u16(t + task::SELECTION, 1);
    c.set_u16(t + task::EXTENT, 2);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    if a != 0 {
        c.set_u8(t + task::LAYER, 2);
    } else {
        c.set_u8(t + task::LAYER, 3);
    }
    c.set_word(t + task::MESSAGE, text);
    let p = prompt_of(t);
    c.set_word(p + prompt::FIRST, a);
    c.set_word(p + prompt::SECOND, b);
    c.set_int(p + prompt::OFFSET_Y, offset_y);
    c.set_int(p + prompt::WAIT_FOR_INPUT, 0);
    c.set_int(p + prompt::STYLE, 1);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_sub_cmd_open_main_b(c: &mut Ctx, text: u32, a: u32, b: u32, offset_y: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TOMenuYesNoWindow, t);
    c.set_word(t + task::ON_REGISTER, 0);
    c.set_int(t + task::CONTROL, 0);
    c.set_word(t + task::UPDATE, F_TOMenuCtrlYesNoWindow);
    c.set_word(t + task::DRAW, F_TOMenuDrawYesNoWindow);
    c.set_word(t + task::CAN_CLOSE, F_TOMenuYesNoWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, 2);
    c.set_u16(t + task::SELECTION, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u16(t + task::EXTENT, 2);
    c.set_u8(t + task::PLAY_SOUND, 1);
    if a != 0 {
        c.set_u8(t + task::LAYER, 2);
    } else {
        c.set_u8(t + task::LAYER, 3);
    }
    c.set_word(t + task::MESSAGE, text);
    let p = prompt_of(t);
    c.set_word(p + prompt::FIRST, a);
    c.set_word(p + prompt::SECOND, b);
    c.set_int(p + prompt::OFFSET_Y, offset_y);
    c.set_int(p + prompt::WAIT_FOR_INPUT, 1);
    c.set_int(p + prompt::STYLE, 2);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_sub_cmd_open_main_c(c: &mut Ctx, text: u32, a: u32, b: u32, offset_y: i32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(g_TOMenuYesNoWindow, t);
    c.set_word(t + task::ON_REGISTER, 0);
    c.set_int(t + task::CONTROL, 0);
    c.set_word(t + task::UPDATE, F_TOMenuCtrlYesNoWindow);
    c.set_word(t + task::DRAW, F_TOMenuDrawYesNoWindow);
    c.set_word(t + task::CAN_CLOSE, F_TOMenuYesNoWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, 2);
    c.set_u16(t + task::SELECTION, 1);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    c.set_u16(t + task::EXTENT, 2);
    c.set_u8(t + task::PLAY_SOUND, 1);
    if a != 0 {
        c.set_u8(t + task::LAYER, 2);
    } else {
        c.set_u8(t + task::LAYER, 3);
    }
    c.set_word(t + task::MESSAGE, text);
    let p = prompt_of(t);
    c.set_word(p + prompt::FIRST, a);
    c.set_word(p + prompt::SECOND, b);
    c.set_int(p + prompt::OFFSET_Y, offset_y);
    c.set_int(p + prompt::WAIT_FOR_INPUT, 0);
    c.set_int(p + prompt::STYLE, 2);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn to_menu_close_yes_no_window(c: &mut Ctx) {
    let t = c.word(g_TOMenuYesNoWindow);
    if t != 0 {
        let p = prompt_of(t);
        if c.int(p + prompt::STYLE) == 2 {
            call::<i32>(c, F_TOSeqStopScene, &[1i32.into(), g_TOMenuYesNoSeqScene7.into()]);
        }
        c.set_u8(t + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TOMenuYesNoWindow, 0);
    }
}

pub fn tk_menu_open_sub_cmd_window(c: &mut Ctx, text: u32, first: u32, second: u32) -> u32 {
    menu_sub_cmd_open_main(c, text, first, second, 0)
}

pub fn menu_sub_cmd_open_a(c: &mut Ctx, text: u32, first: u32, second: u32) -> u32 {
    menu_sub_cmd_open_main_a(c, text, first, second, 0)
}

pub fn menu_sub_cmd_open_b(c: &mut Ctx, text: u32, first: u32, second: u32) -> u32 {
    menu_sub_cmd_open_main_b(c, text, first, second, 0)
}

pub fn menu_sub_cmd_open_c(c: &mut Ctx, text: u32, first: u32, second: u32) -> u32 {
    menu_sub_cmd_open_main_c(c, text, first, second, 0)
}

pub fn tk_menu_open_sub_cmd_window2(c: &mut Ctx, text: u32, a: u32, b: u32, c_arg: i32) -> u32 {
    menu_sub_cmd_open_main(c, text, a, b, c_arg)
}

pub fn to_menu_get_yes_no_window(c: &mut Ctx) -> u32 {
    c.word(g_TOMenuYesNoWindow)
}

/// `int` in C, but the game sets no result.
pub fn tk_menu_refresh_sub_cmd_help(c: &mut Ctx) {
    let t = c.word(g_TkMenuSubCmdWindow0);
    if t != 0 {
        let sel = c.i16(t + task::SELECTION) as i32;
        let help = choice_help(c, t, sel);
        call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
    }
}

pub fn menu_sub_cmd_flip_window_ctrl(c: &mut Ctx, o: u32) {
    let a_pad = call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let b = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);

    // `transition += transitionStep` stores an s16.
    let mut transition = (c.i16(o + task::TRANSITION) as i32 + c.i16(o + task::TRANSITION_STEP) as i32) as i16 as i32;
    if transition > 0x1000 {
        transition = 0x1000;
    }
    if transition < 0 {
        transition = 0;
    }
    c.set_u16(o + task::TRANSITION, transition as u16);

    let mut st = c.int(o + task::STATE);
    loop {
        match st {
            0 => {
                let sel = c.i16(o + task::SELECTION) as i32;
                let help = choice_help(c, o, sel);
                call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
                c.set_int(o + task::STATE, 2);
            }
            1 => {
                let sel = c.i16(o + task::SELECTION) as i32;
                let help = choice_help(c, o, sel);
                call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
                c.set_int(o + task::STATE, 2);
            }
            2 => {
                c.set_int(o + task::STATE, 3);
            }
            3 => {
                c.set_int(o + task::STATE, 5);
            }
            4 => {
                c.set_int(o + task::STATE, 5);
            }
            5 => {
                let transition = c.i16(o + task::TRANSITION) as i32;
                if transition != 0x1000 {
                    return;
                }
                if (trg & 0x20) != 0 {
                    let check = c.word(o + task::CONTROL);
                    let r = if check != 0 {
                        let sel = c.i16(o + task::SELECTION) as i32;
                        let step = c.i8(o + task::SELECTION_STEP) as i32;
                        call::<i32>(c, check, &[o.into(), sel.into(), step.into()])
                    } else {
                        1
                    };
                    if r != 0 {
                        play_se(c, 0x8000_0001u32 as i32);
                        c.set_int(o + task::STATE, 6);
                    } else {
                        call::<()>(c, F_SndSepPlaySimple, &[(0x8000_0003u32 as i32).into()]);
                        return;
                    }
                } else if (trg & 0x40) != 0 {
                    play_se(c, 0x8000_0004u32 as i32);
                    c.set_int(o + task::STATE, 8);
                } else {
                    let item_count = c.u16(o + task::ITEM_COUNT) as i32;
                    if item_count >= 2 {
                        if (b & 0x8000) != 0 {
                            play_se(c, 0x8000_0001u32 as i32);
                            let mut sel = c.i16(o + task::SELECTION) as i32 - 1;
                            if sel < 0 {
                                sel = c.u16(o + task::ITEM_COUNT) as i32 - 1;
                            }
                            c.set_u16(o + task::SELECTION, sel as u16);
                            let help = choice_help(c, o, sel);
                            call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
                            return;
                        } else if (b & 0x2000) != 0 {
                            play_se(c, 0x8000_0001u32 as i32);
                            let mut sel = c.i16(o + task::SELECTION) as i32 + 1;
                            if sel >= c.u16(o + task::ITEM_COUNT) as i32 {
                                sel = 0;
                            }
                            c.set_u16(o + task::SELECTION, sel as u16);
                            let help = choice_help(c, o, sel);
                            call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
                            return;
                        }
                    }
                    let switch_mode = c.u8(o + task::SWITCH_MODE);
                    if switch_mode == 0 {
                        if call::<i32>(c, F_TkMenuGetPlayerListMax, &[]) < 2 {
                            return;
                        }
                        if call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) == 0 {
                            return;
                        }
                        if (b & 4) != 0 && a_pad == 4 {
                            play_se(c, 0x8000_0004u32 as i32);
                            call::<()>(c, F_TkMenuSetPrevPlayer, &[]);
                            return;
                        } else if (b & 8) != 0 && a_pad == 8 {
                            play_se(c, 0x8000_0004u32 as i32);
                            call::<()>(c, F_TkMenuSetNextPlayer, &[]);
                            return;
                        }
                    } else if switch_mode == 1 {
                        if call::<i32>(c, F_TkMenuGetSummonListMax, &[]) < 2 {
                            return;
                        }
                        if call::<i32>(c, F_TkMenuGetPlayerSwitchEnabled, &[]) == 0 {
                            return;
                        }
                        if (b & 4) != 0 && a_pad == 4 {
                            play_se(c, 0x8000_0004u32 as i32);
                            call::<()>(c, F_TkMenuSetPrevSummon, &[]);
                            return;
                        } else if (b & 8) != 0 && a_pad == 8 {
                            play_se(c, 0x8000_0004u32 as i32);
                            call::<()>(c, F_TkMenuSetNextSummon, &[]);
                            return;
                        }
                    }
                }
            }
            6 => {
                c.set_u8(o + task::SELECTION_STEP, 1i8 as u8);
                let sel = c.i16(o + task::SELECTION);
                c.set_u16(o + task::RESULTS, sel as u16);
                c.set_int(o + task::STATE, 7);
            }
            8 => {
                c.set_u8(o + task::SELECTION_STEP, (-1i8) as u8);
                c.set_int(o + task::STATE, 9);
                st = 10;
                continue;
            }
            9 => {
                st = 10;
                continue;
            }
            10 => {
                c.set_int(o + task::STATE, 11);
            }
            14 => {
                c.set_int(o + task::STATE, 15);
            }
            15 => {
                c.set_int(o + task::STATE, 16);
            }
            16 => {
                c.set_int(o + task::STATE, 4);
            }
            7 | 11 | 12 | 13 => {}
            _ => {}
        }
        break;
    }
}

pub fn menu_sub_cmd_draw_row(c: &mut Ctx, o: u32) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);

    let x0 = c.i16(o + task::X) as i32;
    let y0 = c.i16(o + task::Y) as i32;
    let spc = c.u16(o + task::CHOICE_SPACING) as i32;
    let ratio = c.i16(o + task::TRANSITION) as i32;
    let mut sum: i32 = 0;
    let sel = c.i16(o + task::SELECTION) as i32;
    let sc_w = (c.i16(o + task::WIDTH) as i32 * ratio + (choice_width(c, o, sel) + 0x18) * (0x1000 - ratio)) / 0x1000;
    let cnt = c.u16(o + task::ITEM_COUNT) as i32 - 1;

    let mut i: i32 = 0;
    while i < sel {
        sum += choice_width(c, o, i) + spc;
        i += 1;
    }

    let sc_w2 = sc_w - 0x18;
    let sc_x = x0 + 0xC;
    let ty = y0 + 2;
    let base_x = (x0 * ratio + (x0 - sum - 0x24) * (0x1000 - ratio)) / 0x1000;

    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);
    let hide_plate = c.int(o + task::DATA + list_data::HIDE_PLATE);
    if hide_plate != 1 {
        call::<()>(
            c,
            F_TOMkpShapePair,
            &[
                0xD8i32.into(),
                0xD9i32.into(),
                x0.into(),
                y0.into(),
                (c.i16(o + task::WIDTH) as i32).into(),
                (0x8010_1010u32 as i32).into(),
                (0x8010_1010u32 as i32).into(),
            ],
        );
    }
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);

    let mut curx = base_x + 0x30;
    let mut i: i32 = 0;
    while i <= cnt {
        let w = choice_width(c, o, i);
        let txt = choice_label(c, o, i);
        let check = c.word(o + task::CONTROL);
        let ok = if check != 0 {
            call::<i32>(c, check, &[o.into(), i.into(), 0i32.into()])
        } else {
            1
        };
        let col = if ok == 0 { 1i32 } else { 0i32 };
        call::<()>(c, F_TODrawScissorXYWH, &[sc_x.into(), 0i32.into(), sc_w2.into(), 0x19fi32.into()]);
        call::<()>(c, F_TOMkpBaseMesFont, &[txt.into(), curx.into(), ty.into(), col.into()]);
        call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);

        let sel_cur = c.i16(o + task::SELECTION) as i32;
        if i == sel_cur {
            let selection_step = c.i8(o + task::SELECTION_STEP) as i32;
            let cursor_offset = c.int(o + task::DATA + list_data::CURSOR_OFFSET);
            if selection_step <= 0 {
                call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), curx.into(), ty.into()]);
                call::<()>(c, F_TOClearEntry, &[(cursor_offset + 0xF).into()]);
            } else {
                let tw = call::<u16>(c, F_TkMn2StringWidth, &[txt.into()]) as i32;
                call::<()>(
                    c,
                    F_TOMoveEntry,
                    &[(cursor_offset + 0xF).into(), curx.into(), ty.into(), tw.into()],
                );
                call::<()>(c, F_TOMenuSet, &[(cursor_offset + 0xF).into(), 1i32.into()]);
                call::<()>(c, F_TOMkpWindowEntryBar, &[(cursor_offset + 0xF).into()]);
            }
        }
        curx += w + spc;
        i += 1;
    }

    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
}

pub fn menu_sub_cmd_draw_items(c: &mut Ctx, o: u32) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);

    let p = c.word(g_TkMenuSubCmdWindow0);
    let cnt = c.u16(o + task::ITEM_COUNT) as i32 - 1;
    let spc = c.u16(o + task::CHOICE_SPACING) as i32;
    let ty = c.i16(p + task::Y) as i32 + 2;
    let p_sel = c.i16(p + task::SELECTION) as i32;
    let p_transition = c.i16(p + task::TRANSITION) as i32;
    let p_width = c.i16(p + task::WIDTH) as i32;
    let p_x = c.i16(p + task::X) as i32;
    let mut curx = p_x
        + (p_width * p_transition + (choice_width(c, p, p_sel) + 0x18) * (0x1000 - p_transition)) / 0x1000
        + 0x30;

    let mut i: i32 = 0;
    while i <= cnt {
        let o_x = c.i16(o + task::X) as i32;
        let o_width = c.i16(o + task::WIDTH) as i32;
        call::<()>(c, F_TODrawScissorXYWH, &[o_x.into(), 0i32.into(), o_width.into(), 0x19fi32.into()]);
        let w = choice_width(c, o, i);
        let txt = choice_label(c, o, i);
        let check = c.word(o + task::CONTROL);
        let ok = if check != 0 {
            call::<i32>(c, check, &[o.into(), i.into(), 0i32.into()])
        } else {
            1
        };
        call::<()>(
            c,
            F_TOMkpBaseMesFont,
            &[txt.into(), curx.into(), ty.into(), (if ok == 0 { 1i32 } else { 0i32 }).into()],
        );
        call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1ffi32.into(), 0x19fi32.into()]);

        let sel_cur = c.i16(o + task::SELECTION) as i32;
        if i == sel_cur {
            let selection_step = c.i8(o + task::SELECTION_STEP) as i32;
            let cursor_offset = c.int(o + task::DATA + list_data::CURSOR_OFFSET);
            if selection_step <= 0 {
                let o_transition = c.i16(o + task::TRANSITION) as i32;
                if o_transition == 0x1000 {
                    call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), curx.into(), ty.into()]);
                    call::<()>(c, F_TOClearEntry, &[(cursor_offset + 0xF).into()]);
                }
            } else {
                let tw = call::<u16>(c, F_TkMn2StringWidth, &[txt.into()]) as i32;
                call::<()>(
                    c,
                    F_TOMoveEntry,
                    &[(cursor_offset + 0xF).into(), curx.into(), ty.into(), tw.into()],
                );
                call::<()>(c, F_TOMenuSet, &[(cursor_offset + 0xF).into(), 1i32.into()]);
                call::<()>(c, F_TOMkpWindowEntryBar, &[(cursor_offset + 0xF).into()]);
            }
        }
        curx += w + spc;
        i += 1;
    }

    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
}

pub fn menu_sub_cmd_window_init_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_sub_cmd_set_brush(c: &mut Ctx, o: u32) -> i32 {
    let cursor_offset = c.int(o + task::DATA + list_data::CURSOR_OFFSET);
    call::<()>(c, F_TOMenuSet, &[(cursor_offset + 0xF).into(), 0i32.into()]);
    1
}

pub fn menu_sub_cmd_cursor_at_top(c: &mut Ctx, o: u32) -> i32 {
    if (c.i16(o + task::TRANSITION) as i32) < 1 {
        1
    } else {
        0
    }
}

pub fn tk_menu_open_sub_cmd_window_main(
    c: &mut Ctx,
    cb: u32,
    labels: u32,
    help: u32,
    cnt: i32,
    width: i32,
    mode: i32,
) -> u32 {
    let o = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(o + task::ON_REGISTER, F_MenuSubCmd_WindowInitNop);
    c.set_word(o + task::UPDATE, F_MenuSubCmd_FlipWindowCtrl);
    c.set_word(o + task::DRAW, F_MenuSubCmd_DrawRow);
    c.set_word(o + task::CAN_CLOSE, F_MenuSubCmd_SetBrush);
    c.set_word(o + task::CONTROL, cb);
    c.set_u16(o + task::WIDTH, width as u16);
    c.set_u16(o + task::TRANSITION, 0x1000u16);
    c.set_u8(o + task::LAYER, 2);
    c.set_u8(o + task::GROUP, 3);
    c.set_u8(o + task::SWITCH_MODE, mode as u8);
    c.set_u16(o + task::ITEM_COUNT, cnt as u16);
    c.set_u16(o + task::SELECTION, 0);
    c.set_u8(o + task::REQUIRED_SELECTIONS, 1);
    c.set_u8(o + task::PLAY_SOUND, 1);
    c.set_u16(o + task::TRANSITION_STEP, 0);

    let mut total: i32 = 0;
    let mut i: i32 = 0;
    while i < cnt {
        let a = c.word(labels + (i as u32) * 4);
        let b = c.word(help + (i as u32) * 4);
        let tw = call::<u16>(c, F_TkMn2StringWidth, &[a.into()]) as i32;
        total += tw;
        set_choice_label(c, o, i, a);
        set_choice_help(c, o, i, b);
        set_choice_width(c, o, i, tw);
        i += 1;
    }

    c.set_int(o + task::DATA + list_data::CURSOR_OFFSET, 0);
    c.set_u16(o + task::EXTENT, total as u16);

    let mut w = c.i16(o + task::WIDTH) as i32;
    let min_w = (cnt - 1) * 0x20 + 0x60;
    if w < total + min_w {
        w = total + min_w;
        if w > 0x1F0 {
            w = 0x1F0;
        }
        c.set_u16(o + task::WIDTH, w as u16);
    } else {
        // keep width as is
    }

    if cnt >= 2 {
        let used = total + 0x60;
        let spacing = (c.i16(o + task::WIDTH) as i32 - used) / (cnt - 1);
        c.set_u16(o + task::CHOICE_SPACING, spacing as u16);
        // The C code clamps the stored (unsigned) field, not the raw value.
        let stored = c.u16(o + task::CHOICE_SPACING) as i32;
        let clamped = if stored < 0x20 {
            0x20
        } else if stored > 0x80 {
            0x80
        } else {
            stored
        };
        c.set_u16(o + task::CHOICE_SPACING, clamped as u16);
    } else {
        c.set_u16(o + task::CHOICE_SPACING, 0);
    }

    call::<()>(c, F_TkMenuMainRegistWindow, &[o.into()]);
    o
}

pub fn tk_menu_open_sub_cmd_window_std_width(c: &mut Ctx, a: u32, b: u32, c_labels: u32, d: i32, e: i32) {
    let o = tk_menu_open_sub_cmd_window_main(c, a, b, c_labels, d, 0x17D, e);
    c.set_word(g_TkMenuSubCmdWindow0, o);
    c.set_u16(o + task::X, 0x11);
    c.set_u16(o + task::Y, 0x25);
}

pub fn tk_menu_open_sub_cmd_window_rect(
    c: &mut Ctx,
    a: u32,
    b: u32,
    c_labels: u32,
    d: i32,
    e: i32,
    f: i32,
) -> u32 {
    let o = tk_menu_open_sub_cmd_window_main(c, a, b, c_labels, d, f, e);
    c.set_word(g_TkMenuSubCmdWindow0, o);
    c.set_u16(o + task::X, 0x11);
    c.set_u16(o + task::Y, 0x25);
    c.word(g_TkMenuSubCmdWindow0)
}

pub fn menu_sub_cmd_center_x(c: &mut Ctx, o: u32) {
    let width = c.i16(o + task::WIDTH) as i32;
    c.set_u16(o + task::X, ((0x200 - width) / 2) as u16);
}

pub fn menu_sub_cmd_center_open(c: &mut Ctx) {
    let o = c.word(g_TkMenuSubCmdWindow0);
    if o != 0 {
        menu_sub_cmd_center_x(c, o);
    }
}

pub fn tk_menu_open_sub_cmd_window_beside(c: &mut Ctx, a: u32, b: u32, c_labels: u32, d: i32, e: i32) -> u32 {
    let mut y: i32 = 0x165;
    let p = c.word(g_TkMenuSubCmdWindow0);
    if p != 0 {
        let sel = c.i16(p + task::SELECTION) as i32;
        y = c.i16(p + task::WIDTH) as i32;
        y -= 0x18;
        y -= choice_width(c, p, sel);
    }
    let o = tk_menu_open_sub_cmd_window_main(c, a, b, c_labels, d, y, e);
    c.set_word(g_TkMenuSubCmdWindow1, o);
    c.set_u16(o + task::TRANSITION, 0);
    c.set_u8(o + task::LAYER, 3);
    c.set_u8(o + task::OWNER, 0);
    c.set_word(o + task::CAN_CLOSE, F_MenuSubCmd_CursorAtTop);
    c.set_word(o + task::DRAW, F_MenuSubCmd_DrawItems);
    let p2 = c.word(g_TkMenuSubCmdWindow0);
    let x = if p2 != 0 {
        c.i16(p2 + task::X) as i32 + c.i16(p2 + task::WIDTH) as i32 - c.i16(o + task::WIDTH) as i32
    } else {
        0x30
    };
    c.set_int(o + task::DATA + list_data::HIDE_PLATE, 1);
    c.set_u16(o + task::X, x as u16);
    c.set_u16(o + task::Y, 0x25);
    c.set_int(o + task::DATA + list_data::CURSOR_OFFSET, -1);
    o
}

pub fn tk_menu_set_sub_cmd_window_cursor(c: &mut Ctx, v: i32) {
    let o = c.word(g_TkMenuSubCmdWindow0);
    if o != 0 {
        c.set_u8(o + task::SELECTION_STEP, 1i8 as u8);
        c.set_u16(o + task::RESULTS, v as u16);
        c.set_u16(o + task::SELECTION, v as u16);
        c.set_int(o + task::STATE, 6);
    }
}

pub fn tk_menu_restart_sub_cmd_window2(c: &mut Ctx) {
    let o = c.word(g_TkMenuSubCmdWindow0);
    if o != 0 {
        c.set_u8(o + task::SELECTION_STEP, 0);
        c.set_int(o + task::STATE, 1);
    }
}

pub fn tk_menu_restart_sub_cmd_window1(c: &mut Ctx) {
    let o = c.word(g_TkMenuSubCmdWindow1);
    if o != 0 {
        c.set_u8(o + task::SELECTION_STEP, 0);
        c.set_int(o + task::STATE, 1);
    }
}

pub fn tk_menu_close_sub_cmd_window(c: &mut Ctx) {
    let o = c.word(g_TkMenuSubCmdWindow0);
    if o != 0 {
        c.set_u8(o + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuSubCmdWindow0, 0);
    }
}

pub fn tk_menu_close_sub_cmd_window1(c: &mut Ctx) {
    let o = c.word(g_TkMenuSubCmdWindow1);
    if o != 0 {
        c.set_u8(o + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuSubCmdWindow1, 0);
    }
}

pub fn menu_sub_cmd_set_value(c: &mut Ctx, v: i32) -> i32 {
    let o = c.word(g_TkMenuSubCmdWindow0);
    if o != 0 {
        c.set_u16(o + task::TRANSITION_STEP, v as u16);
    }
    0
}

pub fn menu_sub_cmd_set_value2(c: &mut Ctx, v: i32) -> i32 {
    let o = c.word(g_TkMenuSubCmdWindow1);
    if o != 0 {
        c.set_u16(o + task::TRANSITION_STEP, v as u16);
    }
    0
}

game! {
    F_TOMenuDrawYesNoWindow => to_menu_draw_yes_no_window(u32);
    F_TOMenuYesNoWindowCanClose => to_menu_yes_no_window_can_close(u32) -> i32;
    F_MenuSubCmd_OpenMain => menu_sub_cmd_open_main(u32, u32, u32, i32) -> u32;
    F_MenuSubCmd_OpenMainA => menu_sub_cmd_open_main_a(u32, u32, u32, i32) -> u32;
    F_MenuSubCmd_OpenMainB => menu_sub_cmd_open_main_b(u32, u32, u32, i32) -> u32;
    F_MenuSubCmd_OpenMainC => menu_sub_cmd_open_main_c(u32, u32, u32, i32) -> u32;
    F_TOMenuCloseYesNoWindow => to_menu_close_yes_no_window();
    F_TkMenuOpenSubCmdWindow => tk_menu_open_sub_cmd_window(u32, u32, u32) -> u32;
    F_MenuSubCmd_OpenA => menu_sub_cmd_open_a(u32, u32, u32) -> u32;
    F_MenuSubCmd_OpenB => menu_sub_cmd_open_b(u32, u32, u32) -> u32;
    F_MenuSubCmd_OpenC => menu_sub_cmd_open_c(u32, u32, u32) -> u32;
    F_TkMenuOpenSubCmdWindow2 => tk_menu_open_sub_cmd_window2(u32, u32, u32, i32) -> u32;
    F_TOMenuGetYesNoWindow => to_menu_get_yes_no_window() -> u32;
    F_TkMenuRefreshSubCmdHelp => tk_menu_refresh_sub_cmd_help();
    F_MenuSubCmd_FlipWindowCtrl => menu_sub_cmd_flip_window_ctrl(u32);
    F_MenuSubCmd_DrawRow => menu_sub_cmd_draw_row(u32);
    F_MenuSubCmd_DrawItems => menu_sub_cmd_draw_items(u32);
    F_MenuSubCmd_WindowInitNop => menu_sub_cmd_window_init_nop(u32);
    F_MenuSubCmd_SetBrush => menu_sub_cmd_set_brush(u32) -> i32;
    F_MenuSubCmd_CursorAtTop => menu_sub_cmd_cursor_at_top(u32) -> i32;
    F_TkMenuOpenSubCmdWindowMain => tk_menu_open_sub_cmd_window_main(u32, u32, u32, i32, i32, i32) -> u32;
    F_TkMenuOpenSubCmdWindowStdWidth => tk_menu_open_sub_cmd_window_std_width(u32, u32, u32, i32, i32);
    F_TkMenuOpenSubCmdWindowRect => tk_menu_open_sub_cmd_window_rect(u32, u32, u32, i32, i32, i32) -> u32;
    F_MenuSubCmd_CenterX => menu_sub_cmd_center_x(u32);
    F_MenuSubCmd_CenterOpen => menu_sub_cmd_center_open();
    F_TkMenuOpenSubCmdWindowBeside => tk_menu_open_sub_cmd_window_beside(u32, u32, u32, i32, i32) -> u32;
    F_TkMenuSetSubCmdWindowCursor => tk_menu_set_sub_cmd_window_cursor(i32);
    F_TkMenuRestartSubCmdWindow2 => tk_menu_restart_sub_cmd_window2();
    F_TkMenuRestartSubCmdWindow1 => tk_menu_restart_sub_cmd_window1();
    F_TkMenuCloseSubCmdWindow => tk_menu_close_sub_cmd_window();
    F_TkMenuCloseSubCmdWindow1 => tk_menu_close_sub_cmd_window1();
    F_MenuSubCmd_SetValue => menu_sub_cmd_set_value(i32) -> i32;
    F_MenuSubCmd_SetValue2 => menu_sub_cmd_set_value2(i32) -> i32;
}
