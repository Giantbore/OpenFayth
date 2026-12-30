//! Battle limit breaks and overdrive: the gauge gains, the unlocks of learned modes and commands, the reel results and the head targeting.
use crate::prelude::*;

/// Offsets in a battle character (BtlChr).
mod btlchr {
    pub const CHR: u32 = 0x000;
    pub const MAGIC_LEVEL: u32 = 0x111;
    pub const NECK_TARGET_FLAG: u32 = 0x0f7;
    pub const HEAD_TARGET_ID: u32 = 0x0f8;
    pub const HEAD_TARGET_DELAY: u32 = 0x0f9;
    pub const DAMAGE: u32 = 0x434;
    pub const LIMIT_SET_PENDING: u32 = 0x9e4;
    pub const F9E5: u32 = 0x9e5;
    pub const LIMIT_BONUS_ON: u32 = 0x9e6;
    pub const F9E8: u32 = 0x9e8;
    pub const LIMIT_BONUS_VALUE: u32 = 0x9ec;
    pub const LIMIT_BONUS_BASE: u32 = 0x9f0;
    pub const TARGET_LIST: u32 = 0xa00;
    pub const HIT_TARGETS: u32 = 0xa40;
    pub const TARGETS: u32 = 0xa80;
    pub const PARTICIPATION: u32 = 0xa88;
    pub const CONDITION_DEATH: u32 = 0xa8c;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const ACTION_ON: u32 = 0xa96;
    pub const COMMAND_CTB_COST: u32 = 0xaa8;
    pub const ACTION_STATE: u32 = 0xab0;
    pub const READ_PENDING: u32 = 0xabd;
    pub const CURRENT_COMMAND_ID: u32 = 0xc1c;
}

/// BattleChrParams inside a battle character, as offsets from the battle character (its params start at 0x200).
mod prm {
    pub const MAX_HP: u32 = 0x254;
    pub const CURRENT_HP: u32 = 0x290;
    pub const OVERDRIVE_MODE: u32 = 0x27b;
    pub const OVERDRIVE: u32 = 0x27c;
    pub const MAX_OVERDRIVE: u32 = 0x27d;
    pub const SAVED_OVERDRIVE: u32 = 0x27e;
    pub const SUMMON_OVERDRIVE_SAVED: u32 = 0x27f;
    pub const USING_OVERDRIVE: u32 = 0x280;
    pub const STATUS_FLAGS: u32 = 0x2c6;
    pub const STATUS_TURNS: u32 = 0x2c8;
    pub const STATUS_FLAGS2: u32 = 0x2d6;
    pub const SPECIAL_BUFFS: u32 = 0x300;
    pub const CTB: u32 = 0x31c;
    pub const ABILITY_FLAGS: u32 = 0x37c;
    pub const USE_MP: u32 = 0x38c;
    pub const USE_OVERDRIVE: u32 = 0x38d;
    pub const USE_OVERDRIVE_ALL: u32 = 0x38f;
    pub const ENERGY: u32 = 0x3a1;
    pub const CREDITED_MODE_MASK: u32 = 0x3b0;
    pub const EXPECTED_DAMAGE: u32 = 0x3b4;
    pub const AP_MULTIPLIER: u32 = 0x3cc;
    pub const GAIN_PENDING: u32 = 0x3d4;
    pub const GAIN_HIT: u32 = 0x3d5;
    pub const ENERGY_GAIN: u32 = 0x3e6;
    pub const OVERDRIVE_GAIN: u32 = 0x3e8;
}

/// BattleCommand and BattleAction (16 bytes each).
mod bcmd {
    pub const CUE_STATE: u32 = 0x4;
    pub const ACTION_INDEX: u32 = 0x2;
    pub const ACTIONS: u32 = 0x8;
    pub const ACTION_SIZE: u32 = 0x10;
}

/// BtlDamageSlot.
mod dmg {
    pub const FIRST: u32 = 0x0;
    pub const COUNT: u32 = 0x1;
    pub const ID: u32 = 0x2;
    pub const SUB: u32 = 0x3;
    pub const SIZE: u32 = 0x2d8;
}

/// BattleActionData.
mod adata {
    pub const TARGETING: u32 = 0x1a;
    pub const OVERDRIVE_COST: u32 = 0x26;
    pub const OVERDRIVE_KIND: u32 = 0x58;
}

/// PartySlot.
mod party {
    pub const MODE_USES_REMAINING: u32 = 0x60;
    pub const LEARNED_MODE_MASK: u32 = 0x88;
    pub const SIZE: u32 = 0x94;
}

/// GameState (btl).
mod gs {
    pub const CAMERA_STATE: u32 = 0x14;
    pub const MAIN_PHASE_STARTED: u32 = 0x1752;
    pub const PENDING_OVERDRIVE_UNLOCKS: u32 = 0x175b;
    pub const LIMIT_COMMAND: u32 = 0x207a;
    pub const BATTLE_TYPE: u32 = 0x2115;
    pub const SUMMON_LIMIT: u32 = 0x2133;
}

/// SaveData, from g_SaveData.
mod save {
    pub const TIDUS_OVERDRIVE_USES: u32 = 0x3dac;
}

/// CdReadArgs.
mod cdarg {
    pub const KEY: u32 = 0xc;
}

pub fn ms_count_chr_acting(c: &mut Ctx) -> i32 {
    let mut n = 0;
    for i in 0..0x1fi32 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(ch + btlchr::ACTION_STATE) != 0 {
            n += 1;
        }
    }
    n
}

