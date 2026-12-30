//! Battle command windows: callbacks, layout, drawing and pad input of the battle menu.
use crate::prelude::*;

mod win {
    pub const STATE: u32 = 0x1;
    pub const KIND: u32 = 0x6;
    pub const OWNER: u32 = 0x8;
    pub const SELECTION_COUNT: u32 = 0xa;
    pub const SELECTION_INDEX: u32 = 0xb;
    pub const COMMAND_ID: u32 = 0xc;
    pub const SELECTED_ROWS: u32 = 0xe;
    pub const SELECTED_ITEMS: u32 = 0x16;
    pub const H1E: u32 = 0x1e;
    pub const ITEMS: u32 = 0x20;
    pub const COUNT: u32 = 0x24;
    pub const NFIELDS: u32 = 0x28;
    pub const SHOW_ZERO: u32 = 0x2a;
    pub const FIELDS: u32 = 0x2c;
    pub const COLS: u32 = 0x38;
    pub const ROWS: u32 = 0x3a;
    pub const H3C: u32 = 0x3c;
    pub const TOP: u32 = 0x40;
    pub const CURSOR: u32 = 0x42;
    pub const H44: u32 = 0x44;
    pub const POS_X: u32 = 0x56;
    pub const POS_Y: u32 = 0x58;
    pub const COL_WIDTH: u32 = 0x62;
    pub const NAME_WIDTH: u32 = 0x66;
    pub const FRAME: u32 = 0x68;
    pub const AREA: u32 = 0x70;
    pub const DRAW: u32 = 0x78;
    pub const RENDER: u32 = 0x80;
    pub const INITIALIZE: u32 = 0x84;
    pub const OPEN: u32 = 0x88;
    pub const UPDATE: u32 = 0x8c;
    pub const CLOSE: u32 = 0x90;
    pub const NLABELS: u32 = 0xa0;
    pub const LABEL: u32 = 0xa4;
}

mod pad {
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
}

mod pending {
    pub const ID: u32 = 0x0;
    pub const ACTION_COUNT: u32 = 0x3;
    pub const ACTIONS: u32 = 0x8;
    pub const COMMAND_IDS: u32 = 0x0;
    pub const COMMAND_ID1: u32 = 0x2;
    pub const TARGETS: u32 = 0x8;
}

mod target {
    pub const SELECTED_MASK: u32 = 0xa8;
}

mod gil {
    pub const LAST_DIGIT: u32 = 0x2;
    pub const DIGIT: u32 = 0x4;
    pub const H6: u32 = 0x6;
    pub const OWNED: u32 = 0x8;
    pub const MAX: u32 = 0xc;
    pub const INPUT: u32 = 0x10;
    pub const REMAINING: u32 = 0x14;
}

mod save_equip {
    pub const OWNER: u32 = 0x4;
    pub const KIND: u32 = 0x5;
    pub const EQUIPPED_BY: u32 = 0x6;
}

mod action_data {
    pub const NAME_OFFSET: u32 = 0x0;
    pub const ICON: u32 = 0x14;
}

/// C `a / b` on the R5900: a division by zero gives 1 if a is negative, -1 otherwise.
fn div(a: i32, b: i32) -> i32 {
    if b == 0 {
        if a < 0 { 1 } else { -1 }
    } else {
        a.wrapping_div(b)
    }
}

/// C `a % b` on the R5900: a division by zero leaves the dividend as remainder.
fn rem(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { a.wrapping_rem(b) }
}

/// Address of element `i` of an array of 16-bit values.
fn at16(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(2))
}

fn get16(c: &Ctx, a: u32) -> i32 {
    c.i16(a) as i32
}

fn get8(c: &Ctx, a: u32) -> i32 {
    c.i8(a) as i32
}

fn put16(c: &mut Ctx, a: u32, v: i32) {
    c.set_u16(a, v as u16);
}

fn item_at(c: &Ctx, o: u32, i: i32) -> i16 {
    let items = c.word(o + win::ITEMS);
    c.i16(at16(items, i))
}

fn pow10_at(c: &Ctx, digit: i32) -> i32 {
    c.int(g_TOBtlGilInputPow10Tbl.wrapping_add((digit as u32).wrapping_mul(4)))
}

fn seq_start(c: &mut Ctx, name: u32) {
    call::<i32>(c, F_TOSeqStartScene, &[2i32.into(), name.into()]);
}

fn seq_stop(c: &mut Ctx) {
    call::<()>(c, F_TOSeqStopExecScene, &[2i32.into()]);
}

fn add_cursor(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TOBtlAddCursorQueue, &[0i32.into(), x.into(), y.into()]);
}

fn set_callbacks(c: &mut Ctx, o: u32, open: u32, update: u32, close: u32, render: u32) {
    c.set_word(o + win::OPEN, open);
    c.set_word(o + win::UPDATE, update);
    c.set_word(o + win::CLOSE, close);
    c.set_word(o + win::INITIALIZE, 0);
    c.set_word(o + win::RENDER, render);
}

/// `_TOGetMessageWH` with its two s16 outputs, returned as (w, h).
fn message_wh(c: &mut Ctx, font: i32, text: u32, style: i32, flags: i32) -> (i32, i32) {
    with_stack(c, 4, |c, wh| {
        call::<u32>(c, F__TOGetMessageWH, &[font.into(), text.into(), wh.into(), (wh + 2).into(), style.into(), flags.into()]);
        (c.i16(wh) as i32, c.i16(wh + 2) as i32)
    })
}

/// The condition `TOGetFFXLang() == 0 && MsGetSaveConfigEnglish() == 0` of the C.
fn lang_plain(c: &mut Ctx) -> bool {
    call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0
}

/// Places the window at the layout position, with its columns and rows.
fn place_window(c: &mut Ctx, o: u32, cols: i32, rows: i32) {
    let x = c.u16(g_TOBtlWindowLayoutPosX);
    c.set_u16(o + win::POS_X, x);
    let y = c.u16(g_TOBtlWindowLayoutPosY);
    c.set_u16(o + win::POS_Y, y);
    c.set_u16(o + win::COLS, cols as u16);
    c.set_u16(o + win::ROWS, rows as u16);
}

/// The frame box of a command window, with the two frame colors.
fn draw_frame_box(c: &mut Ctx, o: u32) {
    let f0 = get16(c, o + win::FRAME);
    let f1 = get16(c, o + win::FRAME + 2);
    let f2 = get16(c, o + win::FRAME + 4);
    let f3 = get16(c, o + win::FRAME + 6);
    let c0 = c.int(g_TOBtlWinFrameColor0);
    let c1 = c.int(g_TOBtlWinFrameColor1);
    call::<()>(c, F_TODrawBoxXYWHC2, &[f0.into(), f1.into(), (f2 - f0).into(), (f3 - f1).into(), c0.into(), c1.into()]);
}

