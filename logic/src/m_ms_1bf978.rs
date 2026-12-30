//! Save-game equipment, item, command and level helpers (the low part of the Ms module, 0x1bf978-0x1c0720).
use crate::prelude::*;

mod save_data {
    pub const LOVE_PARAMS: u32 = 0x2c;
    pub const ITEM_IDS: u32 = 0x3ecc;
    pub const ITEM_COUNTS: u32 = 0x40cc;
    pub const EQUIPMENT: u32 = 0x449c;
    pub const SLOTS: u32 = 0x55cc;
    pub const COMMAND_USE: u32 = 0x6034;
}

mod save_equipment {
    pub const NAME_ID: u32 = 0x0;
    pub const OCCUPIED: u32 = 0x2;
    pub const FLAGS: u32 = 0x3;
    pub const OWNER: u32 = 0x4;
    pub const KIND: u32 = 0x5;
    pub const EQUIPPED_BY: u32 = 0x6;
    pub const MODEL: u32 = 0xc;
    pub const SIZE: u32 = 0x16;
}

mod party_slot {
    pub const WEAPON: u32 = 0x2d;
    pub const ARMOR: u32 = 0x2e;
    pub const SIZE: u32 = 0x94;
}

mod save_command_use {
    pub const SIZE: u32 = 0x2c;
}

mod battle_item {
    pub const FLAGS: u32 = 0x1c;
}

mod battle_player {
    pub const API_CUBIC: u32 = 0x11;
    pub const API_QUADRATIC: u32 = 0x12;
    pub const API_LINEAR: u32 = 0x13;
}

mod btl_inv {
    pub const EQUIPMENT: u32 = 0x1c56;
    pub const ITEMS: u32 = 0x1de6;
    pub const USE_ITEMS: u32 = 0x1ec6;
    pub const PENDING_USE_ITEM: u32 = 0x2078;
}

pub fn ms_set_save_command_use(c: &mut Ctx, id: i32, cmd: i32, on: i32) -> i32 {
    if (cmd >> 12) == 3 && id < 18 {
        let cmd = cmd & 0xFFF;
        let i = cmd / 16;
        let p = g_SaveCommandUse.wrapping_add((id as u32).wrapping_mul(save_command_use::SIZE));
        let bit = cmd & 15;
        let inv = (1i32 << bit) ^ 0xFFFF;
        let mut m = 1i32 << bit;
        if on == 0 {
            m = 0;
        }
        let addr = p + i as u32 * 2;
        let old = c.u16(addr) as i32;
        c.set_u16(addr, ((old & inv) | m) as u16);
    }
    0
}

pub fn ms_get_save_command_use(c: &mut Ctx, id: i32, cmd: i32) -> i32 {
    let mut r = 0;
    if (cmd >> 12) == 3 && id < 18 {
        let cmd = cmd & 0xFFF;
        let i = cmd / 16;
        let p = g_SaveCommandUse.wrapping_add((id as u32).wrapping_mul(save_command_use::SIZE));
        let m = 1i32 << (cmd & 15);
        let bits = c.u16(p + i as u32 * 2) as i32;
        if (bits & m) != 0 {
            r = 1;
        }
    }
    r
}

pub fn ms_add_love_param(c: &mut Ctx, i: i32, add: i32) -> i32 {
    let mut v: u32 = 0;
    if (i as u32).wrapping_sub(1) < 7 {
        let addr = g_SaveData + save_data::LOVE_PARAMS + (i as u32) * 4;
        v = c.word(addr);
        v = v.wrapping_add(add as u32);
        if v < 0xFFFFFFF {
            c.set_word(addr, v);
        }
    }
    v as i32
}

pub fn ms_save_item_type_buffer(c: &mut Ctx, n: u32) -> u32 {
    if n != 0 {
        c.set_int(n, 0x70);
    }
    g_SaveItemIds
}

