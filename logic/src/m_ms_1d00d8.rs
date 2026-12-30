//! Battle commands and party: parse the command of a battle actor, exchange party members and summons, sort the command lists, and keep the command effect buffer and magic effect numbers.
use crate::prelude::*;

/// Offsets in a BtlChr (battle character).
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const MODEL_ID: u32 = 0x04;
    pub const MOTION_GROUP_ID: u32 = 0x08;
    pub const IN_USE: u32 = 0x10;
    pub const SHOWN: u32 = 0x15;
    pub const F1A: u32 = 0x1a;
    pub const BIND_EFFECT_PENDING: u32 = 0x1e;
    pub const NORMAL_CALC_TEMPORARY: u32 = 0x3d;
    pub const NEAR_MOTION: u32 = 0x10a;
    pub const NEAR_MOTION_SET: u32 = 0x10b;
    pub const CENTER_CHR_FLAG: u32 = 0xb8;
    pub const DEATH_RETURN: u32 = 0xb9;
    pub const NEXT_DOUBLE_ATTACK_DISTANCE: u32 = 0xba;
    pub const ATTACK_MOTION_TYPE: u32 = 0xc8;
    pub const ATTACK_NORMAL_FRAME: u32 = 0xcc;
    pub const ATTACK_NEAR_FRAME: u32 = 0xcd;
    pub const FD3: u32 = 0xd3;
    pub const DIRECTION_CHANGE_FLAG: u32 = 0xdc;
    pub const HIT_SOUND_ON: u32 = 0xad9;
    pub const DYING: u32 = 0xf6;
    pub const APPEAR_MOTION_FLAG: u32 = 0xfd;
    pub const COMMAND_TYPE: u32 = 0x106;
    pub const MAGIC_LEVEL: u32 = 0x111;
    pub const TARGET_DIRECTION: u32 = 0x15c;
    pub const FLAGS: u32 = 0x16c;
    pub const OWN_ATTACK_NEAR: u32 = 0x174;
    pub const BATTLE_POSITION: u32 = 0x1bc;
    pub const DISTANCE: u32 = 0x1bf;
    pub const RETURN_POSITION: u32 = 0x1c0;
    pub const MOVE_POSITION: u32 = 0x1c9;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const MOTION: u32 = 0xac0;
    pub const CAMERA: u32 = 0xac4;
    pub const CAMERA_ARG: u32 = 0xac8;
    pub const EFFECT_CAMERA_DEFER: u32 = 0xad4;
    pub const FACF: u32 = 0xacf;
    pub const HIT_EFFECT_ON: u32 = 0xad6;
    pub const SOUND_HIT_COUNT: u32 = 0xada;
    pub const CURRENT_COMMAND_ID: u32 = 0xc1c;
    pub const SPECIAL_WEAPON_MOTION_PENDING: u32 = 0xabc;
    pub const ACTION_KIND: u32 = 0xaaa;
    pub const FAB2: u32 = 0xab2;
    pub const FAB8: u32 = 0xab8;
    pub const TARGETS: u32 = 0xa80;
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const PARTICIPATION_SAVED_ACTIVE: u32 = 0xa89;
    pub const FA8B: u32 = 0xa8b;
    pub const CONDITION_DEATH: u32 = 0xa8c;
    pub const CONDITION_ESCAPED: u32 = 0xa8d;
    pub const CONDITION_STONE: u32 = 0xa8e;
    pub const CURRENT_HP: u32 = 0x290;
    pub const STATUS_FLAGS: u32 = 0x2c6;
    pub const CTB: u32 = 0x31c;
    pub const DIE_AFTER_ACTION: u32 = 0x38a;
    pub const DOUBLECAST: u32 = 0x390;
    pub const SUMMONER_ID: u32 = 0x391;
    pub const ACTIONS_TAKEN: u32 = 0x39f;
    pub const COMMAND_INPUT_ACTIVE: u32 = 0x3d6;
    /// Offsets inside a battle position (formation, kind, index).
    pub const POS_FORMATION: u32 = 0;
    pub const POS_KIND: u32 = 1;
    pub const POS_INDEX: u32 = 2;
}

/// Offsets in the battle state (`btl`).
mod state {
    pub const SCRIPT_TARGETS: u32 = 0x2000;
    pub const TOUCH_IGNORED_CHRS: u32 = 0x2004;
    pub const EFFECT_TITLE: u32 = 0x2008;
    pub const PARSED_COMMAND_ID: u32 = 0x200c;
    pub const TURN_END_ACTOR: u32 = 0x2114;
    pub const SUMMON_EXCHANGED: u32 = 0x2117;
    pub const SUMMONER: u32 = 0x2118;
    pub const EXCHANGED_FOR_SUMMON_ID: u32 = 0x2119;
    pub const CHECK_PARTY_POSITION: u32 = 0x2125;
    pub const MUSIC_LOWERED: u32 = 0x2134;
    pub const SUPPRESS_INPUT_CUE: u32 = 0x2135;
    pub const DOUBLECAST_ACTIONS: u32 = 0x2145;
    pub const ACTIVE_PARTY: u32 = 0x1fc5;
    pub const SAVED_PARTY: u32 = 0x1fcc;
    pub const RESERVES: u32 = 0x1fd3;
    pub const SAVED_RESERVES: u32 = 0x1fe4;
    pub const COMMAND_END_PENDING: u32 = 0x1753;
}

/// Offsets in a BattleCommand, a BattleAction and a BattleActionData.
mod command {
    pub const ID: u32 = 0x00;
    pub const ACTION_INDEX: u32 = 0x02;
    pub const ACTION_COUNT: u32 = 0x03;
    pub const ACTIONS: u32 = 0x08;
    pub const ACTION_SIZE: u32 = 0x10;
    pub const ACTION_COMMAND_IDS: u32 = 0x00;
    pub const ACTION_TARGETS: u32 = 0x08;
}

mod action {
    pub const MAGIC_EFFECT: u32 = 0x10;
    pub const MOTION_TYPE: u32 = 0x15;
    pub const COMMAND_OWNER: u32 = 0x19;
    pub const TARGETING: u32 = 0x1a;
    pub const FLAGS: u32 = 0x1c;
    pub const OVERDRIVE_KIND: u32 = 0x58;
}

/// Offsets in a PlayerCommandData (its first member is the BattleActionData).
mod player_cmd {
    pub const COMMAND_ORDER: u32 = 0x5c;
}

/// Offsets in the BattleEffectTables summon entries.
mod effect {
    pub const SUMMONS: u32 = 0x80;
    pub const SUMMON_SIZE: u32 = 0x10;
    pub const FIRST: u32 = 0x0;
    pub const REPEAT: u32 = 0x4;
    pub const DISMISS: u32 = 0x8;
    pub const DEATH: u32 = 0xc;
}

