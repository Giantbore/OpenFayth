//! Battle script natives: motions, directions, distances, scales, links, damage and weapons of the battle characters.
use crate::prelude::*;

/// Fields of BtlChr (battle character), offsets in bytes.
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const ID: u32 = 0x0c;
    pub const OWNER_ID: u32 = 0x14;
    pub const SYSTEM_MOTION_TYPE: u32 = 0x20;
    pub const MOTION_READY: u32 = 0x38;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const BIND_SCALE: u32 = 0x6c;
    pub const CURRENT_MOTION: u32 = 0xb0;
    pub const WAIT_MOTION: u32 = 0xb1;
    pub const MOTION_DISABLED: u32 = 0xb3;
    pub const DEATH_PATTERN: u32 = 0xb5;
    pub const DEFAULT_DEATH_PATTERN: u32 = 0xb6;
    pub const DOUBLE_ATTACK_DISTANCE: u32 = 0xbb;
    pub const MOTION_SPEED: u32 = 0xbc;
    pub const MOTION_SPEED_NORMAL: u32 = 0xc0;
    pub const EFFECT_MOTION_SPEED: u32 = 0xc2;
    pub const EFFECT_MOTION_SPEED_ON: u32 = 0xc4;
    pub const MOTION_SPEED_NORMAL_START: u32 = 0xc5;
    pub const SCALE_MULTIPLIER: u32 = 0xc6;
    pub const ATTACK_MOTION_TYPE: u32 = 0xc8;
    pub const RETURN_MOTION_TYPE: u32 = 0xc9;
    pub const ATTACK_RETURN_FLAG: u32 = 0xca;
    pub const ATTACK_MOTION_FRAME: u32 = 0xce;
    pub const DIRECTION_CHANGE_EFFECT: u32 = 0xdd;
    pub const MOTION_LEVEL: u32 = 0xe0;
    pub const APPEAR_INVISIBLE_FLAG: u32 = 0xe3;
    pub const AVOID_FLAG: u32 = 0xe5;
    pub const MOTION_PLAYING: u32 = 0xf2;
    pub const F4: u32 = 0xf4;
    pub const LINK_PARENT: u32 = 0xff;
    pub const LINK_COUNT: u32 = 0x100;
    pub const LINK_ELEMENT: u32 = 0x101;
    pub const DAMAGE_DIRECTION: u32 = 0x10e;
    pub const WEAK_MOTION: u32 = 0x10f;
    pub const F150: u32 = 0x150;
    pub const FLAGS: u32 = 0x16c;
    pub const ATTACK_DISTANCE: u32 = 0x17c;
    pub const CUE_MOVE_INITIAL_SPEED: u32 = 0x18c;
    pub const CUE_MOVE_ACCEL: u32 = 0x190;
    pub const CUE_MOVE_SPEED: u32 = 0x194;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTION_FIXED: u32 = 0x1d2;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
}

/// Stone counter of the battle effects, in the global `btl` (GameState).
const STONE_MOVES: u32 = btl + 0x213d;

/// C `%`: on the PS2, a division by zero leaves the dividend as remainder.
fn c_rem(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { a.wrapping_rem(b) }
}

/// `(v * 180 / pi + 360) * div / d`, in PS2 float order.
fn deg_units(v: f32, div: i32, d: f32) -> f32 {
    fdiv(fmul(fadd(fdiv(fmul(v, 180.0), 3.1415927), 360.0), div as f32), d)
}

pub fn native_7039_btl_terminate_death(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if id != 0xFF {
        call::<()>(c, F_MsDeathTerminate, &[id.into(), bc.into()]);
    }
    0
}

pub fn native_710c_btl_terminate_stone(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p);
    if id != 0xFF {
        call::<u32>(c, F_MsGetChr, &[id.into()]);
        let moves = c.i8(STONE_MOVES);
        if moves > 0 {
            c.set_u8(STONE_MOVES, (moves - 1) as u8);
        }
    }
    c.i8(STONE_MOVES) as i32
}

pub fn native_7031_btl_start_motion(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if id != 0xFF {
        c.set_u8(bc + btl_chr::MOTION_PLAYING, 1);
    }
    0
}

pub fn ms_motion_trans(c: &mut Ctx, bc: u32, v: i32) -> i32 {
    let mut r = v;
    let mut sel = c.u8(bc + btl_chr::ATTACK_MOTION_TYPE) as i32;
    let sel2 = c.u8(bc + btl_chr::RETURN_MOTION_TYPE) as i32;

    match v {
        1 => r = c.u8(bc + btl_chr::WAIT_MOTION) as i32,
        2 => {
            r = match sel {
                1 => -1,
                2 => 0xB0,
                3 => 0xB8,
                4 => 0xC0,
                5 => 0xC8,
                _ => 0x58,
            }
        }
        3 => {
            r = match sel {
                1 => 0x5C,
                2 => 0xB1,
                3 => 0xB9,
                4 => 0xC1,
                5 => 0xC9,
                _ => 0x59,
            }
        }
        12 => {
            sel = sel2;
            r = match sel {
                2 => 0xB2,
                3 => 0xBA,
                4 => 0xC2,
                5 => 0xCA,
                _ => 0x5A,
            }
        }
        4 => {
            r = match sel {
                2 => 0xB2,
                3 => 0xBA,
                4 => 0xC2,
                5 => 0xCA,
                _ => 0x5A,
            }
        }
        13 => {
            sel = sel2;
            r = match sel {
                2 => 0xB3,
                3 => 0xBB,
                4 => 0xC3,
                5 => 0xCB,
                _ => 0x5B,
            }
        }
        5 => {
            r = match sel {
                2 => 0xB3,
                3 => 0xBB,
                4 => 0xC3,
                5 => 0xCB,
                _ => 0x5B,
            }
        }
        6 => r = 0x5D,
        _ => {}
    }
    r
}

