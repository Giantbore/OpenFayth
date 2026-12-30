//! Characters (tu_008, 0x1074a8-0x10ad70): fuka values, angle approach, motion turning, bone and element
//! matrices, option positions, shade, motion events, mouth animation, and the character block tables.
use crate::prelude::*;

const PI: f32 = 3.141592;
const TWO_PI: f32 = 6.283184;
const SPAD_MAT: u32 = 0x7000_0000;
const CHR_SIZE: u32 = 0x840;
const CHR_PARAM_SIZE: u32 = 0x12c;

mod chr {
    pub const ID: u32 = 0x0;
    pub const ACTIVE: u32 = 0x2;
    pub const POSITION: u32 = 0x10;
    pub const PREVIOUS_POSITION: u32 = 0x20;
    pub const LAST_DRAW_POSITION: u32 = 0x30;
    pub const DISPLACEMENT: u32 = 0x50;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Y: u32 = 0x64;
    pub const SCALE_Z: u32 = 0x68;
    pub const OFFSET_X: u32 = 0x70;
    pub const ORG_MATRIX: u32 = 0x110;
    pub const ORG_MATRIX_SCALE: u32 = 0x114;
    pub const SPEED: u32 = 0x160;
    pub const ROT: u32 = 0x164;
    pub const ROT_X: u32 = 0x168;
    pub const ROT_X_TARGET: u32 = 0x16c;
    pub const ROT_X_STEP: u32 = 0x170;
    pub const DIR: u32 = 0x174;
    pub const GROUND_Y: u32 = 0x178;
    pub const RUN_SPEED: u32 = 0x17c;
    pub const MOTION_TYPE: u32 = 0x192;
    pub const BATTLE_CHR_NUM: u32 = 0x198;
    pub const FLAGS: u32 = 0x1a0;
    pub const BIND_TARGET: u32 = 0x1a8;
    pub const BIND_ELEMENT: u32 = 0x1ac;
    pub const BIND_OFFSET: u32 = 0x1b0;
    pub const BIND_SCALE: u32 = 0x1c0;
    pub const ENTS: u32 = 0x1c8;
    pub const HDR: u32 = 0x1cc;
    pub const PARAM: u32 = 0x1d0;
    pub const ROOT_BONE: u32 = 0x1e0;
    pub const SLOTS: u32 = 0x320;
    pub const MOUTH: u32 = 0x4e0;
    pub const CAM_HEIGHT: u32 = 0x500;
    pub const GRAV: u32 = 0x510;
    pub const OPT_HEIGHT: u32 = 0x51c;
    pub const BOTTOM_DISTANCE: u32 = 0x520;
    pub const OPT_POSITIONS: u32 = 0x530;
    pub const PREVIOUS_BOTTOM: u32 = 0x690;
    pub const BOTTOM: u32 = 0x6a0;
    pub const TOP: u32 = 0x6b0;
    pub const CAMERA_REF: u32 = 0x6c0;
    pub const V6D0: u32 = 0x6d0;
    pub const TEXTURE_ANIM: u32 = 0x708;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
    pub const VM_WAIT_MOTION: u32 = 0x742;
    pub const APPLIED_FRAME: u32 = 0x750;
    pub const BONE_REMAP: u32 = 0x764;
    pub const MOVES: u32 = 0x768;
    pub const EVENT_COUNT: u32 = 0x7fc;
    pub const PREVIOUS_EVENT_FRAME: u32 = 0x7fe;
    pub const EVENTS: u32 = 0x800;
    pub const EVENT_CALLBACK: u32 = 0x804;
    pub const EVENT_CONTEXT: u32 = 0x808;
}

/// `ChrSlot`, one bone or element (size 0x140).
mod slot {
    pub const PARENT: u32 = 0x0;
    pub const MATRIX10: u32 = 0x10;
    pub const MATRIX50: u32 = 0x50;
    pub const BASE_MATRIX: u32 = 0x90;
    pub const POS: u32 = 0xc0;
    pub const REPLACE_MATRIX: u32 = 0xd0;
    pub const QUAT_MATRIX: u32 = 0xd4;
    pub const QUAT_RATIO: u32 = 0xe8;
    pub const ROTATION: u32 = 0xf0;
    pub const TRANSLATION: u32 = 0x100;
    pub const SCALE: u32 = 0x110;
    pub const SIZE: u32 = 0x140;
}

/// `ChrParam` entry of the character block table (`chrblk`, size 0x12c).
mod chr_param {
    pub const ID: u32 = 0x0;
}

/// `ChrParam`, and the offsets inside it.
mod param {
    pub const TEXTURES: u32 = 0x14;
    pub const DATA_SCALE: u32 = 0x30;
    pub const MOTION_SCALE: u32 = 0x38;
    pub const INV_DATA_SCALE: u32 = 0x3c;
    pub const MOUTH_AXIS: u32 = 0x42;
    pub const MOUTH_REVERSE: u32 = 0x43;
    pub const MOUTH_ROT_X: u32 = 0x44;
    pub const MOUTH_ROT_Y: u32 = 0x48;
    pub const MOUTH_ROT_Z: u32 = 0x4c;
    pub const TBL6C: u32 = 0x6c;
}

/// `MouthWork`, at `Chr.mouthAutoTalk`.
mod mouth {
    pub const B00: u32 = 0x0;
    pub const F04: u32 = 0x4;
    pub const H08: u32 = 0x8;
    pub const H0A: u32 = 0xa;
    pub const B0D: u32 = 0xd;
    pub const B0F: u32 = 0xf;
}

/// `ChrParam` entry table: `ParamTbl.entries[2]` is at offset 0x20 (count at 0x24).
mod param_tbl {
    pub const ENTRY2_ADDRESS: u32 = 0x20;
    pub const ENTRY2_COUNT: u32 = 0x24;
}

mod param_entry {
    pub const KEY: u32 = 0x0;
    pub const VAL: u32 = 0x2;
    pub const OFFSET: u32 = 0x4;
    pub const SIZE: u32 = 0x10;
}

mod hdr {
    pub const MODEL_COUNT: u32 = 0x6;
    pub const ENVELOPE_COUNT: u32 = 0x8;
    pub const BONE_COUNT: u32 = 0xa;
    pub const POSITION_ENVELOPES: u32 = 0x14;
    pub const NORMAL_ENVELOPES: u32 = 0x24;
}

mod chr_ent {
    pub const DATA: u32 = 0x0;
    pub const NORMALS: u32 = 0x4;
    pub const POSITIONS: u32 = 0x8;
    pub const SIZE: u32 = 0x30;
}

mod slot_data {
    pub const NORMAL_COUNT: u32 = 0x16;
}

/// `ChrNormEntry` (size 0xc).
mod norm {
    pub const BONE: u32 = 0x0;
    pub const MODEL: u32 = 0x2;
    pub const BASE_BONE: u32 = 0x4;
    pub const WEIGHT16: u32 = 0x6;
    pub const RECORDS: u32 = 0x8;
    pub const SIZE: u32 = 0xc;
}

mod motion_event {
    pub const KIND: u32 = 0x0;
    pub const EXTRA_WORDS: u32 = 0x1;
    pub const START_FRAME: u32 = 0x2;
    pub const END_FRAME: u32 = 0x4;
    pub const VALUE: u32 = 0x6;
}

mod tween {
    pub const DST: u32 = 0x4;
    pub const FRAMES: u32 = 0x8;
}

fn flag_bit(c: &Ctx, chr: u32, n: u32) -> bool {
    (c.long(chr + chr::FLAGS) >> n) & 1 != 0
}

fn flag_set(c: &mut Ctx, chr: u32, n: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS);
    c.set_long(chr + chr::FLAGS, (raw & !(1u64 << n)) | (((v & 1) as u64) << n));
}

fn pool_end(c: &Ctx) -> u32 {
    let base = c.word(g_ChrPool);
    base.wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(CHR_SIZE))
}

fn slot_at(c: &Ctx, chr: u32, i: i32) -> u32 {
    c.word(chr + chr::SLOTS).wrapping_add((i as u32).wrapping_mul(slot::SIZE))
}

