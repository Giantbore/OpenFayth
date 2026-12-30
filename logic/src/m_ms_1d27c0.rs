//! Battle character movement: move targets, splines, turning towards a direction, motion requests and height.
use crate::prelude::*;

/// Size of one spline buffer (`SplineBuffer`), and offset of its points.
const SPLINE_BYTES: u32 = 0x210;
const SPLINE_POINTS: u32 = 0x10;

/// Offsets in `BtlChr`.
mod btl_chr {
    pub const CHR: u32 = 0x00;
    pub const ID: u32 = 0x0c;
    pub const OWNER_ID: u32 = 0x14;
    pub const DYING: u32 = 0xf6;
    pub const TARGETS: u32 = 0xa80;
    pub const MOVE_START_POS: u32 = 0x50;
    pub const MOTION_SIGNALS: u32 = 0x5c;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const MOTION_REQUEST_ON: u32 = 0x39;
    pub const SAVED_MOVE_POS: u32 = 0x80;
    pub const MOVE_TARGET_POS: u32 = 0x90;
    pub const DIRECTION_TARGET: u32 = 0xa0;
    pub const CURRENT_MOTION: u32 = 0xb0;
    pub const NEXT_DOUBLE_ATTACK_DISTANCE: u32 = 0xba;
    pub const DOUBLE_ATTACK_DISTANCE: u32 = 0xbb;
    pub const EFFECT_MOTION_SPEED_ON: u32 = 0xc4;
    pub const MOTION_SPEED_NORMAL_START: u32 = 0xc5;
    pub const ATTACK_NORMAL_FRAME: u32 = 0xcc;
    pub const DEFENSE_POS_ON: u32 = 0xd1;
    pub const FD4: u32 = 0xd4;
    pub const MOVE_MODE: u32 = 0xd5;
    pub const MOVE_TARGET_ID: u32 = 0xd6;
    pub const MOVE_TARGET_POS_SET: u32 = 0xd7;
    pub const MOVE_ATTACK: u32 = 0xd8;
    pub const MOVE_ARC: u32 = 0xd9;
    pub const DIRECTION_FIX_FLAG: u32 = 0xdb;
    pub const AVOID_FLAG: u32 = 0xe5;
    pub const MOTION_SIGNAL_COUNT: u32 = 0xe9;
    pub const FEA: u32 = 0xea;
    pub const DIRECTION_MODE: u32 = 0xeb;
    pub const FEC: u32 = 0xec;
    pub const DIRECTION_CACHED: u32 = 0xed;
    pub const DIRECTION_FRAMES_LEFT: u32 = 0xee;
    pub const DIRECTION_RAMP_FRAMES: u32 = 0xef;
    pub const DIRECTION_HOLD_FRAMES: u32 = 0xf0;
    pub const DIRECTION_TARGET_ID: u32 = 0xf1;
    pub const MOTION_PLAYING: u32 = 0xf2;
    pub const HIT_TERMINATE_FLAG: u32 = 0xf3;
    pub const LIVE_MOTION: u32 = 0xfe;
    pub const WAIT_MOTION_FLAG: u32 = 0x108;
    pub const MOVE_FRAME: u32 = 0x112;
    pub const ACCEL_FRAMES: u32 = 0x114;
    pub const CRUISE_FRAMES: u32 = 0x116;
    pub const BRAKE_FRAMES: u32 = 0x118;
    pub const MOVE_FRAMES: u32 = 0x11a;
    pub const INITIAL_SPEED: u32 = 0x11c;
    pub const MOVE_SPEED: u32 = 0x120;
    pub const MAX_SPEED: u32 = 0x124;
    pub const MOVE_ACCEL: u32 = 0x128;
    pub const HOMING_RATE: u32 = 0x12c;
    pub const MOVE_YAW: u32 = 0x130;
    pub const YAW_SPEED: u32 = 0x134;
    pub const YAW_ACCEL: u32 = 0x138;
    pub const MOVE_PITCH: u32 = 0x13c;
    pub const PITCH_SPEED: u32 = 0x140;
    pub const PITCH_ACCEL: u32 = 0x144;
    pub const TARGET_OFFSET: u32 = 0x148;
    pub const F14C: u32 = 0x14c;
    pub const F150: u32 = 0x150;
    pub const DISTANCE_MOVED: u32 = 0x160;
    pub const MOVE_DISTANCE: u32 = 0x164;
    pub const VERTICAL_ACCEL: u32 = 0x168;
    pub const EFFECT_STATE: u32 = 0xabb;
    pub const ACTION_SOURCE_ID: u32 = 0xaad;
    pub const F_AB2: u32 = 0xab2;
    pub const FIXED_DIRECTION: u32 = 0x1b4;
    pub const BATTLE_FORMATION: u32 = 0x1bc;
    pub const BATTLE_KIND: u32 = 0x1bd;
    pub const BATTLE_INDEX: u32 = 0x1be;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const HEIGHT_MODE: u32 = 0x1cc;
    pub const HEIGHT_ON: u32 = 0x1cd;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
    pub const BATTLE_HEIGHT: u32 = 0x1f4;
    pub const BATTLE_HEIGHT_OFFSET: u32 = 0x1f8;
}

/// Offsets in the battle state `btl` (`GameState`).
mod btl_state {
    pub const SUMMONER: u32 = 0x2118;
    pub const EFFECT_ACTOR: u32 = 0x2138;
    pub const EFFECT_ID: u32 = 0x2139;
}

/// Stack frame of `ms_move_chr_one`.
mod move_frame {
    pub const POS: u32 = 0;
    pub const TARGET: u32 = 16;
    pub const VEL: u32 = 32;
    pub const FADE: u32 = 48;
    pub const ANG: u32 = 64;
    pub const PITCH: u32 = 68;
    pub const OUT_OK: u32 = 72;
    pub const OUT_ANG_FLAG: u32 = 76;
    pub const SIZE: u32 = 80;
}

/// Copies one 128-bit vector (`MMI_COPY_VEC_T0`): both halves are read before they are written.
fn copy_vec(c: &mut Ctx, dst: u32, src: u32) {
    let lo = c.long(src);
    let hi = c.long(src + 8);
    c.set_long(dst, lo);
    c.set_long(dst + 8, hi);
}

