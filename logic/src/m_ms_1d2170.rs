//! Battle motion positioning: checks which characters may be moved, moves them, handles head targets and touch between characters.
use crate::prelude::*;

mod btl_chr {
    pub const CHR: u32 = 0x0;
    pub const ID: u32 = 0xc;
    pub const IN_USE: u32 = 0x10;
    pub const IS_SPECIAL_WEAPON: u32 = 0x12;
    pub const BODY_HIT_FLAG: u32 = 0x2d;
    pub const GRAVITY_MODE: u32 = 0x34;
    pub const MOTION_READY: u32 = 0x38;
    pub const PARTICIPATION_PACKED: u32 = 0xa88;
    pub const DEATH: u32 = 0xa8c;
    pub const STONE: u32 = 0xa8e;
    /// Read as a whole s32 at this address; the cue flags are in its upper 16 bits.
    pub const CUE_WORD: u32 = 0xaa4;
    pub const ACTION_STATE: u32 = 0xab0;
    pub const CURRENT_MOTION: u32 = 0xb0;
    pub const NEXT_MOTION: u32 = 0xb2;
    pub const DEATH_RETURN: u32 = 0xb9;
    pub const MOVE_FLAG: u32 = 0xd2;
    pub const MOVE_MODE: u32 = 0xd5;
    pub const ADJUST_POS_FLAG: u32 = 0xe6;
    pub const BLOCKED_IDLE_FRAMES: u32 = 0xe7;
    pub const IDLE_FRAMES: u32 = 0xe8;
    pub const MOTION_PLAYING: u32 = 0xf2;
    pub const HEAD_TARGET_ID: u32 = 0xf8;
    pub const HEAD_TARGET_DELAY: u32 = 0xf9;
    pub const LIVE_MOTION: u32 = 0xfe;
    pub const LINK_PARENT: u32 = 0xff;
    pub const LINK_ELEMENT: u32 = 0x101;
    pub const BATTLE_POS_TOLERANCE: u32 = 0x1b0;
    pub const ADJUST_POS: u32 = 0x1c8;
    pub const BATTLE_DIRECTION_INDEX: u32 = 0x1d1;
    pub const BATTLE_DIRECTIONS: u32 = 0x1d4;
}

mod game_state {
    pub const BATTLE_PHASE: u32 = 0x10;
    pub const CAMERA_STATE: u32 = 0x14;
    pub const COMMAND_QUEUE_COUNT: u32 = 0x1511;
    pub const TOUCH_IGNORED_CHRS: u32 = 0x2004;
    pub const EFFECT_ACTOR_ID: u32 = 0x2138;
    pub const EFFECT_ID: u32 = 0x2139;
}

pub fn ms_check_motion_pos_enable(c: &mut Ctx, bc: u32) -> i32 {
    let mut var18 = 0;
    if c.u8(bc + btl_chr::LINK_PARENT) == 0xff {
        let base = c.i8(bc + btl_chr::DEATH) != 2
            && c.i8(bc + btl_chr::STONE) == 0
            && ((c.word(bc + btl_chr::PARTICIPATION_PACKED) & 0xff00_00ff) != 0 || c.u8(bc + btl_chr::DEATH_RETURN) != 0);
        var18 = base as i32;
        if !base && (c.word(bc + btl_chr::CUE_WORD) & 0xffff_0000) != 0 {
            let id = c.u8(bc + btl_chr::ID);
            let input = call::<i32>(c, F_MsCheckInputCueExe, &[id.into()]);
            let command = if input != 0 { 0 } else { call::<i32>(c, F_MsCheckCommandCueExe, &[id.into()]) };
            if input != 0 || command != 0 {
                var18 = 1;
            }
        }
        if var18 != 0 && c.i8(bc + btl_chr::MOTION_READY) != 0 && c.u8(bc + btl_chr::LIVE_MOTION) == 0 && c.u8(bc + btl_chr::ADJUST_POS_FLAG) == 0 {
            return 1;
        }
    }
    0
}

pub fn ms_motion_pos_check_all(c: &mut Ctx) {
    for i in 0i32..31 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        ms_motion_pos_check(c, i, bc);
    }
}