pub fn battle_script_play_motion(c: &mut Ctx, a: u32, _unused: u32, ctx: u32, flag: i32) -> i32 {
    let mut r = 1i32;
    let mut mot = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p);

    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        let w = c.word(bc + btl_chr::CHR);
        c.set_u8(bc + btl_chr::F4, 1);
        if w != 0 && c.i8(bc + btl_chr::MOTION_READY) != 0 {
            let hi = mot & 0x8000;
            mot = ms_motion_trans(c, bc, mot & !0x8000);
            if c.i8(bc + btl_chr::MOTION_DISABLED) == 0 && mot >= 0 {
                call::<()>(c, F_Ch_ResetMotion, &[w.into()]);
                let sys = c.i8(bc + btl_chr::SYSTEM_MOTION_TYPE) as i32;
                call::<()>(c, F_Ch_SetSysMotion, &[w.into(), sys.into(), mot.into()]);
                if hi != 0 {
                    call::<()>(c, F_Ch_MotionSetNextHokan, &[w.into(), 0i32.into()]);
                    call::<()>(c, F_Ch_MotionSetHokan, &[w.into(), 0i32.into()]);
                } else {
                    if (c.word(bc + btl_chr::FLAGS) & 0x80) == 0 {
                        call::<()>(c, F_Ch_MotionSetNextHokan, &[w.into(), 0i32.into()]);
                    }
                    let cur = c.u8(bc + btl_chr::CURRENT_MOTION) as i32;
                    let frame = call::<i32>(c, F_MsMotBinFrame, &[(id as i32).into(), bc.into(), mot.into(), cur.into()]);
                    call::<()>(c, F_Ch_MotionSetHokan, &[w.into(), frame.into()]);
                }
                if c.u8(bc + btl_chr::MOTION_SPEED_NORMAL_START) != 0 {
                    c.set_u8(bc + btl_chr::MOTION_SPEED_NORMAL_START, 0);
                    call::<()>(c, F_msMoveReset, &[bc.into()]);
                }
                c.set_u8(bc + btl_chr::CURRENT_MOTION, mot as u8);
                c.set_u8(bc + btl_chr::ATTACK_RETURN_FLAG, flag as u8);
                call::<i32>(c, F_MsCalcMotionSpeed, &[bc.into()]);
                r = call::<i32>(c, F_Ch_GetSeqFrame, &[w.into()]);
                if r > 0 {
                    let div = if c.u8(bc + btl_chr::EFFECT_MOTION_SPEED_ON) == 1 {
                        c.u16(bc + btl_chr::EFFECT_MOTION_SPEED) as i32
                    } else {
                        let speed = c.u16(bc + btl_chr::MOTION_SPEED) as i32;
                        let scale = c.u8(bc + btl_chr::SCALE_MULTIPLIER) as i32;
                        (speed * scale) / 8
                    };
                    if div != 0 {
                        r = (r << 8).wrapping_div(div);
                    }
                    c.set_u8(bc + btl_chr::F4, 0);
                } else {
                    r = 1;
                }
            }
        }
    }
    r
}

pub fn native_7007_btl_set_motion(c: &mut Ctx, a: u32, unused: u32, ctx: u32) -> i32 {
    battle_script_play_motion(c, a, unused, ctx, 0)
}

pub fn native_706f_btl_set_motion2(c: &mut Ctx, a: u32, unused: u32, ctx: u32) -> i32 {
    battle_script_play_motion(c, a, unused, ctx, 1)
}

pub fn native_70a3_btl_set_motion_abs(c: &mut Ctx, a: u32, unused: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let old = c.i8(bc + btl_chr::MOTION_READY);
    c.set_u8(bc + btl_chr::MOTION_READY, 1);
    battle_script_play_motion(c, a, unused, ctx, 0);
    c.set_u8(bc + btl_chr::MOTION_READY, old as u8);
    if c.i8(bc + btl_chr::F4) != 0 {
        c.set_u8(bc + btl_chr::MOTION_DISABLED, 1);
    }
    old as i32
}

pub fn ms_wait_motion_pick(c: &mut Ctx, w: u32, bc: u32, r: i32) -> i32 {
    let mut r = r;
    if call::<i32>(c, F_Ch_GetWaitMotion, &[w.into()]) as i8 != 0 {
        if c.i8(bc + btl_chr::F4) == 0 {
            r = 0;
        }
    }
    r
}

pub fn native_7008_btl_wait_motion(c: &mut Ctx, ctx: u32) -> i32 {
    let mut r = 5;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p);
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        let w = c.word(bc + btl_chr::CHR);
        if c.i8(bc + btl_chr::MOTION_DISABLED) != 0 {
            r = 0;
        } else if w != 0 {
            r = ms_wait_motion_pick(c, w, bc, 5);
        }
    }
    r
}

