//! Character neck (head look-at): sets the target (camera, character, position or angles), computes the yaw and pitch
//! with angle limits, and blends the neck matrix into the skeleton.
use crate::prelude::*;

const NECK_PI: f32 = 3.141592;

mod chr {
    pub const ACTIVE: u32 = 0x02;
    pub const PARAM: u32 = 0x1d0;
    pub const SLOTS: u32 = 0x320;
    pub const NECK: u32 = 0x410;
    pub const NECK_MODE: u32 = 0x411;
    pub const ANGLE_MATRIX: u32 = 0x470;
    pub const NECK_UNION: u32 = 0x4d0;
    pub const NECK_WEIGHT: u32 = 0x41c;
    pub const NECK_SPEED: u32 = 0x424;
    pub const NECK_LIMIT_MIN: u32 = 0x428;
    pub const NECK_LIMIT_MAX: u32 = 0x42c;
    pub const ROT: u32 = 0x164;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
    pub const SIZE: u32 = 0x840;
}

mod neck {
    pub const B00: u32 = 0x0;
    pub const B01: u32 = 0x1;
    pub const B02: u32 = 0x2;
    pub const F08: u32 = 0x08;
    pub const F0C: u32 = 0x0c;
    pub const F10: u32 = 0x10;
    pub const F18: u32 = 0x18;
    pub const F1C: u32 = 0x1c;
    pub const M20: u32 = 0x20;
    pub const M60: u32 = 0x60;
    pub const QA0: u32 = 0xa0;
    pub const FB0: u32 = 0xb0;
    pub const UC0: u32 = 0xc0;
}

mod slot {
    pub const PARENT: u32 = 0x0;
    pub const BASE_MATRIX: u32 = 0x90;
    pub const ROTATION: u32 = 0xf0;
    pub const SIZE: u32 = 0x140;
}

/// Turns the neck on or off and records the previous state.
pub fn ch_neck_set_enable(c: &mut Ctx, a: u32, v: i32) {
    let n = a + chr::NECK;
    c.set_u8(n + neck::B00, v as u8);
    if v != 0 {
        c.set_float(n + neck::F08, 1.0);
        if c.u8(n + neck::B02) != c.u8(n + neck::B01) {
            call::<()>(c, F_Sg_MatrixToQuaternion, &[(n + neck::M60).into(), (n + neck::QA0).into()]);
            c.set_float(n + neck::FB0, 1.0);
        }
    } else {
        c.set_float(n + neck::F08, 0.0);
    }
    let b01 = c.u8(n + neck::B01);
    c.set_u8(n + neck::B02, b01);
}

pub fn ch_neck_set_target(c: &mut Ctx, chr: u32, target: u32) {
    c.set_word(chr + chr::NECK_UNION, target);
    c.set_u8(chr + chr::NECK_MODE, 2);
    ch_neck_set_enable(c, chr, 1);
}

pub fn ch_neck_set_target_pos(c: &mut Ctx, chr: u32, src: u32) {
    c.set_u8(chr + chr::NECK_MODE, 3);
    for i in 0..4u32 {
        let w = c.word(src + 4 * i);
        c.set_word(chr + chr::NECK_UNION + 4 * i, w);
    }
    ch_neck_set_enable(c, chr, 1);
}

pub fn ch_neck_set_target_camera(c: &mut Ctx, chr: u32) {
    c.set_u8(chr + chr::NECK_MODE, 1);
    ch_neck_set_enable(c, chr, 1);
}

pub fn ch_neck_set_rot(c: &mut Ctx, chr: u32, a: f32, b: f32) {
    c.set_u8(chr + chr::NECK_MODE, 4);
    c.set_float(chr + chr::NECK_UNION, a);
    c.set_float(chr + chr::NECK_UNION + 4, b);
    ch_neck_set_enable(c, chr, 1);
}

pub fn ch_neck_set_speed(c: &mut Ctx, chr: u32, v: f32) {
    let v = if feq(v, 0.0) { 6.0 } else { v };
    c.set_float(chr + chr::NECK_SPEED, v);
}

