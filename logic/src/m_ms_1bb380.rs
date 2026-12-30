//! Battle damage records of a character (sum, merge, status, result, limit), auto status, and ROM table access.
use crate::prelude::*;

/// BtlChr: the parameters block and the two damage slots.
mod chr {
    pub const PARAMS: u32 = 0x200;
    pub const DAMAGE: u32 = 0x434;
}

/// BattleChrParams, offsets from the start of the parameters block.
mod param {
    pub const SPECIAL_FLAGS: u32 = 0x78;
    pub const ICON_TYPE: u32 = 0x82;
    pub const ICON_NUMBER: u32 = 0x83;
    pub const THREATEN_TARGET: u32 = 0x86;
    pub const CURRENT_HP: u32 = 0x90;
    pub const STATUS_FLAGS: u32 = 0xc6;
    pub const STATUS_TURNS: u32 = 0xc8;
    pub const STATUS_FLAGS2: u32 = 0xd6;
    pub const SAVED_STATUS_FLAGS: u32 = 0xd8;
    pub const SAVED_STATUS_TURNS: u32 = 0xda;
    pub const SAVED_STATUS_FLAGS2: u32 = 0xe8;
    pub const AUTO_STATUS: u32 = 0xea;
    pub const BASE_AUTO_STATUS: u32 = 0xf0;
    pub const EXTRA_AUTO_STATUS: u32 = 0xf6;
    pub const WEAK_LEVEL: u32 = 0xfe;
    pub const APPLIED_WEAK_LEVEL: u32 = 0xff;
    pub const REGEN_COUNTER: u32 = 0x192;
}

/// BattleStatusMask.
mod mask {
    pub const FLAGS: u32 = 0x0;
    pub const TIMED: u32 = 0x2;
    pub const FLAGS2: u32 = 0x4;
}

/// BtlDamageSlot.
mod slot {
    pub const FIRST: u32 = 0x0;
    pub const COUNT: u32 = 0x1;
    pub const ID: u32 = 0x2;
    pub const SUB: u32 = 0x3;
    pub const LIMIT_MODE: u32 = 0x15;
    pub const ENT: u32 = 0x18;
    pub const SIZE: u32 = 0x2d8;
}

/// BtlDamageEntry.
mod entry {
    pub const RESULT: u32 = 0x0;
    pub const HIT_KIND: u32 = 0x1;
    pub const EFFECT_FLAGS: u32 = 0x2;
    pub const MODE: u32 = 0x3;
    pub const APPLIED_FLAG80: u32 = 0x4;
    pub const PAD5: u32 = 0x5;
    pub const SPECIAL_BUFFS: u32 = 0x6;
    pub const STATUS_TURNS: u32 = 0x7;
    pub const STATUS_FLAGS: u32 = 0x14;
    pub const STATUS_FLAGS2: u32 = 0x16;
    pub const HIT_FLAGS: u32 = 0x18;
    pub const ORIGINAL_HIT_FLAGS: u32 = 0x1a;
    pub const BASE_DAMAGE: u32 = 0x1c;
    pub const VALUE: u32 = 0x20;
    pub const SIZE: u32 = 0x2c;
}

/// BattleCommand and BattleCtbEntry.
mod command {
    pub const ACTION_INDEX: u32 = 0x2;
}
mod ctb {
    pub const BASE_COUNT: u32 = 0x0;
}

/// GameState (the global `btl`).
mod game {
    pub const SUMMON_GROW_TABLE: u32 = 0x90;
    pub const KAIZOU_TABLE: u32 = 0x94;
}

const BTL_REGEN: u32 = 10;
const BTL_HASTE: u32 = 11;
const BTL_SLOW: u32 = 12;
const BTL_ST_THREATEN: u32 = 11;

/// One damage entry, read and written as a whole.
struct Hit {
    result: i8,
    hit_kind: i8,
    effect_flags: u8,
    mode: u8,
    applied_flag80: u8,
    pad5: u8,
    special_buffs: u8,
    status_turns: [u8; 13],
    status_flags: u16,
    status_flags2: u16,
    hit_flags: u16,
    original_hit_flags: u16,
    base_damage: i32,
    value: [i32; 3],
}

