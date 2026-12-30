//! Battle effects: effect keys and serials of the characters, status effect slots, effect tables, weapon and magic effects.
use crate::prelude::*;

/// Offsets in the battle character (BtlChr), absolute as in the layout.
mod bc {
    pub const CHR_PTR: u32 = 0x0;
    pub const FLYING: u32 = 0x1c5;
    pub const EFFECT_RESOURCE: u32 = 0x4c;
    pub const DEATH_EFFECT_ACTIVE: u32 = 0xb7;
    pub const SUMMONER_ID: u32 = 0x391;
    pub const USING_OVERDRIVE: u32 = 0x280;
    pub const ATTACK_ELEMENTS: u32 = 0x299;
    pub const STATUS_FLAGS: u32 = 0x2c6;
    pub const STATUS_TURNS: u32 = 0x2c8;
    pub const STATUS_FLAGS2: u32 = 0x2d6;
    pub const STATUS_COLOR: u32 = 0x3b8;
    pub const SHOWN_STATUS_COLOR: u32 = 0x3bc;
    pub const DEATH_CAUSE: u32 = 0x3c1;
    pub const CONDITION_ESCAPED: u32 = 0xa8d;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const EFFECT_TARGET_FLAG: u32 = 0xa9a;
    pub const ACTION_KIND: u32 = 0xaaa;
    pub const FACF: u32 = 0xacf;
    pub const MAGIC_EFFECT_GROUND: u32 = 0xad0;
    pub const MAGIC_EFFECT_WATER: u32 = 0xad1;
    pub const NORMAL_EFFECT_COUNT: u32 = 0xad2;
    pub const HIT_EFFECT_COUNT: u32 = 0xad3;
    pub const STONE_EFFECT_DONE: u32 = 0xad7;
    pub const SHARED_EFFECT_SERIAL: u32 = 0xade;
    pub const STATUS_EFFECT_SERIAL: u32 = 0xae0;
    pub const CHR_EFFECT_SERIAL: u32 = 0xae2;
    pub const MAGIC_START_EFFECT_SERIAL: u32 = 0xae4;
    pub const REFLECT_EFFECT_SERIAL: u32 = 0xae6;
    pub const PAD_AE8: u32 = 0xae8;
    pub const NEXT_EFFECT_SERIAL: u32 = 0xaea;
    pub const STATUS_EFFECTS: u32 = 0xaf0;
    pub const WEAPON_EFFECTS: u32 = 0xb50;
    pub const PRAYER_EFFECT_ID: u32 = 0xb60;
    pub const REFLECT_EFFECT_KEY: u32 = 0xb64;
    pub const MAGIC_SOUND: u32 = 0xc36;
}

/// Offsets in the battle game state (GameState `btl`).
mod gs {
    pub const BATTLE_EFFECT: u32 = 0x8c;
    pub const BATTLE_PHASE: u32 = 0x10;
    pub const COMMAND_END_PENDING: u32 = 0x1753;
    pub const ENCOUNT_EFFECT_KEY: u32 = 0x1754;
    pub const ENCOUNT_EFFECT_SERIAL: u32 = 0x1758;
    pub const EFFECT_CAMERAS: u32 = 0x195c;
    pub const NEXT_EFFECT_COUNT: u32 = 0x2028;
    pub const UNDERWATER: u32 = 0x20fe;
    pub const SUMMONER: u32 = 0x2118;
}

/// Offsets of BattleStatusEffect (4 bytes each).
mod status {
    pub const EFFECT_ID: u32 = 0x0;
    pub const ALTERNATE_ID: u32 = 0x1;
    pub const SLOT: u32 = 0x2;
    pub const FLAGS: u32 = 0x3;
    pub const SIZE: u32 = 4;
}

/// Offsets of BattleActionData.
mod act {
    pub const ATTACK_FLAGS: u32 = 0x20;
    pub const DAMAGE_FLAGS: u32 = 0x23;
    pub const RATE: u32 = 0x2e;
    pub const TURNS: u32 = 0x47;
    pub const STATUS_MASK: u32 = 0x54;
}

/// Offsets of BattleEffectTables.
mod tables {
    pub const TIMED: u32 = 0x0;
}

const SKIP_EFFECT: u8 = 0x10;
const GROUP_80: u8 = 0x80;
const ST_ZOMBIE: i32 = 1;
const ST_BERSERK: i32 = 9;
const ST2_SHIELD: i32 = 6;
const ST2_CURSE: i32 = 10;
const ST2_SENTINEL: i32 = 13;
const TURN_HASTE: u32 = 11;
const TURN_SLOW: u32 = 12;

/// The character (BtlChr) of a battle id.
fn chr_of(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetChr, &[id.into()])
}

/// Element `i` of an array of 4-byte entries.
fn entry(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(4))
}

pub fn ms_effect_get_last_magic_num(c: &mut Ctx) -> i32 {
    c.int(g_BtlLastMagic2)
}

pub fn ms_effect_get_last_magic_num2(c: &mut Ctx, id: i32) -> i32 {
    let mut r = -1;
    // The kind is the second byte of the key (little endian).
    if (((id as u32) >> 8) as u8) == 2 {
        r = c.int(g_BtlLastMagic2);
    }
    r
}

