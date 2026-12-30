//! Battle sound and music helpers: music start/stop/volume, character and register sound effects, ability map, and the ball throw/return spline.
use crate::prelude::*;

/// Offsets in BtlChr (absolute, from layout.txt).
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const OWNER_ID: u32 = 0x14;
    pub const SHOWN: u32 = 0x15;
    pub const OPACITY: u32 = 0x40;
    pub const MOVE_START_POS: u32 = 0x50;
    pub const FOOT_SOUND_ON: u32 = 0xcf;
    pub const MOTION_LEVEL: u32 = 0xe0;
    pub const MOVE_FRAME: u32 = 0x112;
    pub const MOVE_FRAMES: u32 = 0x11a;
    pub const TARGETS: u32 = 0xa80;
    /// params.statusTurns[BTL_HASTE]: statusTurns at 0x2c8, BTL_HASTE = 11.
    pub const STATUS_TURNS_HASTE: u32 = 0x2d3;
}

/// Offsets in the BtlChr1DFD60 view used by MsChrSeGet.
mod chr_se {
    pub const B14: u32 = 0x14;
    pub const BCF: u32 = 0xcf;
    pub const BD0: u32 = 0xd0;
    pub const BA8C: u32 = 0xa8c;
    pub const WB6C: u32 = 0xb6c;
    pub const BBEC: u32 = 0xbec;
}

/// Offsets in the game state `btl` and in SphereGridBonuses.
mod state {
    pub const B1759: u32 = 0x1759;
    pub const W175C: u32 = 0x175c;
    pub const LAST_CHR_SOUND: u32 = 0x2010;
    pub const LAST_REG_SOUND: u32 = 0x2014;
}

/// sizeof(SphereGridBonuses), commandBits at offset 0x10.
const ABILITY_SIZE: u32 = 0x1c;
const ABILITY_COMMAND_BITS: u32 = 0x10;

pub fn ms_music_sync(c: &mut Ctx, a: i32) -> i32 {
    let r;
    if call::<i32>(c, F_SndSyncMusicStandby, &[0i32.into()]) == 0 {
        let h = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
        call::<()>(c, F_SndMusicStop, &[h.into()]);
        call::<()>(c, F_SndMusicClear, &[h.into()]);
        call::<()>(c, F_SndMusicReplayPointClear, &[a.into()]);
        call::<()>(c, F_SndMusicStart, &[a.into()]);
        r = -1;
    } else {
        r = 0;
    }
    r
}

pub fn ms_music_stop(c: &mut Ctx, a: i32) -> i32 {
    call::<()>(c, F_SndMusicStop, &[a.into()]);
    call::<()>(c, F_SndMusicClear, &[a.into()]);
    0
}

pub fn ms_now_music_stop(c: &mut Ctx) {
    let h = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
    call::<()>(c, F_SndMusicStop, &[h.into()]);
    call::<()>(c, F_SndMusicClear, &[h.into()]);
}

pub fn ms_music_volume(c: &mut Ctx, a: i32, b: i32) {
    let h = call::<i32>(c, F_SndGetNowPlayMusic, &[]);
    call::<()>(c, F_SndMusicVolumeTranslate, &[h.into(), b.into(), a.into()]);
}

pub fn ms_chr_se_get(c: &mut Ctx, id: u32, idx: i32) -> u32 {
    let mut res: u32 = 0;
    let tbl: u32 = if (id as i32) < 8 {
        g_BtlChrSeTable
    } else if (id as i32) < 20 {
        g_BtlChrSeTableOther
    } else if (id as i32) < 28 {
        g_BtlChrSeTableMonster
    } else {
        g_BtlChrSeTableOther
    };

    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    let mut ok = true;
    if idx == 6 {
        if c.i8(chr + chr_se::BCF) == 0 || c.i8(chr + chr_se::BA8C) != 0 {
            ok = false;
        }
    }

    if ok && (idx as u32) < 0x21 {
        let mut v: u16 = c.u16(tbl + (idx as u32) * 2);
        let mut add: i32 = 0;

        if (v & 0x100) != 0 {
            let d = c.i8(chr + chr_se::BD0) as i32;
            add = ((d % 4) as i8) as i32;
            c.set_u8(chr + chr_se::BD0, ((d % 4) + 1) as u8);
        }
        if (v & 0x200) != 0 {
            let d = c.i8(chr + chr_se::BD0) as i32;
            add = ((d % 2) as i8) as i32;
            c.set_u8(chr + chr_se::BD0, ((d % 2) + 1) as u8);
        }
        if (v & 0x400) != 0 {
            add = (c.u8(g_BtlUnderwater) & 1) as i32;
        }
        if (v & 0x800) != 0 {
            if c.i8(g_BtlUnderwater) != 0 {
                add = 8;
            }
        }
        match v & 0xF000 {
            0x1000 => {
                v = (((v & 0xFF) as i32) + add) as u16;
                if c.u8(btl + state::B1759) != 0 && v < 10 {
                    let index = id.wrapping_mul(10).wrapping_add(v as u32);
                    res = c.word(btl + state::W175C + index.wrapping_mul(4));
                }
            }
            0x2000 => {
                v = (((v & 0xFF) as i32) + add) as u16;
                res = (v as u32) | 0x8000_0000;
            }
            _ => {
                v = (((v & 0xFF) as i32) + add) as u16;
                let b14 = c.u8(chr + chr_se::B14) as i32;
                let chr2 = call::<u32>(c, F_MsGetChr, &[b14.into()]);
                if c.u8(chr2 + chr_se::BBEC) != 0 && v < 0x20 {
                    res = c.word(chr2 + chr_se::WB6C + (v as u32) * 4);
                }
            }
        }
    }
    res
}

