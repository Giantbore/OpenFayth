//! Motion groups and sequences of the characters: the sequence list, the motion group table, the sequence
//! interpreter, motion start, and motion names (tu_004).
use crate::prelude::*;

const MOTION_CACHE_ID: i32 = 0x903E7;

mod chr {
    pub const ID: u32 = 0x0;
    pub const ACTIVE: u32 = 0x2;
    pub const FIELD_MODE: u32 = 0x191;
    pub const FLAGS: u32 = 0x1a0;
    pub const PARAM: u32 = 0x1d0;
    pub const ACTIVE_CHANNELS: u32 = 0x758;
    pub const VM: u32 = 0x718;
    pub const BONE_REMAP: u32 = 0x764;
    pub const W7F0: u32 = 0x7f0;
    pub const MOTION_GROUP: u32 = 0x7f4;
    pub const B7F9: u32 = 0x7f9;
    pub const B7FA: u32 = 0x7fa;
    pub const EVENTS: u32 = 0x800;
    pub const FLAGS2: u32 = 0x828;
    pub const SIZE: u32 = 0x840;
}

/// Offsets in `struct ChrVm`, relative to `Chr.vm`.
mod vm {
    pub const HDR: u32 = 0x0;
    pub const RES: u32 = 0x4;
    pub const PC: u32 = 0x8;
    pub const LOOPS_LEFT: u32 = 0x18;
    pub const NEXT_LOOP: u32 = 0x1a;
    pub const PLAYING: u32 = 0x1c;
    pub const WAIT_FRAMES: u32 = 0x1e;
    pub const SEQUENCE: u32 = 0x20;
    pub const RESTART: u32 = 0x24;
    pub const ENDED: u32 = 0x28;
    pub const WAIT_MOTION: u32 = 0x2a;
    pub const SEQ_LEVEL: u32 = 0x2b;
    pub const FIXED_PC: u32 = 0x2c;
    pub const HOKAN_FRAMES: u32 = 0x2e;
    pub const NEXT_HOKAN: u32 = 0x30;
    pub const NO_MOTION: u32 = 0x32;
}

mod seq_rec {
    pub const RES: u32 = 0x0;
    pub const ID: u32 = 0x4;
    pub const LINKED: u32 = 0x6;
    pub const NEXT: u32 = 0x8;
    pub const NEXT_ID: u32 = 0xc;
    pub const GROUP: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
}

mod motion_group {
    pub const DATA: u32 = 0x0;
    pub const KIND: u32 = 0x4;
    pub const ID: u32 = 0x6;
    pub const SUB: u32 = 0x8;
    pub const SIZE: u32 = 0xc;
}

mod rel_top {
    pub const SELF_ADDR: u32 = 0x0;
    pub const COUNT: u32 = 0x4;
    pub const OBJS: u32 = 0xc;
}

mod vm_res {
    pub const H4: u32 = 0x4;
    pub const SEQUENCE_COUNT: u32 = 0x8;
    pub const ENTRIES: u32 = 0xc;
    pub const RECS: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
}