pub fn ms_effect_get_target_flag(c: &mut Ctx, id: u8) -> i8 {
    let chr = chr_of(c, id as i32);
    c.i8(chr + bc::EFFECT_TARGET_FLAG)
}

pub fn ms_get_summoner_num(c: &mut Ctx, id: i32) -> i32 {
    let chr = chr_of(c, (id as u8) as i32);
    c.u8(chr + bc::SUMMONER_ID) as i32
}

pub fn ms_get_anima_chain_off(c: &mut Ctx) -> i8 {
    c.i8(g_BtlAnimaChainOff)
}

pub fn ms_effect_camera_clear_handles(c: &mut Ctx) {
    for i in (0..8u32).rev() {
        c.set_int(btl + gs::EFFECT_CAMERAS + i * 4, 0);
    }
}

pub fn ms_effect_camera_end(c: &mut Ctx, flag: i32) {
    for i in 0..8u32 {
        let h = c.int(btl + gs::EFFECT_CAMERAS + i * 4);
        if h != 0 {
            call::<i32>(c, F_MsCameraFree, &[h.into()]);
            c.set_int(btl + gs::EFFECT_CAMERAS + i * 4, 0);
        }
    }
    if flag == 0 && c.i8(btl + gs::BATTLE_PHASE) != 0 && c.u8(btl + gs::COMMAND_END_PENDING) != 0 {
        c.set_u8(btl + gs::COMMAND_END_PENDING, 0);
        call::<i32>(
            c,
            F_MsAtelRequestCamera,
            &[
                0i32.into(),
                0i32.into(),
                0x1Ci32.into(),
                0xFFFFi32.into(),
                1i32.into(),
                1i32.into(),
                0i32.into(),
                0i32.into(),
            ],
        );
    }
}

pub fn ms_effect_camera_get(c: &mut Ctx, a: i32, idx: u32, cc: i32) -> i32 {
    let mut r = 0;
    if idx < 8 {
        let slot = btl + gs::EFFECT_CAMERAS + idx * 4;
        r = c.int(slot);
        if r == 0 {
            r = call::<i32>(c, F_MsCameraGet, &[a.into(), idx.into(), cc.into()]);
            c.set_int(slot, r);
        }
    }
    r
}

pub fn ms_effect_sep_clear_all(c: &mut Ctx) {
    call::<()>(c, F_op_oef2_sep_free_all, &[0xFFFFi32.into()]);
}

pub fn ms_effect_force_free(c: &mut Ctx, a: i32) {
    if a != 0x29F {
        call::<()>(c, F_op_ovl_effect_forced_free, &[]);
    } else {
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_FlushCache, &[2i32.into()]);
        let f = c.word(0x1B00020);
        let id = c.int(g_MsEventEffectId);
        call::<()>(c, f, &[id.into()]);
    }
}

pub fn ms_effect_check_target(c: &mut Ctx, mask: i32) -> i32 {
    let mut n = 0;
    let mut bits = 0;
    for i in 0..31i32 {
        if ((mask >> i) & 1) != 0 {
            n += 1;
            let chr = chr_of(c, i);
            if c.i8(chr + bc::EFFECT_TARGET_FLAG) != 0 {
                bits |= 1 << i;
            }
        }
    }
    if n <= 1 {
        mask
    } else {
        bits
    }
}

pub fn ms_et_effect_number(c: &mut Ctx, mut p: u32, mut n: i32) -> i32 {
    while c.u8(p + status::EFFECT_ID) != 0 || c.u8(p + status::ALTERNATE_ID) != 0 || c.u8(p + status::SLOT) != 0 {
        if c.u8(p + status::EFFECT_ID) != 0xFF {
            c.set_u8(p + status::SLOT, n as u8);
            n += 1;
            if n >= 0x19 {
                call::<()>(c, F_MsBattleError, &[g_MsEtEffectIdErrMsg.into()]);
            }
        }
        p += status::SIZE;
    }
    n
}

pub fn ms_et_effect_init(c: &mut Ctx) {
    let r = ms_et_effect_number(c, g_StatusTable, 0);
    let r = ms_et_effect_number(c, g_BtlEffectTables + tables::TIMED, r);
    ms_et_effect_number(c, g_StatusTable2, r);
}

pub fn ms_et_effect_read_init(c: &mut Ctx) {
    c.set_word(g_MsEtEffectBuf, 0);
}

