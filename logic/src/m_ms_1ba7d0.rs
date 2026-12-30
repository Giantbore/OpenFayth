//! Battle characters' parameters from the save (party stats, equipment, abilities), and the CTB turn order with the ram character getters.
use crate::prelude::*;

/// BtlChr fields (offsets from the BtlChr).
mod btl_chr {
    pub const PARAMS: u32 = 0x200;
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const CONDITION_DEATH: u32 = 0xa8c;
    pub const NAME_CONVERT_ON: u32 = 0xa95;
    pub const CTB_LIST_ON: u32 = 0xa97;
}

/// BattleChrParams fields (offsets from the BattleChrParams).
mod params {
    pub const NAME: u32 = 0x00;
    pub const DISPLAY_NAME: u32 = 0x28;
    pub const FLAGS250: u32 = 0x50;
    pub const EQUIPMENT_IDS: u32 = 0x52;
    pub const MAX_HP: u32 = 0x54;
    pub const MAX_MP: u32 = 0x58;
    pub const BASE_MAX_HP: u32 = 0x5c;
    pub const BASE_MAX_MP: u32 = 0x60;
    pub const STRENGTH: u32 = 0x68;
    pub const DEFENSE: u32 = 0x69;
    pub const MAGIC: u32 = 0x6a;
    pub const MAGIC_DEFENSE: u32 = 0x6b;
    pub const AGILITY: u32 = 0x6c;
    pub const LUCK: u32 = 0x6d;
    pub const EVASION: u32 = 0x6e;
    pub const ACCURACY: u32 = 0x6f;
    pub const STAT_BONUSES: u32 = 0x70;
    pub const DAMAGE_FORMULA: u32 = 0x81;
    pub const ATTACK_POWER: u32 = 0x87;
    pub const CURRENT_HP: u32 = 0x90;
    pub const CURRENT_MP: u32 = 0x94;
    pub const CRIT_BONUS: u32 = 0x98;
    pub const ATTACK_ELEMENTS: u32 = 0x99;
    pub const ELEMENT_ABSORB: u32 = 0x9a;
    pub const ELEMENT_NULL: u32 = 0x9b;
    pub const ELEMENT_RESIST: u32 = 0x9c;
    pub const ELEMENT_WEAK: u32 = 0x9d;
    pub const ATTACK_STATUS_RATE: u32 = 0x9e;
    pub const ATTACK_STATUS_TURNS: u32 = 0xb7;
    pub const ATTACK_STATUS_FLAGS: u32 = 0xc4;
    pub const STATUS_FLAGS: u32 = 0xc6;
    pub const STATUS_TURNS: u32 = 0xc8;
    pub const AUTO_STATUS: u32 = 0xea;
    pub const BASE_AUTO_STATUS: u32 = 0xf0;
    pub const EXTRA_AUTO_STATUS: u32 = 0xf6;
    pub const HAS_CONDITIONAL_AUTO: u32 = 0xfc;
    pub const STATUS_RESIST: u32 = 0x101;
    pub const EXTRA_STATUS_RESIST: u32 = 0x11a;
    pub const CTB: u32 = 0x11c;
    pub const BASE_CTB: u32 = 0x11d;
    pub const ABILITY_FLAGS: u32 = 0x17c;
}

/// BattleStatusMask fields (offsets from the mask).
mod mask {
    pub const FLAGS: u32 = 0;
    pub const TIMED: u32 = 2;
    pub const FLAGS2: u32 = 4;
}

/// BattleAutoAbility fields.
mod auto_ability {
    pub const FLAGS: u32 = 0x10;
    pub const ATTACK_ELEMENTS: u32 = 0x11;
    pub const ELEMENTS: u32 = 0x12;
    pub const ATTACK_STATUS_RATE: u32 = 0x16;
    pub const ATTACK_STATUS_TURNS: u32 = 0x2f;
    pub const STATUS_RESIST: u32 = 0x3c;
    pub const AUTO_STATUS: u32 = 0x58;
    pub const ATTACK_STATUS_FLAGS: u32 = 0x5e;
    pub const RESIST_FLAGS: u32 = 0x60;
    pub const ABILITY_FLAGS: u32 = 0x62;
}

