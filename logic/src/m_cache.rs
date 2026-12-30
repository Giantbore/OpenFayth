//! Cache of loaded resources: table of 100 handles, lookup, eviction, and sweeping (compaction) of cached blocks.
use crate::prelude::*;

// Global s32 not listed in addr.txt: its address is in its name.
const D_0057F5E0: u32 = 0x0057_F5E0;

mod cache_entry {
    pub const ID: u32 = 0x0;
    pub const KIND: u32 = 0x4;
    pub const IN_USE: u32 = 0x5;
    pub const NOT_YET: u32 = 0x6;
    pub const LOCKED: u32 = 0x7;
    pub const STATE: u32 = 0x8;
    pub const PAYLOAD: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

/// Address of the handle `i` in the handle list.
fn handle(c: &Ctx, i: i32) -> u32 {
    c.word(g_CacheHandleList + i as u32 * 4)
}

/// Payload of the handle `i` of the sweep list.
fn sweep_payload(c: &Ctx, i: i32) -> u32 {
    let h = c.word(g_CacheSweepList + i as u32 * 4);
    c.word(h + cache_entry::PAYLOAD)
}

pub fn cache_dump_entry_stub(_c: &mut Ctx, _h: u32) {}

pub fn cache_dump(c: &mut Ctx, _title: u32) {
    for i in 0..100 {
        let h = handle(c, i);
        cache_dump_entry_stub(c, h);
    }
}

pub fn func_00110d28(c: &mut Ctx, v: i32) {
    c.set_int(D_0057F5E0, v);
}

pub fn cache_free_entry(c: &mut Ctx, p: u32) {
    c.set_int(p + cache_entry::ID, -1);
    let payload = c.word(p + cache_entry::PAYLOAD);
    call::<()>(c, F_user_free, &[payload.into(), 6i32.into()]);
    c.set_word(p + cache_entry::PAYLOAD, 0);
}

pub fn cache_over_flow(c: &mut Ctx) -> i32 {
    let mut min_st: i32 = 100;
    let mut min_wc: i32 = 0xFFFFFFF;
    let mut best: u32 = 0;
    for i in 0..100 {
        let h = handle(c, i);
        let payload = c.word(h + cache_entry::PAYLOAD);
        if payload != 0 && c.i8(h + cache_entry::NOT_YET) == 0 && c.u8(h + cache_entry::IN_USE) == 0 {
            let w = c.int(h + cache_entry::STATE);
            if (w & 7) != 7 {
                let age = (c.u8(h + cache_entry::STATE) & 7) as i32;
                if age < min_st {
                    best = h;
                    min_st = age;
                }
                if age == min_st && (payload as i32) < min_wc {
                    best = h;
                    min_wc = payload as i32;
                }
            }
        }
    }
    if best != 0 {
        cache_free_entry(c, best);
        cache_sweep_bg_all(c);
        return 0;
    }
    1
}

pub fn cache_dispose(c: &mut Ctx, kind: i32, id: i32, force: i32) -> i32 {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == id && c.i8(h + cache_entry::KIND) as i32 == kind {
            if c.u8(h + cache_entry::IN_USE) != 0 && force != 0 {
                return -1;
            }
            cache_free_entry(c, h);
            return 0;
        }
    }
    1
}

pub fn cache_dispose_all(c: &mut Ctx, kind: i32, force: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.i8(h + cache_entry::KIND) as i32 == kind && (c.u8(h + cache_entry::IN_USE) == 0 || force == 0) {
            cache_free_entry(c, h);
        }
    }
}

pub fn cache_clear(c: &mut Ctx) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.u8(h + cache_entry::IN_USE) == 0 {
            cache_free_entry(c, h);
        }
    }
    cache_sweep_bg_all(c);
}

pub fn cache_clear_fast(c: &mut Ctx) {
    for i in 0..100 {
        let h = handle(c, i);
        let w = c.int(h + cache_entry::STATE);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.u8(h + cache_entry::IN_USE) == 0 && (w & 7) != 5 && (w & 7) != 7 {
            cache_free_entry(c, h);
        }
    }
    cache_sweep_bg_all(c);
}

