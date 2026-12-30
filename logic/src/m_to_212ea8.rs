//! Battle menu windows: target and limit-break windows, the CTB turn-order window and the change-character window.
use crate::prelude::*;

/// Offsets in `BattleMenuWindow`.
mod win {
    pub const STATE: u32 = 0x01;
    pub const IS_TARGET: u32 = 0x02;
    pub const OWNER: u32 = 0x08;
    pub const SELECTION_INDEX: u32 = 0x0b;
    pub const SELECTED_ROWS: u32 = 0x0e;
    pub const SELECTED_ITEMS: u32 = 0x16;
    pub const ITEMS: u32 = 0x20;
    pub const COUNT: u32 = 0x24;
    pub const COLS: u32 = 0x38;
    pub const ROWS: u32 = 0x3a;
    pub const TOP: u32 = 0x40;
    pub const CURSOR: u32 = 0x42;
    pub const F7C: u32 = 0x7c;
    pub const RENDER: u32 = 0x80;
    pub const OPEN: u32 = 0x88;
    pub const SIZE: u32 = 0xcc;
}

/// Offsets in `CtbWindowEntry`.
mod ctb {
    pub const ACTIVE: u32 = 0x0;
    pub const ID: u32 = 0x1;
    pub const DISPLAYED: u32 = 0x4;
    pub const TARGET: u32 = 0x8;
    pub const TARGET_ROW: u32 = 0xc;
    pub const PREVIOUS_ROW: u32 = 0xd;
    pub const FRAME: u32 = 0xf;
    pub const X: u32 = 0x10;
    pub const Y: u32 = 0x12;
    pub const STEP: u32 = 0x14;
    pub const SIZE: u32 = 0x18;
}

/// Offsets in `CtbListEntry`.
mod list {
    pub const ID: u32 = 0x0;
    pub const VALUE: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}

/// Offsets in `PadBlock`.
mod pad {
    pub const HOLD: u32 = 0x12;
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
}

/// Offsets in `BtlChangeWinSel`.
mod sel {
    pub const H0: u32 = 0x0;
    pub const OWNER: u32 = 0x2;
    pub const COUNT: u32 = 0xc;
}

const D_0032498C: u32 = 0x0032498C;
const D_00324988: u32 = 0x00324988;

pub fn func_00212ea8(c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_win_target(c: &mut Ctx, window: u32) -> i32 {
    call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlWinSeqBclose.into()]);
    1
}

pub fn to_wait_btl_win_target(c: &mut Ctx, work: u32) -> i32 {
    call::<()>(c, F__TOBtlGetTargetPad, &[work.into()]);
    0
}

pub fn to_close_btl_win_target(c: &mut Ctx, window: u32) -> i32 {
    1
}

pub fn func_00212f00(c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_target(c: &mut Ctx, window: u32) -> i32 {
    call::<()>(c, F__TOBtlDrawTargetCursor, &[]);
    0
}

pub fn func_00212f28(c: &mut Ctx) -> i32 {
    0
}

pub fn to_open_btl_limit_break(c: &mut Ctx, o: u32) -> i32 {
    call::<()>(c, F_TOSeqInitScene, &[2.into()]);
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 1 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBevent.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBeventlay.into()]);
    }
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 2 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBlimit.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBlimitlay.into()]);
    }
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 3 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBtwo.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBtwolay.into()]);
    }
    c.set_word(o + win::OPEN, F_TOOpenBtlWinMain);
    1
}

pub fn to_kick_open_limit_break_second(c: &mut Ctx, o: u32) -> i32 {
    call::<()>(c, F_TOSeqInitScene, &[2.into()]);
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 1 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBevent.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBeventlay.into()]);
    }
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 2 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBlimit.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBlimitlay.into()]);
    }
    let owner = c.i16(o + win::OWNER);
    if call::<i32>(c, F_MsCheckLeftWindow, &[owner.into()]) == 3 {
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBtwo.into()]);
        call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlLimitBreakSeqBtwolay.into()]);
    }
    1
}

pub fn to_wait_btl_win_start(c: &mut Ctx, o: u32) -> i32 {
    c.set_u8(o + win::STATE, 4);
    c.set_word(o + win::F7C, F_TOWaitBtlWinMain);
    let f = c.word(o + win::F7C);
    call::<i32>(c, f, &[o.into()]);
    0
}

pub fn to_btl_win_range_noop(c: &mut Ctx, o: u32) -> i32 {
    let count = c.int(o + win::COUNT);
    let top = c.i16(o + win::TOP) as i32;
    let cols = c.i16(o + win::COLS) as i32;
    let s = (top - cols) as i16 as i32;
    let s = if s > count { count } else if s >= 0 { s } else { 0 };
    let start = s as i16;
    let rows = c.i16(o + win::ROWS) as i32;
    let cols = c.i16(o + win::COLS) as i32;
    let e = (start as i32 + rows * cols) as i16 as i32;
    let e = if e > count { count } else if e >= 0 { e } else { 0 };
    let end = e as i16;
    let _ = end;
    0
}