pub fn native_709d_btl_wait_motion_avoid(c: &mut Ctx, a: u32) -> i32 {
    let mut r = 5;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.u8(bc + btl_chr::AVOID_FLAG) != 0 {
            r = 0;
        }
    }
    r
}

pub fn native_702b_btl_check_motion(c: &mut Ctx, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p);
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        let w = c.word(bc + btl_chr::CHR);
        if w != 0 {
            if call::<i32>(c, F_Ch_GetWaitMotion, &[w.into()]) as i8 != 0 {
                return -1;
            }
        }
    }
    0
}

pub fn native_7003_btl_dir_target(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let a = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let b = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsSetChrDirTarget, &[id.into(), 2i32.into(), 0i32.into(), (-1i32).into(), b.into(), a.into()]);
    0
}

pub fn native_7006_btl_dir_basic(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.u8(bc + btl_chr::DIRECTION_CHANGE_EFFECT) != 0 {
        call::<i32>(c, F_MsSetChrDirTarget, &[id.into(), 1i32.into(), 0i32.into(), (-1i32).into(), y.into(), x.into()]);
    }
    0
}

pub fn native_7108_btl_dir_basic2(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.u8(bc + btl_chr::DIRECTION_CHANGE_EFFECT) != 0 {
        call::<i32>(c, F_MsSetChrDirTarget, &[id.into(), 1i32.into(), 1i32.into(), (-1i32).into(), y.into(), x.into()]);
    }
    0
}

pub fn native_7057_btl_dir_move(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsSetChrDirTarget, &[id.into(), z.into(), 0i32.into(), (-1i32).into(), y.into(), x.into()]);
    0
}

pub fn native_7112_btl_dir_move2(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsSetChrDirTarget, &[id.into(), z.into(), 1i32.into(), (-1i32).into(), y.into(), x.into()]);
    0
}

pub fn native_7115_btl_dir_reset_leave(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p);
    call::<()>(c, F_MsSetChrDirLeave, &[id.into()]);
    0
}

pub fn native_7023_btl_dist_target(c: &mut Ctx, arg0: u32, _arg1: u32, arg2: u32) -> i32 {
    let mut var_f20: f32 = 0.0;
    let mut var_19: i32 = 0;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[arg0.into()]);
    let temp_17 = c.u8(p) as i32;
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[arg0.into(), arg2.into()]);
    let temp_2 = call::<i32>(c, F_MsGetChrBit, &[temp_17.into(), pop.into(), 0i32.into(), 1i32.into()]);
    for var_16 in 0..31i32 {
        if ((temp_2 >> var_16) & 1) != 0 {
            var_19 += 1;
            let d = call::<f32>(c, F_MsGetChrTargetDist, &[var_16.into(), 1i32.into()]);
            var_f20 = fadd(var_f20, d);
        }
    }
    if var_19 > 0 {
        var_f20 = fdiv(var_f20, var_19 as f32);
    }
    ftoi(var_f20)
}

pub fn native_70c1_btl_dist_target2(c: &mut Ctx, arg0: u32, _arg1: u32, arg2: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[arg0.into()]);
    let temp_17 = c.u8(p) as i32;
    let pop1 = call::<i32>(c, F_AtelPopStackInteger, &[arg0.into(), arg2.into()]);
    let temp_19 = call::<i32>(c, F_MsGetChrBit, &[temp_17.into(), pop1.into(), 0i32.into(), 1i32.into()]);
    let pop2 = call::<i32>(c, F_AtelPopStackInteger, &[arg0.into(), arg2.into()]);
    let temp_17_2 = call::<i32>(c, F_MsGetChrBit, &[temp_17.into(), pop2.into(), 0i32.into(), 1i32.into()]);
    with_stack(c, 16, |c, start| {
        with_stack(c, 16, |c, end| {
            call::<i32>(c, F_MsGetChrInfo, &[1i32.into(), temp_19.into(), (-1i32).into(), start.into()]);
            call::<i32>(c, F_MsGetChrInfo, &[1i32.into(), temp_17_2.into(), (-1i32).into(), end.into()]);
            let d = call::<f32>(c, F_MsPointLen2D, &[start.into(), end.into()]);
            ftoi(d)
        })
    })
}

pub fn native_7045_btl_dist_target_frame(c: &mut Ctx, a: u32, _b: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<u32>(c, F_MsGetChr, &[id.into()]);
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), x.into(), 0i32.into(), 1i32.into()]);
    let dist = call::<f32>(c, F_MsGetChrTargetDist, &[v.into(), 12i32.into()]);
    let f = ((dist as f64) / 2.5) as f32;
    ftoi(f)
}

pub fn ms_cue_move_speed(c: &mut Ctx, bc: u32) -> f32 {
    let mut f = c.float(bc + btl_chr::CUE_MOVE_SPEED);
    if c.u8(bc + btl_chr::ID) == 0x1D {
        let owner = c.u8(bc + btl_chr::OWNER_ID);
        let ob = call::<u32>(c, F_MsGetChr, &[(owner as i32).into()]);
        if c.u8(ob + btl_chr::DOUBLE_ATTACK_DISTANCE) != 0 {
            f = fadd(f, f);
        }
    }
    f
}

