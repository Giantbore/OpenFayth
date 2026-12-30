//! Debug memory manager of the game: heap blocks with 16-byte headers, debug name table, block moves and usage statistics.
use crate::prelude::*;

/// Debug name table: 0x20 bytes per block, indexed by the name index stored in the block info.
const MEM_DEBUG_NAME_TABLE: u32 = 0x05FB_0000;
/// Size of one `R0Heap`.
const HEAP_SIZE: u32 = 0x18;
/// Size of a block header (`R0Blk`, `MemBlk`).
const HDR: u32 = 0x10;

/// Fields of `R0Heap`.
mod heap {
    pub const B00: u32 = 0x00;
    pub const FLAG01: u32 = 0x01;
    pub const ID: u32 = 0x04;
    pub const P08: u32 = 0x08;
    pub const FIRST: u32 = 0x0c;
    pub const LAST: u32 = 0x10;
    pub const FREE_MIN: u32 = 0x14;
}

/// Fields of `R0Blk` / `MemBlk`. `flags` holds kind (bits 0-3), pc (4-25), chk (26), heap id (27-28), top (29-31).
/// `info` holds the sum (bits 0-15, `MemBlk::sum`), the name index (16-26) and the sub kind (27-31).
mod mcb {
    pub const END: u32 = 0x00;
    pub const NEXT: u32 = 0x04;
    pub const SUM: u32 = 0x08;
    pub const INFO: u32 = 0x08;
    pub const FLAGS: u32 = 0x0c;
}

fn heap_at(id: u32) -> u32 {
    g_SgMemHeaps + id.wrapping_mul(HEAP_SIZE)
}

pub fn sg_mem_clear_str_all(c: &mut Ctx) {
    if c.i8(ffx_debugmode) != 0 {
        let mut p = MEM_DEBUG_NAME_TABLE + 0x7ff * 0x20;
        let mut i: i32 = 0x7ff;
        while i >= 0 {
            c.set_u8(p, 0);
            p = p.wrapping_sub(0x20);
            i -= 1;
        }
    }
}

pub fn sg_mem_clear_str(c: &mut Ctx, p: u32) {
    let hdr = p.wrapping_sub(HDR);
    if c.i8(ffx_debugmode) != 0 && p != 0 {
        let w8 = c.word(hdr + mcb::INFO);
        if (w8 & 0x07ff_0000) != 0 {
            c.set_u8(MEM_DEBUG_NAME_TABLE + ((w8 >> 11) & 0xffe0), 0);
            let info = c.word(hdr + mcb::INFO);
            c.set_word(hdr + mcb::INFO, info & 0xf800_ffff);
        }
    }
}

pub fn sg_mem_get_str(c: &mut Ctx, p: u32) -> u32 {
    let b = p.wrapping_sub(HDR);
    if c.i8(ffx_debugmode) == 0 {
        return g_SgMemEmptyName;
    }
    if p == 0 {
        return g_SgMemEmptyName;
    }
    let v = c.word(b + mcb::INFO);
    if (v & 0x07ff_0000) == 0 {
        return g_SgMemEmptyName;
    }
    let off = (v >> 11) & 0xffe0;
    off | MEM_DEBUG_NAME_TABLE
}

pub fn sg_mem_set_check(c: &mut Ctx, v: u8) {
    c.set_u8(g_SgMemCheck, v);
}

pub fn sg_mem_set_fast(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgMemFast, v as u8);
}

