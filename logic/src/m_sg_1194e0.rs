//! Sg camera: look vector, camera position and reference, screen and view matrices, camera control (tu_026, 0x1194e0-0x119f30).
use crate::prelude::*;

const PI: f32 = 3.141592;

/// PI / 180 (degrees to radians step used by the camera).
fn deg_step() -> f32 {
    fdiv(PI, 180.0)
}

/// dst += v, as float.
fn add_to(c: &mut Ctx, dst: u32, v: f32) {
    let x = fadd(c.float(dst), v);
    c.set_float(dst, x);
}

/// Wraps an angle into [-PI, PI].
fn wrap_angle(c: &mut Ctx, a: u32) {
    if flt(PI, c.float(a)) {
        let x = fsub(c.float(a), fmul(PI, 2.0));
        c.set_float(a, x);
    }
    if flt(c.float(a), -PI) {
        let x = fadd(c.float(a), fmul(PI, 2.0));
        c.set_float(a, x);
    }
}

pub fn sg_get_look_vector(c: &mut Ctx, out: u32) -> u32 {
    let x = fsub(c.float(g_SgCameraRef), c.float(g_SgCameraPos));
    c.set_float(g_SgLookVector, x);
    let y = fsub(c.float(g_SgCameraRef + 4), c.float(g_SgCameraPos + 4));
    c.set_float(g_SgLookVector + 4, y);
    let z = fsub(c.float(g_SgCameraRef + 8), c.float(g_SgCameraPos + 8));
    c.set_float(g_SgLookVector + 8, z);
    if out != 0 {
        for k in [0u32, 4, 8, 12] {
            let w = c.word(g_SgLookVector + k);
            c.set_word(out + k, w);
        }
    }
    g_SgLookVector
}

pub fn sg_camera_get_pos(c: &mut Ctx, out: u32) -> u32 {
    if out != 0 {
        call::<()>(c, F_MsCameraGetPosNow, &[1i32.into(), g_SgCameraPos.into()]);
        for k in [0u32, 4, 8] {
            let v = c.float(g_SgCameraPos + k);
            c.set_float(out + k, v);
        }
    }
    g_SgCameraPos
}

pub fn sg_camera_get_ref(c: &mut Ctx, dst: u32) -> u32 {
    if dst != 0 {
        for k in [0u32, 4, 8] {
            let v = c.float(g_SgCameraRef + k);
            c.set_float(dst + k, v);
        }
    }
    g_SgCameraRef
}

pub fn sg_set_screen_center(c: &mut Ctx, x: i32, y: i32) {
    let cx = fadd(x.wrapping_sub(0x100) as f32, 2048.0);
    c.set_float(g_SgScreenCenterX, cx);
    let cy = fadd(y.wrapping_sub(0xD0) as f32, 2048.0);
    c.set_float(g_SgScreenCenterY, cy);
}

pub fn func_00119628(_c: &mut Ctx) {}

pub fn sg_calc_screen_matrix(c: &mut Ctx) {
    let dpt: f32 = call(c, F_MsCameraGetScrDpt, &[]);
    let cx = c.float(g_SgScreenCenterX);
    let cy = c.float(g_SgScreenCenterY);
    // The ninth float argument goes on the stack (f12-f19 hold the first eight).
    with_stack(c, 16, |c, p| {
        c.set_float(p, 65536.0);
        call::<()>(
            c,
            F_MsSetScreen,
            &[
                0i32.into(),
                dpt.into(),
                0.8f32.into(),
                fdiv(14.0, 15.0).into(),
                cx.into(),
                cy.into(),
                1.0f32.into(),
                16770000.0f32.into(),
                1.0f32.into(),
            ],
        );
    });
}