pub fn to_btl_init_ctb_window(c: &mut Ctx) {
    c.set_u8(g_TOBtlCtbTopIndex, 0);
    c.set_u16(D_0032498C, 0);
    c.set_u16(g_TOBtlCtbScrollTarget, 0);
    c.set_u16(D_00324988, 0);
    c.set_u16(g_TOBtlCtbScrollPos, 0);
    c.set_int(g_TOBtlCtbWindowVisibleMask, 0);
    call::<u32>(c, F_memset, &[g_TOBtlCtbWindowEntries.into(), 0.into(), (32 * ctb::SIZE).into()]);
    call::<u32>(c, F_memset, &[g_TOBtlCtbWindowPtrs.into(), 0.into(), 0x80.into()]);
    let src = with_stack(c, 4, |c, p| call::<u32>(c, F_MsGetCTBlist, &[p.into()]));
    for i in 0..16u32 {
        let s = src + i * list::SIZE;
        let d = g_TOBtlCtbWindowEntries + i * ctb::SIZE;
        let id = c.i8(s + list::ID);
        let value = c.u16(s + list::VALUE) as i32;
        c.set_u8(d + ctb::ACTIVE, 1);
        c.set_u8(d + ctb::ID, id as u8);
        c.set_int(d + ctb::DISPLAYED, value);
        c.set_int(d + ctb::TARGET, value);
        c.set_u8(d + ctb::TARGET_ROW, i as u8);
        c.set_u8(d + ctb::PREVIOUS_ROW, i as u8);
        c.set_u8(d + 0xe, 0);
        c.set_u8(d + ctb::FRAME, 0);
        c.set_u16(d + ctb::X, 0);
        c.set_u16(d + ctb::Y, (i * 22) as u16);
        c.set_word(d + ctb::STEP, 0);
    }
    for i in (0..16u32).rev() {
        c.set_word(g_TOBtlCtbWindowPtrs + i * 4, g_TOBtlCtbWindowEntries + i * ctb::SIZE);
    }
}