fn opt_at(chr: u32, i: i32) -> u32 {
    chr + chr::OPT_POSITIONS + (i as u32).wrapping_mul(16)
}

fn copy_vec(c: &mut Ctx, dst: u32, src: u32) {
    for k in [0u32, 4, 8, 12] {
        let v = c.word(src + k);
        c.set_word(dst + k, v);
    }
}

fn scale_at(c: &mut Ctx, addr: u32, f: f32) {
    let v = fmul(c.float(addr), f);
    c.set_float(addr, v);
}

/// Wraps an angle into -PI..PI (the C `wrap_angle`).
fn wrap_angle(mut angle: f32) -> f32 {
    while flt(PI, angle) {
        angle = fsub(angle, fmul(2.0, PI));
    }
    while flt(angle, -PI) {
        angle = fadd(angle, fmul(2.0, PI));
    }
    angle
}

fn moves(c: &Ctx, chr: u32, k: u32) -> i32 {
    c.int(chr + chr::MOVES + k * 4)
}

/// `SET_MOTION_OR_SEQUENCE`: a motion id below 0x1000 is a system motion, otherwise a sequence.
fn set_motion_or_sequence(c: &mut Ctx, chr: u32, mode: i32, id: i32) {
    let motion = id;
    if ((motion as u32) & 0xffff) < 0x1000 {
        call::<()>(c, F_Ch_SetSysMotion, &[chr.into(), mode.into(), motion.into()]);
    } else {
        call::<i32>(c, F_Ch_SetSequence, &[chr.into(), (motion as u32).into()]);
    }
}

pub fn ch_get_fuka(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_ChrFuka.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn ch_set_fuka(c: &mut Ctx, i: i32, v: i32) {
    c.set_int(g_ChrFuka.wrapping_add((i as u32).wrapping_mul(4)), v);
}

pub fn sg_angle_approach(_c: &mut Ctx, a: f32, b: f32, mut step: f32) -> f32 {
    let diff = wrap_angle(fsub(a, b));
    if feq(diff, 0.0) {
        return b;
    }
    let res;
    if flt(0.0, diff) {
        if flt(diff, step) {
            step = diff;
        }
        res = fsub(a, step);
    } else {
        if flt(-step, diff) {
            step = -diff;
        }
        res = fadd(a, step);
    }
    wrap_angle(res)
}

pub fn ch_move_motion(c: &mut Ctx, chr: u32) {
    if flag_bit(c, chr, 10) {
        let step = if flt(c.float(chr + chr::RUN_SPEED), c.float(chr + chr::SPEED)) {
            fdiv(fmul(30.0, PI), 180.0)
        } else if !feq(c.float(chr + chr::SPEED), 0.0) {
            fdiv(fmul(20.0, PI), 180.0)
        } else {
            fdiv(fmul(18.0, PI), 180.0)
        };
        let from = wrap_angle(c.float(chr + chr::ROT));
        let to = wrap_angle(c.float(chr + chr::DIR));
        let rot = sg_angle_approach(c, from, to, step);
        c.set_float(chr + chr::ROT, rot);
    }
    if c.i8(chr + chr::VM_WAIT_MOTION) != 0 {
        flag_set(c, chr, 27, 0);
        return;
    }
    if flt(c.float(chr + chr::RUN_SPEED), c.float(chr + chr::SPEED)) {
        set_motion_or_sequence(c, chr, 0, moves(c, chr, 2));
        c.set_u8(chr + chr::VM_WAIT_MOTION, 0);
        flag_set(c, chr, 27, 1);
    } else if !feq(c.float(chr + chr::SPEED), 0.0) {
        set_motion_or_sequence(c, chr, 0, moves(c, chr, 1));
        c.set_u8(chr + chr::VM_WAIT_MOTION, 0);
        flag_set(c, chr, 27, 1);
    } else {
        if flag_bit(c, chr, 27) {
            call::<()>(c, F_Ch_Sound, &[chr.into(), 5i32.into()]);
        }
        flag_set(c, chr, 27, 0);
        set_motion_or_sequence(c, chr, 0, moves(c, chr, 0));
        c.set_u8(chr + chr::VM_WAIT_MOTION, 0);
        flag_set(c, chr, 26, 1);
    }
    call::<()>(c, F_Ch_MotionSetLoop, &[chr.into(), 0i32.into()]);
}

pub fn sg_set_suimen(c: &mut Ctx, v: f32) {
    c.set_float(g_SgWaterSurfaceY, v);
    c.set_float(g_SgWaterLimitY, v);
}

pub fn sg_get_suimen(c: &mut Ctx) -> f32 {
    c.float(g_SgWaterSurfaceY)
}

pub fn sg_set_water_limit(c: &mut Ctx, v: f32) {
    c.set_float(g_SgWaterLimitY, v);
}

pub fn ch_auto_motion(c: &mut Ctx, chr: u32) {
    let speed = c.float(chr + chr::SPEED);
    if flag_bit(c, chr, 10) {
        let step = if flt(c.float(chr + chr::RUN_SPEED), speed) {
            fdiv(fmul(30.0, PI), 180.0)
        } else if !feq(speed, 0.0) {
            fdiv(fmul(20.0, PI), 180.0)
        } else {
            fdiv(fmul(18.0, PI), 180.0)
        };
        let from = wrap_angle(c.float(chr + chr::ROT));
        let to = wrap_angle(c.float(chr + chr::DIR));
        let rot = sg_angle_approach(c, from, to, step);
        c.set_float(chr + chr::ROT, rot);
    }
    if c.i8(chr + chr::VM_WAIT_MOTION) == 0 {
        if !feq(c.float(chr + chr::SPEED), 0.0) {
            let surface = c.float(g_SgWaterSurfaceY);
            if flt(c.float(chr + chr::POSITION + 4), fadd(surface, 1.0)) {
                set_motion_or_sequence(c, chr, 2, moves(c, chr, 18));
            } else {
                set_motion_or_sequence(c, chr, 2, moves(c, chr, 19));
            }
            c.set_u8(chr + chr::VM_WAIT_MOTION, 0);
            if (c.float(chr + chr::GRAV) as f64) < 1.0 {
                let g = (c.float(chr + chr::GRAV) as f64 + 0.15) as f32;
                c.set_float(chr + chr::GRAV, g);
            }
        } else {
            set_motion_or_sequence(c, chr, 2, moves(c, chr, 16));
            c.set_u8(chr + chr::VM_WAIT_MOTION, 0);
        }
    }
}

pub fn ch_get_motion_type(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::MOTION_TYPE)
}

pub fn float_tween_step(c: &mut Ctx, t: u32) {
    let cur = c.float(t);
    let dst = c.float(t + tween::DST);
    if !feq(cur, dst) {
        let frames = c.int(t + tween::FRAMES);
        if frames != 0 {
            let v = fadd(cur, fdiv(fsub(dst, cur), frames as f32));
            c.set_float(t, v);
        } else {
            c.set_float(t, dst);
        }
    }
    let frames = c.int(t + tween::FRAMES);
    if frames != 0 {
        c.set_int(t + tween::FRAMES, frames.wrapping_sub(1));
    }
}

pub fn ch_gui_set_calc_norm_all(c: &mut Ctx, v: i32) {
    c.set_int(g_ChrGuiCalcNormal, v & 1);
}

pub fn ch_gui_get_calc_normal(c: &mut Ctx) -> i32 {
    c.int(g_ChrGuiCalcNormal)
}

pub fn ch_reserve_calc_norm(c: &mut Ctx, chr: u32) {
    if !flag_bit(c, chr, 0) {
        flag_set(c, chr, 3, 1);
    }
}

pub fn ch_reserve_calc_norm2(c: &mut Ctx, chr: u32) {
    if !flag_bit(c, chr, 0) {
        flag_set(c, chr, 4, 1);
    }
}

pub fn ch_set_calc_norm(c: &mut Ctx, chr: u32, v: i32) -> i32 {
    let old = flag_bit(c, chr, 0) as i32;
    flag_set(c, chr, 0, v);
    old
}

pub fn ch_get_calc_norm(c: &mut Ctx, chr: u32) -> i32 {
    flag_bit(c, chr, 0) as i32
}

