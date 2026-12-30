//! Movie camera setup, spline point search and the SA decoder (tu_277, 0x254028-0x254a38).
use crate::prelude::*;

/// ScriptSpline fields.
mod script_spline {
    pub const COUNT: u32 = 0x0;
    pub const POINTS: u32 = 0x10;
}

/// MovieStrWork fields.
mod movie {
    pub const M0: u32 = 0x503e0;
    pub const M1: u32 = 0x50420;
    pub const M2: u32 = 0x50460;
    pub const M3: u32 = 0x504a0;
    pub const V0: u32 = 0x504e0;
    pub const V1: u32 = 0x504f0;
    pub const V2: u32 = 0x50500;
    pub const F50510: u32 = 0x50510;
    pub const W50528: u32 = 0x50528;
    pub const B5076C: u32 = 0x5076c;
    pub const B50773: u32 = 0x50773;
}

/// MsScreen fields.
mod screen {
    pub const F00: u32 = 0x00;
    pub const F04: u32 = 0x04;
    pub const F08: u32 = 0x08;
    pub const F0C: u32 = 0x0c;
    pub const F20: u32 = 0x20;
    pub const F24: u32 = 0x24;
}

pub fn native_d000_debug_ability_map(c: &mut Ctx, a: u32, _b: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    0
}

pub fn spline_get_near_point(c: &mut Ctx, sp: u32, x: f32, y: f32, z: f32, ox: u32, oy: u32, oz: u32, flag: i32) -> f32 {
    with_stack(c, 48, |c, buf| {
        let (p0, p1, p2) = (buf, buf + 16, buf + 32);
        let pts = c.word(sp + script_spline::POINTS);
        let count = c.int(sp + script_spline::COUNT);
        let step = fdiv(10.0, c.float(g_SplineNearLength));
        let calc = |c: &mut Ctx, dst: u32, t: f32| {
            if flag == 0 {
                call::<()>(c, F_TkMtCalcSpline, &[dst.into(), pts.into(), count.into(), t.into()]);
            } else {
                call::<()>(c, F_TkMtCalcSpline3, &[dst.into(), pts.into(), count.into(), t.into()]);
            }
        };
        let store = |c: &mut Ctx, src: u32| {
            let v = c.float(src);
            c.set_float(ox, v);
            let v = c.float(src + 4);
            c.set_float(oy, v);
            let v = c.float(src + 8);
            c.set_float(oz, v);
        };
        for i in 0..40i32 {
            let dt = fdiv(step, (i.wrapping_mul(i).wrapping_add(1)) as f32);

            let t = fsub(c.float(g_SplineNearT), dt);
            calc(c, p1, t);
            let dx = fsub(c.float(p1), x);
            let dy = fsub(c.float(p1 + 4), y);
            let dz = fsub(c.float(p1 + 8), z);
            let d1 = fadd(fadd(fmul(dx, dx), fmul(dy, dy)), fmul(dz, dz));

            let t = fadd(c.float(g_SplineNearT), dt);
            calc(c, p2, t);
            let dx = fsub(c.float(p2), x);
            let dy = fsub(c.float(p2 + 4), y);
            let dz = fsub(c.float(p2 + 8), z);
            let d2 = fadd(fadd(fmul(dx, dx), fmul(dy, dy)), fmul(dz, dz));

            let t = c.float(g_SplineNearT);
            calc(c, p0, t);
            let dx = fsub(c.float(p0), x);
            let dy = fsub(c.float(p0 + 4), y);
            let dz = fsub(c.float(p0 + 8), z);
            let d0 = fadd(fadd(fmul(dx, dx), fmul(dy, dy)), fmul(dz, dz));

            if feq(d1, d2) {
                store(c, p0);
                break;
            }
            if flt(d1, d2) {
                if flt(d1, d0) {
                    let v = fsub(c.float(g_SplineNearT), dt);
                    c.set_float(g_SplineNearT, v);
                    if flt(c.float(g_SplineNearT), 0.0) {
                        store(c, p0);
                        return fadd(c.float(g_SplineNearT), dt);
                    }
                    store(c, p1);
                } else {
                    store(c, p0);
                }
            } else if flt(d2, d0) {
                let v = fadd(c.float(g_SplineNearT), dt);
                c.set_float(g_SplineNearT, v);
                if flt(1.0, c.float(g_SplineNearT)) {
                    store(c, p0);
                    return fsub(c.float(g_SplineNearT), dt);
                }
                store(c, p2);
            } else {
                store(c, p0);
            }
        }
        c.float(g_SplineNearT)
    })
}