/// The start of a list window: frame, scroll bar, scissor, then the window's own draw callback.
fn draw_list_frame(c: &mut Ctx, o: u32) {
    let n = c.int(o + win::COUNT).wrapping_sub(1);
    let cols = get16(c, o + win::COLS);
    let pages = div(n.wrapping_add(cols), cols) as i16 as i32;
    draw_frame_box(c, o);
    let f2 = get16(c, o + win::FRAME + 4);
    let a1 = get16(c, o + win::AREA + 2);
    let a3 = get16(c, o + win::AREA + 6);
    let rows = get16(c, o + win::ROWS);
    let top = get16(c, o + win::TOP);
    call::<()>(
        c,
        F_TOMkpScrollBar,
        &[(f2 - 10).into(), a1.into(), 4i32.into(), (a3 - a1).into(), pages.into(), rows.into(), div(top, cols).into()],
    );
    let a0 = get16(c, o + win::AREA);
    let a2 = get16(c, o + win::AREA + 4);
    call::<()>(c, F_TOMakePktScissor, &[a0.into(), a1.into(), a2.into(), a3.into()]);
    let draw = c.word(o + win::DRAW);
    call::<()>(c, draw, &[o.into()]);
}

/// First and end index of the visible items of a list window.
fn list_range(c: &Ctx, o: u32) -> (i32, i32) {
    let top = get16(c, o + win::TOP);
    let count = c.int(o + win::COUNT);
    let start = if top > count {
        count
    } else if top < 0 {
        0
    } else {
        top
    };
    let tmp = get16(c, o + win::ROWS).wrapping_mul(get16(c, o + win::COLS)).wrapping_add(start);
    let end = if tmp > count {
        count
    } else if tmp < 0 {
        0
    } else {
        tmp
    };
    (start, end)
}

/// The selected marks and the cursor of the command windows (`sel_dx` moves the selected marks).
fn draw_marks(c: &mut Ctx, o: u32, sel_dx: i32) {
    to_btl_draw_command_window(c, o);
    let mut i: i32 = 0;
    while i < get8(c, o + win::SELECTION_INDEX) {
        let row = c.u16(at16(o + win::SELECTED_ROWS, i)) as i32;
        let top = get16(c, o + win::TOP);
        let rows = get16(c, o + win::ROWS);
        let cols = get16(c, o + win::COLS);
        if row >= top && row < top + rows * cols {
            if (c.int(g_SgFrameCount) & 1) != 0 && row >= top && row <= top + rows * cols {
                let area0 = get16(c, o + win::AREA);
                let col_w = get16(c, o + win::COL_WIDTH);
                let x = area0 + sel_dx + rem(row, cols) * (col_w + 0x10);
                let area1 = get16(c, o + win::AREA + 2);
                let y = area1 + div(row - top, cols) * 0x14;
                add_cursor(c, x, y);
            }
        }
        i += 1;
    }
    let top = get16(c, o + win::TOP);
    let rows = get16(c, o + win::ROWS);
    let cols = get16(c, o + win::COLS);
    let cursor = get16(c, o + win::CURSOR);
    if cursor >= top && cursor < top + rows * cols {
        let area0 = get16(c, o + win::AREA);
        let col_w = get16(c, o + win::COL_WIDTH);
        let x = area0 + rem(cursor, cols) * (col_w + 0x10);
        let area1 = get16(c, o + win::AREA + 2);
        let y = area1 + div(cursor - top, cols) * 0x14;
        add_cursor(c, x, y);
    }
}