pub fn ms_limit_type_process(c: &mut Ctx) {
    if c.i8(btl + gs::CAMERA_STATE) == 0
        && c.u8(btl + gs::MAIN_PHASE_STARTED) == 1
        && c.u8(btl + gs::PENDING_OVERDRIVE_UNLOCKS) != 0
        && ms_count_chr_acting(c) == 0
    {
        let mut flag = 0;
        for i in 0..7u32 {
            let id = c.u8(g_BtlParty + i);
            if id != 0xff {
                let p = g_SavePartySlots + id as u32 * party::SIZE;
                call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
                let mut m = c.int(p + party::LEARNED_MODE_MASK);
                for j in 0..20i32 {
                    let h = p + party::MODE_USES_REMAINING + j as u32 * 2;
                    if ((m >> j) & 1) == 0 && c.u16(h) == 0 {
                        flag = 1;
                        if call::<i32>(
                            c,
                            F_MsMessageCueRegist,
                            &[7i32.into(), (id as i32).into(), j.into(), 0x1ei32.into(), 0x32i32.into()],
                        ) != 0
                        {
                            m |= 1i32 << j;
                        }
                    }
                }
                c.set_int(p + party::LEARNED_MODE_MASK, m);
            }
        }
        let cmd = c.u16(btl + gs::LIMIT_COMMAND);
        if cmd != 0 {
            flag = 1;
            if call::<i32>(
                c,
                F_MsMessageCueRegist,
                &[6i32.into(), 0i32.into(), (cmd as i32).into(), 0x1ei32.into(), 0x32i32.into()],
            ) != 0
            {
                call::<i32>(c, F_MsSetSaveCommand, &[0i32.into(), (cmd as i32).into(), 1i32.into()]);
                c.set_u16(btl + gs::LIMIT_COMMAND, 0);
            }
        }
        if flag == 0 {
            c.set_u8(btl + gs::PENDING_OVERDRIVE_UNLOCKS, 0);
        }
    }
}

pub fn ms_limit_tidus_learn(c: &mut Ctx, id: i32) -> i32 {
    let mut r = 0;
    if id == 0 && c.u8(btl + gs::BATTLE_TYPE) != 2 {
        call::<u32>(c, F_MsGetChr, &[0i32.into()]);
        let uses = g_SaveData + save::TIDUS_OVERDRIVE_USES;
        let n = c.int(uses).wrapping_add(1);
        c.set_int(uses, n);
        for i in 0..4u32 {
            let cmd = c.u16(g_TidusLimits + i * 2);
            if call::<i32>(c, F_MsGetSaveCommand, &[id.into(), (cmd as i32).into()]) == 0
                && c.int(uses) >= c.int(g_TidusLimitNeeds + i * 4)
            {
                r = 1;
                c.set_u16(btl + gs::LIMIT_COMMAND, cmd);
                c.set_u8(btl + gs::PENDING_OVERDRIVE_UNLOCKS, 1);
            }
        }
    }
    r
}

pub fn ms_limit_type_exp_get(c: &mut Ctx, i: i32, k: i32, force: i32) -> i32 {
    let mut r = 0;
    if c.u8(btl + gs::BATTLE_TYPE) == 0 && i >= 0 && i < 7 && (k as u32) < 17 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let alive = c.i8(ch + btlchr::CONDITION_DEATH) == 0 && c.i8(ch + btlchr::CONDITION_STONE) == 0;
        if alive || force != 0 {
            let bits = c.int(ch + prm::CREDITED_MODE_MASK);
            if ((bits >> k) & 1) == 0 {
                let p = g_SavePartySlots + i as u32 * party::SIZE;
                let uses = p + party::MODE_USES_REMAINING + k as u32 * 2;
                if c.u16(uses) != 0xffff {
                    c.set_int(ch + prm::CREDITED_MODE_MASK, bits | (1i32 << k));
                    let m = c.int(p + party::LEARNED_MODE_MASK);
                    let v = c.u16(uses);
                    let zero = if v == 0 {
                        true
                    } else {
                        c.set_u16(uses, v - 1);
                        v - 1 == 0
                    };
                    if zero && ((m >> k) & 1) == 0 {
                        c.set_u8(btl + gs::PENDING_OVERDRIVE_UNLOCKS, 1);
                        r = 1;
                    }
                }
            }
        }
    }
    r
}

pub fn ms_limit_up(c: &mut Ctx, a: i32, ch: u32, b: i32) -> i32 {
    let mut b = b;
    if c.i8(g_BtlLimitFrozen) == 0
        && ((c.u16(ch + prm::STATUS_FLAGS2) >> 10) & 1) == 0
        && c.i8(ch + btlchr::CONDITION_DEATH) == 0
        && c.i8(ch + btlchr::CONDITION_STONE) == 0
    {
        let ab1 = c.u16(ch + prm::ABILITY_FLAGS + 2);
        if ((ab1 >> 1) & 1) != 0 {
            b = b.wrapping_mul(3);
        } else if (ab1 & 1) != 0 {
            b = b.wrapping_mul(2);
        } else if ((ab1 >> 2) & 1) != 0 {
            let hp = c.int(ch + prm::CURRENT_HP);
            let mx = c.int(ch + prm::MAX_HP);
            let weak = call::<i32>(c, F_MsCalcWeakLevel, &[hp.into(), mx.into()]);
            b <<= (weak > 0) as i32;
        }
        if ((c.u8(ch + prm::SPECIAL_BUFFS) >> 5) & 1) != 0 {
            b = b.wrapping_mul(3).wrapping_div(2);
        }
        b <<= ((c.u8(ch + prm::SPECIAL_BUFFS) >> 6) & 1) as i32;
        if ((c.u16(ch + prm::STATUS_FLAGS2) >> 6) & 1) != 0 {
            b = 0;
        }
        b <<= ((c.u16(ch + prm::STATUS_FLAGS2) >> 7) & 1) as i32;
        if ((c.u16(ch + prm::ABILITY_FLAGS + 2) >> 3) & 1) != 0 {
            let next = call::<i32>(c, F_MsGetNextAP, &[a.into()]);
            let od = c.u8(ch + prm::MAX_OVERDRIVE) as i32;
            let q = next.wrapping_mul(b).wrapping_div(od);
            let mult = c.float(ch + prm::AP_MULTIPLIER);
            let ap = ftoi(fmul(q as f32, mult));
            call::<i32>(c, F_MsApUp, &[a.into(), ch.into(), ap.into(), 0i32.into()]);
            b = 0;
            let v = c.float(ch + prm::AP_MULTIPLIER) as f64;
            let k = f64::from_bits(c.long(g_MsLimitApMultiplierDecay));
            c.set_float(ch + prm::AP_MULTIPLIER, (v * k) as f32);
        }
        let old = c.u8(ch + prm::OVERDRIVE);
        let mx = c.u8(ch + prm::MAX_OVERDRIVE) as i32;
        let val = call::<i32>(
            c,
            F_MsCheckRange,
            &[(old as i32).wrapping_add(b).into(), 0i32.into(), mx.into()],
        );
        c.set_u8(ch + prm::OVERDRIVE, val as u8);
        let max_now = c.u8(ch + prm::MAX_OVERDRIVE) as i32;
        if (old as i32) < val && val == max_now {
            call::<i32>(c, F_MsSaveAddInfoData, &[a.into(), 3i32.into()]);
        }
    }
    b
}

