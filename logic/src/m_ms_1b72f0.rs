//! Battle characters (BtlChr records): positions, directions, targets, status checks and per-character resets.
use crate::prelude::*;

/// Offsets in a BtlChr record (fields of `params` are given from the start of the record).
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const CHR_NUM: u32 = 0x0e;
    pub const IN_USE: u32 = 0x10;
    pub const OWNER_ID: u32 = 0x14;
    pub const SHADOW_REQUESTS: u32 = 0x26;
    pub const BODY_HIT_REQUESTS: u32 = 0x2e;
    pub const CALC_NORM: u32 = 0x33;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const SPECULAR: u32 = 0x44;
    pub const MOTION_SIGNALS: u32 = 0x5c;
    pub const DEATH_LEVEL: u32 = 0xb4;
    pub const DEATH_PATTERN: u32 = 0xb5;
    pub const CENTER_CHR_FLAG: u32 = 0xb8;
    pub const MOTION_SPEED_NORMAL: u32 = 0xc0;
    pub const EFFECT_MOTION_SPEED_ON: u32 = 0xc4;
    pub const MOTION_SPEED_NORMAL_START: u32 = 0xc5;
    pub const FOOT_SOUND_ON: u32 = 0xcf;
    pub const DEFENSE_POS_ON: u32 = 0xd1;
    pub const MOVE_FLAG: u32 = 0xd2;
    pub const F_D4: u32 = 0xd4;
    pub const DIRECTION_CHANGE_FLAG: u32 = 0xdc;
    pub const DISABLE_MOVE_FLAG: u32 = 0xde;
    pub const DISABLE_JUMP_FLAG: u32 = 0xdf;
    pub const AVOID_FLAG: u32 = 0xe5;
    pub const COMMAND_CUE_COUNT: u32 = 0xaa7;
    pub const ACTION_SOURCE_ID: u32 = 0xaad;
    pub const ACTION_STATE: u32 = 0xab0;
    pub const TARGETS: u32 = 0xa80;
    pub const COMMAND_TARGETS: u32 = 0xa84;
    /// participation: `bytes.active` (s8) and `packed` (u32)
    pub const PARTICIPATION: u32 = 0xa88;
    /// condition: `bytes.death`, `bytes.escaped`, `bytes.stone`, `bytes.fA8F`
    pub const DEATH: u32 = 0xa8c;
    pub const ESCAPED: u32 = 0xa8d;
    pub const STONE: u32 = 0xa8e;
    pub const F_A8F: u32 = 0xa8f;
    pub const CURSOR_X: u32 = 0xbfc;
    pub const CURSOR_Y: u32 = 0xc00;
    pub const GROUND_X: u32 = 0xc14;
    pub const GROUND_Y: u32 = 0xc18;
    /// battlePosition: formation, kind, index (s8 each)
    pub const BATTLE_POSITION: u32 = 0x1bc;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const HEIGHT_ON: u32 = 0x1cd;
    pub const TARGET_DIRECTION_FORCED: u32 = 0x1d0;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTION_FIXED: u32 = 0x1d2;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const BATTLE_HEIGHT: u32 = 0x1f4;
    pub const FORCED_TARGET_DIRECTION: u32 = 0x1fc;
    pub const TARGET_DIRECTION: u32 = 0x15c;
    pub const WEIGHT: u32 = 0x19c;
    /// params.statusFlags (u16) and params.statusTurns (u8[13], index BTL_SLEEP = 0)
    pub const STATUS_FLAGS: u32 = 0x2c6;
    pub const STATUS_TURNS: u32 = 0x2c8;
    pub const GUARDED_ID: u32 = 0x394;
    pub const F39D: u32 = 0x39d;
    pub const LIMIT_BAR_FLAG_CAM: u32 = 0x3d9;
}

/// The direction arrays of BtlChrDirView (same record).
mod dir_view {
    pub const F1D4: u32 = 0x1d4;
    pub const F1E4: u32 = 0x1e4;
}

/// BattleCommand and BattleAction offsets.
mod battle_command {
    pub const ACTION_INDEX: u32 = 0x2;
    pub const ACTIONS: u32 = 0x8;
    pub const ACTION_SIZE: u32 = 0x10;
    pub const ACTION_TARGETS: u32 = 0x8;
}

