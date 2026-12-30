//! Rotation helpers: vector from heading and pitch, vector to matrix, matrix to and from quaternion, quaternion slerp.
use crate::prelude::*;

const PI: f32 = 3.141592;
const TWO_PI: f32 = PI * 2.0;

/// Address of the element `[i][j]` of a 4x4 float matrix.
fn at(m: u32, i: u32, j: u32) -> u32 {
    m + i * 16 + j * 4
}

fn sg_1201b0_deg2rad(deg: f32) -> f32 {
    let mut rad = fdiv(fmul(deg, PI), 180.0);
    while flt(PI, rad) {
        rad = fsub(rad, TWO_PI);
    }
    while flt(rad, -PI) {
        rad = fadd(rad, TWO_PI);
    }
    rad
}

pub fn sg_create_vector_from_hv(c: &mut Ctx, v: u32, a: f32, b: f32) {
    let rb = sg_1201b0_deg2rad(b);
    let ra = sg_1201b0_deg2rad(a);
    let sin_b = call::<f32>(c, F_sinf, &[rb.into()]);
    c.set_float(v + 4, sin_b);
    let sin_a = call::<f32>(c, F_sinf, &[ra.into()]);
    let cos_b = call::<f32>(c, F_cosf, &[rb.into()]);
    c.set_float(v, fmul(sin_a, cos_b));
    let cos_a = call::<f32>(c, F_cosf, &[ra.into()]);
    c.set_float(v + 8, fmul(cos_a, cos_b));
    c.set_float(v + 12, 1.0);
}

pub fn sg_vector_to_matrix2(c: &mut Ctx, m: u32, v: u32) {
    with_stack(c, 80, |c, p| {
        let (tmp, v1, v2, v3, up) = (p, p + 16, p + 32, p + 48, p + 64);
        c.set_float(up, 0.0);
        c.set_float(up + 4, -1.0);
        c.set_float(up + 8, 0.0);
        let (v0, vy, vz) = (c.float(v), c.float(v + 4), c.float(v + 8));
        c.set_float(tmp, v0);
        c.set_float(tmp + 4, vy);
        c.set_float(tmp + 8, vz);
        c.set_float(tmp + 12, 1.0);
        call::<()>(c, F_sceVu0Normalize, &[v2.into(), tmp.into()]);
        call::<()>(c, F_sceVu0OuterProduct, &[tmp.into(), up.into(), v2.into()]);
        call::<()>(c, F_sceVu0Normalize, &[v1.into(), tmp.into()]);
        call::<()>(c, F_sceVu0OuterProduct, &[tmp.into(), v1.into(), v2.into()]);
        call::<()>(c, F_sceVu0Normalize, &[v3.into(), tmp.into()]);
        call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);
        let (a0, a1, a2) = (c.float(v2), c.float(v2 + 4), c.float(v2 + 8));
        c.set_float(at(m, 0, 0), a0);
        c.set_float(at(m, 0, 1), a1);
        c.set_float(at(m, 0, 2), a2);
        let (b0, b1, b2) = (c.float(v3), c.float(v3 + 4), c.float(v3 + 8));
        c.set_float(at(m, 1, 0), b0);
        c.set_float(at(m, 1, 1), b1);
        c.set_float(at(m, 1, 2), b2);
        let (d0, d1, d2) = (c.float(v1), c.float(v1 + 4), c.float(v1 + 8));
        c.set_float(at(m, 2, 0), d0);
        c.set_float(at(m, 2, 1), d1);
        c.set_float(at(m, 2, 2), d2);
    });
}

pub fn sg_matrix_to_quaternion(c: &mut Ctx, m: u32, q: u32) {
    let tr = fadd(fadd(c.float(at(m, 0, 0)), c.float(at(m, 1, 1))), c.float(at(m, 2, 2)));
    let mut s: f32;
    if flt(0.0, tr) {
        s = fsqrt((ps2_rt::ps2_to_double(tr) + 1.0) as f32);
        c.set_float(q + 12, (ps2_rt::ps2_to_double(s) * 0.5) as f32);
        s = (0.5f64 / ps2_rt::ps2_to_double(s)) as f32;
        let q0 = fmul(fsub(c.float(at(m, 1, 2)), c.float(at(m, 2, 1))), s);
        c.set_float(q, q0);
        let q1 = fmul(fsub(c.float(at(m, 2, 0)), c.float(at(m, 0, 2))), s);
        c.set_float(q + 4, q1);
        let q2 = fmul(fsub(c.float(at(m, 0, 1)), c.float(at(m, 1, 0))), s);
        c.set_float(q + 8, q2);
    } else {
        let mut i: u32 = 0;
        if flt(c.float(at(m, 0, 0)), c.float(at(m, 1, 1))) {
            i = 1;
        }
        if flt(c.float(at(m, i, i)), c.float(at(m, 2, 2))) {
            i = 2;
        }
        let j = c.int(g_SgMatrixToQuatNextAxis + i * 4) as u32;
        let k = c.int(g_SgMatrixToQuatNextAxis + j * 4) as u32;
        let inner = fsub(c.float(at(m, i, i)), fadd(c.float(at(m, j, j)), c.float(at(m, k, k))));
        s = fsqrt((ps2_rt::ps2_to_double(inner) + 1.0) as f32);
        let mut tmp = [0f32; 4];
        tmp[i as usize] = (ps2_rt::ps2_to_double(s) * 0.5) as f32;
        if !feq(s, 0.0) {
            s = (0.5f64 / ps2_rt::ps2_to_double(s)) as f32;
        }
        tmp[3] = fmul(fsub(c.float(at(m, j, k)), c.float(at(m, k, j))), s);
        tmp[j as usize] = fmul(fadd(c.float(at(m, i, j)), c.float(at(m, j, i))), s);
        tmp[k as usize] = fmul(fadd(c.float(at(m, i, k)), c.float(at(m, k, i))), s);
        c.set_float(q, tmp[0]);
        c.set_float(q + 4, tmp[1]);
        c.set_float(q + 8, tmp[2]);
        c.set_float(q + 12, tmp[3]);
    }
}