pub fn ch_neck_set_limit(c: &mut Ctx, chr: u32, x: f32, y: f32) {
    c.set_float(chr + chr::NECK_LIMIT_MIN, x);
    c.set_float(chr + chr::NECK_LIMIT_MAX, y);
}

pub fn ch_neck_init(c: &mut Ctx, chr: u32) {
    ch_neck_set_limit(c, chr, 20.0, 160.0);
    let index = call::<i32>(c, F_Ch_OptposGetElement, &[chr.into(), 9i32.into(), 0u32.into()]);
    if index != 0 {
        let slots = c.word(chr + chr::SLOTS);
        let slot_addr = slots.wrapping_add((index as u32).wrapping_mul(slot::SIZE));
        let neck_addr = chr + chr::NECK;
        with_stack(c, 64, |c, rotation| {
            call::<()>(c, F_sceVu0UnitMatrix, &[rotation.into()]);
            let rx = c.float(slot_addr + slot::ROTATION);
            call::<()>(c, F_sceVu0RotMatrixX, &[rotation.into(), rotation.into(), rx.into()]);
            let ry = c.float(slot_addr + slot::ROTATION + 4);
            call::<()>(c, F_sceVu0RotMatrixY, &[rotation.into(), rotation.into(), ry.into()]);
            let rz = c.float(slot_addr + slot::ROTATION + 8);
            call::<()>(c, F_sceVu0RotMatrixZ, &[rotation.into(), rotation.into(), rz.into()]);
            let parent = c.word(slot_addr + slot::PARENT);
            call::<()>(
                c,
                F_sceVu0MulMatrix,
                &[(neck_addr + neck::M20).into(), (parent + slot::BASE_MATRIX).into(), rotation.into()],
            );
            call::<()>(c, F_sceVu0CopyMatrix, &[(neck_addr + neck::M60).into(), (neck_addr + neck::M20).into()]);
            call::<()>(c, F_Sg_MatrixToQuaternion, &[(neck_addr + neck::M60).into(), (neck_addr + neck::QA0).into()]);
            c.set_float(neck_addr + neck::F10, fdiv(3.141592, 2.0));
        });
    }
}