pub fn sg_calc_camera_matrix(c: &mut Ctx) {
    let h: i32 = call(c, F_MsCameraGet, &[6i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_MsCameraSetRect, &[h.into(), 0i32.into(), g_SgCameraRef.into()]);
    call::<()>(c, F_MsCameraSetRect, &[h.into(), 1i32.into(), g_SgCameraPos.into()]);
}

/// Writes the view clip matrix at `m` (float[4][4]).
pub fn sg_calc_view_clip_matrix(c: &mut Ctx, m: u32, mode: i32) {
    let dpt: f32 = call(c, F_MsCameraGetScrDpt, &[]);
    let far = 16770000.0f32;
    let (near, w) = if mode != 0 { (1.0f32, 3000.0f32) } else { (1.0f32, 500.0f32) };
    call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);
    let hw = fdiv(fmul(near, w), dpt);
    let s = fdiv(fmul(near, 2.0), fmul(hw, 2.0));
    c.set_float(m + 0x2c, 1.0); // m[2][3]
    c.set_float(m + 0x3c, 0.0); // m[3][3]
    c.set_float(m + 0x28, fdiv(fadd(far, near), fsub(far, near))); // m[2][2]
    c.set_float(m + 0x38, fdiv(fmul(fmul(far, near), -2.0), fsub(far, near))); // m[3][2]
    c.set_float(m, s); // m[0][0]
    c.set_float(m + 0x14, s); // m[1][1]
}

pub fn sg_init_camera(c: &mut Ctx) {
    c.set_int(g_SgCameraFrameCount, 0);
    c.set_float(g_SgCameraDistance, 50.0);
    c.set_float(g_SgCameraDistanceTarget, 50.0);
}

pub fn sg_camera_get_yaw(c: &mut Ctx) -> f32 {
    call::<f32>(c, F_MsCameraGetYaw, &[])
}

pub fn sg_set_mouse_camera_enable(c: &mut Ctx, v: i32) {
    c.set_int(g_SgMouseCameraEnable, v);
}

pub fn sg_control_camera(c: &mut Ctx) {
    let mut ry = c.u8(g_SgPadRightStickY) as i32;
    if ry > 80 && ry < 176 {
        ry = 128;
    }
    let pitch = c.int(g_SgMouseCameraPitchStep) as f32;
    let a0 = fadd(c.float(g_SgCameraAngle), fdiv(fmul(pitch, deg_step()), 60.0));
    c.set_float(g_SgCameraAngle, a0);
    c.set_int(g_SgMouseCameraPitchStep, 0);
    let a0 = fsub(c.float(g_SgCameraAngle), fdiv(fmul((ry - 128) as f32, deg_step()), 12.0));
    c.set_float(g_SgCameraAngle, a0);

    let mut rx = c.u8(g_SgPadRightStickX) as i32;
    if rx > 80 && rx < 176 {
        rx = 128;
    }
    let yaw = c.int(g_SgMouseCameraYawStep) as f32;
    let a1 = fadd(c.float(g_SgCameraAngle + 4), fdiv(fmul(yaw, deg_step()), 60.0));
    c.set_float(g_SgCameraAngle + 4, a1);
    let a1 = fsub(c.float(g_SgCameraAngle + 4), fdiv(fmul((rx - 128) as f32, deg_step()), 12.0));
    c.set_float(g_SgCameraAngle + 4, a1);

    wrap_angle(c, g_SgCameraAngle);
    wrap_angle(c, g_SgCameraAngle + 4);

    if c.i8(ffx_debugmode) != 0 && (c.int(g_SgPadHeld) & 0x100) != 0 {
        let sel: i8 = call(c, F_Sg_CaptureGetSelect, &[]);
        if sel != 0 {
            call::<()>(c, F_Sg_CaptureEnable, &[]);
        }
    }

    let lr: i8 = call(c, F_Sg_GetLRButtonMode, &[]);
    if lr != 0 {
        let held = c.int(g_SgPadHeld);
        if (held & 2) != 0 {
            add_to(c, g_SgCameraRefOffset + 4, 0.2);
        }
        if (held & 8) != 0 {
            add_to(c, g_SgCameraRefOffset + 4, -0.2);
        }
        if (held & 1) != 0 {
            add_to(c, g_SgCameraDistanceTarget, 0.4);
        }
        if (held & 4) != 0 {
            add_to(c, g_SgCameraDistanceTarget, -0.4);
        }
    }

    if (c.int(g_SgPadPressed) & 0x400) != 0 {
        let n = c.int(g_SgCameraFrameCount).wrapping_add(1);
        c.set_int(g_SgCameraFrameCount, n);
        let target = match (n & 0xFF) % 6 {
            0 => 50.0,
            1 => 100.0,
            2 => 180.0,
            3 => 250.0,
            4 => 1000.0,
            _ => 30.0,
        };
        c.set_float(g_SgCameraDistanceTarget, target);
    }
}