pub fn ms_chr_se_foot(c: &mut Ctx, arg: i32, v: i32) {
    let id = arg as u8;
    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    c.set_u8(chr + btl_chr::FOOT_SOUND_ON, v as u8);
}

pub fn ms_chr_se_play(c: &mut Ctx, id: i32, b: i32) -> i32 {
    if call::<u32>(c, F_MsGetChrTop, &[]) != 0 {
        let id = id & 0xFF;
        let r = ms_chr_se_get(c, id as u32, b);
        if r != 0 && c.word(btl + state::LAST_CHR_SOUND) != r {
            call::<i32>(c, F_MsSEP3Dregist, &[3i32.into(), id.into(), (r as i32).into(), 0i32.into(), 0i32.into()]);
            c.set_word(btl + state::LAST_CHR_SOUND, r);
            return r as i32;
        }
    }
    0
}

pub fn ms_chr_se_play2(c: &mut Ctx, id: i32, b: i32) -> u32 {
    if call::<u32>(c, F_MsGetChrTop, &[]) != 0 {
        let id = id & 0xFF;
        let r = ms_chr_se_get(c, id as u32, b);
        if r != 0 {
            call::<i32>(c, F_MsSEP3Dregist, &[3i32.into(), id.into(), (r as i32).into(), 1i32.into(), 0i32.into()]);
            return r;
        }
    }
    0
}

pub fn ms_chr_se_play_unhasted(c: &mut Ctx, arg: i32, b: i32) -> i32 {
    let id = arg as u8;
    let mut r = 0;
    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    if c.u8(chr + btl_chr::STATUS_TURNS_HASTE) == 0 {
        r = ms_chr_se_play(c, id as i32, b);
    }
    r
}

pub fn ms_chr_se_play_motion(c: &mut Ctx, id: i32, b: i32) -> i32 {
    let mut r = 0;
    if call::<u32>(c, F_MsGetChrTop, &[]) != 0 {
        let id = id & 0xFF;
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.i8(chr + btl_chr::SHOWN) != 0 && !feq(c.float(chr + btl_chr::OPACITY), 0.0) {
            r = ms_chr_se_play(c, id, b);
        }
    }
    r
}

pub fn ms_chr_se_fade(c: &mut Ctx, id: u8, unused: i32, v: i32) -> i32 {
    let h = ms_chr_se_get(c, id as u32, unused);
    if h != 0 {
        call::<i32>(c, F_MsSEP3DfadeOut, &[h.into(), v.into()]);
        return -1;
    }
    0
}

pub fn ms_reg_se_play(c: &mut Ctx, id: i32, key: u32) -> i32 {
    if key != 0 {
        let key = key | 0x8000_0000;
        let id = id as u8;
        if c.word(btl + state::LAST_REG_SOUND) != key {
            call::<i32>(c, F_MsSEP3Dregist, &[3i32.into(), (id as i32).into(), (key as i32).into(), 0i32.into(), 0i32.into()]);
            c.set_word(btl + state::LAST_REG_SOUND, key);
            return key as i32;
        }
    }
    0
}

pub fn ms_reg_se_play2(c: &mut Ctx, id: i32, v: u32) -> u32 {
    if v != 0 {
        let v = v | 0x8000_0000;
        call::<i32>(c, F_MsSEP3Dregist, &[3i32.into(), (id & 0xFF).into(), (v as i32).into(), 1i32.into(), 0i32.into()]);
        return v;
    }
    0
}

