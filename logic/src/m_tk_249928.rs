//! Main menu (Tk): command list, character rows, option windows and the ability map screen.
use crate::prelude::*;

mod task {
    pub const ON_REGISTER: u32 = 0x08;
    pub const UPDATE: u32 = 0x0C;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CLOSE: u32 = 0x18;
    pub const STEP: u32 = 0x1C;
    pub const GROUP: u32 = 0x36;
    pub const LAYER: u32 = 0x3E;
    pub const CLOSE_REQUESTED: u32 = 0x41;
}

mod option {
    pub const SIZE: u32 = 8;
    pub const MENU: u32 = 0;
    pub const ENABLED: u32 = 4;
    pub const PLAYER_SELECT: u32 = 6;
}

mod command {
    pub const HELP: u32 = 0x08;
}

mod pos {
    pub const X: u32 = 0;
    pub const Y: u32 = 2;
}

/// Address of element `index` of an array whose elements take `size` bytes.
fn at(base: u32, index: i32, size: u32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(size))
}

fn option_at(index: i32) -> u32 {
    at(g_TkMenuMainOptionTable, index, option::SIZE)
}

fn swap_row(index: i32) -> u32 {
    at(g_TkMenuMainSwapRows, index, 4)
}

fn row_slide(index: i32) -> u32 {
    at(g_TkMenuMainRowSlide, index, 2)
}

fn row_delay(index: i32) -> u32 {
    at(g_TkMenuMainRowDelay, index, 2)
}

/// `tkFinishPacket` of menu_packet.h: closes the DMA tag at `tag` for the packet ending at `end`.
fn finish_packet(c: &mut Ctx, tag: u32, end: u32) {
    let count = (end.wrapping_sub(tag).wrapping_add(15) / 16).wrapping_sub(1);
    let direct: u32 = 0x5000_0000;
    c.set_u8(tag + 3, 0x10);
    c.set_u8(tag + 2, 0);
    c.set_u16(tag, count as u16);
    c.set_word(tag + 4, 0);
    c.set_word(tag + 8, 0);
    c.set_word(tag + 12, direct | count);
}

/// `TkMenuMainGetOptionMenu`, `TkMenuMainGetOptionEnabled`, `MenuMain_OptionY` read one line of the main menu table.
pub fn tk_menu_main_get_option_menu(c: &mut Ctx, i: i32) -> i32 {
    c.int(option_at(i).wrapping_add(option::MENU))
}

pub fn tk_menu_main_get_option_enabled(c: &mut Ctx, i: i32) -> i32 {
    c.i16(option_at(i).wrapping_add(option::ENABLED)) as i32
}

fn menu_main_option_y(c: &mut Ctx, i: i32) -> i32 {
    c.i16(option_at(i).wrapping_add(option::PLAYER_SELECT)) as i32
}

fn tk_menu_main_get_max_options(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuMainMaxOptions)
}

/// Shows the help text of the main menu line `index`.
fn set_help_of_option(c: &mut Ctx, index: i32) {
    let menu = tk_menu_main_get_option_menu(c, index);
    let help = call::<u32>(c, F_TkMenuMainHelp, &[menu.into()]);
    call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
}

pub fn tk_menu_get_command_help(c: &mut Ctx, id: i32) -> u32 {
    let sel = (call::<i32>(c, F_AtelGetSaveConfigHiragana, &[]) != 0) as u32;
    with_stack(c, 4, |c, pos_slot| {
        let t = call::<u32>(c, F_MsGetRomPlyCommand, &[id.into(), pos_slot.into()]);
        let pos = c.word(pos_slot);
        let offset = c.u16(t + command::HELP + sel * 4);
        pos.wrapping_add(offset as u32)
    })
}

pub fn tk_menu_draw_shape_xy(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let p = c.word(g_TkMenuPacketPtr);
    let tag = p;
    c.set_word(g_TkMenuPacketPtr, p.wrapping_add(0x10));
    let end = call::<u32>(c, F_TOAddPktShapeXY, &[p.wrapping_add(0x10).into(), cc.into(), a.into(), b.into()]);
    c.set_word(g_TkMenuPacketPtr, end);
    let end = c.word(g_TkMenuPacketPtr);
    finish_packet(c, tag, end);
}

pub fn tk_menu_main_get_cmd_slide(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuMainCmdSlide)
}

pub fn tk_mn2_get_main_pos(c: &mut Ctx) {
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMn2SeqRectNoActive.into(), g_TkMn2MainPlateRect.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMn2SeqPosNoActive.into(), g_TkMn2MainPlatePos.into()]);
    call::<()>(c, F_TkMn2SeqGetPos, &[g_TkMn2SeqPosNmBlkLine.into(), g_TkMn2MainPos.into()]);
    call::<()>(c, F_TkMn2SeqGetRect, &[g_TkMn2SeqRectNmBlkLine.into(), g_TkMn2MainRect.into()]);
    let color0 = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMn2SeqColNoActive0.into()]);
    c.set_int(g_TkMn2MainPlateColor0, color0);
    let color1 = call::<i32>(c, F_TkMn2SeqGetColor, &[g_TkMn2SeqColNoActive1.into()]);
    c.set_int(g_TkMn2MainPlateColor1, color1);
}

pub fn tk_menu_main_open_option(c: &mut Ctx, option: i32) -> i32 {
    c.set_int(g_TkMenuMainCursorPlayer, -1);
    let r = tk_menu_main_get_option_menu(c, option);
    let active = match r {
        10 => Some(15),
        20 => Some(20),
        4 => Some(6),
        2 => Some(4),
        0 => Some(3),
        5 => Some(7),
        1 => Some(2),
        8 => Some(10),
        15 => Some(21),
        7 => Some(9),
        _ => None,
    };
    if let Some(menu) = active {
        call::<()>(c, F_TkMenuMainActiveMenu, &[menu.into(), 0i32.into()]);
        call::<()>(c, F_TkMenuMainSleepMenu, &[1i32.into()]);
    }
    r
}

/// Opens the menu of the selected main menu entry, stores the matching state and returns it.
fn tk_menu_main_open_selected(c: &mut Ctx, state: u32) -> i32 {
    let cursor = c.int(g_TkMenuMainOptionCursor);
    let r = tk_menu_main_open_option(c, cursor);
    let next = if r == 3 {
        0x1B
    } else if r == 9 {
        0x1F
    } else {
        0x19
    };
    c.set_int(state, next);
    next
}