pub fn ms_et_effect_read_tex(c: &mut Ctx) {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(cd + 0x10);
    call::<i16>(c, f10, &[0xDi32.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f14 = c.word(cd + 0x14);
    let size = call::<i32>(c, f14, &[6i32.into()]);
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let buf = call::<u32>(
        c,
        F_user_malloc,
        &[size.into(), 5i32.into(), g_MsEtEffectTexMemLabel.into(), (-1i32).into()],
    );
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read = c.word(cd);
    call::<i32>(c, read, &[6i32.into(), buf.into(), 0i32.into(), 0i32.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f8 = c.word(cd + 0x8);
    call::<i32>(c, f8, &[0i32.into()]);
    call::<()>(c, F_op_et_battle_tex_load, &[buf.into()]);
    call::<()>(c, F_user_free, &[buf.into(), 5i32.into()]);
}

pub fn ms_et_effect_read(c: &mut Ctx) {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(cd + 0x10);
    call::<i16>(c, f10, &[0xDi32.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f14 = c.word(cd + 0x14);
    if call::<i32>(c, f14, &[7i32.into()]) > 0x50FF0 {
        call::<()>(c, F_MsBattleError, &[g_MsEtEffectMemOverErrMsg.into()]);
    }
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let buf = call::<u32>(
        c,
        F_user_malloc,
        &[0x50FF0i32.into(), 5i32.into(), g_MsEtEffectDataMemLabel.into(), (-1i32).into()],
    );
    c.set_word(g_MsEtEffectBuf, buf);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read = c.word(cd);
    let b = c.word(g_MsEtEffectBuf);
    call::<i32>(c, read, &[7i32.into(), b.into(), 0i32.into(), 0i32.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f8 = c.word(cd + 0x8);
    call::<i32>(c, f8, &[0i32.into()]);
    let b = c.word(g_MsEtEffectBuf);
    call::<()>(c, F_op_et_battle_init, &[b.into()]);
}

pub fn ms_et_effect_set(c: &mut Ctx) {
    call::<()>(c, F_op_et_battle_effect_init, &[]);
    let b = c.word(g_MsEtEffectBuf);
    c.set_word(g_BtlEffectData, b);
}

pub fn ms_et_effect_stop(c: &mut Ctx) {
    if c.word(g_MsEtEffectBuf) != 0 {
        call::<()>(c, F_op_et_battle_effect_free, &[]);
    }
}

pub fn ms_et_effect_free(c: &mut Ctx) {
    if c.word(g_MsEtEffectBuf) != 0 {
        call::<()>(c, F_op_et_battle_effect_free, &[]);
        let b = c.word(g_MsEtEffectBuf);
        call::<()>(c, F_user_free, &[b.into(), 5i32.into()]);
        c.set_word(g_MsEtEffectBuf, 0);
        c.set_word(g_BtlEffectData, 0);
    }
}

pub fn ms_status_effect(c: &mut Ctx, id: i32, chr: u32, e: u32, on: i32, w: u32) {
    if c.u8(e + status::EFFECT_ID) != 0xFF {
        let k = c.u8(e + status::SLOT) as u32;
        let flags = c.u8(e + status::FLAGS);
        let mut eff = c.word(w + k * 4);
        if on != 0 {
            if eff == 0 {
                let ser = c.u16(chr + bc::STATUS_EFFECT_SERIAL) as i32;
                eff = call::<u32>(c, F_MsGetEffID, &[ser.into(), 3i32.into(), id.into()]);
                let next = c.u16(chr + bc::STATUS_EFFECT_SERIAL).wrapping_add(1);
                c.set_u16(chr + bc::STATUS_EFFECT_SERIAL, next);
                let b = if c.i8(btl + gs::UNDERWATER) != 0 {
                    c.u8(e + status::ALTERNATE_ID)
                } else {
                    c.u8(e + status::EFFECT_ID)
                };
                if (flags & SKIP_EFFECT) == 0 {
                    let h = c.word(btl + gs::BATTLE_EFFECT);
                    call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), (b as i32).into(), eff.into()]);
                    c.set_word(w + k * 4, eff);
                }
            }
        } else if eff != 0 {
            call::<()>(c, F_op_et_eff_off_signal, &[eff.into()]);
            c.set_word(w + k * 4, 0);
        }
    }
}

pub fn ms_status_effect_reflect(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    let chr = chr_of(c, id);
    if c.int(chr + bc::REFLECT_EFFECT_KEY) == 0 {
        let ser = c.u16(chr + bc::REFLECT_EFFECT_SERIAL) as i32;
        r = call::<u32>(c, F_MsGetEffID, &[ser.into(), 9i32.into(), id.into()]) as i32;
        let next = c.u16(chr + bc::REFLECT_EFFECT_SERIAL).wrapping_add(1);
        c.set_u16(chr + bc::REFLECT_EFFECT_SERIAL, next);
        let h = c.word(g_BtlEffectData);
        call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), 0xFi32.into(), r.into()]);
        c.set_int(chr + bc::REFLECT_EFFECT_KEY, r);
    }
    r
}

pub fn ms_et_effect_encount(c: &mut Ctx, a: i32, v: u32) -> u32 {
    let mut r: u32 = 0;
    if c.int(btl + gs::ENCOUNT_EFFECT_KEY) == 0 {
        call::<u32>(c, F_MsRegSEplay2, &[0xFFi32.into(), v.into()]);
        let ser = c.u8(btl + gs::ENCOUNT_EFFECT_SERIAL) as i32;
        r = call::<u32>(c, F_MsGetEffID, &[ser.into(), 10i32.into(), 0i32.into()]);
        let next = c.u8(btl + gs::ENCOUNT_EFFECT_SERIAL).wrapping_add(1);
        c.set_u8(btl + gs::ENCOUNT_EFFECT_SERIAL, next);
        call::<()>(c, F_op_et_encount_effect_on, &[a.into(), r.into()]);
        c.set_word(btl + gs::ENCOUNT_EFFECT_KEY, r);
    }
    r
}

pub fn ms_et_critical_effect(c: &mut Ctx, id: i32, _unused: i32) -> u32 {
    let chr = chr_of(c, id);
    let ser = c.u16(chr + bc::SHARED_EFFECT_SERIAL) as i32;
    let r = call::<u32>(c, F_MsGetEffID, &[ser.into(), 0xCi32.into(), id.into()]);
    let next = c.u16(chr + bc::SHARED_EFFECT_SERIAL).wrapping_add(1);
    c.set_u16(chr + bc::SHARED_EFFECT_SERIAL, next);
    let h = c.word(g_BtlEffectData);
    call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), 0x36i32.into(), r.into()]);
    r
}