/// SaveEquipment fields.
mod save_equipment {
    pub const DAMAGE_FORMULA: u32 = 0x8;
    pub const ATTACK_POWER: u32 = 0x9;
    pub const CRIT_BONUS: u32 = 0xa;
    pub const ABILITIES: u32 = 0xe;
}

/// PartySlot fields and size.
mod party_slot {
    pub const SIZE: u32 = 0x94;
    pub const MAX_HP: u32 = 0x24;
    pub const MAX_MP: u32 = 0x28;
    pub const WEAPON: u32 = 0x2d;
    pub const ARMOR: u32 = 0x2e;
    pub const STATS: u32 = 0x2f;
}

/// GameState fields (offsets from btl).
mod game_state {
    pub const AUTO_ABILITY_TABLE: u32 = 0x74;
    pub const TURN_ORDER: u32 = 0x130;
    pub const PREVIEW_COMMAND: u32 = 0x1520;
    pub const HAS_PREVIEW_COMMAND: u32 = 0x2116;
}

/// CtbListEntry fields and size.
mod ctb_entry {
    pub const ID: u32 = 0;
    pub const VALUE: u32 = 2;
    pub const SIZE: u32 = 4;
}

/// Enum values of types_battle.h.
mod battle_const {
    pub const TIMED_HASTE: u32 = 11;
    pub const TIMED_SLOW: u32 = 12;
    pub const ST_STONE: u32 = 2;
}