/// Offsets in a BtlPlyWin window.
mod win {
    pub const COMMANDS: u32 = 0x00;
    pub const LEFT: u32 = 0x28;
    pub const RIGHT: u32 = 0x38;
    pub const GROUP2: u32 = 0x48;
    pub const GROUP1: u32 = 0x78;
    pub const GROUP3: u32 = 0xa8;
    pub const GROUP14: u32 = 0xe8;
    pub const GROUP4: u32 = 0x128;
    pub const SIZE: u32 = 0x478;
    pub const KEYS_INDEX: u32 = 18;
}

/// Offsets in a MagicEffectOverride entry.
mod overlay {
    pub const SIZE: u32 = 0x6;
    pub const COMMAND_ID: u32 = 0x0;
    pub const MAGIC_EFFECT: u32 = 0x2;
}

/// Offsets in the BattleRewards record.
mod rewards {
    pub const PRESENT: u32 = 0x00;
    pub const PARTICIPATED: u32 = 0x24;
}

/// BTL_POS_ESCAPE_DELTA: added to the kind of a battle position to move it to escape.
const BTL_POS_ESCAPE_DELTA: i32 = 3;

pub fn ms_check_command3029(c: &mut Ctx, p: u32) -> i32 {
    let mut r = 0;
    if p != 0 {
        for i in 0..2u32 {
            let q = p + i * 2;
            if c.u16(q) == 0x3029 {
                r = 1;
                break;
            }
        }
    }
    r
}

pub fn ms_check_chr_near(c: &mut Ctx, a: i32, chr: u32) {
    if c.i8(chr + btl_chr::NEAR_MOTION_SET) != 0 {
        let v = c.u8(chr + btl_chr::NEAR_MOTION_SET);
        c.set_u8(chr + btl_chr::NEAR_MOTION, v);
    } else {
        let t = c.int(chr + btl_chr::TARGETS);
        let v = ms_check_targets_near(c, a, chr, t);
        c.set_u8(chr + btl_chr::NEAR_MOTION, v as u8);
    }
}

pub fn ms_check_megas(c: &mut Ctx, x: i32) -> i32 {
    if x == 16 || x == 17 {
        return 15;
    }
    x
}

pub fn ms_exchange_chr(c: &mut Ctx, a: i32, b: i32, mode: i32, arg3: i32) -> i32 {
    let mut ca = call::<u32>(c, F_MsGetChr, &[a.into()]);
    let cb = call::<u32>(c, F_MsGetChr, &[b.into()]);

    if a != 0xFF && c.i8(ca + btl_chr::IN_USE) != 0 {
        for k in 0..3 {
            let v = c.u8(ca + btl_chr::MOVE_POSITION + k);
            c.set_u8(ca + btl_chr::RETURN_POSITION + k, v);
        }
        if c.i8(ca + btl_chr::CONDITION_ESCAPED) == 0 {
            c.set_u8(ca + btl_chr::PARTICIPATION_ACTIVE, 0);
            c.set_u8(ca + btl_chr::FAB8, 1);
            c.set_u8(ca + btl_chr::DIRECTION_CHANGE_FLAG, 0);
            call::<()>(c, F_MsProvOff, &[a.into()]);
            call::<()>(c, F_MsThreatOff, &[a.into(), ca.into()]);
            call::<i32>(c, F_MsCleanInputCue, &[a.into(), 1.into()]);
            if mode > 0 {
                c.set_u8(ca + btl_chr::FA8B, 1);
                c.set_u8(ca + btl_chr::F1A, 1);
                call::<()>(c, F_MsSetBtlChrWeight, &[a.into(), (-1i32).into()]);
                c.set_u8(btl + state::SUMMONER, b as u8);
                c.set_u8(btl + state::EXCHANGED_FOR_SUMMON_ID, a as u8);
                let f = c.u8(cb + btl_chr::BATTLE_POSITION + btl_chr::POS_FORMATION);
                c.set_u8(ca + btl_chr::BATTLE_POSITION + btl_chr::POS_FORMATION, f);
                c.set_u8(ca + btl_chr::BATTLE_POSITION + btl_chr::POS_KIND, 12);
                c.set_u8(ca + btl_chr::BATTLE_POSITION + btl_chr::POS_INDEX, b as u8);
                call::<i32>(c, F_MsSetDirThetaMode, &[ca.into()]);
                if b != 0xFF {
                    let di = c.i8(cb + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
                    let dir = c.word(cb + btl_chr::BATTLE_DIRECTIONS + (di as u32).wrapping_mul(4));
                    c.set_word(ca + btl_chr::BATTLE_DIRECTIONS + 4, dir);
                }
                call::<i32>(c, F_MsSetMotion, &[a.into(), 3.into(), 1.into(), 1.into(), 1.into(), 0u32.into(), 0u32.into()]);
            } else {
                c.set_u8(ca + btl_chr::DYING, 0);
                let k = c.i8(ca + btl_chr::BATTLE_POSITION + btl_chr::POS_KIND) as i32 + BTL_POS_ESCAPE_DELTA;
                c.set_u8(ca + btl_chr::BATTLE_POSITION + btl_chr::POS_KIND, k as u8);
                call::<i32>(c, F_MsSetMotion, &[a.into(), 0x12.into(), 1.into(), 1.into(), 1.into(), 0u32.into(), 0u32.into()]);
            }
            call::<()>(c, F_MsPushBtlPos, &[ca.into()]);
        }
        call::<()>(c, F_MsEffectWeaponFree, &[a.into()]);
        call::<()>(c, F_MsSEPchrClear, &[ca.into(), 1.into()]);
        for i in 0..7 {
            if c.u8(btl + state::ACTIVE_PARTY + i) as i32 == a {
                c.set_u8(btl + state::ACTIVE_PARTY + i, b as u8);
                break;
            }
        }
        for i in 0..17 {
            if c.u8(btl + state::RESERVES + i) as i32 == b {
                c.set_u8(btl + state::RESERVES + i, a as u8);
                break;
            }
        }
    } else {
        ca = 0;
    }

    if b != 0xFF && c.i8(cb + btl_chr::IN_USE) != 0 {
        let f04 = c.int(cb + btl_chr::MODEL_ID);
        let f08 = c.int(cb + btl_chr::MOTION_GROUP_ID);
        let cue_type: i32;
        if c.i8(cb + btl_chr::CONDITION_ESCAPED) != 0 {
            cue_type = 10;
            call::<()>(c, F_MsPushBtlPos, &[cb.into()]);
        } else {
            if mode <= 0 && ca != 0 {
                for k in 0..3 {
                    let v = c.u8(ca + btl_chr::RETURN_POSITION + k);
                    c.set_u8(cb + btl_chr::BATTLE_POSITION + k, v);
                }
                let d = c.u8(ca + btl_chr::DISTANCE);
                c.set_u8(cb + btl_chr::DISTANCE, d);
                let d0 = c.word(ca + btl_chr::BATTLE_DIRECTIONS);
                c.set_word(cb + btl_chr::BATTLE_DIRECTIONS, d0);
                let d1 = c.word(ca + btl_chr::BATTLE_DIRECTIONS + 4);
                c.set_word(cb + btl_chr::BATTLE_DIRECTIONS + 4, d1);
                let cf = c.u8(ca + btl_chr::CENTER_CHR_FLAG);
                c.set_u8(cb + btl_chr::CENTER_CHR_FLAG, cf);
                c.set_u8(cb + btl_chr::CTB, 0);
            }
            call::<()>(c, F_MsPushBtlPos, &[cb.into()]);
            c.set_u8(cb + btl_chr::FAB8, 0);
            c.set_u8(cb + btl_chr::PARTICIPATION_ACTIVE, 1);
            if mode > 0 {
                call::<()>(c, F_MsSummonLimitSave, &[cb.into()]);
                cue_type = 8;
                c.set_u8(cb + btl_chr::BIND_EFFECT_PENDING, 0);
                c.set_u8(cb + btl_chr::APPEAR_MOTION_FLAG, 4);
            } else {
                c.set_u8(btlgetdata + rewards::PRESENT + b as u32, 1);
                if mode < 0 {
                    c.set_u8(cb + btl_chr::FA8B, 0);
                    c.set_u8(cb + btl_chr::F1A, 0);
                    cue_type = 0;
                    call::<u32>(c, F_msSetChrBodyHit, &[cb.into(), 3.into(), 1.into()]);
                    call::<i32>(c, F_MsSetDirThetaMode, &[cb.into()]);
                    call::<()>(c, F_MsStatusEffectCheck, &[b.into()]);
                } else {
                    c.set_u8(cb + btl_chr::NORMAL_CALC_TEMPORARY, 1);
                    cue_type = 6;
                }
            }
        }
        call::<()>(c, F_MsBtlReadCueRegist, &[3.into(), b.into(), b.into(), 0.into(), 0.into()]);
        call::<()>(c, F_MsBtlReadCueRegist, &[0.into(), b.into(), b.into(), f04.into(), 0.into()]);
        call::<()>(c, F_MsBtlReadCueRegist, &[2.into(), b.into(), b.into(), f08.into(), cue_type.into()]);
        call::<()>(c, F_MsBtlReadCueRegistChrWeapon, &[b.into(), 3.into()]);
        if a != 0xFF && mode >= 0 {
            c.set_u8(cb + btl_chr::COMMAND_INPUT_ACTIVE, 1);
            call::<i32>(c, F_MsInsertInputCue, &[b.into(), 0.into(), 1.into(), 0.into(), a.into(), arg3.into()]);
        }
    }
    b
}

pub fn ms_exchange_summon(c: &mut Ctx, a: i32, b: i32) {
    c.set_u8(g_BtlSummonExchanged, 1);
    for i in 0..18 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let v = c.u8(chr + btl_chr::PARTICIPATION_ACTIVE);
        c.set_u8(chr + btl_chr::PARTICIPATION_SAVED_ACTIVE, v);
    }
    for i in 0..17 {
        let v = c.u8(btl + state::RESERVES + i);
        c.set_u8(btl + state::SAVED_RESERVES + i, v);
    }
    for i in 0..7 {
        let id = c.u8(btl + state::ACTIVE_PARTY + i);
        c.set_u8(btl + state::SAVED_PARTY + i, id);
        if id as i32 != a && id != 0xFF {
            ms_exchange_chr(c, id as i32, 0xFF, 0, 0);
        }
    }
    let chr_b = call::<u32>(c, F_MsGetChr, &[b.into()]);
    c.set_u8(chr_b + btl_chr::SUMMONER_ID, a as u8);
    if ((b - 15) as u32) < 3 {
        ms_exchange_chr(c, a, b, 1, 0);
        let mut i = 0;
        for j in 15..18 {
            c.set_u8(g_BtlParty + i, j as u8);
            if j != b {
                let chr_j = call::<u32>(c, F_MsGetChr, &[j.into()]);
                c.set_u8(chr_j + btl_chr::SUMMONER_ID, a as u8);
                ms_exchange_chr(c, 0xFF, j, 1, 0);
            }
            i += 1;
        }
    } else {
        ms_exchange_chr(c, a, b, 1, 0);
    }
    call::<()>(c, F_MsChangeMonsterDir, &[]);
    call::<i32>(c, F_MsInsertChrCommand, &[b.into(), a.into(), 0.into()]);
}