pub fn ch_set_calc_norm2(c: &mut Ctx, chr: u32, v: i32) {
    flag_set(c, chr, 2, v);
}

pub fn ch_all_set_calc_norm(c: &mut Ctx, v: i32) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 {
            ch_set_calc_norm(c, p, v);
        }
        p = p.wrapping_add(CHR_SIZE);
    }
}

pub fn ch_all_reserve_calc_norm(c: &mut Ctx) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 {
            ch_reserve_calc_norm(c, p);
        }
        p = p.wrapping_add(CHR_SIZE);
    }
}

pub fn ch_request_calc_normal(c: &mut Ctx) {
    c.set_u8(g_ChrCalcNormalRequest, 1);
}

pub fn ch_calc_normal_auto_init(c: &mut Ctx) {
    c.set_word(g_ChrCalcNormCursor, 0);
}

pub fn ch_draw_reserve_calc_norm(c: &mut Ctx) {
    let fuka = call::<i32>(c, F_Sg_GetFuka, &[0i32.into()]);
    let mut n = 500i32.wrapping_sub(fuka);
    if n < 39 {
        return;
    }
    n /= 40;
    if c.word(g_ChrCalcNormCursor) == 0 {
        let pool = c.word(g_ChrPool);
        c.set_word(g_ChrCalcNormCursor, pool);
    }
    let mut p = c.word(g_ChrCalcNormCursor);
    while n != 0 {
        p = p.wrapping_add(CHR_SIZE);
        if p >= pool_end(c) {
            p = c.word(g_ChrPool);
        }
        if p == c.word(g_ChrCalcNormCursor) {
            break;
        }
        if c.i8(p + chr::ACTIVE) != 0 {
            let raw = c.long(p + chr::FLAGS);
            if (raw & 6) != 0 && ((raw >> 38) & 1) != 0 {
                ch_reserve_calc_norm2(c, p);
                n = n.wrapping_sub(1);
                c.set_word(g_ChrCalcNormCursor, p);
            }
        }
    }
    if n != 0 {
        c.set_word(g_ChrCalcNormCursor, 0);
    }
}

pub fn apply_envelope(c: &mut Ctx, chr: u32) {
    with_stack(c, 128, |c, st| {
        let m0 = st;
        let m1 = st + 64;
        let mut do_norm = false;
        if c.int(g_ChrGuiCalcNormal) != 0
            || flag_bit(c, chr, 0)
            || (flag_bit(c, chr, 3) && c.i8(g_ChrCalcNormalRequest) != 0)
            || flag_bit(c, chr, 4)
        {
            do_norm = true;
            if flag_bit(c, chr, 3) {
                flag_set(c, chr, 3, 0);
                let req = c.i8(g_ChrCalcNormalRequest).wrapping_sub(1);
                c.set_u8(g_ChrCalcNormalRequest, req as u8);
            }
            let b4 = flag_bit(c, chr, 4) as i32;
            if b4 != 0 {
                flag_set(c, chr, 4, b4 ^ 1);
            }
        }
        let mut prev: i32 = -1;
        let mut i: i32 = 0;
        while i < c.u16(c.word(chr + chr::HDR) + hdr::ENVELOPE_COUNT) as i32 {
            let h = c.word(chr + chr::HDR);
            let e = c.word(h + hdr::POSITION_ENVELOPES).wrapping_add((i as u32).wrapping_mul(norm::SIZE));
            let base_bone = c.u16(e + norm::BASE_BONE) as i32;
            if prev != base_bone {
                prev = base_bone;
                let src = slot_at(c, chr, prev) + slot::BASE_MATRIX;
                call::<()>(c, F_sceVu0InversMatrix, &[m1.into(), src.into()]);
            }
            let bone = c.u16(e + norm::BONE) as i32;
            let bone_matrix = slot_at(c, chr, bone) + slot::BASE_MATRIX;
            call::<()>(c, F_sceVu0MulMatrix, &[m0.into(), m1.into(), bone_matrix.into()]);
            let model = c.u16(e + norm::MODEL) as u32;
            let ent = c.word(chr + chr::ENTS).wrapping_add(model.wrapping_mul(chr_ent::SIZE));
            let records = c.word(e + norm::RECORDS);
            let positions = c.word(ent + chr_ent::POSITIONS);
            if c.i16(e + norm::WEIGHT16) != 0 {
                call::<()>(c, F_Sg_EnvelopeVtexWeight16, &[records.into(), positions.into(), m0.into()]);
            } else {
                call::<()>(c, F_Sg_EnvelopeVtexWeight8, &[records.into(), positions.into(), m0.into()]);
            }
            if do_norm {
                let h = c.word(chr + chr::HDR);
                let e = c.word(h + hdr::NORMAL_ENVELOPES).wrapping_add((i as u32).wrapping_mul(norm::SIZE));
                let records = c.word(e + norm::RECORDS);
                if records != 0 {
                    let model = c.u16(e + norm::MODEL) as u32;
                    let ent = c.word(chr + chr::ENTS).wrapping_add(model.wrapping_mul(chr_ent::SIZE));
                    let normals = c.word(ent + chr_ent::NORMALS);
                    if c.i16(e + norm::WEIGHT16) != 0 {
                        call::<()>(c, F_Sg_EnvelopeNormWeight16, &[records.into(), normals.into(), m0.into()]);
                    } else {
                        call::<()>(c, F_Sg_EnvelopeNormWeight8, &[records.into(), normals.into(), m0.into()]);
                    }
                }
            }
            i += 1;
        }
        if do_norm {
            let mut i: i32 = 0;
            while i < c.u16(c.word(chr + chr::HDR) + hdr::MODEL_COUNT) as i32 {
                let ent = c.word(chr + chr::ENTS).wrapping_add((i as u32).wrapping_mul(chr_ent::SIZE));
                let normals = c.word(ent + chr_ent::NORMALS);
                let data = c.word(ent + chr_ent::DATA);
                let count = c.u16(data + slot_data::NORMAL_COUNT) as i32;
                call::<()>(c, F_sg_normalize, &[normals.into(), count.into()]);
                i += 1;
            }
        }
    });
}

pub fn ch_set_rot_x(c: &mut Ctx, chr: u32, a: f32, b: f32) {
    if !feq(b, 0.0) {
        let target = wrap_angle(a);
        c.set_float(chr + chr::ROT_X_TARGET, target);
        c.set_float(chr + chr::ROT_X_STEP, fdiv(fmul(b, PI), 180.0));
    } else {
        let w = wrap_angle(a);
        c.set_float(chr + chr::ROT_X_TARGET, w);
        c.set_float(chr + chr::ROT_X, w);
        c.set_float(chr + chr::ROT_X_STEP, 0.0);
    }
}

