//! Script natives of the battle camera and screens: camera priority, blur, focus, shake, screen and draw moves, and waits.
use crate::prelude::*;

const POLL_DONE: i32 = 1;
const POLL_CONTINUE: i32 = 4;

mod battle_message {
    pub const SCREEN: u32 = 0x0;
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

fn get_camera(c: &mut Ctx, a: u32) -> i32 {
    call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()])
}

pub fn native_6065_cam_priority(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_MsCameraPriority, &[v1.into(), v.into()]);
    v1
}

pub fn native_607d_cam_blur(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_MsCameraBlurIfCurrent, &[v1.into(), v.into()]);
    v1
}

pub fn native_607e_cam_focus(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_MsCameraSetFocusEnable, &[v1.into(), v.into()]);
    v1
}

pub fn native_607f_cam_set_focus(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    call::<()>(c, F_MsCameraSetFocus, &[v1.into(), v3.into(), v2.into()]);
    v1
}

pub fn native_6080_cam_rand(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_brnd, &[((v & 1) | 0xE).into()])
}

pub fn native_6087_ref_reset(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    call::<()>(c, F_MsCameraReset, &[v1.into(), 0i32.into()]);
    v1
}

pub fn native_6088_cam_reset(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = get_camera(c, a);
    call::<()>(c, F_MsCameraReset, &[v1.into(), 1i32.into()]);
    v1
}

pub fn native_604e_cam_scr_set(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p1 = pop_int(c, a, ctx);
    let p2 = pop_int(c, a, ctx);
    let p3 = pop_int(c, a, ctx);
    let p4 = pop_int(c, a, ctx);
    let p5 = pop_int(c, a, ctx);
    let p6 = pop_int(c, a, ctx);
    call::<()>(c, F_Cam_SetScreenCameraOn, &[p6.into(), 1i32.into()]);
    call::<()>(c, F_MsSetScreenData, &[p6.into(), p5.into(), p4.into(), p3.into(), p2.into(), p1.into(), 0i32.into()]);
    0
}

pub fn native_6075_cam_scr_set_cam(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Cam_SetScreenCameraNo, &[idx.into(), v1.into()]);
    0
}

pub fn native_604f_cam_scr_off(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    call::<()>(c, F_MsSetScreenInfo, &[v1.into(), 0i32.into(), v1.into()]);
    0
}

pub fn native_6050_cam_draw_set(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p1 = pop_int(c, a, ctx);
    let p2 = pop_int(c, a, ctx);
    let p3 = pop_int(c, a, ctx);
    let p4 = pop_int(c, a, ctx);
    let p5 = pop_int(c, a, ctx);
    call::<()>(c, F_MsSetDrawData, &[p5.into(), p4.into(), p3.into(), p2.into(), p1.into()]);
    0
}

pub fn native_6052_cam_scr_link(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenLinkSet, &[idx.into(), 0i32.into(), v1.into()]);
    0
}

pub fn native_6051_cam_draw_link(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenLinkSet, &[idx.into(), 1i32.into(), v1.into()]);
    0
}

pub fn native_6053_cam_scr_move(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMove, &[idx.into(), 0i32.into(), v1.into(), 1i32.into()]);
    0
}

pub fn native_6054_cam_scr_move_cos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMove, &[idx.into(), 0i32.into(), v1.into(), 3i32.into()]);
    0
}

pub fn native_6055_cam_scr_move_acc(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p1 = pop_int(c, a, ctx);
    let p2 = pop_int(c, a, ctx);
    let p3 = pop_int(c, a, ctx);
    let p4 = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMoveAcc, &[p4.into(), 0i32.into(), p3.into(), p2.into(), p1.into()]);
    0
}

pub fn native_6056_cam_draw_move(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMove, &[idx.into(), 1i32.into(), v1.into(), 1i32.into()]);
    0
}

pub fn native_6057_cam_draw_move_cos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMove, &[idx.into(), 1i32.into(), v1.into(), 3i32.into()]);
    0
}

pub fn native_6058_cam_draw_move_acc(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p1 = pop_int(c, a, ctx);
    let p2 = pop_int(c, a, ctx);
    let p3 = pop_int(c, a, ctx);
    let p4 = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMoveAcc, &[p4.into(), 1i32.into(), p3.into(), p2.into(), p1.into()]);
    0
}

pub fn native_6079_cam_scr_reset_move(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMoveReset, &[idx.into(), 0i32.into()]);
    0
}

pub fn native_607a_cam_draw_reset_move(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenMoveReset, &[idx.into(), 1i32.into()]);
    0
}

pub fn native_607c_cam_draw_wait(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let screen = pop_int(c, a, ctx);
    c.set_int(op + battle_message::SCREEN, screen);
}

