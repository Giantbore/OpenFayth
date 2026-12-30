//! Camera natives of the battle scripts (ATEL): set and read camera position, polar angles, filters, moves, roll and direction.
use crate::prelude::*;

const ATEL_POLL_DONE: i32 = 1;
const ATEL_POLL_CONTINUE: i32 = 4;

pub fn ms_atel_camera_rect(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let v2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let v0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    with_stack(c, 12, |c, p| {
        c.set_float(p, v0);
        c.set_float(p + 4, v1);
        c.set_float(p + 8, v2);
        call::<()>(c, F_MsCameraSetRect, &[h.into(), which.into(), p.into()])
    });
}

pub fn atel_cam_get_vars(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_Cam_GetPos, &[h.into(), which.into(), x.into(), y.into(), z.into()]);
}

pub fn atel_cam_get_ref_vars(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), n.into()]);
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_Cam_GetRefPos, &[h.into(), which.into(), x.into(), y.into(), z.into()]);
}

pub fn ms_atel_camera_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = fdiv(fmul(y, 3.1415927), 180.0);
    let x = fdiv(fmul(x, 3.1415927), 180.0);
    if mode == 0 {
        call::<()>(c, F_Cam_SetPolar, &[h.into(), which.into(), x.into(), y.into(), z.into()]);
    } else {
        call::<()>(c, F_Cam_AddPolar, &[h.into(), which.into(), x.into(), y.into(), z.into()]);
    }
}

pub fn ms_atel_camera_eye_add_area(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f6 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f5 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    if mode < 0 {
        let f3 = fdiv(fmul(f3, 3.1415927), 180.0);
        call::<()>(c, F_MsCameraSetAimPolar, &[h.into(), which.into(), f1.into(), f2.into(), f3.into(), f4.into(), f5.into(), f6.into()]);
    } else {
        call::<()>(c, F_MsCameraSetAimPolar2, &[h.into(), which.into(), mode.into(), f1.into(), f2.into(), f3.into(), f4.into(), f5.into(), f6.into()]);
    }
}

pub fn ms_atel_camera_focus(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let v1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let k = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    with_stack(c, 12, |c, p| {
        c.set_float(p, 0.0);
        c.set_float(p + 4, v1);
        c.set_float(p + 8, 0.0);
        call::<()>(c, F_MsCameraSetAct, &[h.into(), which.into(), k.into(), n1.into(), p.into()])
    });
}

pub fn ms_atel_camera_yaw(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let t = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = fdiv(fmul(t, 3.1415927), 180.0);
    let t = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f1 = fdiv(fmul(t, 3.1415927), 180.0);
    call::<()>(c, F_MsCameraSetAtelYaw, &[h.into(), which.into(), f1.into(), f2.into(), f3.into(), f4.into()]);
}

pub fn ms_atel_camera_line_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f5 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fa = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraAddLineFilter, &[h.into(), which.into(), mode.into(), fa.into(), f2.into(), f3.into(), f4.into(), f5.into()]);
}

pub fn ms_atel_camera_y_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fa = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraAddYFilter, &[h.into(), which.into(), mode.into(), fa.into(), f2.into(), f3.into()]);
}

pub fn ms_atel_camera_move_frame(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32, total: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetMoveFrame, &[h.into(), which.into(), mode.into(), n.into(), total.into()]);
}

pub fn ms_atel_camera_move_acc(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let n4 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n3 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let t = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetMoveAcc, &[h.into(), which.into(), mode.into(), t.into(), n2.into(), n3.into(), n4.into()]);
}

pub fn ms_atel_camera_move_divide(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f4 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fa = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetMoveDivide, &[h.into(), which.into(), fa.into(), f2.into(), f3.into(), f4.into()]);
}

pub fn ms_atel_camera_dir_vector(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let f3 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let fa = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetDirVector, &[h.into(), which.into(), fa.into(), f2.into(), f3.into()]);
}

pub fn native_6000_cam_sleep(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[p.into()]);
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[basic.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraSleep, &[v1.into(), 1i32.into()]);
    v1
}

pub fn native_6001_cam_wake_up(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[p.into()]);
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[basic.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraSleep, &[v1.into(), 0i32.into()]);
    v1
}

pub fn native_6076_cam_free_battle(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_MsBattleCameraFree, &[]);
    0
}

pub fn native_603a_cam_set_roll(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let r = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = fdiv(fmul(r, 3.1415927), 180.0);
    call::<()>(c, F_MsCameraSetRoll, &[h.into(), r.into()]);
    h
}

pub fn native_603b_cam_set_scr_dpt(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let r = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetScrDpt, &[v1.into(), r.into()]);
    v1
}