pub fn tk_menu_ctrl_main(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as i32;
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as i32;
    let fade = (c.i16(g_TkMenuMainFade) as i32).wrapping_add(0xAA);
    c.set_u16(g_TkMenuMainFade, fade as u16);
    if (c.i16(g_TkMenuMainFade) as i32) >= 0x1000 {
        c.set_u16(g_TkMenuMainFade, 0x1000);
    }
    let state = o.wrapping_add(task::STEP);
    let mut st = c.int(state);
    loop {
        match st {
            0 => {
                call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[(-0x10i32).into()]);
                c.set_int(state, 1);
            }
            1 => {
                if (c.i16(g_TkMenuMainFade) as i32) >= 0x1000 && c.i16(g_TkMenuMainRowSlideDone) == 0 {
                    c.set_int(state, 2);
                }
            }
            2 | 3 => {
                call::<i32>(c, F_TkMenuMainSetIgnoreJoinFlag, &[0i32.into()]);
                c.set_int(state, 4);
            }
            4 | 5 => {
                if st == 4 {
                    c.set_int(state, 5);
                }
                if (trg & 0x20) != 0 {
                    let cursor = c.int(g_TkMenuMainOptionCursor);
                    if tk_menu_main_get_option_enabled(c, cursor) != 0 {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        let cursor = c.int(g_TkMenuMainOptionCursor);
                        if tk_menu_main_get_option_menu(c, cursor) == 6 {
                            st = 0xA;
                            continue;
                        }
                        let cursor = c.int(g_TkMenuMainOptionCursor);
                        let y = menu_main_option_y(c, cursor);
                        if y == 0 {
                            st = tk_menu_main_open_selected(c, state);
                            continue;
                        }
                        if y == 2 {
                            call::<i32>(c, F_TkMenuMainSetIgnoreJoinFlag, &[1i32.into()]);
                        } else {
                            call::<i32>(c, F_TkMenuMainSetIgnoreJoinFlag, &[0i32.into()]);
                            let pos = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
                            let max = call::<i32>(c, F_TkMenuGetPlayerListMax, &[]);
                            if pos >= max {
                                let max2 = call::<i32>(c, F_TkMenuGetPlayerListMax, &[]);
                                call::<()>(c, F_TkMenuSetCurrentPlayerPos, &[max2.wrapping_sub(1).into()]);
                            }
                        }
                        c.set_int(state, 6);
                    } else {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
                    }
                } else if (trg & 0x40) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0004u32.into()]);
                    c.set_int(state, 0x23);
                } else if (rep & 0x1000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let cursor = c.int(g_TkMenuMainOptionCursor).wrapping_sub(1);
                    c.set_int(g_TkMenuMainOptionCursor, cursor);
                    if cursor < 0 {
                        let max = tk_menu_main_get_max_options(c);
                        c.set_int(g_TkMenuMainOptionCursor, max.wrapping_sub(1));
                    }
                    let cursor = c.int(g_TkMenuMainOptionCursor);
                    set_help_of_option(c, cursor);
                } else if (rep & 0x4000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let cursor = c.int(g_TkMenuMainOptionCursor).wrapping_add(1);
                    c.set_int(g_TkMenuMainOptionCursor, cursor);
                    let max = tk_menu_main_get_max_options(c);
                    if cursor >= max {
                        c.set_int(g_TkMenuMainOptionCursor, 0);
                    }
                    let cursor = c.int(g_TkMenuMainOptionCursor);
                    set_help_of_option(c, cursor);
                }
            }
            6 | 7 => {
                if st == 6 {
                    let player = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                    c.set_int(g_TkMenuMainCursorPlayer, player);
                    c.set_int(state, 7);
                }
                if (trg & 0x20) != 0 {
                    let pos = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
                    let max = call::<i32>(c, F_TkMenuGetPlayerListMax, &[]);
                    if pos < max {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        st = tk_menu_main_open_selected(c, state);
                        continue;
                    }
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
                } else if (trg & 0x40) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0004u32.into()]);
                    c.set_int(state, 8);
                } else if call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]) >= 2 {
                    if (rep & 0x1000) != 0 {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        call::<()>(c, F_TkMenuSetPrevPlayer2, &[]);
                    } else if (rep & 0x4000) != 0 {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        call::<()>(c, F_TkMenuSetNextPlayer2, &[]);
                    } else {
                        break;
                    }
                    let player = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                    c.set_int(g_TkMenuMainCursorPlayer, player);
                }
            }
            8 | 9 => {
                if st == 8 {
                    c.set_int(g_TkMenuMainCursorPlayer, -1);
                    c.set_int(state, 9);
                }
                c.set_int(state, 2);
            }
            10 => {
                let pos = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
                c.set_int(swap_row(0), pos);
                c.set_int(swap_row(1), -1);
                c.set_int(state, 0xC);
            }
            11 => {
                c.set_int(swap_row(1), -1);
                c.set_int(state, 0xC);
            }
            12 => c.set_int(state, 0xD),
            13 => c.set_int(state, 0xE),
            14 => {
                if (trg & 0x20) != 0 {
                    let row = c.int(swap_row(0));
                    let ply = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[row.into()]);
                    let joined = call::<i32>(c, F_MsGetSavePlyJoin, &[ply.into()]);
                    if joined != 0 {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        c.set_int(state, 0x11);
                    } else {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
                    }
                } else if (trg & 0x40) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0004u32.into()]);
                    c.set_int(state, 0xF);
                } else if (rep & 0x4000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let row = c.int(swap_row(0)).wrapping_add(1);
                    c.set_int(swap_row(0), row);
                    let max = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
                    if row >= max {
                        c.set_int(swap_row(0), 0);
                    }
                } else if (rep & 0x1000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let row = c.int(swap_row(0)).wrapping_sub(1);
                    c.set_int(swap_row(0), row);
                    if row < 0 {
                        let max = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
                        c.set_int(swap_row(0), max.wrapping_sub(1));
                    }
                }
            }
            15 | 16 => {
                if st == 15 {
                    c.set_int(swap_row(0), -1);
                    c.set_int(swap_row(1), -1);
                    c.set_int(state, 0x10);
                }
                call::<()>(c, F_TkMsSetSaveParamAll, &[]);
                c.set_int(state, 3);
            }
            17 | 18 => {
                if st == 17 {
                    let row = c.int(swap_row(0));
                    c.set_int(swap_row(1), row);
                    c.set_int(state, 0x12);
                }
                c.set_int(state, 0x13);
            }
            19 | 20 => {
                if st == 19 {
                    c.set_int(state, 0x14);
                }
                if (trg & 0x20) != 0 {
                    let row0 = c.int(swap_row(0));
                    let row1 = c.int(swap_row(1));
                    let mut ok = row0 != row1;
                    if ok {
                        let ply = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[row1.into()]);
                        ok = call::<i32>(c, F_MsGetSavePlyJoin, &[ply.into()]) != 0;
                    }
                    if ok {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                        c.set_int(state, 0x15);
                    } else {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
                    }
                } else if (trg & 0x40) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0004u32.into()]);
                    c.set_int(state, 0x17);
                } else if (rep & 0x1000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let row = c.int(swap_row(1)).wrapping_sub(1);
                    c.set_int(swap_row(1), row);
                    if row < 0 {
                        let max = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
                        c.set_int(swap_row(1), max.wrapping_sub(1));
                    }
                } else if (rep & 0x4000) != 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    let row = c.int(swap_row(1)).wrapping_add(1);
                    c.set_int(swap_row(1), row);
                    let max = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
                    if row >= max {
                        c.set_int(swap_row(1), 0);
                    }
                }
            }
            21 | 22 => {
                if st == 21 {
                    let row0 = c.int(swap_row(0));
                    let row1 = c.int(swap_row(1));
                    call::<()>(c, F_TkMenuExchangePlayerPos, &[row0.into(), row1.into()]);
                    let row = c.int(swap_row(1));
                    c.set_int(swap_row(0), row);
                    c.set_int(swap_row(1), -1);
                    c.set_int(state, 0x16);
                }
                c.set_int(state, 0xB);
            }
            23 | 24 => {
                if st == 23 {
                    c.set_int(state, 0x18);
                }
                c.set_int(state, 0xB);
            }
            25 => {
                call::<()>(c, F_TkMsSetSaveParamAll, &[]);
                c.set_int(state, 0x1A);
            }
            26 => {
                if c.int(g_TkMenuMainCmdDone) != 0 {
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[0i32.into()]);
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[3i32.into()]);
                    c.set_int(state, 2);
                }
            }
            27 => {
                call::<i32>(c, F_TkMenuSetDrawShadeRatioStep, &[0xAi32.into()]);
                c.set_int(state, 0x1C);
            }
            28 => {
                if call::<i32>(c, F_TkMenuGetDrawShadeRatio, &[]) >= 0x80 {
                    call::<()>(c, F_TkMenuMainActiveMenu, &[0x13i32.into(), 0i32.into()]);
                    call::<()>(c, F_TkMenuMainSleepMenu, &[1i32.into()]);
                    c.set_int(state, 0x1D);
                }
            }
            29 => {
                if c.int(g_TkMenuMainCmdDone) != 0 {
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[0i32.into()]);
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[3i32.into()]);
                    call::<i32>(c, F_TkMenuSetDrawShadeRatioStep, &[(-0xAi32).into()]);
                    c.set_int(state, 0x1E);
                }
            }
            31 => {
                call::<i32>(c, F_TkMenuSetDrawShadeRatioStep, &[0xAi32.into()]);
                c.set_int(state, 0x20);
            }
            32 => {
                if call::<i32>(c, F_TkMenuGetDrawShadeRatio, &[]) >= 0x80 {
                    call::<()>(c, F_TkMenuMainActiveMenu, &[0xBi32.into(), 0i32.into()]);
                    call::<()>(c, F_TkMenuMainSleepMenu, &[1i32.into()]);
                    c.set_int(state, 0x21);
                }
            }
            33 => {
                if c.int(g_TkMenuMainCmdDone) != 0 {
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[0i32.into()]);
                    call::<()>(c, F_TkMenuMainFreeWindowGroup, &[3i32.into()]);
                    call::<i32>(c, F_TkMenuSetDrawShadeRatioStep, &[(-0xAi32).into()]);
                    c.set_int(state, 0x22);
                }
            }
            30 | 34 => {
                if call::<i32>(c, F_TkMenuGetDrawShadeRatio, &[]) > 0 {
                    break;
                }
                c.set_int(state, 2);
            }
            35 | 36 => {
                if st == 35 {
                    c.set_int(state, 0x24);
                }
                if call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
                    call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[0x10i32.into()]);
                    c.set_int(state, 0x25);
                }
            }
            37 => {
                if call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) >= 0x80 {
                    c.set_int(state, 0x26);
                }
            }
            38 => {
                call::<()>(c, F_TkMenuMainRemoveMenu, &[1i32.into()]);
            }
            _ => {}
        }
        break;
    }
}