pub fn native_70b0_btl_dist_target_frame2(c: &mut Ctx, a: u32, _b: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), x.into(), 0i32.into(), 1i32.into()]);
    let mut dist = call::<f32>(c, F_MsGetChrTargetDist, &[v.into(), 12i32.into()]);
    let bc = call::<u32>(c, F_MsGetChr, &[v.into()]);
    let r = call::<u32>(c, F_Battle_ChrMoveFlags, &[bc.into()]) as i32;
    let mut count = c.u8(bc + btl_chr::ATTACK_MOTION_FRAME) as i32;

    let speed = c.u16(bc + btl_chr::MOTION_SPEED) as i32;
    let speed_normal = c.u16(bc + btl_chr::MOTION_SPEED_NORMAL) as i32;
    if speed < speed_normal {
        count = count.wrapping_mul(speed).wrapping_div(speed_normal);
    }
    if (r & 3) != 0 {
        let attack_distance = c.float(bc + btl_chr::ATTACK_DISTANCE);
        dist = fsub(dist, attack_distance);
        let mut step = c.float(bc + btl_chr::CUE_MOVE_INITIAL_SPEED);
        let max_step = ms_cue_move_speed(c, bc);
        let accel = c.float(bc + btl_chr::CUE_MOVE_ACCEL);
        while flt(0.0, dist) {
            step = fadd(step, accel);
            if flt(max_step, step) {
                step = max_step;
            }
            dist = fsub(dist, step);
            count = count.wrapping_add(1);
        }
    }
    count
}

pub fn native_70b6_btl_dist_target_frame_spd(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let h = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), x.into(), 0i32.into(), 1i32.into()]);
    let d = ms_cue_move_speed(c, bc);
    let dist = call::<f32>(c, F_MsGetChrTargetDist, &[h.into(), 12i32.into()]);
    ftoi(fdiv(dist, d))
}

pub fn native_7077_btl_dist_target_frame_ball(c: &mut Ctx, a: u32, _b: u32, ctx: u32) -> i32 {
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let mut f = 0.0f32;
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(p) as i32;
    let id = call::<i32>(c, F_Battle_FirstSelectedActor, &[battle_id.into(), x.into(), 0i32.into(), 1i32.into()]);

    if id != 0xFF {
        f = call::<f32>(c, F_MsGetMoveTargetDist, &[id.into(), y.into(), 0i32.into()]);
    }
    f = ((f as f64) / 20.0 + 4.0) as f32;
    if flt(20.0, f) {
        f = 20.0;
    }
    ftoi(f)
}

pub fn native_700e_btl_set_damage(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        call::<i32>(c, F_MsSetDamage, &[id.into(), v.into(), 0i32.into()]);
    }
    0
}

pub fn native_7013_btl_chr_sp(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<()>(c, F_Ch_SetSp, &[chr.into(), f.into()]);
        }
    }
    0
}

pub fn native_701c_btl_set_motion_level(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::MOTION_LEVEL, v as u8);
    }
    0
}

pub fn native_701d_btl_get_motion_level(c: &mut Ctx, a: u32) -> i32 {
    let mut r = 0;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        r = c.i8(bc + btl_chr::MOTION_LEVEL) as i32;
    }
    r
}

pub fn native_7026_btl_set_weak(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::WEAK_MOTION, v as u8);
    }
    0
}

pub fn native_7027_btl_get_weak(c: &mut Ctx, a: u32) -> i32 {
    let mut r = 0;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        r = c.u8(bc + btl_chr::WEAK_MOTION) as i32;
    }
    r
}

pub fn native_701f_btl_chg_wait_motion(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::WAIT_MOTION, v as u8);
    }
    0
}

pub fn ms_get_dir_divide(c: &mut Ctx, from: u32, to: u32, id: i32, div: i32, full: i32) -> i32 {
    with_stack(c, 4, |c, base_p| {
        call::<i32>(c, F_MsGetChrDir, &[id.into(), base_p.into()]);
        let raw = c.float(base_p);
        let base = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), raw.into()]);
        let len = call::<f32>(c, F_MsPointLen, &[from.into(), to.into()]);
        let ang = if feq(len, 0.0) {
            0.0f32
        } else {
            with_stack(c, 4, |c, ang_p| {
                call::<()>(c, F_MsVectorRect2Polar, &[from.into(), to.into(), ang_p.into(), 0u32.into(), 0u32.into()]);
                let yaw = c.float(ang_p);
                let near = call::<f32>(c, F_MsNearRag, &[base.into(), yaw.into()]);
                fsub(near, base)
            })
        };
        if full != 0 {
            let q = ftoi(deg_units(ang, div, 360.0));
            c_rem(q, div)
        } else {
            let q = ftoi(deg_units(ang, div, 180.0));
            c_rem(q.wrapping_add(1), div.wrapping_mul(2)) / 2
        }
    })
}

pub fn ms_get_basic_divide(c: &mut Ctx, id: i32, div: i32, mode: i32) -> i32 {
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 16, |c, sp0| {
        call::<i32>(c, F_MsGetChrDir, &[id.into(), sp0.into()]);
        let raw = c.float(sp0);
        let a = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), raw.into()]);
        c.set_float(sp0, a);
        let idx = c.i8(bc + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
        let dir = c.float(bc + btl_chr::BATTLE_DIRECTIONS + (idx as u32).wrapping_mul(4));
        let b = call::<f32>(c, F_MsNearRag, &[a.into(), dir.into()]);
        let diff = fsub(b, a);
        if mode != 0 {
            let k = ftoi(deg_units(diff, div, 360.0));
            c_rem(k, div)
        } else {
            let k = ftoi(deg_units(diff, div, 180.0));
            c_rem(k.wrapping_add(1), div.wrapping_mul(2)) / 2
        }
    })
}