/// `_TOBtlGetLeftPad` and `_TOBtlGetRightPad`: pad input of a side window; `cancel` is the button that goes back.
fn btl_pad(c: &mut Ctx, o: u32, cancel: u16) {
    if (c.u16(toPad + pad::TRIGGER) & 0x20) != 0 {
        let sel = get8(c, o + win::SELECTION_INDEX);
        let item = c.u16(at16(o + win::SELECTED_ITEMS, sel));
        let owner = get16(c, o + win::OWNER);
        let usable = call::<i32>(c, F_TOCheckBtlCommandUse, &[owner.into(), item.into()]);
        if usable < 0 {
            call::<()>(c, F_SndPlayClick, &[3u32.into()]);
            return;
        }
        let cursor = get16(c, o + win::CURSOR);
        let it = item_at(c, o, cursor);
        c.set_u16(at16(o + win::SELECTED_ITEMS, sel), it as u16);
        c.set_u16(at16(o + win::SELECTED_ROWS, sel), cursor as u16);
        c.set_u8(o + win::SELECTION_INDEX, (sel + 1) as u8);
        let sel_now = get8(c, o + win::SELECTION_INDEX);
        let sel_count = get8(c, o + win::SELECTION_COUNT);
        if sel_now < sel_count {
            let first = c.u16(o + win::SELECTED_ITEMS);
            call::<()>(c, F_MsSetUseItem, &[first.into()]);
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
            return;
        }
        let owner = get16(c, o + win::OWNER);
        let cur = get16(c, o + win::CURSOR);
        let next = item_at(c, o, cur);
        let ok = call::<i32>(c, F_TOBtlSetNextAction, &[owner.into(), next.into()]);
        if ok == 1 {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
            return;
        }
        call::<()>(c, F_SndPlayClick, &[3u32.into()]);
        return;
    }
    if (c.u16(toPad + pad::TRIGGER) & 0x10) != 0 {
        let owner = get16(c, o + win::OWNER);
        let cmd = call::<i32>(c, F_MsMenuGetChrSkipCommand, &[owner.into()]);
        if cmd != 0 {
            c.set_u8(g_TOBtlPendingCommand + pending::ID, owner as u8);
            c.set_u8(g_TOBtlPendingCommand + pending::ACTION_COUNT, 1);
            c.set_u16(g_TOBtlPendingCommand + pending::ACTIONS + pending::COMMAND_IDS, cmd as u16);
            c.set_u16(g_TOBtlPendingCommand + pending::ACTIONS + pending::COMMAND_ID1, 0xFF);
            let bit: i32 = 1i32.wrapping_shl(owner as u32);
            c.set_int(toTarget + target::SELECTED_MASK, bit);
            c.set_int(g_TOBtlPendingCommand + pending::ACTIONS + pending::TARGETS, bit);
            call::<i32>(c, F_MsSetBtlCommand, &[g_TOBtlPendingCommand.into(), 0i32.into(), 0i32.into()]);
            let active = get16(c, g_TOBtlActiveChrIdx);
            call::<()>(c, F_TOClearBtlActiveChr, &[active.into()]);
            call::<()>(c, F_TOBtlCloseHelpWin, &[]);
            call::<()>(c, F_TOSeqInitAllScene, &[2i32.into()]);
            c.set_u16(g_TOBtlActiveChrIdx, 0xFF);
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
            return;
        }
        call::<()>(c, F_SndPlayClick, &[3u32.into()]);
    }
    if (c.u16(toPad + pad::TRIGGER) & 4) != 0 {
        let owner = get16(c, o + win::OWNER);
        let summon = call::<i32>(c, F_MsGetSaveChrSummon, &[owner.into()]);
        if summon == 0 {
            let ok = call::<i32>(c, F_TOBtlSetNextAction, &[owner.into(), 0x3002i32.into()]);
            if ok == 1 {
                call::<()>(c, F_SndPlayClick, &[1u32.into()]);
                return;
            }
            call::<()>(c, F_SndPlayClick, &[3u32.into()]);
            return;
        }
        call::<()>(c, F_SndPlayClick, &[3u32.into()]);
        return;
    }
    if (c.u16(toPad + pad::TRIGGER) & cancel) != 0 {
        let sel = get8(c, o + win::SELECTION_INDEX);
        if sel > 0 {
            c.set_u16(at16(o + win::SELECTED_ITEMS, sel), 0xFF);
            c.set_u16(at16(o + win::SELECTED_ROWS, sel), 0xFF);
            c.set_u8(o + win::SELECTION_INDEX, (sel - 1) as u8);
            let idx = get8(c, o + win::SELECTION_INDEX);
            let row = c.u16(at16(o + win::SELECTED_ROWS, idx));
            c.set_u16(o + win::CURSOR, row);
            let it = c.u16(at16(o + win::SELECTED_ITEMS, idx));
            c.set_u16(o + win::H1E, it);
            call::<()>(c, F_MsSetUseItem, &[0i32.into()]);
            call::<()>(c, F_SndPlayClick, &[4u32.into()]);
            return;
        }
        if c.i8(g_BtlActionDepth) > 0 {
            call::<i32>(c, F_TOBtlSetPrevAction, &[]);
            let st = c.u8(o + win::STATE);
            c.set_u8(o + win::STATE, st.wrapping_add(1));
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        }
        return;
    }

    let prev = get16(c, o + win::CURSOR);
    if (c.u16(toPad + pad::REPEAT) & 0x1000) != 0 {
        let v = get16(c, o + win::CURSOR) - get16(c, o + win::COLS);
        put16(c, o + win::CURSOR, v);
    }
    if (c.u16(toPad + pad::REPEAT) & 0x4000) != 0 {
        let v = get16(c, o + win::CURSOR) + get16(c, o + win::COLS);
        put16(c, o + win::CURSOR, v);
    }
    if get16(c, o + win::CURSOR) < 0 {
        let v = get16(c, o + win::CURSOR) + get16(c, o + win::COLS);
        put16(c, o + win::CURSOR, v);
    }
    if get16(c, o + win::CURSOR) >= get16(c, o + win::H44) {
        let cols = get16(c, o + win::COLS);
        let h44 = get16(c, o + win::H44);
        let cursor = get16(c, o + win::CURSOR);
        if div(cursor, cols) > div(h44 - 1, cols) {
            let v = cursor - cols;
            put16(c, o + win::CURSOR, v);
        } else {
            put16(c, o + win::CURSOR, h44 - 1);
        }
    }
    let sel = get8(c, o + win::SELECTION_INDEX);
    let cur = get16(c, o + win::CURSOR);
    let it = item_at(c, o, cur);
    c.set_u16(at16(o + win::SELECTED_ITEMS, sel), it as u16);
    c.set_u16(at16(o + win::SELECTED_ROWS, sel), cur as u16);
    if get16(c, o + win::CURSOR) < get16(c, o + win::TOP) {
        let v = get16(c, o + win::TOP) - get16(c, o + win::COLS);
        put16(c, o + win::TOP, v);
    }
    if get16(c, o + win::CURSOR) >= get16(c, o + win::TOP) + get16(c, o + win::ROWS) * get16(c, o + win::COLS) {
        let v = get16(c, o + win::TOP) + get16(c, o + win::COLS);
        put16(c, o + win::TOP, v);
    }
    if get16(c, o + win::H44) > get16(c, o + win::ROWS) * get16(c, o + win::COLS) {
        let cols = get16(c, o + win::COLS);
        let rows = get16(c, o + win::ROWS);
        let h44 = get16(c, o + win::H44);
        let max_top = (div(h44 + cols - 1, cols) - rows) * cols;
        let top = get16(c, o + win::TOP);
        let v = if top > max_top {
            max_top
        } else if top < 0 {
            0
        } else {
            top
        };
        put16(c, o + win::TOP, v);
    } else {
        put16(c, o + win::TOP, 0);
    }
    if get16(c, o + win::CURSOR) != prev {
        let cur = get16(c, o + win::CURSOR);
        let it = item_at(c, o, cur);
        c.set_u16(o + win::H1E, it as u16);
        let sel = get8(c, o + win::SELECTION_INDEX);
        c.set_u16(at16(o + win::SELECTED_ROWS, sel), cur as u16);
        c.set_u16(at16(o + win::SELECTED_ITEMS, sel), it as u16);
        call::<()>(c, F_SndPlayClick, &[1u32.into()]);
    }
}

pub fn to_btl_init_anm(c: &mut Ctx) {
    c.set_u8(g_TOBtlMainWinFirstOpen, 1);
}

pub fn func_00210350(_c: &mut Ctx) -> i32 {
    -1
}

pub fn to_btl_set_target_callback(c: &mut Ctx, o: u32) {
    set_callbacks(c, o, F_TOOpenBtlWinTarget, F_TOWaitBtlWinTarget, F_TOCloseBtlWinTarget, F_TODrawWaitBtlWinTarget);
}