pub fn ch_calc_element(c: &mut Ctx, chr: u32) {
    let root = chr + chr::ROOT_BONE;
    let root_base = root + slot::BASE_MATRIX;
    let root_m10 = root + slot::MATRIX10;
    let root_m50 = root + slot::MATRIX50;
    call::<()>(c, F_sceVu0UnitMatrix, &[root_base.into()]);
    call::<()>(c, F_sceVu0UnitMatrix, &[root_m10.into()]);
    call::<()>(c, F_sceVu0UnitMatrix, &[root_m50.into()]);
    let bind = c.word(chr + chr::BIND_TARGET);
    with_stack(c, 144, |c, st| {
        let m0 = st;
        let v80 = st + 64;
        let m40 = st + 80;
        if bind != 0 {
            call::<()>(c, F_sceVu0UnitMatrix, &[SPAD_MAT.into()]);
            let parent_param = c.word(bind + chr::PARAM);
            let one = 1.0f32;
            let sc = fmul(c.float(chr + chr::BIND_SCALE), fdiv(one, c.float(parent_param + param::DATA_SCALE)));
            c.set_float(SPAD_MAT + 0x28, sc);
            c.set_float(SPAD_MAT + 0x14, sc);
            c.set_float(SPAD_MAT + 0x00, sc);
            let bind_element = c.int(chr + chr::BIND_ELEMENT);
            let parent_base = slot_at(c, bind, bind_element) + slot::BASE_MATRIX;
            call::<()>(c, F_sceVu0MulMatrix, &[m0.into(), parent_base.into(), SPAD_MAT.into()]);
            copy_vec(c, v80, chr + chr::BIND_OFFSET);
            let p = c.word(bind + chr::PARAM);
            let ds = c.float(p + param::DATA_SCALE);
            scale_at(c, v80, ds);
            let ds = c.float(p + param::DATA_SCALE);
            scale_at(c, v80 + 4, ds);
            let ds = c.float(p + param::DATA_SCALE);
            scale_at(c, v80 + 8, ds);
            call::<()>(c, F_sceVu0ApplyMatrix, &[v80.into(), m0.into(), v80.into()]);
            let vx = c.float(v80);
            c.set_float(m0 + 0x30, vx);
            let vy = c.float(v80 + 4);
            c.set_float(m0 + 0x34, vy);
            let vz = c.float(v80 + 8);
            c.set_float(m0 + 0x38, vz);
            let bind_root_m10 = bind + chr::ROOT_BONE + slot::MATRIX10;
            call::<()>(c, F_sceVu0MulMatrix, &[root_m10.into(), bind_root_m10.into(), m0.into()]);
        } else if c.word(chr + chr::ORG_MATRIX) != 0 {
            let org = c.word(chr + chr::ORG_MATRIX);
            call::<()>(c, F_sceVu0CopyMatrix, &[root_m10.into(), org.into()]);
        } else {
            call::<()>(c, F_sceVu0UnitMatrix, &[SPAD_MAT.into()]);
            let pp = c.word(chr + chr::PARAM);
            let f30 = c.float(pp + param::DATA_SCALE);
            let pm = c.word(chr + chr::PARAM);
            let one = fmul(fdiv(f30, c.float(pm + param::MOTION_SCALE)), 0.01);
            let sx = fmul(c.float(chr + chr::SCALE_X), one);
            c.set_float(SPAD_MAT, sx);
            let sy = fmul(c.float(chr + chr::SCALE_Y), one);
            c.set_float(SPAD_MAT + 0x14, sy);
            let sz = fmul(c.float(chr + chr::SCALE_Z), one);
            c.set_float(SPAD_MAT + 0x28, sz);
            if !feq(c.float(chr + chr::ROT_X_TARGET), 0.0) {
                let cur = c.float(chr + chr::ROT_X);
                let target = c.float(chr + chr::ROT_X_TARGET);
                let step = c.float(chr + chr::ROT_X_STEP);
                let rx = sg_angle_approach(c, cur, target, step);
                c.set_float(chr + chr::ROT_X, rx);
                let rxv = c.float(chr + chr::ROT_X);
                call::<()>(c, F_sceVu0RotMatrixX, &[SPAD_MAT.into(), SPAD_MAT.into(), rxv.into()]);
            }
            let rot = c.float(chr + chr::ROT);
            let mut ry = fsub(-rot, 1.570796);
            let ry2 = ry;
            if !(flt(ry, 62.83184) && flt(-62.83184, ry)) {
                let arg = ry as f64;
                call::<i32>(
                    c,
                    F_sprintf,
                    &[g_SgStringWorkBuf.into(), g_ChrRadianErrorFmt.into(), Value::from(arg.to_bits())],
                );
            }
            if flt(PI, ry2) {
                loop {
                    ry = fsub(ry, TWO_PI);
                    if !flt(PI, ry) {
                        break;
                    }
                }
            }
            while flt(ry, -PI) {
                ry = fadd(ry, TWO_PI);
            }
            call::<()>(c, F_sceVu0RotMatrixY, &[SPAD_MAT.into(), SPAD_MAT.into(), ry.into()]);
            let tx = fadd(c.float(chr + chr::POSITION), c.float(chr + chr::OFFSET_X));
            c.set_float(SPAD_MAT + 0x30, tx);
            let ty = fadd(c.float(chr + chr::POSITION + 4), c.float(chr + chr::OFFSET_X + 4));
            c.set_float(SPAD_MAT + 0x34, ty);
            let tz = fadd(c.float(chr + chr::POSITION + 8), c.float(chr + chr::OFFSET_X + 8));
            c.set_float(SPAD_MAT + 0x38, tz);
            call::<()>(c, F_sceVu0CopyMatrix, &[root_m10.into(), SPAD_MAT.into()]);
        }
        call::<()>(c, F_sceVu0UnitMatrix, &[m40.into()]);
        let pp = c.word(chr + chr::PARAM);
        let f114 = c.float(chr + chr::ORG_MATRIX_SCALE);
        let f3c = c.float(pp + param::INV_DATA_SCALE);
        let m00 = fdiv(f3c, fmul(c.float(chr + chr::SCALE_X), f114));
        c.set_float(m40, m00);
        let m11 = fdiv(f3c, fmul(c.float(chr + chr::SCALE_Y), f114));
        c.set_float(m40 + 0x14, m11);
        let m22 = fdiv(f3c, fmul(c.float(chr + chr::SCALE_Z), f114));
        c.set_float(m40 + 0x28, m22);
        call::<()>(c, F_sceVu0MulMatrix, &[root_m50.into(), root_m10.into(), m40.into()]);
        let mut s = c.word(chr + chr::SLOTS);
        let mut i: i32 = 0;
        while i < c.u16(c.word(chr + chr::HDR) + hdr::BONE_COUNT) as i32 {
            let rm = c.word(s + slot::REPLACE_MATRIX);
            if rm != 0 {
                let base = s + slot::BASE_MATRIX;
                call::<()>(c, F_sceVu0CopyMatrix, &[base.into(), rm.into()]);
                c.set_word(s + slot::REPLACE_MATRIX, 0);
            } else {
                call::<()>(c, F_sceVu0UnitMatrix, &[SPAD_MAT.into()]);
                let sx = c.float(s + slot::SCALE);
                c.set_float(SPAD_MAT, sx);
                let sy = c.float(s + slot::SCALE + 4);
                c.set_float(SPAD_MAT + 0x14, sy);
                let sz = c.float(s + slot::SCALE + 8);
                c.set_float(SPAD_MAT + 0x28, sz);
                let r0 = c.float(s + slot::ROTATION);
                call::<()>(c, F_sceVu0RotMatrixX, &[SPAD_MAT.into(), SPAD_MAT.into(), r0.into()]);
                let r1 = c.float(s + slot::ROTATION + 4);
                call::<()>(c, F_sceVu0RotMatrixY, &[SPAD_MAT.into(), SPAD_MAT.into(), r1.into()]);
                let r2 = c.float(s + slot::ROTATION + 8);
                call::<()>(c, F_sceVu0RotMatrixZ, &[SPAD_MAT.into(), SPAD_MAT.into(), r2.into()]);
                let t0 = c.float(s + slot::TRANSLATION);
                c.set_float(SPAD_MAT + 0x30, t0);
                let t1 = c.float(s + slot::TRANSLATION + 4);
                c.set_float(SPAD_MAT + 0x34, t1);
                let t2 = c.float(s + slot::TRANSLATION + 8);
                c.set_float(SPAD_MAT + 0x38, t2);
                let parent = c.word(s + slot::PARENT);
                let parent_base = parent + slot::BASE_MATRIX;
                call::<()>(c, F_sceVu0MulMatrix, &[(s + slot::BASE_MATRIX).into(), parent_base.into(), SPAD_MAT.into()]);
                if c.word(s + slot::QUAT_MATRIX) != 0 {
                    ch_elem_calc_quaternion(c, s);
                }
            }
            s = s.wrapping_add(slot::SIZE);
            i += 1;
        }
    });
}

pub fn ch_elem_get_direct(c: &mut Ctx, chr: u32, key: i32) -> i32 {
    let p = c.word(chr + chr::PARAM);
    let tbl = c.word(p + param::TBL6C);
    let mut n = c.int(tbl + param_tbl::ENTRY2_COUNT).wrapping_sub(1);
    let mut e = c.word(tbl + param_tbl::ENTRY2_ADDRESS);
    while n != -1 {
        if (c.u16(e + param_entry::KEY) & 0x3fff) as i32 == key {
            return c.i16(e + param_entry::VAL) as i32;
        }
        e = e.wrapping_add(param_entry::SIZE);
        n = n.wrapping_sub(1);
    }
    0
}