pub fn to_btl_ctrl_ctb_window(c: &mut Ctx, a0: i32, mask: i32) {
    c.set_int(g_TOBtlCtbWindowVisibleMask, mask);
    let src = with_stack(c, 4, |c, p| call::<u32>(c, F_MsGetCTBlist, &[p.into()]));
    let mut changed = 0;
    for i in 0..16u32 {
        let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
        let a = c.i8(e + ctb::ID);
        let b = c.i8(src + i * list::SIZE + list::ID);
        if a != b {
            changed = 1;
            break;
        }
    }
    if changed == 1 {
        for i in 0..16u32 {
            let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
            c.set_u8(e + ctb::ACTIVE, 1);
            c.set_u16(e + ctb::Y, (i * 22) as u16);
            let t = c.int(e + ctb::TARGET);
            c.set_int(e + ctb::DISPLAYED, t);
            c.set_u16(e + ctb::X, 0);
            c.set_u8(e + ctb::FRAME, 0);
            c.set_word(e + ctb::STEP, 0);
        }
        for i in 16..32u32 {
            let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
            if e != 0 {
                c.set_u8(e + ctb::ACTIVE, 0);
                let t = c.int(e + ctb::TARGET);
                c.set_int(e + ctb::DISPLAYED, t);
                c.set_u16(e + ctb::X, 0);
                c.set_u16(e + ctb::Y, 0);
                c.set_u8(e + ctb::FRAME, 0);
                c.set_word(e + ctb::STEP, 0);
                c.set_word(g_TOBtlCtbWindowPtrs + i * 4, 0);
            }
        }
        let mut tmp = [0u32; 32];
        for i in 0..16u32 {
            for j in 0..16u32 {
                let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
                if tmp[j as usize] == 0 && c.i8(e + ctb::ID) == c.i8(src + j * list::SIZE + list::ID) {
                    tmp[j as usize] = e;
                    let tr = c.i8(e + ctb::TARGET_ROW);
                    c.set_u8(e + ctb::PREVIOUS_ROW, tr as u8);
                    c.set_u8(e + ctb::TARGET_ROW, j as u8);
                    c.set_word(g_TOBtlCtbWindowPtrs + i * 4, 0);
                    let v = c.u16(src + j * list::SIZE + list::VALUE) as i32;
                    c.set_int(e + ctb::TARGET, v);
                    if i == j {
                        c.set_word(e + ctb::STEP, 0);
                    } else {
                        let id = c.i8(e + ctb::ID) as i32;
                        if (mask.wrapping_shr(id as u32) & 1) != 0 {
                            c.set_word(e + ctb::STEP, F_TOBtlCtbAnimIn);
                        } else {
                            c.set_word(e + ctb::STEP, F_TOBtlCtbTick4);
                        }
                    }
                    break;
                }
            }
        }
        let mut k: u32 = 16;
        for i in 0..16u32 {
            let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
            if e != 0 {
                tmp[k as usize] = e;
                let tr = c.i8(e + ctb::TARGET_ROW);
                c.set_u8(e + ctb::PREVIOUS_ROW, tr as u8);
                c.set_u8(e + ctb::TARGET_ROW, k as u8);
                c.set_word(g_TOBtlCtbWindowPtrs + i * 4, 0);
                let v = c.u16(src + i * list::SIZE + list::VALUE) as i32;
                c.set_int(e + ctb::TARGET, v);
                let id = c.i8(e + ctb::ID) as i32;
                if (mask.wrapping_shr(id as u32) & 1) != 0 {
                    c.set_word(e + ctb::STEP, F_TOBtlCtbAnimIn);
                } else {
                    c.set_word(e + ctb::STEP, F_TOBtlCtbTick4);
                }
                k += 1;
            }
        }
        let mut k: u32 = 16;
        for i in 0..16u32 {
            if tmp[i as usize] == 0 {
                let mut j: u32 = 0;
                while j < 32 && c.i8(g_TOBtlCtbWindowEntries + j * ctb::SIZE + ctb::ACTIVE) != 0 {
                    j += 1;
                }
                let ent = g_TOBtlCtbWindowEntries + j * ctb::SIZE;
                c.set_u8(ent + ctb::TARGET_ROW, i as u8);
                c.set_u8(ent + ctb::ACTIVE, 1);
                c.set_u8(ent + ctb::PREVIOUS_ROW, k as u8);
                let id = c.i8(src + i * list::SIZE + list::ID);
                c.set_u8(ent + ctb::ID, id as u8);
                let v = c.u16(src + i * list::SIZE + list::VALUE) as i32;
                c.set_int(ent + ctb::DISPLAYED, v);
                c.set_int(ent + ctb::TARGET, v);
                c.set_u16(ent + ctb::Y, (k * 22) as u16);
                c.set_u16(ent + ctb::X, 0);
                let eid = c.i8(ent + ctb::ID) as i32;
                if (mask.wrapping_shr(eid as u32) & 1) != 0 {
                    c.set_word(ent + ctb::STEP, F_TOBtlCtbAnimIn);
                } else {
                    c.set_word(ent + ctb::STEP, F_TOBtlCtbTick4);
                }
                tmp[i as usize] = ent;
                k += 1;
            }
        }
        for i in 0..32u32 {
            c.set_word(g_TOBtlCtbWindowPtrs + i * 4, tmp[i as usize]);
        }
    }
    for i in 0..32u32 {
        let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
        if e != 0 && c.word(e + ctb::STEP) != 0 {
            let f = c.word(e + ctb::STEP);
            call::<i32>(c, f, &[e.into()]);
        }
    }
    for i in 0..32u32 {
        let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
        if e != 0 && c.int(e + ctb::TARGET) != c.int(e + ctb::DISPLAYED) {
            if c.int(e + ctb::TARGET) < c.int(e + ctb::DISPLAYED) {
                let d = c.int(e + ctb::DISPLAYED).wrapping_sub(3);
                c.set_int(e + ctb::DISPLAYED, d);
                if c.int(e + ctb::TARGET) >= c.int(e + ctb::DISPLAYED) {
                    let t = c.int(e + ctb::TARGET);
                    c.set_int(e + ctb::DISPLAYED, t);
                }
            }
            if c.int(e + ctb::TARGET) > c.int(e + ctb::DISPLAYED) {
                let d = c.int(e + ctb::DISPLAYED).wrapping_add(3);
                c.set_int(e + ctb::DISPLAYED, d);
                if c.int(e + ctb::TARGET) <= c.int(e + ctb::DISPLAYED) {
                    let t = c.int(e + ctb::TARGET);
                    c.set_int(e + ctb::DISPLAYED, t);
                }
            }
        }
    }
    if (c.u16(toPad + pad::HOLD) & 8) != 0 {
        if c.i16(g_TOBtlCtbScrollTarget) == c.i16(g_TOBtlCtbScrollPos) && c.i8(g_TOBtlCtbTopIndex) > 0 {
            let top = c.i8(g_TOBtlCtbTopIndex);
            c.set_u8(g_TOBtlCtbTopIndex, top.wrapping_sub(1) as u8);
            let t = c.i16(g_TOBtlCtbScrollTarget) as i32;
            c.set_u16(g_TOBtlCtbScrollTarget, t.wrapping_add(22) as u16);
        }
    } else if (c.u16(toPad + pad::HOLD) & 2) != 0 {
        if c.i16(g_TOBtlCtbScrollTarget) == c.i16(g_TOBtlCtbScrollPos) && c.i8(g_TOBtlCtbTopIndex) < 8 {
            let top = c.i8(g_TOBtlCtbTopIndex);
            c.set_u8(g_TOBtlCtbTopIndex, top.wrapping_add(1) as u8);
            let t = c.i16(g_TOBtlCtbScrollTarget) as i32;
            c.set_u16(g_TOBtlCtbScrollTarget, t.wrapping_sub(22) as u16);
        }
    }
    let target = c.i16(g_TOBtlCtbScrollTarget) as i32;
    let pos = c.i16(g_TOBtlCtbScrollPos) as i32;
    if target < pos {
        let np = pos.wrapping_sub(11);
        c.set_u16(g_TOBtlCtbScrollPos, np as u16);
        if target >= np {
            c.set_u16(g_TOBtlCtbScrollPos, target as u16);
        }
    }
    let target = c.i16(g_TOBtlCtbScrollTarget) as i32;
    let pos = c.i16(g_TOBtlCtbScrollPos) as i32;
    if target > pos {
        let np = pos.wrapping_add(11);
        c.set_u16(g_TOBtlCtbScrollPos, np as u16);
        if target <= np {
            c.set_u16(g_TOBtlCtbScrollPos, target as u16);
        }
    }
}