fn read_hit(c: &Ctx, e: u32) -> Hit {
    Hit {
        result: c.i8(e + entry::RESULT),
        hit_kind: c.i8(e + entry::HIT_KIND),
        effect_flags: c.u8(e + entry::EFFECT_FLAGS),
        mode: c.u8(e + entry::MODE),
        applied_flag80: c.u8(e + entry::APPLIED_FLAG80),
        pad5: c.u8(e + entry::PAD5),
        special_buffs: c.u8(e + entry::SPECIAL_BUFFS),
        status_turns: std::array::from_fn(|j| c.u8(e + entry::STATUS_TURNS + j as u32)),
        status_flags: c.u16(e + entry::STATUS_FLAGS),
        status_flags2: c.u16(e + entry::STATUS_FLAGS2),
        hit_flags: c.u16(e + entry::HIT_FLAGS),
        original_hit_flags: c.u16(e + entry::ORIGINAL_HIT_FLAGS),
        base_damage: c.int(e + entry::BASE_DAMAGE),
        value: [c.int(e + entry::VALUE), c.int(e + entry::VALUE + 4), c.int(e + entry::VALUE + 8)],
    }
}

fn write_hit(c: &mut Ctx, e: u32, h: &Hit) {
    c.set_u8(e + entry::RESULT, h.result as u8);
    c.set_u8(e + entry::HIT_KIND, h.hit_kind as u8);
    c.set_u8(e + entry::EFFECT_FLAGS, h.effect_flags);
    c.set_u8(e + entry::MODE, h.mode);
    c.set_u8(e + entry::APPLIED_FLAG80, h.applied_flag80);
    c.set_u8(e + entry::PAD5, h.pad5);
    c.set_u8(e + entry::SPECIAL_BUFFS, h.special_buffs);
    for j in 0..13u32 {
        c.set_u8(e + entry::STATUS_TURNS + j, h.status_turns[j as usize]);
    }
    c.set_u16(e + entry::STATUS_FLAGS, h.status_flags);
    c.set_u16(e + entry::STATUS_FLAGS2, h.status_flags2);
    c.set_u16(e + entry::HIT_FLAGS, h.hit_flags);
    c.set_u16(e + entry::ORIGINAL_HIT_FLAGS, h.original_hit_flags);
    c.set_int(e + entry::BASE_DAMAGE, h.base_damage);
    for j in 0..3u32 {
        c.set_int(e + entry::VALUE + j * 4, h.value[j as usize]);
    }
}

/// Address of entry `k` of a damage slot (k may be out of range, as in C).
fn ent_addr(s: u32, k: i32) -> u32 {
    s.wrapping_add(slot::ENT).wrapping_add(k.wrapping_mul(entry::SIZE as i32) as u32)
}

fn damage_slot(chr: u32, i: u32) -> u32 {
    chr + chr::DAMAGE + i * slot::SIZE
}

fn abs(x: i32) -> i32 {
    if x < 0 { x.wrapping_neg() } else { x }
}

fn btl_chr_num_check(c: &mut Ctx, id: u8) -> i32 {
    call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()])
}

fn get_chr(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_MsGetChr, &[id.into()])
}

fn action_index(c: &mut Ctx, id: u8) -> u8 {
    let cmd: u32 = call(c, F_MsGetChrCommand, &[id.into()]);
    c.u8(cmd + command::ACTION_INDEX)
}

fn excel_data(c: &mut Ctx, id: i32, table: u32, strings: u32) -> u32 {
    call::<u32>(c, F_MsGetExcelData, &[id.into(), table.into(), strings.into()])
}

fn check_range_minus_one(c: &mut Ctx, a: i32) -> i32 {
    let r: i32 = call(c, F_MsCheckRange, &[a.into(), 1i32.into(), 255i32.into()]);
    r.wrapping_sub(1)
}

pub fn ms_get_damage_point(c: &mut Ctx, a: i32, b: i32) -> i32 {
    with_stack(c, 12, |c, v| {
        ms_get_damage_info(c, a, b, v, v + 4, v + 8);
        let (v0, v1, v2) = (c.int(v), c.int(v + 4), c.int(v + 8));
        let mut m = v0;
        if abs(v0) < abs(v1) {
            m = v1;
        }
        if abs(m) < abs(v2) {
            m = v2;
        }
        m
    })
}