/// Direction stored at the battle index of a character.
fn battle_direction(c: &Ctx, chr: u32) -> f32 {
    let index = c.i8(chr + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
    c.float(chr + btl_chr::BATTLE_DIRECTIONS + (index as u32).wrapping_mul(4))
}

pub fn ms_check_start_effect(c: &mut Ctx, id: i32, mask: i32) -> i32 {
    let mut n: i32 = 0;
    for i in 0..0x1fi32 {
        if ((mask >> i) & 1) != 0 {
            let chr = call::<u32>(c, F_MsGetChr, &[i.into()]);
            let adjusting = id != i && c.i8(chr + btl_chr::ADJUST_POS) != 0;
            if adjusting || c.i8(chr + btl_chr::DYING) != 0 {
                c.set_u8(btl + btl_state::EFFECT_ACTOR, id as u8);
                n += 1;
                c.set_u8(btl + btl_state::EFFECT_ID, 0xff);
            }
        }
    }
    n
}

pub fn ms_get_chr_target_info(c: &mut Ctx, arg0: i32, arg1: i32, arg2: u32, arg3: u32, arg4: u32) -> i32 {
    with_stack(c, 4, |c, value| {
        let chr = call::<u32>(c, F_MsGetChr, &[arg0.into()]);
        let targets = c.int(chr + btl_chr::TARGETS);
        let resource = call::<i32>(c, F_MsEffectCheckTarget, &[targets.into()]);
        let result = call::<i32>(c, F_msCheckSameTarget, &[arg0.into(), chr.into(), resource.into()]);
        call::<i32>(c, F_MsGetChrInfo, &[arg1.into(), resource.into(), 0i32.into(), arg2.into()]);
        call::<i32>(c, F_MsGetChrInfo, &[4i32.into(), resource.into(), 0i32.into(), value.into()]);
        if arg3 != 0 {
            let v = c.float(value);
            c.set_float(arg3, v);
        }
        call::<i32>(c, F_MsGetChrInfo, &[3i32.into(), resource.into(), 0i32.into(), value.into()]);
        if arg4 != 0 {
            let v = c.float(value);
            c.set_float(arg4, v);
        }
        result
    })
}

pub fn ms_move_chr_one(c: &mut Ctx, arg0: i32) {
    with_stack(c, move_frame::SIZE, |c, s| {
        let pos = s + move_frame::POS;
        let target_pos = s + move_frame::TARGET;
        let vel = s + move_frame::VEL;
        let fade = s + move_frame::FADE;
        let ang_at = s + move_frame::ANG;
        let pitch_at = s + move_frame::PITCH;
        let out_ok = s + move_frame::OUT_OK;
        let out_ang_flag = s + move_frame::OUT_ANG_FLAG;

        let chr = call::<u32>(c, F_MsGetChr, &[arg0.into()]);
        let obj = c.word(chr + btl_chr::CHR);
        if obj == 0 {
            return;
        }
        match c.u8(chr + btl_chr::MOVE_MODE) & 0x7f {
            0 => {}
            7 => {
                let cnt = c.u16(chr + btl_chr::MOVE_FRAME).wrapping_add(1);
                c.set_u16(chr + btl_chr::MOVE_FRAME, cnt);
                if cnt >= c.u16(chr + btl_chr::MOVE_FRAMES) {
                    c.set_u8(chr + btl_chr::MOVE_MODE, 0);
                    c.set_u8(chr + btl_chr::MOVE_ATTACK, 0);
                }
                if c.u16(chr + btl_chr::ACCEL_FRAMES) == 2 {
                    call::<()>(c, F_MsSetBallSpline, &[arg0.into()]);
                }
                let sp = g_BtlMoveSplineData + (c.u16(chr + btl_chr::ACCEL_FRAMES) as u32) * SPLINE_BYTES;
                let t = fdiv(c.u16(chr + btl_chr::MOVE_FRAME) as f32, c.u16(chr + btl_chr::MOVE_FRAMES) as f32);
                let count = c.int(sp);
                call::<()>(c, F_TkMtCalcSpline, &[pos.into(), (sp + SPLINE_POINTS).into(), count.into(), t.into()]);
                call::<i32>(c, F_MsSetChrPos, &[arg0.into(), pos.into()]);
                let a = c.u16(chr + btl_chr::MOVE_FRAME) as i32;
                let t = fdiv(a as f32, c.u16(chr + btl_chr::MOVE_FRAMES) as f32);
                let count = c.int(sp);
                call::<()>(c, F_TkMtCalcSplineTangent, &[pos.into(), (sp + SPLINE_POINTS).into(), count.into(), t.into()]);
                if !feq(c.float(chr + btl_chr::HOMING_RATE), 0.0) {
                    let len = call::<f32>(c, F_MsVectorLen, &[pos.into()]);
                    if !feq(len, 0.0) {
                        call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), 0u32.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
                        let f150 = c.float(chr + btl_chr::F150);
                        let ang = c.float(ang_at);
                        let near = call::<f32>(c, F_MsNearRag, &[f150.into(), ang.into()]);
                        c.set_float(ang_at, near);
                        let mut d = fsub(c.float(ang_at), c.float(chr + btl_chr::F150));
                        let flg = c.i8(chr + btl_chr::FEA);
                        if flg < 0 && flt(1.5707964f32, d) {
                            d = -d;
                        } else if flg > 0 && flt(d, -1.5707964f32) {
                            d = -d;
                        }
                        let v = fadd(c.float(chr + btl_chr::F150), fmul(d, c.float(chr + btl_chr::HOMING_RATE)));
                        c.set_float(chr + btl_chr::F150, v);
                        let dir = c.float(chr + btl_chr::F150);
                        let chr_obj = c.word(chr + btl_chr::CHR);
                        call::<()>(c, F_Ch_SetDirF, &[chr_obj.into(), dir.into()]);
                    }
                }
            }
            0x10 => {
                call::<i32>(c, F_MsGetChrPos, &[arg0.into(), pos.into()]);
                let yaw = c.float(chr + btl_chr::MOVE_YAW);
                let pitch = c.float(chr + btl_chr::MOVE_PITCH);
                let speed = c.float(chr + btl_chr::MOVE_SPEED);
                call::<()>(c, F_MsVectorPolar2Rect, &[vel.into(), 0u32.into(), yaw.into(), pitch.into(), speed.into()]);
                call::<()>(c, F_MsAddPoint, &[pos.into(), pos.into(), vel.into()]);
                call::<i32>(c, F_MsSetChrPos, &[arg0.into(), pos.into()]);
                let cnt = c.u16(chr + btl_chr::MOVE_FRAME).wrapping_add(1);
                c.set_u16(chr + btl_chr::MOVE_FRAME, cnt);
                if cnt >= c.u16(chr + btl_chr::MOVE_FRAMES) {
                    c.set_u8(chr + btl_chr::MOVE_MODE, 0);
                    c.set_u8(chr + btl_chr::MOVE_ATTACK, 0);
                }
            }
            _ => {
                let mode = c.u8(chr + btl_chr::MOVE_MODE) as i32;
                let ret = ms_get_move_target_pos(c, arg0, chr, mode, target_pos, 0);
                if arg0 == 0 {
                    copy_vec(c, g_BtlMoveTarget, target_pos);
                }
                if (c.u8(chr + btl_chr::MOVE_MODE) & 0x80) != 0 {
                    call::<i32>(c, F_MsGetChrPos, &[arg0.into(), pos.into()]);
                    call::<()>(c, F_MsVectorRect2Polar, &[target_pos.into(), pos.into(), ang_at.into(), pitch_at.into(), 0u32.into()]);
                    let accel = c.float(chr + btl_chr::MOVE_ACCEL);
                    let v = fadd(c.float(chr + btl_chr::MOVE_SPEED), accel);
                    c.set_float(chr + btl_chr::MOVE_SPEED, v);
                    if flt(c.float(chr + btl_chr::MAX_SPEED), c.float(chr + btl_chr::MOVE_SPEED)) {
                        let m = c.float(chr + btl_chr::MAX_SPEED);
                        c.set_float(chr + btl_chr::MOVE_SPEED, m);
                    }
                    let yaw_accel = c.float(chr + btl_chr::YAW_ACCEL);
                    let v = fadd(c.float(chr + btl_chr::YAW_SPEED), yaw_accel);
                    c.set_float(chr + btl_chr::YAW_SPEED, v);
                    let yaw = c.float(chr + btl_chr::MOVE_YAW);
                    let a = c.float(ang_at);
                    let near = call::<f32>(c, F_MsNearRag, &[yaw.into(), a.into()]);
                    c.set_float(ang_at, near);
                    let mut d = fsub(c.float(ang_at), c.float(chr + btl_chr::MOVE_YAW));
                    let ys = c.float(chr + btl_chr::YAW_SPEED);
                    if flt(ys, d) {
                        d = ys;
                    }
                    let ys = c.float(chr + btl_chr::YAW_SPEED);
                    if flt(d, -ys) {
                        d = -ys;
                    }
                    let cur = fadd(c.float(chr + btl_chr::MOVE_YAW), d);
                    c.set_float(chr + btl_chr::MOVE_YAW, cur);
                    let mut a0 = c.float(ang_at);
                    d = fsub(a0, cur);
                    if c.u16(chr + btl_chr::MOVE_FRAME) > c.u16(chr + btl_chr::MOVE_FRAMES) {
                        let dt = c.u16(chr + btl_chr::MOVE_FRAME) as i32 - c.u16(chr + btl_chr::MOVE_FRAMES) as i32;
                        a0 = fmul(d, dt as f32);
                        let lim4 = (c.u16(chr + btl_chr::MOVE_FRAMES) as i32).wrapping_mul(4).wrapping_add(1);
                        d = fdiv(a0, lim4 as f32);
                        d = fadd(cur, d);
                        c.set_float(chr + btl_chr::MOVE_YAW, d);
                    }
                    if c.i8(chr + btl_chr::GRAVITY_MODE) == 0 {
                        let pitch_accel = c.float(chr + btl_chr::PITCH_ACCEL);
                        let v = fadd(c.float(chr + btl_chr::PITCH_SPEED), pitch_accel);
                        c.set_float(chr + btl_chr::PITCH_SPEED, v);
                        let mp = c.float(chr + btl_chr::MOVE_PITCH);
                        let p = c.float(pitch_at);
                        let near = call::<f32>(c, F_MsNearRag, &[mp.into(), p.into()]);
                        c.set_float(pitch_at, near);
                        let mut d = fsub(c.float(pitch_at), c.float(chr + btl_chr::MOVE_PITCH));
                        let ps = c.float(chr + btl_chr::PITCH_SPEED);
                        if flt(ps, d) {
                            d = ps;
                        }
                        let ps = c.float(chr + btl_chr::PITCH_SPEED);
                        if flt(d, -ps) {
                            d = -ps;
                        }
                        let p2 = fadd(c.float(chr + btl_chr::MOVE_PITCH), d);
                        c.set_float(chr + btl_chr::MOVE_PITCH, p2);
                    }
                    let yaw = c.float(chr + btl_chr::MOVE_YAW);
                    let pitch_now = c.float(chr + btl_chr::MOVE_PITCH);
                    let speed = c.float(chr + btl_chr::MOVE_SPEED);
                    call::<()>(c, F_MsVectorPolar2Rect, &[vel.into(), 0u32.into(), yaw.into(), pitch_now.into(), speed.into()]);
                    call::<()>(c, F_MsAddPoint, &[pos.into(), pos.into(), vel.into()]);
                    if !feq(c.float(chr + btl_chr::HOMING_RATE), 0.0) {
                        let f = c.float(chr + btl_chr::F150);
                        let my = c.float(chr + btl_chr::MOVE_YAW);
                        let near = call::<f32>(c, F_MsNearRag, &[f.into(), my.into()]);
                        c.set_float(ang_at, near);
                        let mut d = fsub(c.float(ang_at), c.float(chr + btl_chr::F150));
                        let hr = c.float(chr + btl_chr::HOMING_RATE);
                        if flt(hr, d) {
                            d = hr;
                        }
                        let hr = c.float(chr + btl_chr::HOMING_RATE);
                        if flt(d, -hr) {
                            d = -hr;
                        }
                        let a0 = fadd(c.float(chr + btl_chr::F150), d);
                        c.set_float(chr + btl_chr::F150, a0);
                        let chr_obj = c.word(chr + btl_chr::CHR);
                        call::<()>(c, F_Ch_SetDirF, &[chr_obj.into(), a0.into()]);
                    }
                    let cnt = c.u16(chr + btl_chr::MOVE_FRAME).wrapping_add(1);
                    c.set_u16(chr + btl_chr::MOVE_FRAME, cnt);
                    call::<i32>(c, F_MsSetChrPos, &[arg0.into(), pos.into()]);
                    let lim = c.u16(chr + btl_chr::MOVE_FRAMES) as i32;
                    if (c.u16(chr + btl_chr::MOVE_FRAME) as i32) > lim.wrapping_mul(2) {
                        let dist = if c.i8(chr + btl_chr::GRAVITY_MODE) != 0 {
                            call::<f32>(c, F_MsPointLen2D, &[pos.into(), target_pos.into()])
                        } else {
                            call::<f32>(c, F_MsPointLen, &[pos.into(), target_pos.into()])
                        };
                        let f0 = ftoi(fdiv(dist, c.float(chr + btl_chr::MAX_SPEED)));
                        let frames = f0 | 1;
                        call::<i32>(c, F_MsSetChrDirTarget, &[arg0.into(), 8i32.into(), 0i32.into(), 0i32.into(), (frames / 4).into(), 1i32.into()]);
                        let mode = (c.u8(chr + btl_chr::MOVE_MODE) & 0x7f) as i32;
                        let target_id = c.u8(chr + btl_chr::MOVE_TARGET_ID) as i32;
                        let speed = c.float(chr + btl_chr::MOVE_SPEED);
                        let target_offset = c.float(chr + btl_chr::TARGET_OFFSET);
                        let f14c = c.float(chr + btl_chr::F14C);
                        let f152 = c.float(chr + btl_chr::F150 + 8);
                        let vertical = c.float(chr + btl_chr::VERTICAL_ACCEL);
                        ms_set_move(c, arg0, mode, target_id, speed, frames, 0, 0x20, target_offset, f14c, f152, vertical);
                    }
                } else {
                    let cnt = c.u16(chr + btl_chr::MOVE_FRAME).wrapping_add(1);
                    c.set_u16(chr + btl_chr::MOVE_FRAME, cnt);
                    let frame = c.u16(chr + btl_chr::MOVE_FRAME) as i32;
                    if ms_get_chr_move_accel_pos(c, chr, ret, frame, target_pos, pos) != 0 {
                        call::<i32>(c, F_MsSetChrPos, &[arg0.into(), pos.into()]);
                    }
                    if frame >= c.u16(chr + btl_chr::MOVE_FRAMES) as i32 {
                        c.set_u8(chr + btl_chr::MOVE_MODE, 0);
                        c.set_u8(chr + btl_chr::MOVE_ATTACK, 0);
                    }
                }
                if c.i8(chr + btl_chr::MOVE_ARC) != 0 {
                    let t_total = c.u16(chr + btl_chr::MOVE_FRAMES) as i32 as f32;
                    let tp1 = c.float(target_pos + 4);
                    let msp1 = c.float(chr + btl_chr::MOVE_START_POS + 4);
                    let va = c.float(chr + btl_chr::VERTICAL_ACCEL);
                    let v0 = fdiv(fsub(fsub(tp1, msp1), fmul(fmul(fmul(va, t_total), t_total), 0.5)), t_total);
                    let t = c.u16(chr + btl_chr::MOVE_FRAME) as i32 as f32;
                    call::<i32>(c, F_MsGetChrPos, &[arg0.into(), pos.into()]);
                    let msp1 = c.float(chr + btl_chr::MOVE_START_POS + 4);
                    let va = c.float(chr + btl_chr::VERTICAL_ACCEL);
                    let y = fadd(fadd(msp1, fmul(v0, t)), fmul(fmul(fmul(va, t), t), 0.5));
                    c.set_float(pos + 4, y);
                    call::<i32>(c, F_MsSetChrPos, &[arg0.into(), pos.into()]);
                }
            }
        }

        if c.u8(chr + btl_chr::DIRECTION_FRAMES_LEFT) != 0 {
            let ramp = c.u8(chr + btl_chr::DIRECTION_RAMP_FRAMES) as i32;
            let hold = c.u8(chr + btl_chr::DIRECTION_HOLD_FRAMES) as i32;
            c.set_u16(fade + 4, 0);
            c.set_u16(fade, 2);
            c.set_u16(fade + 6, ramp as u16);
            c.set_u16(fade + 8, hold as u16);
            c.set_u16(fade + 10, ramp as u16);
            let total = ramp.wrapping_add(ramp.wrapping_add(hold));
            c.set_u16(fade + 12, total as u16);
            let left = c.u8(chr + btl_chr::DIRECTION_FRAMES_LEFT) as i32;
            let time = (c.i16(fade + 12) as i32).wrapping_sub(left);
            c.set_u16(fade + 14, time as u16);
            let next_left = c.u8(chr + btl_chr::DIRECTION_FRAMES_LEFT).wrapping_sub(1);
            c.set_u8(chr + btl_chr::DIRECTION_FRAMES_LEFT, next_left);
            let dir = ms_get_dir_mode(c, arg0, chr, target_pos, 1, out_ok, out_ang_flag);
            c.set_float(ang_at, dir);
            let fixed = c.float(ang_at);
            c.set_float(chr + btl_chr::FIXED_DIRECTION, fixed);
            if c.int(out_ok) != 0 {
                let flag = c.int(out_ang_flag);
                let homing = c.float(chr + btl_chr::F150);
                call::<i32>(c, F_MsCameraMoveCalc, &[flag.into(), ang_at.into(), fade.into(), homing.into()]);
                let a = c.float(ang_at);
                call::<()>(c, F_Ch_SetDirF, &[obj.into(), a.into()]);
            }
        }
    });
}