pub fn ms_escape_all(c: &mut Ctx) {
    for i in 0..7 {
        let id = c.u8(g_BtlParty + i);
        if id != 0xFF {
            let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
            c.set_u8(chr + btl_chr::DIRECTION_CHANGE_FLAG, 0);
            if c.i8(chr + btl_chr::PARTICIPATION_ACTIVE) != 0 && c.i8(chr + btl_chr::CONDITION_DEATH) == 0 && c.i8(chr + btl_chr::CONDITION_STONE) == 0 {
                call::<i32>(c, F_MsLimitTypeEscapeCheck, &[(id as i32).into(), chr.into()]);
                let k = c.i8(chr + btl_chr::BATTLE_POSITION + btl_chr::POS_KIND) as i32 + BTL_POS_ESCAPE_DELTA;
                c.set_u8(chr + btl_chr::BATTLE_POSITION + btl_chr::POS_KIND, k as u8);
                call::<i32>(c, F_MsSetMotion, &[(id as i32).into(), 0x12.into(), 1.into(), 1.into(), 1.into(), 0u32.into(), 0u32.into()]);
                call::<()>(c, F_MsPushBtlPos, &[chr.into()]);
            }
        }
    }
}

pub fn ms_insert_script_command(c: &mut Ctx, id: i32, a: i32, h: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(chr + btl_chr::FAB2, 0);
    with_stack(c, 0x48, |c, e| {
        call::<()>(c, F_MsStructClear, &[e.into(), 0x48.into()]);
        c.set_u8(e + command::ACTION_COUNT, 1);
        c.set_u16(e + command::ACTIONS + command::ACTION_COMMAND_IDS, h as u16);
        let t = c.int(btl + state::SCRIPT_TARGETS);
        c.set_int(e + command::ACTIONS + command::ACTION_TARGETS, t);
        c.set_u8(e + command::ACTION_INDEX, 0);
        c.set_u16(e + command::ACTIONS + command::ACTION_COMMAND_IDS + 2, 0);
        call::<i32>(c, F_MsInsertInputCue, &[id.into(), 0.into(), 0.into(), 0.into(), a.into(), 1.into()]);
        call::<i32>(c, F_MsInsertCommandCue, &[id.into(), e.into(), 8.into(), 0.into(), 0.into(), 0.into(), a.into()]);
        c.int(btl + state::SCRIPT_TARGETS)
    })
}