pub fn ms_reg_se_play3(c: &mut Ctx, arg: i32, key: i32) -> i32 {
    let id = arg as u8;
    let mut r = 0;
    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    if c.u8(chr + btl_chr::STATUS_TURNS_HASTE) == 0 {
        r = ms_reg_se_play(c, id as i32, key as u32);
    }
    r
}

pub fn ms_reg_se_fade(c: &mut Ctx, _a: i32, key: u32, v: i32) -> i32 {
    if key != 0 {
        call::<i32>(c, F_MsSEP3DfadeOut, &[(key | 0x8000_0000).into(), v.into()]);
        return -1;
    }
    0
}

pub fn ms_init_chr_ability_map(c: &mut Ctx) {
    for i in 0u32..8 {
        call::<()>(c, F_MsStructClear, &[(g_BtlAbilityMap + i * ABILITY_SIZE).into(), (ABILITY_SIZE as i32).into()]);
    }
}

pub fn ms_get_ability_map(_c: &mut Ctx, i: i32) -> u32 {
    if (i as u32) >= 8 {
        return 0;
    }
    g_BtlAbilityMap + (i as u32) * ABILITY_SIZE
}

pub fn ms_ability_map_set_command(c: &mut Ctx, a: i32, v: i32) {
    if (v >> 12) == 3 {
        let v = v & 0xFFF;
        let b = ms_get_ability_map(c, a);
        let at = b + ABILITY_COMMAND_BITS + ((v / 16) as u32) * 2;
        let old = c.u16(at) as i32;
        c.set_u16(at, (old | (1i32 << (v & 0xF))) as u16);
    }
}

pub fn ms_init_ball_spline(c: &mut Ctx, id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 16, |c, pos| {
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
        for i in 0u32..3 {
            let v = c.float(pos + i * 4);
            c.set_float(chr + btl_chr::MOVE_START_POS + i * 4, v);
        }
        let targets = c.int(chr + btl_chr::TARGETS);
        call::<i32>(c, F_MsGetChrInfo, &[13i32.into(), targets.into(), 16i32.into(), g_BtlBallTargetOfs.into()]);
    });
}

