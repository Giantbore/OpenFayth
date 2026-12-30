//! Battle and field rewards: gil, items, gear and AP gained after a fight or a field pickup, and the field item tables.
use crate::prelude::*;

mod rewards {
    pub const PRESENT: u32 = 0x00;
    pub const PARTICIPATED: u32 = 0x24;
    pub const CURRENT_AP: u32 = 0x38;
    pub const NEXT_AP: u32 = 0x80;
    pub const VALUE_C8: u32 = 0xc8;
    pub const GIL: u32 = 0xcc;
    pub const ITEM_COUNT: u32 = 0xd0;
    pub const HAS_KEY_ITEM: u32 = 0xd1;
    pub const EQUIPMENT_COUNT: u32 = 0xd2;
    pub const ITEM_IDS: u32 = 0xd4;
    pub const QUANTITIES: u32 = 0xe4;
    pub const KEY_ITEM_ID: u32 = 0xec;
    pub const EQUIPMENT_IDS: u32 = 0xee;
    pub const EQUIPMENT: u32 = 0xfe;
    pub const SIZE: u32 = 0x1b0;
}

mod saved_gear {
    pub const NAME_ID: u32 = 0x00;
    pub const OCCUPIED: u32 = 0x02;
    pub const FLAGS: u32 = 0x03;
    pub const OWNER: u32 = 0x04;
    pub const KIND: u32 = 0x05;
    pub const EQUIPPED_BY: u32 = 0x06;
    pub const DAMAGE_FORMULA: u32 = 0x08;
    pub const ATTACK_POWER: u32 = 0x09;
    pub const CRIT_BONUS: u32 = 0x0a;
    pub const SLOTS: u32 = 0x0b;
    pub const MODEL: u32 = 0x0c;
    pub const ABILITIES: u32 = 0x0e;
    pub const SIZE: u32 = 0x16;
}

mod btl_chr {
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const CONDITION_DEATH: u32 = 0xa8c;
    pub const CONDITION_ESCAPED: u32 = 0xa8d;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const ABILITY_FLAGS1: u32 = 0x37e;
    pub const DEATH_CAUSE: u32 = 0x3c1;
    pub const BRIBE_THRESHOLD: u32 = 0x3c8;
}

/// Bit numbers of abilityFlags[1].
mod ab1 {
    pub const DOUBLE_AP: i32 = 4;
    pub const TRIPLE_AP: i32 = 5;
    pub const NO_AP: i32 = 6;
    pub const GILLIONAIRE: i32 = 14;
}

mod item_slot {
    pub const GIL: u32 = 0x00;
    pub const AP: u32 = 0x02;
    pub const DROP_RATES: u32 = 0x08;
    pub const EQUIPMENT_RATE: u32 = 0x0b;
    pub const DROPS: u32 = 0x0c;
    pub const DROP_SIZE: u32 = 0x0c;
    pub const BRIBE_ITEM: u32 = 0x2a;
    pub const BRIBE_QUANTITY: u32 = 0x2c;
    pub const SLOT_ROLL_BASE: u32 = 0x2d;
    pub const EQUIPMENT_DAMAGE_FORMULA: u32 = 0x2e;
    pub const EQUIPMENT_CRIT_BONUS: u32 = 0x2f;
    pub const EQUIPMENT_ATTACK_POWER: u32 = 0x30;
    pub const ABILITY_ROLL_BASE: u32 = 0x31;
    pub const EQUIPMENT_ABILITIES: u32 = 0x32;
}

mod field_reward {
    pub const KIND: u32 = 0x0;
    pub const QUANTITY: u32 = 0x1;
    pub const ID: u32 = 0x2;
}

mod field_gear {
    pub const FLAGS: u32 = 0x0;
    pub const OWNER: u32 = 0x1;
    pub const KIND: u32 = 0x2;
    pub const DAMAGE_FORMULA: u32 = 0x4;
    pub const ATTACK_POWER: u32 = 0x5;
    pub const CRIT_BONUS: u32 = 0x6;
    pub const SLOTS: u32 = 0x7;
    pub const ABILITIES: u32 = 0x8;
}

mod ability {
    pub const GROUP: u32 = 0x69;
}

