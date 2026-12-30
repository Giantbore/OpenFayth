//! CLUT (palette) slot allocator of the renderer: hands out VRAM addresses for palettes, reads them back or uploads them through the GS, and builds the GS packet that does it.
use crate::prelude::*;

/// Layout of YiRenderWork (only the palette rows are used).
mod render_work {
    pub const SOURCE: u32 = 0x10;
    pub const PALETTE_ROW_SIZE: u32 = 0x460;
    pub const COLORS: u32 = 0x60;
}

/// Layout of YiClutAlloc.
mod clut_alloc {
    pub const TAG: u32 = 0x0;
    pub const REC: u32 = 0x10;
    pub const PACKET_SIZE: u32 = 0x13b10;
    pub const PACKET_QWC: u32 = 0x13b10;
    pub const COPY: u32 = 0x13b20;
    pub const COPY_QWC: u32 = 0x676b0;
    pub const MODE: u32 = 0x67f38;
}

const GS_BITBLTBUF: u32 = 0x50;
const GS_TRXPOS: u32 = 0x51;
const GS_TRXREG: u32 = 0x52;
const GS_TRXDIR: u32 = 0x53;

/// Address of `source[i].colors` in a YiRenderWork.
fn source_colors(o: u32, i: i32) -> u32 {
    o.wrapping_add(render_work::SOURCE)
        .wrapping_add((i as u32).wrapping_mul(render_work::PALETTE_ROW_SIZE))
        .wrapping_add(render_work::COLORS)
}

/// Start address and offset table of a store/load mode; sets the split for modes 2 to 4.
fn transfer_setup(c: &mut Ctx, mode: i32) -> (i32, u32) {
    match mode {
        2 => {
            c.set_word(g_YiClutAllocSplit, 0x20);
            (0xB4000, g_YiClutOffsetsMode2)
        }
        3 => {
            c.set_word(g_YiClutAllocSplit, 0x20);
            (0x18000, g_YiClutOffsetsMode34)
        }
        4 => {
            c.set_word(g_YiClutAllocSplit, 0x10);
            (0x82000, g_YiClutOffsetsMode34)
        }
        _ => (0, 0),
    }
}

/// Destination block for a store/load of one palette row: `(s16)` of the block address.
fn block_of(addr: i32, t: u32) -> i16 {
    ((addr / 64) as u32).wrapping_add(t >> 6) as u16 as i16
}

fn def_store(c: &mut Ctx, tag: u32, sbp: i16) {
    call::<i32>(c, F_sceGsSetDefStoreImage, &[tag.into(), sbp.into(), 1i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x10i16.into(), 0x10i16.into()]);
}

fn def_load(c: &mut Ctx, tag: u32, dbp: i16) {
    call::<i32>(c, F_sceGsSetDefLoadImage, &[tag.into(), dbp.into(), 1i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x10i16.into(), 0x10i16.into()]);
}