pub fn tk_menu_draw_main(c: &mut Ctx) {
    // Stack: buf[16] at +0, x1 +16, y1 +20, x2 +24, y2 +28, x3 +32, y3 +36 (each a union of s16 and s32).
    with_stack(c, 40, |c, s| {
        let buf = s;
        let (x1, y1, x2, y2, x3, y3) = (s + 16, s + 20, s + 24, s + 28, s + 32, s + 36);
        let max_ply = call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]);
        call::<()>(c, F_TkVU1SyncPath, &[]);
        call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);
        let base_x = c.i16(g_TkMenuMainBaseX) as i32;
        let plate_w = c.i16(g_TOChrPlateWidth) as i32;
        c.set_u16(g_TkMenuMainRowStep, 0x2C);
        c.set_u16(g_MenuMainOptionRowStep, 0x20);
        let mut i = 0;
        while i < max_ply {
            if c.i16(row_slide(i)) != 0 {
                let slide = c.i16(row_slide(i)) as i32;
                let eased = call::<i32>(c, F_Math_ExpEaseLookupReverse, &[slide.into()]);
                let dx = 0i32.wrapping_sub(eased.wrapping_shl(10)) / 0x3000;
                let ply = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[i.into()]);
                let row_y = c.i16(g_TkMenuMainBaseY) as i32;
                let row_step = c.i16(g_TkMenuMainRowStep) as i32;
                let py = row_y.wrapping_add(i.wrapping_mul(row_step)) as i16 as i32;

                let in_party = call::<i32>(c, F_TkMenuGetInPartyCount, &[]);
                if i < in_party {
                    let px = c.i16(g_TkMn2MainPlatePos + pos::X) as i32;
                    let py_off = c.i16(g_TkMn2MainPlatePos + pos::Y) as i32;
                    let w = c.i16(g_TkMn2MainPlateRect + 4) as i32;
                    let h = c.i16(g_TkMn2MainPlateRect + 6) as i32;
                    let c0 = c.int(g_TkMn2MainPlateColor0);
                    let c1 = c.int(g_TkMn2MainPlateColor1);
                    call::<()>(c, F_TODrawBoxXYWHC2, &[
                        dx.wrapping_add(base_x).wrapping_add(px).into(),
                        py.wrapping_add(py_off).into(),
                        w.into(),
                        h.into(),
                        c0.into(),
                        c1.into(),
                    ]);
                }
                let cc0 = c.int(g_TOChrPlateColor0);
                let cc1 = c.int(g_TOChrPlateColor1);
                call::<i32>(c, F_TODrawMenuPlateXYWC2_Rfix, &[
                    4i32.into(),
                    5i32.into(),
                    dx.wrapping_add(base_x).into(),
                    py.into(),
                    plate_w.into(),
                    cc0.into(),
                    cc1.into(),
                ]);
                let mp0 = c.i16(g_TkMn2MainPos + pos::X) as i32;
                let mp1 = c.i16(g_TkMn2MainPos + pos::Y) as i32;
                let mr2 = c.i16(g_TkMn2MainRect + 4) as i32;
                call::<()>(c, F_TOMkpShapeXYWHC2, &[
                    0x16i32.into(),
                    dx.wrapping_add(base_x).wrapping_add(mp0).into(),
                    py.wrapping_add(mp1).into(),
                    mr2.into(),
                    0i32.into(),
                    0x8080_8080u32.into(),
                    0x8080_8080u32.into(),
                ]);
                let name = call::<u32>(c, F_TOGetSaveChrName, &[ply.into()]);
                let dmg = call::<i32>(c, F_MenuPlayer_DamageClass2, &[ply.into()]);
                let name_x = c.i16(g_TOChrPlateNameX) as i32;
                let name_y = c.i16(g_TOChrPlateNameY) as i32;
                call::<()>(c, F_TOMkpBaseMesFont, &[
                    name.into(),
                    dx.wrapping_add(base_x).wrapping_add(name_x).into(),
                    py.wrapping_add(name_y).into(),
                    dmg.into(),
                ]);
                let hp_x = c.i16(g_TOChrPlateHpIconX) as i32;
                let hp_y = c.i16(g_TOChrPlateHpIconY) as i32;
                call::<()>(c, F_TOMkpShapeXY, &[0x21i32.into(), dx.wrapping_add(base_x).wrapping_add(hp_x).into(), py.wrapping_add(hp_y).into()]);
                let hp = call::<i32>(c, F_TkMenuGetHP, &[ply.into()]);
                let max_hp = call::<i32>(c, F_TkMenuGetMaxHP, &[ply.into()]);
                call::<i32>(c, F_sprintf, &[buf.into(), g_TkMenuMainHpFmt.into(), hp.into(), max_hp.into()]);
                let hpt_x = c.i16(g_TOChrPlateHpX) as i32;
                let hpt_y = c.i16(g_TOChrPlateHpY) as i32;
                call::<()>(c, F_TOMkpFont3d80StringColour, &[
                    buf.into(),
                    dx.wrapping_add(base_x).wrapping_add(hpt_x).into(),
                    py.wrapping_add(hpt_y).into(),
                    0x25i32.into(),
                ]);
                let mp_icon_x = c.i16(g_TOChrPlateMpIconX) as i32;
                let mp_icon_y = c.i16(g_TOChrPlateMpIconY) as i32;
                call::<()>(c, F_TOMkpShapeXY, &[0x22i32.into(), dx.wrapping_add(base_x).wrapping_add(mp_icon_x).into(), py.wrapping_add(mp_icon_y).into()]);
                let mp = call::<i32>(c, F_TkMenuGetMP, &[ply.into()]);
                let max_mp = call::<i32>(c, F_TkMenuGetMaxMP, &[ply.into()]);
                call::<i32>(c, F_sprintf, &[buf.into(), g_TkMenuMainMpFmt.into(), mp.into(), max_mp.into()]);
                let mpt_x = c.i16(g_TOChrPlateMpX) as i32;
                let mpt_y = c.i16(g_TOChrPlateMpY) as i32;
                call::<()>(c, F_TOMkpFont3d80StringColour, &[
                    buf.into(),
                    dx.wrapping_add(base_x).wrapping_add(mpt_x).into(),
                    py.wrapping_add(mpt_y).into(),
                    0x25i32.into(),
                ]);
                let ap_x = c.i16(g_TOChrPlateApBaseX) as i32;
                let ap_y = c.i16(g_TOChrPlateApBaseY) as i32;
                call::<()>(c, F_TOMkpShapeXY, &[0x3Di32.into(), dx.wrapping_add(base_x).wrapping_add(ap_x).into(), py.wrapping_add(ap_y).into()]);
                let val = call::<i32>(c, F_TkMenuGetSP, &[ply.into()]);
                let sl_dx = c.i16(g_TOChrPlateSLvValueDX) as i32;
                let t1 = dx.wrapping_add(sl_dx);
                let sl_dy = c.i16(g_TOChrPlateSLvValueDY) as i32;
                call::<i32>(c, F_TOMkpValueFontMClutRight, &[
                    val.into(),
                    t1.wrapping_add(ap_x.wrapping_add(base_x)).into(),
                    py.wrapping_add(ap_y).wrapping_add(sl_dy).into(),
                    0i32.into(),
                ]);
                let name_px = dx.wrapping_add(base_x).wrapping_add(name_x);
                let name_py = py.wrapping_add(name_y);
                if c.int(g_TkMenuMainCursorPlayer) == ply {
                    call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), name_px.into(), name_py.into()]);
                }
                let row0 = c.int(swap_row(0));
                if row0 >= 0 {
                    let p0 = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[row0.into()]);
                    if p0 == ply {
                        let row1 = c.int(swap_row(1));
                        if row1 < 0 {
                            call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), name_px.into(), name_py.into()]);
                        } else {
                            let frame = call::<i32>(c, F_TkMenuGetFrameCount, &[]);
                            if ((frame / 2) & 1) != 0 {
                                call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), name_px.wrapping_sub(10).into(), name_py.wrapping_sub(2).into()]);
                            }
                            let by = c.i16(g_TkMenuMainBaseY);
                            c.set_u16(g_TkMenuMainBaseY, by as u16);
                        }
                    }
                }
                let row1 = c.int(swap_row(1));
                if row1 >= 0 {
                    let p1 = call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[row1.into()]);
                    if p1 == ply {
                        call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), name_px.into(), name_py.into()]);
                    }
                }
            }
            i += 1;
        }

        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TkMenuMainSeqPosGilStr.into(), x1.into(), y1.into()]);
        let gx = c.int(x1);
        let gy = c.int(y1);
        let gil = call::<i32>(c, F_TkMenuGetGil, &[]);
        call::<()>(c, F_TOMkpValueFont3d80, &[gil.into(), gx.into(), gy.into(), 0x25i32.into()]);
        let t = call::<u32>(c, F_TkMenuGetTime, &[]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TkMenuMainSeqPosTimeStr.into(), x2.into(), y2.into()]);
        let tx = c.int(x2);
        let ty = c.int(y2);
        let shade = if (t & 1) != 0 { 0x25 } else { 1 };
        tom_menu_draw_timer(c, t, tx, ty, 0x25, shade);

        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TkMenuMainSeqPosGilShape.into(), x3.into(), y3.into()]);
        call::<()>(c, F_TOSeqGetPoint, &[1i32.into(), g_TkMenuMainSeqPosGilShape2.into(), x2.into(), y2.into()]);
        let (sx, sy) = (c.int(x3), c.int(y3));
        call::<()>(c, F_TOMkpShapeXY, &[0xD5i32.into(), sx.into(), sy.into()]);
        let (sx2, sy2) = (c.int(x3).wrapping_add(c.int(x2)), c.int(y3).wrapping_add(c.int(y2)));
        call::<()>(c, F_TOMkpShapeXY, &[0xD6i32.into(), sx2.into(), sy2.into()]);

        let a_x = c.i16(g_TkMenuMainPlateAX) as i32;
        let a_y = c.i16(g_TkMenuMainPlateAY) as i32;
        let a_w = c.i16(g_TkMenuMainPlateAW) as i32;
        let a_c0 = c.int(g_TkMenuMainPlateAColor0);
        let a_c1 = c.int(g_TkMenuMainPlateAColor1);
        call::<()>(c, F_TOMkpShapePair, &[0xD2i32.into(), 0xD3i32.into(), a_x.into(), a_y.into(), a_w.into(), a_c0.into(), a_c1.into()]);
        let b_x = c.i16(g_TkMenuMainPlateBX) as i32;
        let b_y = c.i16(g_TkMenuMainPlateBY) as i32;
        let b_w = c.i16(g_TkMenuMainPlateBW) as i32;
        let b_c0 = c.int(g_TkMenuMainPlateBColor0);
        let b_c1 = c.int(g_TkMenuMainPlateBColor1);
        call::<()>(c, F_TOMkpShapePair, &[0xD8i32.into(), 0xD9i32.into(), b_x.into(), b_y.into(), b_w.into(), b_c0.into(), b_c1.into()]);
        let icon_x = c.i16(g_TkMenuMainPlateBIconOfsX) as i32;
        let icon_y = c.i16(g_TkMenuMainPlateBIconOfsY) as i32;
        call::<()>(c, F_TOMkpShapeXY, &[0x27i32.into(), b_x.wrapping_add(icon_x).into(), b_y.wrapping_add(icon_y).into()]);
        let place = call::<u16>(c, F_AtelGetPlaceId, &[]);
        let english = call::<i32>(c, F_MsGetSaveConfigEnglish, &[]);
        let dic = call::<u32>(c, F_AtelGetSaveDicName, &[place.into(), english.into()]);
        call::<i32>(c, F_TkMenuDraw1612Width, &[dic.into()]);
        let text_x = c.i16(g_TkMenuMainPlateBTextOfsX) as i32;
        let text_y = c.i16(g_TkMenuMainPlateBTextOfsY) as i32;
        call::<()>(c, F_TODrawPlainTextDefault, &[dic.into(), b_x.wrapping_add(text_x).into(), b_y.wrapping_add(text_y).into()]);
        call::<()>(c, F_TOMenuDrawKickTmp, &[]);
        call::<()>(c, F_TkVU1SyncPath, &[]);
    });
}