pub fn to_btl_set_callback(c: &mut Ctx, o: u32) {
    match c.i16(o + win::KIND) {
        0 => {
            let owner = get16(c, o + win::OWNER);
            let left = call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]);
            let open = if left > 0 && c.i8(g_TOBtlMainWinFirstOpen) == 1 {
                F_TOOpenBtlLimitBreak
            } else {
                F_TOOpenBtlWinMain
            };
            set_callbacks(c, o, open, F_TOWaitBtlWinMain, F_TOCloseBtlWinMain, F_TODrawWaitBtlWinMain);
        }
        13 => set_callbacks(c, o, F_TOOpenBtlWinRight, F_TOWaitBtlWinRight, F_TOCloseBtlWinRight, F_TODrawWaitBtlWinRight),
        12 => set_callbacks(c, o, F_TOOpenBtlWinLeft, F_TOWaitBtlWinLeft, F_TOCloseBtlWinLeft, F_TODrawWaitBtlWinLeft),
        1 | 2 | 3 | 4 | 14 | 6 | 17 => {
            set_callbacks(c, o, F_TOOpenBtlWinSub, F_TOWaitBtlWinStd, F_TOCloseBtlWinSub, F_TODrawWaitBtlWinSub)
        }
        7 | 15 => set_callbacks(c, o, F_TOOpenBtlWinWeapon, F_TOWaitBtlWinWeapon, F_TOCloseBtlWinWeapon, F_TODrawWaitBtlWinWeapon),
        5 => set_callbacks(c, o, F_TOOpenBtlWinSummon, F_TOWaitBtlWinSummon, F_TOCloseBtlWinSummon, F_TODrawWaitBtlWinSummon),
        10 => {
            c.set_word(o + win::INITIALIZE, F_TOInitBtlWinChange);
            c.set_word(o + win::OPEN, F_TOOpenBtlWinChange);
            c.set_word(o + win::UPDATE, F_TOWaitBtlWinChange);
            c.set_word(o + win::CLOSE, F_TOCloseBtlWinChange);
            c.set_word(o + win::RENDER, F_TODrawWaitBtlWinChange);
        }
        20 => set_callbacks(c, o, F_TOOpenBtlWinPrepare, F_TOWaitBtlWinPrepare, F_TOCloseBtlWinPrepare, F_TODrawWaitBtlWinPrepare),
        21 | 22 => {
            if c.u16(o + win::COMMAND_ID) == 0x3024 {
                to_init_gil_input(c, 100000);
            } else {
                to_init_gil_input(c, -1);
            }
            set_callbacks(c, o, F_TOOpenBtlWinInputGil, F_TOWaitBtlWinInputGil, F_TOCloseBtlWinInputGil, F_TODrawWaitBtlWinInputGil);
        }
        _ => {}
    }
}

pub fn to_btl_set_window_layout(c: &mut Ctx, o: u32) {
    match c.i16(o + win::KIND) {
        0 | 12 | 13 => {
            c.set_u16(o + win::SHOW_ZERO, 0);
            c.set_u16(o + win::NFIELDS, 1);
            c.set_u16(o + win::FIELDS, 0x1000);
            place_window(c, o, 1, 3);
        }
        1 | 2 => {
            c.set_u16(o + win::SHOW_ZERO, 0);
            c.set_u16(o + win::NFIELDS, 2);
            c.set_u16(o + win::FIELDS, 0x1000);
            c.set_u16(o + win::FIELDS + 2, 0x403);
            place_window(c, o, 2, 3);
        }
        3 | 4 | 14 => {
            c.set_u16(o + win::SHOW_ZERO, 0);
            c.set_u16(o + win::NFIELDS, 2);
            c.set_u16(o + win::FIELDS, 0x1000);
            c.set_u16(o + win::FIELDS + 2, 0x402);
            place_window(c, o, 2, 3);
        }
        6 | 17 | 20 => {
            c.set_u16(o + win::NFIELDS, 3);
            c.set_u16(o + win::SHOW_ZERO, 1);
            c.set_u16(o + win::FIELDS, 0x100);
            c.set_u16(o + win::FIELDS + 2, 0x1000);
            c.set_u16(o + win::FIELDS + 4, 0x202);
            place_window(c, o, 2, 3);
        }
        7 | 15 => {
            c.set_u16(o + win::NFIELDS, 2);
            c.set_u16(o + win::SHOW_ZERO, 0);
            c.set_u16(o + win::FIELDS, 0x700);
            c.set_u16(o + win::FIELDS + 2, 0x1000);
            place_window(c, o, 1, 3);
        }
        5 | 10 => {
            c.set_u16(o + win::SHOW_ZERO, 1);
            c.set_u16(o + win::NFIELDS, 1);
            c.set_u16(o + win::FIELDS, 0x1000);
            place_window(c, o, 1, 3);
        }
        21 | 22 => {
            let l0 = call::<u32>(c, F_MsGetRomBtlText, &[0x3014i32.into(), 0i32.into()]);
            c.set_word(o + win::LABEL, l0);
            let l1 = call::<u32>(c, F_MsGetRomBtlText, &[0x3015i32.into(), 0i32.into()]);
            c.set_word(o + win::LABEL + 4, l1);
            c.set_int(o + win::NLABELS, 2);
            c.set_u16(o + win::NFIELDS, 2);
            c.set_u16(o + win::SHOW_ZERO, 1);
            c.set_u16(o + win::FIELDS, 0x1100);
            c.set_u16(o + win::FIELDS + 2, 0x1200);
            place_window(c, o, 1, 3);
        }
        _ => {}
    }
    c.set_u16(o + win::TOP, 0);
    c.set_u16(o + win::H3C, 0);
    let count = c.int(o + win::COUNT);
    c.set_u16(o + win::H44, count as u16);
    call::<()>(c, F_TOBtlScanCommandWH, &[o.into()]);
    let col_w = get16(c, o + win::COL_WIDTH);
    let cols = get16(c, o + win::COLS);
    let w = col_w * cols + (cols - 1) * 16;
    let h = get16(c, o + win::ROWS) * 20;
    put16(c, o + win::FRAME, 0);
    let pos_y = get16(c, o + win::POS_Y);
    put16(c, o + win::FRAME + 2, pos_y);
    let pos_x = get16(c, o + win::POS_X);
    put16(c, o + win::FRAME + 4, pos_x + w + 32);
    let pos_y2 = get16(c, o + win::POS_Y);
    put16(c, o + win::FRAME + 6, pos_y2 + h + 2);
    if get16(c, o + win::FRAME + 4) < get16(c, g_TOBtlWindowMinWidth) {
        let mw = get16(c, g_TOBtlWindowMinWidth);
        put16(c, o + win::FRAME + 4, mw);
    }
    let v0 = get16(c, o + win::POS_X) + 16;
    put16(c, o + win::AREA, v0);
    let v1 = get16(c, o + win::POS_Y) + 1;
    put16(c, o + win::AREA + 2, v1);
    let v2 = get16(c, o + win::AREA) + w;
    put16(c, o + win::AREA + 4, v2);
    let v3 = get16(c, o + win::AREA + 2) + h;
    put16(c, o + win::AREA + 6, v3);
}

pub fn to_open_btl_win_main(c: &mut Ctx, o: u32) -> i32 {
    call::<()>(c, F_TOSeqInitScene, &[2i32.into()]);
    let owner = get16(c, o + win::OWNER);
    let left = call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]);
    let (first, second) = match left {
        0 => (g_TOBtlWinSeqBnormal, g_TOBtlWinSeqBnormallay),
        1 => (g_TOBtlWinSeqBnormale, g_TOBtlWinSeqBnormalelay),
        2 => (g_TOBtlWinSeqBnormall, g_TOBtlWinSeqBnormalllay),
        3 => (g_TOBtlWinSeqBnormalt, g_TOBtlWinSeqBnormaltlay),
        _ => (g_TOBtlWinSeqBnormal, g_TOBtlWinSeqBnormallay),
    };
    seq_start(c, first);
    seq_start(c, second);
    1
}