pub fn ms_set_ram_chr_param(c: &mut Ctx, chr_id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[chr_id.into()]);
    let sub = chr + btl_chr::PARAMS;
    let p = g_SavePartySlots.wrapping_add((chr_id as u32).wrapping_mul(party_slot::SIZE));

    let max_hp = c.int(p + party_slot::MAX_HP);
    let max_mp = c.int(p + party_slot::MAX_MP);
    c.set_int(sub + params::MAX_HP, max_hp);
    c.set_int(sub + params::MAX_MP, max_mp);
    c.set_int(sub + params::BASE_MAX_HP, max_hp);
    c.set_int(sub + params::BASE_MAX_MP, max_mp);

    let stat_dest = [
        params::STRENGTH,
        params::DEFENSE,
        params::MAGIC,
        params::MAGIC_DEFENSE,
        params::AGILITY,
        params::LUCK,
        params::EVASION,
        params::ACCURACY,
    ];
    let stat_min = [1i32, 1, 1, 1, 1, 1, 0, 1];
    for i in 0..8usize {
        let base = c.u8(p + party_slot::STATS + i as u32) as i32;
        let bonus = c.u8(sub + params::STAT_BONUSES + i as u32) as i32;
        let v = base + bonus;
        let r = call::<i32>(c, F_MsCheckRange, &[v.into(), stat_min[i].into(), 0xFFi32.into()]);
        c.set_u8(sub + stat_dest[i], r as u8);
    }

    let weapon = c.u8(p + party_slot::WEAPON);
    c.set_u8(sub + params::EQUIPMENT_IDS, weapon);
    let armor = c.u8(p + party_slot::ARMOR);
    c.set_u8(sub + params::EQUIPMENT_IDS + 1, armor);

    let mut wpn = [0u32; 2];
    for i in 0..2usize {
        let eq = c.u8(sub + params::EQUIPMENT_IDS + i as u32) as i32;
        wpn[i] = call::<u32>(c, F_MsGetSaveWeapon, &[eq.into(), 0u32.into()]);
    }

    c.set_u8(sub + params::DAMAGE_FORMULA, 1);
    c.set_u8(sub + params::ATTACK_POWER, 0x10);
    c.set_u8(sub + params::CRIT_BONUS, 0);
    c.set_u8(sub + params::ATTACK_ELEMENTS, 0);
    c.set_u8(sub + params::ELEMENT_ABSORB, 0);
    c.set_u8(sub + params::ELEMENT_NULL, 0);
    c.set_u8(sub + params::ELEMENT_RESIST, 0);
    c.set_u8(sub + params::ELEMENT_WEAK, 0);
    for i in 0..0x19u32 {
        c.set_u8(sub + params::ATTACK_STATUS_RATE + i, 0);
    }
    for i in 0..0xDu32 {
        c.set_u8(sub + params::ATTACK_STATUS_TURNS + i, 0);
    }
    c.set_u16(sub + params::ATTACK_STATUS_FLAGS, 0);
    c.set_u8(sub + params::HAS_CONDITIONAL_AUTO, 0);
    for m in [mask::FLAGS, mask::TIMED, mask::FLAGS2] {
        c.set_u16(sub + params::AUTO_STATUS + m, 0);
        c.set_u16(sub + params::BASE_AUTO_STATUS + m, 0);
        c.set_u16(sub + params::EXTRA_AUTO_STATUS + m, 0);
    }
    for i in 0..0x19u32 {
        c.set_u8(sub + params::STATUS_RESIST + i, 0);
    }
    c.set_u16(sub + params::EXTRA_STATUS_RESIST, 0);
    for i in 0..3u32 {
        c.set_u16(sub + params::ABILITY_FLAGS + i * 2, 0);
    }

    for i in 0..2usize {
        let w = wpn[i];
        if w == 0 {
            continue;
        }
        if i == 0 {
            let formula = c.u8(w + save_equipment::DAMAGE_FORMULA);
            c.set_u8(sub + params::DAMAGE_FORMULA, formula);
            let power = c.u8(w + save_equipment::ATTACK_POWER);
            c.set_u8(sub + params::ATTACK_POWER, power);
        }
        let crit = c.u8(sub + params::CRIT_BONUS).wrapping_add(c.u8(w + save_equipment::CRIT_BONUS));
        c.set_u8(sub + params::CRIT_BONUS, crit);
        for j in 0..4u32 {
            let ab = c.u16(w + save_equipment::ABILITIES + j * 2);
            if ab == 0 || ab == 0xFF {
                continue;
            }
            let table = c.word(btl + game_state::AUTO_ABILITY_TABLE);
            let a = call::<u32>(c, F_MsGetExcelData, &[((ab & 0xFFF) as i32).into(), table.into(), 0u32.into()]);

            let v = c.u8(sub + params::ATTACK_ELEMENTS) | c.u8(a + auto_ability::ATTACK_ELEMENTS);
            c.set_u8(sub + params::ATTACK_ELEMENTS, v);
            let v = c.u8(sub + params::ELEMENT_ABSORB) | c.u8(a + auto_ability::ELEMENTS);
            c.set_u8(sub + params::ELEMENT_ABSORB, v);
            let v = c.u8(sub + params::ELEMENT_NULL) | c.u8(a + auto_ability::ELEMENTS + 1);
            c.set_u8(sub + params::ELEMENT_NULL, v);
            let v = c.u8(sub + params::ELEMENT_RESIST) | c.u8(a + auto_ability::ELEMENTS + 2);
            c.set_u8(sub + params::ELEMENT_RESIST, v);
            let v = c.u8(sub + params::ELEMENT_WEAK) | c.u8(a + auto_ability::ELEMENTS + 3);
            c.set_u8(sub + params::ELEMENT_WEAK, v);

            for k in 0..0x19u32 {
                let cur = c.u8(sub + params::ATTACK_STATUS_RATE + k) as i32;
                let add = c.u8(a + auto_ability::ATTACK_STATUS_RATE + k) as i32;
                let r = call::<i32>(c, F_MsCheckRange, &[(cur + add).into(), 0i32.into(), 0xFEi32.into()]);
                c.set_u8(sub + params::ATTACK_STATUS_RATE + k, r as u8);
            }
            for k in 0..0xDu32 {
                let cur = c.u8(sub + params::ATTACK_STATUS_TURNS + k) as i32;
                let add = c.u8(a + auto_ability::ATTACK_STATUS_TURNS + k) as i32;
                let r = call::<i32>(c, F_MsCheckRange, &[(cur + add).into(), 0i32.into(), 0xFEi32.into()]);
                c.set_u8(sub + params::ATTACK_STATUS_TURNS + k, r as u8);
            }

            let v = c.u16(sub + params::ATTACK_STATUS_FLAGS) | c.u16(a + auto_ability::ATTACK_STATUS_FLAGS);
            c.set_u16(sub + params::ATTACK_STATUS_FLAGS, v);

            let dst = if c.u8(a + auto_ability::FLAGS) & 1 != 0 {
                c.set_u8(sub + params::HAS_CONDITIONAL_AUTO, 1);
                sub + params::EXTRA_AUTO_STATUS
            } else {
                sub + params::BASE_AUTO_STATUS
            };
            for m in [mask::FLAGS, mask::TIMED, mask::FLAGS2] {
                let v = c.u16(dst + m) | c.u16(a + auto_ability::AUTO_STATUS + m);
                c.set_u16(dst + m, v);
            }

            for k in 0..0x19u32 {
                let cur = c.u8(sub + params::STATUS_RESIST + k) as i32;
                let add = c.u8(a + auto_ability::STATUS_RESIST + k) as i32;
                let r = call::<i32>(c, F_MsCheckRange, &[(cur + add).into(), 0i32.into(), 0xFFi32.into()]);
                c.set_u8(sub + params::STATUS_RESIST + k, r as u8);
            }
            let v = c.u16(sub + params::EXTRA_STATUS_RESIST) | c.u16(a + auto_ability::RESIST_FLAGS);
            c.set_u16(sub + params::EXTRA_STATUS_RESIST, v);
            for k in 0..3u32 {
                let v = c.u16(sub + params::ABILITY_FLAGS + k * 2) | c.u16(a + auto_ability::ABILITY_FLAGS + k * 2);
                c.set_u16(sub + params::ABILITY_FLAGS + k * 2, v);
            }
        }
    }

    let _: i32 = call(c, F_MsLimitStatusProcess, &[chr_id.into(), chr.into(), (-1i32).into()]);
    let hp = c.int(sub + params::CURRENT_HP);
    let max_hp = c.int(sub + params::MAX_HP);
    let r = call::<i32>(c, F_MsCheckRange, &[hp.into(), 0i32.into(), max_hp.into()]);
    c.set_int(sub + params::CURRENT_HP, r);
    let mp = c.int(sub + params::CURRENT_MP);
    let max_mp = c.int(sub + params::MAX_MP);
    let r = call::<i32>(c, F_MsCheckRange, &[mp.into(), 0i32.into(), max_mp.into()]);
    c.set_int(sub + params::CURRENT_MP, r);
}