pub fn tk_menu_option_enter(c: &mut Ctx) {
    call::<()>(c, F_TkMenuDrawShadeRatioDiff, &[0i32.into()]);
    call::<i32>(c, F_TkMenuSetDrawShadeRatioStep, &[0i32.into()]);
    set_help_of_option(c, 0);
    c.set_u16(g_TkMenuMainFade, 0);
    call::<()>(c, F_TkMenuSetScreenX2Flag, &[0i32.into()]);
}

pub fn tk_menu_option_open(c: &mut Ctx) {
    let cursor = c.int(g_TkMenuMainOptionCursor);
    set_help_of_option(c, cursor);
    c.set_int(swap_row(0), -1);
    c.set_int(swap_row(1), -1);
    c.set_int(g_TkMenuMainCmdDone, 1);
    call::<i32>(c, F_TkMenuMainSetIgnoreJoinFlag, &[0i32.into()]);
    c.set_int(g_TkMenuSkipUpperLayersFlag, 0);
    call::<()>(c, F_TOSeqInitScene, &[1i32.into()]);
    let max = c.int(g_TkMenuMainMaxOptions);
    let scene = match max {
        6 => g_TkMenuOptionSeqScene25,
        7 => g_TkMenuOptionSeqScene26,
        8 => g_TkMenuOptionSeqScene27,
        9 => g_TkMenuOptionSeqScene28,
        10 => g_TkMenuOptionSeqScene29,
        _ => g_TkMenuOptionSeqScene1,
    };
    call::<i32>(c, F_TOSeqStartScene, &[1i32.into(), scene.into()]);
}

