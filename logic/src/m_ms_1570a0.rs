//! Camera and screen shake, and the spline paths the script builds for the camera (native calls 0x6046-0x605b).
use crate::prelude::*;

mod spline_buffer {
    pub const SIZE: u32 = 0x210;
    pub const SLOTS: u32 = 0x0;
}

mod script_spline {
    pub const COUNT: u32 = 0x0;
}

mod camera_state {
    pub const SIZE: u32 = 0xda0;
    pub const RECS: u32 = 0x30;
    pub const FC9C: u32 = 0xc9c;
}

mod camera_track {
    pub const SIZE: u32 = 0x620;
    pub const V50: u32 = 0x50;
}

mod op_state {
    pub const SCREEN: u32 = 0x0;
}

const ATEL_POLL_DONE: i32 = 1;
const ATEL_POLL_CONTINUE: i32 = 4;

fn camera_of(c: &mut Ctx, a: u32) -> i32 {
    call::<i32>(c, F_MsAtelGetCamera, &[a.into(), 0i32.into(), 0i32.into()])
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

pub fn native_605f_ref_reset_shake(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let h = camera_of(c, a);
    call::<()>(c, F_MsCameraResetShake, &[h.into(), 0i32.into()]);
    0
}

pub fn native_6060_cam_reset_shake(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let h = camera_of(c, a);
    call::<()>(c, F_MsCameraResetShake, &[h.into(), 1i32.into()]);
    0
}

pub fn native_6061_cam_reset_screen_shake(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let s = pop_int(c, a, ctx);
    call::<()>(c, F_MsScreenResetShake, &[s.into()]);
    0
}

pub fn native_6063_cam_wait_shake(c: &mut Ctx, a: u32, _op: u32) -> i32 {
    let mut r = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let h = camera_of(c, a);
    if call::<i32>(c, F_MsCameraCheckShake, &[h.into(), 1i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn native_6062_ref_wait_shake(c: &mut Ctx, a: u32, _op: u32) -> i32 {
    let mut r = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let h = camera_of(c, a);
    if call::<i32>(c, F_MsCameraCheckShake, &[h.into(), 0i32.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn native_6064_cam_wait_screen_shake(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let s = pop_int(c, a, ctx);
    c.set_int(op + op_state::SCREEN, s);
}

pub fn native_6064_cam_wait_screen_shake_poll(c: &mut Ctx, _a: u32, op: u32) -> i32 {
    let mut r = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let screen = c.int(op + op_state::SCREEN);
    if call::<i32>(c, F_MsScreenCheckShake, &[screen.into()]) != 0 {
        r = 0;
    }
    r
}

pub fn ms_atel_get_spline(c: &mut Ctx, a: u32, i: i32) -> u32 {
    if (i as u32) < 2 {
        let rec = g_BtlSplineBuf + (i as u32) * spline_buffer::SIZE;
        let n = c.int(g_BtlSplineCounts + (i as u32) * 4);
        if n < 3 {
            return 0;
        }
        c.set_int(rec + script_spline::COUNT, n);
        rec
    } else {
        call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (i as u32).into()])
    }
}

pub fn ms_atel_camera_spline(c: &mut Ctx, a: u32, _op: u32, ctx: u32, which: i32) -> i32 {
    let h = camera_of(c, a);
    let n = pop_int(c, a, ctx);
    let y = pop_float(c, a, ctx);
    let x = pop_float(c, a, ctx);
    let index = pop_int(c, a, ctx);
    let v = ms_atel_get_spline(c, a, index);
    if v != 0 {
        call::<()>(
            c,
            F_MsCameraSetSpline,
            &[h.into(), which.into(), v.into(), x.into(), y.into(), n.into()],
        );
    }
    h
}

pub fn native_6046_cam_set_spline(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_spline(c, a, op, ctx, 1)
}

pub fn native_6047_ref_set_spline(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    ms_atel_camera_spline(c, a, op, ctx, 0)
}

pub fn native_6048_cam_start_spline(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = camera_of(c, a);
    ms_spline_set(c, v1, 1);
    v1
}

pub fn native_6049_cam_reg_spline(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = camera_of(c, a);
    ms_spline_regist(c, v1, 1);
    v1
}

pub fn native_604a_ref_start_spline(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = camera_of(c, a);
    ms_spline_set(c, v1, 0);
    v1
}

pub fn native_604b_ref_reg_spline(c: &mut Ctx, a: u32, _op: u32, _ctx: u32) -> i32 {
    let v1 = camera_of(c, a);
    ms_spline_regist(c, v1, 0);
    v1
}

pub fn ms_spline_init(c: &mut Ctx) {
    c.set_int(g_BtlSplineCounts, 0);
    c.set_int(g_BtlSplineCounts + 4, 0);
}

pub fn ms_spline_set(c: &mut Ctx, h: i32, which: i32) {
    let id = call::<i32>(c, F_MsCameraGetID, &[h.into()]);
    if id == h {
        let which = which & 1;
        c.set_int(g_BtlSplineCounts + (which as u32) * 4, 0);
    }
}

pub fn ms_spline_regist(c: &mut Ctx, h: i32, which: i32) {
    let cur = call::<i32>(c, F_MsCameraGetID, &[h.into()]);
    if cur == h {
        let which = which & 1;
        let count_addr = g_BtlSplineCounts + (which as u32) * 4;
        if c.int(count_addr) < 32 {
            let index = c.int(count_addr) + 1;
            c.set_int(count_addr, index);
            let dst = g_BtlSplineBuf + (which as u32) * spline_buffer::SIZE + (index as u32) * 16;
            let u = g_MsCameras + ((cur as u8) as u32) * camera_state::SIZE;
            let src = u + camera_state::RECS + (which as u32) * camera_track::SIZE + camera_track::V50;
            for i in 0..3u32 {
                let v = c.float(src + i * 4);
                c.set_float(dst + i * 4, v);
            }
            let fc9c = c.float(u + camera_state::FC9C);
            let d = call::<f32>(c, F_MsNearRag, &[0.0f32.into(), fc9c.into()]);
            c.set_float(dst + 12, d);
        }
    }
}

pub fn native_6059_ref_set_spline_filter(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let index = pop_int(c, a, ctx);
    let v2 = ms_atel_get_spline(c, a, index);
    if v2 != 0 {
        let h = camera_of(c, a);
        call::<()>(
            c,
            F_MsCameraSetSplineFilter,
            &[h.into(), 0i32.into(), v2.into(), 0.0f32.into(), v1.into()],
        );
    }
    0
}

pub fn native_605a_ref_set_spline_filter2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let f = pop_float(c, a, ctx);
    let index = pop_int(c, a, ctx);
    let v2 = ms_atel_get_spline(c, a, index);
    if v2 != 0 {
        let h = camera_of(c, a);
        call::<()>(
            c,
            F_MsCameraSetSplineFilter,
            &[h.into(), 0i32.into(), v2.into(), f.into(), v1.into()],
        );
    }
    0
}

pub fn native_605b_cam_set_spline2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let index = pop_int(c, a, ctx);
    let v2 = ms_atel_get_spline(c, a, index);
    if v2 != 0 {
        let h = camera_of(c, a);
        call::<()>(c, F_MsCameraSetSpline2, &[h.into(), 1i32.into(), v2.into(), v1.into()]);
    }
    0
}

game! {
    F_Native_605f_refResetShake => native_605f_ref_reset_shake(u32, u32, u32) -> i32;
    F_Native_6060_camResetShake => native_6060_cam_reset_shake(u32, u32, u32) -> i32;
    F_Native_6061_camResetScreenShake => native_6061_cam_reset_screen_shake(u32, u32, u32) -> i32;
    F_Native_6063_camWaitShake => native_6063_cam_wait_shake(u32, u32) -> i32;
    F_Native_6062_refWaitShake => native_6062_ref_wait_shake(u32, u32) -> i32;
    F_Native_6064_camWaitScreenShake => native_6064_cam_wait_screen_shake(u32, u32, u32);
    F_Native_6064_camWaitScreenShake_Poll => native_6064_cam_wait_screen_shake_poll(u32, u32) -> i32;
    F_MsAtelGetSpline => ms_atel_get_spline(u32, i32) -> u32;
    F_MsAtelCameraSpline => ms_atel_camera_spline(u32, u32, u32, i32) -> i32;
    F_Native_6046_camSetSpline => native_6046_cam_set_spline(u32, u32, u32) -> i32;
    F_Native_6047_refSetSpline => native_6047_ref_set_spline(u32, u32, u32) -> i32;
    F_Native_6048_camStartSpline => native_6048_cam_start_spline(u32, u32, u32) -> i32;
    F_Native_6049_camRegSpline => native_6049_cam_reg_spline(u32, u32, u32) -> i32;
    F_Native_604a_refStartSpline => native_604a_ref_start_spline(u32, u32, u32) -> i32;
    F_Native_604b_refRegSpline => native_604b_ref_reg_spline(u32, u32, u32) -> i32;
    F_MsSplineInit => ms_spline_init();
    F_MsSplineSet => ms_spline_set(i32, i32);
    F_MsSplineRegist => ms_spline_regist(i32, i32);
    F_Native_6059_refSetSplineFilter => native_6059_ref_set_spline_filter(u32, u32, u32) -> i32;
    F_Native_605a_refSetSplineFilter2 => native_605a_ref_set_spline_filter2(u32, u32, u32) -> i32;
    F_Native_605b_camSetSpline2 => native_605b_cam_set_spline2(u32, u32, u32) -> i32;
}