pub fn ch_neck(c: &mut Ctx, chr: u32) {
    let elem = call::<i32>(c, F_Ch_OptposGetElement, &[chr.into(), 9i32.into(), 0u32.into()]);
    if elem == 0 {
        return;
    }
    let neck_addr = chr + chr::NECK;
    let f0c = fadd(
        c.float(neck_addr + neck::F0C),
        fdiv(
            fsub(c.float(neck_addr + neck::F08), c.float(neck_addr + neck::F0C)),
            c.float(chr + chr::NECK_SPEED),
        ),
    );
    c.set_float(neck_addr + neck::F0C, f0c);
    if flt(0.99, c.float(neck_addr + neck::F0C)) {
        c.set_float(neck_addr + neck::F0C, 1.0);
    }
    if fle(c.float(neck_addr + neck::F0C), 0.01) {
        c.set_float(neck_addr + neck::F0C, 0.0);
    }
    if feq(c.float(neck_addr + neck::F0C), 0.0) {
        call::<()>(c, F_Ch_ElemSetQuatMatrix, &[chr.into(), elem.into(), 0.0f32.into(), 0u32.into()]);
        return;
    }

    // Stack locals whose address is passed on: dir, p13, p14, vec, target, mat (4x4), quat.
    with_stack(c, 160, |c, s| {
        let dir = s;
        let p13 = s + 16;
        let p14 = s + 32;
        let vec = s + 48;
        let target = s + 64;
        let mat = s + 80;
        let quat = s + 144;

        let mut is_angle_mode = false;
        match c.i8(neck_addr + neck::B01) {
            2 => {
                let target_h = c.word(neck_addr + neck::UC0);
                if call::<i32>(c, F_Ch_CheckHandle, &[target_h.into()]) != 0 {
                    call::<()>(c, F_Ch_ElemSetQuatMatrix, &[chr.into(), elem.into(), 0.0f32.into(), 0u32.into()]);
                    return;
                }
                call::<()>(c, F_Ch_OptposGet, &[target_h.into(), 9i32.into(), target.into()]);
            }
            3 => {
                for i in 0..4u32 {
                    let w = c.word(neck_addr + neck::UC0 + 4 * i);
                    c.set_word(target + 4 * i, w);
                }
            }
            1 => {
                call::<u32>(c, F_Sg_CameraGetPos, &[target.into()]);
            }
            4 => {
                is_angle_mode = true;
                call::<()>(c, F_sceVu0UnitMatrix, &[mat.into()]);
                let rz = c.float(neck_addr + neck::UC0 + 4);
                call::<()>(c, F_sceVu0RotMatrixZ, &[mat.into(), mat.into(), rz.into()]);
                let ry = c.float(neck_addr + neck::UC0);
                call::<()>(c, F_sceVu0RotMatrixY, &[(chr + chr::ANGLE_MATRIX).into(), mat.into(), ry.into()]);
            }
            _ => {}
        }

        if !is_angle_mode {
            let mut base_deg = 0.0f32;
            if call::<i32>(c, F_Ch_OptposGetExist, &[chr.into(), 0x13i32.into()]) != 0
                && call::<i32>(c, F_Ch_OptposGetExist, &[chr.into(), 0x14i32.into()]) != 0
            {
                call::<()>(c, F_Ch_OptposGet, &[chr.into(), 0x13i32.into(), p13.into()]);
                call::<()>(c, F_Ch_OptposGet, &[chr.into(), 0x14i32.into(), p14.into()]);
                for i in 0..3u32 {
                    let v = fsub(c.float(p13 + 4 * i), c.float(p14 + 4 * i));
                    c.set_float(p13 + 4 * i, v);
                }
                let a0 = (c.float(p13 + 8) as f64).atan2(c.float(p13) as f64);
                let hd = fdiv(NECK_PI, 2.0) as f64;
                let mut ang = (a0 + hd - c.float(chr + chr::ROT) as f64) as f32;
                while flt(NECK_PI, ang) {
                    ang = fsub(ang, fmul(NECK_PI, 2.0));
                }
                while flt(ang, -NECK_PI) {
                    ang = fadd(ang, fmul(NECK_PI, 2.0));
                }
                base_deg = fdiv(fmul(ang, 180.0), NECK_PI);
            }

            call::<()>(c, F_Ch_OptposGet, &[chr.into(), 9i32.into(), dir.into()]);
            for i in 0..3u32 {
                let v = fsub(c.float(dir + 4 * i), c.float(target + 4 * i));
                c.set_float(dir + 4 * i, v);
            }
            call::<()>(c, F_sceVu0Normalize, &[dir.into(), dir.into()]);

            let a = (c.float(dir + 8) as f64).atan2(c.float(dir) as f64);
            let hd = fdiv(NECK_PI, 2.0) as f64;
            let f10 = c.float(neck_addr + neck::F10);
            let mut ang = ((a - hd) - c.float(chr + chr::ROT) as f64) as f32;
            while flt(NECK_PI, ang) {
                ang = fsub(ang, fmul(NECK_PI, 2.0));
            }
            while flt(ang, -NECK_PI) {
                ang = fadd(ang, fmul(NECK_PI, 2.0));
            }
            let mut deg = fdiv(fmul(ang, 180.0), NECK_PI);

            let f18 = c.float(neck_addr + neck::F18);
            let f1c = c.float(neck_addr + neck::F1C);
            if flt(fadd(base_deg, -90.0), deg) && flt(deg, fadd(f18, base_deg)) {
                deg = fadd(f18, base_deg);
            } else if fle(deg, fadd(base_deg, -90.0)) || flt(fadd(f1c, base_deg), deg) {
                deg = fadd(f1c, base_deg);
            }
            if flt(deg, -90.0) {
                deg = fadd(deg, 360.0);
            }

            let diff = fsub(deg, f10);
            let abs_diff = if flt(diff, 0.0) { -diff } else { diff };
            if flt(90.0, abs_diff) {
                c.set_float(neck_addr + neck::F10, fadd(f10, fmul(diff, 0.25)));
            } else {
                c.set_float(neck_addr + neck::F10, ((f10 as f64) + (diff as f64) / 1.5) as f32);
            }

            let mut rad = fdiv(fmul(c.float(neck_addr + neck::F10), NECK_PI), 180.0);
            while flt(NECK_PI, rad) {
                rad = fsub(rad, fmul(NECK_PI, 2.0));
            }
            while flt(rad, -NECK_PI) {
                rad = fadd(rad, fmul(NECK_PI, 2.0));
            }

            let d0 = c.float(dir);
            let d1 = c.float(dir + 4);
            let d2 = c.float(dir + 8);
            let horiz = call::<f32>(c, F_sqrtf, &[fadd(fmul(d0, d0), fmul(d2, d2)).into()]);

            let v0 = call::<f32>(c, F_sinf, &[rad.into()]);
            c.set_float(vec, v0);
            let v2 = call::<f32>(c, F_cosf, &[rad.into()]);
            c.set_float(vec + 8, v2);
            let pitch = (d1 as f64).atan2(horiz as f64) as f32;
            let v1 = call::<f32>(c, F_sinf, &[pitch.into()]);
            c.set_float(vec + 4, v1);

            let param = c.word(chr + chr::PARAM);
            if c.i8(param + 0x40) == 1 {
                let n1 = -c.float(vec + 4);
                let n2 = -c.float(vec + 8);
                c.set_float(vec + 4, n1);
                c.set_float(vec + 8, n2);
            }
            call::<()>(c, F_Sg_VectorToMatrix2, &[(neck_addr + neck::M60).into(), vec.into()]);
        }

        call::<()>(
            c,
            F_sceVu0MulMatrix,
            &[(neck_addr + neck::M60).into(), (neck_addr + neck::M20).into(), (neck_addr + neck::M60).into()],
        );
        if !feq(c.float(neck_addr + neck::FB0), 0.0) {
            call::<()>(c, F_Sg_MatrixToQuaternion, &[(neck_addr + neck::M60).into(), quat.into()]);
            let fb0 = c.float(neck_addr + neck::FB0);
            call::<()>(
                c,
                F_Sg_QuaternionSlerp,
                &[quat.into(), (neck_addr + neck::QA0).into(), quat.into(), fb0.into()],
            );
            call::<()>(c, F_Sg_QuaternionToMatrix, &[quat.into(), (neck_addr + neck::M60).into()]);
            let fb0 = c.float(neck_addr + neck::FB0);
            c.set_float(neck_addr + neck::FB0, fsub(fb0, 0.25));
        }
        let weight = c.float(chr + chr::NECK_WEIGHT);
        call::<()>(
            c,
            F_Ch_ElemSetQuatMatrix,
            &[chr.into(), elem.into(), weight.into(), (neck_addr + neck::M60).into()],
        );
    });
}

