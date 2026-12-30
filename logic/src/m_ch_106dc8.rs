//! Character sound cues and foot effects, and the binding of a character to a bone or element of another one (offsets, scale, matrices, positions).
use crate::prelude::*;

mod chr {
    pub const SOUND_ID: u32 = 0x190;
    pub const BATTLE_CHR_NUM: u32 = 0x198;
    pub const EVENT_CHAR_ID: u32 = 0x19c;
    pub const FLAGS: u32 = 0x1a0;
    pub const BIND_TARGET: u32 = 0x1a8;
    pub const BIND_ELEMENT: u32 = 0x1ac;
    pub const BIND_OFFSET: u32 = 0x1b0;
    pub const BIND_SCALE: u32 = 0x1c0;
    pub const BIND_TARGET_ID: u32 = 0x1c4;
    pub const PARAM: u32 = 0x1d0;
    pub const ROOT_MATRIX: u32 = 0x1f0;
    pub const ROOT_LIGHT_MATRIX: u32 = 0x230;
    pub const SLOTS: u32 = 0x320;
    /// Bit fields of the sound counters: 2 bits at bit 32, 1 bit at bit 34, 2 bits at bit 35.
    pub const SEQ_BITS: u32 = 0x834;
}

mod slot {
    pub const PARENT: u32 = 0x0;
    pub const SIZE: u32 = 0x140;
    pub const BASE_MATRIX: u32 = 0x90;
}

mod param {
    pub const MOTION_SCALE: u32 = 0x38;
}

/// Address of `chr->slots[i]`.
fn slot_addr(c: &Ctx, chr: u32, i: i32) -> u32 {
    c.word(chr + chr::SLOTS).wrapping_add((i as u32).wrapping_mul(slot::SIZE))
}

/// Reads the bit field of `width` bits at `shift` in the word at `at`, then adds 1 to it (wrapping in the field); returns the old value.
fn post_inc_bits(c: &mut Ctx, at: u32, shift: u32, width: u32) -> i32 {
    let w = c.word(at);
    let mask = ((1u32 << width) - 1) << shift;
    let old = (w & mask) >> shift;
    let new = ((old.wrapping_add(1)) << shift) & mask;
    c.set_word(at, (w & !mask) | new);
    old as i32
}

pub fn ch_sound_set_id(c: &mut Ctx, chr: u32, v_arg: i32) {
    c.set_u8(chr + chr::SOUND_ID, v_arg as u8);
}

pub fn ch_sound_foot_effect(c: &mut Ctx, chr: u32) {
    with_stack(c, 16, |c, a| {
        with_stack(c, 16, |c, b| {
            call::<()>(c, F_Ch_OptposGet, &[chr.into(), 8i32.into(), a.into()]);
            call::<()>(c, F_Ch_OptposGet, &[chr.into(), 7i32.into(), b.into()]);
            let (a1, b1) = (c.float(a + 4), c.float(b + 4));
            if flt(b1, a1) {
                call::<()>(c, F_op_et_bindeff2_walk, &[chr.into(), a.into(), 0i32.into(), 0i32.into()]);
            } else {
                call::<()>(c, F_op_et_bindeff2_walk, &[chr.into(), b.into(), 0i32.into(), 0i32.into()]);
            }
        })
    })
}