pub fn sg_quaternion_to_matrix(c: &mut Ctx, q: u32, m: u32) {
    let qx = c.float(q);
    let qy = c.float(q + 4);
    let qz = c.float(q + 8);
    let x2 = fmul(2.0, qx);
    let y2 = fmul(2.0, qy);
    let qw = c.float(q + 12);
    let z2 = fmul(2.0, qz);
    let xx = fmul(qx, x2);
    let zz = fmul(qz, z2);
    let wy = fmul(qw, y2);
    let yz = fmul(qy, z2);
    let xy = fmul(qx, y2);
    let xz = fmul(qx, z2);
    let wz = fmul(qw, z2);
    let wx = fmul(qw, x2);
    let yy = fmul(qy, y2);

    let m00 = ((1.0f64) - ps2_rt::ps2_to_double(fadd(yy, zz))) as f32;
    c.set_float(at(m, 0, 0), m00);
    c.set_float(at(m, 1, 0), fsub(xy, wz));
    c.set_float(at(m, 2, 0), fadd(xz, wy));
    c.set_float(at(m, 0, 1), fadd(xy, wz));
    c.set_float(at(m, 3, 0), 0.0);
    let m11 = ((1.0f64) - ps2_rt::ps2_to_double(fadd(xx, zz))) as f32;
    c.set_float(at(m, 2, 1), fsub(yz, wx));
    c.set_float(at(m, 0, 2), fsub(xz, wy));
    c.set_float(at(m, 1, 2), fadd(yz, wx));
    c.set_float(at(m, 1, 1), m11);
    c.set_float(at(m, 3, 1), 0.0);
    let m22 = ((1.0f64) - ps2_rt::ps2_to_double(fadd(xx, yy))) as f32;
    c.set_float(at(m, 2, 2), m22);
    c.set_float(at(m, 0, 3), 0.0);
    c.set_float(at(m, 3, 3), 1.0);
    c.set_float(at(m, 1, 3), 0.0);
    c.set_float(at(m, 2, 3), 0.0);
    c.set_float(at(m, 3, 2), 0.0);
}

pub fn sg_quaternion_slerp(c: &mut Ctx, q0: u32, q1: u32, out: u32, t: f32) {
    let (a0, a1, a2, a3) = (c.float(q0), c.float(q0 + 4), c.float(q0 + 8), c.float(q0 + 12));
    let (b0, b1, b2, b3) = (c.float(q1), c.float(q1 + 4), c.float(q1 + 8), c.float(q1 + 12));
    let mut dot = fadd(fadd(fadd(fmul(a0, b0), fmul(a1, b1)), fmul(a2, b2)), fmul(a3, b3));
    let mut tmp = [b0, b1, b2, b3];
    if flt(dot, 0.0) {
        dot = -dot;
        tmp = [-b0, -b1, -b2, -b3];
    }

    let (s0, s1);
    if (fsub(1.0, dot) as f64) > 0.0001 {
        let omega = (dot as f64).acos() as f32;
        let sinom = (omega as f64).sin() as f32;
        s0 = ((fmul(fsub(1.0, t), omega) as f64).sin() / (sinom as f64)) as f32;
        s1 = ((fmul(t, omega) as f64).sin() / (sinom as f64)) as f32;
    } else {
        s0 = fsub(1.0, t);
        s1 = t;
    }

    let r0 = fadd(fmul(s0, c.float(q0)), fmul(s1, tmp[0]));
    c.set_float(out, r0);
    let r1 = fadd(fmul(s0, c.float(q0 + 4)), fmul(s1, tmp[1]));
    c.set_float(out + 4, r1);
    let r2 = fadd(fmul(s0, c.float(q0 + 8)), fmul(s1, tmp[2]));
    c.set_float(out + 8, r2);
    let r3 = fadd(fmul(s0, c.float(q0 + 12)), fmul(s1, tmp[3]));
    c.set_float(out + 12, r3);
}

game! {
    F_Sg_CreateVectorFromHV => sg_create_vector_from_hv(u32, f32, f32);
    F_Sg_VectorToMatrix2 => sg_vector_to_matrix2(u32, u32);
    F_Sg_MatrixToQuaternion => sg_matrix_to_quaternion(u32, u32);
    F_Sg_QuaternionToMatrix => sg_quaternion_to_matrix(u32, u32);
    F_Sg_QuaternionSlerp => sg_quaternion_slerp(u32, u32, u32, f32);
}