pub fn ms_set_item_check(c: &mut Ctx, n: i32, bits: u32) {
    let n = n & 0xFFF;
    let mask = 1i32 << (n & 15);
    let addr = bits + (n / 16) as u32 * 2;
    let old = c.u16(addr) as i32;
    c.set_u16(addr, (old | mask) as u16);
}

pub fn ms_save_item_num_buffer(c: &mut Ctx, n: u32) -> u32 {
    if n != 0 {
        c.set_int(n, 0x70);
    }
    g_SaveItemCounts
}

pub fn ms_save_item_use(c: &mut Ctx, item: i32, delta: i32) -> i32 {
    let mut empty: i32 = -1;
    if (item >> 12) != 2 || delta == 0 {
        return -1;
    }
    for i in 0..0x70u32 {
        let id_addr = g_SaveData + save_data::ITEM_IDS + i * 2;
        let count_addr = g_SaveData + save_data::ITEM_COUNTS + i;
        let id_i = c.u16(id_addr) as i32;
        let cnt_i = c.u8(count_addr) as i32;
        if item == id_i && cnt_i != 0 {
            if delta >= 0 || cnt_i.wrapping_add(delta) >= 0 {
                let cur = cnt_i;
                let next = call::<i32>(
                    c,
                    F_MsCheckRange,
                    &[cur.wrapping_add(delta).into(), 0i32.into(), 99i32.into()],
                );
                c.set_u8(count_addr, next as u8);
                if next != cur {
                    if delta > 0 {
                        let check = ms_get_item_check(c);
                        ms_set_item_check(c, item, check);
                    } else if delta < 0 {
                        let usev = ms_get_save_item_use(c);
                        ms_set_item_check(c, item, usev);
                    }
                }
                if next == 0 {
                    c.set_u16(id_addr, 0xFF);
                }
                ms_set_item_window(c);
                return 0;
            }
        }
        if (id_i == 0 || cnt_i == 0) && empty < 0 {
            empty = i as i32;
        }
    }
    if empty >= 0 && delta > 0 {
        let e = empty as u32;
        c.set_u16(g_SaveData + save_data::ITEM_IDS + e * 2, item as u16);
        let v = call::<i32>(
            c,
            F_MsCheckRange,
            &[delta.into(), 0i32.into(), 99i32.into()],
        );
        c.set_u8(g_SaveData + save_data::ITEM_COUNTS + e, v as u8);
        ms_set_item_window(c);
        return 0;
    }
    -1
}

pub fn ms_set_item_window(c: &mut Ctx) {
    with_stack(c, 4, |c, n_ptr| {
        let list = ms_save_item_type_buffer(c, n_ptr);
        let n = c.int(n_ptr);
        let mut use_count: i32 = 0;
        let mut item_count: i32 = 0;
        for i in 0..n {
            let k = c.u16(list + i as u32 * 2) as i32;
            if k == 0xFF {
                continue;
            }
            let item = call::<u32>(c, F_MsGetRomItem, &[k.into(), 0u32.into()]);
            let f = c.word(item + battle_item::FLAGS);
            if (f >> 1) & 1 != 0 {
                if (f >> 10) & 1 != 0 {
                    c.set_u16(btl + btl_inv::USE_ITEMS + use_count as u32 * 2, k as u16);
                    use_count += 1;
                } else {
                    c.set_u16(btl + btl_inv::ITEMS + item_count as u32 * 2, k as u16);
                    item_count += 1;
                }
            }
        }
        while use_count < 0x70 {
            c.set_u16(btl + btl_inv::USE_ITEMS + use_count as u32 * 2, 0xFF);
            use_count += 1;
        }
        while item_count < 0x70 {
            c.set_u16(btl + btl_inv::ITEMS + item_count as u32 * 2, 0xFF);
            item_count += 1;
        }
    });
}