/// Stack frame of `ms_get_dir_mode`: self position (16 bytes), then the angle.
pub fn ms_get_dir_mode(c: &mut Ctx, id: i32, chr: u32, pos: u32, flag: i32, out_s3: u32, out_s7: u32) -> f32 {
    with_stack(c, 32, |c, s| {
        let self_pos = s;
        let ang_at = s + 16;
        let mut pos = pos;
        c.set_float(ang_at, 0.0);
        let mut add_ang: f32 = 0.0;
        let mut r: i32 = 0;
        let mut s7: i32 = 1;

        call::<i32>(c, F_MsGetChrPos, &[id.into(), self_pos.into()]);
        let mode = c.u8(chr + btl_chr::DIRECTION_MODE);
        match mode {
            1 => {
                r = -1;
                let d = battle_direction(c, chr);
                c.set_float(ang_at, d);
            }
            6 => {
                let summoner = c.i8(g_BtlSummoner) as i32;
                let p = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
                r = -1;
                let d = battle_direction(c, p);
                c.set_float(ang_at, d);
            }
            3 => {
                call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos.into()]);
                r = -1;
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            2 | 9 => {
                if mode == 9 {
                    add_ang = 3.1415927f32;
                }
                let target_id = c.u8(chr + btl_chr::DIRECTION_TARGET_ID);
                if target_id == 0xff {
                    c.set_int(g_BtlMoveFrame, 4);
                    r = ms_get_chr_target_info(c, id, 12, pos, 0, 0);
                } else if id != target_id as i32 {
                    call::<i32>(c, F_MsGetChrPos, &[(target_id as i32).into(), pos.into()]);
                    r = -1;
                }
                if r == 0 {
                    r = -1;
                    let d = battle_direction(c, chr);
                    c.set_float(ang_at, d);
                } else {
                    call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
                }
            }
            7 => {
                c.set_int(g_BtlMoveFrame, 4);
                let actor = c.u8(g_BtlCommandActor) as i32;
                r = ms_get_chr_target_info(c, actor, 12, pos, 0, 0);
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            4 => {
                let target = c.u8(chr + btl_chr::MOVE_TARGET_ID) as i32;
                call::<i32>(c, F_MsGetChrPos, &[target.into(), pos.into()]);
                r = -1;
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            10 | 5 => {
                if mode == 10 {
                    add_ang = 3.1415927f32;
                }
                let src = c.i8(chr + btl_chr::ACTION_SOURCE_ID) as i32;
                call::<i32>(c, F_MsGetChrPos, &[src.into(), pos.into()]);
                r = -1;
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            13 => {
                call::<i32>(c, F_MsGetChrEscapePos, &[id.into(), pos.into()]);
                add_ang = 3.1415927f32;
                r = -1;
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            8 => {
                r = -1;
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            11 => {
                r = -1;
                if c.u8(chr + btl_chr::DIRECTION_CACHED) == 0 && flag != 0 {
                    c.set_u8(chr + btl_chr::DIRECTION_CACHED, 1);
                    pos = chr + btl_chr::DIRECTION_TARGET;
                    let src = c.i8(chr + btl_chr::ACTION_SOURCE_ID) as i32;
                    call::<i32>(c, F_MsGetChrPos, &[src.into(), pos.into()]);
                } else {
                    pos = chr + btl_chr::DIRECTION_TARGET;
                }
                call::<()>(c, F_MsVectorRect2Polar, &[pos.into(), self_pos.into(), ang_at.into(), 0u32.into(), 0u32.into()]);
            }
            12 => {
                let fixed = c.float(chr + btl_chr::FIXED_DIRECTION);
                c.set_float(ang_at, fixed);
                r = -1;
            }
            _ => {}
        }

        if c.u8(chr + btl_chr::FEC) != 0 {
            s7 = 0;
            let a = c.float(ang_at);
            let turned = ms_dir_turn(c, chr, a);
            c.set_float(ang_at, turned);
        }
        let a = fadd(c.float(ang_at), add_ang);
        c.set_float(ang_at, a);
        if out_s3 != 0 {
            c.set_int(out_s3, r);
        }
        if out_s7 != 0 {
            c.set_int(out_s7, s7);
        }
        c.float(ang_at)
    })
}

pub fn ms_dir_turn(c: &mut Ctx, chr: u32, angle: f32) -> f32 {
    let f150 = c.float(chr + btl_chr::F150);
    let mut angle = call::<f32>(c, F_MsNearRag, &[f150.into(), angle.into()]);
    let current = c.float(chr + btl_chr::F150);
    let delta = fsub(angle, current);
    if fle(0.0, delta) {
        if (c.float(chr + btl_chr::F150 + 4) as f64) < -2.094395160675049f64 && (delta as f64) > 2.094395160675049f64 {
            angle = fsub(fadd(current, delta), 6.2831854820251465f32);
        }
    } else if (c.float(chr + btl_chr::F150 + 4) as f64) > 2.094395160675049f64 && (delta as f64) < -2.094395160675049f64 {
        angle = fadd(fadd(current, delta), 6.2831854820251465f32);
    }
    angle
}

pub fn ms_reset_dir_move(c: &mut Ctx, chr: u32) {
    c.set_u8(chr + btl_chr::DIRECTION_FRAMES_LEFT, 0);
    c.set_u8(chr + btl_chr::DIRECTION_MODE, 0);
    c.set_u8(chr + btl_chr::FEC, 0);
}

pub fn ms_motion_speed_reset_chr(c: &mut Ctx, arg: i32) {
    let id = arg as u8;
    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    ms_motion_speed_reset(c, chr);
}

pub fn ms_motion_speed_reset(c: &mut Ctx, chr: u32) {
    c.set_u8(chr + btl_chr::MOVE_MODE, 0);
    c.set_u8(chr + btl_chr::MOVE_TARGET_POS_SET, 0);
    c.set_u8(chr + btl_chr::MOVE_ATTACK, 0);
}

/// Integrate the acceleration, cruise and braking phases up to frame.
pub fn ms_get_chr_move_accel_pos(c: &mut Ctx, chr: u32, offset: f32, frame: i32, target: u32, out: u32) -> i32 {
    with_stack(c, 32, |c, s| {
        let vec = s;
        let pos = s + 16;
        let orig_frame = frame;
        let mut frame = frame;
        let mut ret = 0;

        let id = c.u8(chr + btl_chr::ID) as i32;
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
        call::<()>(c, F_MsSubPoint, &[vec.into(), target.into(), pos.into()]);
        let dist = if c.i8(chr + btl_chr::GRAVITY_MODE) == 0 {
            call::<f32>(c, F_MsVectorLen, &[vec.into()])
        } else {
            let d = call::<f32>(c, F_MsVectorLen2D, &[vec.into()]);
            c.set_float(vec + 4, 0.0);
            d
        };
        let rem = fsub(c.float(chr + btl_chr::MOVE_DISTANCE), c.float(chr + btl_chr::DISTANCE_MOVED));
        let total_dist: f32 = if feq(rem, 0.0) {
            0.0
        } else {
            fdiv(fmul(dist, c.float(chr + btl_chr::MOVE_DISTANCE)), rem)
        };
        call::<()>(c, F_MsVectorNormal, &[vec.into(), vec.into()]);
        call::<()>(c, F_MsMulVector, &[vec.into(), total_dist.into()]);
        call::<()>(c, F_MsSubPoint, &[pos.into(), target.into(), vec.into()]);

        if !feq(total_dist, 0.0) {
            let move_dist = fsub(total_dist, offset);
            let acc = c.u16(chr + btl_chr::ACCEL_FRAMES) as i32;
            let cru = c.u16(chr + btl_chr::CRUISE_FRAMES) as i32;
            let brk = c.u16(chr + btl_chr::BRAKE_FRAMES) as i32;
            let init = c.float(chr + btl_chr::INITIAL_SPEED);
            let num = fsub(
                fmul(move_dist, 2.0),
                fmul(brk.wrapping_add(acc.wrapping_add(cru).wrapping_mul(2)) as f32, init),
            );
            let den = (acc.wrapping_add(cru.wrapping_mul(2)).wrapping_add(brk)).wrapping_mul(acc) as f32;
            let a0 = fdiv(num, den);
            let mut d: f32;
            if frame < acc {
                let f = frame as f32;
                d = fadd(fmul(init, f), fmul(fmul(fmul(a0, f), f), 0.5));
            } else {
                let mut a2 = 0.0f32;
                let s0: f32;
                let s1: f32;
                let v1: f32;
                if acc != 0 {
                    let ft0 = acc as f32;
                    s0 = fadd(fmul(init, ft0), fmul(fmul(fmul(a0, ft0), ft0), 0.5));
                    v1 = fadd(init, fmul(a0, ft0));
                    a2 = fdiv(-v1, brk as f32);
                    s1 = fmul(v1, cru as f32);
                } else if brk != 0 {
                    s0 = 0.0;
                    a2 = fdiv(
                        fmul(move_dist, 2.0),
                        (brk.wrapping_mul(cru.wrapping_mul(2).wrapping_neg()).wrapping_sub(brk.wrapping_mul(brk))) as f32,
                    );
                    v1 = fmul(-a2, brk as f32);
                    s1 = fmul(v1, cru as f32);
                } else {
                    s0 = 0.0;
                    v1 = fdiv(move_dist, cru as f32);
                    s1 = fmul(v1, cru as f32);
                }
                if frame < acc.wrapping_add(cru) {
                    frame = frame.wrapping_sub(acc);
                    d = fadd(s0, fmul(v1, frame as f32));
                } else {
                    frame = frame.wrapping_sub(acc.wrapping_add(cru));
                    let f = frame as f32;
                    d = fadd(fadd(fadd(s0, s1), fmul(v1, f)), fmul(fmul(fmul(a2, f), f), 0.5));
                }
            }
            if orig_frame >= c.u16(chr + btl_chr::MOVE_FRAMES) as i32 {
                d = move_dist;
            }
            for i in 0u32..3 {
                let v = fdiv(fmul(c.float(vec + i * 4), d), total_dist);
                c.set_float(vec + i * 4, v);
            }
            call::<()>(c, F_MsAddPoint, &[out.into(), pos.into(), vec.into()]);
            c.set_float(chr + btl_chr::DISTANCE_MOVED, d);
            c.set_float(chr + btl_chr::MOVE_DISTANCE, total_dist);
            ret = 1;
        }
        ret
    })
}

pub fn ms_set_motion(c: &mut Ctx, a: i32, b: i32, arg_c: i32, d: i32, e: i32, f: u32, g: u32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[a.into()]);
    let mut result = 0;
    if b >= 0 {
        let saved_state = c.i8(chr + btl_chr::HEIGHT_ON);
        let saved_flag = c.i8(chr + btl_chr::WAIT_MOTION_FLAG);
        let next = c.u8(chr + btl_chr::NEXT_DOUBLE_ATTACK_DISTANCE);
        c.set_u8(chr + btl_chr::DOUBLE_ATTACK_DISTANCE, next);
        c.set_u8(chr + btl_chr::HEIGHT_ON, 0);
        c.set_u8(chr + btl_chr::WAIT_MOTION_FLAG, 0);
        c.set_u8(chr + btl_chr::MOTION_SIGNAL_COUNT, 0);
        if c.u8(chr + btl_chr::FD4) != 0 {
            c.set_int(chr + btl_chr::MOTION_SIGNALS, -1);
        }
        if arg_c != 0 {
            c.set_u8(chr + btl_chr::F_AB2, d as u8);
            c.set_u8(chr + btl_chr::MOTION_PLAYING, 1);
        }
        let event = a.wrapping_add(5);
        let status: i32;
        if call::<i32>(c, F_MsGetRamChrMonster, &[a.into()]) != 0 {
            call::<()>(c, F_MsAtelRequestInit, &[]);
            if c.i8(chr + btl_chr::MOTION_REQUEST_ON) == 1 {
                call::<()>(c, F_MsAtelRequestAdd, &[3i32.into(), a.into(), 0x40i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), 4i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[3i32.into(), a.into(), 4i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), 4i32.into(), b.into()]);
            } else {
                call::<()>(c, F_MsAtelRequestAdd, &[3i32.into(), a.into(), 0x40i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), 3i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[3i32.into(), a.into(), 4i32.into(), b.into()]);
                call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), 3i32.into(), b.into()]);
            }
            status = call::<i32>(c, F_MsAtelRequestExe, &[2i32.into(), 0i32.into(), a.wrapping_add(5).into(), e.into(), f.into(), g.into()]);
        } else {
            call::<()>(c, F_MsAtelRequestInit, &[]);
            call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), event.into(), b.into()]);
            call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 1i32.into(), 3i32.into(), b.into()]);
            call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), event.into(), b.into()]);
            call::<()>(c, F_MsAtelRequestAdd, &[2i32.into(), 0i32.into(), 3i32.into(), b.into()]);
            status = call::<i32>(c, F_MsAtelRequestExe, &[2i32.into(), 0i32.into(), event.into(), e.into(), f.into(), g.into()]);
        }
        if status < 0 {
            c.set_u8(chr + btl_chr::WAIT_MOTION_FLAG, saved_flag as u8);
            c.set_u8(chr + btl_chr::HEIGHT_ON, saved_state as u8);
            if arg_c != 0 {
                c.set_u8(chr + btl_chr::F_AB2, 0);
                ms_terminate_motion(c, chr);
            }
        } else {
            result = 1;
            if arg_c == 0 {
                c.set_u8(chr + btl_chr::MOTION_PLAYING, 0);
            }
        }
    }
    result
}