mod vm_hdr {
    pub const ID: u32 = 0x0;
    pub const OFS: u32 = 0x8;
    pub const BASE: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod vm_rec {
    pub const TAB: u32 = 0x8;
    pub const ARG: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod param {
    pub const ID: u32 = 0x0;
    pub const TBL6C: u32 = 0x6c;
    pub const FLAGS_WORD: u32 = 0x70;
    pub const MOTION_NAME: u32 = 0xb8;
    pub const P108: u32 = 0x108;
    pub const P10C: u32 = 0x10c;
    pub const BONE_REMAP_COUNT: u32 = 0x110;
    pub const BONE_REMAPS: u32 = 0x114;
}

mod param_tbl {
    pub const ENTRIES: u32 = 0x10;
}

mod param_tbl_entry {
    pub const ADDRESS: u32 = 0x0;
    pub const COUNT: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

/// `MotionTblOld1`: `entries[i]` holds a count and a pointer.
mod old1 {
    pub const SELF_ADDR: u32 = 0x0;
    pub const ENTRIES: u32 = 0x8;
    pub const ENTRY_SIZE: u32 = 0x8;
    pub const COUNT: u32 = 0x0;
    pub const PTR: u32 = 0x4;
}

/// `MotionTblOld2`: `ptrs[i]` are addresses of ChrBoneRemap.
mod old2 {
    pub const SELF_ADDR: u32 = 0x0;
    pub const COUNT: u32 = 0x4;
    pub const PTRS: u32 = 0x10;
}

mod old_pair {
    pub const ID: u32 = 0x0;
    pub const SEQ: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}

mod bone_remap {
    pub const GROUP: u32 = 0x0;
}

mod fcurve {
    pub const NEXT: u32 = 0x0;
    pub const DATA: u32 = 0x8;
    pub const CURSOR: u32 = 0xc;
}

mod name_cache {
    pub const FILE: u32 = 0x0;
    pub const OCCUPIED: u32 = 0x4;
    pub const COUNT: u32 = 0x8;
    pub const CHARACTER_ID: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod name_file {
    pub const RECORDS: u32 = 0x10;
}

mod name_record {
    pub const ID: u32 = 0x0;
    pub const NAME: u32 = 0x20;
    pub const SIZE: u32 = 0x40;
}

fn group_at(i: u32) -> u32 {
    g_ChrMotionGroups.wrapping_add(i.wrapping_mul(motion_group::SIZE))
}

fn seq_at(i: u32) -> u32 {
    g_ChrSequences.wrapping_add(i.wrapping_mul(seq_rec::SIZE))
}

fn name_cache_at(i: u32) -> u32 {
    g_ChrMotionNameCache.wrapping_add(i.wrapping_mul(name_cache::SIZE))
}

/// Address of field `field` of `chr.vm`.
fn vf(chr: u32, field: u32) -> u32 {
    chr.wrapping_add(chr::VM).wrapping_add(field)
}

/// `g_ChrPool + g_ChrPoolCount`
fn pool_end(c: &Ctx) -> u32 {
    c.word(g_ChrPool).wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(chr::SIZE))
}

fn set_motion_seq(c: &mut Ctx, chr: u32, arg: u32, id: i32, x: i32, y: i32) {
    call::<i32>(c, F_Ch_SetMotionSeq, &[chr.into(), arg.into(), id.into(), x.into(), y.into()]);
}

pub fn ch_seq_link(c: &mut Ctx) {
    let mut prev: u32 = 0;
    c.set_word(g_ChrSequenceHead, 0);
    for i in 0..100u32 {
        let r = seq_at(i);
        c.set_u16(r + seq_rec::LINKED, 0);
        c.set_word(r + seq_rec::NEXT, 0);
    }
    for i in 0..100u32 {
        let rec = seq_at(i);
        if c.word(rec + seq_rec::RES) != 0 && c.i16(rec + seq_rec::LINKED) == 0 {
            if c.word(g_ChrSequenceHead) == 0 {
                c.set_word(g_ChrSequenceHead, rec);
            }
            c.set_word(rec + seq_rec::NEXT_ID, 0);
            if prev != 0 {
                c.set_word(prev + seq_rec::NEXT_ID, rec);
            }
            prev = rec;
            let mut cur = rec;
            for j in 0..100u32 {
                let q = seq_at(j);
                if c.word(q + seq_rec::RES) != 0
                    && c.i16(q + seq_rec::LINKED) == 0
                    && rec != q
                    && c.i16(rec + seq_rec::ID) == c.i16(q + seq_rec::ID)
                {
                    c.set_word(cur + seq_rec::NEXT, q);
                    c.set_u16(q + seq_rec::LINKED, 1);
                    cur = q;
                    c.set_word(q + seq_rec::NEXT, 0);
                }
            }
        }
    }
}

pub fn sg_add_sequence(c: &mut Ctx, src: u32, arg: u32) {
    let mut slot: u32 = 0;
    for i in 0..100u32 {
        let s = seq_at(i);
        if c.word(s + seq_rec::RES) == 0 {
            slot = s;
            let h4 = c.u16(src + vm_res::H4);
            c.set_u16(slot + seq_rec::ID, h4);
            c.set_word(slot + seq_rec::RES, src);
            c.set_word(slot + seq_rec::GROUP, arg);
            break;
        }
    }
    if slot == 0 {
        call::<()>(
            c,
            F_yiAssert,
            &[0i32.into(), g_ChrAssertAddMseqFunc.into(), g_ChrAssertMseqErrMsg.into()],
        );
    }
    ch_seq_link(c);
}

pub fn sg_remove_sequence(c: &mut Ctx, src: u32) {
    let mut slot: u32 = 0;
    for i in 0..100u32 {
        let s = seq_at(i);
        if c.word(s + seq_rec::RES) == src {
            slot = s;
            break;
        }
    }
    if slot != 0 {
        c.set_word(slot + seq_rec::RES, 0);
        ch_seq_link(c);
    }
}

pub fn sg_find_motion_group(c: &mut Ctx, kind: i32, id: i32, sub: i32) -> u32 {
    for i in 0..50u32 {
        let e = group_at(i);
        if c.word(e + motion_group::DATA) != 0
            && c.i16(e + motion_group::KIND) as i32 == kind
            && c.i16(e + motion_group::ID) as i32 == id
            && c.int(e + motion_group::SUB) == sub
        {
            return c.word(e + motion_group::DATA);
        }
    }
    0
}

pub fn sg_remove_motion_group(c: &mut Ctx, w: u32) {
    if w != 0 {
        for i in 0..50u32 {
            let e = group_at(i);
            if c.word(e + motion_group::DATA) == w {
                c.set_word(e + motion_group::DATA, 0);
                break;
            }
        }
    }
}

pub fn sg_relocate_group(c: &mut Ctx, top: u32) {
    let p = top;
    if p != 0 {
        let d = p.wrapping_sub(c.word(p + rel_top::SELF_ADDR)) as i32;
        if d != 0 {
            let objs = c.word(p + rel_top::OBJS).wrapping_add(d as u32);
            c.set_word(p + rel_top::OBJS, objs);
            c.set_word(p + rel_top::SELF_ADDR, p);
            let mut i: i32 = 0;
            while i < c.int(p + rel_top::COUNT) {
                let o = c.word(p + rel_top::OBJS).wrapping_add((i as u32).wrapping_mul(vm_res::SIZE));
                call::<()>(c, F_Ch_RelObjRelocate, &[o.into(), d.into()]);
                i += 1;
            }
        }
    }
}

pub fn sg_add_motion_group(c: &mut Ctx, top: u32, kind: i32, id: i32, sub: i32) {
    let p = top;
    if p != 0 {
        let mut i: i32 = 0;
        while i < 50 {
            let e = group_at(i as u32);
            if c.word(e + motion_group::DATA) == 0 {
                c.set_int(e + motion_group::SUB, sub);
                c.set_u16(e + motion_group::KIND, kind as u16);
                c.set_u16(e + motion_group::ID, id as u16);
                c.set_word(e + motion_group::DATA, p);
                break;
            }
            i += 1;
        }
        if i == 50 {
            call::<()>(
                c,
                F_yiAssert,
                &[0i32.into(), g_ChrAssertAddMgrpFunc.into(), g_ChrAssertMgrpErrMsg.into()],
            );
        }
        sg_relocate_group(c, p);
        let mut j: i32 = 0;
        while j < c.int(p + rel_top::COUNT) {
            let o = c.word(p + rel_top::OBJS).wrapping_add((j as u32).wrapping_mul(vm_res::SIZE));
            sg_add_sequence(c, o, p);
            j += 1;
        }
    }
}

pub fn sg_dispose_motion_group(c: &mut Ctx, mode: i32, b: i32, cc: i32) {
    let p = sg_find_motion_group(c, mode, b, cc);
    if p != 0 {
        let mut i: i32 = 0;
        while i < c.int(p + rel_top::COUNT) {
            let o = c.word(p + rel_top::OBJS).wrapping_add((i as u32).wrapping_mul(vm_res::SIZE));
            sg_remove_sequence(c, o);
            i += 1;
        }
        sg_remove_motion_group(c, p);
        match mode {
            0 => {
                let key = b.wrapping_shl(16) | cc;
                call::<()>(c, F_Cache_Unuse, &[2i32.into(), key.into()]);
            }
            2 => {
                call::<()>(c, F_Cache_Unuse, &[2i32.into(), MOTION_CACHE_ID.into()]);
            }
            _ => {
                call::<()>(c, F_user_free, &[p.into(), 6i32.into()]);
                call::<()>(c, F_Ch_MemMoveSetTrigger, &[]);
            }
        }
        let mut chr = c.word(g_ChrPool);
        loop {
            if chr == pool_end(c) {
                break;
            }
            if c.i8(chr + chr::ACTIVE) != 0 && c.word(chr + chr::MOTION_GROUP) == p {
                ch_motion_set_null(c, chr);
            }
            chr = chr.wrapping_add(chr::SIZE);
        }
    }
}

pub fn ch_create_chrpath(c: &mut Ctx, id: i32) -> u32 {
    let kind = (id >> 12) & 0xF;
    let name = call::<u32>(c, F_sg_getdbname, &[kind.into()]);
    let dbtype = call::<i32>(c, F_sg_getdbtype, &[kind.into()]);
    let low = id & 0xFFF;
    call::<i32>(
        c,
        F_sprintf,
        &[g_ChrPathBuf.into(), g_ChrPathFmtDataTypeId.into(), name.into(), dbtype.into(), low.into()],
    );
    g_ChrPathBuf
}

pub fn ch_reg_motion_to_top(c: &mut Ctx) {
    call::<i32>(c, F_Cache_ToTop, &[2i32.into(), MOTION_CACHE_ID.into()]);
}

pub fn ch_reg_motion_use(c: &mut Ctx) {
    call::<()>(c, F_Cache_Use, &[2i32.into(), MOTION_CACHE_ID.into()]);
}

pub fn ch_reg_motion_entry_cache(c: &mut Ctx, h: u32) {
    call::<()>(c, F_Sg_MemSetStr, &[h.into(), g_ChrPcBattleIdlingLabel.into(), (-1i32).into()]);
    call::<()>(c, F_Sg_MemSetType, &[h.into(), 3i32.into()]);
    call::<()>(c, F_Sg_MemSetHeapTag, &[h.into(), 6i32.into()]);
    call::<()>(c, F_Cache_Entry, &[2i32.into(), MOTION_CACHE_ID.into(), h.into()]);
    call::<()>(c, F_Cache_Use, &[2i32.into(), MOTION_CACHE_ID.into()]);
    call::<()>(c, F_Cache_Lock, &[2i32.into(), MOTION_CACHE_ID.into()]);
    call::<()>(c, F_Cache_Entry_NotYet, &[2i32.into(), MOTION_CACHE_ID.into(), 1i32.into()]);
}

pub fn ch_reg_motion_get_exist_mem(c: &mut Ctx) -> i32 {
    let p = call::<u32>(c, F_Cache_Exist3, &[2i32.into(), MOTION_CACHE_ID.into()]);
    (p != 0) as i32
}

pub fn chn_system_mgrp_loaded(c: &mut Ctx) -> i32 {
    (sg_find_motion_group(c, 2, 0, 0) != 0) as i32
}

pub fn ch_reg_motion_setup(c: &mut Ctx, a: u32) {
    if chn_system_mgrp_loaded(c) == 0 {
        sg_add_motion_group(c, a, 2, 0, 0);
        call::<()>(c, F_Cache_Entry_NotYet, &[2i32.into(), MOTION_CACHE_ID.into(), 0i32.into()]);
    }
}

pub fn ch_reg_motion_dispose(c: &mut Ctx) {
    sg_dispose_motion_group(c, 2, 0, 0);
    call::<i32>(c, F_Cache_Dispose, &[2i32.into(), MOTION_CACHE_ID.into(), 1i32.into()]);
}

pub fn ch_dispose_mgrp(c: &mut Ctx, a: i32) {
    sg_dispose_motion_group(c, 1, a, 0);
}

pub fn chn_dispose_system_mgrp(c: &mut Ctx, a: i32, b: i32) {
    sg_dispose_motion_group(c, 0, b, a);
}

pub fn chn_exist_system_mgrp(c: &mut Ctx, a: i32, b: i32) -> i32 {
    (sg_find_motion_group(c, 0, b, a) != 0) as i32
}

pub fn chn_add_event_mgrp(c: &mut Ctx, a: u32, b: i32) {
    if a != 0 {
        sg_add_motion_group(c, a, 1, b, 0);
    }
}

pub fn ch_read_event_mgrp_async(c: &mut Ctx, a: i32) {
    let jump = call::<i32>(c, F_AtelGetNowEventJumpId, &[]);
    let index = call::<i32>(c, F_AtelEventGetMotionIndex, &[jump.into(), a.into()]);
    call::<u32>(c, F_Ch_RomReadEventMGRP, &[index.into(), a.into()]);
}

pub fn ch_read_event_mgrp(c: &mut Ctx, a: i32) -> i32 {
    let jump = call::<i32>(c, F_AtelGetNowEventJumpId, &[]);
    let index = call::<i32>(c, F_AtelEventGetMotionIndex, &[jump.into(), a.into()]);
    call::<i32>(c, F_Ch_RomReadEventMGRPsync, &[index.into()])
}

pub fn chr_load_motion_group(c: &mut Ctx, v: i32) {
    if sg_find_motion_group(c, 1, v, 0) == 0 {
        if ch_read_event_mgrp(c, v) == 0 {
            ch_read_event_mgrp_async(c, v);
        }
        call::<i32>(c, F_Ch_ReadSync, &[0i32.into()]);
    }
}

pub fn chn_read_system_mgrp_start(c: &mut Ctx, a: i32, b: i32) {
    call::<i32>(c, F_Ch_MgrpRead, &[a.into(), b.into()]);
}

pub fn chn_read_system_mgrp_sync(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let id = b.wrapping_shl(16) | a;
    let r = call::<i32>(c, F_Cache_CheckYet, &[2i32.into(), id.into()]);
    if r == 2 {
        0
    } else {
        r
    }
}

pub fn chn_read_system_mgrp(c: &mut Ctx, a: i32, b: i32) {
    if sg_find_motion_group(c, 0, b, a) == 0 {
        let id = b.wrapping_shl(16) | a;
        let mut r = call::<i32>(c, F_Cache_CheckYet, &[2i32.into(), id.into()]);
        if r == 2 {
            if call::<i32>(c, F_Ch_MgrpRead, &[a.into(), b.into()]) != 0 {
                return;
            }
            r = 1;
        }
        if r == 1 {
            call::<i32>(c, F_Ch_ReadSync, &[0i32.into()]);
        }
        let mem = call::<u32>(c, F_Cache_Exist, &[2i32.into(), id.into()]);
        call::<()>(c, F_Cache_Use, &[2i32.into(), id.into()]);
        sg_add_motion_group(c, mem, 0, b, a);
    }
}

pub fn ch_dispose_all_mgrp(c: &mut Ctx) {
    'again: loop {
        for i in 0..50u32 {
            let e = group_at(i);
            if c.word(e + motion_group::DATA) != 0 && c.i16(e + motion_group::KIND) != 2 {
                let kind = c.i16(e + motion_group::KIND) as i32;
                let id = c.i16(e + motion_group::ID) as i32;
                let sub = c.int(e + motion_group::SUB);
                sg_dispose_motion_group(c, kind, id, sub);
                continue 'again;
            }
        }
        break;
    }
}

pub fn read_u16_unaligned(c: &mut Ctx, p: u32) -> i32 {
    let hi = c.i8(p + 1) as i32;
    let lo = c.i8(p) as i32;
    ((hi << 8) | lo) as i16 as i32
}

pub fn ch_set_sys_motion(c: &mut Ctx, chr: u32, grp: i32, idx: i32) {
    let mut grp = grp;
    let mut idx = idx;
    let m = c.word(chr + chr::PARAM);
    if (c.int(m + param::FLAGS_WORD) & 1) != 0 {
        let mut m2 = m;
        loop {
            let k = c.i8(g_ChrSysMotionTblIndex.wrapping_add(grp as u32)) as i32;
            let tbl = c.word(m2 + param::TBL6C);
            let entry = tbl
                .wrapping_add(param_tbl::ENTRIES)
                .wrapping_add((k as u32).wrapping_mul(param_tbl_entry::SIZE));
            let seqs = c.word(entry + param_tbl_entry::ADDRESS);
            if seqs == 0 {
                return;
            }
            let flag41 = (c.long(chr + chr::FLAGS) >> 41) & 1;
            if flag41 != 0 && grp == 1 && idx == 0x10 {
                call::<()>(c, F_Ch_TextureSetAnim, &[chr.into(), 4i32.into(), 1i32.into()]);
            }
            let seq = c.int(seqs.wrapping_add((idx as u32).wrapping_mul(4)));
            if seq != 0 {
                ch_set_sequence(c, chr, seq as u32);
                return;
            }
            if grp == 0 {
                return;
            }
            grp = 0;
            idx = 0;
            m2 = c.word(chr + chr::PARAM);
        }
    } else {
        let old = c.word(m + param::P108);
        if old != 0 {
            loop {
                let slot = old
                    .wrapping_add(old1::ENTRIES)
                    .wrapping_add((grp as u32).wrapping_mul(old1::ENTRY_SIZE));
                let count = c.word(slot + old1::COUNT);
                let p = c.word(slot + old1::PTR);
                let mut i: u32 = 0;
                while i < count {
                    let pair = p.wrapping_add(i.wrapping_mul(old_pair::SIZE));
                    if idx == c.u16(pair + old_pair::ID) as i32 {
                        let mid = c.int(m + param::ID) as u32;
                        let seq = (c.u16(pair + old_pair::SEQ) as u32) | mid.wrapping_shl(16);
                        ch_set_sequence(c, chr, seq);
                        return;
                    }
                    i += 1;
                }
                if grp == 0 {
                    break;
                }
                grp = 0;
            }
        }
    }
}

pub fn ch_motion_cancel(c: &mut Ctx, chr: u32) {
    let mode = c.i8(chr + chr::FIELD_MODE) as i32;
    ch_set_sys_motion(c, chr, mode, 0);
}

pub fn ch_motion_tables_clear(c: &mut Ctx) {
    for i in (0..50u32).rev() {
        c.set_word(group_at(i) + motion_group::DATA, 0);
    }
    for i in (0..100u32).rev() {
        c.set_word(seq_at(i) + seq_rec::RES, 0);
    }
    let mut p = g_ChrMotionNameCache;
    for _ in 0..50 {
        c.set_word(p + name_cache::FILE, 0);
        c.set_int(p + name_cache::OCCUPIED, 0);
        p += name_cache::SIZE;
    }
}

pub fn ch_rel_elem_mapping(c: &mut Ctx, l: u32, base: u32) {
    let mut p = c.word(l + param_tbl_entry::ADDRESS);
    let mut i: u32 = 0;
    while i < c.word(l + param_tbl_entry::COUNT) {
        let v = c.word(p).wrapping_add(base);
        c.set_word(p, v);
        p = p.wrapping_add(4);
        i += 1;
    }
}

pub fn chb_attach_motion_tbl_old(c: &mut Ctx, blk: u32) {
    with_stack(c, 0x100, |c, buf| {
        let name = blk + param::MOTION_NAME;
        call::<i32>(c, F_sprintf, &[buf.into(), g_ChrFmtSysmotTbl.into(), name.into()]);
        let p1 = call::<u32>(c, F_Sg_PcRead, &[buf.into()]);
        c.set_word(blk + param::P108, p1);
        if p1 != 0 {
            let diff = p1.wrapping_sub(c.word(p1 + old1::SELF_ADDR)) as i32;
            c.set_word(p1 + old1::SELF_ADDR, p1);
            if diff != 0 {
                for i in 0..4u32 {
                    let a = p1 + old1::ENTRIES + i * old1::ENTRY_SIZE + old1::PTR;
                    let v = c.word(a).wrapping_add(diff as u32);
                    c.set_word(a, v);
                }
            }
        }
        call::<i32>(c, F_sprintf, &[buf.into(), g_ChrFmtRelationTbl.into(), name.into()]);
        let p2 = call::<u32>(c, F_Sg_PcRead, &[buf.into()]);
        c.set_word(blk + param::P10C, p2);
        if p2 != 0 {
            let diff = p2.wrapping_sub(c.word(p2 + old2::SELF_ADDR)) as i32;
            c.set_word(p2 + old2::SELF_ADDR, p2);
            if diff != 0 {
                let count = c.int(p2 + old2::COUNT);
                let mut i: i32 = 0;
                while i < count {
                    let a = p2 + old2::PTRS + (i as u32) * 4;
                    let v = c.word(a).wrapping_add(diff as u32);
                    c.set_word(a, v);
                    i += 1;
                }
            }
        }
    });
}

pub fn ch_motion_set_low2(c: &mut Ctx, chr: u32, seq: i32, _unused: i32, id: i32, x: i32, y: i32) -> i32 {
    call::<()>(c, F_Ch_ResetMotion, &[chr.into()]);
    if ch_set_sequence(c, chr, seq as u32) != 0 {
        return -1;
    }
    let rec = ch_seq_get_fast_motion(c, chr);
    if rec == 0 {
        return -1;
    }
    let arg = c.word(rec + vm_rec::ARG);
    set_motion_seq(c, chr, arg, id, x.wrapping_shl(8), y.wrapping_shl(8));
    c.set_u8(vf(chr, vm::WAIT_MOTION), 1);
    c.set_word(vf(chr, vm::PC), g_ChrMotionEndCode);
    c.set_u8(vf(chr, vm::FIXED_PC), 1);
    0
}

pub fn chr_play_motion_incl_end(c: &mut Ctx, chr: u32, seq: i32, _unused: i32, id: i32, x: i32, y: i32) -> i32 {
    let mut y = y;
    call::<()>(c, F_Ch_ResetMotion, &[chr.into()]);
    if ch_set_sequence(c, chr, seq as u32) != 0 {
        return -1;
    }
    let rec = ch_seq_get_fast_motion(c, chr);
    if rec == 0 {
        return -1;
    }
    if id != 1 {
        if y > 0 {
            y = y.wrapping_add(1);
        }
    }
    let arg = c.word(rec + vm_rec::ARG);
    set_motion_seq(c, chr, arg, id, x.wrapping_shl(8), y.wrapping_shl(8));
    c.set_u8(vf(chr, vm::WAIT_MOTION), 1);
    c.set_word(vf(chr, vm::PC), g_ChrMotionEndCode);
    c.set_u8(vf(chr, vm::FIXED_PC), 1);
    0
}

pub fn chr_play_motion_marks(c: &mut Ctx, chr: u32, seq: i32, _unused: i32, id: i32, idx1: i32, idx2: i32) -> i32 {
    call::<()>(c, F_Ch_ResetMotion, &[chr.into()]);
    if ch_set_sequence(c, chr, seq as u32) != 0 {
        return -1;
    }
    let rec = ch_seq_get_fast_motion(c, chr);
    if rec == 0 {
        return -1;
    }
    let tab1 = c.word(rec + vm_rec::TAB);
    let x = c.i16(tab1.wrapping_add((idx1 as u32).wrapping_mul(2))) as i32;
    let tab2 = c.word(rec + vm_rec::TAB);
    let mut y = c.i16(tab2.wrapping_add((idx2 as u32).wrapping_mul(2))) as i32;
    if id != 1 {
        if y > 0 {
            y = y.wrapping_add(1);
        }
    }
    let arg = c.word(rec + vm_rec::ARG);
    set_motion_seq(c, chr, arg, id, x.wrapping_shl(8), y.wrapping_shl(8));
    c.set_u8(vf(chr, vm::WAIT_MOTION), 1);
    c.set_word(vf(chr, vm::PC), g_ChrMotionEndCode);
    c.set_u8(vf(chr, vm::FIXED_PC), 1);
    0
}

pub fn ch_motion_set_seq_level(c: &mut Ctx, chr: u32, v: i32) -> i32 {
    c.set_u8(vf(chr, vm::SEQ_LEVEL), v as u8);
    0
}

pub fn sg_seq_step(c: &mut Ctx, chr: u32) -> i32 {
    let mut pc = c.word(vf(chr, vm::PC));
    let mut r: i32 = 0;
    match c.i8(pc) {
        0 => r = 2,
        5 => r = 3,
        1 => {
            pc += 1;
            let res = c.word(vf(chr, vm::RES));
            let recs = c.word(res + vm_res::RECS);
            let rec = recs.wrapping_add((read_u16_unaligned(c, pc) as u32).wrapping_mul(vm_rec::SIZE));
            let tab = c.word(rec + vm_rec::TAB);
            let i4 = read_u16_unaligned(c, pc + 4) as u32;
            let x = c.i16(tab.wrapping_add(i4.wrapping_mul(2))) as i32;
            let i6 = read_u16_unaligned(c, pc + 6) as u32;
            let mut y = c.i16(tab.wrapping_add(i6.wrapping_mul(2))) as i32;
            let id = read_u16_unaligned(c, pc + 2);
            if read_u16_unaligned(c, pc + 6) != 1 && id != 1 {
                y = y.wrapping_add(1);
            }
            let arg = c.word(rec + vm_rec::ARG);
            set_motion_seq(c, chr, arg, id, x.wrapping_shl(8), y.wrapping_shl(8));
            pc += 8;
            c.set_u8(vf(chr, vm::NO_MOTION), 0);
        }
        2 => {
            if c.i16(vf(chr, vm::PLAYING)) != 0 {
                r = 1;
            } else {
                pc += 1;
            }
        }
        6 => {
            let v = read_u16_unaligned(c, pc + 1);
            if v > c.i8(vf(chr, vm::SEQ_LEVEL)) as i32 {
                r = 1;
            } else {
                pc += 3;
            }
        }
        3 => {
            let wf = vf(chr, vm::WAIT_FRAMES);
            if c.i16(wf) == 0 {
                let v = read_u16_unaligned(c, pc + 1) as u16;
                c.set_u16(wf, v);
            }
            let w = c.i16(wf).wrapping_sub(1);
            c.set_u16(wf, w as u16);
            if w == 0 {
                pc += 3;
            } else {
                r = 1;
            }
        }
        4 => {
            let hdr = c.word(vf(chr, vm::HDR));
            let base = c.word(hdr + vm_hdr::BASE);
            let ofs = c.word(hdr + vm_hdr::OFS);
            let idx = read_u16_unaligned(c, pc + 1);
            let off = c.i16(ofs.wrapping_add((idx as u32).wrapping_mul(2))) as i32;
            pc = base.wrapping_add(off as u32);
        }
        _ => r = -1,
    }
    c.set_word(vf(chr, vm::PC), pc);
    r
}

pub fn ch_get_seq_frame(c: &mut Ctx, chr: u32) -> i32 {
    let mut pc = c.word(vf(chr, vm::PC));
    let mut sum: i32 = 0;
    if pc != 0 {
        loop {
            match c.i8(pc) {
                0 | 5 => return sum,
                1 => {
                    pc += 1;
                    let res = c.word(vf(chr, vm::RES));
                    let recs = c.word(res + vm_res::RECS);
                    let rec = recs.wrapping_add((read_u16_unaligned(c, pc) as u32).wrapping_mul(vm_rec::SIZE));
                    if rec == 0 {
                        return -1;
                    }
                    let n = read_u16_unaligned(c, pc + 2);
                    let tab = c.word(rec + vm_rec::TAB);
                    let i4 = read_u16_unaligned(c, pc + 4) as u32;
                    let a = c.i16(tab.wrapping_add(i4.wrapping_mul(2))) as i32;
                    let i6 = read_u16_unaligned(c, pc + 6) as u32;
                    let b = c.i16(tab.wrapping_add(i6.wrapping_mul(2))) as i32;
                    if n == 0 {
                        return -1;
                    }
                    sum = sum.wrapping_add((b - a).wrapping_mul(n));
                    pc += 8;
                }
                2 => pc += 1,
                3 => {
                    sum = sum.wrapping_add(read_u16_unaligned(c, pc + 1));
                    pc += 3;
                }
                6 => pc += 3,
                4 => {
                    let hdr = c.word(vf(chr, vm::HDR));
                    let base = c.word(hdr + vm_hdr::BASE);
                    let ofs = c.word(hdr + vm_hdr::OFS);
                    let idx = read_u16_unaligned(c, pc + 1);
                    let off = c.i16(ofs.wrapping_add((idx as u32).wrapping_mul(2))) as i32;
                    pc = base.wrapping_add(off as u32);
                }
                _ => return -1,
            }
        }
    }
    -1
}

pub fn ch_seq_get_fast_motion(c: &mut Ctx, chr: u32) -> u32 {
    let mut pc = c.word(vf(chr, vm::PC));
    if pc != 0 {
        loop {
            match c.i8(pc) {
                0 | 5 => return 0,
                1 => {
                    let res = c.word(vf(chr, vm::RES));
                    let recs = c.word(res + vm_res::RECS);
                    return recs.wrapping_add((read_u16_unaligned(c, pc + 1) as u32).wrapping_mul(vm_rec::SIZE));
                }
                2 => pc += 1,
                3 => {
                    read_u16_unaligned(c, pc + 1);
                    pc += 3;
                }
                6 => pc += 3,
                4 => {
                    let hdr = c.word(vf(chr, vm::HDR));
                    let base = c.word(hdr + vm_hdr::BASE);
                    let ofs = c.word(hdr + vm_hdr::OFS);
                    let idx = read_u16_unaligned(c, pc + 1);
                    let off = c.i16(ofs.wrapping_add((idx as u32).wrapping_mul(2))) as i32;
                    pc = base.wrapping_add(off as u32);
                }
                _ => return 0,
            }
        }
    }
    0
}

pub fn ch_seq_frame(c: &mut Ctx, chr: u32) {
    let r = loop {
        let r = sg_seq_step(c, chr);
        if r != 0 {
            break r;
        }
    };
    if r == -1 {
        call::<()>(
            c,
            F_yiAssert,
            &[0i32.into(), g_ChrAssertSeqFrameFunc.into(), g_ChrAssertSeqErrMsg.into()],
        );
    }
    if r == 1 {
        call::<i32>(c, F_Ch_IncrementFrame, &[chr.into()]);
    }
    if r == 2 {
        call::<i32>(c, F_Ch_IncrementFrame, &[chr.into()]);
        if c.i16(vf(chr, vm::PLAYING)) == 0 {
            c.set_u8(vf(chr, vm::WAIT_MOTION), 0);
        }
    }
    if r == 3 {
        c.set_u8(vf(chr, vm::WAIT_MOTION), 0);
        c.set_u8(vf(chr, vm::ENDED), 1);
    }
}

pub fn ch_motion_get_name(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 0x40, |c, buf| -> u32 {
        let hi = id >> 16;
        let cid = hi as u16;
        let cname = call::<u32>(c, F_ch_create_name, &[(cid as i32).into()]);
        call::<i32>(
            c,
            F_sprintf,
            &[g_ChrMotionIdNameBuf.into(), g_ChrFmtNameHex.into(), cname.into(), id.into()],
        );
        if c.i8(ffx_debugmode) == 0 {
            return g_ChrMotionIdNameBuf;
        }
        let id = id & 0xFFFF;
        if (hi & 0xF000) == 0xF000 {
            return g_ChrMotionIdNameBuf;
        }
        let mut found: u32 = 0;
        let mut empty: u32 = 0;
        for i in 0..50u32 {
            let e = name_cache_at(i);
            if c.int(e + name_cache::OCCUPIED) == 0 {
                if empty == 0 {
                    empty = e;
                }
            } else if c.int(e + name_cache::CHARACTER_ID) == cid as i32 {
                found = e;
            }
        }
        if empty == 0 {
            return g_ChrMotionIdNameBuf;
        }
        if found == 0 {
            let path = ch_create_chrpath(c, cid as i32);
            call::<i32>(c, F_sprintf, &[buf.into(), g_ChrFmtMotionTbl.into(), path.into()]);
            let file = call::<u32>(c, F_Sg_PcReadD, &[buf.into()]);
            c.set_word(empty + name_cache::FILE, file);
            c.set_int(empty + name_cache::CHARACTER_ID, cid as i32);
            if c.word(empty + name_cache::FILE) != 0 {
                let len = call::<i32>(c, F_Sg_PcReadGetLen, &[]) as u32;
                let count = len.wrapping_sub(0x10) / name_record::SIZE;
                c.set_int(empty + name_cache::COUNT, count as i32);
            }
            found = empty;
            c.set_int(found + name_cache::OCCUPIED, 1);
        }
        if c.word(found + name_cache::FILE) == 0 {
            return g_ChrMotionIdNameBuf;
        }
        let mut i: i32 = 0;
        let mut rec = c.word(c.word(found + name_cache::FILE) + name_file::RECORDS);
        while i < c.int(found + name_cache::COUNT) {
            if c.u16(rec + name_record::ID) as i32 == id {
                let cname2 = call::<u32>(c, F_ch_create_name, &[(cid as i32).into()]);
                let rname = rec + name_record::NAME;
                call::<i32>(
                    c,
                    F_sprintf,
                    &[g_ChrMotionNameBuf.into(), g_ChrFmtNameUnderscore.into(), cname2.into(), rname.into()],
                );
                return g_ChrMotionNameBuf;
            }
            i += 1;
            rec = rec.wrapping_add(name_record::SIZE);
        }
        g_ChrMotionIdNameBuf
    })
}

pub fn ch_motion_set_null(c: &mut Ctx, chr: u32) {
    c.set_word(vf(chr, vm::PC), 0);
    c.set_int(vf(chr, vm::SEQUENCE), 0);
    c.set_word(chr + chr::MOTION_GROUP, 0);
}

pub fn ch_motion_is_end(c: &mut Ctx, chr: u32) -> i32 {
    let v: i32 = if c.i8(vf(chr, vm::NO_MOTION)) != 0 {
        !ch_get_seq_frame(c, chr)
    } else {
        c.i16(vf(chr, vm::LOOPS_LEFT)) as i32
    };
    (v == 0) as i32
}

pub fn ch_motion_get_sequence(c: &mut Ctx, chr: u32) -> i32 {
    c.int(vf(chr, vm::SEQUENCE))
}

pub fn ch_set_sequence(c: &mut Ctx, chr: u32, seq: u32) -> i32 {
    let grp = seq >> 16;
    c.set_word(chr + chr::BONE_REMAP, 0);
    let m = c.word(chr + chr::PARAM);
    if c.u16(chr + chr::ID) as u32 != grp {
        if (c.int(m + param::FLAGS_WORD) & 1) != 0 {
            let arr0 = c.word(m + param::BONE_REMAPS);
            if arr0 != 0 {
                let mut i: i32 = 0;
                let v = c.i16(m + param::BONE_REMAP_COUNT) as i32;
                if v > 0 {
                    let n = v;
                    let mut arr = arr0;
                    loop {
                        let br = c.word(arr);
                        if c.i16(br + bone_remap::GROUP) as i32 == grp as i32 {
                            c.set_word(chr + chr::BONE_REMAP, br);
                            break;
                        }
                        i += 1;
                        arr = arr.wrapping_add(4);
                        if i >= n {
                            break;
                        }
                    }
                }
            }
        } else {
            let old = c.word(m + param::P10C);
            if old != 0 {
                let mut i: i32 = 0;
                if c.int(old + old2::COUNT) > 0 {
                    let p0 = c.word(old + old2::PTRS);
                    if c.i16(p0 + bone_remap::GROUP) as i32 == grp as i32 {
                        c.set_word(chr + chr::BONE_REMAP, p0);
                    } else {
                        loop {
                            let cnt = c.int(old + old2::COUNT);
                            i += 1;
                            if i >= cnt {
                                break;
                            }
                            let v = c.word(old.wrapping_add((i as u32).wrapping_mul(4)).wrapping_add(old2::PTRS));
                            let hv = c.i16(v + bone_remap::GROUP) as i32;
                            if hv == grp as i32 {
                                c.set_word(chr + chr::BONE_REMAP, v);
                                break;
                            }
                        }
                    }
                }
            }
        }
        if c.word(chr + chr::BONE_REMAP) == 0 {
            c.set_u8(vf(chr, vm::WAIT_MOTION), 0);
            c.set_u16(vf(chr, vm::PLAYING), 1);
            return 1;
        }
    }
    if c.word(vf(chr, vm::SEQUENCE)) == seq && c.int(vf(chr, vm::RESTART)) == 0 {
        return 1;
    }
    let flags2 = c.long(chr + chr::FLAGS2) | 0x2_0000_0000;
    c.set_long(chr + chr::FLAGS2, flags2);
    c.set_int(vf(chr, vm::RESTART), 0);
    if (c.u16(chr + chr::ID) as u32 & 0xF000) == 0
        && (c.word(vf(chr, vm::SEQUENCE)) & 0xFFFF_0000) != (seq & 0xFFFF_0000)
    {
        c.set_u16(vf(chr, vm::NEXT_HOKAN), 1);
    }
    c.set_word(vf(chr, vm::SEQUENCE), seq);
    call::<()>(c, F_Ch_ClothSetAtariJimenCheck, &[chr.into()]);
    let seq = seq & 0xFFFF;
    let mut hdl = c.word(g_ChrSequenceHead);
    while hdl != 0 && c.i16(hdl + seq_rec::ID) as i32 != grp as i32 {
        hdl = c.word(hdl + seq_rec::NEXT_ID);
    }
    if hdl != 0 {
        while hdl != 0 {
            let obj = c.word(hdl + seq_rec::RES);
            let mut i: i32 = 0;
            while i < c.i16(obj + vm_res::SEQUENCE_COUNT) as i32 {
                let ent = c.word(obj + vm_res::ENTRIES).wrapping_add((i as u32).wrapping_mul(vm_hdr::SIZE));
                if c.u16(ent + vm_hdr::ID) as u32 == seq {
                    let base = c.word(ent + vm_hdr::BASE);
                    c.set_word(vf(chr, vm::PC), base);
                    c.set_word(vf(chr, vm::RES), obj);
                    c.set_u8(vf(chr, vm::SEQ_LEVEL), 0xFF);
                    c.set_u16(vf(chr, vm::NEXT_LOOP), 0xFFFF);
                    c.set_word(vf(chr, vm::HDR), ent);
                    c.set_u8(vf(chr, vm::FIXED_PC), 0);
                    c.set_u16(vf(chr, vm::WAIT_FRAMES), 0);
                    c.set_u16(vf(chr, vm::PLAYING), 0);
                    c.set_u8(vf(chr, vm::WAIT_MOTION), 1);
                    if c.i16(vf(chr, vm::NEXT_HOKAN)) != 0 {
                        let nh = c.i16(vf(chr, vm::NEXT_HOKAN));
                        c.set_u16(vf(chr, vm::HOKAN_FRAMES), nh as u16);
                        c.set_u16(vf(chr, vm::NEXT_HOKAN), 0);
                        let f2 = c.long(chr + chr::FLAGS2) | 0x4_0000_0000;
                        c.set_long(chr + chr::FLAGS2, f2);
                    } else {
                        c.set_u16(vf(chr, vm::HOKAN_FRAMES), 4);
                    }
                    let d1a0 = c.long(chr + chr::FLAGS) | 0x100_0000;
                    let w10 = c.word(hdl + seq_rec::GROUP);
                    c.set_int(chr + chr::W7F0, -1);
                    c.set_word(chr + chr::MOTION_GROUP, w10);
                    c.set_long(chr + chr::FLAGS, d1a0);
                    c.set_u8(chr + chr::B7F9, 0);
                    c.set_u8(chr + chr::B7FA, 0);
                    c.set_u8(vf(chr, vm::NO_MOTION), 1);
                    return 0;
                }
                i += 1;
            }
            hdl = c.word(hdl + seq_rec::NEXT);
        }
    }
    c.set_u8(chr + chr::B7F9, 1);
    c.set_u16(vf(chr, vm::PLAYING), 1);
    c.set_u8(vf(chr, vm::WAIT_MOTION), 0);
    1
}

pub fn ch_move_mgrp(c: &mut Ctx, chr: u32, d: u32) {
    let mg = c.word(chr + chr::MOTION_GROUP).wrapping_add(d);
    c.set_word(chr + chr::MOTION_GROUP, mg);
    let hdr = c.word(vf(chr, vm::HDR)).wrapping_add(d);
    c.set_word(vf(chr, vm::HDR), hdr);
    let res = c.word(vf(chr, vm::RES)).wrapping_add(d);
    c.set_word(vf(chr, vm::RES), res);
    if c.word(vf(chr, vm::PC)) != 0 && c.i8(vf(chr, vm::FIXED_PC)) == 0 {
        let pc = c.word(vf(chr, vm::PC)).wrapping_add(d);
        c.set_word(vf(chr, vm::PC), pc);
    }
    if c.word(chr + chr::EVENTS) != 0 {
        let ev = c.word(chr + chr::EVENTS).wrapping_add(d);
        c.set_word(chr + chr::EVENTS, ev);
    }
    let mut p = c.word(chr + chr::ACTIVE_CHANNELS);
    while p != 0 {
        let data = c.word(p + fcurve::DATA).wrapping_add(d);
        c.set_word(p + fcurve::DATA, data);
        let cursor = c.word(p + fcurve::CURSOR).wrapping_add(d);
        c.set_word(p + fcurve::CURSOR, cursor);
        p = c.word(p + fcurve::NEXT);
    }
}

pub fn ch_mgrp_move(c: &mut Ctx, a: u32, b: u32) {
    let diff = a.wrapping_sub(b);
    sg_relocate_group(c, a);
    for i in 0..50u32 {
        let e = group_at(i);
        if c.word(e + motion_group::DATA) == b {
            c.set_word(e + motion_group::DATA, a);
            break;
        }
    }
    for i in 0..100u32 {
        let s = seq_at(i);
        if c.word(s + seq_rec::RES) != 0 && c.word(s + seq_rec::GROUP) == b {
            let group = c.word(s + seq_rec::GROUP).wrapping_add(diff);
            c.set_word(s + seq_rec::GROUP, group);
            let res = c.word(s + seq_rec::RES).wrapping_add(diff);
            c.set_word(s + seq_rec::RES, res);
        }
    }
    if c.word(g_ChrPool) != 0 {
        let mut chr = c.word(g_ChrPool);
        loop {
            if chr == pool_end(c) {
                break;
            }
            if c.i8(chr + chr::ACTIVE) != 0 && c.word(chr + chr::MOTION_GROUP) == b {
                ch_move_mgrp(c, chr, diff);
            }
            chr = chr.wrapping_add(chr::SIZE);
        }
    }
}

pub fn ch_mem_move_event_mgrp(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, slot| -> i32 {
        for i in 0..50u32 {
            let e = group_at(i);
            if c.word(e + motion_group::DATA) != 0 && c.i16(e + motion_group::KIND) == 1 {
                let data = c.word(e + motion_group::DATA);
                c.set_word(slot, data);
                let r = call::<i32>(c, F_Sg_MemMoveWork, &[slot.into(), 0u32.into()]);
                if r != 0 {
                    let p = c.word(slot);
                    let d = c.word(group_at(i) + motion_group::DATA);
                    ch_mgrp_move(c, p, d);
                    return 1;
                }
            }
        }
        0
    })
}

