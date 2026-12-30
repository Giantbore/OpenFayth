//! Raw data chunk (pointer and size) owned by a resource: allocation, loading from a file, release.
use crate::prelude::*;

/// Structure RcdtChunk: `u8 *ptr` at 0x0, `int size` at 0x4.
mod rcdt_chunk {
    pub const PTR: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}

pub fn rcdt_chunk_new(c: &mut Ctx) -> u32 {
    let p: u32 = call::<u32>(c, F__rcAlloc, &[8u32.into(), g_RcdtChunkSrcFileName.into(), 0x11i32.into()]);
    rcdt_chunk_init(c, p);
    p
}

pub fn rcdt_chunk_delete(c: &mut Ctx, p: u32) {
    rcdt_chunk_fini(c, p);
    call::<()>(c, F__rcFree, &[p.into()]);
}

pub fn rcdt_chunk_init(c: &mut Ctx, p: u32) {
    c.set_word(p + rcdt_chunk::PTR, 0);
    c.set_int(p + rcdt_chunk::SIZE, 0);
}

pub fn rcdt_chunk_fini(c: &mut Ctx, p: u32) {
    if c.word(p + rcdt_chunk::PTR) != 0 {
        let ptr = c.word(p + rcdt_chunk::PTR);
        call::<()>(c, F__rcFree, &[ptr.into()]);
        c.set_word(p + rcdt_chunk::PTR, 0);
    }
}

pub fn rcdt_chunk_set(c: &mut Ctx, p: u32, ptr: u32, size: i32) {
    c.set_word(p + rcdt_chunk::PTR, ptr);
    c.set_int(p + rcdt_chunk::SIZE, size);
}

pub fn rcdt_chunk_set_bin(c: &mut Ctx, p: u32, ptr: u32) {
    c.set_word(p + rcdt_chunk::PTR, ptr);
    c.set_int(p + rcdt_chunk::SIZE, 0x7FFF_FFFF);
}

pub fn rcdt_chunk_load_from_file(c: &mut Ctx, p: u32, file: u32) -> i32 {
    let mut ok: i32 = 0;
    rcdt_chunk_fini(c, p);
    let fd: i32 = call::<i32>(c, F_sceOpen, &[file.into(), 1i32.into()]);
    if fd >= 0 {
        let size: i32 = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 2i32.into()]);
        let _: i32 = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 0i32.into()]);
        let buf: u32 = call::<u32>(c, F__rcAlloc, &[size.into(), g_RcdtChunkSrcFileName.into(), 0x4Fi32.into()]);
        if buf != 0 {
            ok = 1;
            let _: i32 = call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), size.into()]);
            rcdt_chunk_set(c, p, buf, size);
        }
        let _: i32 = call::<i32>(c, F_sceClose, &[fd.into()]);
    }
    ok
}

pub fn rcdt_chunk_get_begin(c: &mut Ctx, p: u32) -> u32 {
    c.word(p + rcdt_chunk::PTR)
}

game! {
    F_rcdtChunkNew => rcdt_chunk_new() -> u32;
    F_rcdtChunkDelete => rcdt_chunk_delete(u32);
    F_rcdtChunkInit => rcdt_chunk_init(u32);
    F_rcdtChunkFini => rcdt_chunk_fini(u32);
    F_rcdtChunkSet => rcdt_chunk_set(u32, u32, i32);
    F_rcdtChunkSetBin => rcdt_chunk_set_bin(u32, u32);
    F_rcdtChunkLoadFromFile => rcdt_chunk_load_from_file(u32, u32) -> i32;
    F_rcdtChunkGetBegin => rcdt_chunk_get_begin(u32) -> u32;
}
