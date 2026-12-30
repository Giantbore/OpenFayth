//! Battle and reference camera natives: camera set-up from script data points, polar targets, battle camera and wait checks.
use crate::prelude::*;

const ATEL_POLL_DONE: i32 = 1;
const ATEL_POLL_CONTINUE: i32 = 4;

pub fn native_6037_ref_reset_dir_vector(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraResetDirVector, &[v1.into(), 0i32.into()]);
    v1
}

pub fn native_6034_ref_reset_move(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v1 = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<i32>(c, F_MsCameraResetMove, &[v1.into(), 0i32.into()]);
    v1
}

pub fn native_6038_ref_wait(c: &mut Ctx, a: u32, op: u32) -> i32 {
    let mut r = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    if call::<i32>(c, F_Cam_IsMoving, &[h.into(), 0i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn native_6039_ref_check(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    call::<i32>(c, F_Cam_IsMoving, &[h.into(), 0i32.into()])
}

pub fn native_601c_cam_set_data_point(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = fdiv(fmul(p, 3.1415927f32), 180.0f32);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let obj = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (n as u32).into()]);
    call::<()>(c, F_MsCameraSetFocusList, &[h.into(), 1i32.into(), 1i32.into(), obj.into(), r.into()]);
    h
}

pub fn native_601e_cam_set_data_point2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = fdiv(fmul(p, 3.1415927f32), 180.0f32);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let obj = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (n as u32).into()]);
    call::<()>(c, F_MsCameraSetFocusList, &[h.into(), 1i32.into(), 0i32.into(), obj.into(), r.into()]);
    h
}

pub fn native_601d_cam_set_data_point_hypot(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = fdiv(fmul(p, 3.1415927f32), 180.0f32);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let obj = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (n as u32).into()]);
    call::<()>(c, F_MsCameraSetTargetPolar, &[h.into(), 1i32.into(), 1i32.into(), obj.into(), r.into(), y.into(), z.into()]);
    h
}

pub fn native_601f_cam_set_data_point_hypot2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = fdiv(fmul(p, 3.1415927f32), 180.0f32);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let obj = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (n as u32).into()]);
    call::<()>(c, F_MsCameraSetTargetPolar, &[h.into(), 1i32.into(), 0i32.into(), obj.into(), r.into(), y.into(), z.into()]);
    h
}

pub fn native_6042_ref_move_stat(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetFadeSkipMask, &[h.into(), 0i32.into(), (n ^ 0xFFFF).into()]);
    h
}

pub fn native_6043_cam_move_stat(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_MsCameraSetFadeSkipMask, &[h.into(), 1i32.into(), (n ^ 0xFFFF).into()]);
    h
}

pub fn ms_atel_camera_set_btl(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32) -> i32 {
    let id = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 2i32.into(), 0i32.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let scale = fdiv(p, 100.0f32);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let id_val = c.u8(id) as i32;
    call::<()>(c, F_MsCameraSetBtl, &[
        h.into(), which.into(), id_val.into(), 0i32.into(), n2.into(), n1.into(),
        scale.into(), 0.0f32.into(), 0.0f32.into(), 0.0f32.into(),
    ]);
    h
}

pub fn ms_atel_camera_set_btl_pc(c: &mut Ctx, a: u32, op: u32, ctx: u32, which: i32, mode: i32) -> i32 {
    let id = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let h = call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 2i32.into(), 0i32.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let w = fdiv(p, 100.0f32);
    let mut z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let mut y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let p = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = fdiv(p, 100.0f32);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    z = fdiv(fmul(z, 3.1415927f32), 180.0f32);
    y = fdiv(fmul(y, 3.1415927f32), 180.0f32);
    let id_val = c.u8(id) as i32;
    call::<()>(c, F_MsCameraSetBtl, &[
        h.into(), which.into(), id_val.into(), mode.into(), n2.into(), n1.into(),
        x.into(), y.into(), z.into(), w.into(),
    ]);
    h
}

pub fn native_603e_cam_set_btl(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl(c, a, op, ctx, 1);
    0
}

pub fn native_603f_ref_set_btl(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl(c, a, op, ctx, 0);
    0
}

pub fn native_6040_cam_set_btl_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 1, 1);
    0
}

pub fn native_6041_ref_set_btl_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 0, 1);
    0
}

pub fn native_6044_cam_set_btl_polar2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 1, 2);
    0
}

pub fn native_6045_ref_set_btl_polar2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 0, 2);
    0
}

pub fn native_604c_cam_set_chr_polar(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 1, 3);
    0
}

pub fn native_604d_cam_set_chr_polar2(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_set_btl_pc(c, a, op, ctx, 1, 4);
    0
}

game! {
    F_Native_6037_refResetDirVector => native_6037_ref_reset_dir_vector(u32, u32, u32) -> i32;
    F_Native_6034_refResetMove => native_6034_ref_reset_move(u32, u32, u32) -> i32;
    F_Native_6038_refWait => native_6038_ref_wait(u32, u32) -> i32;
    F_Native_6039_refCheck => native_6039_ref_check(u32, u32, u32) -> i32;
    F_Native_601c_camSetDataPoint => native_601c_cam_set_data_point(u32, u32, u32) -> i32;
    F_Native_601e_camSetDataPoint2 => native_601e_cam_set_data_point2(u32, u32, u32) -> i32;
    F_Native_601d_camSetDataPointHypot => native_601d_cam_set_data_point_hypot(u32, u32, u32) -> i32;
    F_Native_601f_camSetDataPointHypot2 => native_601f_cam_set_data_point_hypot2(u32, u32, u32) -> i32;
    F_Native_6042_refMoveStat => native_6042_ref_move_stat(u32, u32, u32) -> i32;
    F_Native_6043_camMoveStat => native_6043_cam_move_stat(u32, u32, u32) -> i32;
    F_MsAtelCameraSetBtl => ms_atel_camera_set_btl(u32, u32, u32, i32) -> i32;
    F_MsAtelCameraSetBtlPc => ms_atel_camera_set_btl_pc(u32, u32, u32, i32, i32) -> i32;
    F_Native_603e_camSetBtl => native_603e_cam_set_btl(u32, u32, u32) -> i32;
    F_Native_603f_refSetBtl => native_603f_ref_set_btl(u32, u32, u32) -> i32;
    F_Native_6040_camSetBtlPolar => native_6040_cam_set_btl_polar(u32, u32, u32) -> i32;
    F_Native_6041_refSetBtlPolar => native_6041_ref_set_btl_polar(u32, u32, u32) -> i32;
    F_Native_6044_camSetBtlPolar2 => native_6044_cam_set_btl_polar2(u32, u32, u32) -> i32;
    F_Native_6045_refSetBtlPolar2 => native_6045_ref_set_btl_polar2(u32, u32, u32) -> i32;
    F_Native_604c_camSetChrPolar => native_604c_cam_set_chr_polar(u32, u32, u32) -> i32;
    F_Native_604d_camSetChrPolar2 => native_604d_cam_set_chr_polar2(u32, u32, u32) -> i32;
}
