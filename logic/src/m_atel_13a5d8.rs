//! Atel helpers: actor buffer sizing, position work address, and message window setup/close.
use crate::prelude::*;

mod actor_hdr {
    pub const TYPE: u32 = 0x0;
}

mod actor {
    pub const HDR: u32 = 0x0;
    pub const WORK_COMPACT_POSITION: u32 = 0x284;
    pub const ST558: u32 = 0x558;
}

mod atel_mes_win {
    pub const STATUS: u32 = 0x14;
    pub const OPTIONS: u32 = 0x16;
    pub const INITIAL_CHOICE: u32 = 0x1e;
    pub const CANCEL_CHOICE: u32 = 0x1f;
    pub const INITIAL_DIGIT: u32 = 0x22;
    pub const CANCEL_DIGIT: u32 = 0x23;
}

const ATEL_ACTOR_BYTES: i32 = 2904;
const ATEL_BACKGROUND_BYTES: i32 = 1368;
const ATEL_LINE_BYTES: i32 = 1464;
const ATEL_EVENT_LINE_BYTES: i32 = 744;
const ATEL_NAMESPACE_BYTES: i32 = 48;

pub fn atel_get_actor_buffer_size(c: &mut Ctx, bin: u32) -> i32 {
    let mut actors: i32 = call(c, F_AtelGetActorNumber, &[bin.into()]);
    let mut lines: i32 = call(c, F_AtelGetLineNumber, &[bin.into()]);
    let mut event_lines: i32 = call(c, F_AtelGetELineNumber, &[bin.into()]);
    let mut backgrounds: i32 = call(c, F_AtelGetBgNumber, &[bin.into()]);
    let mut namespaces: i32 = call(c, F_AtelGetNamespaceNumber, &[bin.into()]);
    namespaces = namespaces.wrapping_sub(actors);
    actors = actors.wrapping_sub(event_lines.wrapping_add(lines).wrapping_add(backgrounds));
    actors = actors.wrapping_mul(ATEL_ACTOR_BYTES);
    lines = lines.wrapping_mul(ATEL_LINE_BYTES);
    event_lines = event_lines.wrapping_mul(ATEL_EVENT_LINE_BYTES);
    backgrounds = backgrounds.wrapping_mul(ATEL_BACKGROUND_BYTES);
    namespaces = namespaces.wrapping_mul(ATEL_NAMESPACE_BYTES);
    actors = actors.wrapping_add(lines);
    actors = actors.wrapping_add(event_lines);
    actors = actors.wrapping_add(backgrounds);
    actors.wrapping_add(namespaces)
}

pub fn atel_get_pos_work_adrs(c: &mut Ctx, a: u32) -> u32 {
    let hdr = c.word(a + actor::HDR);
    let kind = c.u8(hdr + actor_hdr::TYPE);
    match kind {
        5 | 6 => a + actor::WORK_COMPACT_POSITION,
        4 => 0,
        _ => a + actor::ST558,
    }
}

pub fn atel_close_mes_win_work(c: &mut Ctx, id: i32) {
    let e: u32 = call(c, F_AtelGetMesWinWork, &[id.into()]);
    let kind = c.u16(e + atel_mes_win::STATUS) as i32;

    c.set_u8(e + atel_mes_win::INITIAL_CHOICE, 0xff);
    c.set_u8(e + atel_mes_win::CANCEL_CHOICE, 0xff);
    if kind != 0 {
        if kind != 3 {
            c.set_u16(e + atel_mes_win::STATUS, 3);
            call::<()>(c, F_TOCloseMessageWindow, &[id.into()]);
        }
    }
}

pub fn atel_set_up_mes_win(c: &mut Ctx, q: u32, flags: i32) -> i32 {
    let mut flags = flags;
    if (flags & 2) != 0 {
        let options = c.u16(q + atel_mes_win::OPTIONS) as i32;
        let lo = options & 0xF;
        let hi = options >> 8;
        if lo == 0 {
            c.set_u8(q + atel_mes_win::INITIAL_DIGIT, 0);
            flags &= !0x40;
            c.set_u8(q + atel_mes_win::CANCEL_DIGIT, 0);
        } else {
            let initial_digit = c.u8(q + atel_mes_win::INITIAL_DIGIT) as i32;
            if initial_digit >= lo {
                c.set_u8(q + atel_mes_win::INITIAL_DIGIT, (lo - 1) as u8);
            }
            let cancel_digit = c.u8(q + atel_mes_win::CANCEL_DIGIT) as i32;
            if cancel_digit >= lo {
                c.set_u8(q + atel_mes_win::CANCEL_DIGIT, (lo - 1) as u8);
            }
        }
        if hi == 0 {
            c.set_u8(q + atel_mes_win::INITIAL_CHOICE, 0);
            flags &= !2;
            c.set_u8(q + atel_mes_win::CANCEL_CHOICE, 0);
        } else {
            let initial_choice = c.i8(q + atel_mes_win::INITIAL_CHOICE) as i32;
            if initial_choice >= hi {
                c.set_u8(q + atel_mes_win::INITIAL_CHOICE, (hi - 1) as u8);
            }
            let cancel_choice = c.i8(q + atel_mes_win::CANCEL_CHOICE) as i32;
            if cancel_choice >= hi {
                c.set_u8(q + atel_mes_win::CANCEL_CHOICE, (hi - 1) as u8);
            }
        }
    }
    flags
}

game! {
    F_AtelGetActorBufferSize => atel_get_actor_buffer_size(u32) -> i32;
    F_AtelGetPosWorkAdrs => atel_get_pos_work_adrs(u32) -> u32;
    F_AtelCloseMesWinWork => atel_close_mes_win_work(i32);
    F_AtelSetUpMesWin => atel_set_up_mes_win(u32, i32) -> i32;
}