pub fn ms_get_save_item_num(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    for i in 0..0x70u32 {
        let item_id = c.u16(g_SaveData + save_data::ITEM_IDS + i * 2) as i32;
        let count = c.u8(g_SaveData + save_data::ITEM_COUNTS + i) as i32;
        if id == item_id && count != 0 {
            r = count;
            if id == c.u16(btl + btl_inv::PENDING_USE_ITEM) as i32 {
                r -= 1;
            }
            if r < 0 {
                r = 0;
            }
            break;
        }
    }
    r
}

pub fn ms_set_use_item(c: &mut Ctx, v_arg: i32) {
    let v = v_arg as i16;
    c.set_u16(g_BtlPendingUseItem, v as u16);
}

pub fn ms_get_item_check(_c: &mut Ctx) -> u32 {
    g_SaveItemCheck
}

pub fn ms_get_save_item_use(_c: &mut Ctx) -> u32 {
    g_SaveItemUse
}

pub fn ms_get_save_weapon(c: &mut Ctx, id: i32, name_out: u32) -> u32 {
    if id == 0xFF {
        return 0;
    }
    let raw = id;
    let mut id = id & 0xFFF;
    let p = match raw >> 12 {
        7 => {
            if (id as u32) >= 8 {
                id = 0;
            }
            g_BtlGetDataEquipment + id as u32 * save_equipment::SIZE
        }
        0xB => {
            if (id as u32) >= 8 {
                id = 0;
            }
            g_BtlGetDataMesEquipment + id as u32 * save_equipment::SIZE
        }
        _ => {
            if (id as u32) >= 200 {
                id = 0;
            }
            g_SaveEquipment + id as u32 * save_equipment::SIZE
        }
    };
    if name_out != 0 {
        let name = ms_get_save_weapon_name(c, raw);
        c.set_word(name_out, name);
    }
    p
}

pub fn ms_equip_save_weapon(c: &mut Ctx, arg: i32, which: i32, id: i32) {
    let slot = arg as u8;
    let p = g_SavePartySlots + slot as u32 * party_slot::SIZE;
    let id = id & 0xFFF;
    let old = if which == 0 {
        c.u8(p + party_slot::WEAPON)
    } else {
        c.u8(p + party_slot::ARMOR)
    };
    if old != 0xFF {
        let e = ms_get_save_weapon(c, old as i32, 0);
        c.set_u8(e + save_equipment::EQUIPPED_BY, 0xFF);
    }
    if id != 0xFF {
        let e = ms_get_save_weapon(c, id, 0);
        c.set_u8(e + save_equipment::EQUIPPED_BY, slot);
    }
    if which == 0 {
        c.set_u8(p + party_slot::WEAPON, id as u8);
    } else {
        c.set_u8(p + party_slot::ARMOR, id as u8);
    }
}

pub fn ms_get_save_weapon_name(c: &mut Ctx, a: i32) -> u32 {
    let k = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
    let p = ms_get_save_weapon(c, a, 0);
    if p != 0 {
        let name_id = c.u16(p + save_equipment::NAME_ID) as i32;
        let owner = c.u8(p + save_equipment::OWNER) as i32;
        return call::<u32>(
            c,
            F_MsWeaponName,
            &[name_id.into(), owner.into(), k.into(), 0u32.into()],
        );
    }
    0
}

pub fn ms_get_save_chr_weapon_model(c: &mut Ctx, id: i32) -> i32 {
    let slot = g_SavePartySlots.wrapping_add((id as u32).wrapping_mul(party_slot::SIZE));
    let weapon = c.u8(slot + party_slot::WEAPON);
    let p = ms_get_save_weapon(c, weapon as i32, 0);
    if p != 0 {
        return c.u16(p + save_equipment::MODEL) as i32;
    }
    0
}

pub fn ms_get_save_chr_armor_model(c: &mut Ctx, id: i32) -> i32 {
    let slot = g_SavePartySlots.wrapping_add((id as u32).wrapping_mul(party_slot::SIZE));
    let armor = c.u8(slot + party_slot::ARMOR);
    let p = ms_get_save_weapon(c, armor as i32, 0);
    if p != 0 {
        return c.u16(p + save_equipment::MODEL) as i32;
    }
    0
}