/// Offsets in the battle state (`btl`).
mod game_state {
    pub const ACTIVE_PARTY: u32 = 0x1fc5;
    pub const REQUESTED_TARGETS: u32 = 0x1ff8;
    pub const LATEST_ACTOR: u32 = 0x210f;
}

/// BTL_POS_ESCAPE_DELTA
const BTL_POS_ESCAPE_DELTA: i32 = 3;
/// BTL_ST_THREATEN
const BTL_ST_THREATEN: u32 = 11;
/// BATTLE_ACTIVE_OR_SCRIPT_MASK
const BATTLE_ACTIVE_OR_SCRIPT_MASK: u32 = 0x00ff_00ff;

pub fn ms_get_chr_btl_pos(c: &mut Ctx, id: i32, pos: u32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let formation = c.i8(chr + btl_chr::BATTLE_POSITION) as i32;
        let kind = c.i8(chr + btl_chr::BATTLE_POSITION + 1) as i32;
        let index = c.i8(chr + btl_chr::BATTLE_POSITION + 2) as i32;
        call::<i32>(c, F_MsBtlGetPos, &[0i32.into(), chr.into(), formation.into(), kind.into(), index.into(), pos.into()]);
        let up = (c.u8(chr + btl_chr::STATUS_TURNS) == 0 && (c.i8(chr + btl_chr::DEATH) == 0 || c.u8(chr + btl_chr::COMMAND_CUE_COUNT) != 0))
            || c.i8(chr + btl_chr::HEIGHT_ON) != 0;
        if up {
            let y = fadd(c.float(pos + 4), c.float(chr + btl_chr::BATTLE_HEIGHT));
            c.set_float(pos + 4, y);
        }
        if c.u8(chr + btl_chr::F39D) != 0 {
            let y = c.float(pos + 4);
            call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
            c.set_float(pos + 4, y);
        }
        return -1;
    }
    0
}

pub fn ms_get_chr_btl_pos_height(c: &mut Ctx, id: i32) -> f32 {
    let mut h: f32 = 0.0;
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if (c.u8(chr + btl_chr::STATUS_TURNS) == 0 && (c.i8(chr + btl_chr::DEATH) == 0 || c.u8(chr + btl_chr::COMMAND_CUE_COUNT) != 0))
            || c.i8(chr + btl_chr::HEIGHT_ON) != 0
        {
            h = c.float(chr + btl_chr::BATTLE_HEIGHT);
        }
    }
    h
}

pub fn ms_get_chr_btl_pos_height2(c: &mut Ctx, id: i32) -> f32 {
    let i = id as u8;
    let mut r: f32 = 0.0;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[i.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        r = c.float(chr + btl_chr::BATTLE_HEIGHT);
    }
    r
}

pub fn ms_set_btl_chr_weight(c: &mut Ctx, arg: i32, dir: i32) {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let model = c.word(chr + btl_chr::CHR);
        if model != 0 {
            let f: f32 = if dir > 0 {
                c.float(chr + btl_chr::WEIGHT)
            } else if dir < 0 {
                -1.0
            } else {
                0.0
            };
            call::<f32>(c, F_Ch_SetWeight, &[model.into(), f.into()]);
        }
    }
}

pub fn ms_set_chr_weight(c: &mut Ctx, p: u32, v: f32) {
    let model = c.word(p);
    if model != 0 {
        call::<f32>(c, F_Ch_SetWeight, &[model.into(), v.into()]);
    }
}

pub fn ms_get_chr_escape_pos(c: &mut Ctx, id: i32, out: u32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let formation = c.i8(chr + btl_chr::BATTLE_POSITION) as i32;
        let kind = c.i8(chr + btl_chr::BATTLE_POSITION + 1) as i32 + BTL_POS_ESCAPE_DELTA;
        let index = c.i8(chr + btl_chr::BATTLE_POSITION + 2) as i32;
        call::<i32>(c, F_MsBtlGetPos, &[0i32.into(), chr.into(), formation.into(), kind.into(), index.into(), out.into()]);
        return -1;
    }
    0
}

pub fn ms_get_chr_target_pos(c: &mut Ctx, arg: i32, a: u32, b: u32) {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if a != 0 {
            let x = c.int(chr + btl_chr::CURSOR_X);
            c.set_int(a, x);
        }
        if b != 0 {
            let y = c.int(chr + btl_chr::CURSOR_Y);
            c.set_int(b, y);
        }
    }
}