pub fn cache_to_top(c: &mut Ctx, a: i32, b: i32) -> i32 {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            for j in i..99 {
                let next = handle(c, j + 1);
                c.set_word(g_CacheHandleList + j as u32 * 4, next);
            }
            c.set_word(g_CacheHandleList + 99 * 4, h);
            let w = c.int(h + cache_entry::STATE);
            if (w & 7) != 7 {
                c.set_int(h + cache_entry::STATE, (w & !7) | 5);
            }
            return 0;
        }
    }
    1
}

pub fn cache_dispose_check(c: &mut Ctx) {
    for i in 0..100 {
        let h = handle(c, i);
        let w = c.int(h + cache_entry::STATE);
        if c.word(h + cache_entry::PAYLOAD) != 0 && (w & 7) == 0 {
            cache_free_entry(c, h);
        }
    }
}

pub fn cache_clear_check(c: &mut Ctx) {
    for i in 0..100 {
        let h = handle(c, i);
        let age = c.u8(h + cache_entry::STATE) & 7;
        if age != 0 && age != 7 {
            let byte = c.u8(h + cache_entry::STATE);
            c.set_u8(h + cache_entry::STATE, (byte & 0xF8) | (age - 1));
        }
    }
}

pub fn cache_exist(c: &mut Ctx, a: i32, b: i32) -> i32 {
    for i in 0..100 {
        let h = handle(c, i);
        let payload = c.word(h + cache_entry::PAYLOAD);
        if payload != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            if c.i8(h + cache_entry::NOT_YET) != 0 {
                call::<()>(c, F_yiAssert, &[0i32.into(), g_CacheAssertModuleName.into(), g_CacheNotReadyFmt.into(), a.into(), b.into(), payload.into()]);
            }
            return payload as i32;
        }
    }
    0
}

pub fn cache_set_lock(c: &mut Ctx, a: i32, b: i32, v: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            c.set_u8(h + cache_entry::LOCKED, v as u8);
            return;
        }
    }
}

pub fn cache_check_yet(c: &mut Ctx, a: i32, b: i32) -> i32 {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            if c.i8(h + cache_entry::NOT_YET) != 0 {
                return 1;
            }
            return 0;
        }
    }
    2
}

pub fn cache_exist2(c: &mut Ctx, kind: i32, id: i32) -> i32 {
    let r = cache_check_yet(c, kind, id);
    if r == 2 {
        let name = call::<u32>(c, F_ch_create_name, &[id.into()]);
        call::<()>(c, F_yiAssert, &[0i32.into(), g_CacheExist2AssertName.into(), g_CacheFileMissingFmt.into(), name.into()]);
    }
    r
}

pub fn cache_exist3(c: &mut Ctx, a: i32, b: i32) -> u32 {
    for i in 0..100 {
        let h = handle(c, i);
        let payload = c.word(h + cache_entry::PAYLOAD);
        if payload != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            return payload;
        }
    }
    0
}

pub fn cache_lock(c: &mut Ctx, a: i32, b: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            let w = c.int(h + cache_entry::STATE);
            c.set_int(h + cache_entry::STATE, w | 7);
            return;
        }
    }
}

pub fn cache_use(c: &mut Ctx, a: i32, b: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            c.set_u8(h + cache_entry::IN_USE, 1);
            cache_to_top(c, a, b);
            let kind = c.i8(h + cache_entry::KIND) as i32;
            let payload = c.word(h + cache_entry::PAYLOAD);
            if kind == 1 {
                call::<()>(c, F_Sg_MemSetType, &[payload.into(), 2i32.into()]);
            } else if kind == 2 {
                call::<()>(c, F_Sg_MemSetType, &[payload.into(), 3i32.into()]);
            }
            return;
        }
    }
}

pub fn cache_unuse(c: &mut Ctx, a: i32, b: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            c.set_u8(h + cache_entry::IN_USE, 0);
            let w = c.int(h + cache_entry::STATE);
            c.set_int(h + cache_entry::STATE, (w & !0xF8) | 0x40);
            let payload = c.word(h + cache_entry::PAYLOAD);
            call::<()>(c, F_Sg_MemSetType, &[payload.into(), 4i32.into()]);
            return;
        }
    }
}