pub fn ms_limit_type_damage_check(
    c: &mut Ctx,
    src_id: i32,
    src: u32,
    dst_id: i32,
    dst: u32,
    dmg: i32,
    dmg2: i32,
    flag: i32,
) -> i32 {
    let mut dmg = dmg;
    let mut count = 0;
    let src_mon = call::<i32>(c, F_MsGetRamChrMonster, &[src_id.into()]);
    let dst_mon = call::<i32>(c, F_MsGetRamChrMonster, &[dst_id.into()]);
    if c.u8(dst + prm::OVERDRIVE_MODE) == 0x13 && dmg >= 0 && src_mon == 1 && dst_mon == 0 {
        let mx = c.int(dst + prm::MAX_HP) as u32;
        let b = (dmg2.wrapping_mul(18) as u32).wrapping_div(mx).wrapping_add(1) as i32;
        ms_limit_up(c, dst_id, dst, b);
    }
    if dmg > 0 {
        if src_mon == 1 && dst_mon == 0 {
            count += 1;
            ms_limit_type_exp_get(c, dst_id, 2, 0);
            if c.u8(dst + prm::OVERDRIVE_MODE) == 2 {
                let mx = c.int(dst + prm::MAX_HP) as u32;
                let b = (dmg.wrapping_mul(30) as u32).wrapping_div(mx).wrapping_add(1) as i32;
                ms_limit_up(c, dst_id, dst, b);
            }
            for i in 0..7i32 {
                let cc = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(cc + btlchr::PARTICIPATION) != 0 && i != dst_id {
                    count += 1;
                    ms_limit_type_exp_get(c, i, 1, 0);
                    if c.u8(cc + prm::OVERDRIVE_MODE) == 1 {
                        let mx = c.int(dst + prm::MAX_HP) as u32;
                        let b = (dmg.wrapping_mul(20) as u32).wrapping_div(mx).wrapping_add(1) as i32;
                        ms_limit_up(c, i, cc, b);
                    }
                }
            }
        } else if src_mon == 0 && dst_mon == 1 {
            count += 1;
            if flag != 0 {
                ms_limit_type_exp_get(c, src_id, 0, 0);
                if c.u8(src + prm::OVERDRIVE_MODE) == 0 {
                    let ed = c.int(src + prm::EXPECTED_DAMAGE);
                    let mut v = dmg.wrapping_mul(10).wrapping_div(ed).wrapping_add(1);
                    if v > 16 {
                        v = 16;
                    }
                    ms_limit_up(c, src_id, src, v);
                }
                if c.u8(src + prm::OVERDRIVE_MODE) == 0x13 {
                    let ed = c.int(src + prm::EXPECTED_DAMAGE);
                    let b = dmg.wrapping_mul(16).wrapping_div(ed).wrapping_div(10).wrapping_add(1);
                    ms_limit_up(c, src_id, src, b);
                }
            }
        }
    } else if dmg < 0 {
        if src_mon == 0 && dst_mon == 0 && src_id != dst_id {
            count += 1;
            ms_limit_type_exp_get(c, src_id, 3, 0);
            if c.u8(src + prm::OVERDRIVE_MODE) == 3 {
                dmg = dmg.wrapping_neg();
                let mx = c.int(dst + prm::MAX_HP);
                let hp = c.int(dst + prm::CURRENT_HP);
                if dmg > mx.wrapping_sub(hp) {
                    dmg = mx.wrapping_sub(hp);
                }
                let mx = c.int(dst + prm::MAX_HP) as u32;
                let b = (dmg.wrapping_mul(16) as u32).wrapping_div(mx).wrapping_add(1) as i32;
                ms_limit_up(c, src_id, src, b);
            }
        }
    }
    count
}

pub fn ms_limit_type_status_check(
    c: &mut Ctx,
    source_id: i32,
    source: u32,
    target_id: i32,
    target: u32,
    a: i32,
    b: i32,
) -> i32 {
    let mut count = 0;
    let source_kind = call::<i32>(c, F_MsGetRamChrMonster, &[source_id.into()]);
    let target_kind = call::<i32>(c, F_MsGetRamChrMonster, &[target_id.into()]);
    if source_kind == 1 && target_kind == 0 {
        if a > 0 {
            count += 1;
            ms_limit_type_exp_get(c, target_id, 5, 1);
            if c.u8(target + prm::OVERDRIVE_MODE) == 5 {
                ms_limit_up(c, target_id, target, 0x10);
            }
        }
        if (b & 1) != 0 {
            count += 1;
            ms_limit_type_exp_get(c, target_id, 6, 1);
            if c.u8(target + prm::OVERDRIVE_MODE) == 6 {
                ms_limit_up(c, target_id, target, 0x10);
            }
        }
        if (b & 2) != 0 {
            count += 1;
            ms_limit_type_exp_get(c, target_id, 10, 1);
            if c.u8(target + prm::OVERDRIVE_MODE) == 10 {
                ms_limit_up(c, target_id, target, 10);
            }
        }
    } else if source_kind == 0 && target_kind == 1 {
        if a > 0 {
            count += 1;
            ms_limit_type_exp_get(c, source_id, 4, 0);
            if c.u8(source + prm::OVERDRIVE_MODE) == 4 {
                ms_limit_up(c, source_id, source, 0x10);
            }
        }
    }
    count
}