pub fn tk_menu_option_close(c: &mut Ctx) {
    c.set_int(g_TkMenuMainCmdDone, 0);
    call::<()>(c, F_TOSeqStopExecScene, &[1i32.into()]);
}

pub fn tk_menu_option_leave(c: &mut Ctx) {
    let window = c.word(g_TkMenuMainCmdWindow);
    if window != 0 {
        c.set_u8(window + task::CLOSE_REQUESTED, 1);
        c.set_word(g_TkMenuMainCmdWindow, 0);
    }
    call::<()>(c, F_TkMenuSetScreenX2Flag, &[0i32.into()]);
}

pub fn tom_menu_main_get_select_chr_num(c: &mut Ctx) -> i32 {
    let pos = call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[]);
    call::<i32>(c, F_TkMenuGetPlayerFromIndex2, &[pos.into()])
}

pub fn tom_menu_draw_timer(c: &mut Ctx, val: u32, x: i32, y: i32, c1: i32, c2: i32) {
    with_stack(c, 16, |c, buf1| {
        with_stack(c, 2, |c, buf2| {
            // ColonStr buf2 = g_TOMenuTimerColonStr;
            let colon = g_TOMenuTimerColonStr;
            let first = c.u8(colon);
            let second = c.u8(colon + 1);
            c.set_u8(buf2, first);
            c.set_u8(buf2 + 1, second);

            let x = x.wrapping_sub(0x12);
            let mins = (val / 60) % 60;
            let hrs = val / 3600;
            let hrs = if hrs < 1000 { hrs } else { 999 };
            call::<i32>(c, F_sprintf, &[buf1.into(), g_TOMenuTimerMinutesFmt.into(), mins.into()]);
            call::<()>(c, F_TOMkpFont3d80StringColour, &[buf1.into(), x.into(), y.into(), c1.into()]);
            let x = x.wrapping_sub(0xA);
            call::<()>(c, F_TOMkpFont3d80StringColour, &[buf2.into(), x.into(), y.into(), c2.into()]);
            let x = x.wrapping_sub(0x1E);
            call::<i32>(c, F_sprintf, &[buf1.into(), g_TOMenuTimerHoursFmt.into(), hrs.into()]);
            call::<()>(c, F_TOMkpFont3d80StringColour, &[buf1.into(), x.into(), y.into(), c1.into()]);
        });
    });
}

