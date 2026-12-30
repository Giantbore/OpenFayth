//! TK math and table helpers: sync table, angles, sine table, 4x4 matrices, vectors, segments and quaternions.
use crate::prelude::*;

const PI_F: f32 = 3.1415927;
const TWO_PI_F: f32 = 6.2831855;
const HALF_PI_F: f32 = 1.5707964;
/// Table parallel to g_TkSyncHTable (C name D_0078B138: the address is in the name).
const D_0078B138: u32 = 0x0078B138;

/// Address of m[i][j] in a 4x4 float matrix (row i, column j).
fn cell(m: u32, i: u32, j: u32) -> u32 {
    m + (i * 4 + j) * 4
}

/// __builtin_fabsf: clears the sign bit.
fn builtin_fabs(x: f32) -> f32 {
    f32::from_bits(x.to_bits() & 0x7fff_ffff)
}

pub fn tk_set_sync_h(c: &mut Ctx, unused: i32, b: u16, idx: i32) {
    c.set_int(g_TkSyncHTable.wrapping_add((idx as u32).wrapping_mul(4)), b as i32);
    c.set_int(D_0078B138.wrapping_add((idx as u32).wrapping_mul(4)), -1);
}

pub fn tk_init_pad_stub(c: &mut Ctx) {}

pub fn tk_sync_v_stub(c: &mut Ctx) {}

pub fn tk_restart_sync_h(c: &mut Ctx, v: i32) {}

pub fn tk_flush_sync_h(c: &mut Ctx, v: i32) {}

