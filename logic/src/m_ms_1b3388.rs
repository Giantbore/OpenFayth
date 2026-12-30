//! Battle formations, battle positions and encounter tables of the battle module (tu_182).
use crate::prelude::*;

/// BattleFormation (0x20 bytes), then BattleFormationFull (0x60 bytes) which starts with the same header.
mod bf {
    pub const COMPACT: u32 = 0x0;
    pub const COUNT: u32 = 0x1;
    pub const RESULT9: u32 = 0x2;
    pub const RESULT10: u32 = 0x3;
    pub const PARTY_COUNT: u32 = 0x4;
    pub const SUMMON_COUNT: u32 = 0x5;
    pub const MONSTER_COUNT: u32 = 0x6;
    pub const SCALAR_COUNT: u32 = 0x9;
    pub const PARTY_OFFSET: u32 = 0x10;
    pub const PARTY_ESCAPE_OFFSET: u32 = 0x14;
    pub const SUMMON_OFFSET: u32 = 0x18;
    pub const SUMMON_ESCAPE_OFFSET: u32 = 0x1c;
    pub const SIZE: u32 = 0x20;
}

mod bff {
    pub const MONSTER_OFFSET: u32 = 0x20;
    pub const MONSTER_ESCAPE_OFFSET: u32 = 0x24;
    pub const SCALAR_OFFSET: u32 = 0x2c;
    pub const ORIGIN: u32 = 0x30;
    pub const VECTOR9: u32 = 0x40;
    pub const VECTOR10: u32 = 0x50;
    pub const SIZE: u32 = 0x60;
}

/// GameState `btl`.
mod st {
    pub const SCENE_BANKS: u32 = 0xb4;
    pub const BANK_SIZE: u32 = 0x20;
    pub const BANK_DATA: u32 = 0xc;
    pub const SCENE_TABLE: u32 = 0xf4;
    pub const FIELDS: u32 = 0xf8;
    pub const ENCOUNTER_DATA: u32 = 0xfc;
    pub const FIELD_COUNT: u32 = 0x100;
    pub const SELECTED_FORMATION: u32 = 0x151e;
}

mod gst {
    pub const OFF4: u32 = 0x4;
    pub const OFF8: u32 = 0x8;
}

mod bfe {
    pub const ID: u32 = 0x0;
    pub const ENCOUNTER_OFFSET: u32 = 0x2;
    pub const MEMBER_BASE: u32 = 0x4;
    pub const SIZE: u32 = 0xe;
}

mod et {
    pub const GROUP_COUNT: u32 = 0x1;
    pub const GROUPS: u32 = 0x2;
}

mod eg {
    pub const MEMBER_COUNT: u32 = 0x0;
    pub const MEMBERS: u32 = 0x5;
    pub const MEMBER_SIZE: u32 = 0x2;
}

mod bc {
    pub const MODEL_ID: u32 = 0x4;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const BATTLE_POSITION: u32 = 0x1bc;
    pub const MOVE_POSITION: u32 = 0x1c9;
    pub const MOVE_MODE: u32 = 0xd5;
    pub const DIRECTION_CHANGE_FLAG: u32 = 0xdc;
    pub const DIRECTION_FRAMES_LEFT: u32 = 0xee;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const MAGIC_SOUND: u32 = 0xc36;
    pub const POSITION_OVERRIDE: u32 = 0x70;
    pub const GUARDED_ID: u32 = 0x394;
    pub const ACTIONS_TAKEN: u32 = 0x39f;
}

const POS_PARTY: i32 = 3;
const POS_SUMMON: i32 = 4;
const POS_MONSTER: i32 = 5;
const POS_ESCAPE_DELTA: i32 = 3;

/// 128-bit `sq $0`: the EE ignores the low 4 bits of the address.
fn zero_vec(c: &mut Ctx, p: u32) {
    let p = p & !15;
    for k in 0..4u32 {
        c.set_word(p + k * 4, 0);
    }
}