pub fn native_700d_btl_dir_pos(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let mut x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let mut r = 0;

    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let damage_direction = c.i8(bc + btl_chr::DAMAGE_DIRECTION);
        if damage_direction != 0 && x < 0 {
            if damage_direction < 0 {
                r = 1;
            } else {
                r = 0;
            }
        } else {
            if x < 0 {
                x = x.wrapping_neg();
            }
            r = with_stack(c, 16, |c, p1| {
                with_stack(c, 16, |c, p2| {
                    call::<i32>(c, F_MsGetChrPos, &[id.into(), p1.into()]);
                    call::<f32>(c, F_MsGetMoveTargetPos, &[id.into(), bc.into(), y.into(), p2.into(), 0u32.into()]);
                    ms_get_dir_divide(c, p2, p1, id, x, 0)
                })
            });
        }
    }
    r
}

pub fn native_708f_btl_dir_pos_basic(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    ms_get_basic_divide(c, id, v, 1)
}

pub fn native_7107_btl_dir_pos_basic2(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let idx = c.i8(bc + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
    let dir = c.float(bc + btl_chr::BATTLE_DIRECTIONS + (idx as u32).wrapping_mul(4));
    let turn = call::<f32>(c, F_MsDirTurn, &[bc.into(), dir.into()]);
    let f150 = c.float(bc + btl_chr::F150);
    let v = fmul(fdiv(fsub(turn, f150), 3.1415927), n as f32);
    ftoi(v)
}

pub fn native_7028_btl_set_scale(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_float(bc + btl_chr::SCALE_X, z);
        c.set_float(bc + btl_chr::SCALE_Y, y);
        c.set_float(bc + btl_chr::SCALE_Z, x);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<()>(c, F_Ch_SetScale, &[chr.into(), 7i32.into(), z.into(), y.into(), x.into()]);
        }
    }
    0
}

pub fn native_70bf_btl_set_bind_scale(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_float(bc + btl_chr::BIND_SCALE, f);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<()>(c, F_Ch_BindSetScale, &[chr.into(), f.into()]);
        }
    }
    0
}

pub fn native_70c0_btl_get_height(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> f32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let first = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), v.into(), 0i32.into(), 1i32.into()]);
    call::<f32>(c, F_MsGetChrBtlPosHeight, &[first.into()])
}

pub fn native_702e_btl_move_target_dist(c: &mut Ctx, a: u32, _u: u32, ctx: u32) -> f32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        return call::<f32>(c, F_MsGetMoveTargetDist, &[id.into(), v.into(), 0i32.into()]);
    }
    0.0
}

pub fn native_7059_btl_move_target_dist2d(c: &mut Ctx, a: u32, _u: u32, ctx: u32) -> f32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        return call::<f32>(c, F_MsGetMoveTargetDist, &[id.into(), v.into(), 1i32.into()]);
    }
    0.0
}

pub fn native_7032_btl_set_chr_btl_dir(c: &mut Ctx, arg0: u32, _arg1: u32, arg2: u32) -> i32 {
    let popped_angle = call::<f32>(c, F_AtelPopStackFloat, &[arg0.into(), arg2.into()]);
    let scaled = fmul(popped_angle, 3.1415927);
    let angle_rad = fdiv(scaled, 180.0);
    let dir = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), angle_rad.into()]);
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[arg0.into(), arg2.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[arg0.into()]);
    let id = c.u8(p) as i32;
    let mask = call::<i32>(c, F_MsGetChrBit, &[id.into(), pop.into(), 0i32.into(), 1i32.into()]);
    for i in 0..31i32 {
        if ((mask >> i) & 1) != 0 {
            let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
            c.set_u8(bc + btl_chr::BATTLE_DIRECTION_FIXED, 1);
            c.set_float(bc + btl_chr::BATTLE_DIRECTIONS, dir);
            c.set_float(bc + btl_chr::BATTLE_DIRECTIONS + 4, dir);
        }
    }
    0
}

pub fn native_7036_btl_set_trans(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if id != 0xFF {
        call::<i32>(c, F_MsSetChrTransparentVisible, &[id.into(), f2.into(), f1.into(), x.into(), 1i32.into()]);
    }
    0
}

pub fn native_7094_btl_set_trans_visible(c: &mut Ctx, arg0: u32, _unused1: u32, arg2: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[arg0.into()]);
    let id = c.u8(p);
    let mode = call::<i32>(c, F_AtelPopStackInteger, &[arg0.into(), arg2.into()]);
    let other = call::<f32>(c, F_AtelPopStackFloat, &[arg0.into(), arg2.into()]);
    let value = call::<f32>(c, F_AtelPopStackFloat, &[arg0.into(), arg2.into()]);
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
        let inv = c.u8(bc + btl_chr::APPEAR_INVISIBLE_FLAG) as i32;
        call::<i32>(c, F_MsSetChrTransparentVisible, &[(id as i32).into(), value.into(), other.into(), mode.into(), inv.into()]);
    }
    0
}