pub fn ms_set_ctb_list_entry(c: &mut Ctx, slot: i32, id: i32, ctb: u32) {
    let entry = btl + game_state::TURN_ORDER + (slot as u32).wrapping_mul(ctb_entry::SIZE);
    c.set_u8(entry + ctb_entry::ID, id as u8);
    let v = c.int(ctb.wrapping_add((id as u32).wrapping_mul(4)));
    c.set_u16(entry + ctb_entry::VALUE, v as u16);
}

pub fn ms_advance_ctb_list_chr(c: &mut Ctx, id: i32, a1: i32, a2: u32, a3: u32, a4: u32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let p3 = a3.wrapping_add(id as u32);
    let p4 = a4.wrapping_add(id as u32);
    let b = c.u8(p3) as i32;
    let d = c.u8(p4) as i32;
    let next = call::<i32>(c, F_MsGetNextCTB, &[chr.into(), a1.into(), b.into(), d.into()]);
    let p2 = a2.wrapping_add((id as u32).wrapping_mul(4));
    let cur = c.int(p2);
    c.set_int(p2, cur.wrapping_add(next));
    let v3 = c.u8(p3);
    if v3.wrapping_sub(1) < 0xFD {
        c.set_u8(p3, v3.wrapping_sub(1));
    }
    let v4 = c.u8(p4);
    if v4.wrapping_sub(1) < 0xFD {
        c.set_u8(p4, v4.wrapping_sub(1));
    }
}