pub fn spline_get_near_point_init(c: &mut Ctx, sp: u32, x: f32, y: f32, z: f32, flag: i32) -> f32 {
    with_stack(c, 48, |c, buf| {
        let (p, prev, diff) = (buf, buf + 16, buf + 32);
        let (rx, ry, rz) = (x, y, z);
        c.set_int(g_SplineNearLength, 0);
        let mut t = c.float(g_SplineNearLength);
        c.set_float(g_SplineNearT, t);
        let pts = c.word(sp + script_spline::POINTS);
        let count = c.int(sp + script_spline::COUNT);
        let step = fdiv(1.0, (count.wrapping_mul(10)) as f32);
        let mut min_d2 = 999999.0f32;
        let calc = |c: &mut Ctx, dst: u32, t: f32| {
            if flag == 0 {
                call::<()>(c, F_TkMtCalcSpline, &[dst.into(), pts.into(), count.into(), t.into()]);
            } else {
                call::<()>(c, F_TkMtCalcSpline3, &[dst.into(), pts.into(), count.into(), t.into()]);
            }
        };
        calc(c, prev, t);
        loop {
            calc(c, p, t);
            let e0 = fsub(c.float(p), c.float(prev));
            c.set_float(diff, e0);
            let e1 = fsub(c.float(p + 4), c.float(prev + 4));
            c.set_float(diff + 4, e1);
            let e2 = fsub(c.float(p + 8), c.float(prev + 8));
            c.set_float(diff + 8, e2);
            let len = call::<f32>(c, F_sqrtf, &[fadd(fadd(fmul(e0, e0), fmul(e1, e1)), fmul(e2, e2)).into()]);
            let v = fadd(c.float(g_SplineNearLength), len);
            c.set_float(g_SplineNearLength, v);

            let e0 = fsub(c.float(p), rx);
            c.set_float(diff, e0);
            let e1 = fsub(c.float(p + 4), ry);
            c.set_float(diff + 4, e1);
            let e2 = fsub(c.float(p + 8), rz);
            c.set_float(diff + 8, e2);
            let d2 = fadd(fadd(fmul(e0, e0), fmul(e1, e1)), fmul(e2, e2));
            if flt(d2, min_d2) {
                min_d2 = d2;
                c.set_float(g_SplineNearT, t);
            }
            t = fadd(t, step);
            let v = c.float(p);
            c.set_float(prev, v);
            let v = c.float(p + 4);
            c.set_float(prev + 4, v);
            let v = c.float(p + 8);
            c.set_float(prev + 8, v);
            if flt(1.0, t) {
                break;
            }
        }
        spline_get_near_point(c, sp, rx, ry, rz, diff, diff + 4, diff + 8, flag)
    })
}

pub fn set_movie_matrix_sub(c: &mut Ctx, a: u32) {
    let depth = c.float(a + movie::F50510);
    c.set_float(g_MovieCameraScreenDepth, depth);
    call::<()>(c, F_MsCameraMatrix, &[
        (a + movie::M0).into(),
        (a + movie::V0).into(),
        (a + movie::V1).into(),
        (a + movie::V2).into(),
        0.0f32.into(),
    ]);
    let f = c.float(a + movie::F50510);
    call::<()>(c, F_MsSetCameraMatrix, &[
        f.into(),
        1i32.into(),
        (a + movie::M1).into(),
        (a + movie::M0).into(),
        (a + movie::V1).into(),
        (a + movie::V0).into(),
    ]);
    match c.i8(a + movie::B50773) {
        1 => {
            if c.int(a + movie::W50528) >= 0x406 {
                c.set_u8(a + movie::B50773, 2);
            }
        }
        2 => {
            call::<()>(c, F_yiRenderEnable, &[0x800i32.into()]);
            call::<()>(c, F_yiSetOverrideMatrix, &[(a + movie::M3).into(), (a + movie::M2).into()]);
        }
        _ => {}
    }
    for i in 0..16u32 {
        let v = c.float(a + movie::M0 + i * 4);
        c.set_float(a + movie::M2 + i * 4, v);
        let v = c.float(a + movie::M1 + i * 4);
        c.set_float(a + movie::M3 + i * 4, v);
    }
}