pub fn ms_get_motion_num(c: &mut Ctx, arg: i32) -> i32 {
    let id = arg as u8;
    let chr = call::<u32>(c, F_MsGetChr, &[(id as i32).into()]);
    c.u8(chr + btl_chr::CURRENT_MOTION) as i32
}

pub fn ms_set_motion_return(c: &mut Ctx, id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(chr + btl_chr::EFFECT_STATE, 7);
}

pub fn ms_set_motion_attack_wait(c: &mut Ctx, id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(chr + btl_chr::EFFECT_STATE, 0xf);
}

pub fn ms_terminate_motion(c: &mut Ctx, chr: u32) {
    c.set_u8(chr + btl_chr::MOTION_PLAYING, 0);
    c.set_u8(chr + btl_chr::HIT_TERMINATE_FLAG, 0);
    c.set_u8(chr + btl_chr::LIVE_MOTION, 0);
    c.set_u8(chr + btl_chr::EFFECT_MOTION_SPEED_ON, 0);
    c.set_u8(chr + btl_chr::MOTION_SPEED_NORMAL_START, 0);
    if c.i8(chr + btl_chr::EFFECT_STATE) == 2 {
        c.set_u8(chr + btl_chr::EFFECT_STATE, 3);
    }
}

pub fn ms_get_chr_target_dist(c: &mut Ctx, id: i32, v: i32) -> f32 {
    call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 48, |c, s| {
        let position = s;
        let target = s + 16;
        let radius = s + 32;
        let mut result: f32 = 0.0;
        call::<i32>(c, F_MsGetChrPos, &[id.into(), position.into()]);
        if ms_get_chr_target_info(c, id, v, target, radius, 0) != 0 {
            call::<()>(c, F_MsSubPoint, &[position.into(), position.into(), target.into()]);
            let distance = call::<f32>(c, F_MsVectorLen, &[position.into()]);
            let r = c.float(radius);
            let w = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
            result = fsub(distance, fadd(r, w));
        }
        result
    })
}