pub fn ms_get_ctb_list(c: &mut Ctx, out_cnt: u32) -> u32 {
    with_stack(c, 0xc4, |c, p| {
        let ctb = p;
        let spd = p + 0x80;
        let slw = p + 0xa0;
        let order_cnt = p + 0xc0;
        let mut act_id: i32 = -1;
        let mut cost: i32 = 3;

        if c.i8(btl + game_state::HAS_PREVIEW_COMMAND) != 0 {
            act_id = c.u8(btl + game_state::PREVIEW_COMMAND) as i32;
            cost = call::<i32>(c, F_MsCalcCostCTB, &[(btl + game_state::PREVIEW_COMMAND).into()]);
        }

        for slot in 0..0x1Fi32 {
            let chr = call::<u32>(c, F_MsGetChr, &[slot.into()]);
            let sub = chr + btl_chr::PARAMS;
            let haste = c.u8(sub + params::STATUS_TURNS + battle_const::TIMED_HASTE);
            c.set_u8(spd.wrapping_add(slot as u32), haste);
            let slow = c.u8(sub + params::STATUS_TURNS + battle_const::TIMED_SLOW);
            c.set_u8(slw.wrapping_add(slot as u32), slow);
            let active = c.i8(chr + btl_chr::PARTICIPATION_ACTIVE);
            let ctb_on = c.i8(chr + btl_chr::CTB_LIST_ON);
            let death = c.i8(chr + btl_chr::CONDITION_DEATH);
            let flags = c.u16(sub + params::STATUS_FLAGS);
            let entry = ctb.wrapping_add((slot as u32).wrapping_mul(4));
            if active != 0 && ctb_on != 0 && death == 0 && (flags >> battle_const::ST_STONE) & 1 == 0 {
                let v = c.u8(sub + params::CTB);
                c.set_int(entry, v as i32);
            } else {
                c.set_int(entry, -1);
            }
        }

        c.set_int(order_cnt, 0);
        let mut ord_list: u32 = 0;
        let mut ord_idx: i32 = 0;
        let mut slot: i32 = 0;
        let act_ctb = if act_id >= 0 { c.int(ctb.wrapping_add((act_id as u32).wrapping_mul(4))) } else { -1 };
        if act_id >= 0 && act_ctb >= 0 {
            ms_set_ctb_list_entry(c, 0, act_id, ctb);
            slot = 1;
            call::<()>(
                c,
                F_MsCalcDamageCTB,
                &[g_MsBtlPreviewCommand.into(), ctb.into(), cost.into(), spd.into(), slw.into()],
            );
            ms_advance_ctb_list_chr(c, act_id, cost, ctb, spd, slw);
        }

        while slot < 0x20 {
            if c.int(order_cnt) <= 0 {
                let mut min_val: i32 = -2;
                call::<()>(c, F_MsOrderInit, &[]);
                for idx in 0..0x1Fu32 {
                    let v = c.int(ctb.wrapping_add(idx.wrapping_mul(4)));
                    if v >= 0 && (v < min_val || min_val < 0) {
                        min_val = v;
                    }
                }
                for idx in 0..0x1Fi32 {
                    let v = c.int(ctb.wrapping_add((idx as u32).wrapping_mul(4)));
                    if v == min_val {
                        call::<()>(c, F_MsOrderRegist, &[idx.into()]);
                    }
                }
                ord_list = call::<u32>(c, F_MsOrderCalc, &[order_cnt.into()]);
                if c.int(order_cnt) <= 0 {
                    break;
                }
                ord_idx = 0;
            }
            let id = c.u8(ord_list.wrapping_add(ord_idx as u32)) as i32;
            ms_set_ctb_list_entry(c, slot, id, ctb);
            slot += 1;
            let id = c.u8(ord_list.wrapping_add(ord_idx as u32)) as i32;
            ms_advance_ctb_list_chr(c, id, 3, ctb, spd, slw);
            ord_idx += 1;
            let n = c.int(order_cnt);
            c.set_int(order_cnt, n.wrapping_sub(1));
        }

        while slot < 0x20 {
            let entry = btl + game_state::TURN_ORDER + (slot as u32).wrapping_mul(ctb_entry::SIZE);
            c.set_u8(entry + ctb_entry::ID, 0xFF);
            c.set_u16(entry + ctb_entry::VALUE, 0);
            slot += 1;
        }
        if out_cnt != 0 {
            c.set_int(out_cnt, 0x20);
        }
        g_BtlCtbList
    })
}

pub fn ms_check_ram_chr_name_convert(c: &mut Ctx, chr: u32) -> i32 {
    if call::<i32>(c, F_FFXGetLang, &[]) == 0
        && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0
        && c.i8(chr + btl_chr::NAME_CONVERT_ON) != 0
    {
        return -1;
    }
    0
}