pub fn ms_limit_type_death_check(c: &mut Ctx, source_id: i32, source: u32, target_id: i32, target: u32) -> i32 {
    let mut count = 0;
    let source_kind = call::<i32>(c, F_MsGetRamChrMonster, &[source_id.into()]);
    let target_kind = call::<i32>(c, F_MsGetRamChrMonster, &[target_id.into()]);
    if source_kind == 1 && target_kind == 0 {
        for id in 0..7i32 {
            let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
            if c.i8(ch + btlchr::PARTICIPATION) != 0 && id != target_id {
                count += 1;
                ms_limit_type_exp_get(c, id, 7, 0);
                if c.u8(ch + prm::OVERDRIVE_MODE) == 7 {
                    ms_limit_up(c, id, ch, 0x1e);
                }
            }
        }
    } else if source_kind == 0 && target_kind == 1 {
        ms_limit_type_exp_get(c, source_id, 8, 0);
        if c.u8(source + prm::OVERDRIVE_MODE) == 8 {
            ms_limit_up(c, source_id, source, 0x14);
        }
        let value = c.int(target + prm::MAX_HP);
        if c.int(source + prm::EXPECTED_DAMAGE).wrapping_mul(0x14) < value || value >= 0x2710 {
            ms_limit_type_exp_get(c, source_id, 9, 0);
        }
        if c.u8(source + prm::OVERDRIVE_MODE) == 9 {
            let max_hp = c.int(target + prm::MAX_HP) as u32;
            if (c.int(source + prm::EXPECTED_DAMAGE) as u32).wrapping_mul(3) < max_hp {
                ms_limit_up(c, source_id, source, 0x14);
            }
        }
    }
    count
}

pub fn ms_limit_type_turn_check(c: &mut Ctx, id: i32, ch: u32) -> i32 {
    let mut count = 0;
    if id >= 0 && id < 7 {
        count = 1;
        ms_limit_type_exp_get(c, id, 0xd, 0);
        if c.u8(ch + prm::OVERDRIVE_MODE) == 0xd {
            ms_limit_up(c, id, ch, 3);
        }
        let hp = c.int(ch + prm::CURRENT_HP);
        let mx = c.int(ch + prm::MAX_HP);
        if call::<i32>(c, F_MsCalcWeakLevel, &[hp.into(), mx.into()]) > 0 {
            count = 2;
            ms_limit_type_exp_get(c, id, 0xf, 0);
            if c.u8(ch + prm::OVERDRIVE_MODE) == 0xf {
                ms_limit_up(c, id, ch, 5);
            }
        }
        let mut n = 0;
        for i in 0..18i32 {
            if i != id {
                let t = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(t + btlchr::PARTICIPATION) != 0
                    && c.i8(t + btlchr::ACTION_ON) != 0
                    && c.i8(t + btlchr::CONDITION_DEATH) == 0
                    && c.i8(t + btlchr::CONDITION_STONE) == 0
                {
                    n += 1;
                }
            }
        }
        if n == 0 {
            count += 1;
            ms_limit_type_exp_get(c, id, 0x10, 0);
            if c.u8(ch + prm::OVERDRIVE_MODE) == 0x10 {
                ms_limit_up(c, id, ch, 0x10);
            }
        }
        let sf = c.u16(ch + prm::STATUS_FLAGS);
        let sf2 = c.u16(ch + prm::STATUS_FLAGS2);
        // BTL_ST_ZOMBIE 1, BTL_ST_POISON 3, BTL_ST_CONFUSE 8; BTL_SLEEP 0, BTL_SILENCE 1, BTL_DARKNESS 2, BTL_SLOW 12; BTL_ST2_DOOM 14
        if ((sf >> 1) & 1) != 0
            || ((sf >> 3) & 1) != 0
            || ((sf >> 8) & 1) != 0
            || c.u8(ch + prm::STATUS_TURNS) != 0
            || c.u8(ch + prm::STATUS_TURNS + 1) != 0
            || c.u8(ch + prm::STATUS_TURNS + 2) != 0
            || c.u8(ch + prm::STATUS_TURNS + 12) != 0
            || ((sf2 >> 14) & 1) != 0
        {
            count += 1;
            ms_limit_type_exp_get(c, id, 0xe, 0);
            if c.u8(ch + prm::OVERDRIVE_MODE) == 0xe {
                ms_limit_up(c, id, ch, 0x10);
            }
        }
    }
    count
}

pub fn ms_limit_type_escape_check(c: &mut Ctx, a: i32, ch: u32) -> i32 {
    ms_limit_type_exp_get(c, a, 0xc, 0);
    if c.u8(ch + prm::OVERDRIVE_MODE) == 0xc {
        ms_limit_up(c, a, ch, 0xa);
    }
    0
}

pub fn ms_limit_type_win_check(c: &mut Ctx) -> i32 {
    let mut count = 0;
    for i in 0..7i32 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(ch + btlchr::PARTICIPATION) != 0 {
            count += 1;
            ms_limit_type_exp_get(c, i, 0xb, 0);
            if c.u8(ch + prm::OVERDRIVE_MODE) == 0xb {
                ms_limit_up(c, i, ch, 0x14);
            }
        }
    }
    count
}

pub fn ms_limit_command_process(c: &mut Ctx, id: i32, ch: u32, ent: u32, idx: i32) -> i32 {
    let mut flag: i8 = 0;
    for i in 0..2u32 {
        let first = c.u16(ent + bcmd::ACTIONS + idx as u32 * bcmd::ACTION_SIZE + i * 2) as i32;
        let (t, cmd) = with_stack(c, 4, |c, p| {
            c.set_int(p, first);
            let t = call::<u32>(
                c,
                F_MsGetCommand,
                &[id.into(), 0i32.into(), (-1i32).into(), 0u32.into(), p.into()],
            );
            (t, c.int(p))
        });
        if t != 0 {
            let v = c.u8(t + adata::OVERDRIVE_COST);
            if v != 0 {
                c.set_u8(ch + prm::USE_OVERDRIVE, v);
                if cmd == 0x3118 {
                    flag = 1;
                }
            }
        }
    }
    if c.u8(ch + prm::USE_OVERDRIVE_ALL) != 0 {
        c.set_u8(ch + prm::USE_OVERDRIVE_ALL, 0);
        let mx = c.u8(ch + prm::MAX_OVERDRIVE);
        c.set_u8(ch + prm::USE_OVERDRIVE, mx);
    }
    c.set_u8(btl + gs::SUMMON_LIMIT, flag as u8);
    0
}