pub fn menu_main_update_cmd_window(c: &mut Ctx, _window: u32) {
    if c.int(g_TkMenuMainCmdDone) != 0 {
        let slide = c.int(g_TkMenuMainCmdSlide).wrapping_add(0x155);
        c.set_int(g_TkMenuMainCmdSlide, slide);
        if c.int(g_TkMenuMainCmdSlide) > 0x1000 {
            c.set_int(g_TkMenuMainCmdSlide, 0x1000);
        }
        c.set_u16(g_TkMenuMainRowSlideDone, 0x1000);
        for i in 0..8 {
            let delay = c.i16(row_delay(i));
            if delay != 0 {
                c.set_u16(row_delay(i), (delay as i32).wrapping_sub(1) as u16);
            } else {
                let v = (c.i16(row_slide(i)) as i32).wrapping_add(0xE3);
                c.set_u16(row_slide(i), v as u16);
                if (c.i16(row_slide(i)) as i32) > 0x1000 {
                    c.set_u16(row_slide(i), 0x1000);
                }
            }
            let done = (c.i16(g_TkMenuMainRowSlideDone) as i32) & (c.i16(row_slide(i)) as i32);
            c.set_u16(g_TkMenuMainRowSlideDone, done as u16);
        }
    } else {
        let slide = c.int(g_TkMenuMainCmdSlide).wrapping_sub(0x155);
        c.set_int(g_TkMenuMainCmdSlide, slide);
        if c.int(g_TkMenuMainCmdSlide) < 0 {
            c.set_int(g_TkMenuMainCmdSlide, 0);
        }
    }
}

fn lerp_4096(a: i32, b: i32, t: i32) -> i32 {
    a.wrapping_mul(t).wrapping_add(b.wrapping_mul(0x1000i32.wrapping_sub(t))) / 0x1000
}

pub fn menu_main_draw_option_row(c: &mut Ctx, idx: i32, x: i32, _y_unused: i32, _dy_unused: i32, ratio: i32) {
    let alpha = ratio / 32;
    let window_y = c.i16(g_MenuMainCmdWindowY) as i32;
    let row_step = c.i16(g_MenuMainOptionRowStep) as i32;
    let py = lerp_4096(window_y.wrapping_add(idx.wrapping_mul(row_step)), 3, ratio);
    let window_x = c.i16(g_MenuMainCmdWindowX) as i32;
    let w = c.i16(g_TOMesBoxW) as i32;
    let h = c.i16(g_TOMesBoxH) as i32;
    let left = x.wrapping_add(window_x);
    call::<()>(c, F_TOMakePktBoxXYWHRGBA, &[
        left.wrapping_add(4).into(),
        py.wrapping_add(4).into(),
        w.into(),
        h.into(),
        0i32.into(),
        0i32.into(),
        0i32.into(),
        alpha.into(),
    ]);
    let color0 = c.int(g_TOMesBoxColor0);
    let color1 = c.int(g_TOMesBoxColor1);
    let alpha24 = alpha.wrapping_shl(24);
    call::<()>(c, F_TOMkpSheetABoxXYWHC2, &[
        left.into(),
        py.into(),
        w.into(),
        h.into(),
        ((color0 & 0xFF_FFFF) | alpha24).into(),
        ((color1 & 0xFF_FFFF) | alpha24).into(),
    ]);
    let id = tk_menu_main_get_option_menu(c, idx);
    let disabled = (tk_menu_main_get_option_enabled(c, idx) == 0) as i32;
    let mes = call::<u32>(c, F_TkMenuMainMes, &[id.into()]);
    call::<()>(c, F_TOMkpBaseMesFontAlpha, &[
        mes.into(),
        left.wrapping_add(0xF).into(),
        py.wrapping_add(2).into(),
        disabled.into(),
        alpha.into(),
    ]);
    let cursor = c.int(g_TkMenuMainOptionCursor);
    if idx == cursor && ratio == 0x1000 {
        call::<()>(c, F_TOMakePktShapeCursor, &[0i32.into(), left.wrapping_add(0xF).into(), py.wrapping_add(2).into()]);
    }
}