pub fn ms_status_effect_check(c: &mut Ctx, id: i32) {
    let chr = chr_of(c, id);
    if c.i8(chr + bc::CONDITION_ESCAPED) == 0 {
        for i in 0..12i32 {
            let on = ((c.u16(chr + bc::STATUS_FLAGS) as i32) >> i) & 1;
            ms_status_effect(c, id, chr, entry(g_StatusTable, i), on, chr + bc::STATUS_EFFECTS);
        }
        let b = chr + bc::STATUS_TURNS;
        for i in 0..13i32 {
            let on = c.u8(b + i as u32) as i32;
            ms_status_effect(
                c,
                id,
                chr,
                entry(g_BtlEffectTables + tables::TIMED, i),
                on,
                chr + bc::STATUS_EFFECTS,
            );
        }
        for i in 0..16i32 {
            let on = ((c.u16(chr + bc::STATUS_FLAGS2) as i32) >> i) & 1;
            ms_status_effect(c, id, chr, entry(g_StatusTable2, i), on, chr + bc::STATUS_EFFECTS);
        }
    }
    let v = ms_get_color_status(c, id);
    c.set_int(chr + bc::STATUS_COLOR, v);
    let chr_ptr = c.word(chr + bc::CHR_PTR);
    let shown = c.int(chr + bc::SHOWN_STATUS_COLOR);
    if v != shown && chr_ptr != 0 {
        call::<()>(c, F_op_et_astatus_effect_change, &[chr_ptr.into(), v.into()]);
    }
    c.set_int(chr + bc::SHOWN_STATUS_COLOR, v);
}

pub fn ms_set_hit_flag_effect(c: &mut Ctx, _unused0: i32, arg1: i32, arg2: i32) -> i32 {
    let mut state0 = 0;
    if arg2 != 0 {
        if (arg2 & 0x20) != 0 {
            state0 = 1;
            ms_set_chr_effect_next(c, arg1, 0, 0xD);
        }
        if (arg2 & 0x40) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 0xE);
        }
        if (arg2 & 0x8) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 0x15);
        }
        if (arg2 & 0x10) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 0x4B);
        }
        if (arg2 & 0x200) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 2);
        }
        if (arg2 & 0x400) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 3);
        }
        if (arg2 & 0x800) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 4);
        }
        if (arg2 & 0x1000) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 5);
        }
        if (arg2 & 0x2000) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 6);
        }
        if (arg2 & 0x4000) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 7);
        }
        if (arg2 & 0x8000) != 0 {
            state0 += 1;
            ms_set_chr_effect_next(c, arg1, 0, 0x49);
        }
    }
    state0
}

pub fn ms_status_effect_clear(c: &mut Ctx, id: i32) -> i32 {
    let chr = chr_of(c, id);
    let mut n = 0;
    for k in 0..24u32 {
        let p = chr + bc::STATUS_EFFECTS + k * 4;
        let v = c.int(p);
        if v != 0 {
            n += 1;
            call::<()>(c, F_op_et_eff_off_signal, &[v.into()]);
            c.set_int(p, 0);
        }
    }
    n
}

pub fn ms_set_chr_effect8(c: &mut Ctx, a: i32, b: i32, cc: i32, _unused: i32) -> i32 {
    if ms_set_chr_effect(c, a, b, 8, cc, 1) != 0 {
        let chr = chr_of(c, a);
        let next = c.u8(chr + bc::HIT_EFFECT_COUNT).wrapping_add(1);
        c.set_u8(chr + bc::HIT_EFFECT_COUNT, next);
        return 1;
    }
    0
}

pub fn ms_set_common_effect7(c: &mut Ctx, id: i32, a: i32, b: i32) -> i32 {
    let mut r = 0;
    let chr = chr_of(c, id);
    let ser = c.u16(chr + bc::SHARED_EFFECT_SERIAL) as i32;
    let v = call::<u32>(c, F_MsGetEffID, &[ser.into(), 7i32.into(), id.into()]);
    let next = c.u16(chr + bc::SHARED_EFFECT_SERIAL).wrapping_add(1);
    c.set_u16(chr + bc::SHARED_EFFECT_SERIAL, next);
    let h = c.word(g_BtlEffectData);
    if call::<i32>(c, F_op_et_eff, &[h.into(), a.into(), b.into(), v.into()]) > 0 {
        let n = c.u8(chr + bc::NORMAL_EFFECT_COUNT).wrapping_add(1);
        c.set_u8(chr + bc::NORMAL_EFFECT_COUNT, n);
        r = 1;
    }
    r
}