pub fn tk_get_sync_h(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_TkSyncHTable.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn tk_init_work_stub(c: &mut Ctx) {}

pub fn ci_sin(c: &mut Ctx, x: f32) -> f32 {
    call::<f32>(c, F_sinf, &[x.into()])
}

pub fn ci_cos(c: &mut Ctx, x: f32) -> f32 {
    call::<f32>(c, F_cosf, &[x.into()])
}

pub fn ci_tan(c: &mut Ctx, x: f32) -> f32 {
    call::<f32>(c, F_tanf, &[x.into()])
}

pub fn tk_mt_square_add(c: &mut Ctx, x: f32, y: f32, z: f32) -> f32 {
    fadd(fadd(fmul(x, x), fmul(y, y)), fmul(z, z))
}

pub fn tk_mt_square_root(c: &mut Ctx, v: f32) -> f32 {
    fsqrt(v)
}

pub fn tk_normal_f_vector(c: &mut Ctx, a: u32) {
    call::<()>(c, F_sceVu0Normalize, &[a.into(), a.into()]);
}

pub fn math_wrap_angle_floor(c: &mut Ctx, x: f32) -> f32 {
    let t0 = fadd(x, PI_F);
    let q = fdiv(t0, TWO_PI_F);
    let fl = call::<f32>(c, F_floorf, &[q.into()]);
    let t = fsub(t0, fmul(fl, TWO_PI_F));
    fsub(t, PI_F)
}

pub fn math_wrap_angle(c: &mut Ctx, a: f32) -> f32 {
    let mut v = a;
    while flt(v, -PI_F) {
        v = fadd(v, TWO_PI_F);
    }
    while flt(PI_F, v) {
        v = fsub(v, TWO_PI_F);
    }
    v
}

pub fn math_clamp_pi(c: &mut Ctx, x: f32) -> f32 {
    let mut x = x;
    if flt(x, -PI_F) {
        x = -PI_F;
    }
    if flt(PI_F, x) {
        x = PI_F;
    }
    x
}

pub fn ci_atan2(c: &mut Ctx, y: f32, x: f32) -> f32 {
    call::<f32>(c, F_atan2f, &[y.into(), x.into()])
}

pub fn ci_atan(c: &mut Ctx, value: f32) -> f32 {
    ci_atan2(c, value, 1.0)
}

pub fn math_sin_table(c: &mut Ctx, a: i32) -> i32 {
    let a = a & 0x7fff;
    if a < 0x2000 {
        return c.u16(g_MathSinQuarterTable + a as u32 * 2) as i32;
    }
    if a < 0x4000 {
        return c.u16(g_MathSinQuarterTable + (0x3fff - a) as u32 * 2) as i32;
    }
    let a = a - 0x4000;
    if a < 0x2000 {
        return -(c.u16(g_MathSinQuarterTable + a as u32 * 2) as i32);
    }
    -(c.u16(g_MathSinQuarterTable + (0x3fff - a) as u32 * 2) as i32)
}

pub fn math_sin_table2(c: &mut Ctx, a: i32) -> i32 {
    math_sin_table(c, a)
}

pub fn math_cos_table(c: &mut Ctx, a: i32) -> i32 {
    math_sin_table(c, a.wrapping_add(0x2000))
}

pub fn math_atan2_xz(c: &mut Ctx, a: f32, b: f32, cc: f32, d: f32) -> f32 {
    let dx = fsub(cc, a);
    let dy = fsub(d, b);
    if feq(builtin_fabs(dx), 0.0) {
        if fle(0.0, dy) {
            return HALF_PI_F;
        }
        return -HALF_PI_F;
    }
    if feq(builtin_fabs(dy), 0.0) {
        if fle(0.0, dx) {
            return c.float(g_MathAtan2XZZeroAngle);
        }
        return PI_F;
    }
    call::<f32>(c, F_atan2f, &[dy.into(), dx.into()])
}

pub fn math_yaw_pitch_to(c: &mut Ctx, out0: u32, out1: u32, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32) {
    let ox2 = x2;
    let oz2 = z2;
    let x2 = fsub(x2, x1);
    let z2 = fsub(z2, z1);
    let r0 = math_atan2_xz(c, x1, z1, ox2, oz2);
    let r1 = math_atan2_xz(c, 0.0, y1, fsqrt(fadd(fmul(x2, x2), fmul(z2, z2))), y2);
    c.set_float(out0, r0);
    c.set_float(out1, r1);
}

pub fn math_min_abs(c: &mut Ctx, a: f32, b: f32) -> f32 {
    let a = builtin_fabs(a);
    let mut r = b;
    if flt(a, r) {
        r = a;
    }
    r
}

pub fn math_angle_step_to(c: &mut Ctx, a: f32, b: f32, cc: f32) -> f32 {
    let t = fadd(a, cc);
    let p = fmul(fsub(a, b), fsub(t, b));
    let r = if feq(p, 0.0) {
        b
    } else if flt(0.0, p) {
        t
    } else {
        b
    };
    math_wrap_angle(c, r)
}

pub fn math_angle_step_mode(c: &mut Ctx, mode: i32, a: f32, b: f32, cc: f32) -> f32 {
    match mode {
        1 => math_angle_step_to(c, a, b, cc),
        2 => math_angle_step_to(c, a, b, -cc),
        _ => call::<f32>(c, F_Math_AngleStep, &[a.into(), b.into(), cc.into()]),
    }
}

pub fn math_facing_within(c: &mut Ctx, a: f32, b: f32, cc: f32, d: f32, e: f32, f: f32) -> i32 {
    let r = math_atan2_xz(c, cc, d, e, f);
    let r = math_wrap_angle(c, fsub(r, a));
    if flt(math_min_abs(c, r, b), b) {
        return 1;
    }
    0
}

pub fn math_in_radius(c: &mut Ctx, w: f32, x: f32, y: f32, z: f32) -> i32 {
    if fle(fadd(fadd(fmul(x, x), fmul(y, y)), fmul(z, z)), fmul(w, w)) {
        return 1;
    }
    0
}

pub fn math_angle_to_15bits(c: &mut Ctx, x: f32) -> i32 {
    let mut a = math_wrap_angle(c, x);
    if flt(a, 0.0) {
        a = fadd(a, TWO_PI_F);
    }
    ftoi(fdiv(fmul(a, 32768.0), TWO_PI_F)) & 0x7fff
}

pub fn math_angle_to_12bits(c: &mut Ctx, x: f32) -> i32 {
    let mut a = math_wrap_angle(c, x);
    if flt(a, 0.0) {
        a = fadd(a, TWO_PI_F);
    }
    ftoi(fdiv(fmul(a, 4096.0), TWO_PI_F)) & 0xfff
}

pub fn math_angle_from_15bits(c: &mut Ctx, a: i32) -> f32 {
    math_wrap_angle(c, fmul(fmul((a & 0x7fff) as f32, TWO_PI_F), 0.000030517578125_f32))
}

pub fn math_angle_from_12bits(c: &mut Ctx, a: i32) -> f32 {
    math_wrap_angle(c, fmul(fmul((a & 0xfff) as f32, TWO_PI_F), 0.000244140625_f32))
}

pub fn math_unit_matrix(c: &mut Ctx, m: u32) {
    let one = 1.0_f32;
    for i in 0..4u32 {
        for j in 0..4u32 {
            c.set_float(cell(m, i, j), 0.0);
        }
    }
    for i in 0..4u32 {
        c.set_float(cell(m, i, i), one);
    }
}

pub fn math_transpose_matrix(c: &mut Ctx, m: u32) {
    let mut t = [[0.0_f32; 4]; 4];
    for i in 0..4u32 {
        for j in 0..4u32 {
            t[i as usize][j as usize] = c.float(cell(m, i, j));
        }
    }
    for i in 0..4u32 {
        for j in 0..4u32 {
            c.set_float(cell(m, j, i), t[i as usize][j as usize]);
        }
    }
}

pub fn math_rot_z_matrix(c: &mut Ctx, m: u32, angle: i32) {
    let a = angle as f32;
    let s = call::<f32>(c, F_sinf, &[a.into()]);
    let cs = call::<f32>(c, F_cosf, &[a.into()]);
    math_unit_matrix(c, m);
    c.set_float(cell(m, 0, 0), cs);
    c.set_float(cell(m, 0, 1), -s);
    c.set_float(cell(m, 1, 0), s);
    c.set_float(cell(m, 1, 1), cs);
    math_transpose_matrix(c, m);
}

pub fn math_rot_y_matrix(c: &mut Ctx, m: u32, angle: i32) {
    let a = angle as f32;
    let s = call::<f32>(c, F_sinf, &[a.into()]);
    let cs = call::<f32>(c, F_cosf, &[a.into()]);
    math_unit_matrix(c, m);
    c.set_float(cell(m, 0, 0), cs);
    c.set_float(cell(m, 2, 0), -s);
    c.set_float(cell(m, 0, 2), s);
    c.set_float(cell(m, 2, 2), cs);
    math_transpose_matrix(c, m);
}

pub fn math_rot_x_matrix(c: &mut Ctx, m: u32, angle: i32) {
    let a = angle as f32;
    let s = call::<f32>(c, F_sinf, &[a.into()]);
    let cs = call::<f32>(c, F_cosf, &[a.into()]);
    math_unit_matrix(c, m);
    c.set_float(cell(m, 1, 1), cs);
    c.set_float(cell(m, 1, 2), -s);
    c.set_float(cell(m, 2, 1), s);
    c.set_float(cell(m, 2, 2), cs);
    math_transpose_matrix(c, m);
}

/// The result is computed and discarded, as in the C code: only the reads happen.
pub fn math_apply_matrix_discard(c: &mut Ctx, unused: u32, m: u32, v: u32) {
    let mut t = [0.0_f32; 4];
    for i in 0..4u32 {
        let p0 = fmul(c.float(m + i * 4), c.float(v));
        let p1 = fmul(c.float(m + i * 4 + 16), c.float(v + 4));
        let p2 = fmul(c.float(m + i * 4 + 32), c.float(v + 8));
        let p3 = fmul(c.float(m + i * 4 + 48), c.float(v + 12));
        t[i as usize] = fadd(fadd(fadd(p0, p1), p2), p3);
    }
    let _ = t;
}

/// The result is computed and discarded, as in the C code: only the reads happen.
pub fn math_mul_matrix_discard(c: &mut Ctx, unused: u32, a: u32, b: u32) {
    let mut t = [[0.0_f32; 4]; 4];
    for i in 0..4u32 {
        for j in 0..4u32 {
            let p0 = fmul(c.float(cell(a, 0, j)), c.float(cell(b, i, 0)));
            let p1 = fmul(c.float(cell(a, 1, j)), c.float(cell(b, i, 1)));
            let p2 = fmul(c.float(cell(a, 2, j)), c.float(cell(b, i, 2)));
            let p3 = fmul(c.float(cell(a, 3, j)), c.float(cell(b, i, 3)));
            t[j as usize][i as usize] = fadd(fadd(fadd(p0, p1), p2), p3);
        }
    }
    let _ = t;
}

pub fn math_polar_to_vector(c: &mut Ctx, out: u32, a: f32, b: f32, cc: f32) {
    let mut a = a;
    let mut angle_b = b;
    let mut angle_c = math_wrap_angle(c, cc);
    if flt(HALF_PI_F, angle_c) {
        angle_b = fadd(angle_b, PI_F);
        angle_c = fsub(PI_F, angle_c);
    }
    if flt(angle_c, -HALF_PI_F) {
        angle_b = fadd(angle_b, PI_F);
        angle_c = fadd(angle_c, PI_F);
    }
    angle_b = math_wrap_angle(c, angle_b);
    let component_y = fmul(ci_sin(c, angle_c), a);
    c.set_float(out + 12, 1.0);
    c.set_float(out + 4, component_y);
    a = fmul(a, ci_cos(c, angle_c));
    let x = fmul(ci_cos(c, angle_b), a);
    c.set_float(out, x);
    let z = fmul(ci_sin(c, angle_b), a);
    c.set_float(out + 8, z);
}

/// Same as the C code: the spline evaluation is done by TkMtCalcSplineAt (mode 1 = point).
pub fn tk_mt_calc_spline(c: &mut Ctx, out: u32, pts: u32, n: i32, t: f32) {
    call::<()>(c, F_TkMtCalcSplineAt, &[out.into(), pts.into(), n.into(), 1i32.into(), t.into()]);
}

pub fn tk_mt_calc_spline_tangent(c: &mut Ctx, out: u32, pts: u32, n: i32, t: f32) {
    call::<()>(c, F_TkMtCalcSplineAt, &[out.into(), pts.into(), n.into(), 0i32.into(), t.into()]);
}

pub fn tk_mt_calc_spline3(c: &mut Ctx, out: u32, pts: u32, n: i32, t: f32) {
    call::<()>(c, F_TkMtCalcSpline3At, &[out.into(), pts.into(), n.into(), 1i32.into(), t.into()]);
}

pub fn tk_mt_calc_spline3_tangent(c: &mut Ctx, out: u32, pts: u32, n: i32, t: f32) {
    call::<()>(c, F_TkMtCalcSpline3At, &[out.into(), pts.into(), n.into(), 0i32.into(), t.into()]);
}

pub fn math_segments_cross(c: &mut Ctx, p0: u32, p1: u32, p2: u32, p3: u32) -> i32 {
    let x0 = c.float(p0);
    let z0 = c.float(p0 + 8);
    let x1 = c.float(p1);
    let z1 = c.float(p1 + 8);
    let x2 = c.float(p2);
    let z2 = c.float(p2 + 8);
    let x3 = c.float(p3);
    let z3 = c.float(p3 + 8);
    let mut s1 = fmul(x0, z1);
    s1 = fadd(s1, fmul(x1, z2));
    s1 = fadd(s1, fmul(x2, z0));
    s1 = fsub(s1, fmul(x0, z2));
    s1 = fsub(s1, fmul(x1, z0));
    s1 = fsub(s1, fmul(x2, z1));
    let mut s2 = fmul(x0, z1);
    s2 = fadd(s2, fmul(x1, z3));
    s2 = fadd(s2, fmul(x3, z0));
    s2 = fsub(s2, fmul(x0, z3));
    s2 = fsub(s2, fmul(x1, z0));
    s2 = fsub(s2, fmul(x3, z1));
    if fle(fmul(s1, s2), 0.0) {
        let mut s3 = fmul(x2, z3);
        s3 = fadd(s3, fmul(x3, z0));
        s3 = fadd(s3, fmul(x0, z2));
        s3 = fsub(s3, fmul(x2, z0));
        s3 = fsub(s3, fmul(x3, z2));
        s3 = fsub(s3, fmul(x0, z3));
        let mut s4 = fmul(x2, z3);
        s4 = fadd(s4, fmul(x3, z1));
        s4 = fadd(s4, fmul(x1, z2));
        s4 = fsub(s4, fmul(x2, z1));
        s4 = fsub(s4, fmul(x3, z2));
        s4 = fsub(s4, fmul(x1, z3));
        if fle(fmul(s3, s4), 0.0) {
            if flt(0.0, s2) {
                return 1;
            }
            return -1;
        }
    }
    0
}

pub fn math_cross_height_gap(c: &mut Ctx, p0: u32, p1: u32, p2: u32, p3: u32) -> f32 {
    let x0 = c.float(p0);
    let z0 = c.float(p0 + 8);
    let x2 = c.float(p2);
    let z2 = c.float(p2 + 8);
    let dx1 = c.float(p1);
    let dz1 = c.float(p1 + 8);
    let dx2 = c.float(p3);
    let dz2 = c.float(p3 + 8);
    let dx1 = fsub(dx1, x0);
    let dz1 = fsub(dz1, z0);
    let dx2 = fsub(dx2, x2);
    let dz2 = fsub(dz2, z2);
    let t = fsub(fmul(dx1, dz2), fmul(dx2, dz1));
    let x2 = fsub(x2, x0);
    let z2 = fsub(z2, z0);
    let ret: f32;
    if !feq(t, 0.0) {
        let t = fdiv(fsub(fmul(x2, dz1), fmul(dx1, z2)), t);
        let s = if !feq(dx1, 0.0) {
            fdiv(fadd(fmul(dx2, t), x2), dx1)
        } else {
            fdiv(fadd(fmul(dz2, t), z2), dz1)
        };
        let y2 = c.float(p2 + 4);
        let h1 = fadd(fmul(fsub(c.float(p3 + 4), y2), t), y2);
        let y0 = c.float(p0 + 4);
        let h2 = fadd(fmul(fsub(c.float(p1 + 4), y0), s), y0);
        let d = fsub(h1, h2);
        ret = call::<f32>(c, F_fabsf, &[d.into()]);
    } else {
        ret = -1.0;
    }
    ret
}

pub fn math_angle_to_degrees(c: &mut Ctx, fparg0: f32) {
    let mut v = fmul(math_wrap_angle(c, fparg0), 57.295776_f32);
    while flt(360.0, v) {
        v = fsub(v, 360.0);
    }
    while flt(v, 0.0) {
        v = fadd(v, 360.0);
    }
    let _ = v;
}

pub fn tk_deg_to_rad(c: &mut Ctx, angle: f32) -> f32 {
    math_wrap_angle(c, fmul(angle, 0.01745329238474369_f32))
}

pub fn math_quaternion_to_matrix(c: &mut Ctx, m: u32, q: u32) {
    let w = c.float(q);
    let x = c.float(q + 4);
    let y = c.float(q + 8);
    let z = c.float(q + 8);
    let ww = fmul(w, w);
    let xx = fmul(x, x);
    let yy = fmul(y, y);
    let zz = fmul(z, z);
    let xy = fmul(x, y);
    let xw = fmul(x, w);
    let zw = fmul(z, w);
    let yz2 = fmul(fmul(y, z), 2.0);
    c.set_float(cell(m, 0, 0), fsub(fsub(fadd(ww, xx), yy), zz));
    c.set_float(cell(m, 0, 1), fsub(fmul(xy, 2.0), fmul(zw, 2.0)));
    c.set_float(cell(m, 0, 2), fadd(fmul(xy, 2.0), fmul(zw, 2.0)));
    c.set_float(cell(m, 0, 3), 0.0);
    c.set_float(cell(m, 1, 0), fadd(fmul(xy, 2.0), fmul(zw, 2.0)));
    c.set_float(cell(m, 1, 1), fsub(fadd(fsub(ww, xx), yy), zz));
    c.set_float(cell(m, 1, 2), fsub(yz2, fmul(xw, 2.0)));
    c.set_float(cell(m, 1, 3), 0.0);
    c.set_float(cell(m, 2, 0), fsub(fmul(xy, 2.0), fmul(zw, 2.0)));
    c.set_float(cell(m, 2, 1), fadd(yz2, fmul(xw, 2.0)));
    c.set_float(cell(m, 2, 2), fadd(fsub(fsub(ww, xx), yy), zz));
    c.set_float(cell(m, 2, 3), 0.0);
    c.set_float(cell(m, 3, 0), 0.0);
    c.set_float(cell(m, 3, 1), 0.0);
    c.set_float(cell(m, 3, 2), 0.0);
    c.set_float(cell(m, 3, 3), fadd(fadd(fadd(ww, xx), yy), zz));
}

pub fn math_quaternion_slerp(c: &mut Ctx, out: u32, q0: u32, q1: u32, t: f32) {
    let mut same = true;
    for i in 0..4u32 {
        if !feq(c.float(q0 + i * 4), c.float(q1 + i * 4)) {
            same = false;
        }
    }
    let u = 0.0_f32;
    if same {
        return;
    }

    let mut n0 = [0.0_f32; 4];
    let (a0, a1, a2, a3) = (c.float(q0), c.float(q0 + 4), c.float(q0 + 8), c.float(q0 + 12));
    let len0 = fsqrt(fadd(fadd(fadd(fmul(a0, a0), fmul(a1, a1)), fmul(a2, a2)), fmul(a3, a3)));
    for i in 0..4u32 {
        n0[i as usize] = fdiv(c.float(q0 + i * 4), len0);
    }

    let mut n1 = [0.0_f32; 4];
    let (b0, b1, b2, b3) = (c.float(q1), c.float(q1 + 4), c.float(q1 + 8), c.float(q1 + 12));
    let len1 = fsqrt(fadd(fadd(fadd(fmul(b0, b0), fmul(b1, b1)), fmul(b2, b2)), fmul(b3, b3)));
    for i in 0..4u32 {
        n1[i as usize] = fdiv(c.float(q1 + i * 4), len1);
    }

    let dot = fadd(
        fadd(fadd(fmul(n0[0], n1[0]), fmul(n0[1], n1[1])), fmul(n0[2], n1[2])),
        fmul(n0[3], n1[3]),
    );
    let omega = call::<f32>(c, F_acosf, &[dot.into()]);
    let sin_o = call::<f32>(c, F_sinf, &[omega.into()]);
    if feq(sin_o, 0.0) {
        return;
    }

    for i in 0..4u32 {
        let s_a = call::<f32>(c, F_sinf, &[fmul(omega, fsub(1.0, u)).into()]);
        let a = fdiv(fmul(c.float(q0 + i * 4), s_a), sin_o);
        let s_b = call::<f32>(c, F_sinf, &[fmul(omega, u).into()]);
        let v = fadd(a, fdiv(fmul(c.float(q1 + i * 4), s_b), sin_o));
        c.set_float(out + i * 4, v);
    }
}

pub fn math_det3_points(c: &mut Ctx, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32) -> f32 {
    let mut r = fmul(x1, y2);
    r = fadd(r, fmul(x2, y3));
    r = fadd(r, fmul(x3, y1));
    r = fsub(r, fmul(x1, y3));
    r = fsub(r, fmul(x2, y1));
    r = fsub(r, fmul(x3, y2));
    r
}

game! {
    F_TkSetSyncH => tk_set_sync_h(i32, u16, i32);
    F_TkInitPadStub => tk_init_pad_stub();
    F_TkSyncVStub => tk_sync_v_stub();
    F_TkRestartSyncH => tk_restart_sync_h(i32);
    F_TkFlushSyncH => tk_flush_sync_h(i32);
    F_TkGetSyncH => tk_get_sync_h(i32) -> i32;
    F_TkInitWorkStub => tk_init_work_stub();
    F_CIsin => ci_sin(f32) -> f32;
    F_CIcos => ci_cos(f32) -> f32;
    F_CItan => ci_tan(f32) -> f32;
    F_TkMtSquareAdd => tk_mt_square_add(f32, f32, f32) -> f32;
    F_TkMtSquareRoot => tk_mt_square_root(f32) -> f32;
    F_TkNormalFVector => tk_normal_f_vector(u32);
    F_Math_WrapAngleFloor => math_wrap_angle_floor(f32) -> f32;
    F_Math_WrapAngle => math_wrap_angle(f32) -> f32;
    F_Math_ClampPi => math_clamp_pi(f32) -> f32;
    F_CIatan2 => ci_atan2(f32, f32) -> f32;
    F_CIatan => ci_atan(f32) -> f32;
    F_Math_SinTable => math_sin_table(i32) -> i32;
    F_Math_SinTable2 => math_sin_table2(i32) -> i32;
    F_Math_CosTable => math_cos_table(i32) -> i32;
    F_Math_Atan2XZ => math_atan2_xz(f32, f32, f32, f32) -> f32;
    F_Math_YawPitchTo => math_yaw_pitch_to(u32, u32, f32, f32, f32, f32, f32, f32);
    F_Math_MinAbs => math_min_abs(f32, f32) -> f32;
    F_Math_AngleStepTo => math_angle_step_to(f32, f32, f32) -> f32;
    F_Math_AngleStepMode => math_angle_step_mode(i32, f32, f32, f32) -> f32;
    F_Math_FacingWithin => math_facing_within(f32, f32, f32, f32, f32, f32) -> i32;
    F_Math_InRadius => math_in_radius(f32, f32, f32, f32) -> i32;
    F_Math_AngleTo15Bits => math_angle_to_15bits(f32) -> i32;
    F_Math_AngleTo12Bits => math_angle_to_12bits(f32) -> i32;
    F_Math_AngleFrom15Bits => math_angle_from_15bits(i32) -> f32;
    F_Math_AngleFrom12Bits => math_angle_from_12bits(i32) -> f32;
    F_Math_UnitMatrix => math_unit_matrix(u32);
    F_Math_TransposeMatrix => math_transpose_matrix(u32);
    F_Math_RotZMatrix => math_rot_z_matrix(u32, i32);
    F_Math_RotYMatrix => math_rot_y_matrix(u32, i32);
    F_Math_RotXMatrix => math_rot_x_matrix(u32, i32);
    F_Math_ApplyMatrixDiscard => math_apply_matrix_discard(u32, u32, u32);
    F_Math_MulMatrixDiscard => math_mul_matrix_discard(u32, u32, u32);
    F_Math_PolarToVector => math_polar_to_vector(u32, f32, f32, f32);
    F_TkMtCalcSpline => tk_mt_calc_spline(u32, u32, i32, f32);
    F_TkMtCalcSplineTangent => tk_mt_calc_spline_tangent(u32, u32, i32, f32);
    F_TkMtCalcSpline3 => tk_mt_calc_spline3(u32, u32, i32, f32);
    F_TkMtCalcSpline3Tangent => tk_mt_calc_spline3_tangent(u32, u32, i32, f32);
    F_Math_SegmentsCross => math_segments_cross(u32, u32, u32, u32) -> i32;
    F_Math_CrossHeightGap => math_cross_height_gap(u32, u32, u32, u32) -> f32;
    F_Math_AngleToDegrees => math_angle_to_degrees(f32);
    F_TkDegtoRad => tk_deg_to_rad(f32) -> f32;
    F_Math_QuaternionToMatrix => math_quaternion_to_matrix(u32, u32);
    F_Math_QuaternionSlerp => math_quaternion_slerp(u32, u32, u32, f32);
    F_Math_Det3Points => math_det3_points(f32, f32, f32, f32, f32, f32) -> f32;
}