pub fn ch_elem_get_attr(c: &mut Ctx, chr: u32, key: i32, attr: u32, vec: u32) -> i32 {
    c.set_int(attr, 0);
    if vec != 0 {
        c.set_float(vec, 0.0);
        c.set_float(vec + 4, 0.0);
        c.set_float(vec + 8, 0.0);
        c.set_float(vec + 12, 1.0);
    }
    let p = c.word(chr + chr::PARAM);
    let t = c.word(p + param::TBL6C);
    if t == 0 {
        return 0;
    }
    let mut n = c.int(t + param_tbl::ENTRY2_COUNT).wrapping_sub(1);
    let mut e = c.word(t + param_tbl::ENTRY2_ADDRESS);
    while n != -1 {
        if (c.u16(e + param_entry::KEY) & 0x3fff) as i32 == key {
            let v = c.i16(e + param_entry::VAL) as i32;
            c.set_int(attr, v);
            match (c.u16(e + param_entry::KEY) & 0xc000) as i32 {
                0 => {
                    if vec != 0 {
                        c.set_float(vec, 0.0);
                        c.set_float(vec + 4, 0.0);
                        c.set_float(vec + 8, 0.0);
                        c.set_float(vec + 12, 1.0);
                    }
                    return 0;
                }
                0x4000 => {
                    if vec != 0 {
                        let ds = c.float(p + param::DATA_SCALE);
                        let ms = c.float(p + param::MOTION_SCALE);
                        let s = fmul(fdiv(fdiv(10000.0, ds), ds), ms);
                        let x = fmul(c.float(e + param_entry::OFFSET), s);
                        c.set_float(vec, x);
                        let y = fmul(c.float(e + param_entry::OFFSET + 4), s);
                        c.set_float(vec + 4, y);
                        let z = fmul(c.float(e + param_entry::OFFSET + 8), s);
                        c.set_float(vec + 8, z);
                        c.set_float(vec + 12, 1.0);
                    }
                    return 1;
                }
                0x8000 => return 2,
                _ => return 0,
            }
        }
        e = e.wrapping_add(param_entry::SIZE);
        n = n.wrapping_sub(1);
    }
    0
}

pub fn ch_optpos_get_exist(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    (!feq(c.float(opt_at(chr, i) + 12), 0.0)) as i32
}

pub fn ch_optpos_get(c: &mut Ctx, a: u32, i: i32, b: u32) {
    if feq(c.float(opt_at(a, i) + 12), 0.0) {
        if feq(c.float(opt_at(a, 0) + 12), 0.0) {
            let m = a + chr::ROOT_BONE + slot::MATRIX10;
            let x = c.float(m + 0x30);
            c.set_float(b, x);
            let y = c.float(m + 0x34);
            c.set_float(b + 4, y);
            let z = c.float(m + 0x38);
            c.set_float(b + 8, z);
            c.set_float(b + 12, 1.0);
        } else {
            copy_vec(c, b, opt_at(a, 0));
        }
    } else {
        copy_vec(c, b, opt_at(a, i));
    }
}

pub fn ch_optpos_get_camera_ref(c: &mut Ctx, chr: u32, dst: u32) {
    copy_vec(c, dst, chr + chr::CAMERA_REF);
}

pub fn ch_optpos_get_base(c: &mut Ctx, a: u32, b: u32) {
    ch_optpos_get(c, a, 0, b);
}

pub fn ch_optpos_get_element(c: &mut Ctx, a: u32, b: i32, offset: u32) -> i32 {
    with_stack(c, 4, |c, out| {
        ch_elem_get_attr(c, a, b, out, offset);
        c.int(out)
    })
}

pub fn ch_optpos_get_matrix(c: &mut Ctx, a: u32, b: i32, cp: i32, d: u32) {
    with_stack(c, 4, |c, out| {
        ch_elem_get_attr(c, a, b, out, cp as u32);
        let v = c.int(out);
        call::<()>(c, F_Ch_ElemGetMatrix, &[a.into(), v.into(), d.into()]);
    });
}

pub fn ch_optpos_get_bottom(c: &mut Ctx, chr: u32, dst: u32) {
    copy_vec(c, dst, chr + chr::BOTTOM);
}

pub fn ch_optpos_get_top(c: &mut Ctx, chr: u32, dst: u32) {
    copy_vec(c, dst, chr + chr::TOP);
}

pub fn ch_optpos_calc(c: &mut Ctx, chr: u32) {
    for i in (0..=21).rev() {
        c.set_float(opt_at(chr, i) + 12, 0.0);
    }
    let p = c.word(chr + chr::PARAM);
    let tbl = c.word(p + param::TBL6C);
    if tbl == 0 {
        return;
    }
    let ds = c.float(p + param::DATA_SCALE);
    let ms = c.float(p + param::MOTION_SCALE);
    let s = fmul(fdiv(fdiv(10000.0, ds), ds), ms);
    let n = c.int(tbl + param_tbl::ENTRY2_COUNT);
    let entries = c.word(tbl + param_tbl::ENTRY2_ADDRESS);
    with_stack(c, 112, |c, st| {
        let m = st;
        let v1 = st + 64;
        let v2 = st + 80;
        let v3 = st + 96;
        let mut e = entries;
        let mut i: i32 = 0;
        while i < n {
            let idx = (c.u16(e + param_entry::KEY) & 0x3fff) as i32;
            let val = c.i16(e + param_entry::VAL) as i32;
            let bone = slot_at(c, chr, val) + slot::BASE_MATRIX;
            call::<()>(c, F_sceVu0MulMatrix, &[m.into(), (chr + chr::ROOT_BONE + slot::MATRIX10).into(), bone.into()]);
            match c.u16(e + param_entry::KEY) & 0xc000 {
                0 | 0x8000 => {
                    let x = c.float(m + 0x30);
                    c.set_float(opt_at(chr, idx), x);
                    let y = c.float(m + 0x34);
                    c.set_float(opt_at(chr, idx) + 4, y);
                    let z = c.float(m + 0x38);
                    c.set_float(opt_at(chr, idx) + 8, z);
                }
                0x4000 => {
                    let x = fmul(c.float(e + param_entry::OFFSET), s);
                    c.set_float(v1, x);
                    let y = fmul(c.float(e + param_entry::OFFSET + 4), s);
                    c.set_float(v1 + 4, y);
                    let z = fmul(c.float(e + param_entry::OFFSET + 8), s);
                    c.set_float(v1 + 8, z);
                    c.set_float(v1 + 12, 1.0);
                    call::<()>(c, F_sceVu0ApplyMatrix, &[opt_at(chr, idx).into(), m.into(), v1.into()]);
                }
                _ => {}
            }
            c.set_float(opt_at(chr, idx) + 12, 1.0);
            e = e.wrapping_add(param_entry::SIZE);
            i += 1;
        }
        ch_optpos_get(c, chr, 0, v2);
        copy_vec(c, chr + chr::CAMERA_REF, v2);
        let cy = fsub(c.float(chr + chr::CAMERA_REF + 4), c.float(chr + chr::CAM_HEIGHT));
        c.set_float(chr + chr::CAMERA_REF + 4, cy);
        ch_optpos_get(c, chr, 7, v2);
        ch_optpos_get(c, chr, 8, v3);
        let x = fmul(fadd(c.float(v2), c.float(v3)), 0.5);
        c.set_float(v2, x);
        let z = fmul(fadd(c.float(v2 + 8), c.float(v3 + 8)), 0.5);
        c.set_float(v2 + 8, z);
        let y = if flt(c.float(v3 + 4), c.float(v2 + 4)) { c.float(v2 + 4) } else { c.float(v3 + 4) };
        c.set_float(v2 + 4, y);
        ch_optpos_get(c, chr, 1, v3);
        copy_vec(c, chr + chr::PREVIOUS_BOTTOM, chr + chr::BOTTOM);
        let x = fmul(fadd(c.float(v3), c.float(v2)), 0.5);
        c.set_float(v2, x);
        c.set_float(v3, x);
        let z = fmul(fadd(c.float(v3 + 8), c.float(v2 + 8)), 0.5);
        c.set_float(v2 + 8, z);
        c.set_float(v3 + 8, z);
        copy_vec(c, chr + chr::BOTTOM, v2);
        copy_vec(c, chr + chr::TOP, v3);
        let mut dy1 = fsub(c.float(chr + chr::TOP + 4), c.float(chr + chr::BOTTOM + 4));
        if flt(dy1, 0.0) {
            dy1 = -dy1;
        }
        c.set_float(chr + chr::OPT_HEIGHT, dy1);
        let mut dy2 = fsub(c.float(chr + chr::POSITION + 4), c.float(chr + chr::BOTTOM + 4));
        if flt(dy2, 0.0) {
            dy2 = -dy2;
        }
        let vy = fsub(c.float(v2 + 4), fmul(dy1, 0.8));
        c.set_float(v2 + 4, vy);
        c.set_float(chr + chr::BOTTOM_DISTANCE, dy2);
        copy_vec(c, chr + chr::V6D0, v2);
    });
}