pub fn sg_mem_setup(c: &mut Ctx) {
    c.set_int(g_SgMemAlignMask, 0);
    c.set_u8(heap_at(0) + heap::FLAG01, 0);
    c.set_u8(heap_at(1) + heap::FLAG01, 0);
    sg_mem_set_check(c, 1);
    sg_mem_set_fast(c, 0);
    if c.i8(ffx_debugmode) != 0 {
        call::<()>(c, F_Sg_MemInit, &[0i32.into(), 0x00A0_0000u32.into(), 0x01B0_0000u32.into()]);
        call::<()>(c, F_Sg_MemInit, &[1i32.into(), 0x0300_0000u32.into(), 0x05D0_0000u32.into()]);
        sg_mem_clear_str_all(c);
    } else {
        call::<()>(c, F_Sg_MemInit, &[0i32.into(), 0x00A0_0000u32.into(), 0x01B0_0000u32.into()]);
    }
    let first = c.word(heap_at(0) + heap::FIRST);
    sg_mem_set_move_heap_start_addr(c, first);
}

pub fn sg_mem_get_size(c: &mut Ctx, p: u32) -> i32 {
    if p == 0 {
        return 0;
    }
    let end = c.word(p.wrapping_sub(HDR) + mcb::END);
    end.wrapping_sub(p) as i32
}

pub fn sg_mem_fill(c: &mut Ctx, b: u32, v: u32) {
    let mut n = (c.word(b + mcb::END).wrapping_sub(b).wrapping_sub(HDR) >> 4) as i32;
    let mut q = b.wrapping_add(HDR);
    while n != 0 {
        n = n.wrapping_sub(1);
        c.set_word(q + 12, v);
        c.set_word(q + 8, v);
        c.set_word(q + 4, v);
        c.set_word(q, v);
        q = q.wrapping_add(16);
    }
}

pub fn sg_mem_set_error_ignore(c: &mut Ctx, v: i32) {
    c.set_int(g_SgMemErrorIgnore, v);
}

pub fn ch_mem_relink_back(c: &mut Ctx, h: u32) {
    let mut b = c.word(h + heap::FIRST);
    while (c.word(b + mcb::FLAGS) & 0xf) != 0xf {
        while (c.word(b + mcb::FLAGS) & 0xf) == 0 && (c.word(c.word(b + mcb::END) + mcb::FLAGS) & 0xf) == 0 {
            let e = c.word(b + mcb::END);
            let ee = c.word(e + mcb::END);
            c.set_word(b + mcb::END, ee);
        }
        let e = c.word(b + mcb::END);
        c.set_word(e + mcb::NEXT, b);
        b = c.word(b + mcb::END);
    }
    c.set_u8(h + heap::B00, 0);
}

pub fn sg_mem_relink_heap0(c: &mut Ctx) {
    ch_mem_relink_back(c, heap_at(0));
}

pub fn sg_mem_set_rt_addr(c: &mut Ctx, a: i32) {
    c.set_int(g_SgMemRtAddr, (a.wrapping_sub(8) >> 2) & 0x7f_ffff);
}

pub fn sg_mem_check_mcb(c: &mut Ctx, b: u32) -> i32 {
    let flags = c.word(b + mcb::FLAGS);
    let h = heap_at((flags >> 27) & 3);
    let first = c.word(h + heap::FIRST);
    let last = c.word(h + heap::LAST);
    if (b as i32) < (first as i32) {
        return -1;
    }
    if (last as i32) < (b as i32) {
        return -2;
    }
    let end = c.word(b + mcb::END);
    if (end as i32) < (first as i32) && (flags & 0xf) != 0xf {
        return -3;
    }
    if (last as i32) < (end as i32) {
        return -4;
    }
    let next = c.word(b + mcb::NEXT);
    if (next as i32) < (first as i32) && next != 0 {
        return -5;
    }
    if (last as i32) < (next as i32) {
        return -6;
    }
    0
}

pub fn sg_mem_check_ptr(c: &mut Ctx, p: u32) -> i32 {
    let h = heap_at(0);
    if p == 0 {
        return 0;
    }
    let first = c.word(h + heap::FIRST);
    if (p as i32) < (first as i32) {
        return -10;
    }
    let last = c.word(h + heap::LAST);
    if (last as i32) < (p as i32) {
        return -20;
    }
    sg_mem_check_mcb(c, p.wrapping_sub(HDR))
}