pub fn ms_get_save_weapon_model(c: &mut Ctx, id: i32) -> i32 {
    if id != 0xFF {
        let p = ms_get_save_weapon(c, id, 0);
        if p != 0 {
            return c.u16(p + save_equipment::MODEL) as i32;
        }
    }
    0
}

pub fn ms_get_save_weapon_amount(c: &mut Ctx, out: u32) -> i32 {
    let mut used = 0;
    let mut n = 0;
    for i in 0..200u32 {
        let p = g_SaveData + save_data::EQUIPMENT + i * save_equipment::SIZE;
        if c.u8(p + save_equipment::OCCUPIED) != 0 {
            used += 1;
            if ((c.u8(p + save_equipment::FLAGS) >> 1) & 1) == 0 {
                n += 1;
            }
        }
    }
    if out != 0 {
        c.set_int(out, 200 - used);
    }
    n
}

pub fn ms_init_save_weapon_equip_flag(c: &mut Ctx) {
    for i in 0..200u32 {
        c.set_u8(
            g_SaveData + save_data::EQUIPMENT + i * save_equipment::SIZE + save_equipment::EQUIPPED_BY,
            0xFF,
        );
    }
    for i in 0..18u32 {
        let slot = g_SaveData + save_data::SLOTS + i * party_slot::SIZE;
        let weapon = c.u8(slot + party_slot::WEAPON);
        if weapon != 0xFF {
            let e = g_SaveData + save_data::EQUIPMENT + weapon as u32 * save_equipment::SIZE;
            c.set_u8(e + save_equipment::EQUIPPED_BY, i as u8);
        }
        let armor = c.u8(slot + party_slot::ARMOR);
        if armor != 0xFF {
            let e = g_SaveData + save_data::EQUIPMENT + armor as u32 * save_equipment::SIZE;
            c.set_u8(e + save_equipment::EQUIPPED_BY, i as u8);
        }
    }
}

pub fn ms_get_save_weapon_list(c: &mut Ctx, chr: i32, kind: i32, unequipped: i32, out: u32) -> u32 {
    let mut n: i32 = 0;
    for i in 0..200u32 {
        let p = g_SaveEquipment + i * save_equipment::SIZE;
        let mut ok = 1;
        if c.u8(p + save_equipment::OCCUPIED) != 0 {
            if ((c.u8(p + save_equipment::FLAGS) >> 1) & 1) != 0 && chr < 8 {
                continue;
            }
            if c.u8(p + save_equipment::OWNER) as i32 != chr && chr >= 0 {
                ok = 0;
            }
            if unequipped != 0 && c.u8(p + save_equipment::EQUIPPED_BY) != 0xFF {
                ok = 0;
            }
            if kind == 0 && c.u8(p + save_equipment::KIND) != 0 {
                ok = 0;
            }
            if kind == 1 && c.u8(p + save_equipment::KIND) != 1 {
                ok = 0;
            }
        }
        if ok != 0 {
            c.set_u16(btl + btl_inv::EQUIPMENT + n as u32 * 2, (0x5000 + i) as u16);
            n += 1;
        }
    }
    if out != 0 {
        c.set_int(out, n);
    }
    g_BtlWeaponList
}

pub fn ms_remove_save_weapon(c: &mut Ctx, id: i32) -> i32 {
    if id != 0xFF {
        let e = ms_get_save_weapon(c, id, 0);
        if c.u8(e + save_equipment::OCCUPIED) != 0 {
            c.set_u8(e + save_equipment::OCCUPIED, 0);
            if (id >> 12) != 7 {
                let id = id & 0xFFF;
                for i in 0..18u32 {
                    let slot = g_SaveData + save_data::SLOTS + i * party_slot::SIZE;
                    if c.u8(slot + party_slot::WEAPON) as i32 == id {
                        c.set_u8(slot + party_slot::WEAPON, 0xFF);
                    }
                    if c.u8(slot + party_slot::ARMOR) as i32 == id {
                        c.set_u8(slot + party_slot::ARMOR, 0xFF);
                    }
                }
            }
            return 0;
        }
    }
    -1
}