pub fn ms_get_chr_ground_pos(c: &mut Ctx, arg: i32, a: u32, b: u32) {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if a != 0 {
            let x = c.int(chr + btl_chr::GROUND_X);
            c.set_int(a, x);
        }
        if b != 0 {
            let y = c.int(chr + btl_chr::GROUND_Y);
            c.set_int(b, y);
        }
    }
}

pub fn ms_get_chr_center(c: &mut Ctx, id: i32, count: i32, out: u32) {
    let mut id = id & 0xff;
    c.set_word(out, 0);
    c.set_word(out + 4, 0);
    c.set_word(out + 8, 0);
    c.set_word(out + 12, 0);
    with_stack(c, 16, |c, pos| {
        let mut n: i32 = 0;
        let mut i: i32 = 0;
        while i < count {
            let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
            if c.i8(chr + btl_chr::PARTICIPATION) != 0 {
                ms_get_chr_btl_pos(c, id, pos);
                n = n.wrapping_add(1);
                call::<()>(c, F_MsAddPoint, &[out.into(), out.into(), pos.into()]);
            }
            i += 1;
            id = id.wrapping_add(1);
        }
        if n > 0 {
            call::<()>(c, F_MsDivVector, &[out.into(), (n as f32).into()]);
        }
    });
}

pub fn ms_calc_chr_dir_all(c: &mut Ctx) {
    for i in 0..31i32 {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let f = ms_calc_chr_dir(c, i, chr);
        c.set_float(chr + btl_chr::BATTLE_DIRECTIONS, f);
        c.set_float(chr + btl_chr::BATTLE_DIRECTIONS + 4, f);
        c.set_float(chr + btl_chr::TARGET_DIRECTION, f);
    }
}

pub fn ms_calc_chr_dir(c: &mut Ctx, id: i32, _chr: u32) -> f32 {
    with_stack(c, 64, |c, p| {
        let (v0, v1, v2, polar) = (p, p + 16, p + 32, p + 48);
        ms_get_chr_center(c, 0, 18, v0);
        ms_get_chr_center(c, 20, 8, v1);
        if call::<i32>(c, F_MsGetRamChrMonster, &[id.into()]) != 0 {
            call::<()>(c, F_MsSubPoint, &[v2.into(), v0.into(), v1.into()]);
            let s = c.float(g_MsBtlCenterScale);
            call::<()>(c, F_MsMulVector, &[v2.into(), s.into()]);
            call::<()>(c, F_MsAddPoint, &[v0.into(), v0.into(), v2.into()]);
            ms_get_chr_btl_pos(c, id, v1);
            call::<()>(c, F_MsVectorRect2Polar, &[v0.into(), v1.into(), polar.into(), 0u32.into(), 0u32.into()]);
        } else {
            call::<()>(c, F_MsSubPoint, &[v2.into(), v1.into(), v0.into()]);
            let s = c.float(g_MsBtlCenterScale);
            call::<()>(c, F_MsMulVector, &[v2.into(), s.into()]);
            call::<()>(c, F_MsAddPoint, &[v1.into(), v1.into(), v2.into()]);
            ms_get_chr_btl_pos(c, id, v0);
            call::<()>(c, F_MsVectorRect2Polar, &[v1.into(), v0.into(), polar.into(), 0u32.into(), 0u32.into()]);
        }
        let a = c.float(polar);
        let r = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), a.into()]);
        c.set_float(polar, r);
        c.float(polar)
    })
}