pub fn _sg_mem_check_mcberr(c: &mut Ctx, b: u32) {
    let v = sg_mem_check_mcb(c, b);
    if v != 0 {
        call::<()>(c, F_yiAssert, &[0i32.into(), g_SgMemCheckMcbAssertName.into(), g_SgMemMcbBrokenFmt.into(), v.into()]);
    }
}

pub fn sg_mem_err_mcb(c: &mut Ctx, blk: u32, _msg: u32, _value: i32) {
    sg_mem_dump_mcb(c, blk, 0);
    let flags = c.word(blk + mcb::FLAGS);
    _sg_mem_dump(c, heap_at((flags >> 27) & 3));
}

pub fn sg_mem_get_sum(c: &mut Ctx, b: u32) -> u16 {
    let mut n = (c.word(b + mcb::END).wrapping_sub(b).wrapping_sub(HDR) >> 1) as i32;
    let mut q = b.wrapping_add(HDR);
    let mut sum: u16 = 0;
    while n != 0 {
        n = n.wrapping_sub(1);
        let v = c.u16(q);
        sum = sum.wrapping_add(v);
        q = q.wrapping_add(2);
    }
    sum
}

pub fn sg_mem_check_heap(c: &mut Ctx, h: u32, _b: u32, _marker: i32) {
    let mut blk = c.word(h + heap::FIRST);
    if c.i8(h + heap::FLAG01) != 0 && blk != 0 {
        loop {
            if (c.word(blk + mcb::FLAGS) & 0x0400_0000) != 0 {
                let sum = sg_mem_get_sum(c, blk);
                if c.u16(blk + mcb::SUM) != sum {
                    sg_mem_dump_mcb(c, blk, 0);
                    call::<()>(c, F_Ch_FunctionHistoryDump, &[]);
                    let hid = (c.word(blk + mcb::FLAGS) >> 27) & 3;
                    _sg_mem_dump(c, heap_at(hid));
                    sg_mem_dump_mcb(c, blk, 0);
                    call::<()>(c, F_yiAssert, &[0i32.into(), g_SgMemCheckHeapAssertName.into(), g_SgMemChecksumErrorMsg.into()]);
                }
            }
            let end = c.word(blk + mcb::END);
            if end != 0 {
                let bad = sg_mem_check_mcb(c, end);
                if bad != 0 {
                    sg_mem_dump_mcb(c, blk, 0);
                    call::<()>(c, F_Ch_FunctionHistoryDump, &[]);
                    let hid = (c.word(blk + mcb::FLAGS) >> 27) & 3;
                    _sg_mem_dump(c, heap_at(hid));
                    sg_mem_dump_mcb(c, blk, 0);
                    call::<()>(c, F_yiAssert, &[0i32.into(), g_SgMemCheckHeapAssertName.into(), g_SgMemBrokenMsg.into()]);
                }
            }
            blk = c.word(blk + mcb::END);
            if blk == 0 {
                break;
            }
        }
    }
}

pub fn sg_mem_check(c: &mut Ctx, a: i32, b: u32, marker: i32) {
    let h = heap_at(a as u32);
    sg_mem_check_heap(c, h, b, marker);
}

pub fn func_0011c340(_c: &mut Ctx) {}

pub fn sg_mem_set_align(c: &mut Ctx, a: i32) {
    c.set_int(g_SgMemAlignMask, a.wrapping_sub(1));
}