pub fn menu_main_draw_cmd_window(c: &mut Ctx, _window: u32) {
    let mask = call::<i32>(c, F_TkMenuMainGetMenuActiveMask, &[]);
    if (mask & 0x80800) == 0 {
        call::<()>(c, F_TkVU1SyncPath, &[]);
        call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);
        if c.int(g_TkMenuMainCmdSlide) != 0 {
            let mut i = 0;
            while i < tk_menu_main_get_max_options(c) {
                let cursor = c.int(g_TkMenuMainOptionCursor);
                if i != cursor {
                    let slide = c.int(g_TkMenuMainCmdSlide);
                    menu_main_draw_option_row(c, i, 0, 0, -0x14, slide);
                }
                i += 1;
            }
        }
        let cursor = c.int(g_TkMenuMainOptionCursor);
        let slide = c.int(g_TkMenuMainCmdSlide);
        menu_main_draw_option_row(c, cursor, 0, 0, -0x14, slide);
        call::<()>(c, F_TOMenuDrawKickTmp, &[]);
        call::<()>(c, F_TkVU1SyncPath, &[]);
    }
}

/// Sets the main menu table to one entry, as the single-option modes do.
fn set_single_option(c: &mut Ctx, menu: i32) {
    let e = option_at(0);
    c.set_int(e.wrapping_add(option::MENU), menu);
    c.set_u16(e.wrapping_add(option::ENABLED), 1);
    c.set_u16(e.wrapping_add(option::PLAYER_SELECT), 0);
    c.set_int(g_TkMenuMainMaxOptions, 1);
    c.set_int(g_TkMenuMainCmdDone, 0);
}

pub fn tk_menu_appear_main_cmd_window(c: &mut Ctx, flag: i32, mode: i32) {
    // TkMenuMainOption tmp[32]: 8 bytes each.
    with_stack(c, 32 * option::SIZE, |c, tmp| {
        c.set_int(g_TkMenuMainOptionCursor, 0);
        c.set_int(g_TkMenuMainCmdWidth, 0);
        c.set_int(g_TkMenuMainCursorPlayer, -1);
        match mode {
            14 => set_single_option(c, 0xE),
            24 => set_single_option(c, 0x37),
            12 => set_single_option(c, 0xD),
            13 => set_single_option(c, 0xC),
            15 => set_single_option(c, 0xA),
            16 => set_single_option(c, 0xB),
            _ => {
                let mut count: i32 = 0;
                let story = call::<u16>(c, F_AtelGetScenarioFlag, &[]) as i32;
                let mut mask: i32 = 0x11;
                if story == 0 || story >= 0xD2 {
                    mask |= 4;
                }
                mask |= 0x8000;
                if story == 0 || story >= 0x43 {
                    mask |= 8;
                }
                if story == 0 || story >= 0x448 {
                    mask |= 0x80;
                }
                mask |= 0x302;
                if story == 0 || story >= 0xD9 {
                    let effect = call::<i32>(c, F_AtelGetEffectFlags, &[]);
                    if (effect & 0x40) == 0 && call::<i32>(c, F_TkMenuGetPlayerListMax2, &[]) >= 2 {
                        mask |= 0x40;
                    }
                }
                let summon = call::<i32>(c, F_TkMenuSummonEnableMask, &[]);
                if summon != 0 && (story >= 0xD0 || story == 0) {
                    mask |= 0x20;
                }
                call::<u32>(c, F_memset, &[tmp.into(), 0i32.into(), (32 * option::SIZE as i32).into()]);
                for i in 0..32i32 {
                    if ((mask >> i) & 1) != 0 {
                        let order = c.u8(at(g_TkMenuMainCmdRowOrder, i, 1)) as i32;
                        let e = at(tmp, order, option::SIZE);
                        c.set_int(e.wrapping_add(option::MENU), i);
                        c.set_u16(e.wrapping_add(option::ENABLED), 1);
                        let select = match i {
                            2 | 3 | 4 | 15 => 2,
                            1 => 1,
                            _ => 0,
                        };
                        c.set_u16(e.wrapping_add(option::PLAYER_SELECT), select);
                    }
                }
                for i in 0..32i32 {
                    let e = at(tmp, i, option::SIZE);
                    if c.i16(e.wrapping_add(option::ENABLED)) as i32 == 1 {
                        let dst = option_at(count);
                        let w0 = c.word(e);
                        let w1 = c.word(e.wrapping_add(4));
                        c.set_word(dst, w0);
                        c.set_word(dst.wrapping_add(4), w1);
                        count += 1;
                    }
                }
                c.set_int(g_TkMenuMainMaxOptions, count);
            }
        }
        call::<()>(c, F_TkMenuSetHelpMessage, &[0u32.into()]);
        let cursor = c.int(g_TkMenuMainOptionCursor);
        set_help_of_option(c, cursor);
        if flag != 0 {
            c.set_int(g_TkMenuMainCmdSlide, 0x3000);
        } else {
            c.set_int(g_TkMenuMainCmdSlide, 0);
        }
        for i in 0..8i32 {
            c.set_u16(row_delay(i), (i * 4) as u16);
            c.set_u16(row_slide(i), 0);
        }
        let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
        c.set_word(g_TkMenuMainCmdWindow, t);
        c.set_word(t.wrapping_add(task::UPDATE), F_MenuMain_UpdateCmdWindow);
        c.set_word(t.wrapping_add(task::DRAW), F_MenuMain_DrawCmdWindow);
        c.set_u8(t.wrapping_add(task::GROUP), 2);
        c.set_u8(t.wrapping_add(task::LAYER), 7);
        c.set_word(t.wrapping_add(task::ON_REGISTER), 0);
        c.set_word(t.wrapping_add(task::CAN_CLOSE), 0);
        c.set_word(t.wrapping_add(task::CLOSE), 0);
        c.set_int(t.wrapping_add(task::STEP), 0);
        let mut i = 0;
        while i < tk_menu_main_get_max_options(c) {
            let menu = tk_menu_main_get_option_menu(c, i);
            let mes = call::<u32>(c, F_TkMenuMainMes, &[menu.into()]);
            let w = call::<i32>(c, F_TkMenuDraw1612Width, &[mes.into()]);
            if c.int(g_TkMenuMainCmdWidth) < w {
                c.set_int(g_TkMenuMainCmdWidth, w);
            }
            i += 1;
        }
        call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    });
}