pub fn ms_set_common_effect8(c: &mut Ctx, id: i32, a: i32, b: i32) -> i32 {
    let mut r = 0;
    let chr = chr_of(c, id);
    let ser = c.u16(chr + bc::SHARED_EFFECT_SERIAL) as i32;
    let v = call::<u32>(c, F_MsGetEffID, &[ser.into(), 8i32.into(), id.into()]);
    let next = c.u16(chr + bc::SHARED_EFFECT_SERIAL).wrapping_add(1);
    c.set_u16(chr + bc::SHARED_EFFECT_SERIAL, next);
    let h = c.word(g_BtlEffectData);
    if call::<i32>(c, F_op_et_eff, &[h.into(), a.into(), b.into(), v.into()]) > 0 {
        let n = c.u8(chr + bc::HIT_EFFECT_COUNT).wrapping_add(1);
        c.set_u8(chr + bc::HIT_EFFECT_COUNT, n);
        r = 1;
    }
    r
}

pub fn ms_set_chr_effect_next(c: &mut Ctx, id: i32, a: i32, b: i32) -> i32 {
    let mut r = 0;
    let chr = chr_of(c, id);
    let ser = c.u16(chr + bc::NEXT_EFFECT_SERIAL) as i32;
    let v = call::<u32>(c, F_MsGetEffID, &[ser.into(), 14i32.into(), id.into()]);
    let next = c.u16(chr + bc::NEXT_EFFECT_SERIAL).wrapping_add(1);
    c.set_u16(chr + bc::NEXT_EFFECT_SERIAL, next);
    let h = c.word(btl + gs::BATTLE_EFFECT);
    if call::<i32>(c, F_op_et_eff, &[h.into(), a.into(), b.into(), v.into()]) > 0 {
        let n = c.int(btl + gs::NEXT_EFFECT_COUNT).wrapping_add(1);
        c.set_int(btl + gs::NEXT_EFFECT_COUNT, n);
        r = 1;
    }
    r
}

pub fn ms_set_steal_effect(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_effect_next(c, a, 0, if b == 0 { 9 } else { 10 })
}

pub fn ms_set_steal_gill_effect(c: &mut Ctx, a: i32, b: i32) -> i32 {
    ms_set_chr_effect_next(c, a, 0, if b == 0 { 0x4C } else { 0x4D })
}

pub fn ms_set_chr_effect(c: &mut Ctx, a: i32, b: i32, kind: i32, d: i32, e: i32) -> i32 {
    if a != 0xFF {
        let chr = chr_of(c, a);
        let ser: u16 = if kind == 1 {
            let s = c.u16(chr + bc::CHR_EFFECT_SERIAL);
            c.set_u16(chr + bc::CHR_EFFECT_SERIAL, s.wrapping_add(1));
            s
        } else {
            let s = c.u16(chr + bc::SHARED_EFFECT_SERIAL);
            c.set_u16(chr + bc::SHARED_EFFECT_SERIAL, s.wrapping_add(1));
            s
        };
        let temp17 = call::<u32>(c, F_MsGetEffID, &[(ser as i32).into(), kind.into(), a.into()]);
        let mut res: u32 = 0;
        if e == 0 || c.i8(g_BtlNoChrEffectResource) == 0 {
            res = c.word(chr + bc::EFFECT_RESOURCE);
        }
        let r = call::<i32>(c, F_op_et_eff, &[res.into(), b.into(), d.into(), (temp17 as i32).into()]);
        if r > 0 {
            return temp17 as i32;
        }
    }
    0
}

pub fn ms_pause_chr_effect(c: &mut Ctx, id: i32, on: i32) -> i32 {
    let chr = chr_of(c, id);
    let p = c.word(chr + bc::CHR_PTR);
    if c.word(chr + bc::EFFECT_RESOURCE) != 0 {
        if p == 0 {
            return 0;
        }
        if on != 0 {
            call::<i32>(c, F_op_et_bindeff_draw_on, &[p.into()]);
        } else {
            call::<i32>(c, F_op_et_bindeff_draw_off, &[p.into()]);
        }
        return 1;
    }
    0
}

pub fn ms_pause_chr_effect_all(c: &mut Ctx, a: i32) -> i32 {
    let mut sum = 0;
    for i in 0..31i32 {
        sum += ms_pause_chr_effect(c, i, a);
    }
    sum
}

pub fn ms_et_bind_eff2(c: &mut Ctx, key: u32) {
    call::<()>(c, F_op_et_bindeff2, &[key.into()]);
}

pub fn ms_check_stat(c: &mut Ctx, i: i32) -> u8 {
    c.u8(entry(g_StatusTable, i) + status::FLAGS)
}

pub fn ms_check_stat_count(c: &mut Ctx, i: i32) -> u8 {
    c.u8(entry(g_BtlEffectTables + tables::TIMED, i) + status::FLAGS)
}

pub fn ms_check_stat2(c: &mut Ctx, i: i32) -> u8 {
    c.u8(entry(g_StatusTable2, i) + status::FLAGS)
}