pub fn native_607c_cam_draw_wait_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = POLL_DONE | POLL_CONTINUE;
    let screen = c.int(op + battle_message::SCREEN);
    if call::<i32>(c, F_MsScreenMoveCheck, &[screen.into(), 1i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn native_607b_cam_scr_wait(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let screen = pop_int(c, a, ctx);
    c.set_int(op + battle_message::SCREEN, screen);
}

pub fn native_607b_cam_scr_wait_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = POLL_DONE | POLL_CONTINUE;
    let screen = c.int(op + battle_message::SCREEN);
    if call::<i32>(c, F_MsScreenMoveCheck, &[screen.into(), 0i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn ms_atel_camera_shake(c: &mut Ctx, a: u32, _op: u32, ctx: u32, d: i32, e: i32) -> i32 {
    let h = get_camera(c, a);
    let v1 = pop_int(c, a, ctx);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let f = pop_float(c, a, ctx);
    let b = pop_int(c, a, ctx);
    call::<()>(
        c,
        F_MsCameraShake,
        &[h.into(), d.into(), b.into(), e.into(), f.into(), v3.into(), v2.into(), v1.into()],
    );
    h
}

pub fn native_605c_ref_set_shake(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 1)
}

pub fn native_605d_cam_set_shake(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 1)
}

pub fn native_6066_ref_set_shake_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 2)
}

pub fn native_6067_cam_set_shake_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 2)
}

pub fn native_6069_ref_set_shake2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 3)
}

pub fn native_606a_cam_set_shake2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 3)
}

pub fn native_606c_ref_set_shake2_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 4)
}

pub fn native_606d_cam_set_shake2_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 4)
}

pub fn native_606f_ref_set_shake3(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 5)
}

pub fn native_6070_cam_set_shake3(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 5)
}

pub fn native_6072_ref_set_shake3_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 6)
}

pub fn native_6073_cam_set_shake3_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 6)
}

pub fn native_6081_ref_set_shake4(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 7)
}

pub fn native_6082_cam_set_shake4(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 7)
}

pub fn native_6083_ref_set_shake5(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 0, 8)
}

pub fn native_6084_cam_set_shake5(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_shake(c, a, op, ctx, 1, 8)
}

pub fn ms_atel_screen_shake(c: &mut Ctx, a: u32, _op: u32, ctx: u32, d: i32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let f = pop_float(c, a, ctx);
    let v5 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(
        c,
        F_MsScreenShake,
        &[idx.into(), v5.into(), d.into(), f.into(), v3.into(), v2.into(), v1.into()],
    );
    0
}

pub fn native_605e_cam_set_screen_shake(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 1)
}

pub fn native_6068_cam_set_screen_shake_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 2)
}

pub fn native_606b_cam_set_screen_shake2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 3)
}

pub fn native_606e_cam_set_screen_shake2_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 4)
}

pub fn native_6071_cam_set_screen_shake3(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 5)
}

pub fn native_6074_cam_set_screen_shake3_b(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_screen_shake(c, a, op, ctx, 6)
}