pub fn native_6077_cam_get_roll_result_f(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let now = call::<f32>(c, F_MsCameraGetRollNow, &[]);
    let n = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), now.into()]);
    fdiv(fmul(n, 180.0), 3.1415927)
}

pub fn native_6078_cam_get_scr_dpt(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_MsCameraGetScrDpt, &[])
}

pub fn native_6002_cam_set_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_rect(c, a, op, ctx, 1);
    0
}

pub fn native_6003_cam_get_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_cam_get_vars(c, a, op, ctx, 1);
    0
}

pub fn native_6085_cam_get_real_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_cam_get_ref_vars(c, a, op, ctx, 1);
    0
}

pub fn native_6004_cam_set_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_polar(c, a, op, ctx, 1, 0);
    0
}

pub fn native_6005_cam_set_polar_offset(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_polar(c, a, op, ctx, 1, -1);
    0
}

pub fn native_6006_cam_set_hypot(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 1, -1);
    0
}

pub fn native_6007_cam_set_hypot2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 1, 0);
    0
}

pub fn native_6008_cam_set_hypot3(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 1, 1);
    0
}

pub fn native_6009_cam_set_act(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_focus(c, a, op, ctx, 1);
    0
}

pub fn native_603c_cam_set_act2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_yaw(c, a, op, ctx, 1);
    0
}

pub fn native_600a_cam_set_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_line_filter(c, a, op, ctx, 1, 0);
    0
}

pub fn native_600b_cam_set_filter2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_line_filter(c, a, op, ctx, 1, 1);
    0
}

pub fn native_600c_cam_set_filter_y(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_y_filter(c, a, op, ctx, 1, 0);
    0
}

pub fn native_600d_cam_set_filter_y2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_y_filter(c, a, op, ctx, 1, 1);
    0
}

pub fn native_600f_cam_reset_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraResetFilter, &[v1.into(), 1i32.into()]);
    v1
}

pub fn native_600e_cam_sleep_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let p = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSleepFilter, &[h.into(), 1i32.into(), (p & 1).into()]);
    h
}

pub fn native_6010_cam_move(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 1, 0, 1);
    0
}

pub fn native_6011_cam_move_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 1, 1, 1);
    0
}

pub fn native_6012_cam_move_cos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 1, 0, 3);
    0
}

pub fn native_6013_cam_move_polar_cos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 1, 1, 3);
    0
}

pub fn native_6014_cam_move_acc(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_acc(c, a, op, ctx, 1, 0);
    0
}

pub fn native_6015_cam_move_polar_acc(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_acc(c, a, op, ctx, 1, 1);
    0
}

pub fn native_6017_cam_set_inertia(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_divide(c, a, op, ctx, 1);
    0
}

pub fn native_6018_cam_set_dir_vector(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_dir_vector(c, a, op, ctx, 1);
    0
}

pub fn native_6019_cam_reset_dir_vector(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraResetDirVector, &[v1.into(), 1i32.into()]);
    v1
}

pub fn native_6016_cam_reset_move(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<i32>(c, F_MsCameraResetMove, &[v1.into(), 1i32.into()]);
    v1
}

pub fn native_601a_cam_wait(c: &mut Ctx, a: u32, op: u32) -> i32 {
    let mut r = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    if call::<i32>(c, F_Cam_IsMoving, &[h.into(), 1i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn native_601b_cam_check(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<i32>(c, F_Cam_IsMoving, &[h.into(), 1i32.into()])
}

pub fn native_6020_ref_set_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_rect(c, a, op, ctx, 0);
    0
}

pub fn native_6021_ref_get_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_cam_get_vars(c, a, op, ctx, 0);
    0
}

pub fn native_6086_ref_get_real_pos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    atel_cam_get_ref_vars(c, a, op, ctx, 0);
    0
}

pub fn native_6022_ref_set_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_polar(c, a, op, ctx, 0, 0);
    0
}

pub fn native_6023_ref_set_polar_offset(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_polar(c, a, op, ctx, 0, -1);
    0
}

pub fn native_6024_ref_set_hypot(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 0, -1);
    0
}

pub fn native_6025_ref_set_hypot2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 0, 0);
    0
}

pub fn native_6026_ref_set_hypot3(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_eye_add_area(c, a, op, ctx, 0, 1);
    0
}

pub fn native_6027_ref_set_act(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_focus(c, a, op, ctx, 0);
    0
}

pub fn native_603d_ref_set_act2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_yaw(c, a, op, ctx, 0);
    0
}

pub fn native_6028_ref_set_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_line_filter(c, a, op, ctx, 0, 0);
    0
}

pub fn native_6029_ref_set_filter2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_line_filter(c, a, op, ctx, 0, 1);
    0
}

pub fn native_602a_ref_set_filter_y(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_y_filter(c, a, op, ctx, 0, 0);
    0
}