pub fn sg_camera_set_player(c: &mut Ctx) {
    let dist = c.float(g_SgCameraDistance);
    let target = c.float(g_SgCameraDistanceTarget);
    c.set_float(g_SgCameraDistance, fsub(dist, fmul(fsub(dist, target), 0.125)));

    let found: i32 = call(c, F_Sg_GetPlayerPos, &[g_SgCameraRef.into()]);
    if found != 0 {
        c.set_float(g_SgCameraRef, 0.0);
        c.set_float(g_SgCameraRef + 4, 0.0);
        c.set_float(g_SgCameraRef + 8, 0.0);
    }
    let p: u32 = call(c, F_Sg_GetPlayer, &[]);
    if p != 0 {
        let _: i8 = call(c, F_Ch_GetFieldMode, &[p.into()]);
    }
    add_to(c, g_SgCameraRef + 4, -10.0);
    let o0 = c.float(g_SgCameraRefOffset);
    add_to(c, g_SgCameraRef, o0);
    let o1 = c.float(g_SgCameraRefOffset + 4);
    add_to(c, g_SgCameraRef + 4, o1);
    let o2 = c.float(g_SgCameraRefOffset + 8);
    add_to(c, g_SgCameraRef + 8, o2);

    let half = fdiv(PI, 2.0);
    if flt(half, c.float(g_SgCameraAngle)) {
        c.set_float(g_SgCameraAngle, half);
    }
    if flt(c.float(g_SgCameraAngle), -half) {
        c.set_float(g_SgCameraAngle, -half);
    }
    if flt(c.float(g_SgCameraDistance), 1.0) {
        c.set_float(g_SgCameraDistance, 1.0);
    }

    let a0 = c.float(g_SgCameraAngle);
    let a1 = c.float(g_SgCameraAngle + 4);
    let mut v = [0.0f32; 3];
    v[1] = (a0 as f64).sin() as f32;
    let cc = (a0 as f64).cos() as f32;
    v[0] = ((a1 as f64).sin() * (cc as f64)) as f32;
    v[2] = ((a1 as f64).cos() * (cc as f64)) as f32;
    let dist = c.float(g_SgCameraDistance);
    v[0] = fmul(v[0], -dist);
    v[1] = fmul(v[1], -dist);
    v[2] = fmul(v[2], -dist);
    for k in 0..3 {
        let r = c.float(g_SgCameraRef + 4 * k as u32);
        c.set_float(g_SgCameraPos + 4 * k as u32, fadd(r, v[k]));
    }
    sg_calc_camera_matrix(c);
}

game! {
    F_Sg_GetLookVector => sg_get_look_vector(u32) -> u32;
    F_Sg_CameraGetPos => sg_camera_get_pos(u32) -> u32;
    F_Sg_CameraGetRef => sg_camera_get_ref(u32) -> u32;
    F_Sg_SetScreenCenter => sg_set_screen_center(i32, i32);
    F_func_00119628 => func_00119628();
    F_Sg_CalcScreenMatrix => sg_calc_screen_matrix();
    F_Sg_CalcCameraMatrix => sg_calc_camera_matrix();
    F_Sg_CalcViewClipMatrix => sg_calc_view_clip_matrix(u32, i32);
    F_Sg_InitCamera => sg_init_camera();
    F_Sg_CameraGetYaw => sg_camera_get_yaw() -> f32;
    F_Sg_SetMouseCameraEnable => sg_set_mouse_camera_enable(i32);
    F_Sg_ControlCamera => sg_control_camera();
    F_Sg_CameraSetPlayer => sg_camera_set_player();
}