pub fn native_703a_btl_set_speed(c: &mut Ctx, a: u32, _u: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) as f32;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u16(bc + btl_chr::MOTION_SPEED, ftoi(v) as u16);
    }
    0
}

pub fn native_704d_btl_set_death_level(_c: &mut Ctx) -> i32 {
    0
}

pub fn native_704e_btl_set_death_pattern(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    if id != 0xFF {
        let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
        c.set_u8(bc + btl_chr::DEATH_PATTERN, v as u8);
        c.set_u8(bc + btl_chr::DEFAULT_DEATH_PATTERN, v as u8);
    }
    0
}

pub fn native_704b_btl_req_motion(c: &mut Ctx, a: u32, out: u32, ctx: u32) {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let mask = call::<i32>(c, F_MsGetChrBit, &[id.into(), pop.into(), 0i32.into(), 1i32.into()]);
    let mut r = 0;
    for i in 0..31i32 {
        if ((mask >> i) & 1) != 0 {
            let res = with_stack(c, 4, |c, res_p| {
                call::<i32>(c, F_MsSetMotion, &[i.into(), y.into(), x.into(), 0i32.into(), 1i32.into(), a.into(), res_p.into()]);
                c.int(res_p)
            });
            if res != 0 {
                r = 1;
            }
        }
    }
    c.set_int(out, r);
}

pub fn native_704b_btl_req_motion_poll(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    call::<i32>(c, F_MsGetNativePollResult, &[b.into()])
}

pub fn native_7075_btl_req_weapon_motion(c: &mut Ctx, a: u32, out: u32, ctx: u32) {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<u32>(c, F_MsGetChr, &[id.into()]);
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let mask = call::<i32>(c, F_MsGetChrBit, &[id.into(), pop.into(), 0i32.into(), 1i32.into()]);
    let mut r = 0;
    for i in 0..31i32 {
        if ((mask >> i) & 1) != 0 {
            let o = call::<u32>(c, F_MsGetWeaponSpecial, &[i.into(), 0i32.into()]);
            if o != 0 {
                let oid = c.u8(o + btl_chr::ID) as i32;
                let res = with_stack(c, 4, |c, res_p| {
                    call::<i32>(c, F_MsSetMotion, &[oid.into(), y.into(), x.into(), 0i32.into(), 1i32.into(), a.into(), res_p.into()]);
                    c.int(res_p)
                });
                if res != 0 {
                    r = 1;
                }
            }
        }
    }
    c.set_int(out, r);
}

pub fn native_7075_btl_req_weapon_motion_poll(c: &mut Ctx, _a: i32, b: u32) -> i32 {
    call::<i32>(c, F_MsGetNativePollResult, &[b.into()])
}

pub fn ms_any_chr_motion(c: &mut Ctx, mask: i32) -> i32 {
    let mut r = 0;
    for i in 0..31i32 {
        if ((mask >> i) & 1) != 0 {
            let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
            if c.i8(bc + btl_chr::MOTION_PLAYING) != 0 {
                r = 1;
            }
        }
    }
    r
}

pub fn native_704c_btl_wait_req_motion(c: &mut Ctx, ctx: u32, out: u32, arg: u32) {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let v = call::<i32>(c, F_MsGetChrBit, &[id.into(), pop.into(), 0i32.into(), 1i32.into()]);
    c.set_int(out, v);
}

pub fn native_704c_btl_wait_req_motion_poll(c: &mut Ctx, _ctx: u32, p: u32) -> i32 {
    let mut r = 5;
    let m = c.int(p);
    if ms_any_chr_motion(c, m) != 0 {
        r = 0;
    }
    r
}

pub fn native_7100_btl_check_req_motion(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let pop = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let mask = call::<i32>(c, F_MsGetChrBit, &[id.into(), pop.into(), 0i32.into(), 1i32.into()]);
    ms_any_chr_motion(c, mask)
}

pub fn native_7052_btl_chr_link(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), x0.into(), 0i32.into(), 1i32.into()]);
    let y = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), y0.into(), 0i32.into(), 1i32.into()]);
    if x >= 0 && y >= 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[x.into()]);
        c.set_u8(bc + btl_chr::LINK_ELEMENT, v as u8);
        c.set_u8(bc + btl_chr::LINK_PARENT, y as u8);
        call::<u32>(c, F_msSetChrBodyHit, &[bc.into(), 0i32.into(), 0i32.into()]);
        with_stack(c, 16, |c, pos| {
            call::<()>(c, F_MsGetChrPosFromBtlChr, &[bc.into(), pos.into()]);
            call::<i32>(c, F_MsSetChrPos, &[x.into(), pos.into()]);
        });
        let parent = call::<u32>(c, F_MsGetChr, &[y.into()]);
        let count = c.u8(parent + btl_chr::LINK_COUNT);
        c.set_u8(parent + btl_chr::LINK_COUNT, count.wrapping_add(1));
    }
    0
}