pub fn ms_get_damage_info(c: &mut Ctx, a: i32, b: i32, out_a: u32, out_b: u32, out_c: u32) -> i32 {
    let id = a as u8;
    let mut n = 0i32;
    let mut z = 0i32;
    let mut y = 0i32;
    let mut x = 0i32;

    if btl_chr_num_check(c, id) != 0 {
        let sub = action_index(c, id);
        let o = get_chr(c, b);
        for i in 0..2u32 {
            let s = damage_slot(o, i);
            if c.u8(s + slot::ID) != id || c.u8(s + slot::SUB) != sub {
                continue;
            }
            let first = c.u8(s + slot::FIRST) as i32;
            let count = c.u8(s + slot::COUNT) as i32;
            n = n.wrapping_add(count - first);
            for k in first..count {
                let e = ent_addr(s, k);
                x = x.wrapping_add(c.int(e + entry::VALUE));
                y = y.wrapping_add(c.int(e + entry::VALUE + 4));
                z = z.wrapping_add(c.int(e + entry::VALUE + 8));
            }
        }
    }
    if out_a != 0 {
        c.set_int(out_a, x);
    }
    if out_b != 0 {
        c.set_int(out_b, y);
    }
    if out_c != 0 {
        c.set_int(out_c, z);
    }
    n
}

pub fn ms_merge_damage(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let id = a as u8;
    let mut n = 0i32;

    if btl_chr_num_check(c, id) != 0 {
        let sub = action_index(c, id);
        let o = get_chr(c, b);
        for i in 0..2u32 {
            let s = damage_slot(o, i);
            if c.u8(s + slot::ID) != id || c.u8(s + slot::SUB) != sub {
                continue;
            }
            let first = c.u8(s + slot::FIRST) as i32;
            let count = c.u8(s + slot::COUNT) as i32;
            let mut acc = read_hit(c, ent_addr(s, count - 1));
            acc.effect_flags = 0;
            acc.applied_flag80 = 0;
            acc.hit_flags = 0;
            acc.original_hit_flags = 0;
            acc.base_damage = 0;
            acc.value = [0, 0, 0];
            let mut f = 1i32;
            for k in first..count {
                let e = read_hit(c, ent_addr(s, k));
                acc.effect_flags |= e.effect_flags;
                acc.applied_flag80 |= e.applied_flag80;
                acc.base_damage = acc.base_damage.wrapping_add(e.base_damage);
                acc.hit_flags |= e.hit_flags;
                acc.value[0] = acc.value[0].wrapping_add(e.value[0]);
                acc.original_hit_flags |= e.original_hit_flags;
                acc.value[1] = acc.value[1].wrapping_add(e.value[1]);
                acc.value[2] = acc.value[2].wrapping_add(e.value[2]);
                n += 1;
                if e.hit_kind == 0 && f == 1 {
                    f = 0;
                }
                if e.hit_kind == 2 {
                    f = 2;
                }
            }
            acc.hit_kind = f as i8;
            write_hit(c, ent_addr(s, first), &acc);
            c.set_u8(s + slot::COUNT, (first + 1) as u8);
        }
    }
    n
}

pub fn ms_get_damage_info_next(c: &mut Ctx, a: i32, b: i32, out_a: u32, out_b: u32, out_c: u32) -> i32 {
    let id = a as u8;
    let mut n = 0i32;
    let mut z = 0i32;
    let mut y = 0i32;
    let mut x = 0i32;

    if btl_chr_num_check(c, id) != 0 {
        let sub = action_index(c, id);
        let o = get_chr(c, b);
        for i in 0..2u32 {
            let s = damage_slot(o, i);
            if c.u8(s + slot::ID) != id || c.u8(s + slot::SUB) != sub {
                continue;
            }
            let k = c.u8(s + slot::FIRST) as i32;
            let count = c.u8(s + slot::COUNT) as i32;
            n = n.wrapping_add(count - k);
            let e = ent_addr(s, k);
            x = x.wrapping_add(c.int(e + entry::VALUE));
            y = y.wrapping_add(c.int(e + entry::VALUE + 4));
            z = z.wrapping_add(c.int(e + entry::VALUE + 8));
        }
    }
    if out_a != 0 {
        c.set_int(out_a, x);
    }
    if out_b != 0 {
        c.set_int(out_b, y);
    }
    if out_c != 0 {
        c.set_int(out_c, z);
    }
    n
}