pub fn ms_set_ball_spline(c: &mut Ctx, id: i32) {
    with_stack(c, 64, |c, s| {
        let (pos, tmp, opt, rot) = (s, s + 16, s + 32, s + 48);
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let owner_id = c.u8(chr + btl_chr::OWNER_ID);
        let owner = call::<u32>(c, F_MsGetChr, &[(owner_id as i32).into()]);
        call::<()>(c, F_MsMoveSplineSet, &[2i32.into()]);
        let mut target: i32 = -1;
        let owner_targets = c.int(owner + btl_chr::TARGETS);
        for i in 0..31 {
            if ((owner_targets >> i) & 1) != 0 {
                target = i;
                break;
            }
        }
        let mut dmg: i32 = 0;
        if target >= 0 {
            dmg = call::<i32>(c, F_MsGetDamageResult, &[(owner_id as i32).into(), target.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
        }
        let motion = c.i8(chr + btl_chr::MOTION_LEVEL) as i32;
        let start = chr + btl_chr::MOVE_START_POS;
        match motion {
            0 | 1 => {
                if target == owner_id as i32 && motion == 0 {
                    call::<i32>(c, F_MsGetChrPos, &[target.into(), pos.into()]);
                    call::<i32>(c, F_MsGetChrDir, &[target.into(), rot.into()]);
                    let yaw = c.float(rot);
                    call::<()>(c, F_MsVectorPolar2Rect, &[tmp.into(), 0i32.into(), yaw.into(), 0.0f32.into(), 40.0f32.into()]);
                    call::<()>(c, F_MsAddPoint, &[pos.into(), pos.into(), tmp.into()]);
                    if c.i8(g_BtlUnderwater) == 0 {
                        let g = call::<f32>(c, F_MsGetChrGround, &[target.into()]);
                        c.set_float(pos + 4, g);
                    }
                } else {
                    let d = call::<f32>(c, F_MsGetMoveTargetPos, &[id.into(), chr.into(), 12i32.into(), pos.into(), 0i32.into()]);
                    call::<()>(c, F_MsAddPoint, &[pos.into(), pos.into(), g_BtlBallTargetOfs.into()]);
                    if dmg == 1 {
                        call::<()>(c, F_MsVectorNormal2, &[tmp.into(), start.into(), pos.into(), d.into()]);
                        call::<()>(c, F_MsAddPoint, &[pos.into(), pos.into(), tmp.into()]);
                        if c.i8(g_BtlUnderwater) == 0 {
                            let g = call::<f32>(c, F_MsGetChrGround, &[target.into()]);
                            c.set_float(pos + 4, g);
                        }
                    }
                }
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), start.into()]);
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), start.into()]);
                let mut t: f32 = 0.0;
                let mut dt: f32 = 1.3;
                let mut i = 0;
                while i < 7 {
                    t = fadd(t, dt);
                    call::<()>(c, F_MsMiddlePoint, &[tmp.into(), start.into(), pos.into(), t.into(), fsub(10.0, t).into()]);
                    let n = 7 - i;
                    i += 1;
                    let delta = fmul(fmul(fsub(c.float(start + 4), c.float(tmp + 4)), n as f32), 0.03125);
                    let ty = c.float(tmp + 4);
                    c.set_float(tmp + 4, fadd(ty, delta));
                    call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), tmp.into()]);
                    let x = dt as f64;
                    let d = f64::from_bits(c.long(g_MsBallThrowStepDecay));
                    dt = (x - d) as f32;
                }
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), pos.into()]);
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), pos.into()]);
            }
            2 | 3 => {
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), start.into()]);
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), start.into()]);
                let owner_chr = c.word(owner + btl_chr::CHR);
                call::<()>(c, F_Ch_OptposGet, &[owner_chr.into(), 11i32.into(), opt.into()]);
                let mut t: f32 = 0.0;
                let mut dt: f32 = 1.1;
                let mut y_off: f32 = 0.0;
                let mf = c.u16(chr + btl_chr::MOVE_FRAMES) as u32;
                let mut vy: f32 = (-((mf / 3) as i32) - 1) as f32;
                let ay: f32 = fmul(-vy, 0.25);
                let mut i = 0;
                while i < 7 {
                    t = fadd(t, dt);
                    y_off = fadd(y_off, vy);
                    i += 1;
                    call::<()>(c, F_MsMiddlePoint, &[tmp.into(), start.into(), opt.into(), t.into(), fsub(10.0, t).into()]);
                    vy = fadd(vy, ay);
                    let ty = c.float(tmp + 4);
                    c.set_float(tmp + 4, fadd(ty, y_off));
                    call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), tmp.into()]);
                    let x = dt as f64;
                    let d = f64::from_bits(c.long(g_MsBallReturnStepDecay));
                    dt = (x - d) as f32;
                }
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), opt.into()]);
                call::<()>(c, F_MsMoveSplineRegist, &[2u32.into(), 0i32.into(), 0i32.into(), opt.into()]);
                let left = c.u16(chr + btl_chr::MOVE_FRAMES) as i32 - c.u16(chr + btl_chr::MOVE_FRAME) as i32;
                if left < 8 {
                    c.set_u8(chr + btl_chr::MOTION_LEVEL, 3);
                }
            }
            _ => {}
        }
    });
}

game! {
    F_MsMusicSync => ms_music_sync(i32) -> i32;
    F_MsMusicStop => ms_music_stop(i32) -> i32;
    F_MsNowMusicStop => ms_now_music_stop();
    F_MsMusicVolume => ms_music_volume(i32, i32);
    F_MsChrSeGet => ms_chr_se_get(u32, i32) -> u32;
    F_MsChrSEfoot => ms_chr_se_foot(i32, i32);
    F_MsChrSePlay => ms_chr_se_play(i32, i32) -> i32;
    F_MsChrSePlay2 => ms_chr_se_play2(i32, i32) -> u32;
    F_MsChrSePlayUnhasted => ms_chr_se_play_unhasted(i32, i32) -> i32;
    F_MsChrSEplayMotion => ms_chr_se_play_motion(i32, i32) -> i32;
    F_MsChrSeFade => ms_chr_se_fade(u8, i32, i32) -> i32;
    F_MsRegSEplay => ms_reg_se_play(i32, u32) -> i32;
    F_MsRegSEplay2 => ms_reg_se_play2(i32, u32) -> u32;
    F_MsRegSEplay3 => ms_reg_se_play3(i32, i32) -> i32;
    F_MsRegSEfade => ms_reg_se_fade(i32, u32, i32) -> i32;
    F_MsInitChrAbilityMap => ms_init_chr_ability_map();
    F_MsGetAbilityMap => ms_get_ability_map(i32) -> u32;
    F_MsAbilityMapSetCommand => ms_ability_map_set_command(i32, i32);
    F_MsInitBallSpline => ms_init_ball_spline(i32);
    F_MsSetBallSpline => ms_set_ball_spline(i32);
}