pub fn ms_get_summon_magic_effect(c: &mut Ctx, id: i32, cmd: i32, mode: i32, out_a: u32, out_b: u32) -> i32 {
    let p = g_BtlEffectTables + effect::SUMMONS + (id as u32).wrapping_sub(8).wrapping_mul(effect::SUMMON_SIZE);
    let (ret, val_a, val_b) = match mode {
        0 => {
            let first = if (c.int(g_SaveMenu) >> 11) & 1 != 0 {
                true
            } else {
                call::<i32>(c, F_MsGetSaveCommandUse, &[id.into(), cmd.into()]) == 0
            };
            let e = if first { p + effect::FIRST } else { p + effect::REPEAT };
            (c.u16(e) as i32, 1, c.u8(e + 2) as i32)
        }
        1 => (c.u16(p + effect::DISMISS) as i32, 3, c.u8(p + effect::DISMISS + 2) as i32),
        2 => (c.u16(p + effect::DEATH) as i32, 2, c.u8(p + effect::DEATH + 2) as i32),
        _ => (0, 0, 0),
    };
    if out_a != 0 {
        c.set_int(out_a, val_a);
    }
    if out_b != 0 {
        c.set_int(out_b, val_b);
    }
    ret
}

pub fn ms_return_summon(c: &mut Ctx, reset: i32) {
    if c.i8(btl + state::SUMMONER) != 0 {
        for index in 0..7 {
            let id = c.u8(btl + state::ACTIVE_PARTY + index);
            if id != 0xFF {
                let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
                call::<()>(c, F_MsSummonLimitLoad, &[chr.into()]);
                if reset != 0 && c.int(chr + btl_chr::CURRENT_HP) <= 0 {
                    call::<()>(c, F_MsRelife, &[(id as i32).into(), chr.into(), 0.into()]);
                }
                ms_free_player(c, id as i32);
            }
        }
        ms_return_party(c);
        let summoner = c.i8(btl + state::SUMMONER) as i32;
        ms_exchange_player(c, summoner);
        call::<()>(c, F_MsChangeMonsterDir, &[]);
        c.set_u8(btl + state::CHECK_PARTY_POSITION, 1);
        c.set_u8(btl + state::SUMMONER, 0);
        c.set_u8(btl + state::EXCHANGED_FOR_SUMMON_ID, 0xFF);
    }
}

pub fn ms_return_party(c: &mut Ctx) {
    if c.i8(btl + state::SUMMON_EXCHANGED) != 0 {
        c.set_u8(btl + state::SUMMON_EXCHANGED, 0);
        for i in 0..7 {
            let id = c.u8(btl + state::SAVED_PARTY + i);
            c.set_u8(btl + state::ACTIVE_PARTY + i, id);
            if id != 0xFF {
                call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
            }
        }
        for i in 0..17 {
            let v = c.u8(btl + state::SAVED_RESERVES + i);
            c.set_u8(btl + state::RESERVES + i, v);
        }
    }
}

pub fn ms_exchange_party(c: &mut Ctx) {
    for i in 0..7 {
        let t = c.u8(btl + state::SAVED_PARTY + i);
        let a = c.u8(btl + state::ACTIVE_PARTY + i);
        c.set_u8(btl + state::SAVED_PARTY + i, a);
        c.set_u8(btl + state::ACTIVE_PARTY + i, t);
    }
    for i in 0..17 {
        let t = c.u8(btl + state::SAVED_RESERVES + i);
        let r = c.u8(btl + state::RESERVES + i);
        c.set_u8(btl + state::SAVED_RESERVES + i, r);
        c.set_u8(btl + state::RESERVES + i, t);
    }
    for i in 0..18 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let t = c.u8(chr + btl_chr::PARTICIPATION_SAVED_ACTIVE);
        let a = c.u8(chr + btl_chr::PARTICIPATION_ACTIVE);
        c.set_u8(chr + btl_chr::PARTICIPATION_SAVED_ACTIVE, a);
        c.set_u8(chr + btl_chr::PARTICIPATION_ACTIVE, t);
    }
}

pub fn ms_activate_saved_party(c: &mut Ctx) {
    for i in 0..7 {
        let id = c.u8(g_BtlPartySaved + i);
        if id != 0xFF {
            let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
            if c.i8(chr + btl_chr::CONDITION_ESCAPED) == 0 {
                c.set_u8(chr + btl_chr::PARTICIPATION_ACTIVE, 1);
            }
        }
    }
}

pub fn ms_free_player(c: &mut Ctx, id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(chr + btl_chr::PARTICIPATION_ACTIVE, 0);
    call::<i32>(c, F_MsCleanInputCue, &[id.into(), 0.into()]);
    if c.i8(btl + state::TURN_END_ACTOR) as i32 == id {
        c.set_u8(btl + state::TURN_END_ACTOR, 0xFF);
    }
    if c.word(chr + btl_chr::CHR) != 0 {
        call::<()>(c, F_MsBtlChrFree, &[id.into(), 7.into()]);
    }
}

pub fn ms_exchange_player(c: &mut Ctx, summon_id: i32) {
    for i in 0..7 {
        let id = c.u8(btl + state::ACTIVE_PARTY + i);
        if id != 0xFF {
            let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
            let k = if id as i32 == c.i8(btl + state::EXCHANGED_FOR_SUMMON_ID) as i32 { -1 } else { 0 };
            for j in 0..3 {
                let v = c.u8(chr + btl_chr::RETURN_POSITION + j);
                c.set_u8(chr + btl_chr::BATTLE_POSITION + j, v);
            }
            ms_exchange_chr(c, 0xFF, id as i32, k, 0);
        }
    }
    let _ = summon_id;
}

pub fn ms_command_kind_mode(c: &mut Ctx, a: i32, p: u32) -> i32 {
    let mut r = 1;
    if a == 1 || a == 5 {
        let f = c.word(p + action::FLAGS);
        if (f >> 20) & 1 != 0 {
            r = 0;
        } else if (f >> 21) & 1 != 0 {
            r = 2;
        }
    }
    r
}

pub fn ms_sort_command(c: &mut Ctx, window: u32) {
    /* Row 18 follows the party windows and holds the parallel sort keys. */
    let keys = c.word(btl_ply_win) + win::KEYS_INDEX * win::SIZE;

    ms_sort_command_list(c, window + win::COMMANDS, keys + win::COMMANDS, 20);
    ms_sort_command_list(c, window + win::LEFT, keys + win::LEFT, 8);
    ms_sort_command_list(c, window + win::RIGHT, keys + win::RIGHT, 8);
    ms_sort_command_list(c, window + win::GROUP2, keys + win::GROUP2, 24);
    ms_sort_command_list(c, window + win::GROUP1, keys + win::GROUP1, 24);
    ms_sort_command_list(c, window + win::GROUP3, keys + win::GROUP3, 32);
    ms_sort_command_list(c, window + win::GROUP14, keys + win::GROUP14, 32);
    ms_sort_command_list(c, window + win::GROUP4, keys + win::GROUP4, 24);
}