pub fn ms_get_chr_info_one(c: &mut Ctx, id: i32, kind: i32, arg2: i32, f: f32, out: u32) -> i32 {
    let id = id & 0xff;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 32, |c, p| {
        let (sp0, sp10) = (p, p + 16);
        let mut ret = 1;
        c.set_word(sp0, 0);
        c.set_word(sp0 + 4, 0);
        c.set_word(sp0 + 8, 0);
        c.set_word(sp0 + 12, 0);
        let model = c.word(ch + btl_chr::CHR);
        match kind {
            1 => {
                call::<i32>(c, F_MsGetChrPos, &[id.into(), sp0.into()]);
            }
            8 => {
                call::<i32>(c, F_MsGetChrBottomPos, &[id.into(), sp0.into()]);
            }
            9 => {
                call::<i32>(c, F_MsGetChrOrgCenterPos, &[id.into(), sp0.into()]);
            }
            2 => {
                call::<i32>(c, F_MsGetChrDir, &[id.into(), sp0.into()]);
            }
            3 => {
                let h = call::<f32>(c, F_MsGetChrHeight, &[id.into()]);
                c.set_float(sp0, h);
            }
            4 => {
                let w = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
                c.set_float(sp0, w);
            }
            5 => {
                ms_get_chr_btl_pos(c, id, sp0);
            }
            6 => {
                let off = ((c.i8(ch + btl_chr::BATTLE_DIRECTION_INDEX) as i32) * 4) as u32;
                let v0 = c.float(ch.wrapping_add(dir_view::F1D4).wrapping_add(off));
                let v1 = c.float(ch.wrapping_add(dir_view::F1E4).wrapping_add(off));
                c.set_float(sp0, v0);
                c.set_float(sp0 + 4, v1);
            }
            7 => {
                let v = call::<f32>(c, F_MsGetChrTargetDir, &[id.into(), f.into()]);
                c.set_float(sp0, v);
            }
            10 => {
                let v = call::<f32>(c, F_MsGetChrCamHeight, &[id.into()]);
                c.set_float(sp0, v);
            }
            11 => {
                let v = call::<f32>(c, F_MsGetChrCamWidth, &[id.into()]);
                c.set_float(sp0, v);
            }
            12 => {
                call::<()>(c, F_MsGetChrPredictPos, &[id.into(), sp0.into()]);
            }
            13 => {
                if model != 0 {
                    call::<i32>(c, F_MsGetChrPos, &[id.into(), sp10.into()]);
                    call::<()>(c, F_Ch_OptposGet, &[model.into(), arg2.into(), sp0.into()]);
                    call::<()>(c, F_MsSubPoint, &[sp0.into(), sp0.into(), sp10.into()]);
                }
            }
            _ => ret = 0,
        }
        if out != 0 {
            call::<()>(c, F_MsAddPoint, &[out.into(), out.into(), sp0.into()]);
        }
        ret
    })
}

pub fn ms_get_chr_info(c: &mut Ctx, kind: i32, mask: i32, arg2: i32, out: u32) -> i32 {
    let mut count: i32 = 0;
    if out != 0 {
        let is_atel = kind & 0x100;
        let kind = kind & 0xff;
        if is_atel != 0 {
            count = call::<i32>(c, F_MsAtelChrInfo, &[arg2.into(), kind.into(), out.into()]);
        } else {
            c.set_word(out, 0);
            c.set_word(out + 4, 0);
            c.set_word(out + 8, 0);
            c.set_word(out + 12, 0);
            let mut f: f32 = 0.0;
            let mut first = true;
            for i in 0..31i32 {
                if ((mask >> i) & 1) != 0 {
                    count = count.wrapping_add(ms_get_chr_info_one(c, i, kind, arg2, f, out));
                    if first {
                        f = c.float(out);
                        first = false;
                    }
                }
            }
            if count > 0 {
                call::<()>(c, F_MsDivVector, &[out.into(), (count as f32).into()]);
            }
        }
    }
    count
}