pub fn ms_get_move_target_pos(c: &mut Ctx, arg_id: i32, chr: u32, mode: i32, arg_pos: u32, out_flag: u32) -> f32 {
    with_stack(c, 32, |c, s| {
        let tmp = s;
        let w = s + 16;
        let h = s + 20;
        let id = arg_id;
        let mut chr = chr;
        let pos = arg_pos;
        let mut ret: f32 = 0.0;
        let mut flag: i32 = 0;
        match mode & 0x7f {
            3 => {
                call::<i32>(c, F_MsGetChrEscapePos, &[id.into(), pos.into()]);
            }
            4 => {
                let summoner = c.i8(g_BtlSummoner) as i32;
                chr = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
                let formation = c.i8(chr + btl_chr::BATTLE_FORMATION) as i32;
                let kind = c.i8(chr + btl_chr::BATTLE_KIND) as i32;
                let index = c.i8(chr + btl_chr::BATTLE_INDEX) as i32;
                call::<i32>(c, F_MsBtlGetPos, &[0i32.into(), chr.into(), formation.into(), kind.into(), index.into(), pos.into()]);
            }
            18 => {
                let summoner = c.i8(btl + btl_state::SUMMONER) as i32;
                let summoner_chr = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
                call::<()>(c, F_MsGetSummonerPos, &[summoner_chr.into(), summoner.into(), 3i32.into(), pos.into()]);
            }
            5 => {
                let summoner = c.i8(g_BtlSummoner) as i32;
                chr = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
                let formation = c.i8(chr + btl_chr::BATTLE_FORMATION) as i32;
                let kind = c.i8(chr + btl_chr::BATTLE_KIND) as i32;
                let index = c.i8(chr + btl_chr::BATTLE_INDEX) as i32;
                call::<i32>(c, F_MsBtlGetPos, &[0i32.into(), chr.into(), formation.into(), (kind + 3).into(), index.into(), pos.into()]);
            }
            1 => {
                call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos.into()]);
            }
            6 => {
                call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
            }
            15 => {
                let owner = c.u8(chr + btl_chr::OWNER_ID) as i32;
                let handle = call::<u32>(c, F_MsGetChrHandle, &[owner.into()]);
                call::<()>(c, F_Ch_OptposGet, &[handle.into(), 0xei32.into(), pos.into()]);
            }
            8 => {
                let src = c.i8(chr + btl_chr::ACTION_SOURCE_ID) as i32;
                call::<i32>(c, F_MsGetChrPos, &[src.into(), pos.into()]);
            }
            9 => {
                if c.u8(chr + btl_chr::MOVE_TARGET_POS_SET) == 0 {
                    c.set_u8(chr + btl_chr::MOVE_TARGET_POS_SET, 1);
                    let src = c.i8(chr + btl_chr::ACTION_SOURCE_ID) as i32;
                    call::<i32>(c, F_MsGetChrPos, &[src.into(), (chr + btl_chr::MOVE_TARGET_POS).into()]);
                }
                if c.u8(chr + btl_chr::MOVE_MODE) == 0 {
                    call::<i32>(c, F_MsGetChrPos, &[id.into(), tmp.into()]);
                    call::<()>(c, F_MsVectorNormal2, &[pos.into(), tmp.into(), (chr + btl_chr::MOVE_TARGET_POS).into(), 10.0f32.into()]);
                    if c.u8(chr + btl_chr::DEFENSE_POS_ON) != 0 {
                        call::<()>(c, F_MsTurnMoveVector, &[id.into(), chr.into(), pos.into(), 0.7853981852531433f32.into()]);
                    }
                    call::<()>(c, F_MsAddPoint, &[pos.into(), tmp.into(), pos.into()]);
                } else {
                    call::<()>(c, F_MsVectorNormal2, &[pos.into(), (chr + btl_chr::MOVE_START_POS).into(), (chr + btl_chr::MOVE_TARGET_POS).into(), 10.0f32.into()]);
                    if c.u8(chr + btl_chr::DEFENSE_POS_ON) != 0 {
                        call::<()>(c, F_MsTurnMoveVector, &[id.into(), chr.into(), pos.into(), 0.7853981852531433f32.into()]);
                    }
                    call::<()>(c, F_MsAddPoint, &[pos.into(), (chr + btl_chr::MOVE_START_POS).into(), pos.into()]);
                }
            }
            2 => {
                ms_get_chr_target_info(c, id, 1, pos, w, h);
                let targets = c.int(chr + btl_chr::TARGETS);
                if 1i32.wrapping_shl(id as u32) != targets {
                    let cw = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
                    let py = fsub(c.float(pos + 4), fmul(c.float(h), c.float(chr + btl_chr::F150 + 8)));
                    ret = fadd(fadd(c.float(w), cw), c.float(chr + btl_chr::TARGET_OFFSET));
                    c.set_float(pos + 4, py);
                } else {
                    ret = 0.0;
                }
            }
            11 => {
                ms_get_chr_target_info(c, id, 1, pos, w, h);
                let targets = c.int(chr + btl_chr::TARGETS);
                if 1i32.wrapping_shl(id as u32) != targets {
                    ret = c.float(chr + btl_chr::TARGET_OFFSET);
                    let v = fsub(c.float(pos + 4), fmul(c.float(h), c.float(chr + btl_chr::F150 + 8)));
                    c.set_float(pos + 4, v);
                } else {
                    ret = 0.0;
                }
            }
            10 => {
                let target = c.u8(chr + btl_chr::MOVE_TARGET_ID) as i32;
                call::<i32>(c, F_MsGetChrPos, &[target.into(), pos.into()]);
                let w1 = call::<f32>(c, F_MsGetChrWidth, &[target.into()]);
                let w2 = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
                ret = fadd(fadd(w1, w2), c.float(chr + btl_chr::TARGET_OFFSET));
            }
            12 => {
                let targets = c.int(chr + btl_chr::TARGETS);
                if 1i32.wrapping_shl(id as u32) != targets {
                    let an = c.u8(chr + btl_chr::ATTACK_NORMAL_FRAME) as i32;
                    c.set_int(g_BtlMoveFrame, an.wrapping_add(1));
                    if c.i8(chr + btl_chr::MOVE_ATTACK) != 0 {
                        let g = c.int(g_BtlMoveFrame).wrapping_sub(c.u16(chr + btl_chr::MOVE_FRAME) as i32);
                        c.set_int(g_BtlMoveFrame, g);
                    }
                    ms_get_chr_target_info(c, id, 12, pos, w, h);
                    let cw = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
                    let py = fsub(c.float(pos + 4), fmul(c.float(h), c.float(chr + btl_chr::F150 + 8)));
                    ret = fadd(fadd(c.float(w), cw), c.float(chr + btl_chr::TARGET_OFFSET));
                    c.set_float(pos + 4, py);
                } else {
                    ret = 0.0;
                    ms_get_chr_target_info(c, id, 1, pos, w, h);
                    flag = -1;
                }
            }
            13 => {
                call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos.into()]);
                let ground = call::<f32>(c, F_MsGetChrGround, &[id.into()]);
                let height = call::<f32>(c, F_MsGetChrHeight, &[id.into()]);
                c.set_float(pos + 4, fsub(ground, fmul(height, 0.25f32)));
            }
            14 => {
                call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
                let ground = call::<f32>(c, F_MsGetChrGround, &[id.into()]);
                c.set_float(pos + 4, ground);
            }
            17 => {
                let tid = c.u8(chr + btl_chr::OWNER_ID) as i32;
                call::<i32>(c, F_MsGetChrPos, &[tid.into(), tmp.into()]);
                call::<i32>(c, F_MsGetChrDir, &[tid.into(), w.into()]);
                let dir = c.float(w);
                call::<()>(c, F_MsVectorPolar2Rect, &[pos.into(), 0u32.into(), dir.into(), 0.0f32.into(), 10.0f32.into()]);
                call::<()>(c, F_MsAddPoint, &[pos.into(), tmp.into(), pos.into()]);
            }
            _ => {}
        }
        if out_flag != 0 {
            c.set_int(out_flag, flag);
        }
        ret
    })
}