pub fn ms_sort_command_list(c: &mut Ctx, src: u32, dst: u32, n: i32) {
    for i in 0..n {
        let off = (i as u32) * 2;
        let k = c.u16(src + off) as i32;
        let mut v = 0x100;
        if k != 0xFF && (k >> 12) == 3 {
            let p = call::<u32>(c, F_MsGetRomPlyCommand, &[k.into(), 0u32.into()]);
            v = c.u8(p + player_cmd::COMMAND_ORDER) as i32;
        }
        c.set_u16(dst + off, v as u16);
    }
    loop {
        let mut swapped = 0;
        for i in 0..(n - 1) {
            let o0 = (i as u32) * 2;
            let o1 = ((i + 1) as u32) * 2;
            if c.u16(dst + o1) < c.u16(dst + o0) {
                let t = c.u16(dst + o1);
                let u = c.u16(dst + o0);
                c.set_u16(dst + o1, u);
                c.set_u16(dst + o0, t);
                let t = c.u16(src + o1);
                let u = c.u16(src + o0);
                c.set_u16(src + o1, u);
                c.set_u16(src + o0, t);
                swapped = 1;
            }
        }
        if swapped == 0 {
            break;
        }
    }
}

pub fn ms_check_targets_near(c: &mut Ctx, id: i32, chr: u32, mask: i32) -> i32 {
    if (c.word(chr + btl_chr::FLAGS) & 0x1000) == 0 {
        return 0;
    }
    with_stack(c, 16, |c, pos0| {
        with_stack(c, 16, |c, pos1| {
            let mut ret = 0;
            let mut cnt = 0;
            call::<i32>(c, F_MsGetChrPos, &[id.into(), pos0.into()]);
            let w0 = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
            for i in 0..0x1F {
                if ((mask >> i) & 1) == 0 {
                    continue;
                }
                cnt += 1;
                if i == id && c.u8(chr + btl_chr::OWN_ATTACK_NEAR) != 0 {
                    continue;
                }
                call::<i32>(c, F_MsGetChrBtlPos, &[i.into(), pos1.into()]);
                let p = call::<f32>(c, F_MsPointLen2D, &[pos0.into(), pos1.into()]);
                let d = fsub(p, w0);
                let wi = call::<f32>(c, F_MsGetChrWidth, &[i.into()]);
                let d = fsub(d, wi);
                if (d as f64) < 12.0 {
                    call::<i32>(c, F_MsGetChrBtlPos, &[i.into(), pos0.into()]);
                    let saved = c.u8(chr + btl_chr::ATTACK_NORMAL_FRAME);
                    let near = c.u8(chr + btl_chr::ATTACK_NEAR_FRAME);
                    c.set_u8(chr + btl_chr::ATTACK_NORMAL_FRAME, near);
                    call::<f32>(c, F_MsGetMoveTargetPos, &[id.into(), chr.into(), 0xC.into(), pos1.into(), 0u32.into()]);
                    c.set_u8(chr + btl_chr::ATTACK_NORMAL_FRAME, saved);
                    let q = call::<f32>(c, F_MsPointLen2D, &[pos0.into(), pos1.into()]);
                    if (q as f64) < 0.2 {
                        ret = 1;
                    }
                }
            }
            if cnt >= 2 {
                0
            } else {
                ret
            }
        })
    })
}

pub fn ms_com_buf_init(c: &mut Ctx) {
    c.set_int(g_BtlComBufCount, 0);
}

pub fn ms_com_buf_add(c: &mut Ctx, command_id: i32, effect0: i32, effect1: i32) -> i32 {
    let mut r = 0;
    let n = c.int(g_BtlComBufCount);
    if n < 8 {
        let e = g_BtlComBufEntries + (n as u32).wrapping_mul(overlay::SIZE);
        r = 1;
        c.set_int(g_BtlComBufCount, n + 1);
        c.set_u16(e + overlay::COMMAND_ID, command_id as u16);
        c.set_u16(e + overlay::MAGIC_EFFECT, effect0 as u16);
        c.set_u16(e + overlay::MAGIC_EFFECT + 2, effect1 as u16);
    }
    r
}

pub fn ms_get_magic_eff_num(c: &mut Ctx, id: i32, cmd: i32, p: u32) -> i32 {
    let owner = c.u8(p + action::COMMAND_OWNER) as i32;
    let idx: i32 = if ((owner - 8) as u32) < 10 {
        let first = if (c.int(g_SaveMenu) >> 11) & 1 != 0 {
            true
        } else {
            call::<i32>(c, F_MsGetSaveCommandUse, &[id.into(), cmd.into()]) == 0
        };
        if first { 0 } else { 1 }
    } else {
        c.i8(g_BtlUnderwater) as i32
    };
    let mut res = c.u16(p + action::MAGIC_EFFECT + (idx as u32).wrapping_mul(2)) as i32;
    let od = c.u8(p + action::OVERDRIVE_KIND);
    if od == 0x24 || od == 0x34 || od == 0x44 || od == 0x54 {
        let lang = call::<i32>(c, F_FFXGetLang, &[]);
        let sp0: [i32; 2] = match lang {
            2 => [0x2B3, 0x2B4],
            0 | 3 => [0x2B9, 0x2BA],
            4 => [0x2B7, 0x2B8],
            5 => [0x2B5, 0x2B6],
            _ => [
                c.u16(p + action::MAGIC_EFFECT) as i32,
                c.u16(p + action::MAGIC_EFFECT + 2) as i32,
            ],
        };
        res = if idx == 0 { sp0[0] } else { sp0[1] };
    } else {
        let mut i = 0;
        let mut e = g_BtlComBufEntries;
        while i < c.int(g_BtlComBufCount) {
            if cmd == c.u16(e + overlay::COMMAND_ID) as i32 {
                res = c.u16(e + overlay::MAGIC_EFFECT + (idx as u32).wrapping_mul(2)) as i32;
            }
            i += 1;
            e = e.wrapping_add(overlay::SIZE);
        }
    }
    res
}