/// 128-bit `lq`/`sq` copy: the EE ignores the low 4 bits of both addresses.
fn copy_vec(c: &mut Ctx, dst: u32, src: u32) {
    let dst = dst & !15;
    let src = src & !15;
    for k in 0..4u32 {
        let v = c.word(src + k * 4);
        c.set_word(dst + k * 4, v);
    }
}

fn copy_position(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..3u32 {
        let v = c.u8(src + k);
        c.set_u8(dst + k, v);
    }
}

/// Formation, kind and index of a battle position (BattlePositionRef).
fn position_at(c: &Ctx, p: u32) -> (i32, i32, i32) {
    (c.i8(p) as i32, c.i8(p + 1) as i32, c.i8(p + 2) as i32)
}

/// Direction of a character, from battleDirections[battleDirectionIndex].
fn battle_direction(c: &Ctx, chr: u32) -> f32 {
    let idx = c.i8(chr + bc::BATTLE_DIRECTION_INDEX) as i32;
    c.float(chr + bc::BATTLE_DIRECTIONS + (idx as u32).wrapping_mul(4))
}

/// Address of element `idx` of an array of `stride` bytes at `base + offset`.
fn indexed(base: u32, offset: i32, idx: i32, stride: u32) -> u32 {
    base.wrapping_add(offset as u32).wrapping_add((idx as u32).wrapping_mul(stride))
}

pub fn ms_btl_list_init(c: &mut Ctx) {
    let t = c.word(btl + st::SCENE_TABLE);
    let off4 = c.int(t + gst::OFF4);
    let off8 = c.int(t + gst::OFF8);
    c.set_u16(btl + st::FIELD_COUNT, ((off8.wrapping_sub(off4) as u32) / bfe::SIZE) as u16);
    c.set_word(btl + st::FIELDS, t.wrapping_add(off4 as u32));
    c.set_word(btl + st::ENCOUNTER_DATA, t.wrapping_add(off8 as u32));
}

pub fn ms_btl_list_field(c: &mut Ctx, i: i32) -> u32 {
    let mut i = i;
    if i < 0 || i >= c.i16(btl + st::FIELD_COUNT) as i32 {
        i = 0;
    }
    c.word(btl + st::FIELDS).wrapping_add((i as u32).wrapping_mul(bfe::SIZE))
}

pub fn ms_btl_list_encount(c: &mut Ctx, id: i32) -> u32 {
    let field = ms_btl_list_field(c, id);
    let off = c.i16(field + bfe::ENCOUNTER_OFFSET) as i32;
    c.word(g_MsBtlEncounterFile).wrapping_add(off as u32)
}

pub fn ms_btl_list_group(c: &mut Ctx, a: i32, n: i32) -> u32 {
    let table = ms_btl_list_encount(c, a);
    let mut n = n;
    if n < 0 || n >= c.u8(table + et::GROUP_COUNT) as i32 {
        n = 0;
    }
    let mut p = table + et::GROUPS;
    for _ in 0..n {
        let len = c.u8(p + eg::MEMBER_COUNT) as u32;
        p = p + eg::MEMBERS + len * eg::MEMBER_SIZE;
    }
    p
}

pub fn ms_btl_list_cd_pos(c: &mut Ctx, id: i32, group: u32, member: u32) -> i32 {
    let field = ms_btl_list_field(c, id);
    let enc = ms_btl_list_encount(c, id);
    if c.int(group) < 0 || c.int(group) >= c.u8(enc + et::GROUP_COUNT) as i32 {
        c.set_int(group, 0);
    }
    let mut base = 0i32;
    for i in 0..c.int(group) {
        let g = ms_btl_list_group(c, id, i);
        base = base.wrapping_add(c.u8(g + eg::MEMBER_COUNT) as i32);
    }
    let gi = c.int(group);
    let g = ms_btl_list_group(c, id, gi);
    if c.int(member) < 0 || c.int(member) >= c.u8(g + eg::MEMBER_COUNT) as i32 {
        c.set_int(member, 0);
    }
    (c.i16(field + bfe::MEMBER_BASE) as i32)
        .wrapping_add(base)
        .wrapping_add(c.int(member))
}