pub fn ms_motion_pos_check(c: &mut Ctx, id: i32, bc: u32) {
    if ms_check_motion_pos_enable(c, bc) != 0 {
        let flag = c.i8(bc + btl_chr::GRAVITY_MODE) as i32;
        let pos = ms_check_btl_pos(c, id, bc, flag);
        c.set_u8(bc + btl_chr::ADJUST_POS, pos as u8);
    } else {
        c.set_u8(bc + btl_chr::ADJUST_POS, 0);
    }
}

pub fn ms_motion_process(c: &mut Ctx) {
    for i in 0i32..31 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        if c.word(bc + btl_chr::CHR) != 0 {
            call::<i32>(c, F_MsCalcMotionSpeed, &[bc.into()]);
        }
        let k = c.u8(bc + btl_chr::NEXT_MOTION);
        if c.i8(bc + btl_chr::MOTION_PLAYING) != 0 {
            continue;
        }
        if k != 0xff {
            c.set_u8(bc + btl_chr::NEXT_MOTION, 0xff);
            call::<i32>(c, F_MsSetMotion, &[i.into(), k.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
            continue;
        }
        if c.u8(bc + btl_chr::MOVE_FLAG) != 0 || c.u8(bc + btl_chr::MOVE_MODE) != 0 {
            continue;
        }
        let n = c.u8(bc + btl_chr::IDLE_FRAMES);
        if c.i8(bc + btl_chr::ADJUST_POS) != 0 {
            if ms_check_chr_touch(c, i, bc) == 0 {
                continue;
            }
            if n < 2 {
                let v = c.u8(bc + btl_chr::BLOCKED_IDLE_FRAMES).wrapping_add(1);
                c.set_u8(bc + btl_chr::BLOCKED_IDLE_FRAMES, v);
                if v >= 4 {
                    c.set_u8(bc + btl_chr::BLOCKED_IDLE_FRAMES, 0);
                    call::<u32>(c, F_msSetChrBodyHit, &[bc.into(), 2i32.into(), 0i32.into()]);
                }
            } else {
                c.set_u8(bc + btl_chr::BLOCKED_IDLE_FRAMES, 0);
            }
            c.set_u8(bc + btl_chr::IDLE_FRAMES, 0);
            call::<i32>(c, F_MsSetMotion, &[i.into(), 0i32.into(), 0i32.into(), 0i32.into(), 1i32.into(), 0u32.into(), 0u32.into()]);
        } else if n < 2 {
            c.set_u8(bc + btl_chr::IDLE_FRAMES, n + 1);
        }
    }
}

pub fn ms_check_chr_touch(c: &mut Ctx, id: i32, bc: u32) -> i32 {
    let mut r: i32 = -1;
    let mut check = 1;
    let ignored = c.int(btl + game_state::TOUCH_IGNORED_CHRS);
    if c.i8(bc + btl_chr::ACTION_STATE) != 0
        || (ignored.wrapping_shr(id as u32) & 1) != 0
        || (c.i8(btl + game_state::CAMERA_STATE) != 0 && c.i8(btl + game_state::COMMAND_QUEUE_COUNT) == 0)
        || c.i8(btl + game_state::BATTLE_PHASE) == 0x1b
    {
        check = 0;
    }
    if check != 0 {
        r = with_stack(c, 32, |c, p| {
            let (pos1, pos2) = (p, p + 16);
            let w1 = call::<f32>(c, F_MsGetChrWidth, &[id.into()]);
            call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), pos1.into()]);
            let mut found = -1;
            for i in 0i32..28 {
                let t = call::<u32>(c, F_MsGetChr, &[i.into()]);
                if c.word(t + btl_chr::CHR) != 0 && c.i8(t + btl_chr::BODY_HIT_FLAG) != 0 && id != i {
                    let wi = call::<f32>(c, F_MsGetChrWidth, &[i.into()]);
                    let w = fadd(wi, w1);
                    call::<i32>(c, F_MsGetChrPos, &[i.into(), pos2.into()]);
                    let d = call::<f32>(c, F_MsPointLen2D, &[pos1.into(), pos2.into()]);
                    if flt(d, w) {
                        found = 0;
                        c.set_u8(btl + game_state::EFFECT_ACTOR_ID, i as u8);
                        c.set_u8(btl + game_state::EFFECT_ID, 0xfc);
                        break;
                    }
                }
            }
            found
        });
    }
    r
}