pub fn sg_mem_realloc(c: &mut Ctx, a: i32, _b: i32, ptr: u32, d: i32) -> u32 {
    if ptr == 0 {
        return call::<u32>(c, F_Sg_MemGet, &[0i32.into(), a.into(), 0xEi32.into(), d.into(), 0u32.into()]);
    }
    let hdr = ptr.wrapping_sub(HDR);
    let d = d.wrapping_add(15);
    let aligned_sz = (d as u32) & 0xffff_fff0;
    _sg_mem_check_mcberr(c, hdr);
    let end = c.word(hdr + mcb::END);
    let cur_sz = end.wrapping_sub(hdr).wrapping_sub(HDR);
    if cur_sz == aligned_sz {
        return ptr;
    }
    if aligned_sz < cur_sz {
        let idx = (c.word(hdr + mcb::FLAGS) >> 27) & 3;
        let split = hdr.wrapping_add(aligned_sz.wrapping_add(HDR));
        sg_mem_create_free(c, idx as i32, split, hdr, end);
        return ptr;
    }
    let kind = (c.word(hdr + mcb::FLAGS) & 0xf) as i32;
    let new_ptr = call::<u32>(c, F_Sg_MemGet, &[0i32.into(), a.into(), kind.into(), (aligned_sz as i32).into(), 0u32.into()]);
    call::<u32>(c, F_memcpy, &[new_ptr.into(), ptr.into(), (cur_sz as i32).into()]);
    let kind2 = (c.word(hdr + mcb::FLAGS) & 0xf) as i32;
    sg_mem_free(c, ptr, kind2);
    new_ptr
}

pub fn sg_mem_set_sum_check(c: &mut Ctx, p: u32, f: i32) {
    let b = p.wrapping_sub(HDR);
    let bit = ((f & 1) as u32) << 26;
    let flags = c.word(b + mcb::FLAGS);
    c.set_word(b + mcb::FLAGS, (flags & !0x0400_0000) | bit);
    if f != 0 {
        let sum = sg_mem_get_sum(c, b);
        c.set_u16(b + mcb::SUM, sum);
    }
}

pub fn sg_mem_set_free(c: &mut Ctx, b: u32) {
    let heap_id = (c.word(b + mcb::FLAGS) >> 27) & 3;
    let h = heap_at(heap_id);
    // kind, pc, chk and top are cleared, the heap id is kept.
    let flags = c.word(b + mcb::FLAGS);
    c.set_word(b + mcb::FLAGS, flags & 0x1800_0000);
    // sub kind, name index and sum are cleared: the whole info word.
    c.set_word(b + mcb::INFO, 0);
    let free_min = c.word(h + heap::FREE_MIN);
    if b < free_min {
        c.set_word(h + heap::FREE_MIN, b);
    }
    c.set_u8(h + heap::B00, 1);
}

pub fn sg_mem_merge_free(c: &mut Ctx, b: u32) -> u32 {
    let mut b = b;
    if (c.word(b + mcb::FLAGS) & 0xf) != 0 {
        return b;
    }
    while (c.word(c.word(b + mcb::NEXT) + mcb::FLAGS) & 0xf) == 0 {
        b = c.word(b + mcb::NEXT);
    }
    while (c.word(b + mcb::FLAGS) & 0xf) == 0 && (c.word(c.word(b + mcb::END) + mcb::FLAGS) & 0xf) == 0 {
        let e = c.word(b + mcb::END);
        let ee = c.word(e + mcb::END);
        c.set_word(b + mcb::END, ee);
    }
    let e = c.word(b + mcb::END);
    c.set_word(e + mcb::NEXT, b);
    b
}

pub fn sg_mem_create_free(c: &mut Ctx, idx: i32, arg1: u32, arg2: u32, arg3: u32) {
    let b = arg1;
    let prev = arg2;
    let next = arg3;
    let h = heap_at(idx as u32);
    call::<u32>(c, F_memset, &[b.into(), 0i32.into(), 0x10i32.into()]);
    let flags = c.word(b + mcb::FLAGS);
    c.set_word(b + mcb::FLAGS, (flags & !0x1800_0000) | (((idx as u32) & 3) << 27));
    c.set_word(b + mcb::END, next);
    c.set_word(b + mcb::NEXT, prev);
    c.set_word(prev + mcb::END, b);
    let e = c.word(b + mcb::END);
    c.set_word(e + mcb::NEXT, b);
    sg_mem_set_free(c, arg1);
    sg_mem_merge_free(c, arg1);
    c.set_u8(h + heap::B00, 0);
}