pub fn to_btl_draw_ctb_window(c: &mut Ctx, x: i32, y: i32) {
    call::<()>(c, F_TODrawScissorXYWH, &[0.into(), 0.into(), 0x1ff.into(), 0x19f.into()]);
    call::<()>(c, F_TOMkpBtlWindowFrame, &[x.into(), y.into(), 0x3a.into(), 0xae.into()]);
    if c.i8(g_TOBtlCtbTopIndex) > 0 {
        call::<()>(c, F_TOMkpShapeXY, &[0x1b6.into(), (x + 0x3a).into(), y.into()]);
    }
    if c.i8(g_TOBtlCtbTopIndex) < 8 {
        call::<()>(c, F_TOMkpShapeXY, &[0x1b7.into(), (x + 0x3a).into(), (y + 0xae).into()]);
    }
    let top = c.i8(g_TOBtlCtbTopIndex) as i32;
    call::<()>(c, F_TOMkpScrollBar, &[(x + 2).into(), y.into(), 4.into(), 0xae.into(), 0x10.into(), 8.into(), top.into()]);
    call::<()>(c, F_TOMakePktScissor, &[x.into(), y.into(), (x + 0x3a).into(), (y + 0xae).into()]);
    for i in 0..32u32 {
        let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
        if e != 0 {
            let px = (x + c.i16(e + ctb::X) as i32 + 8) as i16;
            let scroll = c.i16(g_TOBtlCtbScrollPos) as i32;
            let py = (y + c.i16(e + ctb::Y) as i32 + scroll) as i16;
            if c.word(e + ctb::STEP) != F_TOBtlCtbSlideIn {
                if i == 0 {
                    call::<()>(c, F_TOMkpShapeXY, &[0x1d8.into(), px.into(), py.into()]);
                }
                let id = c.i8(e + ctb::ID) as i32;
                let val = c.int(e + ctb::DISPLAYED);
                draw_btl_ctb_parts(c, id, val, px as i32, py as i32);
            }
        }
    }
    let depth = c.i8(g_BtlActionDepth) as i32 as u32;
    let wp = g_TOBtlMenuWindowStack + depth.wrapping_mul(win::SIZE);
    if c.i8(wp + win::IS_TARGET) == 1 {
        call::<()>(c, F_TODrawScissorXYWH, &[(x - 0x1e).into(), y.into(), 0x58.into(), 0xae.into()]);
        let px = x as i16;
        for i in 0..16u32 {
            let e = c.word(g_TOBtlCtbWindowPtrs + i * 4);
            let scroll = c.i16(g_TOBtlCtbScrollPos) as i32;
            let py = (y + c.i16(e + ctb::Y) as i32 + scroll) as i16;
            let id = c.i8(e + ctb::ID) as i32;
            let mask = c.int(g_TOBtlCtbWindowVisibleMask);
            if (mask.wrapping_shr(id as u32) & 1) != 0 {
                call::<()>(c, F_TOMkpShapeXY, &[0x1d6.into(), (x + px as i32 + 8).into(), y.into()]);
                let mode4 = c.int(g_TOCursorColorMode4);
                let mode5 = c.int(g_TOCursorColorMode5);
                if id >= 0x14 {
                    call::<()>(c, F_TOMkpShapeXYC2, &[0x1ad.into(), px.into(), py.into(), mode5.into(), mode5.into()]);
                } else {
                    call::<()>(c, F_TOMkpShapeXYC2, &[0x1ad.into(), px.into(), py.into(), mode4.into(), mode4.into()]);
                }
                call::<()>(c, F_TOMkpShapeXY, &[0x1ae.into(), px.into(), py.into()]);
            }
        }
    }
    call::<()>(c, F_TODrawScissorXYWH, &[0.into(), 0.into(), 0x1ff.into(), 0x19f.into()]);
}