pub fn ms_get_ram_chr_name(c: &mut Ctx, id: i32) -> u32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let name = chr + btl_chr::PARAMS + params::NAME;
    let display = chr + btl_chr::PARAMS + params::DISPLAY_NAME;
    if ms_check_ram_chr_name_convert(c, chr) != 0 {
        call::<()>(c, F_Atel_NameFromLang1, &[name.into(), display.into()]);
        return display;
    }
    name
}

pub fn ms_get_ram_chr_name_size(c: &mut Ctx) -> i32 {
    0x28
}

pub fn ms_get_ram_chr_hp(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.int(chr + btl_chr::PARAMS + params::CURRENT_HP)
}

pub fn ms_get_ram_chr_mp(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.int(chr + btl_chr::PARAMS + params::CURRENT_MP)
}

pub fn ms_get_ram_chr_str(c: &mut Ctx, id: i32) -> u8 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.u8(chr + btl_chr::PARAMS + params::STRENGTH)
}

pub fn ms_get_ram_chr_mag(c: &mut Ctx, id: i32) -> u8 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.u8(chr + btl_chr::PARAMS + params::MAGIC)
}

pub fn ms_get_ram_chr_hp_max(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.int(chr + btl_chr::PARAMS + params::MAX_HP)
}

pub fn ms_get_ram_chr_mp_max(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.int(chr + btl_chr::PARAMS + params::MAX_MP)
}

pub fn ms_get_ram_chr_ctb_max(c: &mut Ctx, id: i32) -> u8 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.u8(chr + btl_chr::PARAMS + params::BASE_CTB)
}

pub fn ms_get_ram_chr_man(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    (c.u8(chr + btl_chr::PARAMS + params::FLAGS250) & 1) as i32
}

pub fn ms_get_ram_chr_female(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ((c.u8(chr + btl_chr::PARAMS + params::FLAGS250) >> 1) & 1) as i32
}

pub fn ms_get_ram_chr_summon(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ((c.u8(chr + btl_chr::PARAMS + params::FLAGS250) >> 2) & 1) as i32
}

pub fn ms_get_ram_chr_megas(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    ((c.u8(chr + btl_chr::PARAMS + params::FLAGS250) >> 3) & 1) as i32
}

pub fn ms_get_ram_chr_monster(c: &mut Ctx, id: i32) -> i32 {
    let v = (id as u8) as i32 - 0x14;
    ((v as u32) < 8) as i32
}

game! {
    F_MsSetRamChrParam => ms_set_ram_chr_param(i32);
    F_MsSetCTBlistEntry => ms_set_ctb_list_entry(i32, i32, u32);
    F_MsAdvanceCTBlistChr => ms_advance_ctb_list_chr(i32, i32, u32, u32, u32);
    F_MsGetCTBlist => ms_get_ctb_list(u32) -> u32;
    F_MsCheckRamChrNameConvert => ms_check_ram_chr_name_convert(u32) -> i32;
    F_MsGetRamChrName => ms_get_ram_chr_name(i32) -> u32;
    F_MsGetRamChrNameSize => ms_get_ram_chr_name_size() -> i32;

    F_MsGetRamChrHP => ms_get_ram_chr_hp(i32) -> i32;
    F_MsGetRamChrMP => ms_get_ram_chr_mp(i32) -> i32;
    F_MsGetRamChrStr => ms_get_ram_chr_str(i32) -> u8;
    F_MsGetRamChrMag => ms_get_ram_chr_mag(i32) -> u8;
    F_MsGetRamChrHPmax => ms_get_ram_chr_hp_max(i32) -> i32;
    F_MsGetRamChrMPmax => ms_get_ram_chr_mp_max(i32) -> i32;
    F_MsGetRamChrCTBmax => ms_get_ram_chr_ctb_max(i32) -> u8;
    F_MsGetRamChrMan => ms_get_ram_chr_man(i32) -> i32;
    F_MsGetRamChrFemale => ms_get_ram_chr_female(i32) -> i32;
    F_MsGetRamChrSummon => ms_get_ram_chr_summon(i32) -> i32;
    F_MsGetRamChrMegas => ms_get_ram_chr_megas(i32) -> i32;
    F_MsGetRamChrMonster => ms_get_ram_chr_monster(i32) -> i32;
}