pub fn ms_btl_list_field_num(c: &mut Ctx, id: i32) -> i32 {
    let mut i = 0i32;
    while i < c.i16(btl + st::FIELD_COUNT) as i32 {
        let e = c.word(btl + st::FIELDS).wrapping_add((i as u32).wrapping_mul(bfe::SIZE));
        if c.i16(e + bfe::ID) as i32 == id && id > 0 {
            return i;
        }
        i += 1;
    }
    -1
}

pub fn ms_btl_get_pos(
    c: &mut Ctx,
    mode: i32,
    chr: u32,
    formation: i32,
    kind: i32,
    idx: i32,
    out: u32,
) -> i32 {
    let base = c.word(g_MsBtlFormationTable);
    let mut ret = 0i32;
    let mut vptr = 0u32;
    let mut fptr = 0u32;

    if formation < 0 || formation >= c.i8(base + bf::COUNT) as i32 {
        return -1;
    }
    let p = if c.i8(base + bf::COMPACT) != 0 {
        if kind != POS_PARTY {
            return -1;
        }
        base.wrapping_add((formation as u32).wrapping_mul(bf::SIZE))
    } else {
        base.wrapping_add((formation as u32).wrapping_mul(bff::SIZE))
    };
    if chr != 0 && out != 0 && c.u8(chr + bc::GUARDED_ID) != 0xFF {
        copy_vec(c, out, chr + bc::POSITION_OVERRIDE);
        return 0;
    }
    match kind {
        POS_PARTY => {
            if idx >= 0 && idx < c.i8(p + bf::PARTY_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bf::PARTY_OFFSET), idx, 16);
            }
        }
        6 => {
            if idx >= 0 && idx < c.i8(p + bf::PARTY_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bf::PARTY_ESCAPE_OFFSET), idx, 16);
            }
        }
        POS_MONSTER => {
            if idx >= 0 && idx < c.i8(p + bf::MONSTER_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bff::MONSTER_OFFSET), idx, 16);
            }
        }
        8 => {
            if idx >= 0 && idx < c.i8(p + bf::MONSTER_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bff::MONSTER_ESCAPE_OFFSET), idx, 16);
            }
        }
        POS_SUMMON => {
            if idx >= 0 && idx < c.i8(p + bf::SUMMON_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bf::SUMMON_OFFSET), idx, 16);
            }
        }
        7 => {
            if idx >= 0 && idx < c.i8(p + bf::SUMMON_COUNT) as i32 {
                vptr = indexed(base, c.int(p + bf::SUMMON_ESCAPE_OFFSET), idx, 16);
            }
        }
        9 => {
            vptr = p + bff::VECTOR9;
            ret = c.i8(p + bf::RESULT9) as i32;
        }
        10 => {
            vptr = p + bff::VECTOR10;
            ret = c.i8(p + bf::RESULT10) as i32;
        }
        2 => {
            vptr = p + bff::ORIGIN;
        }
        11 => {
            if idx >= 0 && idx < c.i8(p + bf::SCALAR_COUNT) as i32 {
                fptr = indexed(base, c.int(p + bff::SCALAR_OFFSET), idx, 4);
            }
        }
        12 => {
            if out == 0 {
                return 0;
            }
            ms_get_summoner_pos(c, chr, idx, 0, out);
            return 0;
        }
        13 => {
            if out == 0 {
                return 0;
            }
            ms_get_summoner_pos(c, chr, idx, 1, out);
            return 0;
        }
        14 => {
            if out == 0 {
                return 0;
            }
            ms_get_summoner_pos(c, chr, idx, 2, out);
            return 0;
        }
        _ => {}
    }
    if vptr != 0 {
        if out != 0 {
            if mode != 0 {
                copy_vec(c, vptr, out);
            } else {
                copy_vec(c, out, vptr);
            }
        }
    } else if fptr != 0 {
        if out != 0 {
            if mode != 0 {
                let v = c.float(out);
                c.set_float(fptr, v);
            } else {
                let v = c.float(fptr);
                c.set_float(out, v);
            }
        }
    } else {
        ret = -1;
    }
    ret
}