pub fn draw_btl_ctb_parts(c: &mut Ctx, id: i32, val: i32, x: i32, y: i32) {
    let mut val = val;
    if val >= 0x3c {
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x.into(), y.into(), (x + 0x28).into(), (y + 0x14).into(), 0x59.into(), 0xf.into(), 0x7c.into(), 0x80.into()]);
    }
    if val >= 0x28 && val < 0x3c {
        let x0 = x - 0x28;
        let y1 = y + 0x14;
        let x1 = x0 + val;
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x.into(), y.into(), x1.into(), y1.into(), 0x59.into(), 0xf.into(), 0x7c.into(), 0x80.into()]);
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x1.into(), y.into(), (x + 0x28).into(), y1.into(), 0x95.into(), 0x39.into(), 0xc1.into(), 0x80.into()]);
    }
    if val >= 0x14 && val < 0x28 {
        let x0 = x - 0x14;
        let y1 = y + 0x14;
        let x1 = x0 + val;
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x.into(), y.into(), x1.into(), y1.into(), 0x95.into(), 0x39.into(), 0xc1.into(), 0x80.into()]);
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x1.into(), y.into(), (x + 0x28).into(), y1.into(), 0xb5.into(), 0x75.into(), 0xd6.into(), 0x80.into()]);
    }
    if val < 0x14 {
        call::<()>(c, F_TOMakePktBoxXY2RGBA, &[x.into(), y.into(), (x + val).into(), (y + 0x14).into(), 0xb5.into(), 0x75.into(), 0xd6.into(), 0x80.into()]);
    }
    if val >= 0x14 {
        val = 0x14;
    }
    if id < 8 {
        if id == 6 && (call::<u16>(c, F_AtelGetScenarioFlag, &[]) as i32) < 0x434 {
            call::<()>(c, F_TOMkpShapeXY, &[0x1d4.into(), (x + val).into(), y.into()]);
        } else {
            call::<()>(c, F_TOMkpShapeXY, &[(id + 0x1b8).into(), (x + val).into(), y.into()]);
        }
    }
    if id >= 8 && id < 0x12 {
        call::<()>(c, F_TOMkpShapeXY, &[0x1c0.into(), (x + val).into(), y.into()]);
    }
    if id >= 0x14 {
        let kind = call::<u8>(c, F_MsGetRamChrIconType, &[id.into()]) as i32;
        if kind == 0x14 {
            let num = call::<u8>(c, F_MsGetRamChrIconNumber, &[id.into()]) as i32;
            call::<()>(c, F_TOMkpShapeXY, &[(num + 0x1cb).into(), (x + val).into(), y.into()]);
            return;
        }
        if kind == 0x15 {
            call::<()>(c, F_TOMkpShapeXY, &[0x1c2.into(), (x + val).into(), y.into()]);
            return;
        }
        if kind == 0x16 {
            let num = call::<u8>(c, F_MsGetRamChrIconNumber, &[id.into()]) as i32;
            call::<()>(c, F_TOMkpShapeXY, &[(num + 0x1c3).into(), (x + val).into(), y.into()]);
            return;
        }
        if kind == 0x17 {
            call::<()>(c, F_TOMkpShapeXY, &[0x1d3.into(), (x + val).into(), y.into()]);
            return;
        }
        call::<()>(c, F_TOMkpShapeXY, &[0x1c1.into(), (x + val).into(), y.into()]);
    }
}

pub fn to_btl_ctb_anim_in(c: &mut Ctx, o: u32) -> i32 {
    let frame = c.i8(o + ctb::FRAME) as i32 as u32;
    let dx = c.i8(g_TOBtlCtbAnimInSteps.wrapping_add(frame)) as i32;
    let x = c.i16(o + ctb::X) as i32;
    c.set_u16(o + ctb::X, x.wrapping_add(dx) as u16);
    let f = c.i8(o + ctb::FRAME).wrapping_add(1);
    c.set_u8(o + ctb::FRAME, f as u8);
    if c.i8(o + ctb::FRAME) as i32 >= 4 {
        c.set_u8(o + ctb::FRAME, 0);
        c.set_word(o + ctb::STEP, F_TOBtlCtbSlideIn);
    }
    0
}

pub fn to_btl_ctb_slide_in(c: &mut Ctx, o: u32) -> i32 {
    let d = (c.i8(o + ctb::TARGET_ROW) as i32 - c.i8(o + ctb::PREVIOUS_ROW) as i32) * 22;
    let f = c.i8(o + ctb::FRAME).wrapping_add(1);
    c.set_u8(o + ctb::FRAME, f as u8);
    let y = c.i16(o + ctb::Y) as i32;
    c.set_u16(o + ctb::Y, y.wrapping_add(d / 4) as u16);
    if c.i8(o + ctb::FRAME) as i32 >= 4 {
        c.set_u8(o + ctb::FRAME, 0);
        c.set_word(o + ctb::STEP, F_TOBtlCtbAnimOut);
        let row = c.i8(o + ctb::TARGET_ROW) as i32;
        c.set_u16(o + ctb::Y, row.wrapping_mul(22) as u16);
    }
    0
}