mod sys_vt {
    pub const READ_FILE: u32 = 0x00;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

mod btl_state {
    pub const FORCE_HIT: u32 = 0x3a;
    pub const FORCE_RARE_DROP: u32 = 0x41;
    pub const MULTIPLY_AP100: u32 = 0x42;
    pub const MULTIPLY_GIL100: u32 = 0x43;
}

pub fn ms_effect_set_motion_alias(c: &mut Ctx, id: i32, b: i32) -> i32 {
    call::<i32>(c, F_MsEffectSetMotion, &[id.into(), b.into()])
}

pub fn ms_test_check_motion(c: &mut Ctx, v: i32) -> i32 {
    call::<i32>(c, F_MsEffectCheckMotion, &[v.into()])
}

pub fn ms_btl_get_init(c: &mut Ctx) {
    ms_btl_get_clear(c, btlgetdata, 7);
}

pub fn ms_btl_get_clear(c: &mut Ctx, b: u32, n: i32) {
    call::<()>(c, F_MsStructClear, &[b.into(), (rewards::SIZE as i32).into()]);
    for i in 0u32..8 {
        let v = n.wrapping_shl(12).wrapping_add(i as i32) as u16;
        c.set_u16(b + rewards::EQUIPMENT_IDS + 2 * i, v);
    }
}

pub fn ms_btl_start_ap(c: &mut Ctx) {
    for i in 0u32..18 {
        let v = c.int(btlgetdata + rewards::NEXT_AP + 4 * i);
        c.set_int(btlgetdata + rewards::CURRENT_AP + 4 * i, v);
    }
}

pub fn ms_btl_get_term(c: &mut Ctx) {
    for i in 0u32..18 {
        let chr = call::<u32>(c, F_MsGetChr, &[(i as i32).into()]);
        let participated = c.i8(btlgetdata + rewards::PARTICIPATED + i);
        let death = c.i8(chr + btl_chr::CONDITION_DEATH);
        let stone = c.i8(chr + btl_chr::CONDITION_STONE);
        if participated == 0 || death != 0 || stone != 0 {
            let cur = c.int(btlgetdata + rewards::CURRENT_AP + 4 * i);
            c.set_int(btlgetdata + rewards::NEXT_AP + 4 * i, cur);
        }
        let present = c.i8(btlgetdata + rewards::PRESENT + i);
        if present != 0 {
            call::<i32>(c, F_MsSaveAddInfoData, &[(i as i32).into(), 0i32.into()]);
        }
    }
    c.set_int(btlgetdata + rewards::VALUE_C8, 0);
}

pub fn battle_rewards_add_item(c: &mut Ctx, id: i32, n: i32, rw: u32) {
    if id != 0 && n > 0 {
        let cnt = c.i8(rw + rewards::ITEM_COUNT) as i32;
        for i in 0i32..cnt {
            let iu = i as u32;
            if id == c.u16(rw + rewards::ITEM_IDS + 2 * iu) as i32 {
                let q = c.u8(rw + rewards::QUANTITIES + iu) as i32;
                let v = call::<i32>(c, F_MsCheckRange, &[q.wrapping_add(n).into(), 0i32.into(), 99i32.into()]);
                c.set_u8(rw + rewards::QUANTITIES + iu, v as u8);
                return;
            }
        }
        if cnt < 8 {
            let ci = cnt as u32;
            c.set_u16(rw + rewards::ITEM_IDS + 2 * ci, id as u16);
            let v = call::<i32>(c, F_MsCheckRange, &[n.into(), 0i32.into(), 99i32.into()]);
            c.set_u8(rw + rewards::QUANTITIES + ci, v as u8);
            c.set_u8(rw + rewards::ITEM_COUNT, (cnt + 1) as u8);
        }
    }
}

pub fn battle_rewards_new_gear(c: &mut Ctx, rw: u32) -> i32 {
    let n = c.i8(rw + rewards::EQUIPMENT_COUNT) as i32;
    if n < 8 {
        let g = rw + rewards::EQUIPMENT + n as u32 * saved_gear::SIZE;
        call::<()>(c, F_MsStructClear, &[g.into(), (saved_gear::SIZE as i32).into()]);
        c.set_u8(rw + rewards::EQUIPMENT_COUNT, (n + 1) as u8);
        return n;
    }
    -1
}

pub fn ms_get_ability_group(c: &mut Ctx, id: i32) -> i32 {
    if id != 0 {
        let table = c.word(g_MsRomAbilityTable);
        let e = call::<u32>(c, F_MsGetExcelData, &[(id & 0xFFF).into(), table.into(), 0u32.into()]);
        return c.u8(e + ability::GROUP) as i32;
    }
    -1
}

pub fn battle_rewards_add_gear(c: &mut Ctx, chr_id: i32, tbl: u32, rw: u32) -> i32 {
    let n = battle_rewards_new_gear(c, rw);
    if n >= 0 {
        let r = rw + rewards::EQUIPMENT + n as u32 * saved_gear::SIZE;
        c.set_u8(r + saved_gear::OCCUPIED, 1);
        c.set_u8(r + saved_gear::FLAGS, 0);
        let is_ply = chr_id < 7;
        let mut joined = 0i32;
        for i in 0i32..7 {
            if call::<i32>(c, F_MsGetSavePlyJoined, &[i.into()]) != 0 {
                joined += 1;
            }
        }
        let mut owner = if is_ply {
            joined += 3;
            chr_id
        } else {
            0
        };
        let roll = call::<i32>(c, F_brnd, &[12i32.into()]);
        let rnd = if joined == 0 { roll } else { roll % joined };
        let mut cnt = 0i32;
        for i in 0i32..7 {
            if call::<i32>(c, F_MsGetSavePlyJoined, &[i.into()]) != 0 {
                cnt += 1;
                if cnt > rnd {
                    owner = i;
                    break;
                }
            }
        }
        c.set_u8(r + saved_gear::OWNER, owner as u8);
        let kind = call::<i32>(c, F_brnd, &[12i32.into()]) & 1;
        c.set_u8(r + saved_gear::KIND, kind as u8);
        c.set_u8(r + saved_gear::EQUIPPED_BY, 0xFF);
        let df = c.u8(tbl + item_slot::EQUIPMENT_DAMAGE_FORMULA);
        c.set_u8(r + saved_gear::DAMAGE_FORMULA, df);
        let ap = c.u8(tbl + item_slot::EQUIPMENT_ATTACK_POWER);
        c.set_u8(r + saved_gear::ATTACK_POWER, ap);
        let cb = c.u8(tbl + item_slot::EQUIPMENT_CRIT_BONUS);
        c.set_u8(r + saved_gear::CRIT_BONUS, cb);
        let r1 = (call::<i32>(c, F_brnd, &[12i32.into()]) & 7) + 1;
        let r2 = (call::<i32>(c, F_brnd, &[12i32.into()]) & 7) + 1;
        let slot_base = c.u8(tbl + item_slot::SLOT_ROLL_BASE) as i32;
        let slots_v = call::<i32>(
            c,
            F_MsCheckRange,
            &[((slot_base + r1 - 5) / 4).into(), 1i32.into(), 4i32.into()],
        );
        c.set_u8(r + saved_gear::SLOTS, slots_v as u8);
        let ow = c.u8(r + saved_gear::OWNER) as u32;
        let kd = c.u8(r + saved_gear::KIND) as u32;
        let abil_tbl = tbl + item_slot::EQUIPMENT_ABILITIES + 2 * ((ow << 4) + (kd << 3));
        let mut num_abil = (c.u8(tbl + item_slot::ABILITY_ROLL_BASE) as i32 + r2 - 5) / 8;
        let mut slots = 0i32;
        let mut a = c.u16(abil_tbl);
        let r_slots = c.u8(r + saved_gear::SLOTS) as i32;
        if slots < r_slots && a != 0 {
            c.set_u16(r + saved_gear::ABILITIES, a);
            slots = 1;
        }
        while num_abil > 0 {
            if slots < c.u8(r + saved_gear::SLOTS) as i32 {
                let idx = (call::<i32>(c, F_brnd, &[13i32.into()]) % 7) + 1;
                a = c.u16(abil_tbl + 2 * idx as u32);
                if a != 0 {
                    let g = ms_get_ability_group(c, a as i32);
                    for i in 0..slots {
                        let existing = c.u16(r + saved_gear::ABILITIES + 2 * i as u32) as i32;
                        if ms_get_ability_group(c, existing) == g {
                            a = 0;
                            break;
                        }
                    }
                    if a != 0 {
                        c.set_u16(r + saved_gear::ABILITIES + 2 * slots as u32, a);
                        slots += 1;
                    }
                }
            } else {
                break;
            }
            num_abil -= 1;
        }
        while slots < 4 {
            c.set_u16(r + saved_gear::ABILITIES + 2 * slots as u32, 0xFF);
            slots += 1;
        }
        let name_id = call::<i32>(c, F_MsWeaponNameNum, &[r.into()]);
        c.set_u16(r + saved_gear::NAME_ID, name_id as u16);
        let owner_now = c.u8(r + saved_gear::OWNER) as i32;
        let name_now = c.u16(r + saved_gear::NAME_ID) as i32;
        call::<u32>(c, F_MsWeaponName, &[name_now.into(), owner_now.into(), 0i32.into(), (r + saved_gear::MODEL).into()]);
        return 0;
    }
    -1
}

pub fn ms_set_weapon_name(c: &mut Ctx, r: u32) {
    let name_id = call::<i32>(c, F_MsWeaponNameNum, &[r.into()]);
    c.set_u16(r + saved_gear::NAME_ID, name_id as u16);
    let owner = c.u8(r + saved_gear::OWNER) as i32;
    let name = c.u16(r + saved_gear::NAME_ID) as i32;
    call::<u32>(c, F_MsWeaponName, &[name.into(), owner.into(), 0i32.into(), (r + saved_gear::MODEL).into()]);
}

pub fn ms_ap_up(c: &mut Ctx, idx: i32, chr: u32, v: i32, r: i32) -> i32 {
    let mut r = r;
    if c.i8(chr + btl_chr::CONDITION_ESCAPED) == 0 {
        let mut add = 0i32;
        let flags1 = c.u16(chr + btl_chr::ABILITY_FLAGS1) as i32;
        if ((flags1 >> ab1::NO_AP) & 1) == 0 {
            add = v;
        }
        if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 && c.i8(chr + btl_chr::CONDITION_DEATH) == 0 {
            if ((flags1 >> ab1::GILLIONAIRE) & 1) != 0 {
                r = 2;
            }
            if ((flags1 >> ab1::TRIPLE_AP) & 1) != 0 {
                add = add.wrapping_mul(3);
            } else {
                add = add.wrapping_shl(((flags1 >> ab1::DOUBLE_AP) & 1) as u32);
            }
        }
        let cur = c.int(btlgetdata + rewards::NEXT_AP + 4 * idx as u32);
        let nv = call::<i32>(c, F_MsCheckRange, &[cur.wrapping_add(add).into(), 0i32.into(), 999999999i32.into()]);
        c.set_int(btlgetdata + rewards::NEXT_AP + 4 * idx as u32, nv);
    }
    r
}

pub fn ms_get_item(c: &mut Ctx, chr_id: i32, chr: u32, slot: u32, second: i32, flags: i32) {
    if slot != 0 {
        let k: u32 = if second != 0 { 1 } else { 0 };
        let mut ap = c.u16(slot + item_slot::AP + 2 * k) as i32;
        let drops = slot + item_slot::DROPS + item_slot::DROP_SIZE * k;
        if c.i8(btl + btl_state::MULTIPLY_AP100) != 0 {
            ap = ap.wrapping_mul(100);
        }
        let mut gil = c.u16(slot + item_slot::GIL) as i32;
        let mut r = 1i32;
        if c.i8(btl + btl_state::MULTIPLY_GIL100) != 0 {
            gil = gil.wrapping_mul(100);
        }
        for i in 0i32..18 {
            let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
            r = ms_ap_up(c, i, ch, ap, r);
        }
        if c.u8(chr + btl_chr::DEATH_CAUSE) == 2 {
            let g1 = call::<i32>(c, F_MsGetRndChr, &[chr_id.into(), 0i32.into()]);
            let r1 = call::<i32>(c, F_brnd, &[g1.into()]);
            let g2 = call::<i32>(c, F_MsGetRndChr, &[chr_id.into(), 0i32.into()]);
            let r2 = call::<i32>(c, F_brnd, &[g2.into()]);
            let bq = c.u8(slot + item_slot::BRIBE_QUANTITY) as f32;
            let bt = c.int(chr + btl_chr::BRIBE_THRESHOLD) as f32;
            let s = call::<f32>(c, F_sqrtf, &[bt.into()]);
            let t = fmul(bq, s);
            let t = fmul(t, 0.0625f32);
            let t = fmul(t, ((r1 % 11) + 20) as f32);
            let u = fdiv(t, 25.0f32);
            let w = fadd(u, (r2 & 1) as f32);
            let cnt = call::<i32>(c, F_MsCheckRange, &[ftoi(w).into(), 1i32.into(), 99i32.into()]);
            let bribe = c.u16(slot + item_slot::BRIBE_ITEM) as i32;
            battle_rewards_add_item(c, bribe, cnt, btlgetdata);
        } else {
            let old = c.int(btlgetdata + rewards::GIL);
            let nv = call::<i32>(
                c,
                F_MsCheckRange,
                &[old.wrapping_add(gil.wrapping_mul(r)).into(), 0i32.into(), 999999999i32.into()],
            );
            c.set_int(btlgetdata + rewards::GIL, nv);
            for i in 0u32..2 {
                let roll = call::<i32>(c, F_brnd, &[10i32.into()]) % 255;
                let rate = c.u8(slot + item_slot::DROP_RATES + i) as i32;
                if roll < rate || (c.i8(btl + btl_state::FORCE_HIT) != 0 && rate != 0) {
                    let r11 = call::<i32>(c, F_brnd, &[11i32.into()]) & 0xFF;
                    let rare = if r11 < 0x20 || c.i8(btl + btl_state::FORCE_RARE_DROP) != 0 { 1u32 } else { 0u32 };
                    let idx = i * 2 + rare;
                    let drop_base = drops + item_slot::DROP_SIZE * i;
                    let mut id = c.u16(drop_base + 2 * idx) as i32;
                    let cnt = c.u8(drop_base + 8 + idx) as i32;
                    if ((flags >> 1) & 1) != 0 {
                        id = 0x2046;
                    } else if ((flags >> 2) & 1) != 0 {
                        id = 0x2047;
                    } else if ((flags >> 3) & 1) != 0 {
                        id = 0x2048;
                    } else if ((flags >> 4) & 1) != 0 {
                    } else if ((flags >> 5) & 1) != 0 {
                        id = 0x2049;
                    }
                    battle_rewards_add_item(c, id, cnt, btlgetdata);
                }
            }
        }
        let roll = call::<i32>(c, F_brnd, &[10i32.into()]) % 255;
        let gear_rate = c.u8(slot + item_slot::EQUIPMENT_RATE) as i32;
        if roll < gear_rate || (c.i8(btl + btl_state::FORCE_HIT) != 0 && gear_rate != 0) {
            battle_rewards_add_gear(c, chr_id, slot, btlgetdata);
        }
    }
}

pub fn ms_debug_add_weapon(c: &mut Ctx, arg0: i32, arg1: i32, arg2: i32) -> i32 {
    let mut var16: u32 = 0;
    if arg0 != 0 {
        let temp = battle_rewards_new_gear(c, btlgetdata);
        if temp >= 0 {
            var16 = btlgetdata + rewards::EQUIPMENT + temp as u32 * saved_gear::SIZE;
        }
    } else {
        for var5 in 0u32..200 {
            let e = g_SaveEquipment + var5 * saved_gear::SIZE;
            if c.u8(e + saved_gear::OCCUPIED) == 0 {
                var16 = e;
                break;
            }
        }
    }
    if var16 != 0 {
        let e = var16;
        c.set_u16(e + saved_gear::NAME_ID, arg2 as u16);
        c.set_u8(e + saved_gear::OCCUPIED, 1);
        c.set_u8(e + saved_gear::FLAGS, 0);
        c.set_u8(e + saved_gear::OWNER, arg1 as u8);
        c.set_u8(e + saved_gear::KIND, 0);
        c.set_u8(e + saved_gear::EQUIPPED_BY, 0xFF);
        c.set_u8(e + saved_gear::DAMAGE_FORMULA, 1);
        c.set_u8(e + saved_gear::ATTACK_POWER, 1);
        c.set_u8(e + saved_gear::CRIT_BONUS, 0);
        c.set_u8(e + saved_gear::SLOTS, 1);
        for i in 0u32..4 {
            c.set_u16(e + saved_gear::ABILITIES + 2 * i, 0xFF);
        }
        return 0;
    }
    -1
}

pub fn ms_field_item_read(c: &mut Ctx) {
    let cd = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(cd + sys_vt::F10);
    call::<i16>(c, f10, &[0xDi32.into()]);

    let cd = call::<u32>(c, F_GetCD, &[]);
    let f14 = c.word(cd + sys_vt::F14);
    let size0 = call::<i32>(c, f14, &[0x19i32.into()]);
    c.set_int(g_MsFieldItemTable0Size, size0);
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let t0 = call::<u32>(
        c,
        F_user_malloc,
        &[size0.into(), 5i32.into(), g_MsFieldItemMemLabel.into(), (-1i32).into()],
    );
    c.set_word(g_MsFieldItemTable0, t0);
    call::<()>(c, F_MsMemCheckRegist, &[t0.into(), size0.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read0 = c.word(cd + sys_vt::READ_FILE);
    call::<i32>(c, read0, &[0x19i32.into(), t0.into(), 0i32.into(), 0i32.into()]);

    let cd = call::<u32>(c, F_GetCD, &[]);
    let f14 = c.word(cd + sys_vt::F14);
    let size1 = call::<i32>(c, f14, &[0x1Ai32.into()]);
    c.set_int(g_MsFieldItemTable1Size, size1);
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    let t1 = call::<u32>(
        c,
        F_user_malloc,
        &[size1.into(), 5i32.into(), g_MsFieldItemWeaponMemLabel.into(), (-1i32).into()],
    );
    c.set_word(g_MsFieldItemTable1, t1);
    call::<()>(c, F_MsMemCheckRegist, &[t1.into(), size1.into()]);
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read1 = c.word(cd + sys_vt::READ_FILE);
    call::<i32>(c, read1, &[0x1Ai32.into(), t1.into(), 0i32.into(), 0i32.into()]);
}

pub fn ms_field_item_free(c: &mut Ctx) {
    let t0 = c.word(g_MsFieldItemTable0);
    if t0 != 0 {
        call::<()>(c, F_user_free, &[t0.into(), 5i32.into()]);
        c.set_word(g_MsFieldItemTable0, 0);
    }
    let t1 = c.word(g_MsFieldItemTable1);
    if t1 != 0 {
        call::<()>(c, F_user_free, &[t1.into(), 5i32.into()]);
        c.set_word(g_MsFieldItemTable1, 0);
    }
}

pub fn ms_field_item_get(c: &mut Ctx, a: i32) -> u32 {
    ms_field_item_get_rewards(c, a, btlgetdata);
    btlgetdata
}

pub fn ms_field_item_get_mes(c: &mut Ctx, a: i32) -> u32 {
    ms_btl_get_clear(c, btlgetdata_mes, 0xB);
    ms_field_item_get_rewards(c, a, btlgetdata_mes);
    btlgetdata_mes
}

pub fn ms_field_item_get_rewards(c: &mut Ctx, idx: i32, buf: u32) {
    let table0 = c.word(g_MsFieldItemTable0);
    let ent = call::<u32>(c, F_MsGetExcelData, &[idx.into(), table0.into(), 0u32.into()]);
    let kind = c.u8(ent + field_reward::KIND);
    match kind {
        2 => {
            let q = c.u8(ent + field_reward::QUANTITY) as i32;
            let id = c.u16(ent + field_reward::ID) as i32;
            battle_rewards_add_item(c, id, q, buf);
        }
        10 => {
            c.set_u8(buf + rewards::HAS_KEY_ITEM, 1);
            let id = c.u16(ent + field_reward::ID);
            c.set_u16(buf + rewards::KEY_ITEM_ID, id);
        }
        5 => {
            let slot = battle_rewards_new_gear(c, buf);
            if slot >= 0 {
                let id = c.u16(ent + field_reward::ID) as i32;
                let table1 = c.word(g_MsFieldItemTable1);
                let wrom = call::<u32>(c, F_MsGetExcelData, &[id.into(), table1.into(), 0u32.into()]);
                let w = buf + rewards::EQUIPMENT + slot as u32 * saved_gear::SIZE;
                c.set_u8(w + saved_gear::OCCUPIED, 1);
                let f = c.u8(wrom + field_gear::FLAGS);
                c.set_u8(w + saved_gear::FLAGS, f);
                let o = c.u8(wrom + field_gear::OWNER);
                c.set_u8(w + saved_gear::OWNER, o);
                let k = c.u8(wrom + field_gear::KIND);
                c.set_u8(w + saved_gear::KIND, k);
                c.set_u8(w + saved_gear::EQUIPPED_BY, 0xFF);
                let df = c.u8(wrom + field_gear::DAMAGE_FORMULA);
                c.set_u8(w + saved_gear::DAMAGE_FORMULA, df);
                let ap = c.u8(wrom + field_gear::ATTACK_POWER);
                c.set_u8(w + saved_gear::ATTACK_POWER, ap);
                let cb = c.u8(wrom + field_gear::CRIT_BONUS);
                c.set_u8(w + saved_gear::CRIT_BONUS, cb);
                let mut slots = c.u8(wrom + field_gear::SLOTS) as i32;
                let mut n = 0i32;
                for i in 0u32..4 {
                    let mut ab = c.u16(wrom + field_gear::ABILITIES + 2 * i) as i32;
                    if ab == 0 {
                        ab = 0xFF;
                    }
                    c.set_u16(w + saved_gear::ABILITIES + 2 * i, ab as u16);
                    if ab != 0xFF {
                        n += 1;
                    }
                }
                if slots < n {
                    slots = n;
                }
                c.set_u8(w + saved_gear::SLOTS, slots as u8);
                let name_id = call::<i32>(c, F_MsWeaponNameNum, &[w.into()]);
                c.set_u16(w + saved_gear::NAME_ID, name_id as u16);
                let owner = c.u8(w + saved_gear::OWNER) as i32;
                let name = c.u16(w + saved_gear::NAME_ID) as i32;
                call::<u32>(c, F_MsWeaponName, &[name.into(), owner.into(), 0i32.into(), (w + saved_gear::MODEL).into()]);
            }
        }
        _ => {
            let q = c.u8(ent + field_reward::QUANTITY) as i32;
            let gil = c.int(buf + rewards::GIL);
            c.set_int(buf + rewards::GIL, gil.wrapping_add(q.wrapping_mul(100)));
        }
    }
}

game! {
    F_MsEffectSetMotionAlias => ms_effect_set_motion_alias(i32, i32) -> i32;
    F_MsTestCheckMotion => ms_test_check_motion(i32) -> i32;
    F_MsBtlGetInit => ms_btl_get_init();
    F_MsBtlGetClear => ms_btl_get_clear(u32, i32);
    F_MsBtlStartAP => ms_btl_start_ap();
    F_MsBtlGetTerm => ms_btl_get_term();
    F_BattleRewards_AddItem => battle_rewards_add_item(i32, i32, u32);
    F_BattleRewards_NewGear => battle_rewards_new_gear(u32) -> i32;
    F_MsGetAbilityGroup => ms_get_ability_group(i32) -> i32;
    F_BattleRewards_AddGear => battle_rewards_add_gear(i32, u32, u32) -> i32;
    F_MsSetWeaponName => ms_set_weapon_name(u32);
    F_MsApUp => ms_ap_up(i32, u32, i32, i32) -> i32;
    F_MsGetItem => ms_get_item(i32, u32, u32, i32, i32);
    F_MsDebugAddWeapon => ms_debug_add_weapon(i32, i32, i32) -> i32;
    F_MsFieldItemRead => ms_field_item_read();
    F_MsFieldItemFree => ms_field_item_free();
    F_MsFieldItemGet => ms_field_item_get(i32) -> u32;
    F_MsFieldItemGetMes => ms_field_item_get_mes(i32) -> u32;
    F_MsFieldItemGetRewards => ms_field_item_get_rewards(i32, u32);
}