pub fn ms_get_damage_status(c: &mut Ctx, a: i32, b: i32, o0: u32, o1: u32, o2: u32, o3: u32, o4: u32, o5: u32) -> i32 {
    let id = a as u8;
    let mut v16 = 0u32;
    let mut v17 = 0u32;
    let mut v18 = 0u32;
    let mut v19 = 0u32;
    let mut v20 = 0u32;
    let mut v21 = 0u32;
    let mut dmg = 0i32;
    let mut ret = 0;

    if btl_chr_num_check(c, id) != 0 {
        let sub = action_index(c, id);
        let chr = get_chr(c, b);
        let p = chr + chr::PARAMS;
        let hp = c.int(p + param::CURRENT_HP);
        let mut st1 = c.u16(p + param::STATUS_FLAGS) as u32;
        let mut st2 = c.u16(p + param::STATUS_FLAGS2) as u32;

        for i in 0..2u32 {
            let s = damage_slot(chr, i);
            if c.u8(s + slot::ID) == id && c.u8(s + slot::SUB) == sub {
                let first = c.u8(s + slot::FIRST) as i32;
                let count = c.u8(s + slot::COUNT) as i32;
                for k in first..count {
                    let e = ent_addr(s, k);
                    let n1 = c.u16(e + entry::STATUS_FLAGS) as u32;
                    let n2 = c.u16(e + entry::STATUS_FLAGS2) as u32;

                    dmg = dmg.wrapping_add(c.int(e + entry::VALUE));
                    for j in 0..16u32 {
                        if ((st1 >> j) & 1) != ((n1 >> j) & 1) {
                            if (n1 >> j) & 1 != 0 {
                                v16 = (v16 | (1 << j)) & 0xFFFF;
                            } else {
                                v19 = (v19 | (1 << j)) & 0xFFFF;
                            }
                        }
                        if ((st2 >> j) & 1) != ((n2 >> j) & 1) {
                            if (n2 >> j) & 1 != 0 {
                                v18 = (v18 | (1 << j)) & 0xFFFF;
                            } else {
                                v21 = (v21 | (1 << j)) & 0xFFFF;
                            }
                        }
                    }
                    for j in 0..13u32 {
                        let p_turns = c.u8(p + param::STATUS_TURNS + j);
                        let q_turns = c.u8(e + entry::STATUS_TURNS + j);
                        if p_turns != q_turns {
                            if q_turns != 0 {
                                v17 |= 1 << j;
                            } else {
                                v20 |= 1 << j;
                            }
                        }
                    }
                    st1 = n1;
                    st2 = n2;
                }
            }
        }
        if hp.wrapping_sub(dmg) <= 0 || (st1 & 1) != 0 {
            ret = 1;
        }
    }
    if o0 != 0 {
        c.set_word(o0, v16);
    }
    if o1 != 0 {
        c.set_word(o1, v17);
    }
    if o2 != 0 {
        c.set_word(o2, v18);
    }
    if o3 != 0 {
        c.set_word(o3, v19);
    }
    if o4 != 0 {
        c.set_word(o4, v20);
    }
    if o5 != 0 {
        c.set_word(o5, v21);
    }
    ret
}

pub fn ms_get_damage_result(c: &mut Ctx, a: i32, b: i32, out_a: u32, out_b: u32, out_c: u32) -> i32 {
    let id = a as u8;
    let mut x = 0i32;
    let mut y = 0i32;
    let mut n = 0i32;
    let mut r = 0i32;

    if btl_chr_num_check(c, id) != 0 {
        let sub = action_index(c, id);
        let chr = get_chr(c, b);
        for i in 0..2u32 {
            let s = damage_slot(chr, i);
            if c.u8(s + slot::ID) != id || c.u8(s + slot::SUB) != sub {
                continue;
            }
            let mut k = c.u8(s + slot::FIRST) as i32;
            let count = c.u8(s + slot::COUNT) as i32;
            if k >= count {
                k = count - 1;
            } else {
                n += 1;
            }
            let e = ent_addr(s, k);
            y = c.u16(e + entry::ORIGINAL_HIT_FLAGS) as i32;
            r = c.i8(e + entry::RESULT) as i32;
            x = c.u8(e + entry::EFFECT_FLAGS) as i32;
        }
    }
    if out_a != 0 {
        c.set_int(out_a, y);
    }
    if out_c != 0 {
        c.set_int(out_c, n);
    }
    if out_b != 0 {
        c.set_int(out_b, x);
    }
    r
}