pub fn ms_select_random_formation(c: &mut Ctx, arg0: i32) {
    let src = c.word(btl + st::SCENE_BANKS + st::BANK_DATA);
    let n = c.i8(src + bf::COUNT) as i32;
    let mut first = -1i32;
    let mut last = -1i32;
    let mut idx = 0i32;
    while idx < n {
        let p = src.wrapping_add((idx as u32).wrapping_mul(bf::SIZE));
        if c.i8(p + bf::PARTY_COUNT) as i32 == arg0 {
            if first < 0 {
                first = idx;
            }
        } else if first >= 0 {
            last = idx;
        }
        idx += 1;
    }
    if first < 0 {
        first = 0;
    }
    if last < 0 {
        last = idx;
    }
    let r = call::<i32>(c, F_MsRnd, &[]);
    let span = last.wrapping_sub(first);
    let pick = if span == 0 { 0 } else { r.wrapping_rem(span) };
    idx = first.wrapping_add(pick);
    c.set_u8(btl + st::SELECTED_FORMATION, idx.wrapping_add(1) as u8);
    let bank0 = c.word(btl + st::SCENE_BANKS + st::BANK_DATA);
    let bank1 = c.word(btl + st::SCENE_BANKS + st::BANK_SIZE + st::BANK_DATA);
    ms_copy_points_offset(c, bank0, bank1, idx);
}

pub fn ms_copy_points_offset(c: &mut Ctx, src_base: u32, dst_base: u32, idx: i32) {
    if idx >= 0 && idx < c.i8(src_base + bf::COUNT) as i32 {
        let mut d = dst_base;
        let s = src_base.wrapping_add((idx as u32).wrapping_mul(bf::SIZE));
        let cnt = c.i8(d + bf::COUNT) as i32;
        for _ in 0..cnt {
            let mut input = src_base.wrapping_add(c.int(s + bf::PARTY_OFFSET) as u32);
            let mut n = c.i8(s + bf::PARTY_COUNT) as i32;
            let dst_count = c.i8(d + bf::PARTY_COUNT) as i32;
            if dst_count < n {
                n = dst_count;
            }
            let mut out = dst_base.wrapping_add(c.int(d + bf::PARTY_OFFSET) as u32);
            for _ in 0..n {
                let v0 = fadd(c.float(input), c.float(d + bff::ORIGIN));
                c.set_float(out, v0);
                let v1 = fadd(c.float(input + 4), c.float(d + bff::ORIGIN + 4));
                c.set_float(out + 4, v1);
                let v2 = fadd(c.float(input + 8), c.float(d + bff::ORIGIN + 8));
                c.set_float(out + 8, v2);
                input = input.wrapping_add(16);
                out = out.wrapping_add(16);
            }
            d = d.wrapping_add(bff::SIZE);
        }
    }
}

pub fn ms_select_random_formation3(c: &mut Ctx) {
    ms_select_random_formation(c, 3);
    let p = c.word(g_MsBtlFormationTable);
    let count = c.i8(p + bf::SCALAR_COUNT) as i32;
    if count > 0 {
        let r = call::<i32>(c, F_MsRnd, &[]);
        let _ = r.wrapping_rem(count);
    }
}

pub fn ms_btl_get_formation_count(c: &mut Ctx) -> i8 {
    let p = c.word(g_MsBtlFormationTable);
    c.i8(p + bf::COUNT)
}

pub fn ms_push_btl_pos_all(c: &mut Ctx) {
    for i in 0..31i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_push_btl_pos(c, chr);
    }
}

pub fn ms_push_btl_pos(c: &mut Ctx, chr: u32) {
    copy_position(c, chr + bc::MOVE_POSITION, chr + bc::BATTLE_POSITION);
}

pub fn ms_pop_btl_pos_all(c: &mut Ctx) {
    for i in 0..31i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_pop_btl_pos(c, chr);
    }
}