pub fn ms_get_move_target_dist(c: &mut Ctx, id: i32, v: i32, flag: i32) -> f32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 32, |c, s| {
        let pos1 = s;
        let pos2 = s + 16;
        let d = ms_get_move_target_pos(c, id, chr, v, pos2, 0);
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos1.into()]);
        call::<()>(c, F_MsSubPoint, &[pos1.into(), pos1.into(), pos2.into()]);
        if flag != 0 {
            c.set_float(pos1 + 4, 0.0);
        }
        let len = call::<f32>(c, F_MsVectorLen, &[pos1.into()]);
        fsub(len, d)
    })
}

pub fn ms_get_escape_dir(c: &mut Ctx, id: i32) -> f32 {
    with_stack(c, 48, |c, s| {
        let pos2 = s;
        let pos1 = s + 16;
        let dir = s + 32;
        call::<i32>(c, F_MsGetChrEscapePos, &[id.into(), pos2.into()]);
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos1.into()]);
        call::<()>(c, F_MsVectorRect2Polar, &[pos2.into(), pos1.into(), dir.into(), 0u32.into(), 0u32.into()]);
        let v = c.float(dir);
        call::<f32>(c, F_MsNearRag, &[0.0f32.into(), v.into()])
    })
}

pub fn ms_get_summon_dir(c: &mut Ctx, id: i32) -> f32 {
    let summoner = c.i8(g_BtlSummoner) as i32;
    let chr = call::<u32>(c, F_MsGetChr, &[summoner.into()]);
    let formation = c.i8(chr + btl_chr::BATTLE_FORMATION) as i32;
    let kind = c.i8(chr + btl_chr::BATTLE_KIND) as i32;
    let index = c.i8(chr + btl_chr::BATTLE_INDEX) as i32;
    with_stack(c, 48, |c, s| {
        let pos2 = s;
        let pos1 = s + 16;
        let dir = s + 32;
        call::<i32>(c, F_MsBtlGetPos, &[0i32.into(), chr.into(), formation.into(), kind.into(), index.into(), pos2.into()]);
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos1.into()]);
        call::<()>(c, F_MsVectorRect2Polar, &[pos2.into(), pos1.into(), dir.into(), 0u32.into(), 0u32.into()]);
        let v = c.float(dir);
        call::<f32>(c, F_MsNearRag, &[0.0f32.into(), v.into()])
    })
}