pub fn ms_get_damage_limit(c: &mut Ctx, arg: i32, other: i32) -> i32 {
    let id = arg as u8;
    let mut r = 0i32;
    if btl_chr_num_check(c, id) != 0 {
        let k = action_index(c, id);
        let chr = get_chr(c, other);
        for i in 0..2u32 {
            let s = damage_slot(chr, i);
            if c.u8(s + slot::ID) == id && c.u8(s + slot::SUB) == k {
                r = c.u8(s + slot::LIMIT_MODE) as i32;
                break;
            }
        }
    }
    r
}

pub fn ms_get_ram_party_member(c: &mut Ctx, out_a: u32, out_b: u32, out_c: u32) {
    if out_a != 0 {
        let v = c.u8(g_BtlParty) as i32;
        c.set_int(out_a, v);
    }
    if out_b != 0 {
        let v = c.u8(g_BtlParty + 1) as i32;
        c.set_int(out_b, v);
    }
    if out_c != 0 {
        let v = c.u8(g_BtlParty + 2) as i32;
        c.set_int(out_c, v);
    }
}

pub fn ms_get_com_data(c: &mut Ctx, id: i32, base: u32) -> u32 {
    let mut r = g_MsPlayerCommandData;
    let ty = id >> 12;
    let full = id;
    let id = id & 0xFFF;
    match ty {
        0 => {
            if base != 0 {
                let name: u32 = call(c, F_MsGetRamChrName, &[id.into()]);
                c.set_word(base, name);
            }
        }
        2 => r = ms_get_rom_item(c, id, base),
        3 => r = ms_get_rom_ply_command(c, id, base),
        4 => r = ms_get_rom_mon_command1(c, id, base),
        6 => r = ms_get_rom_mon_command2(c, id, base),
        5 | 7 | 11 => {
            if base != 0 {
                let name: u32 = call(c, F_MsGetSaveWeaponName, &[full.into()]);
                c.set_word(base, name);
            }
        }
        8 => r = ms_get_rom_ability(c, id, base),
        10 => {
            if base != 0 {
                let name: u32 = call(c, F_MsImportantName, &[id.into()]);
                c.set_word(base, name);
            }
        }
        _ => {}
    }
    r
}

pub fn ms_set_auto_status(c: &mut Ctx, chr: u32) {
    let p = chr + chr::PARAMS;
    let weak_level = c.u8(p + param::WEAK_LEVEL);
    let regen = c.u8(p + param::STATUS_TURNS + BTL_REGEN);
    let haste = c.u8(p + param::STATUS_TURNS + BTL_HASTE);
    let auto = p + param::AUTO_STATUS;
    let base = p + param::BASE_AUTO_STATUS;
    let extra = p + param::EXTRA_AUTO_STATUS;

    let mut flags = c.u16(base + mask::FLAGS);
    let mut timed = c.u16(base + mask::TIMED);
    let mut flags2 = c.u16(base + mask::FLAGS2);
    if ((weak_level as i32 - 1) as u32) < 2 {
        flags |= c.u16(extra + mask::FLAGS);
        timed |= c.u16(extra + mask::TIMED);
        flags2 |= c.u16(extra + mask::FLAGS2);
    }
    c.set_u16(auto + mask::FLAGS, flags);
    c.set_u16(auto + mask::TIMED, timed);
    c.set_u16(auto + mask::FLAGS2, flags2);
    c.set_u8(p + param::APPLIED_WEAK_LEVEL, weak_level);

    let m = flags as u32;
    let m1 = timed as u32;
    let mut v = c.u16(p + param::STATUS_FLAGS) as u32;
    let mut dst = c.u16(p + param::SAVED_STATUS_FLAGS) as u32;
    for i in 0..12u32 {
        if ((m >> i) & 1) != 0 {
            dst = (dst & !(1 << i)) | (v & (1 << i));
            v |= 1 << i;
        }
    }
    c.set_u16(p + param::STATUS_FLAGS, v as u16);
    c.set_u16(p + param::SAVED_STATUS_FLAGS, dst as u16);
    for i in 0..13u32 {
        if ((m1 >> i) & 1) != 0 {
            let t = c.u8(p + param::STATUS_TURNS + i);
            c.set_u8(p + param::SAVED_STATUS_TURNS + i, t);
            c.set_u8(p + param::STATUS_TURNS + i, 0xFF);
        }
    }
    if haste == 0 && c.u8(p + param::STATUS_TURNS + BTL_HASTE) != 0 && c.u8(p + param::STATUS_TURNS + BTL_SLOW) < 0xFF {
        c.set_u8(p + param::STATUS_TURNS + BTL_SLOW, 0);
    }

    let m = flags2 as u32;
    let mut v = c.u16(p + param::STATUS_FLAGS2) as u32;
    let mut dst = c.u16(p + param::SAVED_STATUS_FLAGS2) as u32;
    for i in 0..16u32 {
        if ((m >> i) & 1) != 0 {
            dst = (dst & !(1 << i)) | (v & (1 << i));
            v |= 1 << i;
        }
    }
    c.set_u16(p + param::STATUS_FLAGS2, v as u16);
    c.set_u16(p + param::SAVED_STATUS_FLAGS2, dst as u16);
    if c.u8(p + param::STATUS_TURNS + BTL_REGEN) != 0 && regen == 0 {
        c.set_u8(p + param::REGEN_COUNTER, 0);
    }
}