pub fn ms_summon_limit_save(c: &mut Ctx, ch: u32) {
    if c.i8(g_BtlSummonLimit) != 0 {
        let od = c.u8(ch + prm::OVERDRIVE);
        c.set_u8(ch + prm::SAVED_OVERDRIVE, od);
        let mx = c.u8(ch + prm::MAX_OVERDRIVE);
        c.set_u8(ch + prm::OVERDRIVE, mx);
        c.set_u8(ch + prm::SUMMON_OVERDRIVE_SAVED, 1);
    }
}

pub fn ms_summon_limit_load(c: &mut Ctx, ch: u32) {
    if c.u8(ch + prm::SUMMON_OVERDRIVE_SAVED) != 0 {
        let od = c.u8(ch + prm::SAVED_OVERDRIVE);
        c.set_u8(ch + prm::OVERDRIVE, od);
        c.set_u8(ch + prm::SUMMON_OVERDRIVE_SAVED, 0);
    }
}

pub fn ms_effect_limit_start(c: &mut Ctx, a: i32, _b: i32) -> i32 {
    let id = a as u8;
    let ch = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    c.set_u8(ch + btlchr::LIMIT_SET_PENDING, 1);
    c.set_u8(ch + btlchr::F9E5, 0);
    let k0 = c.u16(ch + btlchr::CURRENT_COMMAND_ID) as i32;
    let (t, k) = with_stack(c, 4, |c, p| {
        c.set_int(p, k0);
        let t = call::<u32>(
            c,
            F_MsGetCommand,
            &[(id as i32).into(), 0i32.into(), (-1i32).into(), 0u32.into(), p.into()],
        );
        (t, c.int(p))
    });
    match id {
        0 => {
            call::<()>(c, F_TOBtlInitTidusLimitWindow, &[]);
            let kind = c.u8(t + adata::OVERDRIVE_KIND) as i32;
            call::<()>(c, F_TOBtlOpenTidusLimitWindow, &[kind.into()]);
        }
        2 => {
            call::<()>(c, F_TOBtlInitAuronLimitWindow, &[]);
            let kind = c.u8(t + adata::OVERDRIVE_KIND) as i32;
            call::<()>(c, F_TOBtlOpenAuronLimitWindow, &[kind.into()]);
        }
        5 => {
            call::<()>(c, F_TOBtlInitLuluLimitWindow, &[]);
            call::<()>(c, F_TOBtlOpenLuluLimitWindow, &[k.into()]);
        }
        _ => {}
    }
    call::<i32>(
        c,
        F_MsAtelRequestMagicCamera,
        &[
            0i32.into(),
            (id as i32).into(),
            0i32.into(),
            0x87i32.into(),
            0xffffi32.into(),
            0i32.into(),
            1i32.into(),
            0u32.into(),
            0u32.into(),
        ],
    );
    0
}

pub fn ms_effect_limit_sync(c: &mut Ctx, id: u8) -> i32 {
    let mut r = -1;
    let ch = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    if c.u8(ch + btlchr::LIMIT_SET_PENDING) == 0 {
        r = 0;
    }
    r
}

pub fn ms_effect_limit_check(c: &mut Ctx, arg: i32, ch: u32) -> i32 {
    let id = arg as u8;
    let mut r = 0xb;
    let mut sel = 0;
    let k0 = c.u16(ch + btlchr::CURRENT_COMMAND_ID) as i32;
    let t = with_stack(c, 4, |c, p| {
        c.set_int(p, k0);
        call::<u32>(
            c,
            F_MsGetCommand,
            &[(id as i32).into(), 0i32.into(), (-1i32).into(), 0u32.into(), p.into()],
        )
    });
    let kind = c.u8(t + adata::OVERDRIVE_KIND);
    match kind {
        0x20 | 0x30 | 0x40 => {
            sel = kind as i32;
            r = 0xc;
        }
        0x25 => {
            r = 0xc;
            sel = 0x25;
        }
        _ => {}
    }
    if sel != 0 {
        c.set_u8(g_BtlLimitFade, 0);
        ms_effect_limit_start(c, id as i32, 0);
    }
    r
}

pub fn ms_menu_limit_set_request(c: &mut Ctx, a: i32, b: i32, x: f32, y: f32) -> i32 {
    let id = a & 0xff;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let mut r = 0;
    if c.u8(ch + btlchr::LIMIT_SET_PENDING) != 0 {
        c.set_float(ch + btlchr::LIMIT_BONUS_BASE, y);
        c.set_u8(ch + btlchr::LIMIT_SET_PENDING, 0);
        c.set_int(ch + btlchr::F9E8, b);
        r = 1;
        c.set_float(ch + btlchr::LIMIT_BONUS_VALUE, x);
        call::<i32>(c, F_MsMenuLimitSet, &[id.into(), ch.into(), b.into(), ftoi(x).into()]);
        call::<i32>(
            c,
            F_MsAtelRequestMagicCamera,
            &[
                0i32.into(),
                id.into(),
                0i32.into(),
                0x88i32.into(),
                0xffffi32.into(),
                0i32.into(),
                1i32.into(),
                0u32.into(),
                0u32.into(),
            ],
        );
    }
    r
}

pub fn ms_rikku_limit_read_done(c: &mut Ctx, req: u32) {
    let id = c.u8(req + 0xc) as i32;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(ch + btlchr::READ_PENDING, 0);
}