pub fn sg_mem_is_free(c: &mut Ctx, p: u32) -> i32 {
    if p == 0 {
        return 0;
    }
    ((c.word(p.wrapping_sub(HDR) + mcb::FLAGS) & 0xf) == 0) as i32
}

pub fn sg_mem_free(c: &mut Ctx, a: u32, kind: i32) {
    let blk = a.wrapping_sub(HDR);
    if a != 0 {
        if (c.word(blk + mcb::FLAGS) & 0xf) == 0 {
            sg_mem_err_mcb(c, blk, g_SgMemAlreadyFreeMsg, 0);
        }
        let f = (c.word(blk + mcb::FLAGS) & 0xf) as i32;
        if f != kind && f != 0xe && kind != -1 {
            sg_mem_err_mcb(c, blk, g_SgMemOwnerDiffersMsg, 0);
        }
        sg_mem_clear_str(c, a);
        sg_mem_set_free(c, blk);
    }
}

pub fn sg_mem_dump_file(c: &mut Ctx, p: u32, a: i32) {
    if c.i8(ffx_debugmode) != 0 {
        let end = c.word(p.wrapping_sub(HDR) + mcb::END);
        call::<()>(c, F_Sg_PcWrite, &[p.into(), (end.wrapping_sub(p) as i32).into(), a.into()]);
    }
}

pub fn sg_mem_dump_mcb(c: &mut Ctx, h: u32, _idx: i32) {
    let k = c.word(h + mcb::FLAGS) & 0xf;
    if k != 0 && k != 0xf {
        let _ = sg_mem_get_str(c, h + HDR);
    }
}

pub fn _sg_mem_dump(c: &mut Ctx, h: u32) {
    let mut block = c.word(h + heap::FIRST);
    if c.i8(h + heap::B00) != 0 {
        ch_mem_relink_back(c, h);
    }
    let mut index: i32 = 0;
    if block != 0 {
        loop {
            let size = c.word(block + mcb::END).wrapping_sub(block).wrapping_sub(HDR);
            if size >= 0x40 || (c.word(block + mcb::FLAGS) & 0xf) != 0 {
                sg_mem_dump_mcb(c, block, index);
            }
            block = c.word(block + mcb::END);
            index = index.wrapping_add(1);
            if block == 0 {
                break;
            }
        }
    }
}

pub fn sg_mem_dump(c: &mut Ctx, a: i32) {
    match a {
        1 => _sg_mem_dump(c, heap_at(1)),
        2 => _sg_mem_dump(c, heap_at(2)),
        _ => _sg_mem_dump(c, heap_at(0)),
    }
    call::<()>(c, F_Cache_Dump, &[g_SgMemCacheDumpTitle.into()]);
}

pub fn sg_mem_cache_serch_free(c: &mut Ctx, mem: u32) -> u32 {
    let blk = mem.wrapping_sub(HDR);
    let mut p = c.word(g_SgMemHeap0Last);
    while p != blk {
        if (c.word(p + mcb::FLAGS) & 0xf) == 0 {
            let ps = c.word(p + mcb::END).wrapping_sub(p).wrapping_sub(HDR);
            let bs = c.word(blk + mcb::END).wrapping_sub(blk).wrapping_sub(HDR);
            if bs < ps {
                return p + HDR;
            }
        }
        p = c.word(p + mcb::NEXT);
    }
    0
}