pub fn ms_get_chr_bit(c: &mut Ctx, id: i32, kind: i32, dead: i32, all: i32) -> i32 {
    let mut mask: i32 = 0;
    if (kind >> 12) == 1 {
        for i in 0..31i32 {
            let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
            if c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0 && c.u16(ch + btl_chr::CHR_NUM) as i32 == kind {
                mask |= 1 << i;
            }
        }
        return mask;
    }
    match kind {
        -5 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if (c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0) || dead != 0 {
                    mask |= 1 << i;
                }
            }
        }
        -21 => {
            for i in 0..31i32 {
                mask |= 1 << i;
            }
        }
        -22 => {
            let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
            let owner = c.u8(ch + btl_chr::OWNER_ID);
            if call::<i32>(c, F_MsBtlChrNumCheck, &[owner.into()]) != 0 {
                mask = 1i32.wrapping_shl(owner as u32);
            }
        }
        -3 => {
            let actor = c.u8(g_BtlCommandActor) as i32;
            let mut sel: i32 = 0;
            if actor != 0xff {
                let ch = call::<u32>(c, F_MsGetChr, &[actor.into()]);
                if c.i8(ch + btl_chr::ACTION_STATE) != 0 {
                    let e = call::<u32>(c, F_MsGetChrCommand, &[actor.into()]);
                    let idx = c.u8(e + battle_command::ACTION_INDEX) as u32;
                    sel = c.int(e + battle_command::ACTIONS + idx.wrapping_mul(battle_command::ACTION_SIZE) + battle_command::ACTION_TARGETS);
                }
            }
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if ((sel >> i) & 1) != 0 {
                    if (c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0) || all != 0 {
                        mask |= 1 << i;
                    }
                }
            }
        }
        -4 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                let requested = c.word(btl + game_state::REQUESTED_TARGETS);
                if ((requested >> i) & 1) != 0 {
                    if (c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0) || all != 0 {
                        mask |= 1 << i;
                    }
                }
            }
        }
        -2 => {
            let actor = c.u8(g_BtlCommandActor) as i32;
            if actor != 0xff {
                let ch = call::<u32>(c, F_MsGetChr, &[actor.into()]);
                if c.i8(ch + btl_chr::ACTION_STATE) != 0 {
                    mask = 1i32.wrapping_shl(actor as u32);
                }
            }
        }
        -14 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0 && call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 0 {
                    mask |= 1 << i;
                }
            }
        }
        -19 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(ch + btl_chr::PARTICIPATION) != 0
                    && c.i8(ch + btl_chr::ESCAPED) == 0
                    && call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 0
                    && call::<i32>(c, F_MsGetRamChrSummon, &[i.into()]) == 0
                {
                    mask |= 1 << i;
                }
            }
        }
        -25 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(ch + btl_chr::PARTICIPATION) != 0
                    && c.i8(ch + btl_chr::ESCAPED) == 0
                    && call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 0
                    && call::<i32>(c, F_MsGetChrStatDeath, &[i.into()]) == 0
                    && call::<i8>(c, F_MsGetChrStatStone, &[i.into()]) == 0
                {
                    mask |= 1 << i;
                }
            }
        }
        -23 => {
            for i in 0..31i32 {
                let _ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 0 {
                    mask |= 1 << i;
                }
            }
        }
        -24 => {
            for i in 0..31i32 {
                let _ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 0 && call::<i32>(c, F_MsGetRamChrSummon, &[i.into()]) == 0 {
                    mask |= 1 << i;
                }
            }
        }
        -20 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0 && call::<i32>(c, F_MsGetRamChrSummon, &[i.into()]) != 0 {
                    mask |= 1 << i;
                }
            }
        }
        -15 => {
            for i in 0..31i32 {
                let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.i8(ch + btl_chr::PARTICIPATION) != 0 && c.i8(ch + btl_chr::ESCAPED) == 0 && call::<i32>(c, F_MsGetRamChrMonster, &[i.into()]) == 1 {
                    mask |= 1 << i;
                }
            }
        }
        -12 | -11 | -10 | -9 | -8 | -7 | -6 => {
            let slot = (-6 - kind) as u32;
            let i = c.u8(btl + game_state::ACTIVE_PARTY + slot) as i32;
            if call::<i32>(c, F_MsBtlChrNumCheck, &[i.into()]) != 0 {
                mask = 1i32.wrapping_shl(i as u32);
            }
        }
        -16 => {
            let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
            mask = c.int(ch + btl_chr::TARGETS);
        }
        -26 => {
            let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
            mask = c.int(ch + btl_chr::COMMAND_TARGETS);
        }
        -17 => {
            let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
            let src = c.i8(ch + btl_chr::ACTION_SOURCE_ID);
            mask = 1i32.wrapping_shl(src as u32);
        }
        -18 => {
            let latest = c.u8(btl + game_state::LATEST_ACTOR) as i32;
            if call::<i32>(c, F_MsBtlChrNumCheck, &[latest.into()]) != 0 {
                mask = 1i32.wrapping_shl(latest as u32);
            }
        }
        -13 => {
            let k = id;
            if call::<i32>(c, F_MsBtlChrNumCheck, &[k.into()]) != 0 {
                mask = 1i32.wrapping_shl(k as u32);
            }
        }
        _ => {
            if call::<i32>(c, F_MsBtlChrNumCheck, &[kind.into()]) != 0 {
                mask = 1i32.wrapping_shl(kind as u32);
            }
        }
    }
    mask
}