pub fn to_btl_ctb_anim_out(c: &mut Ctx, o: u32) -> i32 {
    let frame = c.i8(o + ctb::FRAME) as i32 as u32;
    let dx = c.i8(g_TOBtlCtbAnimOutStepsX.wrapping_add(frame)) as i32;
    let x = c.i16(o + ctb::X) as i32;
    c.set_u16(o + ctb::X, x.wrapping_add(dx) as u16);
    let f = c.i8(o + ctb::FRAME).wrapping_add(1);
    c.set_u8(o + ctb::FRAME, f as u8);
    if c.i8(o + ctb::FRAME) as i32 >= 4 {
        c.set_u8(o + ctb::FRAME, 0);
        c.set_word(o + ctb::STEP, 0);
        if c.i8(o + ctb::TARGET_ROW) as i32 >= 16 {
            c.set_u8(o + ctb::ACTIVE, 0);
        }
    }
    0
}

pub fn to_btl_ctb_tick4(c: &mut Ctx, e: u32) -> i32 {
    let f = c.i8(e + ctb::FRAME).wrapping_add(1);
    c.set_u8(e + ctb::FRAME, f as u8);
    if c.i8(e + ctb::FRAME) as i32 >= 4 {
        c.set_u8(e + ctb::FRAME, 0);
        c.set_word(e + ctb::STEP, F_TOBtlCtbSlideOut);
    }
    0
}

pub fn to_btl_ctb_slide_out(c: &mut Ctx, o: u32) -> i32 {
    let d = (c.i8(o + ctb::TARGET_ROW) as i32 - c.i8(o + ctb::PREVIOUS_ROW) as i32) * 22;
    let f = c.i8(o + ctb::FRAME).wrapping_add(1);
    c.set_u8(o + ctb::FRAME, f as u8);
    let y = c.i16(o + ctb::Y) as i32;
    c.set_u16(o + ctb::Y, y.wrapping_add(d / 4) as u16);
    if c.i8(o + ctb::FRAME) as i32 >= 4 {
        c.set_u8(o + ctb::FRAME, 0);
        c.set_word(o + ctb::STEP, F_TOBtlCtbAnimWait);
        let row = c.i8(o + ctb::TARGET_ROW) as i32;
        c.set_u16(o + ctb::Y, row.wrapping_mul(22) as u16);
    }
    0
}

pub fn to_btl_ctb_anim_wait(c: &mut Ctx, e: u32) -> i32 {
    let f = c.i8(e + ctb::FRAME).wrapping_add(1);
    c.set_u8(e + ctb::FRAME, f as u8);
    if c.i8(e + ctb::FRAME) as i32 >= 4 {
        c.set_u8(e + ctb::FRAME, 0);
        c.set_word(e + ctb::STEP, 0);
        if c.i8(e + ctb::TARGET_ROW) as i32 >= 0x10 {
            c.set_u8(e + ctb::ACTIVE, 0);
        }
    }
    0
}

pub fn func_002140e0(c: &mut Ctx) {}

pub fn func_002140e8(c: &mut Ctx) {}

pub fn func_002140f0(c: &mut Ctx) {}

pub fn to_btl_draw_change_prim(c: &mut Ctx, id: i32, x: i32, y: i32) {
    let w = c.i16(g_TOBtlSummonPrimW) as i32;
    let h = c.i16(g_TOBtlSummonPrimH) as i32;
    call::<()>(c, F_TOMkpBtlWindowFrame, &[x.into(), y.into(), w.into(), h.into()]);
    let ox = c.i16(g_TOBtlChangePrimShapeOfsX) as i32;
    let oy = c.i16(g_TOBtlChangePrimShapeOfsY) as i32;
    if id >= 8 {
        call::<()>(c, F_TOMkpShapeXY, &[0x1c0.into(), (x + ox).into(), (y + oy).into()]);
    } else if id == 6 && (call::<u16>(c, F_AtelGetScenarioFlag, &[]) as i32) < 0x434 {
        call::<()>(c, F_TOMkpShapeXY, &[0x1d4.into(), (x + ox).into(), (y + oy).into()]);
    } else {
        call::<()>(c, F_TOMkpShapeXY, &[(id + 0x1b8).into(), (x + ox).into(), (y + oy).into()]);
    }
    let name = call::<u32>(c, F_TOBtlGetChrName, &[id.into()]);
    let nx = c.i16(g_TOBtlChangePrimNameOfsX) as i32;
    let ny = c.i16(g_TOBtlSummonPrimNameOfsY) as i32;
    call::<()>(c, F_TOMkpEasyMesFontLCenter, &[name.into(), (x + nx).into(), (y + ny).into()]);
    let px = c.i16(g_TOBtlSummonPrimPlateOfsX) as i32;
    let py = c.i16(g_TOBtlSummonPrimPlateOfsY) as i32;
    call::<()>(c, F_TOBtlDrawParamPlate, &[id.into(), (x + px).into(), (y + py).into()]);
}

