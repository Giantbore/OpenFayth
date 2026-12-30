//! ATEL actor script: reads entry points from the actor header's table.
use crate::prelude::*;

mod actor {
    pub const HDR: u32 = 0x0;
    pub const BLOB: u32 = 0x4;
}

mod hdr {
    pub const ENTRY_POINTS_OFFSET: u32 = 0x20;
}

pub fn atel_get_entry_point(c: &mut Ctx, s: u32, i: i32) -> i32 {
    let blob = c.word(s + actor::BLOB);
    let hdr = c.word(s + actor::HDR);
    let offset = c.int(hdr + hdr::ENTRY_POINTS_OFFSET);
    c.int(blob.wrapping_add(offset as u32).wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn atel_get_entry_point_from_id(c: &mut Ctx, id: i32, i: i32) -> i32 {
    let s = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    atel_get_entry_point(c, s, i)
}

game! {
    F_AtelGetEntryPoint => atel_get_entry_point(u32, i32) -> i32;
    F_AtelGetEntryPointFromID => atel_get_entry_point_from_id(i32, i32) -> i32;
}