pub fn swap_save_gear(c: &mut Ctx, id1: i32, id2: i32) -> i32 {
    if id1 == 0xFF || id2 == 0xFF {
        return -1;
    }
    with_stack(c, save_equipment::SIZE, |c, tmp| {
        let mut id1 = id1;
        let mut id2 = id2;
        let w1 = ms_get_save_weapon(c, id1, 0);
        let w2 = ms_get_save_weapon(c, id2, 0);
        let mut ok = 1;
        for k in 0..save_equipment::SIZE {
            let v = c.u8(w1 + k);
            c.set_u8(tmp + k, v);
        }
        for k in 0..save_equipment::SIZE {
            let v = c.u8(w2 + k);
            c.set_u8(w1 + k, v);
        }
        for k in 0..save_equipment::SIZE {
            let v = c.u8(tmp + k);
            c.set_u8(w2 + k, v);
        }
        if (id1 >> 12) != 7 {
            id1 &= 0xFFF;
        } else {
            ok = 0;
        }
        if (id2 >> 12) != 7 {
            id2 &= 0xFFF;
        } else {
            ok = 0;
        }
        for i in 0..18u32 {
            let slot = g_SaveData + save_data::SLOTS + i * party_slot::SIZE;
            if c.u8(slot + party_slot::WEAPON) as i32 == id1 {
                if ok != 0 {
                    c.set_u8(w2 + save_equipment::EQUIPPED_BY, i as u8);
                    c.set_u8(slot + party_slot::WEAPON, id2 as u8);
                } else {
                    c.set_u8(w2 + save_equipment::EQUIPPED_BY, 0xFF);
                    c.set_u8(slot + party_slot::WEAPON, 0xFF);
                }
            } else if c.u8(slot + party_slot::WEAPON) as i32 == id2 {
                if ok != 0 {
                    c.set_u8(w1 + save_equipment::EQUIPPED_BY, i as u8);
                    c.set_u8(slot + party_slot::WEAPON, id1 as u8);
                } else {
                    c.set_u8(w1 + save_equipment::EQUIPPED_BY, 0xFF);
                    c.set_u8(slot + party_slot::WEAPON, 0xFF);
                }
            }
            if c.u8(slot + party_slot::ARMOR) as i32 == id1 {
                if ok != 0 {
                    c.set_u8(w2 + save_equipment::EQUIPPED_BY, i as u8);
                    c.set_u8(slot + party_slot::ARMOR, id2 as u8);
                } else {
                    c.set_u8(w2 + save_equipment::EQUIPPED_BY, 0xFF);
                    c.set_u8(slot + party_slot::ARMOR, 0xFF);
                }
            } else if c.u8(slot + party_slot::ARMOR) as i32 == id2 {
                if ok != 0 {
                    c.set_u8(w1 + save_equipment::EQUIPPED_BY, i as u8);
                    c.set_u8(slot + party_slot::ARMOR, id1 as u8);
                } else {
                    c.set_u8(w1 + save_equipment::EQUIPPED_BY, 0xFF);
                    c.set_u8(slot + party_slot::ARMOR, 0xFF);
                }
            }
        }
        0
    })
}

pub fn ms_add_equipment(c: &mut Ctx, src: u32) -> i32 {
    for i in 0..200i32 {
        let p = g_SaveEquipment + i as u32 * save_equipment::SIZE;
        if c.u8(p + save_equipment::OCCUPIED) == 0 {
            for k in 0..save_equipment::SIZE {
                let v = c.u8(src + k);
                c.set_u8(p + k, v);
            }
            c.set_u8(p + save_equipment::OCCUPIED, 1);
            c.set_u8(p + save_equipment::EQUIPPED_BY, 0xFF);
            return 0x5000 + i;
        }
    }
    0
}