pub fn ms_check_wrong_status(c: &mut Ctx, p: u32) -> i32 {
    let attack = c.u16(p + act::ATTACK_FLAGS) as i32;
    if ((attack >> 4) & 1) == 0 {
        if (c.u8(p + act::DAMAGE_FLAGS) & 7) != 0 {
            return -1;
        }
        let b1 = p + act::RATE;
        for i in 0..12i32 {
            let v1 = c.u8(b1 + i as u32) as i32;
            if v1 > 0 && (c.u8(entry(g_StatusTable, i) + status::FLAGS) & GROUP_80) != 0 {
                return -1;
            }
        }
        let b1 = p + act::RATE + 12;
        for i in 0..13i32 {
            let v1 = c.u8(b1 + i as u32) as i32;
            let v2 = c.u8(p + act::TURNS + i as u32) as i32;
            if v1 > 0 && v2 > 0 && (c.u8(entry(g_BtlEffectTables + tables::TIMED, i) + status::FLAGS) & GROUP_80) != 0 {
                return -1;
            }
        }
        for i in 0..16i32 {
            let m = ((c.u16(p + act::STATUS_MASK) as i32) >> i) & 1;
            if m > 0 && (c.u8(entry(g_StatusTable2, i) + status::FLAGS) & GROUP_80) != 0 {
                return -1;
            }
        }
    }
    0
}

pub fn ms_magic_effect_set(c: &mut Ctx, a: i32, chr: u32) {
    let monster = call::<i32>(c, F_MsGetRamChrMonster, &[a.into()]);
    let (x, y): (u8, u8) = if monster != 0 { (0x37, 0x38) } else { (0x1E, 0x1F) };
    c.set_u8(chr + bc::MAGIC_EFFECT_GROUND, x);
    c.set_u8(chr + bc::MAGIC_EFFECT_WATER, y);
}

pub fn ms_magic_effect_start(c: &mut Ctx, id: i32, v: i32) -> i32 {
    if id == 0xFF {
        return 0;
    }
    let chr = chr_of(c, id);
    if c.int(chr + bc::PRAYER_EFFECT_ID) == 0 && c.u8(chr + bc::FACF) != 0 {
        let water_or_fly = c.i8(btl + gs::UNDERWATER) != 0 || c.i8(chr + bc::FLYING) != 0;
        let mut effect: u8;
        if v == 0 {
            if water_or_fly {
                effect = 0x35;
                if c.u8(chr + bc::USING_OVERDRIVE) == 0 {
                    effect = c.u8(chr + bc::MAGIC_EFFECT_WATER);
                }
            } else {
                effect = 0x34;
                if c.u8(chr + bc::USING_OVERDRIVE) == 0 {
                    effect = c.u8(chr + bc::MAGIC_EFFECT_GROUND);
                }
            }
        } else if water_or_fly {
            effect = 0x21;
        } else {
            effect = 0x20;
        }
        if effect != 0 {
            let mut key: u32 = 0;
            let mut other: u32 = 0;
            match effect {
                0x34 | 0x35 => key = 0x3E,
                0x20 | 0x21 => {
                    key = 0x1A;
                    let s = c.i8(btl + gs::SUMMONER) as i32;
                    other = chr_of(c, s);
                }
                0x1E | 0x1F | 0x37 | 0x38 => key = 0x19,
                _ => {}
            }
            call::<i32>(c, F_MsRegSEplay, &[id.into(), key.into()]);
            let ser = c.u16(chr + bc::MAGIC_START_EFFECT_SERIAL) as i32;
            let temp19 = call::<u32>(c, F_MsGetEffID, &[ser.into(), 5i32.into(), id.into()]);
            c.set_u16(chr + bc::MAGIC_SOUND, key as u16);
            let next = c.u16(chr + bc::MAGIC_START_EFFECT_SERIAL).wrapping_add(1);
            c.set_u16(chr + bc::MAGIC_START_EFFECT_SERIAL, next);
            if other != 0 {
                c.set_u16(other + bc::MAGIC_SOUND, key as u16);
            }
            let h = c.word(btl + gs::BATTLE_EFFECT);
            call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), (effect as i32).into(), temp19.into()]);
            c.set_int(chr + bc::PRAYER_EFFECT_ID, temp19 as i32);
        }
        return -1;
    }
    -1
}

pub fn ms_magic_effect_end(c: &mut Ctx, id: i32) -> i32 {
    if id == 0xFF {
        return 0;
    }
    let chr = chr_of(c, id);
    if c.i8(chr + bc::ACTION_KIND) == 8 {
        ms_magic_effect_end(c, 0x10);
        ms_magic_effect_end(c, 0x11);
    }
    let prayer = c.int(chr + bc::PRAYER_EFFECT_ID);
    if prayer != 0 {
        call::<()>(c, F_op_et_prayeff_send_read_through, &[prayer.into()]);
        c.set_int(chr + bc::PRAYER_EFFECT_ID, 0);
        return -1;
    }
    0
}