pub fn ch_elem_set_replace_matrix(c: &mut Ctx, chr: u32, i: i32, v: u32) {
    let s = slot_at(c, chr, i);
    c.set_word(s + slot::REPLACE_MATRIX, v);
}

pub fn ch_elem_set_quat_matrix(c: &mut Ctx, chr: u32, i: i32, f: f32, v: u32) {
    let s = slot_at(c, chr, i);
    c.set_word(s + slot::QUAT_MATRIX, v);
    c.set_float(s + slot::QUAT_RATIO, f);
}

pub fn sg_vector_get_length2(c: &mut Ctx, a: u32, b: u32) -> f32 {
    let d0 = fsub(c.float(b), c.float(a));
    let d1 = fsub(c.float(b + 4), c.float(a + 4));
    let d2 = fsub(c.float(b + 8), c.float(a + 8));
    let sum = fadd(fadd(fmul(d0, d0), fmul(d1, d1)), fmul(d2, d2));
    call::<f32>(c, F_sqrtf, &[sum.into()])
}

pub fn sg_vector_get_length(c: &mut Ctx, v: u32) -> f32 {
    let v0 = c.float(v);
    let v1 = c.float(v + 4);
    let v2 = c.float(v + 8);
    let sum = fadd(fadd(fmul(v0, v0), fmul(v1, v1)), fmul(v2, v2));
    call::<f32>(c, F_sqrtf, &[sum.into()])
}

pub fn ch_id_enable_shade(c: &mut Ctx, chr: u32, v: i32) {
    flag_set(c, chr, 18, v);
}

pub fn ch_id_shade_calc(c: &mut Ctx, chr: u32) {
    let exist = call::<i32>(c, F_Sg_IdExistShade, &[]) as i8;
    if exist == 0 {
        return;
    }
    if !flag_bit(c, chr, 18) {
        return;
    }
    with_stack(c, 16, |c, v| {
        let l0 = sg_vector_get_length2(c, chr + 0x40, chr + 0x90);
        c.set_float(v, l0);
        let l1 = sg_vector_get_length2(c, chr + 0x40, chr + 0xa0);
        c.set_float(v + 4, l1);
        let l2 = sg_vector_get_length2(c, chr + 0x40, chr + 0xb0);
        c.set_float(v + 8, l2);
        call::<()>(c, F_sceVu0Normalize, &[v.into(), v.into()]);
        for k in [0u32, 4, 8] {
            let x = fsub(1.0, c.float(v + k));
            c.set_float(v + k, x);
        }
        call::<()>(c, F_sceVu0Normalize, &[v.into(), v.into()]);
        let s0 = call::<i32>(c, F_Ch_IdGetShade0, &[chr.into()]);
        let x0 = fmul(c.float(v), fdiv(s0 as f32, 31.0));
        c.set_float(v, x0);
        let s1 = call::<i32>(c, F_Ch_IdGetShade1, &[chr.into()]);
        let x1 = fmul(c.float(v + 4), fdiv(s1 as f32, 31.0));
        c.set_float(v + 4, x1);
        let s2 = call::<i32>(c, F_Ch_IdGetShade2, &[chr.into()]);
        let x2 = fmul(c.float(v + 8), fdiv(s2 as f32, 31.0));
        c.set_float(v + 8, x2);
        let len = sg_vector_get_length(c, v);
        call::<()>(c, F_Ch_SetShadeID, &[chr.into(), len.into(), 3i32.into()]);
    });
}

pub fn ch_effect_set_motion_event_func(c: &mut Ctx, chr: u32, callback: u32, context: i32) {
    c.set_word(chr + chr::EVENT_CALLBACK, callback);
    c.set_int(chr + chr::EVENT_CONTEXT, context);
}

pub fn ch_set_dump_mot_ev(c: &mut Ctx, v: i8) {
    c.set_u8(g_ChrDumpMotEv, v as u8);
}

pub fn ch_get_dump_mot_ev(c: &mut Ctx) -> i8 {
    c.i8(g_ChrDumpMotEv)
}

pub fn ch_mot_event(c: &mut Ctx, chr: u32) {
    if c.word(chr + chr::EVENTS) == 0 {
        return;
    }
    let cur = c.int(chr + chr::APPLIED_FRAME) >> 8;
    let prev = c.i16(chr + chr::PREVIOUS_EVENT_FRAME) as i32;
    if prev < cur {
        let mut ev = c.word(chr + chr::EVENTS);
        let mut i: i32 = 0;
        while i < c.i16(chr + chr::EVENT_COUNT) as i32 {
            let end = c.i16(ev + motion_event::END_FRAME) as i32;
            let start = c.i16(ev + motion_event::START_FRAME) as i32;
            if prev < end && cur >= start {
                let kind = c.i8(ev + motion_event::KIND) as i32;
                let value = c.i16(ev + motion_event::VALUE) as i32;
                match kind {
                    5 => {
                        let id = c.int(chr + chr::BATTLE_CHR_NUM);
                        call::<i32>(c, F_MsEffectSignal, &[id.into(), value.into(), 0i32.into()]);
                    }
                    1 => {
                        call::<()>(c, F_Ch_Sound, &[chr.into(), value.into()]);
                    }
                    3 => {
                        if c.word(chr + chr::TEXTURE_ANIM) != 0 {
                            let slot_no = c.int(chr + chr::TEXTURE_ANIM_SLOT);
                            let u = c.u16(ev + motion_event::VALUE) as i32;
                            call::<()>(c, F_tex_anim_no_set, &[slot_no.into(), (u >> 8).into(), (u & 0xff).into()]);
                        }
                    }
                    2 => {
                        let cb = c.word(chr + chr::EVENT_CALLBACK);
                        if cb != 0 {
                            let ctx = c.int(chr + chr::EVENT_CONTEXT);
                            call::<()>(c, cb, &[ctx.into(), value.into()]);
                        }
                    }
                    _ => {}
                }
            }
            let extra = c.i8(ev + motion_event::EXTRA_WORDS) as i32;
            let step = extra.wrapping_mul(4).wrapping_add(8);
            ev = ev.wrapping_add(step as u32);
            i += 1;
        }
    }
    c.set_u16(chr + chr::PREVIOUS_EVENT_FRAME, cur as u16);
}

pub fn ch_all_clear_flags24(c: &mut Ctx) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 {
            flag_set(c, p, 24, 0);
            flag_set(c, p, 25, 0);
            flag_set(c, p, 26, 0);
        }
        p = p.wrapping_add(CHR_SIZE);
    }
}