pub fn sg_mem_cache_slide_next_free(c: &mut Ctx, mem: u32) -> u32 {
    let hdr = mem.wrapping_sub(HDR);
    let nxt = c.word(hdr + mcb::END);
    if (c.word(nxt + mcb::FLAGS) & 0xf) != 0 {
        return mem;
    }
    let after = c.word(nxt + mcb::END);
    let n = nxt.wrapping_sub(hdr) as i32;
    let dst = after.wrapping_sub((n.wrapping_sub(0x10)) as u32).wrapping_sub(HDR);
    call::<u32>(c, F_memmove, &[dst.into(), hdr.into(), n.into()]);
    c.set_word(dst + mcb::END, after);
    c.set_word(dst + mcb::NEXT, hdr);
    c.set_word(hdr + mcb::END, dst);
    c.set_word(after + mcb::NEXT, dst);
    let prev = c.word(hdr + mcb::NEXT);
    if (c.word(prev + mcb::FLAGS) & 0xf) == 0 {
        let e = c.word(hdr + mcb::END);
        c.set_word(prev + mcb::END, e);
    } else {
        sg_mem_set_free(c, hdr);
    }
    dst + HDR
}

pub fn sg_mem_cache_move_to_free(c: &mut Ctx, a: u32, b: u32) -> u32 {
    let mut a = a;
    let ha = a.wrapping_sub(HDR);
    let hb = b.wrapping_sub(HDR);
    let nb = c.word(hb + mcb::END).wrapping_sub(hb) as i32;
    let delta = (c.word(ha + mcb::END).wrapping_sub(ha) as i32).wrapping_sub(nb).wrapping_sub(0x10);
    a = a.wrapping_add(delta as u32);
    call::<u32>(c, F_memmove, &[a.into(), hb.into(), nb.into()]);
    sg_mem_set_free(c, hb);
    let ea = c.word(ha + mcb::END);
    c.set_word(a + mcb::END, ea);
    let e = c.word(ha + mcb::END);
    c.set_word(e + mcb::NEXT, a);
    c.set_word(ha + mcb::END, a);
    c.set_word(a + mcb::NEXT, ha);
    a + HDR
}

pub fn sg_mem_set_move_heap_start_addr(c: &mut Ctx, p: u32) {
    if p != 0 {
        c.set_word(g_SgMemMoveCur, p.wrapping_sub(HDR));
    } else {
        let start = c.word(g_SgMemMoveHeapStart);
        c.set_word(g_SgMemMoveCur, start);
    }
}

/// Move into an earlier free block or grow into the preceding free space.
pub fn sg_mem_move_work(c: &mut Ctx, ptr: u32, moved_bytes: u32) -> i32 {
    let orig = c.word(ptr);
    let mut cur = c.word(g_SgMemMoveCur);
    if orig == 0 {
        return 0;
    }
    let blk = orig.wrapping_sub(HDR);
    let end = c.word(blk + mcb::END);
    let sz = end.wrapping_sub(blk);
    let data_sz = sz.wrapping_sub(HDR);
    while (c.word(cur + mcb::FLAGS) & 0xf) != 0xf && (cur as i32) < (c.word(blk + mcb::NEXT) as i32) {
        let next = c.word(cur + mcb::END);
        if (c.word(cur + mcb::FLAGS) & 0xf) == 0 && next.wrapping_sub(cur).wrapping_sub(HDR) > data_sz {
            let end_blk = next;
            let prev_blk = c.word(cur + mcb::NEXT);
            call::<u32>(c, F_memmove, &[cur.into(), blk.into(), (data_sz.wrapping_add(HDR) as i32).into()]);
            c.set_word(ptr, cur + HDR);
            sg_mem_set_free(c, blk);
            c.set_word(cur + mcb::NEXT, prev_blk);
            let new_end = cur.wrapping_add(data_sz.wrapping_add(HDR));
            c.set_word(cur + mcb::END, new_end);
            sg_mem_create_free(c, 0, new_end, cur, end_blk);
            sg_mem_merge_free(c, blk);
            let ret = c.word(ptr).wrapping_sub(orig) as i32;
            if moved_bytes != 0 {
                let m = c.int(moved_bytes);
                c.set_int(moved_bytes, m.wrapping_add(data_sz as i32));
            }
            return ret;
        }
        cur = next;
    }
    let bnext = c.word(blk + mcb::NEXT);
    if (c.word(bnext + mcb::FLAGS) & 0xf) != 0 {
        return 0;
    }
    let blk_sz = data_sz.wrapping_add(HDR) as i32;
    cur = sg_mem_merge_free(c, bnext);
    let end_blk = c.word(blk + mcb::END);
    let prev_blk = c.word(cur + mcb::NEXT);
    call::<u32>(c, F_memmove, &[cur.into(), blk.into(), blk_sz.into()]);
    let ne = cur.wrapping_add(blk_sz as u32);
    c.set_word(ptr, cur + HDR);
    c.set_word(cur + mcb::NEXT, prev_blk);
    c.set_word(cur + mcb::END, ne);
    sg_mem_create_free(c, 0, ne, cur, end_blk);
    let ret = c.word(ptr).wrapping_sub(orig) as i32;
    if moved_bytes != 0 {
        let m = c.int(moved_bytes);
        c.set_int(moved_bytes, m.wrapping_add(data_sz as i32));
    }
    ret
}

