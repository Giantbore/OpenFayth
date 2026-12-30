//! Chunk helpers and the allocation of the RcdtParse reader (rcdt parser, tu_166).
use crate::prelude::*;

mod chunk {
    pub const PTR: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}

mod parse {
    pub const SIZE: u32 = 0x8c;
}

pub fn rcdt_chunk_get_end(c: &mut Ctx, p: u32) -> u32 {
    let ptr = c.word(p + chunk::PTR);
    let size = c.int(p + chunk::SIZE);
    ptr.wrapping_add(size as u32)
}

pub fn rcdt_chunk_get_size(c: &mut Ctx, p: u32) -> i32 {
    c.int(p + chunk::SIZE)
}

pub fn rcdt_chunk_is_empty(c: &mut Ctx, p: u32) -> i32 {
    let mut r: i32;
    r = 0;
    if c.word(p + chunk::PTR) == 0 || c.int(p + chunk::SIZE) == 0 {
        r = 1;
    }
    r
}

pub fn rcdt_parse_new(c: &mut Ctx) -> u32 {
    let p: u32 = call::<u32>(c, F__rcAlloc, &[parse::SIZE.into(), g_RcdtParseSrcFileName.into(), 0x17u32.into()]);
    call::<()>(c, F_rcdtParseInit, &[p.into()]);
    p
}

game! {
    F_rcdtChunkGetEnd => rcdt_chunk_get_end(u32) -> u32;
    F_rcdtChunkGetSize => rcdt_chunk_get_size(u32) -> i32;
    F_rcdtChunkIsEmpty => rcdt_chunk_is_empty(u32) -> i32;
    F_rcdtParseNew => rcdt_parse_new() -> u32;
}