pub fn ms_set_btl_pos_reset(c: &mut Ctx, id: i32) {
    let bc = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let idx = c.i8(bc + btl_chr::BATTLE_DIRECTION_INDEX) as i32;
    let dir = c.float(bc.wrapping_add(btl_chr::BATTLE_DIRECTIONS).wrapping_add((idx as u32).wrapping_mul(4)));
    call::<i32>(c, F_MsSetChrDirF, &[id.into(), dir.into()]);
    with_stack(c, 16, |c, v| {
        call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), v.into()]);
        call::<i32>(c, F_MsSetChrPosReset, &[id.into(), v.into()]);
    });
}

pub fn ms_move_chr(c: &mut Ctx) {
    for i in 0i32..31 {
        let bc = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let chr = c.word(bc + btl_chr::CHR);
        if c.i8(bc + btl_chr::IN_USE) != 0 || c.i8(bc + btl_chr::IS_SPECIAL_WEAPON) != 0 {
            let lp = c.u8(bc + btl_chr::LINK_PARENT);
            if chr != 0 && lp != 0xff {
                let le = c.u8(bc + btl_chr::LINK_ELEMENT);
                let parent = call::<u32>(c, F_MsGetChr, &[lp.into()]);
                let target = c.word(parent + btl_chr::CHR);
                call::<()>(c, F_Ch_BindToElem, &[chr.into(), target.into(), le.into()]);
            }
            call::<()>(c, F_MsMoveChrOne, &[i.into()]);
        }
        let delay = c.u8(bc + btl_chr::HEAD_TARGET_DELAY);
        if delay != 0 {
            let nd = delay.wrapping_sub(1);
            c.set_u8(bc + btl_chr::HEAD_TARGET_DELAY, nd);
            if nd == 0 {
                let k = c.u8(bc + btl_chr::HEAD_TARGET_ID);
                if k == 0xff {
                    call::<()>(c, F_Ch_NeckSetEnable, &[chr.into(), 0i32.into()]);
                } else {
                    let kc = call::<u32>(c, F_MsGetChr, &[k.into()]);
                    let d = c.word(kc + btl_chr::CHR);
                    if chr != 0 && d != 0 && ms_check_neck_motion(c, bc) != 0 {
                        call::<()>(c, F_Ch_NeckSetTarget, &[chr.into(), d.into()]);
                    }
                }
            }
        }
    }
}

pub fn ms_check_neck_motion(c: &mut Ctx, bc: u32) -> i32 {
    let t = c.u8(bc + btl_chr::CURRENT_MOTION);
    if (t >= 0x20 && t < 0x25) || (t >= 0x48 && t < 0x4d) {
        0
    } else {
        -1
    }
}

pub fn ms_check_btl_pos(c: &mut Ctx, id: i32, bc: u32, flag: i32) -> i32 {
    with_stack(c, 24, |c, p| {
        let q = p + 12;
        call::<i32>(c, F_MsGetChrPos, &[id.into(), p.into()]);
        call::<i32>(c, F_MsGetChrBtlPos, &[id.into(), q.into()]);
        let d = if flag != 0 {
            call::<f32>(c, F_MsPointLen2D, &[p.into(), q.into()])
        } else {
            call::<f32>(c, F_MsPointLen, &[p.into(), q.into()])
        };
        let tolerance = c.float(bc + btl_chr::BATTLE_POS_TOLERANCE);
        if flt(d, tolerance) { 0 } else { 1 }
    })
}

game! {
    F_MsCheckMotionPosEnable => ms_check_motion_pos_enable(u32) -> i32;
    F_MsMotionPosCheckAll => ms_motion_pos_check_all();
    F_MsMotionPosCheck => ms_motion_pos_check(i32, u32);
    F_MsMotionProcess => ms_motion_process();
    F_MsCheckChrTouch => ms_check_chr_touch(i32, u32) -> i32;
    F_MsSetBtlPosReset => ms_set_btl_pos_reset(i32);
    F_MsMoveChr => ms_move_chr();
    F_MsCheckNeckMotion => ms_check_neck_motion(u32) -> i32;
    F_MsCheckBtlPos => ms_check_btl_pos(i32, u32, i32) -> i32;
}
