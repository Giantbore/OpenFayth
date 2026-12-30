//! Player and camera-control state of the field: pad sticks and buttons, player speeds and direction, exec frames.
use crate::prelude::*;

const D_003038E0: u32 = 0x003038E0;
const D_003038E8: u32 = 0x003038E8;
const F_FUNC_2031678: u32 = 0x02031678;
const PI: f32 = 3.141592;

pub fn sg_set_player(c: &mut Ctx, v: u32) {
    c.set_word(g_SgPlayerChr, v);
    c.set_int(g_SgPlayerInputUp, 0);
    c.set_int(g_SgPlayerInputDown, 0);
    c.set_int(g_SgPlayerInputRight, 0);
    c.set_int(g_SgPlayerInputLeft, 0);
}

pub fn sg_get_player(c: &mut Ctx) -> u32 {
    c.word(g_SgPlayerChr)
}

pub fn sg_get_player_pos(c: &mut Ctx, out: u32) -> i32 {
    let chr = c.word(g_SgPlayerChr);
    if chr == 0 {
        return 1;
    }
    with_stack(c, 12, |c, p| {
        call::<()>(c, F_Ch_GetPos, &[chr.into(), p.into(), (p + 4).into(), (p + 8).into()]);
        let (x, y, z) = (c.float(p), c.float(p + 4), c.float(p + 8));
        c.set_float(out, x);
        c.set_float(out + 4, y);
        c.set_float(out + 8, z);
    });
    0
}

pub fn func_00115f10(c: &mut Ctx) {
    let v = c.int(D_003038E0).wrapping_add(1) & 1;
    c.set_int(D_003038E0, v);
}

pub fn func_00115f28(c: &mut Ctx) -> i32 {
    c.int(D_003038E0)
}

pub fn sg_set_player_camera_follow_bit0(c: &mut Ctx, v: i32) {
    let f = c.i8(g_SgPlayerCameraFollowFlags) as i32;
    c.set_u8(g_SgPlayerCameraFollowFlags, ((f & !1) | (v != 0) as i32) as u8);
}

pub fn sg_get_player_camera_follow_bit0(c: &mut Ctx) -> i32 {
    (c.i8(g_SgPlayerCameraFollowFlags) as i32) & 1
}

pub fn sg_set_player_camera_follow_bit1(c: &mut Ctx, v: i32) {
    let f = c.i8(g_SgPlayerCameraFollowFlags) as i32;
    let bit = if v != 0 { 2 } else { 0 };
    c.set_u8(g_SgPlayerCameraFollowFlags, ((f & !2) | bit) as u8);
}

pub fn sg_get_player_camera_follow_bit1(c: &mut Ctx) -> i32 {
    ((c.u8(g_SgPlayerCameraFollowFlags) >> 1) & 1) as i32
}

pub fn func_00115fb0(c: &mut Ctx) {
    let v = c.int(D_003038E8).wrapping_add(1) & 1;
    c.set_int(D_003038E8, v);
    if c.i8(ffx_debugmode) != 0 {
        if c.int(D_003038E8) != 0 {
            call::<()>(c, F_FUNC_2031678, &[0.into()]);
        } else {
            call::<()>(c, F_FUNC_2031678, &[1.into()]);
        }
    }
}

pub fn sg_get_lr_button_mode(c: &mut Ctx) -> i8 {
    c.i8(g_SgLRButtonMode)
}

pub fn sg_set_lr_button_mode(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgLRButtonMode, (v & 1) as u8);
}

pub fn sg_set_exec_special_speed(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgExecSpecialSpeed, v as u8);
}

pub fn sg_get_exec_frames(c: &mut Ctx) -> i8 {
    c.i8(g_SgExecFrames)
}

pub fn sg_set_exec_frames(c: &mut Ctx, v: i32) {
    let mut v = v;
    if v >= 100 {
        v = 99;
    }
    if v < 0 {
        v = 0;
    }
    c.set_u8(g_SgExecFrames, v as u8);
}