pub fn to_init_btl_win_change(c: &mut Ctx, o: u32) -> i32 {
    call::<u32>(c, F_memset, &[g_TOBtlChangeWinSel.into(), 0.into(), 0x18.into()]);
    c.set_u16(g_TOBtlChangeWinSel + sel::H0, 3);
    let owner = c.i16(o + win::OWNER);
    c.set_u16(g_TOBtlChangeWinSel + sel::OWNER, owner as u16);
    c.set_u16(o + win::CURSOR, 0);
    let items = call::<u32>(c, F_TOGetSaveWindow, &[owner.into(), 10.into(), (g_TOBtlChangeWinSel + sel::COUNT).into()]);
    c.set_word(o + win::ITEMS, items);
    call::<()>(c, F_TOSeqInitScene, &[2.into()]);
    call::<i32>(c, F_TOSeqStartScene, &[2.into(), g_TOBtlWinSeqBclose.into()]);
    0
}

pub fn to_btl_close_com_win_change(c: &mut Ctx, o: u32) -> i32 {
    call::<()>(c, F_TOSeqInitScene, &[2.into()]);
    c.set_word(o + win::RENDER, F_TODrawCloseBtlWinChangeNop);
    c.set_word(o + win::F7C, F_TOCloseBtlWinChange);
    0
}

pub fn to_open_btl_win_change(c: &mut Ctx, window: u32) -> i32 {
    1
}

pub fn to_wait_btl_win_change(c: &mut Ctx, work: u32) -> i32 {
    _to_btl_get_change_pad(c, work);
    1
}

pub fn to_close_btl_win_change(c: &mut Ctx, window: u32) -> i32 {
    1
}

pub fn func_00214318(c: &mut Ctx) -> i32 {
    0
}