pub fn to_wait_btl_win_main(c: &mut Ctx, o: u32) -> i32 {
    if c.i8(g_TOBtlMainWinFirstOpen) == 1 {
        call::<()>(c, F_SndPlayClick, &[2u32.into()]);
        c.set_u8(g_TOBtlMainWinFirstOpen, 0);
    }
    call::<()>(c, F__TOBtlGetMainPad, &[o.into()]);
    1
}

pub fn to_close_btl_win_main(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00210a30(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_main(c: &mut Ctx, o: u32) -> i32 {
    draw_list_frame(c, o);
    let (start, end) = list_range(c, o);
    with_stack(c, 4, |c, text| {
        let mut cur_x: i32 = 0;
        for i in start..end {
            let item = item_at(c, o, i);
            if item == 0xFF {
                continue;
            }
            let owner = get16(c, o + win::OWNER);
            let res: i32 = call::<i32>(c, F_TOCheckBtlCommandUse, &[owner.into(), item.into()]);
            if res == -4 {
                continue;
            }
            let com = call::<u32>(c, F_MsGetComData, &[item.into(), text.into()]);
            let name_off = c.u16(com + action_data::NAME_OFFSET) as u32;
            let text2 = c.word(text).wrapping_add(name_off);
            let color: i32 = if res < 0 { 1 } else { 0 };
            let (w, _h) = message_wh(c, -1, text2, 0, 0);
            let col_w = get16(c, o + win::COL_WIDTH);
            let cols = get16(c, o + win::COLS);
            let area0 = get16(c, o + win::AREA);
            let x: i32 = area0 + (col_w - w) / 2 + rem(i, cols) * (col_w + 16);
            let top = get16(c, o + win::TOP);
            let area1 = get16(c, o + win::AREA + 2);
            let y: i32 = area1 + div(i - top, cols) * 20;
            call::<()>(c, F_TODrawPlainTextStyle, &[text2.into(), x.into(), y.into(), color.into()]);
            if i == get16(c, o + win::CURSOR) {
                cur_x = x;
            }
        }
        let top = get16(c, o + win::TOP);
        let cols = get16(c, o + win::COLS);
        let cursor = get16(c, o + win::CURSOR);
        let area1 = get16(c, o + win::AREA + 2);
        let cur_y: i32 = area1 + div(cursor - top, cols) * 20;
        add_cursor(c, cur_x, cur_y);
        0
    })
}

pub fn func_00210d10(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_win_left(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBleftw);
    seq_start(c, g_TOBtlWinSeqBleftwlay);
    1
}

pub fn to_wait_btl_win_left(c: &mut Ctx, work: u32) -> i32 {
    _to_btl_get_left_pad(c, work);
    0
}

pub fn to_close_btl_win_left(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00210d90(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_left(c: &mut Ctx, o: u32) -> i32 {
    draw_marks(c, o, 0);
    0
}

pub fn func_00210f58(_c: &mut Ctx) -> i32 {
    0
}

pub fn _to_btl_get_left_pad(c: &mut Ctx, o: u32) {
    btl_pad(c, o, 0x2000);
}

pub fn to_open_btl_win_right(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBrightw);
    seq_start(c, g_TOBtlWinSeqBrightwlay);
    1
}

pub fn to_wait_btl_win_right(c: &mut Ctx, work: u32) -> i32 {
    _to_btl_get_right_pad(c, work);
    0
}

pub fn to_close_btl_win_right(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00211518(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_right(c: &mut Ctx, o: u32) -> i32 {
    draw_marks(c, o, 0);
    0
}

pub fn func_002116e0(_c: &mut Ctx) -> i32 {
    0
}

pub fn _to_btl_get_right_pad(c: &mut Ctx, o: u32) {
    btl_pad(c, o, 0x8000);
}

pub fn func_00211c28(_c: &mut Ctx) -> i32 {
    0
}

pub fn func_00211c30(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_win_sub(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBsub);
    seq_start(c, g_TOBtlWinSeqBsublay);
    1
}

pub fn to_wait_btl_win_std(c: &mut Ctx, work: u32) -> i32 {
    call::<()>(c, F__TOBtlGetStdPad, &[work.into()]);
    0
}

pub fn to_close_btl_win_sub(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00211cb0(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_sub(c: &mut Ctx, o: u32) -> i32 {
    draw_marks(c, o, 0);
    0
}

pub fn func_00211e78(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_btl_draw_command_window(c: &mut Ctx, o: u32) -> i32 {
    draw_list_frame(c, o);
    let (start, end) = list_range(c, o);
    with_stack(c, 4, |c, text| {
        let mut color: i32 = 0;
        for i in start..end {
            let item = item_at(c, o, i);
            if item == 0xFF {
                continue;
            }
            let owner = get16(c, o + win::OWNER);
            let res: i32 = call::<i32>(c, F_TOCheckBtlCommandUse, &[owner.into(), item.into()]);
            if res == -4 {
                continue;
            }
            let com = call::<u32>(c, F_MsGetComData, &[item.into(), text.into()]);
            let name_off = c.u16(com + action_data::NAME_OFFSET) as u32;
            let text2 = c.word(text).wrapping_add(name_off);
            let cols = get16(c, o + win::COLS);
            let area0 = get16(c, o + win::AREA);
            let col_w = get16(c, o + win::COL_WIDTH);
            let mut x: i32 = area0 + rem(i, cols) * (col_w + 16);
            let top = get16(c, o + win::TOP);
            let area1 = get16(c, o + win::AREA + 2);
            let y: i32 = area1 + div(i - top, cols) * 20;
            let mut j: i32 = 0;
            while j < get16(c, o + win::NFIELDS) {
                let f = c.u16(at16(o + win::FIELDS, j));
                let digits: i32 = (f & 0xFF) as i32;
                match (f >> 8) as i32 {
                    1 => {
                        let icon = c.u8(com + action_data::ICON) as i32;
                        call::<()>(c, F_TOMkpMenuIcon, &[x.into(), y.into(), icon.into()]);
                        x += 20;
                    }
                    2 => {
                        x += 5;
                        let val = call::<i32>(c, F_MsGetSaveItemNum, &[item.into()]);
                        let show = get16(c, o + win::SHOW_ZERO);
                        if val > 0 || show == 1 {
                            call::<()>(c, F_TOMkpMesValueType, &[digits.into(), val.into(), x.into(), y.into(), color.into()]);
                        }
                        x += digits * 12;
                    }
                    4 => {
                        x += 5;
                        let owner2 = get16(c, o + win::OWNER);
                        let val = call::<i32>(c, F_MsGetCommandMP, &[owner2.into(), com.into()]);
                        let show = get16(c, o + win::SHOW_ZERO);
                        if val > 0 || show == 1 {
                            call::<()>(c, F_TOMkpMesValueType, &[digits.into(), val.into(), x.into(), y.into(), color.into()]);
                        }
                        x += digits * 12;
                    }
                    5 => {
                        let val = call::<i32>(c, F_MsGetRamChrHP, &[item.into()]);
                        let show = get16(c, o + win::SHOW_ZERO);
                        if val > 0 || show == 1 {
                            call::<()>(c, F_TOMkpMesValueType, &[digits.into(), val.into(), x.into(), y.into(), color.into()]);
                        }
                        x += digits * 12;
                    }
                    6 => {
                        let val = call::<i32>(c, F_MsGetRamChrMP, &[item.into()]);
                        let show = get16(c, o + win::SHOW_ZERO);
                        if val > 0 || show == 1 {
                            call::<()>(c, F_TOMkpMesValueType, &[digits.into(), val.into(), x.into(), y.into(), color.into()]);
                        }
                        x += digits * 12;
                    }
                    7 => {
                        let w = call::<u32>(c, F_MsGetSaveWeapon, &[item.into(), text.into()]);
                        let w_owner = c.u8(w + save_equip::OWNER) as i32;
                        let w_kind = c.u8(w + save_equip::KIND) as i32;
                        call::<()>(c, F_TOMkpMenuIcon, &[x.into(), y.into(), (w_owner * 2 + w_kind + 1).into()]);
                        if c.u8(w + save_equip::OWNER) == c.u8(w + save_equip::EQUIPPED_BY) {
                            call::<()>(c, F_TOMkpMenuIcon, &[x.into(), y.into(), 0x31i32.into()]);
                        }
                        x += 20;
                    }
                    16 => {
                        color = if res < 0 { 1 } else { 0 };
                        call::<()>(c, F_TOMkpBaseMesFont, &[text2.into(), x.into(), y.into(), color.into()]);
                        x += get16(c, o + win::NAME_WIDTH);
                    }
                    _ => {}
                }
                j += 1;
            }
        }
        0
    })
}

pub fn to_btl_draw_summon_prim(c: &mut Ctx, p: i32, x: i32, y: i32) {
    let w0 = get16(c, g_TOBtlSummonPrimW);
    let h = get16(c, g_TOBtlSummonPrimH);
    call::<()>(c, F_TOMkpBtlWindowFrame, &[x.into(), y.into(), w0.into(), h.into()]);
    let name = call::<u32>(c, F_TOBtlGetChrName, &[p.into()]);
    let w = get16(c, g_TOBtlSummonPrimW);
    let name_y = get16(c, g_TOBtlSummonPrimNameOfsY);
    call::<()>(c, F_TOMkpEasyMesFontLCenter, &[name.into(), (x + w / 2).into(), (y + name_y).into()]);
    let plate_x = get16(c, g_TOBtlSummonPrimPlateOfsX);
    let plate_y = get16(c, g_TOBtlSummonPrimPlateOfsY);
    call::<()>(c, F_TOBtlDrawParamPlate, &[p.into(), (x + plate_x).into(), (y + plate_y).into()]);
}

pub fn to_open_btl_win_summon(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBsub);
    seq_start(c, g_TOBtlWinSeqBsublay);
    1
}

pub fn to_wait_btl_win_summon(c: &mut Ctx, work: u32) -> i32 {
    call::<()>(c, F__TOBtlGetStdPad, &[work.into()]);
    1
}

pub fn to_close_btl_win_summon(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_002123b0(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_summon(c: &mut Ctx, o: u32) -> i32 {
    to_btl_draw_command_window(c, o);
    call::<()>(c, F_TODrawScissorXYWH, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    let cursor = get16(c, o + win::CURSOR);
    let id = item_at(c, o, cursor);
    let list_x = get16(c, g_TOBtlSummonListX);
    let pitch = get16(c, g_TOBtlSummonListRowPitch);
    if id == 0x30FF {
        to_btl_draw_summon_prim(c, 0xF, list_x, 0xB4);
        let list_x2 = get16(c, g_TOBtlSummonListX);
        let pitch2 = get16(c, g_TOBtlSummonListRowPitch);
        to_btl_draw_summon_prim(c, 0x10, list_x2, pitch2 + 0xB4);
        let list_x3 = get16(c, g_TOBtlSummonListX);
        let pitch3 = get16(c, g_TOBtlSummonListRowPitch);
        to_btl_draw_summon_prim(c, 0x11, list_x3, pitch3 * 2 + 0xB4);
    } else {
        to_btl_draw_summon_prim(c, id as i32, list_x, pitch * 2 + 0xB4);
    }
    let x: i32 = get16(c, o + win::AREA) + rem(cursor, get16(c, o + win::COLS)) * (get16(c, o + win::COL_WIDTH) + 0x10);
    let top = get16(c, o + win::TOP);
    let area1 = get16(c, o + win::AREA + 2);
    let y: i32 = area1 + div(cursor - top, get16(c, o + win::COLS)) * 0x14;
    add_cursor(c, x, y);
    0
}

pub fn func_002124f0(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_win_weapon(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBsub);
    seq_start(c, g_TOBtlWinSeqBsublay);
    1
}

pub fn to_wait_btl_win_weapon(c: &mut Ctx, work: u32) -> i32 {
    call::<()>(c, F__TOBtlGetStdPad, &[work.into()]);
    1
}

pub fn to_close_btl_win_weapon(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00212570(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_weapon(c: &mut Ctx, o: u32) -> i32 {
    to_btl_draw_command_window(c, o);
    let cursor = get16(c, o + win::CURSOR);
    let x: i32 = get16(c, o + win::AREA) + rem(cursor, get16(c, o + win::COLS)) * (get16(c, o + win::COL_WIDTH) + 0x10);
    let top = get16(c, o + win::TOP);
    let area1 = get16(c, o + win::AREA + 2);
    let y: i32 = area1 + div(cursor - top, get16(c, o + win::COLS)) * 0x14;
    add_cursor(c, x, y);
    let cursor2 = get16(c, o + win::CURSOR);
    let id = item_at(c, o, cursor2);
    if id != 0xFF {
        let x2 = get16(c, o + win::FRAME + 4) + 0x14;
        call::<()>(c, F_TOBtlDrawWeaponAbilityWindow, &[id.into(), x2.into(), 0x16Di32.into()]);
    }
    0
}

pub fn func_00212638(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_win_prepare(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBsub);
    seq_start(c, g_TOBtlWinSeqBsublay);
    1
}

pub fn to_wait_btl_win_prepare(c: &mut Ctx, work: u32) -> i32 {
    call::<()>(c, F__TOGetPadStatusPrepare, &[work.into()]);
    1
}

pub fn to_close_btl_win_prepare(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_002126b8(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_prepare(c: &mut Ctx, o: u32) -> i32 {
    draw_marks(c, o, -10);
    0
}

pub fn func_00212880(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_init_gil_input(c: &mut Ctx, n: i32) {
    with_stack(c, 0x10, |c, buf| {
        let g = g_TOBtlGilInputBox;
        call::<u32>(c, F_memset, &[g.into(), 0i32.into(), 0x1Ci32.into()]);
        let max = call::<i32>(c, F_MsGetGIL, &[]);
        c.set_int(g + gil::OWNED, max);
        let max_gil = if n < 0 || max < n { max } else { n };
        c.set_int(g + gil::MAX, max_gil);
        let owned = c.int(g + gil::OWNED);
        c.set_int(g + gil::REMAINING, owned);
        c.set_int(g + gil::INPUT, 0);
        c.set_u16(g + gil::H6, 0);
        c.set_u16(g + gil::DIGIT, 0);
        let shown = c.int(g + gil::MAX);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TOBtlGilInputFmt.into(), shown.into()]);
        let len = call::<i32>(c, F_strlen, &[buf.into()]);
        c.set_u16(g + gil::LAST_DIGIT, (len - 1) as u16);
        c.set_int(g_TOBtlGilInputAmount, 0);
    });
}

pub fn to_open_btl_win_input_gil(c: &mut Ctx, _window: u32) -> i32 {
    seq_start(c, g_TOBtlWinSeqBsub);
    seq_start(c, g_TOBtlWinSeqBsublay);
    1
}

pub fn to_wait_btl_win_input_gil(c: &mut Ctx, work: u32) -> i32 {
    let o = work;
    let pad_bits = c.u16(g_TOMenuPadRepeat);
    let g = g_TOBtlGilInputBox;
    if (pad_bits & 0x8000) != 0 {
        let d = get16(c, g + gil::DIGIT) + 1;
        put16(c, g + gil::DIGIT, d);
        call::<()>(c, F_SndPlayClick, &[1u32.into()]);
    }
    if (pad_bits & 0x2000) != 0 {
        let d = get16(c, g + gil::DIGIT) - 1;
        put16(c, g + gil::DIGIT, d);
        call::<()>(c, F_SndPlayClick, &[1u32.into()]);
    }
    if get16(c, g + gil::DIGIT) < 0 {
        let last = get16(c, g + gil::LAST_DIGIT);
        put16(c, g + gil::DIGIT, last);
    }
    if get16(c, g + gil::DIGIT) > get16(c, g + gil::LAST_DIGIT) {
        put16(c, g + gil::DIGIT, 0);
    }
    if (pad_bits & 0x1000) != 0 {
        if c.int(g + gil::INPUT) < c.int(g + gil::MAX) {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        }
        let digit = get16(c, g + gil::DIGIT);
        let step = pow10_at(c, digit);
        let v = c.int(g + gil::INPUT).wrapping_add(step);
        c.set_int(g + gil::INPUT, v);
    }
    if (pad_bits & 0x4000) != 0 {
        if c.int(g + gil::INPUT) > 0 {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        }
        let digit = get16(c, g + gil::DIGIT);
        let step = pow10_at(c, digit);
        let v = c.int(g + gil::INPUT).wrapping_sub(step);
        c.set_int(g + gil::INPUT, v);
    }
    if c.int(g + gil::INPUT) > c.int(g + gil::MAX) {
        let mx = c.int(g + gil::MAX);
        c.set_int(g + gil::INPUT, mx);
    }
    if c.int(g + gil::INPUT) < 0 {
        c.set_int(g + gil::INPUT, 0);
    }
    let owned = c.int(g + gil::OWNED);
    let input = c.int(g + gil::INPUT);
    c.set_int(g + gil::REMAINING, owned.wrapping_sub(input));
    if (pad_bits & 0x20) != 0 {
        let owner = get16(c, o + win::OWNER);
        let first = item_at(c, o, 0);
        let ok = call::<i32>(c, F_TOBtlSetNextAction, &[owner.into(), first.into()]);
        if ok == 1 {
            let amount = c.int(g + gil::INPUT);
            c.set_int(g_TOBtlGilInputAmount, amount);
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        } else {
            call::<()>(c, F_SndPlayClick, &[3u32.into()]);
        }
        return 0;
    }
    if (pad_bits & 0x40) != 0 {
        if c.i8(g_BtlActionDepth) > 0 {
            c.set_int(g_TOBtlGilInputAmount, 0);
            call::<i32>(c, F_TOBtlSetPrevAction, &[]);
            let st = c.u8(o + win::STATE);
            c.set_u8(o + win::STATE, st.wrapping_add(1));
            call::<()>(c, F_SndPlayClick, &[4u32.into()]);
        }
        return 0;
    }
    1
}

pub fn to_close_btl_win_input_gil(c: &mut Ctx, _window: u32) -> i32 {
    seq_stop(c);
    1
}

pub fn func_00212bf0(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_input_gil(c: &mut Ctx, o: u32) -> i32 {
    let mut max_w: i32 = 0;
    let l0 = call::<u32>(c, F_MsGetRomBtlText, &[0x3014i32.into(), 0i32.into()]);
    c.set_word(o + win::LABEL, l0);
    let (w0, _h0) = message_wh(c, 0, l0, 0, 0);
    if w0 > max_w {
        max_w = w0;
    }
    let l1 = call::<u32>(c, F_MsGetRomBtlText, &[0x3015i32.into(), 0i32.into()]);
    c.set_word(o + win::LABEL + 4, l1);
    let (w1, _h1) = message_wh(c, 0, l1, 0, 0);
    if w1 > max_w {
        max_w = w1;
    }
    let extra: i32 = if lang_plain(c) { 0x6C } else { 0x51 };
    let total_w: i32 = max_w + extra;
    let total_h: i32 = get16(c, o + win::ROWS) * 20;
    c.set_u16(o + win::TOP, 0);
    c.set_u16(o + win::H3C, 0);
    let count = c.int(o + win::COUNT);
    put16(c, o + win::H44, count);
    put16(c, o + win::FRAME, 0);
    let pos_y = get16(c, o + win::POS_Y);
    put16(c, o + win::FRAME + 2, pos_y);
    let pos_x = get16(c, o + win::POS_X);
    put16(c, o + win::FRAME + 4, pos_x + total_w + 32);
    let pos_y2 = get16(c, o + win::POS_Y);
    put16(c, o + win::FRAME + 6, pos_y2 + total_h + 2);
    if get16(c, o + win::FRAME + 4) < get16(c, g_TOBtlWindowMinWidth) {
        let mw = get16(c, g_TOBtlWindowMinWidth);
        put16(c, o + win::FRAME + 4, mw);
    }
    let v0 = get16(c, o + win::POS_X) + 16;
    put16(c, o + win::AREA, v0);
    let v1 = get16(c, o + win::POS_Y) + 1;
    put16(c, o + win::AREA + 2, v1);
    let v2 = get16(c, o + win::AREA) + total_w;
    put16(c, o + win::AREA + 4, v2);
    let v3 = get16(c, o + win::AREA + 2) + total_h;
    put16(c, o + win::AREA + 6, v3);
    draw_frame_box(c, o);
    let a0 = get16(c, o + win::AREA);
    let a1 = get16(c, o + win::AREA + 2);
    let a2 = get16(c, o + win::AREA + 4);
    let a3 = get16(c, o + win::AREA + 6);
    call::<()>(c, F_TOMakePktScissor, &[(a0 - 20).into(), a1.into(), a2.into(), a3.into()]);
    let x: i32 = a2;
    let y: i32 = a1;
    let label0 = c.word(o + win::LABEL);
    call::<i32>(c, F_TOMkpBaseMesFontPlain, &[label0.into(), (a0 - 20).into(), (y + 4).into()]);
    let digit = get16(c, g_TOBtlGilInputBox + gil::DIGIT);
    if lang_plain(c) {
        let off = digit * 12 + 12;
        call::<()>(c, F_TODrawBoxXYWHC2, &[(x - off).into(), (y + 4).into(), 12i32.into(), 20i32.into(), 0x8000_8080u32.into(), 0x8000_8080u32.into()]);
    } else {
        let off = digit * 9 + 9;
        call::<()>(c, F_TODrawBoxXYWHC2, &[(x - off).into(), (y + 4).into(), 9i32.into(), 20i32.into(), 0x8000_8080u32.into(), 0x8000_8080u32.into()]);
    }
    let input = c.int(g_TOBtlGilInputBox + gil::INPUT);
    call::<()>(c, F_TOMkpValueFontLClutRightType, &[9i32.into(), input.into(), x.into(), (y + 4).into(), 0i32.into()]);
    let label1 = c.word(o + win::LABEL + 4);
    call::<i32>(c, F_TOMkpBaseMesFontPlain, &[label1.into(), (a0 - 20).into(), (y + 0x22).into()]);
    let remaining = c.int(g_TOBtlGilInputBox + gil::REMAINING);
    call::<()>(c, F_TOMkpValueFontLClutRightType, &[9i32.into(), remaining.into(), x.into(), (y + 0x22).into(), 0i32.into()]);
    0
}

game! {
    F_TOBtlInitAnm => to_btl_init_anm();
    F_func_00210350 => func_00210350() -> i32;
    F_TOBtlSetTargetCallback => to_btl_set_target_callback(u32);
    F_TOBtlSetCallback => to_btl_set_callback(u32);
    F_TOBtlSetWindowLayout => to_btl_set_window_layout(u32);
    F_TOOpenBtlWinMain => to_open_btl_win_main(u32) -> i32;
    F_TOWaitBtlWinMain => to_wait_btl_win_main(u32) -> i32;
    F_TOCloseBtlWinMain => to_close_btl_win_main(u32) -> i32;
    F_func_00210A30 => func_00210a30() -> i32;
    F_TODrawWaitBtlWinMain => to_draw_wait_btl_win_main(u32) -> i32;
    F_func_00210D10 => func_00210d10() -> i32;
    F_TOOpenBtlWinLeft => to_open_btl_win_left(u32) -> i32;
    F_TOWaitBtlWinLeft => to_wait_btl_win_left(u32) -> i32;
    F_TOCloseBtlWinLeft => to_close_btl_win_left(u32) -> i32;
    F_func_00210D90 => func_00210d90() -> i32;
    F_TODrawWaitBtlWinLeft => to_draw_wait_btl_win_left(u32) -> i32;
    F_func_00210F58 => func_00210f58() -> i32;
    F__TOBtlGetLeftPad => _to_btl_get_left_pad(u32);
    F_TOOpenBtlWinRight => to_open_btl_win_right(u32) -> i32;
    F_TOWaitBtlWinRight => to_wait_btl_win_right(u32) -> i32;
    F_TOCloseBtlWinRight => to_close_btl_win_right(u32) -> i32;
    F_func_00211518 => func_00211518() -> i32;
    F_TODrawWaitBtlWinRight => to_draw_wait_btl_win_right(u32) -> i32;
    F_func_002116E0 => func_002116e0() -> i32;
    F__TOBtlGetRightPad => _to_btl_get_right_pad(u32);
    F_func_00211C28 => func_00211c28() -> i32;
    F_func_00211C30 => func_00211c30() -> i32;
    F_TOOpenBtlWinSub => to_open_btl_win_sub(u32) -> i32;
    F_TOWaitBtlWinStd => to_wait_btl_win_std(u32) -> i32;
    F_TOCloseBtlWinSub => to_close_btl_win_sub(u32) -> i32;
    F_func_00211CB0 => func_00211cb0() -> i32;
    F_TODrawWaitBtlWinSub => to_draw_wait_btl_win_sub(u32) -> i32;
    F_func_00211E78 => func_00211e78() -> i32;
    F_TOBtlDrawCommandWindow => to_btl_draw_command_window(u32) -> i32;
    F_TOBtlDrawSummonPrim => to_btl_draw_summon_prim(i32, i32, i32);
    F_TOOpenBtlWinSummon => to_open_btl_win_summon(u32) -> i32;
    F_TOWaitBtlWinSummon => to_wait_btl_win_summon(u32) -> i32;
    F_TOCloseBtlWinSummon => to_close_btl_win_summon(u32) -> i32;
    F_func_002123B0 => func_002123b0() -> i32;
    F_TODrawWaitBtlWinSummon => to_draw_wait_btl_win_summon(u32) -> i32;
    F_func_002124F0 => func_002124f0() -> i32;
    F_TOOpenBtlWinWeapon => to_open_btl_win_weapon(u32) -> i32;
    F_TOWaitBtlWinWeapon => to_wait_btl_win_weapon(u32) -> i32;
    F_TOCloseBtlWinWeapon => to_close_btl_win_weapon(u32) -> i32;
    F_func_00212570 => func_00212570() -> i32;
    F_TODrawWaitBtlWinWeapon => to_draw_wait_btl_win_weapon(u32) -> i32;
    F_func_00212638 => func_00212638() -> i32;
    F_TOOpenBtlWinPrepare => to_open_btl_win_prepare(u32) -> i32;
    F_TOWaitBtlWinPrepare => to_wait_btl_win_prepare(u32) -> i32;
    F_TOCloseBtlWinPrepare => to_close_btl_win_prepare(u32) -> i32;
    F_func_002126B8 => func_002126b8() -> i32;
    F_TODrawWaitBtlWinPrepare => to_draw_wait_btl_win_prepare(u32) -> i32;
    F_func_00212880 => func_00212880() -> i32;
    F_TOInitGilInput => to_init_gil_input(i32);
    F_TOOpenBtlWinInputGil => to_open_btl_win_input_gil(u32) -> i32;
    F_TOWaitBtlWinInputGil => to_wait_btl_win_input_gil(u32) -> i32;
    F_TOCloseBtlWinInputGil => to_close_btl_win_input_gil(u32) -> i32;
    F_func_00212BF0 => func_00212bf0() -> i32;
    F_TODrawWaitBtlWinInputGil => to_draw_wait_btl_win_input_gil(u32) -> i32;
}