pub fn sg_get_exec_step(c: &mut Ctx) -> i8 {
    c.i8(g_SgExecStep)
}

pub fn sg_get_cur_exec_frames(c: &mut Ctx) -> i32 {
    let a = sg_get_exec_step(c) as i32;
    let frames = if c.i8(g_SgExecSpecialEnable) != 0 {
        c.i8(g_SgExecSpecialSpeed) as i32
    } else {
        c.i8(g_SgExecFrames) as i32
    };
    frames | a
}

pub fn sg_get_ignore_id(c: &mut Ctx) -> i32 {
    c.int(g_SgIgnoreID)
}

pub fn sg_control_main(c: &mut Ctx) {
    let held = call::<i32>(c, F_TkGetControlerHist, &[0.into(), 0.into(), 0.into()]);
    c.set_int(g_SgPadHeld, held);
    let rx = call::<u8>(c, F_TkGetControlerAnalogHist, &[0.into(), 0.into(), 0.into(), 0.into()]);
    c.set_u8(g_SgPadRightStickX, rx);
    let ry = call::<u8>(c, F_TkGetControlerAnalogHist, &[0.into(), 0.into(), 1.into(), 0.into()]);
    c.set_u8(g_SgPadRightStickY, ry);
    let lx = call::<u8>(c, F_TkGetControlerAnalogHist, &[0.into(), 0.into(), 2.into(), 0.into()]);
    c.set_u8(g_SgPadLeftStickX, lx);
    let ly = call::<u8>(c, F_TkGetControlerAnalogHist, &[0.into(), 0.into(), 3.into(), 0.into()]);
    c.set_u8(g_SgPadLeftStickY, ly);

    let cur = c.int(g_SgPadHeld);
    let prev = c.int(g_SgPadHeldPrev);
    c.set_int(g_SgPadHeldPrev, cur);
    let pressed = (cur ^ prev) & cur;
    c.set_int(g_SgPadPressed, pressed);

    call::<()>(c, F_Sg_ControlCamera, &[]);
    c.set_u8(g_SgExecStep, 0);
    c.set_int(g_SgIgnoreID, 0);
    if c.i8(ffx_debugmode) == 0 {
        return;
    }
    if sg_get_lr_button_mode(c) != 0 {
        return;
    }
    if (cur & 1) != 0 {
        c.set_u8(g_SgExecSpecialEnable, 1);
    } else {
        c.set_u8(g_SgExecSpecialEnable, 0);
    }
    if (cur & 8) != 0 && (cur & 4) != 0 && (pressed & 4) != 0 {
        let f = c.i8(g_SgExecFrames);
        c.set_u8(g_SgExecFrames, f.wrapping_add(1) as u8);
    }
    if (cur & 4) != 0 {
        if (cur & 8) != 0 {
            if (pressed & 8) != 0 {
                let f = c.i8(g_SgExecFrames);
                c.set_u8(g_SgExecFrames, f.wrapping_sub(1) as u8);
            }
        } else {
            c.set_int(g_SgIgnoreID, 1);
        }
    }
    if c.i8(g_SgExecFrames) < 0 {
        c.set_u8(g_SgExecFrames, 0);
        c.set_u8(g_SgExecStep, 1);
    }
}

pub fn sg_player_set_speed(c: &mut Ctx, a: i32, v: f32) {
    match a {
        1 => c.set_float(g_SgPlayerSpeed1, v),
        2 => c.set_float(g_SgPlayerSpeed2, v),
        0x12 => c.set_float(g_SgPlayerSpeed12, v),
        0x13 => c.set_float(g_SgPlayerSpeed13, v),
        _ => {}
    }
}

fn player_direction_radians(degrees: f32) -> f32 {
    let two_pi = fmul(PI, 2.0);
    let mut radians = fdiv(fmul(degrees, PI), 180.0);
    while flt(PI, radians) {
        radians = fsub(radians, two_pi);
    }
    while flt(radians, -PI) {
        radians = fadd(radians, two_pi);
    }
    radians
}