pub fn ms_check_rikku_limit(c: &mut Ctx, id: i32, ch: u32, e: u32) -> i32 {
    let mut r = 0;
    let act = e + bcmd::ACTIONS + c.u8(e + bcmd::ACTION_INDEX) as u32 * bcmd::ACTION_SIZE;
    let tmp = with_stack(c, 4, |c, p| {
        call::<u32>(
            c,
            F_MsGetCommand,
            &[id.into(), 0i32.into(), (-1i32).into(), act.into(), p.into()],
        );
        c.int(p)
    });
    if tmp == 0x311e {
        r = 1;
        call::<()>(c, F_msSetEndDir, &[ch.into()]);
        with_stack(c, 0x20, |c, arg| {
            c.set_int(arg + cdarg::KEY, id);
            c.set_u8(e + bcmd::CUE_STATE, 4);
            c.set_u8(ch + btlchr::READ_PENDING, 1);
            c.set_u8(ch + prm::USING_OVERDRIVE, 1);
            let cd = call::<u32>(c, F_GetCD, &[]);
            let f10 = c.word(cd + 0x10);
            call::<i16>(c, f10, &[13i32.into()]);
            let cd = call::<u32>(c, F_GetCD, &[]);
            let f14 = c.word(cd + 0x14);
            call::<i32>(c, f14, &[0x20i32.into()]);
            let cd = call::<u32>(c, F_GetCD, &[]);
            let read_file = c.word(cd);
            call::<i32>(
                c,
                read_file,
                &[
                    0x20i32.into(),
                    0x01ef_0000u32.into(),
                    F_MsRikkuLimitReadDone.into(),
                    arg.into(),
                ],
            );
        });
    }
    r
}

pub fn ms_check_limit_up(c: &mut Ctx, _a: i32, ch: u32) {
    if c.u8(ch + prm::GAIN_PENDING) != 0 {
        let k = (c.u8(ch + prm::GAIN_HIT) & 1) as u32;
        let od = c.u8(ch + prm::OVERDRIVE) as i32 + c.i8(ch + prm::OVERDRIVE_GAIN + k) as i32;
        let mx = c.u8(ch + prm::MAX_OVERDRIVE) as i32;
        let v = call::<i32>(c, F_MsCheckRange, &[od.into(), 0i32.into(), mx.into()]);
        c.set_u8(ch + prm::OVERDRIVE, v as u8);
        let en = c.u8(ch + prm::ENERGY) as i32 + c.i8(ch + prm::ENERGY_GAIN + k) as i32;
        let v = call::<i32>(c, F_MsCheckRange, &[en.into(), 0i32.into(), 0x64i32.into()]);
        c.set_u8(ch + prm::ENERGY, v as u8);
    }
}

pub fn ms_set_limit_party(c: &mut Ctx, id: i32, ch: u32) {
    c.set_u8(ch + prm::CTB, 0);
    for i in 0..7u32 {
        let k = c.u8(g_BtlParty + i) as i32;
        if k != 0xff && k != id {
            let t = call::<u32>(c, F_MsGetChr, &[k.into()]);
            let targets = c.int(ch + btlchr::TARGETS);
            c.set_int(t + btlchr::TARGETS, targets);
            let magic = c.u8(ch + btlchr::MAGIC_LEVEL);
            c.set_u8(t + btlchr::MAGIC_LEVEL, magic);
            let v = c.u8(ch + prm::USING_OVERDRIVE);
            c.set_u8(t + prm::USING_OVERDRIVE, v);
            let v = c.u8(ch + prm::USE_MP);
            c.set_u8(t + prm::USE_MP, v);
            let v = c.u8(ch + prm::USE_OVERDRIVE);
            c.set_u8(t + prm::USE_OVERDRIVE, v);
            let cost = c.u8(ch + btlchr::COMMAND_CTB_COST) as i32;
            let haste = c.u8(t + prm::STATUS_TURNS + 11) as i32;
            let slow = c.u8(t + prm::STATUS_TURNS + 12) as i32;
            let ctb = call::<i32>(
                c,
                F_MsGetNextCTB,
                &[t.into(), cost.into(), haste.into(), slow.into()],
            );
            c.set_u8(t + prm::CTB, ctb as u8);
        }
    }
}