/// First active character whose texture animation slot is `v`, or 0.
pub fn ch_texture_anim_get_handle(c: &mut Ctx, v: i32) -> u32 {
    let pool = c.word(g_ChrPool);
    let end = pool.wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(chr::SIZE));
    let mut p = pool;
    while p != end {
        if c.i8(p + chr::ACTIVE) != 0 && c.int(p + chr::TEXTURE_ANIM_SLOT) == v {
            return p;
        }
        p = p.wrapping_add(chr::SIZE);
    }
    0
}

game! {
    F_Ch_NeckSetEnable => ch_neck_set_enable(u32, i32);
    F_Ch_NeckSetTarget => ch_neck_set_target(u32, u32);
    F_Ch_NeckSetTargetPos => ch_neck_set_target_pos(u32, u32);
    F_Ch_NeckSetTargetCamera => ch_neck_set_target_camera(u32);
    F_Ch_NeckSetRot => ch_neck_set_rot(u32, f32, f32);
    F_Ch_NeckSetSpeed => ch_neck_set_speed(u32, f32);
    F_Ch_NeckSetLimit => ch_neck_set_limit(u32, f32, f32);
    F_Ch_NeckInit => ch_neck_init(u32);
    F_Ch_Neck => ch_neck(u32);
    F_Ch_TextureAnimGetHandle => ch_texture_anim_get_handle(i32) -> u32;
}