pub fn sg_mem_set_type(c: &mut Ctx, payload: u32, sub_kind: i32) {
    let h = payload.wrapping_sub(HDR);
    let info = c.word(h + mcb::INFO);
    c.set_word(h + mcb::INFO, (info & 0x07ff_ffff) | ((sub_kind as u32) << 27));
}

pub fn sg_mem_set_heap_tag(c: &mut Ctx, p: u32, v: i32) {
    let h = p.wrapping_sub(HDR);
    let f = c.int(h + mcb::FLAGS);
    c.set_int(h + mcb::FLAGS, (f & !0xf) | (v.wrapping_add(1) & 0xf));
}

pub fn sg_mem_usage(c: &mut Ctx, tab: u32) -> u32 {
    let mut b = c.word(heap_at(0) + heap::FIRST);
    let mut kind: i32 = 0;
    sg_mem_check(c, 0, g_SgMemUsageSrcPath, 0x42f);
    let mut i: i32 = 8;
    while i >= 0 {
        c.set_int(tab + (i as u32) * 4, 0);
        i -= 1;
    }
    while b != 0 {
        match c.word(b + mcb::FLAGS) & 0xf {
            15 => kind = -1,
            0 => kind = 7,
            13 => kind = 3,
            12 => kind = 1,
            7 => match c.word(b + mcb::INFO) >> 27 {
                1 => kind = 4,
                2 => kind = 5,
                3 => kind = 6,
                4 => kind = 8,
                5 => kind = 2,
                0 => kind = 0,
                _ => {}
            },
            1 | 2 | 4 | 9 => kind = 2,
            _ => kind = 0,
        }
        if kind != -1 {
            let slot = tab + (kind as u32) * 4;
            let v = c.int(slot);
            let diff = c.word(b + mcb::END).wrapping_sub(b) as i32;
            c.set_int(slot, v.wrapping_add(diff));
        }
        b = c.word(b + mcb::END);
    }
    c.word(heap_at(0) + heap::P08).wrapping_add(HDR)
}

pub fn sg_mem_get_max_free(c: &mut Ctx, mode: i32) -> i32 {
    let mut h = c.word(g_SgMemMoveHeapStart);
    let mut max: u32 = 0;
    if mode == 1 {
        sg_mem_relink_heap0(c);
    } else if mode == 2 {
        while call::<i32>(c, F_Ch_MemMove_Over, &[]) != 0 {}
        while call::<i32>(c, F_Cache_OverFlow, &[]) == 0 {}
    }
    while h != 0 {
        if (c.word(h + mcb::FLAGS) & 0xf) == 0 {
            let free = c.word(h + mcb::END).wrapping_sub(h).wrapping_sub(HDR);
            if max < free {
                max = free;
            }
        }
        h = c.word(h + mcb::END);
    }
    max as i32
}

pub fn func_0011d228(_c: &mut Ctx) {}