pub fn battle_first_selected_actor(c: &mut Ctx, a: i32, b: i32, dead: i32, all: i32) -> i32 {
    let bits = ms_get_chr_bit(c, a, b, dead, all);
    for i in 0..31i32 {
        if ((bits >> i) & 1) != 0 {
            return i;
        }
    }
    -1
}

pub fn ms_set_chr_target(c: &mut Ctx, id: i32, mask: i32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_int(ch + btl_chr::TARGETS, mask);
        let mut n: i32 = 0;
        for i in 0..0x1fi32 {
            n = n.wrapping_add((mask >> i) & 1);
        }
        return n;
    }
    0
}

pub fn ms_set_target_dir(c: &mut Ctx, id: i32, mask: i32) {
    let id = id & 0xff;
    with_stack(c, 40, |c, p| {
        let (pos, tgt, dir) = (p, p + 16, p + 32);
        let mut chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        ms_get_chr_btl_pos(c, id, pos);
        let d = call::<f32>(c, F_MsGetChrBtlDir, &[id.into()]);
        c.set_float(dir, d);
        if ms_check_same_target(c, id, chr, mask) != 0 {
            let m = call::<i32>(c, F_MsEffectCheckTarget, &[mask.into()]);
            ms_get_chr_info(c, 5, m, 0, tgt);
            call::<()>(c, F_MsVectorRect2Polar, &[tgt.into(), pos.into(), dir.into(), 0u32.into(), 0u32.into()]);
        }
        let a = c.float(dir);
        let a = fadd(a, 3.1415927f32);
        let r = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), a.into()]);
        c.set_float(dir, r);
        let v = c.float(dir);
        c.set_float(chr + btl_chr::TARGET_DIRECTION, v);
        for i in 0..31i32 {
            if i != id {
                chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if ((mask >> i) & 1) != 0 {
                    ms_get_chr_btl_pos(c, i, tgt);
                    call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), tgt.into(), dir.into(), 0u32.into(), 0u32.into()]);
                } else {
                    let d = call::<f32>(c, F_MsGetChrBtlDir, &[id.into()]);
                    c.set_float(dir, d);
                }
                let a = c.float(dir);
                let a = fadd(a, 3.1415927f32);
                let r = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), a.into()]);
                c.set_float(dir, r);
                let v = c.float(dir);
                c.set_float(chr + btl_chr::TARGET_DIRECTION, v);
            }
        }
    });
}

pub fn ms_check_same_target(c: &mut Ctx, id: i32, chr: u32, mask: i32) -> i32 {
    let bit = 1i32.wrapping_shl(id as u32);
    let mut r: i32 = -1;
    if mask == bit || mask == 0 {
        r = 0;
    } else if (mask & bit) != 0 && c.u8(chr + btl_chr::CENTER_CHR_FLAG) != 0 {
        let mut n: i32 = 0;
        for i in 0..31i32 {
            if ((mask >> i) & 1) != 0 {
                n += 1;
                if n >= 3 {
                    r = 0;
                    break;
                }
            }
        }
    }
    r
}

pub fn ms_get_chr_head_pos(c: &mut Ctx, id: i32, v: u32) {
    let model = call::<u32>(c, F_MsGetChrHandle, &[id.into()]);
    if model != 0 {
        call::<()>(c, F_Ch_OptposGet, &[model.into(), 1i32.into(), v.into()]);
        let d = c.float(v + 4) as f64 - 2.0;
        c.set_float(v + 4, d as f32);
    }
}

pub fn ms_get_death_level(c: &mut Ctx, id: u8) -> u8 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(ch + btl_chr::DEATH_LEVEL);
    }
    0
}

pub fn ms_get_chr_motion_speed_normal(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let mut r: u16 = 0;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        r = c.u16(ch + btl_chr::MOTION_SPEED_NORMAL);
    }
    r as i32
}

pub fn ms_check_chr_disable_move(c: &mut Ctx, id: i32) -> i32 {
    let id = id & 0xff;
    let mut r: i32 = 0;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.u8(ch + btl_chr::DISABLE_MOVE_FLAG) != 0 || c.i8(ch + btl_chr::STONE) != 0 {
            r = 1;
        }
    }
    r
}

pub fn ms_check_chr_disable_jump(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(ch + btl_chr::DISABLE_JUMP_FLAG) as i32;
    }
    0
}

