//! Atel text entry and message lookup helpers.
//! The `messages` / `alternateMessages` tables in the game state are
//! arrays of `AtelTextEntry` linking to message strings.

use crate::prelude::*;

mod atel_text_entry {
    pub const OFFSET: u32 = 0;
    pub const OPTIONS: u32 = 2;
    pub const SECONDARY_OFFSET: u32 = 4;
    pub const SIZE: i32 = 8;
}

mod ev_game_state {
    pub const MESSAGES: u32 = 52;
    pub const ALTERNATE_MESSAGES: u32 = 56;
}

pub fn atel_get_text_entry_string(c: &mut Ctx, p: u32, i: i32) -> u32 {
    let entry = p.wrapping_add(i.wrapping_mul(atel_text_entry::SIZE) as u32);
    let offset = c.u16(entry.wrapping_add(atel_text_entry::OFFSET));
    p.wrapping_add(offset as u32)
}

pub fn atel_get_text_entry_alt_string(c: &mut Ctx, p: u32, i: i32) -> u32 {
    let offset = i.wrapping_mul(atel_text_entry::SIZE) | atel_text_entry::SECONDARY_OFFSET as i32;
    let secondary_offset = c.u16(p.wrapping_add(offset as u32));
    p.wrapping_add(secondary_offset as u32)
}

pub fn atel_get_text_entry_options(c: &mut Ctx, p: u32, i: i32) -> i32 {
    let entry = p.wrapping_add(i.wrapping_mul(atel_text_entry::SIZE) as u32);
    c.u16(entry.wrapping_add(atel_text_entry::OPTIONS)) as i32
}

pub fn msg_get(c: &mut Ctx, idx: i32, mode: i32, which: i32) -> u32 {
    let g: u32 = call(c, F_AtelGetCurCtrlWork, &[]);
    let mut t = if which != 0 {
        c.word(g.wrapping_add(ev_game_state::ALTERNATE_MESSAGES))
    } else {
        c.word(g.wrapping_add(ev_game_state::MESSAGES))
    };

    if t != 0 {
        t = if mode != 0 {
            atel_get_text_entry_alt_string(c, t, idx)
        } else {
            atel_get_text_entry_string(c, t, idx)
        };
    } else {
        t = g_AtelEmptyMessage;
    }
    t
}

pub fn msg_text(c: &mut Ctx, a: i32) -> u32 {
    msg_get(c, a, 0, 0)
}

pub fn msg_text_alt(c: &mut Ctx, a: i32) -> u32 {
    msg_get(c, a, 1, 0)
}

pub fn msg_text1(c: &mut Ctx, a: i32) -> u32 {
    msg_get(c, a, 0, 1)
}

pub fn atel_get_message_options(c: &mut Ctx, i: i32, _unused: i32) -> i32 {
    let g: u32 = call(c, F_AtelGetCurCtrlWork, &[]);
    let messages = c.word(g.wrapping_add(ev_game_state::MESSAGES));
    if messages != 0 {
        atel_get_text_entry_options(c, messages, i)
    } else {
        0
    }
}

game! {
    F_AtelGetTextEntryString => atel_get_text_entry_string(u32, i32) -> u32;
    F_AtelGetTextEntryAltString => atel_get_text_entry_alt_string(u32, i32) -> u32;
    F_AtelGetTextEntryOptions => atel_get_text_entry_options(u32, i32) -> i32;
    F_Msg_Get => msg_get(i32, i32, i32) -> u32;
    F_Msg_Text => msg_text(i32) -> u32;
    F_Msg_TextAlt => msg_text_alt(i32) -> u32;
    F_Msg_Text1 => msg_text1(i32) -> u32;
    F_AtelGetMessageOptions => atel_get_message_options(i32, i32) -> i32;
}