pub fn ms_pop_btl_pos(c: &mut Ctx, chr: u32) {
    copy_position(c, chr + bc::BATTLE_POSITION, chr + bc::MOVE_POSITION);
}

pub fn ms_get_summoner_pos(c: &mut Ctx, chr: u32, id: i32, mode: i32, out: u32) {
    with_stack(c, 16, |c, pos| {
        zero_vec(c, out);
        let mut dist = 0.0f32;
        let cur = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let (f, k, x) = position_at(c, cur + bc::BATTLE_POSITION);
        ms_btl_get_pos(c, 0, cur, f, k, x, out);
        let mut dir = fsub(battle_direction(c, cur), 0.7853981852531433f32);
        match c.int(cur + bc::MODEL_ID) {
            0x3001 => {
                if mode != 0 {
                    dir = fadd(dir, 2.4434611797332764f32);
                    dist = 10.0;
                }
            }
            0x3002 => {
                if mode != 0 {
                    dir = fsub(dir, 2.268928050994873f32);
                    dist = 16.0;
                }
            }
            0x3003 => {
                if mode != 0 {
                    dir = fadd(dir, 2.1293017864227295f32);
                    dist = 13.0;
                }
            }
            0x3004 => {
                if mode != 0 {
                    dir = fadd(dir, 2.3038346767425537f32);
                    dist = 14.0;
                }
            }
            0x3006 => {
                if mode != 0 {
                    dir = fsub(dir, 2.286381244659424f32);
                    dist = 17.0;
                }
            }
            0x3007 => {
                if mode != 0 {
                    dir = fadd(dir, 2.356194496154785f32);
                    dist = 24.0;
                }
            }
            0x3008 => match mode {
                1 => {
                    dir = fsub(dir, 2.094395160675049f32);
                    dist = 18.6;
                }
                2 => {
                    dir = fadd(dir, 1.3962634801864624f32);
                    dist = 14.2;
                }
                3 => {
                    dir = fadd(dir, 2.4434611797332764f32);
                    dist = 9.8;
                }
                _ => {}
            },
            0x3009 | 0x300A | 0x300B => {
                zero_vec(c, out);
                dir = 0.0;
                let mut first = true;
                let mut base_dir = dir;
                for i in 0..3i32 {
                    let member = call::<u32>(c, F_MsGetChr, &[(i + 15).into()]);
                    let (f, k, x) = position_at(c, member + bc::BATTLE_POSITION);
                    ms_btl_get_pos(c, 0, member, f, k, x, pos);
                    call::<()>(c, F_MsAddPoint, &[out.into(), out.into(), pos.into()]);
                    let d = battle_direction(c, member);
                    if first {
                        first = false;
                        dir = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), d.into()]);
                        base_dir = dir;
                    } else {
                        let r = call::<f32>(c, F_MsNearRag, &[base_dir.into(), d.into()]);
                        dir = fadd(dir, r);
                    }
                }
                dir = fdiv(dir, 3.0f32);
                call::<()>(c, F_MsDivVector, &[out.into(), 3.0f32.into()]);
                c.set_float(chr + bc::BATTLE_DIRECTIONS + 4, dir);
                dir = fsub(dir, 3.9269909858703613f32);
                if mode != 0 {
                    dist = 10.0;
                }
            }
            _ => {}
        }
        if !feq(dist, 0.0) {
            let cs = call::<f32>(c, F_cosf, &[dir.into()]);
            let sn = call::<f32>(c, F_sinf, &[dir.into()]);
            let x0 = fadd(c.float(out), fmul(fsub(cs, sn), dist));
            c.set_float(out, x0);
            let x2 = fadd(c.float(out + 8), fmul(fadd(sn, cs), dist));
            c.set_float(out + 8, x2);
        }
    });
}