pub fn ms_calc_level_from_ap(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let mut i: i32 = 0;
    while ms_calc_level_ap(c, a, i.wrapping_add(1)) <= b {
        i = i.wrapping_add(1);
    }
    i
}

pub fn ms_calc_level_ap(c: &mut Ctx, a: i32, x: i32) -> i32 {
    let table = c.word(g_MsPlayerDataTable);
    let e = call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), 0u32.into()]);
    let sq = x.wrapping_mul(x);
    let cubic = c.u8(e + battle_player::API_CUBIC) as i32;
    let quadratic = c.u8(e + battle_player::API_QUADRATIC) as i32;
    let linear = c.u8(e + battle_player::API_LINEAR) as i32;
    x.wrapping_mul(cubic)
        .wrapping_add(quadratic)
        .wrapping_mul(sq)
        .wrapping_sub(linear)
}

pub fn func_001c06d0(c: &mut Ctx, a: i32) -> i32 {
    let table = c.word(g_MsPlayerDataTable);
    call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), 0u32.into()]);
    100
}

pub fn func_001c06f8(c: &mut Ctx, a: i32) -> i32 {
    let table = c.word(g_MsPlayerDataTable);
    call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), 0u32.into()]);
    100
}

game! {
    F_MsSetSaveCommandUse => ms_set_save_command_use(i32, i32, i32) -> i32;
    F_MsGetSaveCommandUse => ms_get_save_command_use(i32, i32) -> i32;
    F_MsAddLoveParam => ms_add_love_param(i32, i32) -> i32;
    F_MsSaveItemTypeBuffer => ms_save_item_type_buffer(u32) -> u32;
    F_MsSetItemCheck => ms_set_item_check(i32, u32);
    F_MsSaveItemNumBuffer => ms_save_item_num_buffer(u32) -> u32;
    F_MsSaveItemUse => ms_save_item_use(i32, i32) -> i32;
    F_MsSetItemWindow => ms_set_item_window();
    F_MsGetSaveItemNum => ms_get_save_item_num(i32) -> i32;
    F_MsSetUseItem => ms_set_use_item(i32);
    F_MsGetItemCheck => ms_get_item_check() -> u32;
    F_MsGetSaveItemUse => ms_get_save_item_use() -> u32;
    F_MsGetSaveWeapon => ms_get_save_weapon(i32, u32) -> u32;
    F_MsEquipSaveWeapon => ms_equip_save_weapon(i32, i32, i32);
    F_MsGetSaveWeaponName => ms_get_save_weapon_name(i32) -> u32;
    F_MsGetSaveChrWeaponModel => ms_get_save_chr_weapon_model(i32) -> i32;
    F_MsGetSaveChrArmorModel => ms_get_save_chr_armor_model(i32) -> i32;
    F_MsGetSaveWeaponModel => ms_get_save_weapon_model(i32) -> i32;
    F_MsGetSaveWeaponAmount => ms_get_save_weapon_amount(u32) -> i32;
    F_MsInitSaveWeaponEquipFlag => ms_init_save_weapon_equip_flag();
    F_MsGetSaveWeaponList => ms_get_save_weapon_list(i32, i32, i32, u32) -> u32;
    F_MsRemoveSaveWeapon => ms_remove_save_weapon(i32) -> i32;
    F_SwapSaveGear => swap_save_gear(i32, i32) -> i32;
    F_MsAddEquipment => ms_add_equipment(u32) -> i32;
    F_MsCalcLevelFromAP => ms_calc_level_from_ap(i32, i32) -> i32;
    F_MsCalcLevelAP => ms_calc_level_ap(i32, i32) -> i32;
    F_func_001C06D0 => func_001c06d0(i32) -> i32;
    F_func_001C06F8 => func_001c06f8(i32) -> i32;
}