pub fn ms_set_reel_result(c: &mut Ctx, id: i32, reels: u32, f0: f32, f1: f32) {
    let id = id as u8;
    let ch = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    if id == 4 {
        c.set_float(ch + btlchr::LIMIT_BONUS_VALUE, f0);
        c.set_u8(ch + btlchr::LIMIT_BONUS_ON, 1);
        c.set_float(ch + btlchr::LIMIT_BONUS_BASE, f1);
    }
    let command = call::<u32>(c, F_MsGetChrCommand, &[(id as i32).into()]);
    let cmd_idx = c.u8(command + bcmd::ACTION_INDEX);
    let mut ids = [0u8; 0x20];
    let mut ptrs = [0u32; 0x20];
    let mut n: i32 = 0;
    for i in 0..0x1fi32 {
        let cc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        for j in 0..2u32 {
            let slot = cc + btlchr::DAMAGE + j * dmg::SIZE;
            if c.u8(slot + dmg::ID) == id && c.u8(slot + dmg::SUB) == cmd_idx {
                ids[n as usize] = i as u8;
                ptrs[n as usize] = slot;
                n += 1;
                c.set_u8(slot + dmg::FIRST, 0);
                c.set_u8(slot + dmg::COUNT, 0);
                break;
            }
        }
    }
    let hit_list = ch + btlchr::HIT_TARGETS;
    let mut hit_idx: u32 = 0;
    for i in 0..4u32 {
        let rec = ms_get_reel_entry(c, i);
        // p: the count written by MsGetReelResultKind; p + 4: the command ID; p + 8 and p + 12: the outputs of MsCalcDamage
        let (res, cnt, cmd_id) = with_stack(c, 16, |c, p| {
            let cnt_p = p;
            let cmd_p = p + 4;
            let out1 = p + 8;
            let out2 = p + 12;
            let res = ms_get_reel_result_kind(c, reels + i * 3, cnt_p);
            let mut cnt = c.int(cnt_p);
            let mut cmd_id = 0i32;
            let mut res = res;
            if res != 0 && n != 0 {
                cmd_id = c.u16(g_ReelCommands + (res as u32 - 1) * 2) as i32;
                c.set_int(cmd_p, cmd_id);
                let cmd = call::<u32>(
                    c,
                    F_MsGetCommand,
                    &[id.into(), 0i32.into(), (-1i32).into(), 0u32.into(), cmd_p.into()],
                );
                cmd_id = c.int(cmd_p);
                let kind = (c.u16(cmd + adata::TARGETING) >> 2) & 3;
                match kind {
                    0 => {
                        for _j in 0..cnt {
                            let k = call::<i32>(c, F_brnd, &[0x13i32.into()]) % n;
                            let tid = ids[k as usize];
                            let slot = ptrs[k as usize];
                            let tc = call::<u32>(c, F_MsGetChr, &[(tid as i32).into()]);
                            c.set_u8(hit_list + hit_idx, tid);
                            call::<i32>(
                                c,
                                F_MsCalcDamage,
                                &[
                                    id.into(),
                                    ch.into(),
                                    (tid as i32).into(),
                                    tc.into(),
                                    cmd.into(),
                                    cmd_id.into(),
                                    slot.into(),
                                    0u32.into(),
                                    out1.into(),
                                    out2.into(),
                                    1i32.into(),
                                ],
                            );
                            hit_idx += 1;
                            let first = c.u8(slot + dmg::FIRST);
                            c.set_u8(slot + dmg::FIRST, first.wrapping_add(1));
                        }
                    }
                    1 | 2 => {
                        cnt = n;
                        for j in 0..cnt {
                            let tid = ids[j as usize];
                            let slot = ptrs[j as usize];
                            let tc = call::<u32>(c, F_MsGetChr, &[(tid as i32).into()]);
                            c.set_u8(hit_list + hit_idx, tid);
                            call::<i32>(
                                c,
                                F_MsCalcDamage,
                                &[
                                    id.into(),
                                    ch.into(),
                                    (tid as i32).into(),
                                    tc.into(),
                                    cmd.into(),
                                    cmd_id.into(),
                                    slot.into(),
                                    0u32.into(),
                                    out1.into(),
                                    out2.into(),
                                    1i32.into(),
                                ],
                            );
                            hit_idx += 1;
                            let first = c.u8(slot + dmg::FIRST);
                            c.set_u8(slot + dmg::FIRST, first.wrapping_add(1));
                        }
                    }
                    _ => {}
                }
            } else {
                res = 0;
                cnt = 0;
            }
            (res, cnt, cmd_id)
        });
        c.set_u8(rec, res as u8);
        c.set_u8(rec + 1, cnt as u8);
        c.set_u16(rec + 2, cmd_id as u16);
    }
    for j in 0..n {
        let slot = ptrs[j as usize];
        c.set_u8(slot + dmg::FIRST, 0);
    }
    c.set_u8(ch + btlchr::LIMIT_BONUS_ON, 0);
}

pub fn ms_restart_magic_camera(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    call::<i32>(
        c,
        F_MsAtelRequestMagicCamera,
        &[
            0i32.into(),
            (id as i32).into(),
            0i32.into(),
            0x88i32.into(),
            0xffffi32.into(),
            0i32.into(),
            1i32.into(),
            0u32.into(),
            0u32.into(),
        ],
    )
}

pub fn ms_get_target_list_wakka(c: &mut Ctx, a: i32, out1: u32, n: i32, out2: u32) -> u32 {
    let id = a as u8;
    let mut r = 0u32;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[(id as i32).into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        let mut off = 0i32;
        let src = ch + btlchr::HIT_TARGETS;
        r = ch + btlchr::TARGET_LIST;
        let mut i = 0i32;
        while i < n {
            let e = ms_get_reel_entry(c, i as u32);
            off = off.wrapping_add(c.u8(e + 1) as i32);
            i += 1;
        }
        let e = ms_get_reel_entry(c, i as u32);
        if out1 != 0 {
            let v = c.u8(e + 1) as i32;
            c.set_int(out1, v);
        }
        if out2 != 0 {
            let v = c.u8(e) as i32;
            c.set_int(out2, v);
        }
        i = 0;
        while i < c.u8(e + 1) as i32 {
            let v = c.u8(src + (off + i) as u32);
            c.set_u8(r + i as u32, v);
            i += 1;
        }
        while i < 31 {
            c.set_u8(r + i as u32, 0xff);
            i += 1;
        }
    }
    r
}

pub fn ms_get_reel_result_kind(c: &mut Ctx, symbols: u32, out_value: u32) -> i32 {
    c.set_int(out_value, 0);
    if ms_count_slots_of(c, symbols, 0xff) == 0 {
        c.set_int(out_value, 1);
        if ms_count_slots_of(c, symbols, 0xa) >= 3 {
            return 0xf;
        }
        let count0 = ms_count_slots_of(c, symbols, 0);
        let count1 = ms_count_slots_of(c, symbols, 1);
        let count2 = ms_count_slots_of(c, symbols, 2);
        let count3 = ms_count_slots_of(c, symbols, 3);
        if count0 >= 3 {
            return 2;
        }
        if count1 >= 3 {
            return 4;
        }
        if count2 >= 3 {
            return 6;
        }
        if count3 >= 3 {
            return 8;
        }
        if count0 >= 2 {
            return 1;
        }
        if count1 >= 2 {
            return 3;
        }
        if count2 >= 2 {
            return 5;
        }
        if count3 >= 2 {
            return 7;
        }
        let count7 = ms_count_slots_of(c, symbols, 7);
        let count8 = ms_count_slots_of(c, symbols, 8);
        let count9 = ms_count_slots_of(c, symbols, 9);
        if count7 >= 3 {
            return 0xa;
        }
        if count8 >= 3 {
            return 0xc;
        }
        if count9 >= 3 {
            return 0xe;
        }
        if count7 >= 2 {
            return 9;
        }
        if count8 >= 2 {
            return 0xb;
        }
        if count9 >= 2 {
            return 0xd;
        }
        let count5 = ms_count_slots_of(c, symbols, 5);
        let count6 = ms_count_slots_of(c, symbols, 6);
        if count6 >= 3 {
            c.set_int(out_value, 12);
            return 17;
        }
        if count5 >= 3 {
            c.set_int(out_value, 6);
            return 17;
        }
        if count5 > 0 || count6 > 0 {
            c.set_int(out_value, count5 + count6 * 2);
            return 17;
        }
        return 16;
    }
    0
}