pub fn ms_get_death_pattern(c: &mut Ctx, id: u8) -> i32 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.u8(ch + btl_chr::DEATH_PATTERN) as i32;
    }
    -1
}

pub fn ms_get_chr_adjust_pos(c: &mut Ctx, id: u8) -> i8 {
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        return c.i8(ch + btl_chr::ADJUST_POS);
    }
    0
}

pub fn ms_set_chr_target_dir(c: &mut Ctx, id: i32, on: i32, f: f32) -> i32 {
    let id = id & 0xff;
    if call::<i32>(c, F_MsBtlChrNumCheck, &[id.into()]) == 0 {
        return 0;
    }
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(ch + btl_chr::TARGET_DIRECTION_FORCED, (on & 1) as u8);
    c.set_float(ch + btl_chr::FORCED_TARGET_DIRECTION, f);
    -1
}

pub fn ms_set_chr_target_dir_flag_all(c: &mut Ctx, on: i32) {
    let v = (on & 1) as u8;
    for i in 0..31i32 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        c.set_u8(ch + btl_chr::TARGET_DIRECTION_FORCED, v);
    }
}

pub fn func_001b8720(_c: &mut Ctx) {}

pub fn ms_clear_chr_motion_signal_all(c: &mut Ctx) {
    for i in 0..31i32 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        c.set_int(ch + btl_chr::MOTION_SIGNALS, 0);
    }
}

pub fn ms_command_return_chr_status_all(c: &mut Ctx, reset: i32) {
    let mut id: i32 = 0;
    loop {
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(chr + btl_chr::BODY_HIT_REQUESTS + 2, 1);
        c.set_u8(chr + btl_chr::SHADOW_REQUESTS + 2, 0xff);
        if id < 0x1f {
            if reset != 0 {
                call::<i32>(c, F_msResetHeadTarget, &[chr.into()]);
                call::<()>(c, F_MsEffectEndMotion, &[id.into(), 0i32.into()]);
                let model = c.word(chr + btl_chr::CHR);
                c.set_u8(chr + btl_chr::TARGET_DIRECTION_FORCED, 0);
                if model != 0 {
                    let norm = c.i8(chr + btl_chr::CALC_NORM) as i32;
                    call::<i32>(c, F_Ch_SetCalcNorm, &[model.into(), norm.into()]);
                    call::<()>(c, F_Ch_SetOrgMatrix, &[model.into(), 0u32.into()]);
                }
                c.set_u8(chr + btl_chr::LIMIT_BAR_FLAG_CAM, 1);
                c.set_u8(chr + btl_chr::DEFENSE_POS_ON, 0);
                c.set_u8(chr + btl_chr::FOOT_SOUND_ON, 1);
                c.set_u8(chr + btl_chr::AVOID_FLAG, 0);
                c.set_u8(chr + btl_chr::MOVE_FLAG, 0);
                c.set_u8(chr + btl_chr::F_D4, 0);
                c.set_u8(chr + btl_chr::EFFECT_MOTION_SPEED_ON, 0);
                c.set_u8(chr + btl_chr::MOTION_SPEED_NORMAL_START, 0);
                let spec = c.float(chr + btl_chr::SPECULAR);
                call::<i32>(c, F_MsSetChrSpecular, &[id.into(), spec.into(), 0x1e.into()]);
                call::<i32>(c, F_msSetChrVisibleReq, &[id.into(), 2.into(), 1.into()]);
            }
            if c.i8(chr + btl_chr::STONE) != 0 && c.i8(chr + btl_chr::F_A8F) == 0 && c.i8(g_BtlSummonExchanged) == 0 {
                let gravity = c.i8(chr + btl_chr::GRAVITY_MODE) as i32;
                if call::<i32>(c, F_MsCheckBtlPos, &[id.into(), chr.into(), gravity.into()]) != 0 {
                    call::<()>(c, F_MsStoneMove, &[id.into(), chr.into()]);
                }
            }
        }
        id += 1;
        if id >= 0x5d {
            break;
        }
    }
}

pub fn ms_set_dir_theta_mode(c: &mut Ctx, chr: u32) -> i32 {
    let state: i32 = if ((c.u16(chr + btl_chr::STATUS_FLAGS) as u32 >> BTL_ST_THREATEN) & 1) != 0 {
        2
    } else if c.u8(chr + btl_chr::GUARDED_ID) != 0xff {
        3
    } else {
        (c.i8(g_BtlSummonExchanged) != 0) as i32
    };
    c.set_u8(chr + btl_chr::BATTLE_DIRECTION_INDEX, state as u8);
    state
}