pub fn user_realloc(c: &mut Ctx, a: u32, b: i32, extra: i32) -> u32 {
    sg_mem_realloc(c, 0, extra, a, b)
}

pub fn user_free(c: &mut Ctx, payload: u32, heap_no: i32) {
    sg_mem_free(c, payload, heap_no.wrapping_add(1));
}

game! {
    F_Sg_MemClearStrAll => sg_mem_clear_str_all();
    F_Sg_MemClearStr => sg_mem_clear_str(u32);
    F_Sg_MemGetStr => sg_mem_get_str(u32) -> u32;
    F_Sg_MemSetCheck => sg_mem_set_check(u8);
    F_Sg_MemSetFast => sg_mem_set_fast(i32);
    F_Sg_MemSetup => sg_mem_setup();
    F_Sg_MemGetSize => sg_mem_get_size(u32) -> i32;
    F_Sg_MemFill => sg_mem_fill(u32, u32);
    F_Sg_MemSetErrorIgnore => sg_mem_set_error_ignore(i32);
    F_Ch_MemRelinkBack => ch_mem_relink_back(u32);
    F_Sg_MemRelinkHeap0 => sg_mem_relink_heap0();
    F_Sg_MemSetRtAddr => sg_mem_set_rt_addr(i32);
    F_Sg_MemCheckMCB => sg_mem_check_mcb(u32) -> i32;
    F_Sg_MemCheckPtr => sg_mem_check_ptr(u32) -> i32;
    F__Sg_MemCheckMCBerr => _sg_mem_check_mcberr(u32);
    F_Sg_MemErrMCB => sg_mem_err_mcb(u32, u32, i32);
    F_Sg_MemGetSum => sg_mem_get_sum(u32) -> u16;
    F_Sg_MemCheckHeap => sg_mem_check_heap(u32, u32, i32);
    F_Sg_MemCheck => sg_mem_check(i32, u32, i32);
    F_func_0011C340 => func_0011c340();
    F_Sg_MemSetAlign => sg_mem_set_align(i32);
    F_Sg_MemRealloc => sg_mem_realloc(i32, i32, u32, i32) -> u32;
    F_Sg_MemSetSumCheck => sg_mem_set_sum_check(u32, i32);
    F_Sg_MemSetFree => sg_mem_set_free(u32);
    F_Sg_MemMergeFree => sg_mem_merge_free(u32) -> u32;
    F_Sg_MemCreateFree => sg_mem_create_free(i32, u32, u32, u32);
    F_Sg_MemIsFree => sg_mem_is_free(u32) -> i32;
    F_Sg_MemFree => sg_mem_free(u32, i32);
    F_Sg_MemDumpFile => sg_mem_dump_file(u32, i32);
    F_Sg_MemDumpMCB => sg_mem_dump_mcb(u32, i32);
    F__Sg_MemDump => _sg_mem_dump(u32);
    F_Sg_MemDump => sg_mem_dump(i32);
    F_Sg_MemCache_SerchFree => sg_mem_cache_serch_free(u32) -> u32;
    F_Sg_MemCache_SlideNextFree => sg_mem_cache_slide_next_free(u32) -> u32;
    F_Sg_MemCache_MoveToFree => sg_mem_cache_move_to_free(u32, u32) -> u32;
    F_Sg_MemSetMoveHeapStartAddr => sg_mem_set_move_heap_start_addr(u32);
    F_Sg_MemMoveWork => sg_mem_move_work(u32, u32) -> i32;
    F_Sg_MemSetType => sg_mem_set_type(u32, i32);
    F_Sg_MemSetHeapTag => sg_mem_set_heap_tag(u32, i32);
    F_Sg_MemUsage => sg_mem_usage(u32) -> u32;
    F_Sg_MemGetMaxFree => sg_mem_get_max_free(i32) -> i32;
    F_func_0011D228 => func_0011d228();
    F_user_realloc => user_realloc(u32, i32, i32) -> u32;
    F_user_free => user_free(u32, i32);
}