pub fn native_6089_screen_shake_kind9(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let f2 = pop_float(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let f4 = pop_float(c, a, ctx);
    let v5 = pop_int(c, a, ctx);
    let v6 = pop_int(c, a, ctx);
    let v7 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(
        c,
        F_MsScreenShake2,
        &[
            idx.into(),
            v7.into(),
            9i32.into(),
            v6.into(),
            v5.into(),
            f4.into(),
            v3.into(),
            f2.into(),
            v1.into(),
        ],
    );
    0
}

game! {
    F_Native_6065_camPriority => native_6065_cam_priority(u32, u32, u32) -> i32;
    F_Native_607d_camBlur => native_607d_cam_blur(u32, u32, u32) -> i32;
    F_Native_607e_camFocus => native_607e_cam_focus(u32, u32, u32) -> i32;
    F_Native_607f_camSetFocus => native_607f_cam_set_focus(u32, u32, u32) -> i32;
    F_Native_6080_camRand => native_6080_cam_rand(u32, u32, u32) -> i32;
    F_Native_6087_refReset => native_6087_ref_reset(u32, u32, u32) -> i32;
    F_Native_6088_camReset => native_6088_cam_reset(u32, u32, u32) -> i32;
    F_Native_604e_camScrSet => native_604e_cam_scr_set(u32, u32, u32) -> i32;
    F_Native_6075_camScrSetCam => native_6075_cam_scr_set_cam(u32, u32, u32) -> i32;
    F_Native_604f_camScrOff => native_604f_cam_scr_off(u32, u32, u32) -> i32;
    F_Native_6050_camDrawSet => native_6050_cam_draw_set(u32, u32, u32) -> i32;
    F_Native_6052_camScrLink => native_6052_cam_scr_link(u32, u32, u32) -> i32;
    F_Native_6051_camDrawLink => native_6051_cam_draw_link(u32, u32, u32) -> i32;
    F_Native_6053_camScrMove => native_6053_cam_scr_move(u32, u32, u32) -> i32;
    F_Native_6054_camScrMoveCos => native_6054_cam_scr_move_cos(u32, u32, u32) -> i32;
    F_Native_6055_camScrMoveAcc => native_6055_cam_scr_move_acc(u32, u32, u32) -> i32;
    F_Native_6056_camDrawMove => native_6056_cam_draw_move(u32, u32, u32) -> i32;
    F_Native_6057_camDrawMoveCos => native_6057_cam_draw_move_cos(u32, u32, u32) -> i32;
    F_Native_6058_camDrawMoveAcc => native_6058_cam_draw_move_acc(u32, u32, u32) -> i32;
    F_Native_6079_camScrResetMove => native_6079_cam_scr_reset_move(u32, u32, u32) -> i32;
    F_Native_607a_camDrawResetMove => native_607a_cam_draw_reset_move(u32, u32, u32) -> i32;
    F_Native_607c_camDrawWait => native_607c_cam_draw_wait(u32, u32, u32);
    F_Native_607c_camDrawWait_Poll => native_607c_cam_draw_wait_poll(u32, u32) -> i32;
    F_Native_607b_camScrWait => native_607b_cam_scr_wait(u32, u32, u32);
    F_Native_607b_camScrWait_Poll => native_607b_cam_scr_wait_poll(u32, u32) -> i32;
    F_MsAtelCameraShake => ms_atel_camera_shake(u32, u32, u32, i32, i32) -> i32;
    F_Native_605c_refSetShake => native_605c_ref_set_shake(u32, u32, u32) -> i32;
    F_Native_605d_camSetShake => native_605d_cam_set_shake(u32, u32, u32) -> i32;
    F_Native_6066_refSetShakeB => native_6066_ref_set_shake_b(u32, u32, u32) -> i32;
    F_Native_6067_camSetShakeB => native_6067_cam_set_shake_b(u32, u32, u32) -> i32;
    F_Native_6069_refSetShake2 => native_6069_ref_set_shake2(u32, u32, u32) -> i32;
    F_Native_606a_camSetShake2 => native_606a_cam_set_shake2(u32, u32, u32) -> i32;
    F_Native_606c_refSetShake2B => native_606c_ref_set_shake2_b(u32, u32, u32) -> i32;
    F_Native_606d_camSetShake2B => native_606d_cam_set_shake2_b(u32, u32, u32) -> i32;
    F_Native_606f_refSetShake3 => native_606f_ref_set_shake3(u32, u32, u32) -> i32;
    F_Native_6070_camSetShake3 => native_6070_cam_set_shake3(u32, u32, u32) -> i32;
    F_Native_6072_refSetShake3B => native_6072_ref_set_shake3_b(u32, u32, u32) -> i32;
    F_Native_6073_camSetShake3B => native_6073_cam_set_shake3_b(u32, u32, u32) -> i32;
    F_Native_6081_refSetShake4 => native_6081_ref_set_shake4(u32, u32, u32) -> i32;
    F_Native_6082_camSetShake4 => native_6082_cam_set_shake4(u32, u32, u32) -> i32;
    F_Native_6083_refSetShake5 => native_6083_ref_set_shake5(u32, u32, u32) -> i32;
    F_Native_6084_camSetShake5 => native_6084_cam_set_shake5(u32, u32, u32) -> i32;
    F_MsAtelScreenShake => ms_atel_screen_shake(u32, u32, u32, i32) -> i32;
    F_Native_605e_camSetScreenShake => native_605e_cam_set_screen_shake(u32, u32, u32) -> i32;
    F_Native_6068_camSetScreenShakeB => native_6068_cam_set_screen_shake_b(u32, u32, u32) -> i32;
    F_Native_606b_camSetScreenShake2 => native_606b_cam_set_screen_shake2(u32, u32, u32) -> i32;
    F_Native_606e_camSetScreenShake2B => native_606e_cam_set_screen_shake2_b(u32, u32, u32) -> i32;
    F_Native_6071_camSetScreenShake3 => native_6071_cam_set_screen_shake3(u32, u32, u32) -> i32;
    F_Native_6074_camSetScreenShake3B => native_6074_cam_set_screen_shake3_b(u32, u32, u32) -> i32;
    F_Native_6089_ScreenShakeKind9 => native_6089_screen_shake_kind9(u32, u32, u32) -> i32;
}