fn flush_and_sync(c: &mut Ctx) {
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

fn copy_quad(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..4u32 {
        let v = c.word(src + k * 4);
        c.set_word(dst + k * 4, v);
    }
}

/// One GS register write of a packet: the two data words, the register, then zero.
fn gs_reg(c: &mut Ctx, q: u32, reg: u32, lo: u32, hi: u32) {
    c.set_word(q, lo);
    c.set_word(q + 4, hi);
    c.set_word(q + 8, reg);
    c.set_word(q + 12, 0);
}

pub fn yi_clut_alloc_init(c: &mut Ctx, mode: i32) {
    match mode {
        2 => {
            c.set_int(g_YiClutAllocNext, 0xB4000);
            c.set_int(g_YiClutAllocBase, 0xB4000);
            c.set_word(g_YiClutAllocSplit, 0x20);
        }
        3 => {
            c.set_int(g_YiClutAllocNext, 0x18000);
            c.set_int(g_YiClutAllocBase, 0x18000);
            c.set_word(g_YiClutAllocSplit, 0x20);
        }
        4 => {
            c.set_int(g_YiClutAllocNext, 0x82000);
            c.set_int(g_YiClutAllocBase, 0x82000);
            c.set_word(g_YiClutAllocSplit, 0x10);
        }
        _ => {}
    }
    c.set_int(g_YiClutAllocCount, 0);
    c.set_word(g_YiClutAllocSub, 0);
}

pub fn yi_clut_alloc_get256idx(c: &mut Ctx) -> i32 {
    c.int(g_YiClutAllocCount)
}

/// next CLUT address in VRAM words / 64; q3.h declares the slot counter g_YiClutAllocCount as int, it is compared unsigned
pub fn yi_clut_alloc_get256(c: &mut Ctx, mode: i32) -> i32 {
    if (c.int(g_YiClutAllocCount) as u32) >= 0x48 {
        panic!("yiClutAlloc_get256: BREAK");
    }
    // The C code leaves the table unset for the other modes.
    let ofs: u32 = if mode == 2 {
        g_YiClutOffsetsMode2
    } else if (2..5).contains(&mode) {
        g_YiClutOffsetsMode34
    } else {
        0
    };
    if (c.int(g_YiClutAllocCount) as u32) == c.word(g_YiClutAllocSplit) {
        c.set_int(g_YiClutAllocNext, 0xB8000);
    }
    let addr: u32;
    if (c.int(g_YiClutAllocCount) as u32) < c.word(g_YiClutAllocSplit) {
        let sub = c.word(g_YiClutAllocSub);
        c.set_word(g_YiClutAllocSub, sub.wrapping_add(1));
        let next = c.int(g_YiClutAllocNext) as u32;
        addr = next.wrapping_add(c.word(ofs.wrapping_add(sub.wrapping_mul(4))));
        if c.word(g_YiClutAllocSub) >= 4 {
            c.set_word(g_YiClutAllocSub, 0);
            let next = c.int(g_YiClutAllocNext);
            c.set_int(g_YiClutAllocNext, next.wrapping_add(0x800));
        }
    } else {
        let next = c.int(g_YiClutAllocNext);
        addr = next as u32;
        c.set_int(g_YiClutAllocNext, next.wrapping_add(0x100));
    }
    let count = c.int(g_YiClutAllocCount);
    c.set_int(g_YiClutAllocCount, count.wrapping_add(1));
    (addr as i32) / 64
}

pub fn yi_clut_alloc_readback_all(c: &mut Ctx, dst: u32, count: i32, mode: i32) {
    with_stack(c, 0x70, |c, tag| {
        let mut dst = dst;
        let (mut addr, tbl) = transfer_setup(c, mode);
        let mut sub: i32 = 0;
        let mut i: i32 = 0;
        while i < count {
            if (i as u32) == c.word(g_YiClutAllocSplit) {
                addr = 0xB8000;
            }
            if (i as u32) < c.word(g_YiClutAllocSplit) {
                let t = c.word(tbl.wrapping_add((sub as u32).wrapping_mul(4)));
                sub += 1;
                def_store(c, tag, block_of(addr, t));
                flush_and_sync(c);
                call::<i32>(c, F_sceGsExecStoreImage, &[tag.into(), dst.into()]);
                if sub >= 4 {
                    sub = 0;
                    addr = addr.wrapping_add(0x800);
                }
            } else {
                def_store(c, tag, (addr / 64) as i16);
                addr = addr.wrapping_add(0x100);
                flush_and_sync(c);
                call::<i32>(c, F_sceGsExecStoreImage, &[tag.into(), dst.into()]);
            }
            dst = dst.wrapping_add(0x400);
            i += 1;
        }
    });
}

/// Falls off the end: on the PS2 the result is whatever $v0 holds, which is the result of the last store.
pub fn yi_clut_alloc_readback_all_to_packet(c: &mut Ctx, o: u32, count: i32, mode: i32) -> i32 {
    with_stack(c, 0x70, |c, tag| {
        let (mut addr, tbl) = transfer_setup(c, mode);
        let mut sub: i32 = 0;
        let mut last: i32 = c.u32(2) as i32;
        let mut i: i32 = 0;
        while i < count {
            if (i as u32) == c.word(g_YiClutAllocSplit) {
                addr = 0xB8000;
            }
            if (i as u32) < c.word(g_YiClutAllocSplit) {
                let t = c.word(tbl.wrapping_add((sub as u32).wrapping_mul(4)));
                sub += 1;
                def_store(c, tag, block_of(addr, t));
                flush_and_sync(c);
                last = call::<i32>(c, F_sceGsExecStoreImage, &[tag.into(), source_colors(o, i).into()]);
                if sub >= 4 {
                    sub = 0;
                    addr = addr.wrapping_add(0x800);
                }
            } else {
                def_store(c, tag, (addr / 64) as i16);
                addr = addr.wrapping_add(0x100);
                flush_and_sync(c);
                last = call::<i32>(c, F_sceGsExecStoreImage, &[tag.into(), source_colors(o, i).into()]);
            }
            i += 1;
        }
        last
    })
}

pub fn yi_clut_alloc_upload_all(c: &mut Ctx, dst: u32, count: i32, mode: i32) {
    with_stack(c, 0x60, |c, tag| {
        let mut dst = dst;
        let (mut addr, tbl) = transfer_setup(c, mode);
        let mut sub: i32 = 0;
        let mut i: i32 = 0;
        while i < count {
            if (i as u32) == c.word(g_YiClutAllocSplit) {
                addr = 0xB8000;
            }
            if (i as u32) < c.word(g_YiClutAllocSplit) {
                let t = c.word(tbl.wrapping_add((sub as u32).wrapping_mul(4)));
                sub += 1;
                def_load(c, tag, block_of(addr, t));
                flush_and_sync(c);
                call::<i32>(c, F_sceGsExecLoadImage, &[tag.into(), dst.into()]);
                if sub >= 4 {
                    sub = 0;
                    addr = addr.wrapping_add(0x800);
                }
            } else {
                def_load(c, tag, (addr / 64) as i16);
                addr = addr.wrapping_add(0x100);
                flush_and_sync(c);
                call::<i32>(c, F_sceGsExecLoadImage, &[tag.into(), dst.into()]);
            }
            dst = dst.wrapping_add(0x400);
            i += 1;
        }
    });
}

/// Builds the GS packet that uploads the 72 palette rows (into `packet`, then copies it to `copy`).
pub fn yi_clut_alloc_makepacket(c: &mut Ctx, ctx: u32, src: u32, count: i32, _mode: u32) {
    let o = ctx;
    let mut src = src;
    let (mut addr, tbl) = match c.word(o + clut_alloc::MODE) {
        2 => {
            c.set_word(g_YiClutAllocSplit, 0x20);
            (0xB4000u32, g_YiClutOffsetsMode2)
        }
        3 => {
            c.set_word(g_YiClutAllocSplit, 0x20);
            (0x18000, g_YiClutOffsetsMode34)
        }
        4 => {
            c.set_word(g_YiClutAllocSplit, 0x10);
            (0x82000, g_YiClutOffsetsMode34)
        }
        _ => (0xB4000, g_YiClutOffsetsMode2),
    };

    let p = o + clut_alloc::TAG;
    c.set_word(p, 0);
    c.set_word(p + 4, 0);
    c.set_word(p + 8, 0);
    c.set_word(p + 12, (count as u32).wrapping_mul(0x46) | 0x5100_0000);

    let mut sub: u32 = 0;
    for i in 0..0x48u32 {
        if i == c.word(g_YiClutAllocSplit) {
            addr = 0xB8000;
        }
        let mut qp = o + clut_alloc::REC + i * render_work::PALETTE_ROW_SIZE;
        c.set_word(qp, 4);
        c.set_word(qp + 4, 0x1003_0000);
        c.set_word(qp + 8, 0xE);
        c.set_word(qp + 12, 0);
        qp += 16;
        if i < c.word(g_YiClutAllocSplit) {
            let t = c.word(tbl.wrapping_add(sub.wrapping_mul(4)));
            sub += 1;
            let v: u64 = (((addr >> 6).wrapping_add(t >> 6)) as u64) << 32 | (1u64 << 48);
            gs_reg(c, qp, GS_BITBLTBUF, v as u32, (v >> 32) as u32);
            qp += 16;
            if sub >= 4 {
                sub = 0;
                addr = addr.wrapping_add(0x800);
            }
        } else {
            let v: u64 = ((addr >> 6) as u64) << 32 | (1u64 << 48);
            gs_reg(c, qp, GS_BITBLTBUF, v as u32, (v >> 32) as u32);
            qp += 16;
            addr = addr.wrapping_add(0x100);
        }
        gs_reg(c, qp, GS_TRXPOS, 0, 0);
        qp += 16;
        gs_reg(c, qp, GS_TRXREG, 0x10, 0x10);
        qp += 16;
        gs_reg(c, qp, GS_TRXDIR, 0, 0);
        qp += 16;
        c.set_word(qp, 0x8040);
        c.set_word(qp + 4, 0x0800_0000);
        c.set_word(qp + 8, 0);
        c.set_word(qp + 12, 0);
        qp += 16;
        if src != 0 {
            for _j in 0..64 {
                copy_quad(c, qp, src);
                src += 16;
                qp += 16;
            }
        }
    }
    c.set_word(o + clut_alloc::PACKET_QWC, (count as u32).wrapping_mul(0x46).wrapping_add(1));
    // o->copy = o->packet
    let mut k = 0u32;
    while k < clut_alloc::PACKET_SIZE {
        let v = c.long(o + k);
        c.set_long(o + clut_alloc::COPY + k, v);
        k += 8;
    }
    let qwc = c.word(o + clut_alloc::PACKET_QWC);
    c.set_word(o + clut_alloc::COPY_QWC, qwc);
}

pub fn yi_clut_alloc_copy256(c: &mut Ctx, o: u32, src: u32, idx: i32) {
    let d = source_colors(o, idx);
    for i in 0..64u32 {
        copy_quad(c, d + i * 16, src + i * 16);
    }
}

pub fn yi_clut_alloc_copy16(c: &mut Ctx, o: u32, src: u32, idx: i32, sub: i32) {
    let quad = (sub / 2) * 8 + (sub % 2) * 2;
    let mut d = source_colors(o, idx).wrapping_add((quad as u32).wrapping_mul(16));
    let mut src = src;
    copy_quad(c, d, src);
    src += 16;
    d += 16;
    copy_quad(c, d, src);
    src += 16;
    d += 48;
    copy_quad(c, d, src);
    src += 16;
    d += 16;
    copy_quad(c, d, src);
}

game! {
    F_yiClutAlloc_init => yi_clut_alloc_init(i32);
    F_yiClutAlloc_get256idx => yi_clut_alloc_get256idx() -> i32;
    F_yiClutAlloc_get256 => yi_clut_alloc_get256(i32) -> i32;
    F_yiClutAlloc_ReadbackAll => yi_clut_alloc_readback_all(u32, i32, i32);
    F_yiClutAlloc_ReadbackAllToPacket => yi_clut_alloc_readback_all_to_packet(u32, i32, i32) -> i32;
    F_yiClutAlloc_UploadAll => yi_clut_alloc_upload_all(u32, i32, i32);
    F_yiClutAlloc_makepacket => yi_clut_alloc_makepacket(u32, u32, i32, u32);
    F_yiClutAlloc_copy256 => yi_clut_alloc_copy256(u32, u32, i32);
    F_yiClutAlloc_copy16 => yi_clut_alloc_copy16(u32, u32, i32, i32);
}