pub fn cache_entry_not_yet(c: &mut Ctx, a: i32, b: i32, notyet: i32) {
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) != 0 && c.int(h + cache_entry::ID) == b && c.i8(h + cache_entry::KIND) as i32 == a {
            c.set_u8(h + cache_entry::NOT_YET, notyet as u8);
            return;
        }
    }
    call::<()>(c, F_Sg_MemDump, &[0i32.into()]);
    let name = call::<u32>(c, F_ch_create_name, &[b.into()]);
    let kind_name = if a == 1 {
        g_CacheKindNameChr
    } else if a == 2 {
        g_CacheKindNameMot
    } else {
        g_CacheAssertEmptyTypeName
    };
    call::<()>(c, F_yiAssert, &[0i32.into(), g_CacheAssertModuleName.into(), g_CacheNotFoundFmt.into(), notyet.into(), name.into(), (b >> 16).into(), kind_name.into()]);
}

pub fn cache_entry(c: &mut Ctx, a: i32, b: i32, ptr: u32) {
    loop {
        for i in 0..100 {
            let h = handle(c, i);
            if c.word(h + cache_entry::PAYLOAD) == 0 {
                c.set_int(h + cache_entry::ID, b);
                c.set_u8(h + cache_entry::KIND, a as u8);
                c.set_u8(h + cache_entry::STATE, 5);
                c.set_word(h + cache_entry::PAYLOAD, ptr);
                c.set_u8(h + cache_entry::IN_USE, 0);
                c.set_u8(h + cache_entry::NOT_YET, 0);
                c.set_u8(h + cache_entry::LOCKED, 0);
                call::<()>(c, F_Sg_MemSetType, &[ptr.into(), 4i32.into()]);
                return;
            }
        }
        if cache_over_flow(c) != 0 {
            return;
        }
    }
}

pub fn cache_init(c: &mut Ctx) {
    for i in 0..100 {
        let h = g_CacheHandles + i as u32 * cache_entry::SIZE;
        c.set_word(g_CacheHandleList + i as u32 * 4, h);
        c.set_word(h + cache_entry::PAYLOAD, 0);
    }
    c.set_int(D_0057F5E0, 0);
}

pub fn cache_sort_sweep_list(c: &mut Ctx, n: i32, desc: i32) {
    for i in 0..n {
        let mut k = i;
        for j in i..n {
            if desc != 0 {
                if sweep_payload(c, k) < sweep_payload(c, j) {
                    k = j;
                }
            } else if sweep_payload(c, j) < sweep_payload(c, k) {
                k = j;
            }
        }
        let ti = c.word(g_CacheSweepList + i as u32 * 4);
        let tk = c.word(g_CacheSweepList + k as u32 * 4);
        c.set_word(g_CacheSweepList + i as u32 * 4, tk);
        c.set_word(g_CacheSweepList + k as u32 * 4, ti);
    }
}

pub fn cache_sweep_bg(c: &mut Ctx, flag: i32) -> i32 {
    let mut count: i32 = 0;
    for i in 0..100 {
        let h = handle(c, i);
        if c.word(h + cache_entry::PAYLOAD) == 0 {
            continue;
        }
        if c.i8(h + cache_entry::LOCKED) != 0 {
            continue;
        }
        if c.i8(h + cache_entry::NOT_YET) != 0 {
            continue;
        }
        let w = c.word(h + cache_entry::STATE);
        if flag != 0 && (w & 0xF8) != 0 {
            // Wait counter, bits 3..7 of the state, goes down by one.
            let wait = (((w >> 3) & 0x1F).wrapping_sub(1)) & 0x1F;
            c.set_word(h + cache_entry::STATE, (w & !0xF8) | (wait << 3));
        } else {
            c.set_word(g_CacheSweepList + count as u32 * 4, h);
            count += 1;
        }
    }
    if count == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_Check, &[g_CacheSrcPath.into(), 0x1F9i32.into()]);
    call::<()>(c, F_Sg_MemRelinkHeap0, &[]);
    cache_sort_sweep_list(c, count, 1);
    for i in 0..count {
        let h = c.word(g_CacheSweepList + i as u32 * 4);
        let old = c.word(h + cache_entry::PAYLOAD);
        let new = call::<u32>(c, F_Sg_MemCache_SlideNextFree, &[old.into()]);
        c.set_word(h + cache_entry::PAYLOAD, new);
        if old != new {
            cache_dump_entry_stub(c, h);
            let kind = c.i8(h + cache_entry::KIND) as i32;
            if kind == 1 {
                call::<()>(c, F_Ch_MoveChrBlk, &[new.into(), old.into()]);
            } else if kind == 2 {
                call::<()>(c, F_Ch_MgrpMove, &[new.into(), old.into()]);
            }
            return 1;
        }
    }
    call::<()>(c, F_Ch_Check, &[g_CacheSrcPath.into(), 0x20Bi32.into()]);
    for i in (1..count).rev() {
        let h = c.word(g_CacheSweepList + i as u32 * 4);
        let old = c.word(h + cache_entry::PAYLOAD);
        let free_ptr = call::<u32>(c, F_Sg_MemCache_SerchFree, &[old.into()]);
        if free_ptr != 0 {
            cache_dump_entry_stub(c, h);
            let new = call::<u32>(c, F_Sg_MemCache_MoveToFree, &[free_ptr.into(), old.into()]);
            c.set_word(h + cache_entry::PAYLOAD, new);
            let kind = c.i8(h + cache_entry::KIND) as i32;
            if kind == 1 {
                call::<()>(c, F_Ch_MoveChrBlk, &[new.into(), old.into()]);
            } else if kind == 2 {
                call::<()>(c, F_Ch_MgrpMove, &[new.into(), old.into()]);
            }
            return 1;
        }
    }
    call::<()>(c, F_Ch_Check, &[g_CacheSrcPath.into(), 0x21Bi32.into()]);
    0
}

