//! Memory helpers of the SG layer: malloc, free and realloc wrappers that pass the source path and a heap kind.
use crate::prelude::*;

pub fn sg_malloc(c: &mut Ctx, a: i32) -> u32 {
    let path = g_SgMemSrcPath;
    call::<u32>(c, F_user_malloc, &[a.into(), 6i32.into(), path.into(), 0x6Di32.into()])
}

pub fn sg_malloc_d(c: &mut Ctx, size: i32) -> u32 {
    let path = g_SgMemSrcPath;
    call::<u32>(c, F_user_mallocD, &[size.into(), 6i32.into(), path.into(), 0x71i32.into()])
}

pub fn sg_free(c: &mut Ctx, h: u32) {
    call::<()>(c, F_user_free, &[h.into(), 6i32.into()])
}

pub fn sg_realloc_d(c: &mut Ctx, a: u32, b: i32) -> u32 {
    call::<u32>(c, F_Sg_MemRealloc, &[1i32.into(), 6i32.into(), a.into(), b.into()])
}

pub fn sg_realloc(c: &mut Ctx, a: u32, b: i32) -> u32 {
    call::<u32>(c, F_Sg_MemRealloc, &[0i32.into(), 6i32.into(), a.into(), b.into()])
}

pub fn sg_str_dup_d(c: &mut Ctx, s: u32) -> u32 {
    let n = call::<i32>(c, F_strlen, &[s.into()]);
    let dst = sg_malloc_d(c, n.wrapping_add(1));
    call::<u32>(c, F_strcpy, &[dst.into(), s.into()])
}

pub fn sg_mem_free_tmp(c: &mut Ctx, a: u32) {
    call::<()>(c, F_Sg_MemFree, &[a.into(), 0xEi32.into()])
}

pub fn sg_str_dup(c: &mut Ctx, s: u32) -> u32 {
    let n = call::<i32>(c, F_strlen, &[s.into()]);
    let path = g_SgMemSrcPath;
    let dst = call::<u32>(c, F_user_malloc, &[n.wrapping_add(1).into(), 0xDi32.into(), path.into(), 0x99i32.into()]);
    call::<u32>(c, F_strcpy, &[dst.into(), s.into()])
}

pub fn sg_mem_realloc_tmp(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let p = call::<u32>(c, F_Sg_MemRealloc, &[0i32.into(), 0xDi32.into(), (a as u32).into(), b.into()]);
    p as i32
}

pub fn sg_gs_get_packet(c: &mut Ctx) -> u32 {
    c.word(g_SgGsPacket)
}

game! {
    F_SgMalloc => sg_malloc(i32) -> u32;
    F_SgMallocD => sg_malloc_d(i32) -> u32;
    F_SgFree => sg_free(u32);
    F_SgReallocD => sg_realloc_d(u32, i32) -> u32;
    F_SgRealloc => sg_realloc(u32, i32) -> u32;
    F_Sg_StrDupD => sg_str_dup_d(u32) -> u32;
    F_Sg_MemFreeTmp => sg_mem_free_tmp(u32);
    F_Sg_StrDup => sg_str_dup(u32) -> u32;
    F_Sg_MemReallocTmp => sg_mem_realloc_tmp(i32, i32) -> i32;
    F_Sg_GsGetPacket => sg_gs_get_packet() -> u32;
}