game! {
    F_Ch_SeqLink => ch_seq_link();
    F_SG_AddSequence => sg_add_sequence(u32, u32);
    F_SG_RemoveSequence => sg_remove_sequence(u32);
    F_SG_FindMotionGroup => sg_find_motion_group(i32, i32, i32) -> u32;
    F_SG_RemoveMotionGroup => sg_remove_motion_group(u32);
    F_SG_RelocateGroup => sg_relocate_group(u32);
    F_SG_AddMotionGroup => sg_add_motion_group(u32, i32, i32, i32);
    F_SG_DisposeMotionGroup => sg_dispose_motion_group(i32, i32, i32);
    F_ch_create_chrpath => ch_create_chrpath(i32) -> u32;
    F_Ch_RegMotionToTop => ch_reg_motion_to_top();
    F_Ch_RegMotionUse => ch_reg_motion_use();
    F_Ch_RegMotionEntryCache => ch_reg_motion_entry_cache(u32);
    F_Ch_RegMotionGetExistMem => ch_reg_motion_get_exist_mem() -> i32;
    F_ChN_SystemMgrpLoaded => chn_system_mgrp_loaded() -> i32;
    F_Ch_RegMotionSetup => ch_reg_motion_setup(u32);
    F_Ch_RegMotionDispose => ch_reg_motion_dispose();
    F_Ch_DisposeMGRP => ch_dispose_mgrp(i32);
    F_ChN_DisposeSystemMGRP => chn_dispose_system_mgrp(i32, i32);
    F_ChN_ExistSystemMGRP => chn_exist_system_mgrp(i32, i32) -> i32;
    F_ChN_AddEventMgrp => chn_add_event_mgrp(u32, i32);
    F_Ch_ReadEventMgrpAsync => ch_read_event_mgrp_async(i32);
    F_Ch_ReadEventMgrp => ch_read_event_mgrp(i32) -> i32;
    F_Chr_LoadMotionGroup => chr_load_motion_group(i32);
    F_ChN_ReadSystemMGRPstart => chn_read_system_mgrp_start(i32, i32);
    F_ChN_ReadSystemMGRPsync => chn_read_system_mgrp_sync(i32, i32) -> i32;
    F_ChN_ReadSystemMGRP => chn_read_system_mgrp(i32, i32);
    F_Ch_DisposeAllMGRP => ch_dispose_all_mgrp();
    F_ReadU16Unaligned => read_u16_unaligned(u32) -> i32;
    F_Ch_SetSysMotion => ch_set_sys_motion(u32, i32, i32);
    F_Ch_MotionCancel => ch_motion_cancel(u32);
    F_Ch_MotionTablesClear => ch_motion_tables_clear();
    F_Ch_RelElemMapping => ch_rel_elem_mapping(u32, u32);
    F_Chb_AttachMotionTBL_OLD => chb_attach_motion_tbl_old(u32);
    F_Ch_MotionSetLow2 => ch_motion_set_low2(u32, i32, i32, i32, i32, i32) -> i32;
    F_Chr_PlayMotionInclEnd => chr_play_motion_incl_end(u32, i32, i32, i32, i32, i32) -> i32;
    F_Chr_PlayMotionMarks => chr_play_motion_marks(u32, i32, i32, i32, i32, i32) -> i32;
    F_Ch_MotionSetSeqLevel => ch_motion_set_seq_level(u32, i32) -> i32;
    F_SG_SeqStep => sg_seq_step(u32) -> i32;
    F_Ch_GetSeqFrame => ch_get_seq_frame(u32) -> i32;
    F_Ch_SeqGetFastMotion => ch_seq_get_fast_motion(u32) -> u32;
    F_Ch_SeqFrame => ch_seq_frame(u32);
    F_Ch_MotionGetName => ch_motion_get_name(i32) -> u32;
    F_Ch_MotionSetNull => ch_motion_set_null(u32);
    F_Ch_MotionIsEnd => ch_motion_is_end(u32) -> i32;
    F_Ch_MotionGetSequence => ch_motion_get_sequence(u32) -> i32;
    F_Ch_SetSequence => ch_set_sequence(u32, u32) -> i32;
    F_Ch_MoveMgrp => ch_move_mgrp(u32, u32);
    F_Ch_MgrpMove => ch_mgrp_move(u32, u32);
    F_Ch_MemMoveEventMgrp => ch_mem_move_event_mgrp() -> i32;
}