pub fn ch_move_chr_blk(c: &mut Ctx, a: u32, b: u32) {
    let mut blk: u32 = 0;
    for i in 0..40u32 {
        let e = chrblk.wrapping_add(i.wrapping_mul(CHR_PARAM_SIZE));
        if c.int(e + chr_param::ID) != -1 && c.word(e + param::TBL6C) == b {
            blk = e;
        }
    }
    if blk != 0 {
        call::<()>(c, F_Ch_CbArcMapping, &[blk.into(), a.into()]);
        let diff = a.wrapping_sub(b) as i32;
        let mut p = c.word(g_ChrPool);
        while p != pool_end(c) {
            if c.i8(p + chr::ACTIVE) != 0 && c.word(p + chr::PARAM) == blk {
                call::<()>(c, F_Ch_CbMapping, &[p.into(), blk.into()]);
                call::<()>(c, F_Ch_TextureReMapping, &[p.into()]);
                if c.word(p + chr::TEXTURE_ANIM) != 0 {
                    let pp = c.word(p + chr::PARAM);
                    let textures = c.word(pp + param::TEXTURES);
                    let slot_no = c.int(p + chr::TEXTURE_ANIM_SLOT);
                    call::<()>(c, F_chr_texanim_memory_move, &[textures.into(), slot_no.into()]);
                }
                let remap = c.word(p + chr::BONE_REMAP);
                if remap != 0 {
                    c.set_word(p + chr::BONE_REMAP, remap.wrapping_add(diff as u32));
                }
            }
            p = p.wrapping_add(CHR_SIZE);
        }
    }
}

pub fn ch_cloth_reset_relation(c: &mut Ctx, chr: u32) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 && !flag_bit(c, p, 23) && p != chr && c.word(p + chr::BIND_TARGET) == chr {
            call::<()>(c, F_Ch_ClothReset, &[p.into()]);
        }
        p = p.wrapping_add(CHR_SIZE);
    }
}

pub fn ch_cloth_reset_all(c: &mut Ctx) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 {
            call::<()>(c, F_Ch_ClothReset, &[p.into()]);
        }
        p = p.wrapping_add(CHR_SIZE);
    }
}

pub fn move_chr_blk_(c: &mut Ctx) {
    for i in 0..40u32 {
        let e = chrblk.wrapping_add(i.wrapping_mul(CHR_PARAM_SIZE));
        if c.int(e + chr_param::ID) != -1 {
            let old = c.word(e + param::TBL6C);
            let size = call::<i32>(c, F_Sg_MemGetSize, &[old.into()]);
            call::<()>(c, F_Sg_MemSetAlign, &[0x80i32.into()]);
            let src_name = g_ChrBlkSrcFileName;
            let mem = call::<u32>(c, F_user_malloc, &[size.into(), 6i32.into(), src_name.into(), 0x4b8i32.into()]);
            call::<u32>(c, F_memcpy, &[mem.into(), old.into(), (size as u32).into()]);
            call::<()>(c, F_user_free, &[old.into(), 6i32.into()]);
            ch_move_chr_blk(c, mem, old);
        }
    }
}

pub fn ch_get_vel(c: &mut Ctx, chr: u32, out: u32) {
    let x = fsub(c.float(chr + chr::PREVIOUS_POSITION), c.float(chr + chr::POSITION));
    c.set_float(out, x);
    let y = fsub(c.float(chr + chr::PREVIOUS_POSITION + 4), c.float(chr + chr::POSITION + 4));
    c.set_float(out + 4, y);
    let z = fsub(c.float(chr + chr::PREVIOUS_POSITION + 8), c.float(chr + chr::POSITION + 8));
    c.set_float(out + 8, z);
}

pub fn ch_get_vel2(c: &mut Ctx, chr: u32, out: u32) {
    let x = fsub(c.float(chr + chr::LAST_DRAW_POSITION), c.float(chr + chr::POSITION));
    c.set_float(out, x);
    let y = fsub(c.float(chr + chr::LAST_DRAW_POSITION + 4), c.float(chr + chr::POSITION + 4));
    c.set_float(out + 4, y);
    let z = fsub(c.float(chr + chr::LAST_DRAW_POSITION + 8), c.float(chr + chr::POSITION + 8));
    c.set_float(out + 8, z);
}

pub fn func_00109b80(_c: &mut Ctx) {}

pub fn ch_mouth_set_auto_talk(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + chr::MOUTH, v as u8);
}

pub fn ch_mouth_get_auto_talk(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::MOUTH)
}

pub fn ch_gui_set_mouth_th(c: &mut Ctx, v: i32) {
    let mut v = v;
    if v < 0 {
        v = 0;
    }
    if v > 200 {
        v = 200;
    }
    c.set_u16(g_ChrMouthTh, v as u16);
}

pub fn ch_gui_get_mouth_th(c: &mut Ctx) -> i16 {
    c.i16(g_ChrMouthTh)
}

pub fn ch_gui_set_talk(c: &mut Ctx, a: i8, b: i8) {
    c.set_u8(g_ChrGuiTalkA, a as u8);
    c.set_u8(g_ChrGuiTalkB, b as u8);
}

pub fn ch_gui_get_talk(c: &mut Ctx) -> i8 {
    c.i8(g_ChrGuiTalkA)
}

pub fn ch_mouth_init(c: &mut Ctx, chr: u32) {
    c.set_float(chr + chr::MOUTH + mouth::F04, 1234.0);
}

pub fn ch_mouth(c: &mut Ctx, chr: u32) {
    let m = chr + chr::MOUTH;
    let talk = c.i8(g_ChrGuiTalkA);
    let mut close = false;
    match talk {
        1 | 3 => {}
        2 => close = true,
        _ => {
            if c.i8(m + mouth::B00) == 0 {
                close = true;
            }
        }
    }
    if close || c.u8(m + mouth::B0D) == 0 {
        if !close {
            let r = call::<i32>(c, F_rand, &[]) >> 5;
            c.set_u16(m + mouth::H0A, r as u16);
            let h = c.i16(m + mouth::H0A) as i32;
            if h < 0 {
                c.set_u16(m + mouth::H0A, (-h) as u16);
            }
            let h = c.i16(m + mouth::H0A) as i32;
            c.set_u16(m + mouth::H0A, (h % 100 - 30) as u16);
            if c.i16(m + mouth::H0A) < 0 {
                c.set_u16(m + mouth::H0A, 0);
            }
        } else {
            if c.i16(m + mouth::H08) == c.i16(m + mouth::H0A) && c.i16(m + mouth::H08) == 0 {
                return;
            }
            c.set_u16(m + mouth::H0A, 0);
        }
        let r = call::<i32>(c, F_rand, &[]);
        c.set_u8(m + mouth::B0D, ((((r >> 5) & 3) + 1) as u8));
        let r2 = call::<i32>(c, F_rand, &[]);
        let r3 = ((r2 >> 5) as u8) as u32;
        c.set_u8(m + mouth::B0F, ((r3 % 20) + 1) as u8);
    }

    if c.i8(g_ChrGuiTalkA) == 1 {
        let idx = c.i8(g_ChrGuiTalkB) as i32 as u32;
        let addr = g_ChrMouthTalkTable.wrapping_add(idx);
        let v = c.u8(addr) as u16;
        c.set_u16(m + mouth::H0A, v);
    }
    let b0d = c.u8(m + mouth::B0D).wrapping_sub(1);
    c.set_u8(m + mouth::B0D, b0d);

    let h08 = c.i16(m + mouth::H08) as i32;
    let h0a = c.i16(m + mouth::H0A) as i32;
    if h08 != h0a {
        if h08 > h0a {
            let v = (h08 - c.u8(m + mouth::B0F) as i32) as i16;
            c.set_u16(m + mouth::H08, v as u16);
            if c.i16(m + mouth::H08) < c.i16(m + mouth::H0A) {
                let t = c.i16(m + mouth::H0A);
                c.set_u16(m + mouth::H08, t as u16);
            }
        } else {
            let v = (h08 + c.u8(m + mouth::B0F) as i32) as i16;
            c.set_u16(m + mouth::H08, v as u16);
            if c.i16(m + mouth::H08) > c.i16(m + mouth::H0A) {
                let t = c.i16(m + mouth::H0A);
                c.set_u16(m + mouth::H08, t as u16);
            }
        }
    }

    let elem_idx = ch_optpos_get_element(c, chr, 0xd, 0);
    if elem_idx != 0 {
        let elem = slot_at(c, chr, elem_idx);
        let info = c.word(chr + chr::PARAM);
        let mut deg = c.i16(m + mouth::H08) as f32;
        deg = fdiv(deg, 10.0);
        if c.u8(info + param::MOUTH_REVERSE) != 0 {
            deg = -deg;
        }
        let prod = fmul(deg, PI);
        let angle = wrap_angle(fdiv(prod, 180.0));
        let f44 = c.float(info + param::MOUTH_ROT_X);
        c.set_float(elem + slot::ROTATION, f44);
        let f48 = c.float(info + param::MOUTH_ROT_Y);
        c.set_float(elem + slot::ROTATION + 4, f48);
        let a = c.float(info + param::MOUTH_ROT_Z);
        c.set_float(elem + slot::ROTATION + 8, a);
        match c.u8(info + param::MOUTH_AXIS) {
            0 => {
                let x = fadd(f44, angle);
                c.set_float(elem + slot::ROTATION, x);
            }
            1 => {
                let y = fadd(f48, angle);
                c.set_float(elem + slot::ROTATION + 4, y);
            }
            2 => {
                let z = fadd(a, angle);
                c.set_float(elem + slot::ROTATION + 8, z);
            }
            _ => {}
        }
    }

    if c.word(chr + chr::TEXTURE_ANIM) != 0 {
        let slot_no = c.int(chr + chr::TEXTURE_ANIM_SLOT);
        let value = if c.i16(m + mouth::H08) as i32 > c.i16(g_ChrMouthTh) as i32 { 0i32 } else { 1i32 };
        call::<()>(c, F_tex_anim_pos_set, &[slot_no.into(), 1i32.into(), value.into()]);
    }
}