pub fn ch_sound(c: &mut Ctx, chr: u32, arg1: i32) {
    let lo = arg1 & 0xff;
    let hi = (arg1 >> 8) & 0xff;

    if hi == 0 {
        match lo {
            1 | 2 => {
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                let id = call::<i32>(c, F_Ch_IdGetSound, &[chr.into()]);
                let n = post_inc_bits(c, chr + chr::SEQ_BITS, 0, 2);
                let kind = if lo == 1 { 1i32 } else { 0i32 };
                call::<()>(c, F_SndKickFoot, &[kind.into(), foot.into(), id.into(), n.into()]);
                ch_sound_foot_effect(c, chr);
            }
            10 | 11 => {
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                let id = call::<i32>(c, F_Ch_IdGetSound, &[chr.into()]);
                let n = post_inc_bits(c, chr + chr::SEQ_BITS, 0, 2);
                call::<()>(c, F_SndKickFoot, &[0i32.into(), foot.into(), id.into(), n.into()]);
            }
            3 => {
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                let id = call::<i32>(c, F_Ch_IdGetSound, &[chr.into()]);
                let n = post_inc_bits(c, chr + chr::SEQ_BITS, 2, 1);
                call::<()>(c, F_SndKickFoot, &[4i32.into(), foot.into(), id.into(), n.into()]);
            }
            4 => {
                call::<i32>(c, F_Ch_GetDumpMotEv, &[]);
                let flag29 = (c.long(chr + chr::FLAGS) >> 29) & 1 != 0;
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                let id = call::<i32>(c, F_Ch_IdGetSound, &[chr.into()]);
                let n = post_inc_bits(c, chr + chr::SEQ_BITS, 3, 2);
                let kind = if flag29 { 3i32 } else { 2i32 };
                call::<()>(c, F_SndKickFoot, &[kind.into(), foot.into(), id.into(), n.into()]);
            }
            5 => {
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                let id = call::<i32>(c, F_Ch_IdGetSound, &[chr.into()]);
                call::<()>(c, F_SndKickFoot, &[5i32.into(), foot.into(), id.into(), 0i32.into()]);
            }
            12..=17 => {
                // The C fall-through adds 1 for each case from 17 down to 13, and 2 for case 12.
                let cnt = lo - 10;
                call::<i32>(c, F_Ch_GetDumpMotEv, &[]);
                let foot = c.i8(chr + chr::SOUND_ID) as i32;
                call::<()>(c, F_SndKickFoot, &[0xffi32.into(), foot.into(), 0i32.into(), cnt.into()]);
            }
            _ => {}
        }
    } else if hi == 1 {
        let battle_num = c.int(chr + chr::BATTLE_CHR_NUM);
        call::<i32>(c, F_MsChrSEplayMotion, &[battle_num.into(), lo.into()]);
        if lo == 6 {
            ch_sound_foot_effect(c, chr);
        }
    }
}

pub fn ch_bind_to_elem_direct(c: &mut Ctx, chr: u32, other: u32, v: i32) {
    c.set_word(chr + chr::BIND_TARGET, other);
    if other != 0 {
        let id = c.int(other + chr::EVENT_CHAR_ID);
        c.set_int(chr + chr::BIND_TARGET_ID, id);
    } else {
        c.set_int(chr + chr::BIND_TARGET_ID, -1);
    }
    c.set_int(chr + chr::BIND_ELEMENT, v);
    let p = chr + chr::BIND_OFFSET;
    c.set_float(p + 8, 0.0);
    c.set_float(p + 4, 0.0);
    c.set_float(p, 0.0);
    c.set_float(p + 12, 1.0);
}

fn motion_scale(c: &Ctx, chr: u32) -> f32 {
    c.float(c.word(chr + chr::PARAM) + param::MOTION_SCALE)
}

pub fn ch_bind_to_elem_direct_ofs(c: &mut Ctx, chr: u32, other: u32, v: i32, x: f32, y: f32, z: f32) {
    c.set_word(chr + chr::BIND_TARGET, other);
    if other != 0 {
        let id = c.int(other + chr::EVENT_CHAR_ID);
        c.set_int(chr + chr::BIND_TARGET_ID, id);
    } else {
        c.set_int(chr + chr::BIND_TARGET_ID, -1);
    }
    c.set_int(chr + chr::BIND_ELEMENT, v);
    let p = chr + chr::BIND_OFFSET;
    let s = motion_scale(c, chr);
    c.set_float(p, fmul(fmul(x, 100.0), s));
    let s = motion_scale(c, chr);
    c.set_float(p + 4, fmul(fmul(y, 100.0), s));
    let s = motion_scale(c, chr);
    c.set_float(p + 8, fmul(fmul(z, 100.0), s));
    c.set_float(p + 12, 1.0);
}

pub fn ch_bind_set_scale(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::BIND_SCALE, v);
}