pub fn ms_set_weapon_effect_attribute(c: &mut Ctx, id: i32, chr: u32) -> i32 {
    let mut count = 0;
    if c.i8(chr + bc::CONDITION_ESCAPED) == 0 {
        let attr = c.u8(chr + bc::ATTACK_ELEMENTS) as i32;
        for i in 0..4usize {
            let (on, eff_type): (i32, i32) = match i {
                0 => (attr & 1, 0x3C),
                1 => ((attr >> 1) & 1, 0x3D),
                2 => ((attr >> 2) & 1, 0x3E),
                _ => ((attr >> 3) & 1, 0x3F),
            };
            let slot = chr + bc::WEAPON_EFFECTS + (i as u32) * 4;
            if on != 0 && c.word(slot) == 0 {
                let ser = c.u16(chr + bc::PAD_AE8) as i32;
                let eff = call::<u32>(c, F_MsGetEffID, &[ser.into(), 13i32.into(), id.into()]);
                let next = c.u16(chr + bc::PAD_AE8).wrapping_add(1);
                c.set_u16(chr + bc::PAD_AE8, next);
                let h = c.word(btl + gs::BATTLE_EFFECT);
                if call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), eff_type.into(), eff.into()]) > 0 {
                    c.set_word(slot, eff);
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn ms_reset_weapon_effect_attribute(c: &mut Ctx, _unused: i32, chr: u32) -> i32 {
    let mut n = 0;
    for k in 0..4u32 {
        let p = chr + bc::WEAPON_EFFECTS + k * 4;
        let v = c.int(p);
        if v != 0 {
            n += 1;
            call::<()>(c, F_op_et_eff_off_signal, &[v.into()]);
            c.set_int(p, 0);
        }
    }
    n
}

pub fn ms_get_color_status(c: &mut Ctx, id: i32) -> i32 {
    let chr = chr_of(c, (id as u8) as i32);
    let mut f = ((c.u16(chr + bc::STATUS_FLAGS) as i32) >> ST_ZOMBIE) & 1;
    if c.i8(chr + bc::CONDITION_STONE) != 0 {
        f |= 2;
    }
    if ((c.u16(chr + bc::STATUS_FLAGS) as i32) >> ST_BERSERK) & 1 != 0 {
        f |= 4;
    }
    if c.u8(chr + bc::STATUS_TURNS + TURN_HASTE) != 0 {
        f |= 8;
    }
    if c.u8(chr + bc::STATUS_TURNS + TURN_SLOW) != 0 {
        f |= 0x10;
    }
    if ((c.u16(chr + bc::STATUS_FLAGS2) as i32) >> ST2_CURSE) & 1 != 0 {
        f |= 0x20;
    }
    f
}

pub fn ms_effect_send_signal(c: &mut Ctx, id: i32, b: i32) {
    let p = call::<u32>(c, F_MsGetChrHandle, &[id.into()]);
    if p != 0 {
        call::<()>(c, F_op_et_bindeff_send_common_signal, &[p.into(), b.into()]);
    }
}

pub fn ms_effect_set_guard(c: &mut Ctx, id: i32) -> i32 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let mut a: i32 = -1;
        let mut b: i32 = -1;
        let chr = chr_of(c, id);
        if ((c.u16(chr + bc::STATUS_FLAGS2) as i32) >> ST2_SHIELD) & 1 != 0 {
            a = 0x77;
            b = 0x48;
        }
        if ((c.u16(chr + bc::STATUS_FLAGS2) as i32) >> ST2_SENTINEL) & 1 != 0 {
            a = 0x77;
            b = 0x4A;
        }
        if a >= 0 {
            call::<i32>(c, F_MsRegSEplay, &[id.into(), a.into()]);
        }
        if b >= 0 {
            ms_set_common_effect8(c, id, 0, b);
        }
    }
    0
}

pub fn ms_death_effect_start(c: &mut Ctx, id: i32, kind: i32) -> i32 {
    if id != 0xFF {
        let mut eff: i32 = 0;
        let mut ty: i32 = 4;
        let chr = chr_of(c, id);
        let mut kind = kind;
        if c.u8(chr + bc::DEATH_CAUSE) == 3 {
            kind = 1;
        }
        let mut se: i32 = 0;
        match kind {
            0 | 1 | 6 => {}
            2 => {
                eff = 0x29;
                se = 0x4C;
            }
            3 => {
                eff = 0x2A;
                se = 0x1C;
            }
            4 => {
                eff = 0x2B;
                se = 0x1B;
            }
            5 => {
                eff = 0x2C;
                se = 0x49;
            }
            8 => {
                eff = 0x2C;
            }
            7 => {
                c.set_u8(chr + bc::STONE_EFFECT_DONE, 0);
                eff = 0x39;
                se = 0x58;
                ty = 15;
            }
            _ => {}
        }
        if se != 0 {
            call::<i32>(c, F_MsRegSEplay, &[id.into(), se.into()]);
        }
        if eff != 0 {
            let ser = c.u16(chr + bc::SHARED_EFFECT_SERIAL) as i32;
            let eff_id = call::<u32>(c, F_MsGetEffID, &[ser.into(), ty.into(), id.into()]);
            c.set_u8(chr + bc::DEATH_EFFECT_ACTIVE, 1);
            let next = c.u16(chr + bc::SHARED_EFFECT_SERIAL).wrapping_add(1);
            c.set_u16(chr + bc::SHARED_EFFECT_SERIAL, next);
            let h = c.word(btl + gs::BATTLE_EFFECT);
            call::<i32>(c, F_op_et_eff, &[h.into(), 0i32.into(), eff.into(), eff_id.into()]);
            return 1;
        }
    }
    0
}