pub fn native_7054_btl_set_chr_pos_elem(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let opt = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let target0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let user0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let user = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), user0.into(), 0i32.into(), 1i32.into()]);
    let target = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), target0.into(), 0i32.into(), 1i32.into()]);
    if user >= 0 && target >= 0 {
        with_stack(c, 16, |c, pos| {
            let tb = call::<u32>(c, F_MsGetChr, &[target.into()]);
            let chr = c.word(tb + btl_chr::CHR);
            if chr != 0 {
                call::<()>(c, F_Ch_OptposGet, &[chr.into(), opt.into(), pos.into()]);
            }
            call::<()>(c, F_MsTransSpPos, &[0i32.into(), pos.into()]);
            call::<i32>(c, F_MsSetChrPosReset, &[user.into(), pos.into()]);
        });
    }
    0
}

pub fn native_7058_btl_check_motion_num(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let mut x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let h0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(p) as i32;
    let h = call::<i32>(c, F_Battle_FirstSelectedActor, &[battle_id.into(), h0.into(), 0i32.into(), 1i32.into()]);
    if h >= 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[h.into()]);
        x = ms_motion_trans(c, bc, x);
        if c.u8(bc + btl_chr::CURRENT_MOTION) as i32 == x {
            return 0;
        }
    }
    -1
}

pub fn native_706b_btl_set_model_hide(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let battle_id = c.u8(p) as i32;
    let h = call::<i32>(c, F_Battle_FirstSelectedActor, &[battle_id.into(), z.into(), 0i32.into(), 1i32.into()]);
    if h >= 0 {
        let bc = call::<u32>(c, F_MsGetChr, &[h.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if chr != 0 {
            call::<i32>(c, F_Ch_ModelSetHide, &[chr.into(), y.into(), (x & 1).into()]);
        }
    }
    0
}

pub fn native_7073_btl_attach_weapon(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsAttachWeapon, &[id.into(), v.into()])
}

pub fn native_7125_chr_attach_weapon(c: &mut Ctx, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p);
    if id == 4 {
        call::<i32>(c, F_MsAttachWeapon, &[4i32.into(), 0i32.into()]);
    }
    0
}

pub fn native_7123_chr_attach_weapon(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    call::<i32>(c, F_MsAttachWeapon, &[5i32.into(), v.into()])
}

pub fn native_7074_btl_detach_weapon(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsDetachWeapon, &[id.into(), v.into()])
}

pub fn native_707a_btl_get_calc_result(c: &mut Ctx, ctx: u32, _unused: u32, arg: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[ctx.into(), arg.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let a = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), v.into(), 0i32.into(), 1i32.into()]);
    let b = call::<i32>(c, F_Battle_FirstSelectedActor, &[a.into(), (-0x10i32).into(), 0i32.into(), 1i32.into()]);
    call::<i32>(c, F_MsGetDamageResult, &[a.into(), b.into(), 0i32.into(), 0i32.into(), 0i32.into()])
}

pub fn native_70e4_btl_get_calc_result_limit(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let h = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), y.into(), 0i32.into(), 1i32.into()]);
    let other = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), x.into(), 0i32.into(), 1i32.into()]);
    call::<i32>(c, F_MsGetDamageLimit, &[h.into(), other.into()])
}