pub fn to_draw_wait_btl_win_change(c: &mut Ctx, o: u32) -> i32 {
    let cursor = c.i16(o + win::CURSOR) as i32;
    let row_pitch = c.i16(g_TOBtlSummonListRowPitch) as i32;
    let list_y = c.i16(g_TOBtlChangeListY) as i32;
    let list_x = c.i16(g_TOBtlSummonListX) as i32;
    let prim_w = c.i16(g_TOBtlSummonPrimW) as i32;
    let prim_h = c.i16(g_TOBtlSummonPrimH) as i32;
    call::<()>(
        c,
        F_TOMakePktBoxXYWHRGBA,
        &[0.into(), (list_y + cursor * row_pitch).into(), (list_x + prim_w + 16).into(), prim_h.into(), 0x80.into(), 0x80.into(), 0x80.into(), 0x80.into()],
    );
    let list_x = c.i16(g_TOBtlSummonListX) as i32;
    let list_y = c.i16(g_TOBtlChangeListY) as i32;
    call::<()>(c, F_TOMkpShapeXY, &[0x1ac.into(), (list_x + 36).into(), list_y.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlChangeWinSel + sel::COUNT) {
        let items = c.word(o + win::ITEMS);
        let item = c.i16(items.wrapping_add((i as u32).wrapping_mul(2))) as i32;
        let lx = c.i16(g_TOBtlSummonListX) as i32;
        let ly = c.i16(g_TOBtlChangeListY) as i32;
        let rp = c.i16(g_TOBtlSummonListRowPitch) as i32;
        to_btl_draw_change_prim(c, item, lx, ly + i * rp);
        i += 1;
    }
    0
}

pub fn to_draw_close_btl_win_change_nop(c: &mut Ctx, window: u32) -> i32 {
    0
}

pub fn _to_btl_get_change_pad(c: &mut Ctx, o: u32) {
    let prev = c.i16(o + win::CURSOR) as i32;
    let hold = c.u16(toPad + pad::HOLD) as u32;
    let repeat = c.u16(toPad + pad::REPEAT) as u32;
    if !((hold & 0x4004) != 0 && (hold & 0x1001) != 0) {
        if (hold & 0x4004) != 0x4004 && (repeat & 0x4004) != 0 {
            let v = c.i16(o + win::CURSOR).wrapping_add(1);
            c.set_u16(o + win::CURSOR, v as u16);
        }
        if !((hold & 0x1000) != 0 && (hold & 1) != 0) {
            if (repeat & 0x1000) != 0 || (repeat & 1) != 0 {
                let v = c.i16(o + win::CURSOR).wrapping_sub(1);
                c.set_u16(o + win::CURSOR, v as u16);
            }
        }
    }
    if c.i16(o + win::CURSOR) as i32 >= c.int(g_TOBtlChangeWinSel + sel::COUNT) {
        c.set_u16(o + win::CURSOR, 0);
    }
    if (c.i16(o + win::CURSOR) as i32) < 0 {
        let v = c.int(g_TOBtlChangeWinSel + sel::COUNT).wrapping_sub(1);
        c.set_u16(o + win::CURSOR, v as u16);
    }
    let cursor = c.i16(o + win::CURSOR) as i32;
    let items = c.word(o + win::ITEMS);
    let item = c.i16(items.wrapping_add((cursor as u32).wrapping_mul(2)));
    let sidx = c.i8(o + win::SELECTION_INDEX) as i32 as u32;
    c.set_u16(o + win::SELECTED_ITEMS + sidx.wrapping_mul(2), item as u16);
    c.set_u16(o + win::SELECTED_ROWS + sidx.wrapping_mul(2), cursor as u16);
    call::<()>(c, F_TOBtlSetChangeHelpMes, &[(item as i32).into()]);
    if cursor != prev {
        call::<()>(c, F_SndPlayClick, &[1.into()]);
        return;
    }
    let trigger = c.u16(toPad + pad::TRIGGER) as u32;
    if (trigger & 0x40) != 0 {
        if c.i8(g_BtlActionDepth) > 0 {
            call::<i32>(c, F_TOBtlSetPrevAction, &[]);
            let next = c.u8(o + win::STATE) as u32 + 1;
            c.set_u8(o + win::STATE, next as u8);
            call::<()>(c, F_SndPlayClick, &[4.into()]);
            return;
        }
    } else if (trigger & 0x20) != 0 {
        let owner = c.i16(o + win::OWNER);
        let item0 = c.u16(o + win::SELECTED_ITEMS);
        if call::<i32>(c, F_TOCheckBtlCommandUse, &[owner.into(), item0.into()]) >= 0 {
            let st = c.i8(o + win::STATE).wrapping_add(1);
            c.set_u8(o + win::STATE, st as u8);
            let owner = c.i16(o + win::OWNER);
            let item0 = c.u16(o + win::SELECTED_ITEMS);
            call::<i32>(c, F_TOBtlSetNextAction, &[owner.into(), item0.into()]);
            call::<()>(c, F_SndPlayClick, &[1.into()]);
            return;
        }
        call::<()>(c, F_SndPlayClick, &[3.into()]);
    }
}

game! {
    F_func_00212EA8 => func_00212ea8() -> i32;
    F_TOOpenBtlWinTarget => to_open_btl_win_target(u32) -> i32;
    F_TOWaitBtlWinTarget => to_wait_btl_win_target(u32) -> i32;
    F_TOCloseBtlWinTarget => to_close_btl_win_target(u32) -> i32;
    F_func_00212F00 => func_00212f00() -> i32;
    F_TODrawWaitBtlWinTarget => to_draw_wait_btl_win_target(u32) -> i32;
    F_func_00212F28 => func_00212f28() -> i32;
    F_TOOpenBtlLimitBreak => to_open_btl_limit_break(u32) -> i32;
    F_TOKickOpenLimitBreakSecond => to_kick_open_limit_break_second(u32) -> i32;
    F_TOWaitBtlWinStart => to_wait_btl_win_start(u32) -> i32;
    F_TOBtlWinRangeNoop => to_btl_win_range_noop(u32) -> i32;
    F_TOBtlInitCtbWindow => to_btl_init_ctb_window();
    F_TOBtlCtrlCtbWindow => to_btl_ctrl_ctb_window(i32, i32);
    F_TOBtlDrawCtbWindow => to_btl_draw_ctb_window(i32, i32);
    F_TODrawBtlCtbParts => draw_btl_ctb_parts(i32, i32, i32, i32);
    F_TOBtlCtbAnimIn => to_btl_ctb_anim_in(u32) -> i32;
    F_TOBtlCtbSlideIn => to_btl_ctb_slide_in(u32) -> i32;
    F_TOBtlCtbAnimOut => to_btl_ctb_anim_out(u32) -> i32;
    F_TOBtlCtbTick4 => to_btl_ctb_tick4(u32) -> i32;
    F_TOBtlCtbSlideOut => to_btl_ctb_slide_out(u32) -> i32;
    F_TOBtlCtbAnimWait => to_btl_ctb_anim_wait(u32) -> i32;
    F_func_002140E0 => func_002140e0();
    F_func_002140E8 => func_002140e8();
    F_func_002140F0 => func_002140f0();
    F_TOBtlDrawChangePrim => to_btl_draw_change_prim(i32, i32, i32);
    F_TOInitBtlWinChange => to_init_btl_win_change(u32) -> i32;
    F_TOBtlCloseComWinChange => to_btl_close_com_win_change(u32) -> i32;
    F_TOOpenBtlWinChange => to_open_btl_win_change(u32) -> i32;
    F_TOWaitBtlWinChange => to_wait_btl_win_change(u32) -> i32;
    F_TOCloseBtlWinChange => to_close_btl_win_change(u32) -> i32;
    F_func_00214318 => func_00214318() -> i32;
    F_TODrawWaitBtlWinChange => to_draw_wait_btl_win_change(u32) -> i32;
    F_TODrawCloseBtlWinChangeNop => to_draw_close_btl_win_change_nop(u32) -> i32;
    F__TOBtlGetChangePad => _to_btl_get_change_pad(u32);
}