pub fn ms_set_move(c: &mut Ctx, id: i32, mode: i32, a2: i32, f12: f32, frames: i32, d0: i32, d1: i32, f13: f32, f14: f32, f15: f32, f16: f32) {
    with_stack(c, 32, |c, s| {
        let pos = s;
        let target = s + 16;
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let v0 = frames.wrapping_mul(d0) / 128;
        let v1 = frames.wrapping_mul(d1) / 128;
        c.set_u8(chr + btl_chr::MOVE_MODE, (mode & 0x3f) as u8);
        c.set_u8(chr + btl_chr::MOVE_TARGET_POS_SET, 0);
        c.set_u16(chr + btl_chr::MOVE_FRAME, 0);
        c.set_u16(chr + btl_chr::ACCEL_FRAMES, v0 as u16);
        c.set_u16(chr + btl_chr::BRAKE_FRAMES, v1 as u16);
        c.set_u16(chr + btl_chr::CRUISE_FRAMES, frames.wrapping_sub(v0).wrapping_sub(v1) as u16);
        if (mode & 0x40) != 0 {
            let speed = c.float(chr + btl_chr::MOVE_SPEED);
            c.set_float(chr + btl_chr::INITIAL_SPEED, speed);
        } else {
            c.set_float(chr + btl_chr::INITIAL_SPEED, f12);
        }
        c.set_u8(chr + btl_chr::MOVE_TARGET_ID, a2 as u8);
        c.set_u16(chr + btl_chr::MOVE_FRAMES, frames as u16);
        c.set_float(chr + btl_chr::TARGET_OFFSET, f13);
        c.set_float(chr + btl_chr::F14C, f14);
        c.set_float(chr + btl_chr::F150 + 8, f15);
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
        for i in 0u32..3 {
            let v = c.float(pos + i * 4);
            c.set_float(chr + btl_chr::MOVE_START_POS + i * 4, v);
        }
        if !feq(f16, 0.0) {
            c.set_float(chr + btl_chr::VERTICAL_ACCEL, f16);
            c.set_u8(chr + btl_chr::MOVE_ARC, 0xff);
        } else {
            c.set_u8(chr + btl_chr::MOVE_ARC, 0);
            c.set_float(chr + btl_chr::VERTICAL_ACCEL, 0.0);
        }
        let mm = c.u8(chr + btl_chr::MOVE_MODE) as i32;
        ms_get_move_target_pos(c, id, chr, mm, target, 0);
        call::<()>(c, F_MsSubPoint, &[pos.into(), target.into(), pos.into()]);
        let dist = if c.i8(chr + btl_chr::GRAVITY_MODE) == 0 {
            call::<f32>(c, F_MsVectorLen, &[pos.into()])
        } else {
            call::<f32>(c, F_MsVectorLen2D, &[pos.into()])
        };
        c.set_float(chr + btl_chr::MOVE_DISTANCE, dist);
        c.set_float(chr + btl_chr::DISTANCE_MOVED, 0.0);
    });
}

pub fn ms_move_spline_set(c: &mut Ctx, i: u32) {
    if i < 3 {
        c.set_int(g_BtlMoveSplineCounts + i * 4, 0);
    }
}

pub fn ms_move_spline_regist(c: &mut Ctx, idx: u32, chr_id: i32, mode: i32, pos: u32) {
    if idx < 3 {
        let cnt = c.int(g_BtlMoveSplineCounts + idx * 4);
        if cnt < 0x20 {
            c.set_int(g_BtlMoveSplineCounts + idx * 4, cnt + 1);
            let dst = (g_BtlMoveSplineData + idx * SPLINE_BYTES).wrapping_add(cnt.wrapping_add(1).wrapping_mul(16) as u32);
            if pos != 0 {
                copy_vec(c, dst, pos);
            }
            let chr = call::<u32>(c, F_MsGetChr, &[chr_id.into()]);
            ms_get_move_target_pos(c, chr_id, chr, mode, dst, 0);
        }
    }
}

pub fn ms_move_spline(c: &mut Ctx, a: i32, b: i32, frames: i32, f: f32, d: i32) {
    let mut value = f;
    if a >= 0 && a < 3 {
        let count = c.int(g_BtlMoveSplineCounts + (a as u32) * 4);
        if count > 0 {
            let base = g_BtlMoveSplineData + (a as u32) * SPLINE_BYTES;
            c.set_int(base, count);
            let chr = call::<u32>(c, F_MsGetChr, &[b.into()]);
            c.set_u8(chr + btl_chr::MOVE_MODE, 7);
            c.set_u16(chr + btl_chr::MOVE_FRAMES, frames as u16);
            c.set_u16(chr + btl_chr::ACCEL_FRAMES, a as u16);
            c.set_u8(chr + btl_chr::MOVE_TARGET_POS_SET, 0);
            c.set_u16(chr + btl_chr::MOVE_FRAME, 0);
            if c.u8(chr + btl_chr::DIRECTION_FIX_FLAG) != 0 {
                value = 0.0;
            }
            c.set_float(chr + btl_chr::HOMING_RATE, value);
            c.set_u8(chr + btl_chr::FEA, d as u8);
            call::<i32>(c, F_MsGetChrDir, &[b.into(), (chr + btl_chr::F150).into()]);
        }
    }
}

pub fn ms_move_check(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    (c.u8(chr + btl_chr::MOVE_MODE) != 0) as i32
}

pub fn ms_set_chr_height(c: &mut Ctx, id: i32) {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    match c.i8(chr + btl_chr::HEIGHT_MODE) {
        0 => {
            let ground = c.float(g_BtlGround);
            let height = call::<f32>(c, F_MsGetChrHeight, &[id.into()]);
            let offset = c.float(chr + btl_chr::BATTLE_HEIGHT_OFFSET);
            let v = fadd(fsub(ground, fmul(height, 0.5f32)), offset);
            c.set_float(chr + btl_chr::BATTLE_HEIGHT, v);
        }
        1 => {
            c.set_float(chr + btl_chr::BATTLE_HEIGHT, 0.0);
        }
        _ => {}
    }
}