pub fn ms_count_slots_of(c: &mut Ctx, p: u32, v: i32) -> i32 {
    let mut n = 0;
    for i in 0..3u32 {
        if c.u8(p + i) as i32 == v {
            n += 1;
        }
    }
    n
}

pub fn ms_get_reel_entry(_c: &mut Ctx, i: u32) -> u32 {
    if i < 4 {
        g_BtlReelEntries + i * 4
    } else {
        0
    }
}

pub fn ms_get_chr_reel_kind(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let mut r = 0;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[(id as i32).into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        match c.u16(ch + btlchr::CURRENT_COMMAND_ID) {
            0x3074 => r = 0,
            0x3075 => r = 1,
            0x3076 => r = 2,
            0x3077 => r = 3,
            _ => {}
        }
    }
    r
}

pub fn ms_set_head_target(c: &mut Ctx, id: i32, mask: i32) -> i32 {
    let mut r = 0;
    if c.i8(g_BtlNoHeadTarget) == 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.word(ch + btlchr::CHR) != 0 && c.u8(ch + btlchr::NECK_TARGET_FLAG) != 0 {
            let mut t = id;
            for i in 0..0x1fi32 {
                if ((mask >> i) & 1) != 0 && id != i {
                    t = i;
                    r += 1;
                }
            }
            if r == 1 {
                c.set_u8(ch + btlchr::HEAD_TARGET_ID, t as u8);
                c.set_u8(ch + btlchr::HEAD_TARGET_DELAY, 5);
            } else {
                c.set_u8(ch + btlchr::HEAD_TARGET_ID, 0xff);
                c.set_u8(ch + btlchr::HEAD_TARGET_DELAY, 5);
            }
        }
    }
    r
}

pub fn ms_reset_head_target(c: &mut Ctx, ch: u32) -> i32 {
    let mut r = 0;
    if c.u8(ch + btlchr::HEAD_TARGET_ID) != 0xff {
        r = 1;
        c.set_u8(ch + btlchr::HEAD_TARGET_ID, 0xff);
        if c.i8(ch + btlchr::CONDITION_STONE) != 0 {
            let chr = c.word(ch + btlchr::CHR);
            c.set_u8(ch + btlchr::HEAD_TARGET_DELAY, 0);
            if chr != 0 {
                call::<()>(c, F_Ch_NeckSetRot, &[chr.into(), 0.0f32.into(), 0.0f32.into()]);
                call::<()>(c, F_Ch_NeckSetEnable, &[chr.into(), 0i32.into()]);
            }
        } else {
            c.set_u8(ch + btlchr::HEAD_TARGET_DELAY, 1);
        }
    }
    r
}

game! {
    F_MsCountChrActing => ms_count_chr_acting() -> i32;
    F_MsLimitTypeProcess => ms_limit_type_process();
    F_MsLimitTidusLearn => ms_limit_tidus_learn(i32) -> i32;
    F_MsLimitTypeExpGet => ms_limit_type_exp_get(i32, i32, i32) -> i32;
    F_MsLimitUp => ms_limit_up(i32, u32, i32) -> i32;
    F_MsLimitTypeDamageCheck => ms_limit_type_damage_check(i32, u32, i32, u32, i32, i32, i32) -> i32;
    F_MsLimitTypeStatusCheck => ms_limit_type_status_check(i32, u32, i32, u32, i32, i32) -> i32;
    F_MsLimitTypeDeathCheck => ms_limit_type_death_check(i32, u32, i32, u32) -> i32;
    F_MsLimitTypeTurnCheck => ms_limit_type_turn_check(i32, u32) -> i32;
    F_MsLimitTypeEscapeCheck => ms_limit_type_escape_check(i32, u32) -> i32;
    F_MsLimitTypeWinCheck => ms_limit_type_win_check() -> i32;
    F_MsLimitCommandProcess => ms_limit_command_process(i32, u32, u32, i32) -> i32;
    F_MsSummonLimitSave => ms_summon_limit_save(u32);
    F_MsSummonLimitLoad => ms_summon_limit_load(u32);
    F_MsEffectLimitStart => ms_effect_limit_start(i32, i32) -> i32;
    F_MsEffectLimitSync => ms_effect_limit_sync(u8) -> i32;
    F_MsEffectLimitCheck => ms_effect_limit_check(i32, u32) -> i32;
    F_MsMenuLimitSetRequest => ms_menu_limit_set_request(i32, i32, f32, f32) -> i32;
    F_MsRikkuLimitReadDone => ms_rikku_limit_read_done(u32);
    F_MsCheckRikkuLimit => ms_check_rikku_limit(i32, u32, u32) -> i32;
    F_MsCheckLimitUp => ms_check_limit_up(i32, u32);
    F_MsSetLimitParty => ms_set_limit_party(i32, u32);
    F_MsSetReelResult => ms_set_reel_result(i32, u32, f32, f32);
    F_MsRestartMagicCamera => ms_restart_magic_camera(i32) -> i32;
    F_MsGetTargetListWakka => ms_get_target_list_wakka(i32, u32, i32, u32) -> u32;
    F_MsGetReelResultKind => ms_get_reel_result_kind(u32, u32) -> i32;
    F_MsCountSlotsOf => ms_count_slots_of(u32, i32) -> i32;
    F_MsGetReelEntry => ms_get_reel_entry(u32) -> u32;
    F_MsGetChrReelKind => ms_get_chr_reel_kind(i32) -> i32;
    F_MsSetHeadTarget => ms_set_head_target(i32, i32) -> i32;
    F_msResetHeadTarget => ms_reset_head_target(u32) -> i32;
}