pub fn ch_bind_to_elem(c: &mut Ctx, chr: u32, target: u32, v: i32) {
    c.set_word(chr + chr::BIND_TARGET, target);
    if target != 0 {
        let id = c.int(target + chr::EVENT_CHAR_ID);
        c.set_int(chr + chr::BIND_TARGET_ID, id);
        call::<i32>(
            c,
            F_Ch_ElemGetAttr,
            &[target.into(), v.into(), (chr + chr::BIND_ELEMENT).into(), (chr + chr::BIND_OFFSET).into()],
        );
    } else {
        c.set_int(chr + chr::BIND_TARGET_ID, -1);
    }
}

pub fn ch_elem_get_matrix(c: &mut Ctx, chr: u32, i: i32, dst: u32) {
    let s = slot_addr(c, chr, i);
    if dst != 0 {
        call::<()>(c, F_sceVu0MulMatrix, &[dst.into(), (chr + chr::ROOT_MATRIX).into(), (s + slot::BASE_MATRIX).into()]);
    }
}

pub fn ch_elem_get_base_matrix(c: &mut Ctx, chr: u32, i: i32, src: u32) -> u32 {
    let slot = slot_addr(c, chr, i);
    let dst = slot + slot::BASE_MATRIX;
    if src != 0 {
        call::<()>(c, F_sceVu0CopyMatrix, &[src.into(), dst.into()]);
    }
    dst
}

pub fn ch_get_root_global_matrix(c: &mut Ctx, chr: u32, src: u32) -> u32 {
    let dst = chr + chr::ROOT_MATRIX;
    if src != 0 {
        call::<()>(c, F_sceVu0CopyMatrix, &[src.into(), dst.into()]);
    }
    dst
}

pub fn ch_get_root_light_matrix(c: &mut Ctx, chr: u32, src: u32) -> u32 {
    let dst = chr + chr::ROOT_LIGHT_MATRIX;
    if src != 0 {
        call::<()>(c, F_sceVu0CopyMatrix, &[src.into(), dst.into()]);
    }
    dst
}

pub fn ch_elem_get_parent(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    let slot = slot_addr(c, chr, i);
    let parent = c.word(slot + slot::PARENT);
    c.int(parent + 4)
}

pub fn ch_elem_get_pos(c: &mut Ctx, chr: u32, bone: i32, input: u32, out: u32) {
    with_stack(c, 64, |c, matrix| {
        let s = slot_addr(c, chr, bone);
        call::<()>(c, F_sceVu0MulMatrix, &[matrix.into(), (chr + chr::ROOT_MATRIX).into(), (s + slot::BASE_MATRIX).into()]);
        if input != 0 {
            call::<()>(c, F_sceVu0ApplyMatrix, &[out.into(), matrix.into(), input.into()]);
        } else {
            let (x, y, z) = (c.float(matrix + 48), c.float(matrix + 52), c.float(matrix + 56));
            c.set_float(out, x);
            c.set_float(out + 4, y);
            c.set_float(out + 8, z);
        }
    })
}

game! {
    F_Ch_SoundSetId => ch_sound_set_id(u32, i32);
    F_Ch_SoundFootEffect => ch_sound_foot_effect(u32);
    F_Ch_Sound => ch_sound(u32, i32);
    F_Ch_BindToElemDirect => ch_bind_to_elem_direct(u32, u32, i32);
    F_Ch_BindToElemDirectOfs => ch_bind_to_elem_direct_ofs(u32, u32, i32, f32, f32, f32);
    F_Ch_BindSetScale => ch_bind_set_scale(u32, f32);
    F_Ch_BindToElem => ch_bind_to_elem(u32, u32, i32);
    F_Ch_ElemGetMatrix => ch_elem_get_matrix(u32, i32, u32);
    F_Ch_ElemGetBaseMatrix => ch_elem_get_base_matrix(u32, i32, u32) -> u32;
    F_Ch_GetRootGlobalMatrix => ch_get_root_global_matrix(u32, u32) -> u32;
    F_Ch_GetRootLightMatrix => ch_get_root_light_matrix(u32, u32) -> u32;
    F_Ch_ElemGetParent => ch_elem_get_parent(u32, i32) -> i32;
    F_Ch_ElemGetPos => ch_elem_get_pos(u32, i32, u32, u32);
}