pub fn ms_death_se_fade_all(c: &mut Ctx, a: i32) {
    call::<i32>(c, F_MsRegSEfade, &[0i32.into(), 0x1Ci32.into(), a.into()]);
    call::<i32>(c, F_MsRegSEfade, &[0i32.into(), 0x1Bi32.into(), a.into()]);
}

game! {
    F_MsEffectGetLastMagicNum => ms_effect_get_last_magic_num() -> i32;
    F_MsEffectGetLastMagicNum2 => ms_effect_get_last_magic_num2(i32) -> i32;
    F_MsEffectGetTargetFlag => ms_effect_get_target_flag(u8) -> i8;
    F_MsGetSummonerNum => ms_get_summoner_num(i32) -> i32;
    F_MsGetAnimaChainOff => ms_get_anima_chain_off() -> i8;
    F_MsEffectCameraClearHandles => ms_effect_camera_clear_handles();
    F_MsEffectCameraEnd => ms_effect_camera_end(i32);
    F_MsEffectCameraGet => ms_effect_camera_get(i32, u32, i32) -> i32;
    F_MsEffectSepClearAll => ms_effect_sep_clear_all();
    F_MsEffectForceFree => ms_effect_force_free(i32);
    F_MsEffectCheckTarget => ms_effect_check_target(i32) -> i32;
    F_MsEtEffectNumber => ms_et_effect_number(u32, i32) -> i32;
    F_MsEtEffectInit => ms_et_effect_init();
    F_MsEtEffectReadInit => ms_et_effect_read_init();
    F_MsEtEffectReadTex => ms_et_effect_read_tex();
    F_MsEtEffectRead => ms_et_effect_read();
    F_MsEtEffectSet => ms_et_effect_set();
    F_MsEtEffectStop => ms_et_effect_stop();
    F_MsEtEffectFree => ms_et_effect_free();
    F_MsStatusEffect => ms_status_effect(i32, u32, u32, i32, u32);
    F_MsStatusEffectReflect => ms_status_effect_reflect(i32) -> i32;
    F_MsEtEffectEncount => ms_et_effect_encount(i32, u32) -> u32;
    F_MsEtCriticalEffect => ms_et_critical_effect(i32, i32) -> u32;
    F_MsStatusEffectCheck => ms_status_effect_check(i32);
    F_MsSetHitFlagEffect => ms_set_hit_flag_effect(i32, i32, i32) -> i32;
    F_MsStatusEffectClear => ms_status_effect_clear(i32) -> i32;
    F_MsSetChrEffect8 => ms_set_chr_effect8(i32, i32, i32, i32) -> i32;
    F_MsSetCommonEffect7 => ms_set_common_effect7(i32, i32, i32) -> i32;
    F_MsSetCommonEffect8 => ms_set_common_effect8(i32, i32, i32) -> i32;
    F_MsSetChrEffectNext => ms_set_chr_effect_next(i32, i32, i32) -> i32;
    F_MsSetStealEffect => ms_set_steal_effect(i32, i32) -> i32;
    F_MsSetStealGillEffect => ms_set_steal_gill_effect(i32, i32) -> i32;
    F_MsSetChrEffect => ms_set_chr_effect(i32, i32, i32, i32, i32) -> i32;
    F_MsPauseChrEffect => ms_pause_chr_effect(i32, i32) -> i32;
    F_MsPauseChrEffectAll => ms_pause_chr_effect_all(i32) -> i32;
    F_MsEtBindEff2 => ms_et_bind_eff2(u32);
    F_MsCheckStat => ms_check_stat(i32) -> u8;
    F_MsCheckStatCount => ms_check_stat_count(i32) -> u8;
    F_MsCheckStat2 => ms_check_stat2(i32) -> u8;
    F_MsCheckWrongStatus => ms_check_wrong_status(u32) -> i32;
    F_MsMagicEffectSet => ms_magic_effect_set(i32, u32);
    F_MsMagicEffectStart => ms_magic_effect_start(i32, i32) -> i32;
    F_MsMagicEffectEnd => ms_magic_effect_end(i32) -> i32;
    F_MsSetWeaponEffectAttribute => ms_set_weapon_effect_attribute(i32, u32) -> i32;
    F_MsResetWeaponEffectAttribute => ms_reset_weapon_effect_attribute(i32, u32) -> i32;
    F_MsGetColorStatus => ms_get_color_status(i32) -> i32;
    F_MsEffectSendSignal => ms_effect_send_signal(i32, i32);
    F_MsEffectSetGuard => ms_effect_set_guard(i32) -> i32;
    F_MsDeathEffectStart => ms_death_effect_start(i32, i32) -> i32;
    F_MsDeathSEfadeAll => ms_death_se_fade_all(i32);
}