pub fn ms_change_monster_dir(c: &mut Ctx) {
    let mut i: i32 = 0x14;
    let enabled = c.i8(g_BtlSummonExchanged);
    loop {
        let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.i8(chr + btl_chr::IN_USE) != 0
            && c.i8(chr + btl_chr::ESCAPED) == 0
            && (c.word(chr + btl_chr::PARTICIPATION) & BATTLE_ACTIVE_OR_SCRIPT_MASK) != 0
            && c.i8(chr + btl_chr::DEATH) == 0
            && c.i8(chr + btl_chr::BATTLE_DIRECTION_FIXED) == 0
        {
            ms_set_dir_theta_mode(c, chr);
            c.set_u8(chr + btl_chr::DIRECTION_CHANGE_FLAG, 1);
            if enabled != 0 {
                let d = ms_calc_chr_dir(c, i, chr);
                c.set_float(chr + btl_chr::BATTLE_DIRECTIONS + 4, d);
            }
            call::<i32>(
                c,
                F_MsSetMotion,
                &[i.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()],
            );
        }
        i += 1;
        if i >= 0x1c {
            break;
        }
    }
}

game! {
    F_MsGetChrBtlPos => ms_get_chr_btl_pos(i32, u32) -> i32;
    F_MsGetChrBtlPosHeight => ms_get_chr_btl_pos_height(i32) -> f32;
    F_MsGetChrBtlPosHeight2 => ms_get_chr_btl_pos_height2(i32) -> f32;
    F_MsSetBtlChrWeight => ms_set_btl_chr_weight(i32, i32);
    F_msSetChrWeight => ms_set_chr_weight(u32, f32);
    F_MsGetChrEscapePos => ms_get_chr_escape_pos(i32, u32) -> i32;
    F_MsGetChrTargetPos => ms_get_chr_target_pos(i32, u32, u32);
    F_MsGetChrGroundPos => ms_get_chr_ground_pos(i32, u32, u32);
    F_MsGetChrCenter => ms_get_chr_center(i32, i32, u32);
    F_MsCalcChrDirAll => ms_calc_chr_dir_all();
    F_MsCalcChrDir => ms_calc_chr_dir(i32, u32) -> f32;
    F_MsGetChrInfoOne => ms_get_chr_info_one(i32, i32, i32, f32, u32) -> i32;
    F_MsGetChrInfo => ms_get_chr_info(i32, i32, i32, u32) -> i32;
    F_MsGetChrBit => ms_get_chr_bit(i32, i32, i32, i32) -> i32;
    F_Battle_FirstSelectedActor => battle_first_selected_actor(i32, i32, i32, i32) -> i32;
    F_MsSetChrTarget => ms_set_chr_target(i32, i32) -> i32;
    F_MsSetTargetDir => ms_set_target_dir(i32, i32);
    F_msCheckSameTarget => ms_check_same_target(i32, u32, i32) -> i32;
    F_MsGetChrHeadPos => ms_get_chr_head_pos(i32, u32);
    F_MsGetDeathLevel => ms_get_death_level(u8) -> u8;
    F_MsGetChrMotionSpeedNormal => ms_get_chr_motion_speed_normal(i32) -> i32;
    F_MsCheckChrDisableMove => ms_check_chr_disable_move(i32) -> i32;
    F_MsCheckChrDisableJump => ms_check_chr_disable_jump(i32) -> i32;
    F_MsGetDeathPattern => ms_get_death_pattern(u8) -> i32;
    F_MsGetChrAdjustPos => ms_get_chr_adjust_pos(u8) -> i8;
    F_MsSetChrTargetDir => ms_set_chr_target_dir(i32, i32, f32) -> i32;
    F_MsSetChrTargetDirFlagAll => ms_set_chr_target_dir_flag_all(i32);
    F_func_001B8720 => func_001b8720();
    F_MsClearChrMotionSignalAll => ms_clear_chr_motion_signal_all();
    F_MsCommandReturnChrStatusAll => ms_command_return_chr_status_all(i32);
    F_MsSetDirThetaMode => ms_set_dir_theta_mode(u32) -> i32;
    F_MsChangeMonsterDir => ms_change_monster_dir();
}