pub fn native_602b_ref_set_filter_y2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_y_filter(c, a, op, ctx, 0, 1);
    0
}

pub fn native_602d_ref_reset_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraResetFilter, &[v1.into(), 0i32.into()]);
    v1
}

pub fn native_602c_ref_sleep_filter(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let p = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSleepFilter, &[h.into(), 0i32.into(), (p & 1).into()]);
    h
}

pub fn native_602e_ref_move(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 0, 0, 1);
    0
}

pub fn native_602f_ref_move_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 0, 1, 1);
    0
}

pub fn native_6030_ref_move_cos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 0, 0, 3);
    0
}

pub fn native_6031_ref_move_polar_cos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_frame(c, a, op, ctx, 0, 1, 3);
    0
}

pub fn native_6032_ref_move_acc(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_acc(c, a, op, ctx, 0, 0);
    0
}

pub fn native_6033_ref_move_polar_acc(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_acc(c, a, op, ctx, 0, 1);
    0
}

pub fn native_6035_ref_set_inertia(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_move_divide(c, a, op, ctx, 0);
    0
}

pub fn native_6036_ref_set_dir_vector(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_dir_vector(c, a, op, ctx, 0);
    0
}

game! {
    F_MsAtelCameraRect => ms_atel_camera_rect(u32, u32, u32, i32);
    F_Atel_CamGetVars => atel_cam_get_vars(u32, u32, u32, i32);
    F_Atel_CamGetRefVars => atel_cam_get_ref_vars(u32, u32, u32, i32);
    F_MsAtelCameraPolar => ms_atel_camera_polar(u32, u32, u32, i32, i32);
    F_MsAtelCameraEyeAddArea => ms_atel_camera_eye_add_area(u32, u32, u32, i32, i32);
    F_MsAtelCameraFocus => ms_atel_camera_focus(u32, u32, u32, i32);
    F_MsAtelCameraYaw => ms_atel_camera_yaw(u32, u32, u32, i32);
    F_MsAtelCameraLineFilter => ms_atel_camera_line_filter(u32, u32, u32, i32, i32);
    F_MsAtelCameraYFilter => ms_atel_camera_y_filter(u32, u32, u32, i32, i32);
    F_MsAtelCameraMoveFrame => ms_atel_camera_move_frame(u32, u32, u32, i32, i32, i32);
    F_MsAtelCameraMoveAcc => ms_atel_camera_move_acc(u32, u32, u32, i32, i32);
    F_MsAtelCameraMoveDivide => ms_atel_camera_move_divide(u32, u32, u32, i32);
    F_MsAtelCameraDirVector => ms_atel_camera_dir_vector(u32, u32, u32, i32);
    F_Native_6000_camSleep => native_6000_cam_sleep(u32, u32, u32) -> i32;
    F_Native_6001_camWakeUp => native_6001_cam_wake_up(u32, u32, u32) -> i32;
    F_Native_6076_camFreeBattle => native_6076_cam_free_battle(u32, u32, u32) -> i32;
    F_Native_603a_camSetRoll => native_603a_cam_set_roll(u32, u32, u32) -> i32;
    F_Native_603b_camSetScrDpt => native_603b_cam_set_scr_dpt(u32, u32, u32) -> i32;
    F_Native_6077_camGetRoll_ResultF => native_6077_cam_get_roll_result_f(u32, u32, u32) -> f32;
    F_Native_6078_camGetScrDpt => native_6078_cam_get_scr_dpt(u32, u32, u32) -> f32;
    F_Native_6002_camSetPos => native_6002_cam_set_pos(u32, u32, u32) -> i32;
    F_Native_6003_camGetPos => native_6003_cam_get_pos(u32, u32, u32) -> i32;
    F_Native_6085_camGetRealPos => native_6085_cam_get_real_pos(u32, u32, u32) -> i32;
    F_Native_6004_camSetPolar => native_6004_cam_set_polar(u32, u32, u32) -> i32;
    F_Native_6005_camSetPolarOffset => native_6005_cam_set_polar_offset(u32, u32, u32) -> i32;
    F_Native_6006_camSetHypot => native_6006_cam_set_hypot(u32, u32, u32) -> i32;
    F_Native_6007_camSetHypot2 => native_6007_cam_set_hypot2(u32, u32, u32) -> i32;
    F_Native_6008_camSetHypot3 => native_6008_cam_set_hypot3(u32, u32, u32) -> i32;
    F_Native_6009_camSetAct => native_6009_cam_set_act(u32, u32, u32) -> i32;
    F_Native_603c_camSetAct2 => native_603c_cam_set_act2(u32, u32, u32) -> i32;
    F_Native_600a_camSetFilter => native_600a_cam_set_filter(u32, u32, u32) -> i32;
    F_Native_600b_camSetFilter2 => native_600b_cam_set_filter2(u32, u32, u32) -> i32;
    F_Native_600c_camSetFilterY => native_600c_cam_set_filter_y(u32, u32, u32) -> i32;
    F_Native_600d_camSetFilterY2 => native_600d_cam_set_filter_y2(u32, u32, u32) -> i32;
    F_Native_600f_camResetFilter => native_600f_cam_reset_filter(u32, u32, u32) -> i32;
    F_Native_600e_camSleepFilter => native_600e_cam_sleep_filter(u32, u32, u32) -> i32;
    F_Native_6010_camMove => native_6010_cam_move(u32, u32, u32) -> i32;
    F_Native_6011_camMovePolar => native_6011_cam_move_polar(u32, u32, u32) -> i32;
    F_Native_6012_camMoveCos => native_6012_cam_move_cos(u32, u32, u32) -> i32;
    F_Native_6013_camMovePolarCos => native_6013_cam_move_polar_cos(u32, u32, u32) -> i32;
    F_Native_6014_camMoveAcc => native_6014_cam_move_acc(u32, u32, u32) -> i32;
    F_Native_6015_camMovePolarAcc => native_6015_cam_move_polar_acc(u32, u32, u32) -> i32;
    F_Native_6017_camSetInertia => native_6017_cam_set_inertia(u32, u32, u32) -> i32;
    F_Native_6018_camSetDirVector => native_6018_cam_set_dir_vector(u32, u32, u32) -> i32;
    F_Native_6019_camResetDirVector => native_6019_cam_reset_dir_vector(u32, u32, u32) -> i32;
    F_Native_6016_camResetMove => native_6016_cam_reset_move(u32, u32, u32) -> i32;
    F_Native_601a_camWait => native_601a_cam_wait(u32, u32) -> i32;
    F_Native_601b_camCheck => native_601b_cam_check(u32, u32, u32) -> i32;
    F_Native_6020_refSetPos => native_6020_ref_set_pos(u32, u32, u32) -> i32;
    F_Native_6021_refGetPos => native_6021_ref_get_pos(u32, u32, u32) -> i32;
    F_Native_6086_refGetRealPos => native_6086_ref_get_real_pos(u32, u32, u32) -> i32;
    F_Native_6022_refSetPolar => native_6022_ref_set_polar(u32, u32, u32) -> i32;
    F_Native_6023_refSetPolarOffset => native_6023_ref_set_polar_offset(u32, u32, u32) -> i32;
    F_Native_6024_refSetHypot => native_6024_ref_set_hypot(u32, u32, u32) -> i32;
    F_Native_6025_refSetHypot2 => native_6025_ref_set_hypot2(u32, u32, u32) -> i32;
    F_Native_6026_refSetHypot3 => native_6026_ref_set_hypot3(u32, u32, u32) -> i32;
    F_Native_6027_refSetAct => native_6027_ref_set_act(u32, u32, u32) -> i32;
    F_Native_603d_refSetAct2 => native_603d_ref_set_act2(u32, u32, u32) -> i32;
    F_Native_6028_refSetFilter => native_6028_ref_set_filter(u32, u32, u32) -> i32;
    F_Native_6029_refSetFilter2 => native_6029_ref_set_filter2(u32, u32, u32) -> i32;
    F_Native_602a_refSetFilterY => native_602a_ref_set_filter_y(u32, u32, u32) -> i32;
    F_Native_602b_refSetFilterY2 => native_602b_ref_set_filter_y2(u32, u32, u32) -> i32;
    F_Native_602d_refResetFilter => native_602d_ref_reset_filter(u32, u32, u32) -> i32;
    F_Native_602c_refSleepFilter => native_602c_ref_sleep_filter(u32, u32, u32) -> i32;
    F_Native_602e_refMove => native_602e_ref_move(u32, u32, u32) -> i32;
    F_Native_602f_refMovePolar => native_602f_ref_move_polar(u32, u32, u32) -> i32;
    F_Native_6030_refMoveCos => native_6030_ref_move_cos(u32, u32, u32) -> i32;
    F_Native_6031_refMovePolarCos => native_6031_ref_move_polar_cos(u32, u32, u32) -> i32;
    F_Native_6032_refMoveAcc => native_6032_ref_move_acc(u32, u32, u32) -> i32;
    F_Native_6033_refMovePolarAcc => native_6033_ref_move_polar_acc(u32, u32, u32) -> i32;
    F_Native_6035_refSetInertia => native_6035_ref_set_inertia(u32, u32, u32) -> i32;
    F_Native_6036_refSetDirVector => native_6036_ref_set_dir_vector(u32, u32, u32) -> i32;
}