pub fn ms_set_chr_pos_after_summon(c: &mut Ctx, summoner: i32, _unused_id: i32, _unused_flag: i32) {
    with_stack(c, 16, |c, pos| {
        let mut flag = 1;
        for i in 0..7u32 {
            let id = c.u8(g_BtlParty + i);
            if id == 0xFF {
                continue;
            }
            let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
            call::<()>(c, F_msSetEndDir, &[chr.into()]);
            match c.int(chr + bc::MODEL_ID) {
                0x3001 | 0x3002 | 0x3003 | 0x3004 | 0x3006 | 0x3007 | 0x3008 | 0x3009 | 0x300A
                | 0x300B => flag = 0,
                _ => {}
            }
            c.set_u8(chr + bc::ADJUST_POS, 0);
            c.set_u8(chr + bc::ACTIONS_TAKEN, 0);
            c.set_u8(chr + bc::DIRECTION_FRAMES_LEFT, 0);
            c.set_u8(chr + bc::MOVE_MODE, 0);
            call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos.into()]);
            call::<i32>(c, F_MsSetChrPosReset, &[id.into(), pos.into()]);
            let dir = battle_direction(c, chr);
            call::<i32>(c, F_MsSetChrDirF, &[id.into(), dir.into()]);
            call::<i32>(c, F_MsSetChrVisibleAppear, &[id.into(), 1i32.into()]);
            call::<()>(c, F_MsStatusEffectCheck, &[id.into()]);
        }
        let chr = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
        call::<u32>(c, F_msSetChrBodyHit, &[chr.into(), 3i32.into(), 0i32.into()]);
        call::<()>(c, F_msSetEndDir, &[chr.into()]);
        c.set_u8(chr + bc::BATTLE_POSITION + 1, 0xD);
        ms_push_btl_pos(c, chr);
        let magic = c.u16(chr + bc::MAGIC_SOUND) as u32;
        call::<i32>(c, F_MsRegSEfade, &[summoner.into(), magic.into(), 0x14i32.into()]);
        call::<()>(c, F_MsSetBtlChrWeight, &[summoner.into(), 1i32.into()]);
        if flag != 0 {
            call::<i32>(
                c,
                F_MsSetMotion,
                &[summoner.into(), 1i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
            );
        } else {
            c.set_u8(chr + bc::DIRECTION_CHANGE_FLAG, 1);
            call::<i32>(c, F_MsGetChrBtlPos, &[summoner.into(), pos.into()]);
            call::<i32>(c, F_MsSetChrPosReset, &[summoner.into(), pos.into()]);
            call::<i32>(
                c,
                F_MsSetMotion,
                &[summoner.into(), 0i32.into(), 1i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
            );
        }
    });
}

game! {
    F_MsBtlListInit => ms_btl_list_init();
    F_MsBtlListField => ms_btl_list_field(i32) -> u32;
    F_MsBtlListEncount => ms_btl_list_encount(i32) -> u32;
    F_MsBtlListGroup => ms_btl_list_group(i32, i32) -> u32;
    F_MsBtlListCDpos => ms_btl_list_cd_pos(i32, u32, u32) -> i32;
    F_MsBtlListFieldNum => ms_btl_list_field_num(i32) -> i32;
    F_MsBtlGetPos => ms_btl_get_pos(i32, u32, i32, i32, i32, u32) -> i32;
    F_MsSelectRandomFormation => ms_select_random_formation(i32);
    F_MsCopyPointsOffset => ms_copy_points_offset(u32, u32, i32);
    F_MsSelectRandomFormation3 => ms_select_random_formation3();
    F_MsBtlGetFormationCount => ms_btl_get_formation_count() -> i8;
    F_MsPushBtlPosAll => ms_push_btl_pos_all();
    F_MsPushBtlPos => ms_push_btl_pos(u32);
    F_MsPopBtlPosAll => ms_pop_btl_pos_all();
    F_MsPopBtlPos => ms_pop_btl_pos(u32);
    F_MsGetSummonerPos => ms_get_summoner_pos(u32, i32, i32, u32);
    F_MsSetChrPosAfterSummon => ms_set_chr_pos_after_summon(i32, i32, i32);
}