pub fn sg_player_set_dir_fix(c: &mut Ctx, enabled: i32, degrees: f32) {
    c.set_u8(g_SgPlayerDirFixEnable, enabled as u8);
    let radians = player_direction_radians(degrees);
    c.set_float(g_SgPlayerDirFixAngle, radians);
}

pub fn sg_camera_yaw_store(c: &mut Ctx) {
    let yaw = call::<f32>(c, F_Sg_CameraGetYaw, &[]);
    c.set_float(g_SgPlayerCameraYaw, yaw);
    c.set_float(g_SgPlayerDirOffset, 0.0);
}

pub fn sg_player_set_diving(c: &mut Ctx, v: i32) {
    c.set_u8(g_SgPlayerDiving, v as u8);
}

pub fn sg_player_set_control_angle(c: &mut Ctx, degrees: f32) {
    let yaw = call::<f32>(c, F_Sg_CameraGetYaw, &[]);
    c.set_float(g_SgPlayerCameraYaw, yaw);
    let radians = player_direction_radians(degrees);
    let stick = c.float(g_SgPlayerStickDir);
    c.set_float(g_SgPlayerDirOffset, fadd(stick, radians));
}

pub fn sg_player_init_all(c: &mut Ctx) {
    sg_set_player(c, 0);
    sg_player_set_diving(c, 1);
}

pub fn sg_player_init_default(c: &mut Ctx) {
    sg_player_init_all(c);
    sg_player_set_speed(c, 1, 16.0);
    sg_player_set_speed(c, 2, 34.0);
    sg_player_set_speed(c, 0x12, 20.0);
}

game! {
    F_Sg_SetPlayer => sg_set_player(u32);
    F_Sg_GetPlayer => sg_get_player() -> u32;
    F_Sg_GetPlayerPos => sg_get_player_pos(u32) -> i32;
    F_func_00115F10 => func_00115f10();
    F_func_00115F28 => func_00115f28() -> i32;
    F_Sg_SetPlayerCameraFollowBit0 => sg_set_player_camera_follow_bit0(i32);
    F_Sg_GetPlayerCameraFollowBit0 => sg_get_player_camera_follow_bit0() -> i32;
    F_Sg_SetPlayerCameraFollowBit1 => sg_set_player_camera_follow_bit1(i32);
    F_Sg_GetPlayerCameraFollowBit1 => sg_get_player_camera_follow_bit1() -> i32;
    F_func_00115FB0 => func_00115fb0();
    F_Sg_GetLRButtonMode => sg_get_lr_button_mode() -> i8;
    F_Sg_SetLRButtonMode => sg_set_lr_button_mode(i32);
    F_Sg_SetExecSpecialSpeed => sg_set_exec_special_speed(i8);
    F_Sg_GetExecFrames => sg_get_exec_frames() -> i8;
    F_Sg_SetExecFrames => sg_set_exec_frames(i32);
    F_Sg_GetExecStep => sg_get_exec_step() -> i8;
    F_Sg_GetCurExecFrames => sg_get_cur_exec_frames() -> i32;
    F_Sg_GetIgnoreID => sg_get_ignore_id() -> i32;
    F_Sg_ControlMain => sg_control_main();
    F_Sg_PlayerSetSpeed => sg_player_set_speed(i32, f32);
    F_Sg_PlayerSetDirFix => sg_player_set_dir_fix(i32, f32);
    F_Sg_CameraYawStore => sg_camera_yaw_store();
    F_Sg_PlayerSetDiving => sg_player_set_diving(i32);
    F_Sg_PlayerSetControlAngle => sg_player_set_control_angle(f32);
    F_Sg_PlayerInitAll => sg_player_init_all();
    F_Sg_PlayerInitDefault => sg_player_init_default();
}