pub fn set_movie_camera_data(c: &mut Ctx, a0: u32, a1: i32, a2: i32, a3: u32) {
    let scr = ms_screen;
    let f20 = a1 as f32;
    let pi = 3.1415f32;
    let d180 = 180.0f32;
    let f4 = 4.0f32;
    let aspect = fdiv(fmul(a2 as f32, f4), fmul(f20, 3.0));
    let fov = c.float(a0 + 9 * 4);
    let prod = fmul(fov, pi);
    let fov = fdiv(prod, d180);
    let half = fmul(fov, 0.5);
    let t = call::<f32>(c, F_tanf, &[half.into()]);

    if c.i8(a3 + movie::B5076C) == 0 {
        c.set_float(a3 + movie::F50510, 1024.0);
    } else {
        let v = fdiv(fmul(f20, 0.5), t);
        c.set_float(a3 + movie::F50510, v);
    }
    let d = c.float(a3 + movie::F50510);
    let sx = fdiv(f20, fmul(fadd(d, d), t));
    let sx_aspect = fmul(sx, aspect);
    let f20s = c.float(scr + screen::F20);
    let f24s = c.float(scr + screen::F24);
    let f00s = c.float(scr + screen::F00);
    let f04s = c.float(scr + screen::F04);
    let f08s = c.float(scr + screen::F08);
    let f0cs = c.float(scr + screen::F0C);
    call::<()>(c, F_sceVu0ViewScreenMatrix, &[
        (a3 + movie::M1).into(),
        d.into(),
        sx.into(),
        sx_aspect.into(),
        f20s.into(),
        f24s.into(),
        f00s.into(),
        f04s.into(),
        f08s.into(),
        f0cs.into(),
    ]);

    let v = c.float(a0);
    c.set_float(a3 + movie::V0, v);
    let v = -c.float(a0 + 4);
    c.set_float(a3 + movie::V0 + 4, v);
    let v = -c.float(a0 + 8);
    c.set_float(a3 + movie::V0 + 8, v);
    c.set_float(a3 + movie::V0 + 12, 1.0);

    let v = c.float(a0 + 12);
    c.set_float(a3 + movie::V1, v);
    let v = -c.float(a0 + 16);
    c.set_float(a3 + movie::V1 + 4, v);
    let v = -c.float(a0 + 20);
    c.set_float(a3 + movie::V1 + 8, v);
    c.set_float(a3 + movie::V1 + 12, 1.0);

    let v = fsub(c.float(a0 + 24), c.float(a0));
    c.set_float(a3 + movie::V2, v);
    let v = -fsub(c.float(a0 + 28), c.float(a0 + 4));
    c.set_float(a3 + movie::V2 + 4, v);
    let v = -fsub(c.float(a0 + 32), c.float(a0 + 8));
    c.set_float(a3 + movie::V2 + 8, v);
    c.set_float(a3 + movie::V2 + 12, 1.0);
}

pub fn sa_meth00dec(c: &mut Ctx, p: u32, dst: u32, out: u32) -> i32 {
    let len = (c.u8(p + 1) as i32)
        .wrapping_add((c.u8(p + 2) as i32) << 8)
        .wrapping_add((c.u8(p + 3) as i32) << 16)
        .wrapping_add((c.u8(p + 4) as i32) << 24);
    call::<u32>(c, F_memcpy, &[dst.into(), (p + 5).into(), (len as u32).into()]);
    c.set_int(out, len);
    len
}

pub fn sa_decode(c: &mut Ctx, dst: u32, p: u32) -> i32 {
    with_stack(c, 4, |c, out| {
        let method = c.word(g_SaDecodeMethods + (c.u8(p) as u32) * 4);
        call::<i32>(c, method, &[p.into(), dst.into(), out.into()]);
        c.int(out)
    })
}

pub fn sa_get_decode_size(c: &mut Ctx, p: u32) -> i32 {
    if c.u8(p) != 1 {
        call::<()>(c, F_movie_err, &[g_SaDecodeAssertZeroStr.into(), g_SaDecodeSrcFileName.into(), 0x40i32.into()]);
    }
    (c.u8(p + 1) as i32)
        .wrapping_add((c.u8(p + 2) as i32) << 8)
        .wrapping_add((c.u8(p + 3) as i32) << 16)
        .wrapping_add((c.u8(p + 4) as i32) << 24)
}

game! {
    F_Native_d000_DebugAbilityMap => native_d000_debug_ability_map(u32, u32, u32) -> i32;
    F_spline_get_near_point => spline_get_near_point(u32, f32, f32, f32, u32, u32, u32, i32) -> f32;
    F_spline_get_near_point_init => spline_get_near_point_init(u32, f32, f32, f32, i32) -> f32;
    F_set_movie_matrix_sub => set_movie_matrix_sub(u32);
    F_set_movie_camera_data => set_movie_camera_data(u32, i32, i32, u32);
    F_sa_meth00dec => sa_meth00dec(u32, u32, u32) -> i32;
    F_sa_decode => sa_decode(u32, u32) -> i32;
    F_sa_get_decode_size => sa_get_decode_size(u32) -> i32;
}