pub fn cache_sweep_bg_all(c: &mut Ctx) {
    while cache_sweep_bg(c, 0) != 0 {}
}

pub fn sg_cache_clear(c: &mut Ctx) {
    cache_clear(c);
}

pub fn sg_cache_clear_fast(c: &mut Ctx) {
    cache_clear_fast(c);
}

pub fn sg_cache_dispose_chr(c: &mut Ctx, v: i32) -> i32 {
    cache_dispose(c, 2, v, 1);
    cache_dispose(c, 2, v | 0x10000, 1);
    cache_dispose(c, 2, v | 0x20000, 1);
    cache_dispose(c, 2, v | 0x30000, 1);
    cache_dispose(c, 1, v, 1)
}

game! {
    F_Cache_DumpEntryStub => cache_dump_entry_stub(u32);
    F_Cache_Dump => cache_dump(u32);
    F_func_00110D28 => func_00110d28(i32);
    F_Cache_FreeEntry => cache_free_entry(u32);
    F_Cache_OverFlow => cache_over_flow() -> i32;
    F_Cache_Dispose => cache_dispose(i32, i32, i32) -> i32;
    F_Cache_DisposeAll => cache_dispose_all(i32, i32);
    F_Cache_Clear => cache_clear();
    F_Cache_ClearFast => cache_clear_fast();
    F_Cache_ToTop => cache_to_top(i32, i32) -> i32;
    F_Cache_DisposeCheck => cache_dispose_check();
    F_Cache_ClearCheck => cache_clear_check();
    F_Cache_Exist => cache_exist(i32, i32) -> i32;
    F_Cache_SetLock => cache_set_lock(i32, i32, i32);
    F_Cache_CheckYet => cache_check_yet(i32, i32) -> i32;
    F_Cache_Exist2 => cache_exist2(i32, i32) -> i32;
    F_Cache_Exist3 => cache_exist3(i32, i32) -> u32;
    F_Cache_Lock => cache_lock(i32, i32);
    F_Cache_Use => cache_use(i32, i32);
    F_Cache_Unuse => cache_unuse(i32, i32);
    F_Cache_Entry_NotYet => cache_entry_not_yet(i32, i32, i32);
    F_Cache_Entry => cache_entry(i32, i32, u32);
    F_Cache_Init => cache_init();
    F_Cache_SortSweepList => cache_sort_sweep_list(i32, i32);
    F_Cache_SweepBG => cache_sweep_bg(i32) -> i32;
    F_Cache_SweepBGAll => cache_sweep_bg_all();
    F_Sg_CacheClear => sg_cache_clear();
    F_Sg_CacheClearFast => sg_cache_clear_fast();
    F_Sg_CacheDisposeChr => sg_cache_dispose_chr(i32) -> i32;
}
