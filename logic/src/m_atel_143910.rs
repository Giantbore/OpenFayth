//! Atel breakpoint helpers: find, register, and clear script breakpoints.

use crate::prelude::*;

mod atel_breakpoint {
    pub const KEY: u32 = 0x0;
    pub const SUBKEY: u32 = 0x4;
    pub const ADDRESS: u32 = 0x8;
    pub const SAVED_OPCODE: u32 = 0xe;
    pub const RESUME: u32 = 0xf;
    pub const SIZE: u32 = 0x10;
}

mod ev_game_state {
    pub const BREAKPOINTS: u32 = 100;
}

pub fn atel_find_break_pointer(c: &mut Ctx, id: i32, b: i32, a: i32) -> i32 {
    let _ = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let mut e = ctrl.wrapping_add(ev_game_state::BREAKPOINTS);
    let mut i: i32 = 0;
    while i < 4 {
        let key = c.int(e.wrapping_add(atel_breakpoint::KEY));
        let subkey = c.int(e.wrapping_add(atel_breakpoint::SUBKEY));
        if key == a && subkey == b {
            return i;
        }
        i = i.wrapping_add(1);
        e = e.wrapping_add(atel_breakpoint::SIZE);
    }
    -1
}

pub fn atel_find_break_pointer_from_pc(c: &mut Ctx, id: i32, off: i32) -> i32 {
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let p = call::<u32>(c, F_AtelGetCodeAddress, &[work.into(), off.into()]);
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let mut e = ctrl.wrapping_add(ev_game_state::BREAKPOINTS);
    let mut i: i32 = 0;
    while i < 4 {
        let key = c.int(e.wrapping_add(atel_breakpoint::KEY));
        let addr = c.word(e.wrapping_add(atel_breakpoint::ADDRESS));
        if key >= 0 && addr == p {
            return i;
        }
        i = i.wrapping_add(1);
        e = e.wrapping_add(atel_breakpoint::SIZE);
    }
    -1
}

pub fn atel_regist_break_pointer(c: &mut Ctx, id: i32, slot: i32, a: i32, b: i32, key_value: i32) {
    let mut slot = slot;
    let max: i32 = 3;
    if slot < 0 {
        slot = 0;
    }
    if slot > max {
        slot = max;
    }
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let bp = ctrl
        .wrapping_add(ev_game_state::BREAKPOINTS)
        .wrapping_add((slot as u32).wrapping_mul(atel_breakpoint::SIZE));
    let prev = c.int(bp.wrapping_add(atel_breakpoint::KEY));
    c.set_int(bp.wrapping_add(atel_breakpoint::KEY), key_value);
    c.set_int(bp.wrapping_add(atel_breakpoint::SUBKEY), b);
    c.set_u8(bp.wrapping_add(atel_breakpoint::RESUME), 0);
    if key_value >= 0 {
        let p = call::<u32>(c, F_AtelGetCodeAddress, &[work.into(), a.into()]);
        let bp = ctrl
            .wrapping_add(ev_game_state::BREAKPOINTS)
            .wrapping_add((slot as u32).wrapping_mul(atel_breakpoint::SIZE));
        c.set_word(bp.wrapping_add(atel_breakpoint::ADDRESS), p);
        let saved = c.u8(p);
        c.set_u8(bp.wrapping_add(atel_breakpoint::SAVED_OPCODE), saved);
        c.set_u8(p, 0x40);
    } else if prev >= 0 {
        let bp = ctrl
            .wrapping_add(ev_game_state::BREAKPOINTS)
            .wrapping_add((slot as u32).wrapping_mul(atel_breakpoint::SIZE));
        let p = c.word(bp.wrapping_add(atel_breakpoint::ADDRESS));
        let saved = c.u8(bp.wrapping_add(atel_breakpoint::SAVED_OPCODE));
        c.set_u8(p, saved);
    }
}

pub fn atel_clear_break_pointer(c: &mut Ctx, id: i32, slot: i32) {
    atel_regist_break_pointer(c, id, slot, 0, 0, -1);
}

pub fn atel_find_free_break_pointer(c: &mut Ctx) -> i32 {
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let mut e = ctrl.wrapping_add(ev_game_state::BREAKPOINTS);
    let mut i: i32 = 0;
    while i < 4 {
        let key = c.int(e.wrapping_add(atel_breakpoint::KEY));
        if key < 0 {
            return i;
        }
        i = i.wrapping_add(1);
        e = e.wrapping_add(atel_breakpoint::SIZE);
    }
    -1
}

pub fn atel_clear_break_pointer_from_pc(c: &mut Ctx, id: i32, off: i32) -> i32 {
    let work = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let p = call::<u32>(c, F_AtelGetCodeAddress, &[work.into(), off.into()]);
    let mut i: i32 = 0;
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let mut e = ctrl.wrapping_add(ev_game_state::BREAKPOINTS);
    loop {
        let key = c.int(e.wrapping_add(atel_breakpoint::KEY));
        let addr = c.word(e.wrapping_add(atel_breakpoint::ADDRESS));
        if key >= 0 && addr == p {
            atel_clear_break_pointer(c, id, i);
        }
        i = i.wrapping_add(1);
        e = e.wrapping_add(atel_breakpoint::SIZE);
        if i >= 4 {
            break;
        }
    }
    -1
}

game! {
    F_AtelFindBreakPointer => atel_find_break_pointer(i32, i32, i32) -> i32;
    F_AtelFindBreakPointerFromPC => atel_find_break_pointer_from_pc(i32, i32) -> i32;
    F_AtelRegistBreakPointer => atel_regist_break_pointer(i32, i32, i32, i32, i32);
    F_AtelClearBreakPointer => atel_clear_break_pointer(i32, i32);
    F_AtelFindFreeBreakPointer => atel_find_free_break_pointer() -> i32;
    F_AtelClearBreakPointerFromPC => atel_clear_break_pointer_from_pc(i32, i32) -> i32;
}