pub fn tk_menu_face_slide_update_nop(_c: &mut Ctx, _a: i32, _b: u32, _c2: u32, _d: u32, _e: u32) {}

pub fn func_0024b628(_c: &mut Ctx) {}

pub fn func_0024b630(_c: &mut Ctx) {}

pub fn func_0024b638(_c: &mut Ctx) {}

pub fn func_0024b648(_c: &mut Ctx) {}

pub fn func_0024b650(_c: &mut Ctx) {}

pub fn tk_menu_ctrl_ability_map2(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let state = o.wrapping_add(task::STEP);
    let st = c.int(state);
    match st {
        0 => {
            if call::<i32>(c, F_TOMenuGetFirstReadEndFlag, &[]) != 0 {
                call::<()>(c, F_eiAbmStart, &[]);
                c.set_int(state, 1);
                call::<()>(c, F_eiAbmCalc, &[]);
            }
        }
        1 => call::<()>(c, F_eiAbmCalc, &[]),
        _ => {}
    }
}

pub fn tk_menu_draw_ability_map2(c: &mut Ctx, o: u32) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    call::<()>(c, F_TODrawBoxXYWHC2, &[
        0i32.into(),
        0i32.into(),
        0x1FFi32.into(),
        0x19Fi32.into(),
        0x8000_0000u32.into(),
        0x8000_0000u32.into(),
    ]);
    call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    call::<()>(c, F_TkVU1SyncPath, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    if c.int(o.wrapping_add(task::STEP)) != 0 {
        call::<()>(c, F_eiAbmDraw, &[]);
    }
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawEnv, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
}

pub fn tom_menu_end_screen_x2(c: &mut Ctx, t: u32) {
    c.set_int(t.wrapping_add(task::STEP), 0);
    call::<()>(c, F_TkMenuSetScreenX2Flag, &[0i32.into()]);
    c.set_u8(g_TkMenuAbmActive, 1);
}

pub fn tk_menu_abm_exit(c: &mut Ctx) {
    call::<()>(c, F_eiAbmExitNop, &[]);
    c.set_u8(g_TkMenuAbmActive, 0);
}

pub fn tk_menu_abm_term(c: &mut Ctx) {
    call::<()>(c, F_eiAbmTerm, &[]);
}

pub fn tk_menu_abm_init(c: &mut Ctx) {
    call::<()>(c, F_abmap_init_ppp, &[]);
}

pub fn tom_menu_term_ability_map2(c: &mut Ctx) {
    call::<()>(c, F_TkMenuSetScreenX2Flag, &[0i32.into()]);
    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
    call::<()>(c, F_TkMenuMainSleepMenu, &[0x13i32.into()]);
    call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
}

game! {
    F_TkMenuGetCommandHelp => tk_menu_get_command_help(i32) -> u32;
    F_TkMenuDrawShapeXY => tk_menu_draw_shape_xy(i32, i32, i32);
    F_TkMenuMainGetCmdSlide => tk_menu_main_get_cmd_slide() -> i32;
    F_TkMn2GetMainPos => tk_mn2_get_main_pos();
    F_TkMenuMainOpenOption => tk_menu_main_open_option(i32) -> i32;
    F_TkMenuCtrlMain => tk_menu_ctrl_main(u32);
    F_TkMenuDrawMain => tk_menu_draw_main();
    F_TkMenuOptionEnter => tk_menu_option_enter();
    F_TkMenuOptionOpen => tk_menu_option_open();
    F_TkMenuOptionClose => tk_menu_option_close();
    F_TkMenuOptionLeave => tk_menu_option_leave();
    F_TOMenuMainGetSelectChrNum => tom_menu_main_get_select_chr_num() -> i32;
    F_TOMenuDrawTimer => tom_menu_draw_timer(u32, i32, i32, i32, i32);
    F_TkMenuMainGetOptionMenu => tk_menu_main_get_option_menu(i32) -> i32;
    F_TkMenuMainGetOptionEnabled => tk_menu_main_get_option_enabled(i32) -> i32;
    F_TkMenuMainGetMaxOptions => tk_menu_main_get_max_options() -> i32;
    F_MenuMain_OptionY => menu_main_option_y(i32) -> i32;
    F_MenuMain_UpdateCmdWindow => menu_main_update_cmd_window(u32);
    F_MenuMain_DrawOptionRow => menu_main_draw_option_row(i32, i32, i32, i32, i32);
    F_MenuMain_DrawCmdWindow => menu_main_draw_cmd_window(u32);
    F_TkMenuAppearMainCmdWindow => tk_menu_appear_main_cmd_window(i32, i32);
    F_TkMenuFaceSlideUpdateNop => tk_menu_face_slide_update_nop(i32, u32, u32, u32, u32);
    F_func_0024B628 => func_0024b628();
    F_func_0024B630 => func_0024b630();
    F_func_0024B638 => func_0024b638();
    F_func_0024B648 => func_0024b648();
    F_func_0024B650 => func_0024b650();
    F_TkMenuCtrlAbilityMap2 => tk_menu_ctrl_ability_map2(u32);
    F_TkMenuDrawAbilityMap2 => tk_menu_draw_ability_map2(u32);
    F_TOMenuEndScreenX2 => tom_menu_end_screen_x2(u32);
    F_TkMenuAbmExit => tk_menu_abm_exit();
    F_TkMenuAbmTerm => tk_menu_abm_term();
    F_TkMenuAbmInit => tk_menu_abm_init();
    F_TOMenuTermAbilityMap2 => tom_menu_term_ability_map2();
}