pub fn ms_parse_command(c: &mut Ctx, ent: u32) -> i32 {
    let id = c.u8(ent + command::ID) as i32;
    let idx = c.u8(ent + command::ACTION_INDEX) as i32;
    let mut flag48 = 1;
    let mut flag44 = -1;
    let action_ptr = ent.wrapping_add(command::ACTIONS).wrapping_add((idx as u32).wrapping_mul(command::ACTION_SIZE));
    let (cmd, cmd_id) = with_stack(c, 4, |c, p| {
        let cmd = call::<u32>(c, F_MsGetCommand, &[id.into(), 1.into(), (-1i32).into(), action_ptr.into(), p.into()]);
        (cmd, c.int(p))
    });
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);

    let mut show_title = -1;
    let mut use_mp = -1;
    let mut mot = -1;
    let mut f106 = 0;
    let mut mot_atk = 2;
    let mut req_mcam = 0;
    let mut fba = 0;
    let mut mcam_a3 = 0xFFFF;
    let mut mcam_t0 = 0xFFFF;
    let mut do_act = -1;

    c.set_int(btl + state::EFFECT_TITLE, cmd_id);
    c.set_int(btl + state::PARSED_COMMAND_ID, cmd_id);
    let flags = c.word(cmd + action::FLAGS);
    c.set_u8(btl + state::SUPPRESS_INPUT_CUE, ((flags >> 29) & 1) as u8);
    c.set_u8(btl + state::MUSIC_LOWERED, ((flags >> 30) & 1) as u8);
    c.set_u8(chr + btl_chr::HIT_EFFECT_ON, flag48 as u8);
    c.set_u8(chr + btl_chr::HIT_SOUND_ON, flag48 as u8);
    c.set_u16(chr + btl_chr::CURRENT_COMMAND_ID, cmd_id as u16);
    c.set_u16(chr + btl_chr::SOUND_HIT_COUNT, flag44 as u16);

    let taken = c.u8(chr + btl_chr::ACTIONS_TAKEN) as i32 + 1;
    let taken = call::<i32>(c, F_MsCheckRange, &[taken.into(), 1.into(), 0xFF.into()]);
    c.set_u8(chr + btl_chr::ACTIONS_TAKEN, taken as u8);
    c.set_u8(chr + btl_chr::NEAR_MOTION, 0);
    let defer = (c.u16(cmd + action::TARGETING) >> 14) & 1;
    c.set_u8(chr + btl_chr::EFFECT_CAMERA_DEFER, defer as u8);
    let kind_mode = ms_command_kind_mode(c, id, cmd);
    c.set_u8(chr + btl_chr::MAGIC_LEVEL, kind_mode as u8);

    if idx == 0 {
        let dc = ms_check_command3029(c, ent + command::ACTIONS + command::ACTION_COMMAND_IDS);
        c.set_u8(chr + btl_chr::DOUBLECAST, dc as u8);
    }
    if c.u8(chr + btl_chr::DOUBLECAST) != 0 {
        let n = c.u8(btl + state::DOUBLECAST_ACTIONS).wrapping_add(1);
        c.set_u8(btl + state::DOUBLECAST_ACTIONS, n);
    }
    if (c.word(chr + btl_chr::FLAGS) & 0x10000) != 0 {
        call::<()>(c, F_MsSetBtlChrWeight, &[id.into(), (-1i32).into()]);
    }

    let monster = call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]);
    let (m34, m38, m3c, m40, mut ms6, mut mfp): (i32, i32, i32, i32, i32, i32) = if monster != 0 {
        (0x2E, 0x2F, 0x85, 0x86, 0x2C, 0x2D)
    } else {
        let summon = call::<i32>(c, F_MsGetRamChrSummon, &[id.into()]);
        if summon != 0 {
            (0x32, 0x33, 0x7A, 0x7B, 0x78, 0x79)
        } else {
            (0x32, 0x33, 0x3B, 0x3C, 0x1B, 0x34)
        }
    };

    let wsp = call::<u32>(c, F_MsGetWeaponSpecial, &[id.into(), 0.into()]);
    if wsp != 0 {
        let t = c.int(chr + btl_chr::TARGETS);
        c.set_int(wsp + btl_chr::TARGETS, t);
    }
    let target_dir: i32;
    if c.i8(chr + btl_chr::ACTION_KIND) == 1 {
        target_dir = 0;
        ms6 = 0xFFFF;
        mfp = 0x89;
    } else {
        target_dir = c.int(chr + btl_chr::TARGETS);
    }
    let t = c.int(chr + btl_chr::TARGETS);
    c.set_int(btl + state::TOUCH_IGNORED_CHRS, t);
    if c.i8(btl + state::MUSIC_LOWERED) != 0 {
        call::<()>(c, F_MsMusicVolume, &[0x65.into(), 0x1E.into()]);
    }
    call::<()>(c, F_MsSetTargetDir, &[id.into(), target_dir.into()]);
    if (c.word(cmd + action::FLAGS) >> 22) & 1 != 0 {
        c.set_u8(chr + btl_chr::DIE_AFTER_ACTION, 1);
    }
    if (c.word(cmd + action::FLAGS) >> 26) & 1 == 0 {
        c.set_u8(chr + btl_chr::FACF, 0);
    }
    for i in 0..4u32 {
        c.set_u8(chr + btl_chr::MOTION + i, 0xFF);
        c.set_u16(chr + btl_chr::CAMERA + i * 2, 0xFFFF);
    }
    let eff_num = ms_get_magic_eff_num(c, id, cmd_id, cmd);
    call::<i32>(c, F_MsSetSaveCommandUse, &[id.into(), cmd_id.into(), 1.into()]);
    let mut cmd_u16 = cmd_id as u16;
    match cmd_u16 {
        0x3026 => {
            call::<i32>(c, F_MsSetVoiceCheck, &[id.into(), 0xD.into(), 1.into(), 0u32.into(), 0u32.into()]);
        }
        0x3025 => {
            call::<i32>(c, F_MsSetVoiceCheck, &[id.into(), 0xE.into(), 1.into(), 0u32.into(), 0u32.into()]);
        }
        _ => {}
    }
    call::<i32>(c, F_MsLimitCommandProcess, &[id.into(), chr.into(), ent.into(), idx.into()]);

    let mt = c.u8(cmd + action::MOTION_TYPE) as i32;
    match mt {
        30 | 1 => {
            if mt == 30 {
                fba = 1;
                mot_atk = 0x50;
            }
            ms_check_chr_near(c, id, chr);
            f106 = 1;
            if call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]) == 0 {
                mcam_a3 = id + 0x7B;
                if id <= 0xE {
                    mcam_a3 = id + 0x1D;
                }
                mcam_t0 = 0x1A;
            } else {
                mcam_a3 = 0x31;
                mcam_t0 = 0x1A;
            }
            if (c.word(chr + btl_chr::FLAGS) & 0x10) != 0 {
                do_act = 0;
                c.set_u8(chr + btl_chr::MOTION, mot_atk as u8);
                c.set_u16(chr + btl_chr::CAMERA, mcam_a3 as u16);
                show_title = 0;
                c.set_u16(chr + btl_chr::CAMERA_ARG, mcam_t0 as u16);
                call::<()>(c, F_MsSetMotionAttackWait, &[id.into()]);
            } else {
                req_mcam = 1;
                mot = mot_atk;
            }
        }
        23 => {
            ms_check_chr_near(c, id, chr);
            do_act = 0;
            c.set_u16(chr + btl_chr::CAMERA, m3c as u16);
            c.set_u8(chr + btl_chr::MOTION, 0xA);
            c.set_u16(chr + btl_chr::CAMERA + 2, m40 as u16);
            c.set_u8(chr + btl_chr::MOTION + 1, 2);
            f106 = 3;
            show_title = 0;
            use_mp = 0;
            flag48 = 0;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        24 => {
            ms_check_chr_near(c, id, chr);
            do_act = 0;
            c.set_u16(chr + btl_chr::CAMERA, m3c as u16);
            c.set_u8(chr + btl_chr::MOTION, 0xA);
            c.set_u16(chr + btl_chr::CAMERA + 2, m40 as u16);
            c.set_u8(chr + btl_chr::MOTION + 1, 0x42);
            f106 = 3;
            show_title = 0;
            use_mp = 0;
            flag48 = 0;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        5 | 6 | 7 | 8 | 18 | 19 | 20 | 21 => {
            let (motion, camera) = match mt {
                5 => (0x13, 0x37),
                6 => (0x14, 0x38),
                7 => (0x15, 0x39),
                8 => (0x16, 0x3A),
                18 => (0x17, 0x7E),
                19 => (0x18, 0x7F),
                20 => (0x19, 0x80),
                _ => (0x1A, 0x81),
            };
            c.set_u8(chr + btl_chr::MOTION, motion);
            c.set_u16(chr + btl_chr::CAMERA, camera);
            do_act = 0;
            show_title = 0;
            call::<()>(c, F_MsSetMotionReturn, &[id.into()]);
        }
        14 => {
            req_mcam = 1;
            f106 = 1;
            mot = 0x28;
            mcam_a3 = 0x40;
        }
        15 => {
            req_mcam = 1;
            f106 = 1;
            mot = 0x29;
            mcam_a3 = 0x41;
        }
        9 | 10 | 11 | 12 | 13 => {
            c.set_u8(chr + btl_chr::MOTION, (mt + 0x14) as u8);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            show_title = 0;
            do_act = 0;
            f106 = 2;
            use_mp = 0;
            c.set_u8(chr + btl_chr::MOTION + 1, (mt + 0x19) as u8);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        25 | 26 | 27 => {
            c.set_u8(chr + btl_chr::MOTION, (mt + 0x2B) as u8);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            f106 = 2;
            c.set_u8(chr + btl_chr::MOTION + 1, (mt + 0x2E) as u8);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        28 => {
            c.set_u16(chr + btl_chr::CAMERA, m34 as u16);
            do_act = 0;
            c.set_u8(chr + btl_chr::MOTION, 0xFF);
            c.set_u16(chr + btl_chr::CAMERA + 2, m38 as u16);
            c.set_u8(chr + btl_chr::MOTION + 1, 0x22);
            show_title = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        2 => {
            c.set_u16(chr + btl_chr::CAMERA, m34 as u16);
            do_act = 0;
            c.set_u8(chr + btl_chr::MOTION, 6);
            c.set_u16(chr + btl_chr::CAMERA + 2, m38 as u16);
            c.set_u8(chr + btl_chr::MOTION + 1, 7);
            show_title = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        3 => {
            c.set_u8(chr + btl_chr::MOTION, 4);
            c.set_u8(chr + btl_chr::MOTION + 1, 5);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        17 => {
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            f106 = 2;
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        16 => {
            c.set_u8(chr + btl_chr::MOTION, 0x2A);
            c.set_u8(chr + btl_chr::MOTION + 1, 0x2B);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        29 => {
            c.set_u8(chr + btl_chr::MOTION, 0x4C);
            c.set_u8(chr + btl_chr::MOTION + 1, 0x4D);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        4 => {
            c.set_u16(chr + btl_chr::CAMERA, m3c as u16);
            do_act = 0;
            c.set_u8(chr + btl_chr::MOTION, 0xA);
            c.set_u16(chr + btl_chr::CAMERA + 2, m40 as u16);
            c.set_u8(chr + btl_chr::MOTION + 1, 0xB);
            f106 = 2;
            show_title = 0;
            use_mp = 0;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        22 => {
            c.set_u8(chr + btl_chr::SPECIAL_WEAPON_MOTION_PENDING, 1);
            c.set_u8(chr + btl_chr::MOTION, 0x4B);
            c.set_u8(chr + btl_chr::MOTION + 1, 0x2B);
            c.set_u16(chr + btl_chr::CAMERA, ms6 as u16);
            c.set_u16(chr + btl_chr::CAMERA + 2, mfp as u16);
            do_act = 0;
            show_title = 0;
            use_mp = 0;
            f106 = 2;
            call::<i32>(c, F_MsEffectRead, &[id.into(), eff_num.into()]);
        }
        _ => match cmd_u16 {
            0x3055 => {
                c.set_u8(chr + btl_chr::MOTION, 0x4A);
                c.set_u16(chr + btl_chr::CAMERA, 0x47);
                do_act = 0;
                show_title = 0;
                call::<()>(c, F_MsSetMotionReturn, &[id.into()]);
            }
            0x3021 | 0x3023 | 0x3054 => {
                c.set_u8(chr + btl_chr::MOTION, 0x35);
                c.set_u16(chr + btl_chr::CAMERA, 0x77);
                do_act = 0;
                show_title = 0;
                call::<()>(c, F_MsSetMotionReturn, &[id.into()]);
            }
            0x3022 => {
                c.set_u8(chr + btl_chr::MOTION, 0x3E);
                c.set_u16(chr + btl_chr::CAMERA, 0x7D);
                do_act = 0;
                show_title = 0;
                call::<()>(c, F_MsSetMotionReturn, &[id.into()]);
            }
            0x3004 => {
                c.set_u8(chr + btl_chr::MOTION, 0x2E);
                c.set_u16(chr + btl_chr::CAMERA, 0x82);
                c.set_u8(chr + btl_chr::MOTION + 1, 0x2F);
                do_act = 0;
                show_title = 0;
                let cid1 = c.u16(ent + command::ACTIONS + (idx as u32).wrapping_mul(command::ACTION_SIZE) + 2) as i32;
                call::<()>(c, F_MsWeaponReadSet, &[chr.into(), 0.into(), cid1.into()]);
            }
            0x3005 => {
                c.set_u8(chr + btl_chr::MOTION, 0x2E);
                c.set_u16(chr + btl_chr::CAMERA, 0x82);
                c.set_u8(chr + btl_chr::MOTION + 1, 0x2F);
                do_act = 0;
                show_title = 0;
                let cid1 = c.u16(ent + command::ACTIONS + (idx as u32).wrapping_mul(command::ACTION_SIZE) + 2) as i32;
                call::<()>(c, F_MsWeaponReadSet, &[chr.into(), 1.into(), cid1.into()]);
            }
            0x3003 => {
                let escape = call::<i32>(c, F_MsCalcEscape, &[id.into(), chr.into()]);
                if escape != 0 {
                    call::<i32>(c, F_MsLimitTypeEscapeCheck, &[id.into(), chr.into()]);
                    mot = 0x11;
                    c.set_u8(chr + btl_chr::DIRECTION_CHANGE_FLAG, 0);
                    req_mcam = 1;
                    mcam_a3 = 0x35;
                    let dir = call::<f32>(c, F_MsGetEscapeDir, &[id.into()]);
                    c.set_float(chr + btl_chr::TARGET_DIRECTION, dir);
                    let sf = c.u16(chr + btl_chr::STATUS_FLAGS) & !8u16;
                    c.set_u16(chr + btl_chr::STATUS_FLAGS, sf);
                    c.set_u8(chr + btl_chr::ACTION_KIND, 4);
                } else {
                    mot = 0x37;
                    req_mcam = 1;
                    mcam_a3 = 0x35;
                }
            }
            0x3018 => {
                req_mcam = 1;
                c.set_u8(btl + state::CHECK_PARTY_POSITION, 1);
                do_act = 0;
                c.set_u8(chr + btl_chr::ACTION_KIND, 5);
                mcam_a3 = 0x35;
                let sf = c.u16(chr + btl_chr::STATUS_FLAGS) & !8u16;
                c.set_u16(chr + btl_chr::STATUS_FLAGS, sf);
                ms_escape_all(c);
                call::<i32>(c, F_MsSetVoiceCheck, &[id.into(), 0xF.into(), 1.into(), 0u32.into(), 0u32.into()]);
            }
            0x3002 => {
                flag44 = 0;
                let t = c.u16(ent + command::ACTIONS + (idx as u32).wrapping_mul(command::ACTION_SIZE) + 2) as i32;
                do_act = 0;
                req_mcam = 1;
                c.set_u8(btl + state::CHECK_PARTY_POSITION, 1);
                c.set_u8(chr + btl_chr::ACTION_KIND, 6);
                ms_exchange_chr(c, id, t, 0, 0);
                mcam_a3 = 0x36;
                call::<i32>(c, F_MsSetVoiceCheck, &[t.into(), 0xB.into(), 1.into(), 0u32.into(), 0u32.into()]);
            }
            0x30FF => {
                do_act = 0;
                c.set_u8(btl + state::COMMAND_END_PENDING, 0);
                ms_exchange_summon(c, id, 0xF);
                use_mp = 0;
                req_mcam = 1;
                call::<()>(c, F_msSetEndDir, &[chr.into()]);
            }
            0x3117 | 0x3118 => {
                cmd_u16 = c.u16(ent + command::ACTIONS + (idx as u32).wrapping_mul(command::ACTION_SIZE) + 2);
                do_act = 0;
                c.set_u8(btl + state::COMMAND_END_PENDING, 0);
                use_mp = 0;
                ms_exchange_summon(c, id, cmd_u16 as i32);
                req_mcam = 1;
                call::<()>(c, F_msSetEndDir, &[chr.into()]);
            }
            0x3056 | 0x3057 => {
                do_act = 0;
                req_mcam = 1;
                let m = ms_check_megas(c, id);
                call::<i32>(c, F_MsInsertChrCommand, &[m.into(), id.into(), 1.into()]);
            }
            0x3129 => {
                ms_insert_script_command(c, 0xF, id, 0x30EA);
            }
            _ => {}
        },
    }

    c.set_u8(chr + btl_chr::FD3, flag48 as u8);
    c.set_u8(chr + btl_chr::COMMAND_TYPE, f106 as u8);
    if f106 == 2 && (c.i8(chr + btl_chr::SHOWN) == 0 || c.i8(chr + btl_chr::CONDITION_STONE) != 0) {
        c.set_u8(chr + btl_chr::MOTION, 0xFF);
        c.set_u8(chr + btl_chr::MOTION + 1, 0xFF);
    }
    if do_act != 0 {
        call::<i32>(c, F_MsActionRequest, &[id.into(), 0xFF.into(), 7.into(), 0.into(), 2.into(), 0u32.into()]);
        call::<()>(c, F_MsPopBtlPos, &[chr.into()]);
    }
    if use_mp != 0 {
        call::<()>(c, F_MsUseChrMpLimit, &[id.into()]);
    }
    if show_title != 0 {
        call::<()>(c, F_MsMenuOpenTitleWindow, &[cmd_id.into(), 0x3C.into()]);
    }
    c.set_u8(chr + btl_chr::NEXT_DOUBLE_ATTACK_DISTANCE, fba as u8);
    if mot >= 0 {
        c.set_u8(chr + btl_chr::ATTACK_MOTION_TYPE, 0);
        call::<i32>(c, F_MsResetChrPos, &[id.into(), chr.into()]);
        call::<i32>(c, F_MsSetMotion, &[id.into(), mot.into(), 1.into(), 1.into(), 1.into(), 0u32.into(), 0u32.into()]);
    }
    c.set_u8(chr + btl_chr::NEXT_DOUBLE_ATTACK_DISTANCE, 0);
    call::<i32>(c, F_MsAtelRequestCamera, &[0.into(), id.into(), 0x3D.into(), 0xFFFF.into(), 0.into(), 1.into(), 0u32.into(), 0u32.into()]);
    if req_mcam != 0 {
        let cur = c.u16(chr + btl_chr::CURRENT_COMMAND_ID) as i32;
        call::<i32>(c, F_MsAtelRequestMagicCamera, &[0.into(), id.into(), cur.into(), mcam_a3.into(), mcam_t0.into(), 0.into(), 1.into(), 0u32.into(), 0u32.into()]);
    }
    if flag44 != 0 && id < 8 {
        c.set_u8(btlgetdata + rewards::PARTICIPATED + id as u32, 1);
    }
    c.i8(chr + btl_chr::FAB2) as i32
}

game! {
    F_MsParseCommand => ms_parse_command(u32) -> i32;
    F_MsCheckCommand3029 => ms_check_command3029(u32) -> i32;
    F_MsCheckChrNear => ms_check_chr_near(i32, u32);
    F_MsCheckMegas => ms_check_megas(i32) -> i32;
    F_MsExchangeChr => ms_exchange_chr(i32, i32, i32, i32) -> i32;
    F_MsExchangeSummon => ms_exchange_summon(i32, i32);
    F_MsEscapeAll => ms_escape_all();
    F_MsInsertScriptCommand => ms_insert_script_command(i32, i32, i32) -> i32;
    F_MsGetSummonMagicEffect => ms_get_summon_magic_effect(i32, i32, i32, u32, u32) -> i32;
    F_MsReturnSummon => ms_return_summon(i32);
    F_MsReturnParty => ms_return_party();
    F_MsExchangeParty => ms_exchange_party();
    F_MsActivateSavedParty => ms_activate_saved_party();
    F_MsFreePlayer => ms_free_player(i32);
    F_MsExchangePlayer => ms_exchange_player(i32);
    F_MsCommandKindMode => ms_command_kind_mode(i32, u32) -> i32;
    F_MsSortCommand => ms_sort_command(u32);
    F_MsSortCommandList => ms_sort_command_list(u32, u32, i32);
    F_MsCheckTargetsNear => ms_check_targets_near(i32, u32, i32) -> i32;
    F_MsComBufInit => ms_com_buf_init();
    F_MsComBufAdd => ms_com_buf_add(i32, i32, i32) -> i32;
    F_MsGetMagicEffNum => ms_get_magic_eff_num(i32, i32, u32) -> i32;
}