game! {
    F_Native_7039_btlTerminateDeath => native_7039_btl_terminate_death(u32) -> i32;
    F_Native_710c_btlTerminateStone => native_710c_btl_terminate_stone(u32) -> i32;
    F_Native_7031_btlStartMotion => native_7031_btl_start_motion(u32) -> i32;
    F_ms_motion_trans => ms_motion_trans(u32, i32) -> i32;
    F_Battle_ScriptPlayMotion => battle_script_play_motion(u32, u32, u32, i32) -> i32;
    F_Native_7007_btlSetMotion => native_7007_btl_set_motion(u32, u32, u32) -> i32;
    F_Native_706f_btlSetMotion2 => native_706f_btl_set_motion2(u32, u32, u32) -> i32;
    F_Native_70a3_btlSetMotionAbs => native_70a3_btl_set_motion_abs(u32, u32, u32) -> i32;
    F_MsWaitMotionPick => ms_wait_motion_pick(u32, u32, i32) -> i32;
    F_Native_7008_btlWaitMotion => native_7008_btl_wait_motion(u32) -> i32;
    F_Native_709d_btlWaitMotion_avoid => native_709d_btl_wait_motion_avoid(u32) -> i32;
    F_Native_702b_btlCheckMotion => native_702b_btl_check_motion(u32) -> i32;
    F_Native_7003_btlDirTarget => native_7003_btl_dir_target(u32, u32, u32) -> i32;
    F_Native_7006_btlDirBasic => native_7006_btl_dir_basic(u32, u32, u32) -> i32;
    F_Native_7108_btlDirBasic2 => native_7108_btl_dir_basic2(u32, u32, u32) -> i32;
    F_Native_7057_btlDirMove => native_7057_btl_dir_move(u32, u32, u32) -> i32;
    F_Native_7112_btlDirMove2 => native_7112_btl_dir_move2(u32, u32, u32) -> i32;
    F_Native_7115_btlDirResetLeave => native_7115_btl_dir_reset_leave(u32) -> i32;
    F_Native_7023_btlDistTarget => native_7023_btl_dist_target(u32, u32, u32) -> i32;
    F_Native_70c1_btlDistTarget2 => native_70c1_btl_dist_target2(u32, u32, u32) -> i32;
    F_Native_7045_btlDistTargetFrame => native_7045_btl_dist_target_frame(u32, u32, u32) -> i32;
    F_MsCueMoveSpeed => ms_cue_move_speed(u32) -> f32;
    F_Native_70b0_btlDistTargetFrame2 => native_70b0_btl_dist_target_frame2(u32, u32, u32) -> i32;
    F_Native_70b6_btlDistTargetFrameSpd => native_70b6_btl_dist_target_frame_spd(u32, u32, u32) -> i32;
    F_Native_7077_btlDistTargetFrameBall => native_7077_btl_dist_target_frame_ball(u32, u32, u32) -> i32;
    F_Native_700e_btlSetDamage => native_700e_btl_set_damage(u32, u32, u32) -> i32;
    F_Native_7013_btlChrSp => native_7013_btl_chr_sp(u32, u32, u32) -> i32;
    F_Native_701c_btlSetMotionLevel => native_701c_btl_set_motion_level(u32, u32, u32) -> i32;
    F_Native_701d_btlGetMotionLevel => native_701d_btl_get_motion_level(u32) -> i32;
    F_Native_7026_btlSetWeak => native_7026_btl_set_weak(u32, u32, u32) -> i32;
    F_Native_7027_btlGetWeak => native_7027_btl_get_weak(u32) -> i32;
    F_Native_701f_btlChgWaitMotion => native_701f_btl_chg_wait_motion(u32, u32, u32) -> i32;
    F_MsGetDirDivide => ms_get_dir_divide(u32, u32, i32, i32, i32) -> i32;
    F_MsGetBasicDivide => ms_get_basic_divide(i32, i32, i32) -> i32;
    F_Native_700d_btlDirPos => native_700d_btl_dir_pos(u32, u32, u32) -> i32;
    F_Native_708f_btlDirPosBasic => native_708f_btl_dir_pos_basic(u32, u32, u32) -> i32;
    F_Native_7107_btlDirPosBasic2 => native_7107_btl_dir_pos_basic2(u32, u32, u32) -> i32;
    F_Native_7028_btlSetScale => native_7028_btl_set_scale(u32, u32, u32) -> i32;
    F_Native_70bf_btlSetBindScale => native_70bf_btl_set_bind_scale(u32, u32, u32) -> i32;
    F_Native_70c0_btlGetHeight => native_70c0_btl_get_height(u32, u32, u32) -> f32;
    F_Native_702e_btlMoveTargetDist => native_702e_btl_move_target_dist(u32, u32, u32) -> f32;
    F_Native_7059_btlMoveTargetDist2D => native_7059_btl_move_target_dist2d(u32, u32, u32) -> f32;
    F_Native_7032_btlSetChrBtlDir => native_7032_btl_set_chr_btl_dir(u32, u32, u32) -> i32;
    F_Native_7036_btlSetTrans => native_7036_btl_set_trans(u32, u32, u32) -> i32;
    F_Native_7094_btlSetTransVisible => native_7094_btl_set_trans_visible(u32, u32, u32) -> i32;
    F_Native_703a_btlSetSpeed => native_703a_btl_set_speed(u32, u32, u32) -> i32;
    F_Native_704d_btlSetDeathLevel => native_704d_btl_set_death_level() -> i32;
    F_Native_704e_btlSetDeathPattern => native_704e_btl_set_death_pattern(u32, u32, u32) -> i32;
    F_Native_704b_btlReqMotion => native_704b_btl_req_motion(u32, u32, u32);
    F_Native_704b_btlReqMotion_Poll => native_704b_btl_req_motion_poll(i32, u32) -> i32;
    F_Native_7075_btlReqWeaponMotion => native_7075_btl_req_weapon_motion(u32, u32, u32);
    F_Native_7075_btlReqWeaponMotion_Poll => native_7075_btl_req_weapon_motion_poll(i32, u32) -> i32;
    F_MsAnyChrMotion => ms_any_chr_motion(i32) -> i32;
    F_Native_704c_btlWaitReqMotion => native_704c_btl_wait_req_motion(u32, u32, u32);
    F_Native_704c_btlWaitReqMotion_Poll => native_704c_btl_wait_req_motion_poll(u32, u32) -> i32;
    F_Native_7100_btlCheckReqMotion => native_7100_btl_check_req_motion(u32, u32, u32) -> i32;
    F_Native_7052_btlChrLink => native_7052_btl_chr_link(u32, u32, u32) -> i32;
    F_Native_7054_btlSetChrPosElem => native_7054_btl_set_chr_pos_elem(u32, u32, u32) -> i32;
    F_Native_7058_btlCheckMotionNum => native_7058_btl_check_motion_num(u32, u32, u32) -> i32;
    F_Native_706b_btlSetModelHide => native_706b_btl_set_model_hide(u32, u32, u32) -> i32;
    F_Native_7073_btlAttachWeapon => native_7073_btl_attach_weapon(u32, u32, u32) -> i32;
    F_Native_7125_ChrAttachWeapon => native_7125_chr_attach_weapon(u32) -> i32;
    F_Native_7123_ChrAttachWeapon => native_7123_chr_attach_weapon(u32, u32, u32) -> i32;
    F_Native_7074_btlDetachWeapon => native_7074_btl_detach_weapon(u32, u32, u32) -> i32;
    F_Native_707a_btlGetCalcResult => native_707a_btl_get_calc_result(u32, u32, u32) -> i32;
    F_Native_70e4_btlGetCalcResultLimit => native_70e4_btl_get_calc_result_limit(u32, u32, u32) -> i32;
}