pub fn ms_reset_auto_status(c: &mut Ctx, chr: u32) {
    let p = chr + chr::PARAMS;
    let auto = p + param::AUTO_STATUS;
    let m1 = c.u16(auto + mask::TIMED) as u32;
    let m = c.u16(auto + mask::FLAGS) as u32;
    let mut v = c.u16(p + param::STATUS_FLAGS) as u32;
    let src = c.u16(p + param::SAVED_STATUS_FLAGS) as u32;
    for i in 0..12u32 {
        if ((m >> i) & 1) != 0 {
            v = (v & !(1 << i)) | (src & (1 << i));
        }
    }
    c.set_u16(p + param::STATUS_FLAGS, v as u16);
    for i in 0..13u32 {
        if ((m1 >> i) & 1) != 0 {
            let t = c.u8(p + param::SAVED_STATUS_TURNS + i);
            c.set_u8(p + param::STATUS_TURNS + i, t);
        }
    }
    let m = c.u16(auto + mask::FLAGS2) as u32;
    let mut v = c.u16(p + param::STATUS_FLAGS2) as u32;
    let src = c.u16(p + param::SAVED_STATUS_FLAGS2) as u32;
    for i in 0..16u32 {
        if ((m >> i) & 1) != 0 {
            v = (v & !(1 << i)) | (src & (1 << i));
        }
    }
    c.set_u16(p + param::STATUS_FLAGS2, v as u16);
}

pub fn ms_clear_auto_status(c: &mut Ctx, chr: u32) {
    let p = chr + chr::PARAMS;
    c.set_u16(p + param::SAVED_STATUS_FLAGS, 0);
    for i in 0..13u32 {
        c.set_u8(p + param::SAVED_STATUS_TURNS + i, 0);
    }
    c.set_u16(p + param::SAVED_STATUS_FLAGS2, 0);
}

pub fn ms_get_ram_chr_icon_type(c: &mut Ctx, id: i32) -> u8 {
    let chr = get_chr(c, id);
    c.u8(chr + chr::PARAMS + param::ICON_TYPE)
}

pub fn ms_get_ram_chr_icon_number(c: &mut Ctx, id: i32) -> u8 {
    let chr = get_chr(c, id);
    c.u8(chr + chr::PARAMS + param::ICON_NUMBER)
}

pub fn ms_get_ram_chr_disable_zan(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let chr = get_chr(c, id as i32);
    ((c.u16(chr + chr::PARAMS + param::SPECIAL_FLAGS) >> 9) & 1) as i32
}

pub fn ms_get_status_threat(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0i32;
    let chr = get_chr(c, id);
    let p = chr + chr::PARAMS;
    if ((c.u16(p + param::STATUS_FLAGS) as u32 >> BTL_ST_THREATEN) & 1) != 0 {
        r = (c.u8(p + param::THREATEN_TARGET) == 0xFF) as i32;
    }
    r
}

pub fn ms_get_rom_ply_command(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_MsRomPlyCommandTable);
    excel_data(c, a & 0xFFF, table, pos)
}