pub fn ms_get_chr_predict_pos(c: &mut Ctx, id: i32, out: u32) {
    with_stack(c, 32, |c, s| {
        let tmp = s;
        let flag_at = s + 16;
        let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
        if c.u8(chr + btl_chr::AVOID_FLAG) != 0 {
            copy_vec(c, out, chr + btl_chr::SAVED_MOVE_POS);
            return;
        }
        call::<i32>(c, F_MsGetChrPos, &[id.into(), out.into()]);
        let mode = (c.u8(chr + btl_chr::MOVE_MODE) & 0x7f) as i32;
        let mut cnt = c.u16(chr + btl_chr::MOVE_FRAME) as i32;
        if mode == 7 {
            cnt = cnt.wrapping_add(c.int(g_BtlMoveFrame));
            if cnt > c.u16(chr + btl_chr::MOVE_FRAMES) as i32 {
                cnt = c.u16(chr + btl_chr::MOVE_FRAMES) as i32;
            }
            let sp = g_BtlMoveSplineData + (c.u16(chr + btl_chr::ACCEL_FRAMES) as u32) * SPLINE_BYTES;
            let t = fdiv(cnt as f32, c.u16(chr + btl_chr::MOVE_FRAMES) as f32);
            let count = c.int(sp);
            call::<()>(c, F_TkMtCalcSpline, &[tmp.into(), (sp + SPLINE_POINTS).into(), count.into(), t.into()]);
            call::<()>(c, F_MsAddPoint, &[out.into(), out.into(), tmp.into()]);
        } else if mode != 0 {
            let mode_full = c.u8(chr + btl_chr::MOVE_MODE) as i32;
            let ret = ms_get_move_target_pos(c, id, chr, mode_full, tmp, flag_at);
            if c.int(flag_at) == 0 {
                if (c.u8(chr + btl_chr::MOVE_MODE) & 0x80) != 0 {
                    let max_spd = c.float(chr + btl_chr::MAX_SPEED);
                    let mut n = c.int(g_BtlMoveFrame);
                    let mut dist: f32 = 0.0;
                    let mut spd = c.float(chr + btl_chr::MOVE_SPEED);
                    let accel = c.float(chr + btl_chr::MOVE_ACCEL);
                    if n > 0 {
                        loop {
                            spd = fadd(spd, accel);
                            if flt(max_spd, spd) {
                                spd = max_spd;
                            }
                            dist = fadd(dist, spd);
                            n = n.wrapping_sub(1);
                            if n == 0 {
                                break;
                            }
                        }
                    }
                    let d = call::<f32>(c, F_MsPointLen, &[out.into(), tmp.into()]);
                    if flt(d, dist) {
                        dist = d;
                    }
                    call::<()>(c, F_MsVectorNormal2, &[tmp.into(), tmp.into(), out.into(), dist.into()]);
                    call::<()>(c, F_MsAddPoint, &[out.into(), out.into(), tmp.into()]);
                } else {
                    let s164 = c.float(chr + btl_chr::MOVE_DISTANCE);
                    let s160 = c.float(chr + btl_chr::DISTANCE_MOVED);
                    let frame = cnt.wrapping_add(c.int(g_BtlMoveFrame));
                    ms_get_chr_move_accel_pos(c, chr, ret, frame, tmp, out);
                    c.set_float(chr + btl_chr::MOVE_DISTANCE, s164);
                    c.set_float(chr + btl_chr::DISTANCE_MOVED, s160);
                }
            }
        }
    });
}

pub fn ms_get_chr_move_frame_rest(c: &mut Ctx, id: i32) -> i32 {
    let chr = call::<u32>(c, F_MsGetChr, &[id.into()]);
    with_stack(c, 32, |c, s| {
        let pos = s;
        let tmp = s + 16;
        call::<i32>(c, F_MsGetChrPos, &[id.into(), pos.into()]);
        let k = (c.u8(chr + btl_chr::MOVE_MODE) & 0x7f) as i32;
        let mut r: i32 = 0;
        if k != 7 {
            if k != 0 {
                let mode = c.u8(chr + btl_chr::MOVE_MODE) as i32;
                ms_get_move_target_pos(c, id, chr, mode, tmp, 0);
                if (c.u8(chr + btl_chr::MOVE_MODE) & 0x80) != 0 {
                    let len = call::<f32>(c, F_MsPointLen, &[pos.into(), tmp.into()]);
                    r = ftoi(fdiv(len, c.float(chr + btl_chr::MAX_SPEED)));
                } else {
                    r = (c.u16(chr + btl_chr::MOVE_FRAMES) as i32).wrapping_sub(c.u16(chr + btl_chr::MOVE_FRAME) as i32);
                }
            }
        } else {
            r = (c.u16(chr + btl_chr::MOVE_FRAMES) as i32).wrapping_sub(c.u16(chr + btl_chr::MOVE_FRAME) as i32);
        }
        r
    })
}

pub fn ms_move_target_pos(c: &mut Ctx) -> u32 {
    let _ = &c;
    g_BtlMoveTarget
}

/// The eleven arguments of `ms_set_move` as `game!` receives them (it takes at most ten types):
/// six integers (a0-a3, t0, t1), then five floats (f12-f16).
pub struct SetMoveInts(i32, i32, i32, i32, i32, i32);
pub struct SetMoveFloats(f32, f32, f32, f32, f32);
impl Arg for SetMoveInts {
    fn take(c: &Ctx, ints: &mut usize, _: &mut usize) -> Self {
        let mut v = [0i32; 6];
        for k in 0..6 {
            *ints += 1;
            v[k] = c.u64(3 + *ints) as i32;
        }
        SetMoveInts(v[0], v[1], v[2], v[3], v[4], v[5])
    }
}
impl Arg for SetMoveFloats {
    fn take(c: &Ctx, _: &mut usize, floats: &mut usize) -> Self {
        let mut v = [0f32; 5];
        for k in 0..5 {
            *floats += 1;
            v[k] = c.f(11 + *floats);
        }
        SetMoveFloats(v[0], v[1], v[2], v[3], v[4])
    }
}
fn ms_set_move_entry(c: &mut Ctx, ints: SetMoveInts, floats: SetMoveFloats) {
    ms_set_move(c, ints.0, ints.1, ints.2, floats.0, ints.3, ints.4, ints.5, floats.1, floats.2, floats.3, floats.4);
}

game! {
    F_MsCheckStartEffect => ms_check_start_effect(i32, i32) -> i32;
    F_MsGetChrTargetInfo => ms_get_chr_target_info(i32, i32, u32, u32, u32) -> i32;
    F_MsMoveChrOne => ms_move_chr_one(i32);
    F_MsGetDirMode => ms_get_dir_mode(i32, u32, u32, i32, u32, u32) -> f32;
    F_MsDirTurn => ms_dir_turn(u32, f32) -> f32;
    F_MsResetDirMove => ms_reset_dir_move(u32);
    F_MsMotionSpeedResetChr => ms_motion_speed_reset_chr(i32);
    F_MsMotionSpeedReset => ms_motion_speed_reset(u32);
    F_MsGetChrMoveAccelPos => ms_get_chr_move_accel_pos(u32, f32, i32, u32, u32) -> i32;
    F_MsSetMotion => ms_set_motion(i32, i32, i32, i32, i32, u32, u32) -> i32;
    F_MsGetMotionNum => ms_get_motion_num(i32) -> i32;
    F_MsSetMotionReturn => ms_set_motion_return(i32);
    F_MsSetMotionAttackWait => ms_set_motion_attack_wait(i32);
    F_MsTerminateMotion => ms_terminate_motion(u32);
    F_MsGetChrTargetDist => ms_get_chr_target_dist(i32, i32) -> f32;
    F_MsGetMoveTargetPos => ms_get_move_target_pos(i32, u32, i32, u32, u32) -> f32;
    F_MsGetMoveTargetDist => ms_get_move_target_dist(i32, i32, i32) -> f32;
    F_MsGetEscapeDir => ms_get_escape_dir(i32) -> f32;
    F_MsGetSummonDir => ms_get_summon_dir(i32) -> f32;
    F_MsSetMove => ms_set_move_entry(SetMoveInts, SetMoveFloats);
    F_MsMoveSplineSet => ms_move_spline_set(u32);
    F_MsMoveSplineRegist => ms_move_spline_regist(u32, i32, i32, u32);
    F_MsMoveSpline => ms_move_spline(i32, i32, i32, f32, i32);
    F_MsMoveCheck => ms_move_check(i32) -> i32;
    F_MsSetChrHeight => ms_set_chr_height(i32);
    F_MsGetChrPredictPos => ms_get_chr_predict_pos(i32, u32);
    F_MsGetChrMoveFrameRest => ms_get_chr_move_frame_rest(i32) -> i32;
    F_MsMoveTargetPos => ms_move_target_pos() -> u32;
}