pub fn ch_elem_calc_quaternion(c: &mut Ctx, slot: u32) {
    let t = c.float(slot + slot::QUAT_RATIO);
    if !feq(t, 0.0) {
        let x = c.float(slot + slot::POS);
        let y = c.float(slot + slot::POS + 4);
        let z = c.float(slot + slot::POS + 8);
        if feq(t, 1.0) {
            let qm = c.word(slot + slot::QUAT_MATRIX);
            call::<()>(c, F_sceVu0CopyMatrix, &[(slot + slot::BASE_MATRIX).into(), qm.into()]);
        } else {
            with_stack(c, 32, |c, q| {
                let q0 = q;
                let q1 = q + 16;
                let base = slot + slot::BASE_MATRIX;
                call::<()>(c, F_Sg_MatrixToQuaternion, &[base.into(), q0.into()]);
                let qm = c.word(slot + slot::QUAT_MATRIX);
                call::<()>(c, F_Sg_MatrixToQuaternion, &[qm.into(), q1.into()]);
                let ratio = c.float(slot + slot::QUAT_RATIO);
                call::<()>(c, F_Sg_QuaternionSlerp, &[q0.into(), q1.into(), q1.into(), ratio.into()]);
                call::<()>(c, F_Sg_QuaternionToMatrix, &[q1.into(), base.into()]);
            });
        }
        c.set_float(slot + slot::POS, x);
        c.set_float(slot + slot::POS + 4, y);
        c.set_float(slot + slot::POS + 8, z);
    }
}

game! {
    F_Ch_GetFuka => ch_get_fuka(i32) -> i32;
    F_Ch_SetFuka => ch_set_fuka(i32, i32);
    F_Sg_AngleApproach => sg_angle_approach(f32, f32, f32) -> f32;
    F_Ch_MoveMotion => ch_move_motion(u32);
    F_Sg_SetSuimen => sg_set_suimen(f32);
    F_Sg_GetSuimen => sg_get_suimen() -> f32;
    F_Sg_SetWaterLimit => sg_set_water_limit(f32);
    F_Ch_AutoMotion => ch_auto_motion(u32);
    F_Ch_GetMotionType => ch_get_motion_type(u32) -> i8;
    F_FloatTween_Step => float_tween_step(u32);
    F_Ch_GuiSetCalcNormAll => ch_gui_set_calc_norm_all(i32);
    F_Ch_GuiGetCalcNormal => ch_gui_get_calc_normal() -> i32;
    F_Ch_ReserveCalcNorm => ch_reserve_calc_norm(u32);
    F_Ch_ReserveCalcNorm2 => ch_reserve_calc_norm2(u32);
    F_Ch_SetCalcNorm => ch_set_calc_norm(u32, i32) -> i32;
    F_Ch_GetCalcNorm => ch_get_calc_norm(u32) -> i32;
    F_Ch_SetCalcNorm2 => ch_set_calc_norm2(u32, i32);
    F_Ch_AllSetCalcNorm => ch_all_set_calc_norm(i32);
    F_Ch_AllReserveCalcNorm => ch_all_reserve_calc_norm();
    F_Ch_RequestCalcNormal => ch_request_calc_normal();
    F_Ch_CalcNormalAutoInit => ch_calc_normal_auto_init();
    F_Ch_DrawReserveCalcNorm => ch_draw_reserve_calc_norm();
    F_Apply_Envelope => apply_envelope(u32);
    F_Ch_SetRotX => ch_set_rot_x(u32, f32, f32);
    F_Ch_CalcElement => ch_calc_element(u32);
    F_Ch_ElemGetDirect => ch_elem_get_direct(u32, i32) -> i32;
    F_Ch_ElemGetAttr => ch_elem_get_attr(u32, i32, u32, u32) -> i32;
    F_Ch_OptposGetExist => ch_optpos_get_exist(u32, i32) -> i32;
    F_Ch_OptposGet => ch_optpos_get(u32, i32, u32);
    F_Ch_OptposGetCameraRef => ch_optpos_get_camera_ref(u32, u32);
    F_Ch_OptposGetBase => ch_optpos_get_base(u32, u32);
    F_Ch_OptposGetElement => ch_optpos_get_element(u32, i32, u32) -> i32;
    F_Ch_OptposGetMatrix => ch_optpos_get_matrix(u32, i32, i32, u32);
    F_Ch_OptposGetBottom => ch_optpos_get_bottom(u32, u32);
    F_Ch_OptposGetTop => ch_optpos_get_top(u32, u32);
    F_Ch_OptposCalc => ch_optpos_calc(u32);
    F_Ch_ElemSetReplaceMatrix => ch_elem_set_replace_matrix(u32, i32, u32);
    F_Ch_ElemSetQuatMatrix => ch_elem_set_quat_matrix(u32, i32, f32, u32);
    F_Sg_VectorGetLength2 => sg_vector_get_length2(u32, u32) -> f32;
    F_Sg_VectorGetLength => sg_vector_get_length(u32) -> f32;
    F_Ch_IdEnableShade => ch_id_enable_shade(u32, i32);
    F_Ch_IdShadeCalc => ch_id_shade_calc(u32);
    F_Ch_EffectSetMotionEventFunc => ch_effect_set_motion_event_func(u32, u32, i32);
    F_Ch_SetDumpMotEv => ch_set_dump_mot_ev(i8);
    F_Ch_GetDumpMotEv => ch_get_dump_mot_ev() -> i8;
    F_Ch_MotEvent => ch_mot_event(u32);
    F_Ch_AllClearFlags24 => ch_all_clear_flags24();
    F_Ch_MoveChrBlk => ch_move_chr_blk(u32, u32);
    F_Ch_ClothResetRelation => ch_cloth_reset_relation(u32);
    F_Ch_ClothResetAll => ch_cloth_reset_all();
    F_MoveChrBlk_ => move_chr_blk_();
    F_Ch_GetVel => ch_get_vel(u32, u32);
    F_Ch_GetVel2 => ch_get_vel2(u32, u32);
    F_func_00109B80 => func_00109b80();
    F_Ch_MouthSetAutoTalk => ch_mouth_set_auto_talk(u32, i32);
    F_Ch_MouthGetAutoTalk => ch_mouth_get_auto_talk(u32) -> i8;
    F_Ch_GuiSetMouthTh => ch_gui_set_mouth_th(i32);
    F_Ch_GuiGetMouthTh => ch_gui_get_mouth_th() -> i16;
    F_Ch_GuiSetTalk => ch_gui_set_talk(i8, i8);
    F_Ch_GuiGetTalk => ch_gui_get_talk() -> i8;
    F_Ch_MouthInit => ch_mouth_init(u32);
    F_Ch_Mouth => ch_mouth(u32);
    F_Ch_ElemCalcQuaternion => ch_elem_calc_quaternion(u32);
}