pub fn ms_get_rom_mon_command1(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_MsRomMonCommand1Table);
    excel_data(c, a & 0xFFF, table, pos)
}

pub fn ms_get_rom_mon_command2(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_KernelMonMagic2);
    excel_data(c, a & 0xFFF, table, pos)
}

pub fn ms_get_rom_item(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_MsRomItemTable);
    excel_data(c, a & 0xFFF, table, pos)
}

pub fn ms_get_rom_ability(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_MsRomAbilityTable);
    excel_data(c, a & 0xFFF, table, pos)
}

pub fn ms_get_rom_ctb_count(c: &mut Ctx, a: i32) -> u8 {
    let idx = check_range_minus_one(c, a);
    let table = c.word(g_KernelCtbBase);
    let e = excel_data(c, idx, table, 0);
    c.u8(e + ctb::BASE_COUNT)
}

pub fn ms_get_rom_ctb_base(c: &mut Ctx, a: i32) -> u32 {
    let idx = check_range_minus_one(c, a);
    let table = c.word(g_KernelCtbBase);
    excel_data(c, idx, table, 0)
}

/// Shared by the summon growth and the kaizou tables: count into `out`, then the first record.
fn rom_upgrade_table(c: &mut Ctx, field: u32, out: u32) -> u32 {
    let table = c.word(btl + field);
    let v: i32 = call(c, F_MsGetExcelDataNum, &[table.into(), 0i32.into()]);
    let table = c.word(btl + field);
    let r = excel_data(c, 0, table, 0);
    if out != 0 {
        c.set_int(out, v);
    }
    r
}

pub fn ms_get_rom_summon_grow(c: &mut Ctx, out: u32) -> u32 {
    rom_upgrade_table(c, game::SUMMON_GROW_TABLE, out)
}

pub fn ms_get_rom_kaizou(c: &mut Ctx, out: u32) -> u32 {
    rom_upgrade_table(c, game::KAIZOU_TABLE, out)
}

game! {
    F_MsGetDamagePoint => ms_get_damage_point(i32, i32) -> i32;
    F_MsGetDamageInfo => ms_get_damage_info(i32, i32, u32, u32, u32) -> i32;
    F_MsMergeDamage => ms_merge_damage(i32, i32) -> i32;
    F_MsGetDamageInfoNext => ms_get_damage_info_next(i32, i32, u32, u32, u32) -> i32;
    F_MsGetDamageStatus => ms_get_damage_status(i32, i32, u32, u32, u32, u32, u32, u32) -> i32;
    F_MsGetDamageResult => ms_get_damage_result(i32, i32, u32, u32, u32) -> i32;
    F_MsGetDamageLimit => ms_get_damage_limit(i32, i32) -> i32;
    F_MsGetRamPartyMember => ms_get_ram_party_member(u32, u32, u32);
    F_MsGetComData => ms_get_com_data(i32, u32) -> u32;
    F_MsSetAutoStatus => ms_set_auto_status(u32);
    F_MsResetAutoStatus => ms_reset_auto_status(u32);
    F_MsClearAutoStatus => ms_clear_auto_status(u32);
    F_MsGetRamChrIconType => ms_get_ram_chr_icon_type(i32) -> u8;
    F_MsGetRamChrIconNumber => ms_get_ram_chr_icon_number(i32) -> u8;
    F_MsGetRamChrDisableZan => ms_get_ram_chr_disable_zan(i32) -> i32;
    F_MsGetStatusThreat => ms_get_status_threat(i32) -> i32;
    F_MsGetRomPlyCommand => ms_get_rom_ply_command(i32, u32) -> u32;
    F_MsGetRomMonCommand1 => ms_get_rom_mon_command1(i32, u32) -> u32;
    F_MsGetRomMonCommand2 => ms_get_rom_mon_command2(i32, u32) -> u32;
    F_MsGetRomItem => ms_get_rom_item(i32, u32) -> u32;
    F_MsGetRomAbility => ms_get_rom_ability(i32, u32) -> u32;
    F_MsGetRomCTBcount => ms_get_rom_ctb_count(i32) -> u8;
    F_MsGetRomCTBbase => ms_get_rom_ctb_base(i32) -> u32;
    F_MsGetRomSummonGrow => ms_get_rom_summon_grow(u32) -> u32;
    F_MsGetRomKaizou => ms_get_rom_kaizou(u32) -> u32;
}
