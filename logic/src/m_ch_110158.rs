//! Character (Chr) accessors: position, rotation, speed, gravity, tweened shade and alpha, body/clip/map flag bits.
use crate::prelude::*;

/// Offsets in `struct Chr` (size 0x840).
mod chr {
    pub const SIZE: u32 = 0x840;
    pub const ACTIVE: u32 = 0x2;
    pub const POS_X: u32 = 0x10;
    pub const POS_Y: u32 = 0x14;
    pub const POS_Z: u32 = 0x18;
    pub const PREV_POS_X: u32 = 0x20;
    pub const DISPLACEMENT: u32 = 0x50;
    pub const NORMAL: u32 = 0x80;
    pub const SHADE_EFFECT_R: u32 = 0xc0;
    pub const SHADE_EFFECT_G: u32 = 0xc4;
    pub const SHADE_EFFECT_B: u32 = 0xc8;
    pub const SPEED: u32 = 0x160;
    pub const ROT: u32 = 0x164;
    pub const DIR: u32 = 0x174;
    pub const GROUND_Y: u32 = 0x178;
    pub const FIELD_MODE: u32 = 0x191;
    pub const MOTION_TYPE: u32 = 0x192;
    pub const FLAGS: u32 = 0x1a0;
    pub const BIND_TARGET: u32 = 0x1a8;
    pub const TWEENS: u32 = 0x328;
    pub const GRAV: u32 = 0x510;
    pub const VM: u32 = 0x718;
    pub const TRIANGLE_INDEX: u32 = 0x82e;
}

/// Offsets in `struct FloatTween` (size 0xc).
mod float_tween {
    pub const SIZE: u32 = 0xc;
    pub const CUR: u32 = 0x0;
    pub const DST: u32 = 0x4;
    pub const FRAMES: u32 = 0x8;
}

/// Indices of `Chr.tweens`.
mod tween {
    pub const SHADE_R: u32 = 0;
    pub const SHADE_G: u32 = 1;
    pub const SHADE_B: u32 = 2;
    pub const ALPHA: u32 = 3;
    pub const SHADE_SCALE: u32 = 4;
    pub const LINKED_SCALE: u32 = 5;
    pub const EFFECT: u32 = 6;
}

/// Offsets in `struct ChrVm`, relative to `Chr.vm`.
mod vm {
    pub const PLAYING: u32 = 0x1c;
    pub const RESTART: u32 = 0x24;
    pub const WAIT_MOTION: u32 = 0x2a;
}

fn tween_at(chr: u32, index: u32) -> u32 {
    chr + chr::TWEENS + index * float_tween::SIZE
}

/// FLAGS_BIT(chr, n)
fn flag_bit(c: &Ctx, chr: u32, n: u32) -> i32 {
    (((c.long(chr + chr::FLAGS) as i64) >> n) as i32) & 1
}

/// FLAGS_SET(chr, n, v)
fn flag_set(c: &mut Ctx, chr: u32, n: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS) as i64;
    let new = (raw & !(1i64 << n)) | (((v & 1) as i64) << n);
    c.set_long(chr + chr::FLAGS, new as u64);
}

/// previousPosition = position (whole ChrVector).
fn save_previous_position(c: &mut Ctx, chr: u32) {
    for i in 0..4 {
        let w = c.word(chr + chr::POS_X + i * 4);
        c.set_word(chr + chr::PREV_POS_X + i * 4, w);
    }
}

pub fn ch_get_grav(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::GRAV)
}

pub fn ch_add_grav(c: &mut Ctx, chr: u32, v: f32) {
    let g = fadd(c.float(chr + chr::GRAV), v);
    c.set_float(chr + chr::GRAV, g);
}

pub fn ch_reset_pos(c: &mut Ctx, chr: u32) {
    c.set_u16(chr + chr::TRIANGLE_INDEX, 0xffff);
}

pub fn ch_get_jimen(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::GROUND_Y)
}

pub fn ch_set_pos(c: &mut Ctx, chr: u32, x: f32, z: f32) {
    c.set_float(chr + chr::POS_X, x);
    c.set_float(chr + chr::POS_Z, z);
    save_previous_position(c, chr);
    c.set_u16(chr + chr::TRIANGLE_INDEX, 0xffff);
    let flags = c.long(chr + chr::FLAGS) | 0x0200_0000;
    c.set_long(chr + chr::FLAGS, flags);
}

pub fn ch_get_pos_sg(c: &mut Ctx) {
    c.set_u8(g_ChrSkipNextSetPos3, 0x1);
}

pub fn ch_set_pos3(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32) {
    if c.i8(g_ChrSkipNextSetPos3) != 0 {
        c.set_u8(g_ChrSkipNextSetPos3, 0);
        return;
    }
    c.set_float(chr + chr::POS_X, x);
    c.set_float(chr + chr::POS_Y, y);
    c.set_float(chr + chr::POS_Z, z);
    save_previous_position(c, chr);
    c.set_u16(chr + chr::TRIANGLE_INDEX, 0xffff);
    let flags = c.long(chr + chr::FLAGS) | 0x0200_0000;
    c.set_long(chr + chr::FLAGS, flags);
}

pub fn ch_get_pos(c: &mut Ctx, chr: u32, x: u32, y: u32, z: u32) {
    if x != 0 {
        let v = c.float(chr + chr::POS_X);
        c.set_float(x, v);
    }
    if y != 0 {
        let v = c.float(chr + chr::POS_Y);
        c.set_float(y, v);
    }
    if z != 0 {
        let v = c.float(chr + chr::POS_Z);
        c.set_float(z, v);
    }
}

pub fn ch_set_sp(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::SPEED, v);
}

pub fn ch_add_y(c: &mut Ctx, chr: u32, v: f32) {
    let y = fadd(c.float(chr + chr::POS_Y), v);
    c.set_float(chr + chr::POS_Y, y);
}

pub fn ch_set_vel_y(c: &mut Ctx, chr: u32, v: f32) {
    let d = fmul(v, 0.05);
    c.set_float(chr + chr::DISPLACEMENT + 4, d);
}

pub fn ch_get_sp(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::SPEED)
}

pub fn ch_get_rot(c: &mut Ctx, chr: u32) -> f32 {
    let mut f = c.float(chr + chr::ROT);
    while flt(3.141592, f) {
        f = fsub(f, 6.283184);
    }
    while flt(f, -3.141592) {
        f = fadd(f, 6.283184);
    }
    f
}

pub fn ch_get_dir(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::DIR)
}

pub fn ch_set_rot(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::ROT, v);
}

pub fn ch_set_dir(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::DIR, v);
}

pub fn ch_set_dir_f(c: &mut Ctx, chr: u32, v: f32) {
    ch_set_rot(c, chr, v);
    ch_set_dir(c, chr, v);
}

pub fn ch_en_rot_hokan(c: &mut Ctx, chr: u32, v: i32) -> i32 {
    let old = flag_bit(c, chr, 10);
    flag_set(c, chr, 10, v);
    old
}

pub fn ch_reset_motion(c: &mut Ctx, chr: u32) {
    let vm_base = chr + chr::VM;
    c.set_u16(vm_base + vm::PLAYING, 0);
    c.set_u8(vm_base + vm::WAIT_MOTION, 0);
    c.set_int(vm_base + vm::RESTART, 1);
}

pub fn chr_fade_set(c: &mut Ctx, t: u32, v: f32, frames: i32) {
    c.set_float(t + float_tween::DST, v);
    c.set_int(t + float_tween::FRAMES, frames);
    if frames == 0 {
        c.set_float(t + float_tween::CUR, v);
    }
}

pub fn ch_set_shade(c: &mut Ctx, chr: u32, v: f32, frames: i32) {
    chr_fade_set(c, tween_at(chr, tween::SHADE_SCALE), v, frames);
}

pub fn ch_set_shade_id_relation(c: &mut Ctx, chr: u32, v: f32, frames: i32) {
    // The pool end is read again at each step, as the C loop does.
    let mut p = c.word(g_ChrPool);
    while p != c.word(g_ChrPool).wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(chr::SIZE)) {
        if c.i8(p + chr::ACTIVE) != 0 && p != chr && c.word(p + chr::BIND_TARGET) == chr {
            ch_set_shade_id(c, p, v, frames);
        }
        p = p.wrapping_add(chr::SIZE);
    }
}

pub fn ch_set_shade_id(c: &mut Ctx, chr: u32, v: f32, frames: i32) {
    chr_fade_set(c, tween_at(chr, tween::LINKED_SCALE), v, frames);
    ch_set_shade_id_relation(c, chr, v, frames);
}

pub fn ch_set_shade_col(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32, frames: i32) {
    chr_fade_set(c, tween_at(chr, tween::SHADE_R), x, frames);
    chr_fade_set(c, tween_at(chr, tween::SHADE_G), y, frames);
    chr_fade_set(c, tween_at(chr, tween::SHADE_B), z, frames);
}

pub fn ch_set_shade_col_effect(c: &mut Ctx, chr: u32, x: f32, y: f32, z: f32) {
    c.set_float(chr + chr::SHADE_EFFECT_R, x);
    c.set_float(chr + chr::SHADE_EFFECT_G, y);
    c.set_float(chr + chr::SHADE_EFFECT_B, z);
}

pub fn ch_set_transparent(c: &mut Ctx, chr: u32, v: f32, frames: i32) {
    chr_fade_set(c, tween_at(chr, tween::ALPHA), v, frames);
}

pub fn ch_set_specular_alpha(c: &mut Ctx, chr: u32, v: f32, frames: i32) {
    chr_fade_set(c, tween_at(chr, tween::EFFECT), v, frames);
}

pub fn ch_set_motion_type(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + chr::MOTION_TYPE, v as u8);
}

pub fn ch_set_field_mode(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + chr::FIELD_MODE, v as u8);
}

pub fn ch_get_field_mode(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::FIELD_MODE)
}

pub fn ch_set_jimen(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::GROUND_Y, v);
}

pub fn ch_en_map_id(c: &mut Ctx, chr: u32, v: i32) {
    flag_set(c, chr, 7, 1i32.wrapping_sub(v));
    if flag_bit(c, chr, 7) != 0 {
        c.set_float(chr + chr::NORMAL, 0.0);
        c.set_float(chr + chr::NORMAL + 4, -1.0);
        c.set_float(chr + chr::NORMAL + 8, 0.0);
        call::<()>(c, F_Ch_IdEnableShade, &[chr.into(), 0i32.into()]);
    } else {
        call::<()>(c, F_Ch_IdEnableShade, &[chr.into(), 1i32.into()]);
    }
}

pub fn ch_en_gravity(c: &mut Ctx, chr: u32, v: i32) {
    let _ = (c, chr, v);
}

pub fn ch_en_body_hit(c: &mut Ctx, chr: u32, b: i32) -> i32 {
    let old = c.long(chr + chr::FLAGS) as i64;
    let bit = ((1i32.wrapping_sub(b)) & 1) as i64;
    let new = (old & !0x100i64) | (bit << 8);
    c.set_long(chr + chr::FLAGS, new as u64);
    ((old >> 8) as i32) & 1
}

pub fn ch_get_body_hit(c: &mut Ctx, chr: u32) -> i32 {
    let raw = c.long(chr + chr::FLAGS) as i64;
    (!((raw >> 8) as i32)) & 1
}

pub fn ch_get_clip(c: &mut Ctx, chr: u32) -> i32 {
    flag_bit(c, chr, 11)
}

pub fn ch_en_clip(c: &mut Ctx, chr: u32, v: i32) -> i32 {
    let old = flag_bit(c, chr, 11);
    flag_set(c, chr, 11, v);
    old
}

pub fn ch_disable_id(c: &mut Ctx, chr: u32, v: i32) {
    ch_en_map_id(c, chr, (!v) & 1);
}

pub fn ch_disable_gravity(c: &mut Ctx, chr: u32, v: i32) {
    ch_en_gravity(c, chr, (!v) & 1);
}

pub fn ch_disable_body_hit(c: &mut Ctx, chr: u32, v: i32) {
    ch_en_body_hit(c, chr, (!v) & 1);
}

game! {
    F_Ch_GetGrav => ch_get_grav(u32) -> f32;
    F_Ch_AddGrav => ch_add_grav(u32, f32);
    F_Ch_ResetPos => ch_reset_pos(u32);
    F_Ch_GetJimen => ch_get_jimen(u32) -> f32;
    F_Ch_SetPos => ch_set_pos(u32, f32, f32);
    F_Ch_GetPosSg => ch_get_pos_sg();
    F_Ch_SetPos3 => ch_set_pos3(u32, f32, f32, f32);
    F_Ch_GetPos => ch_get_pos(u32, u32, u32, u32);
    F_Ch_SetSp => ch_set_sp(u32, f32);
    F_Ch_AddY => ch_add_y(u32, f32);
    F_Ch_SetVelY => ch_set_vel_y(u32, f32);
    F_Ch_GetSp => ch_get_sp(u32) -> f32;
    F_Ch_GetRot => ch_get_rot(u32) -> f32;
    F_Ch_GetDir => ch_get_dir(u32) -> f32;
    F_Ch_SetRot => ch_set_rot(u32, f32);
    F_Ch_SetDir => ch_set_dir(u32, f32);
    F_Ch_SetDirF => ch_set_dir_f(u32, f32);
    F_Ch_EnRotHokan => ch_en_rot_hokan(u32, i32) -> i32;
    F_Ch_ResetMotion => ch_reset_motion(u32);
    F_Chr_FadeSet => chr_fade_set(u32, f32, i32);
    F_Ch_SetShade => ch_set_shade(u32, f32, i32);
    F_Ch_SetShadeIDRelation => ch_set_shade_id_relation(u32, f32, i32);
    F_Ch_SetShadeID => ch_set_shade_id(u32, f32, i32);
    F_Ch_SetShadeCol => ch_set_shade_col(u32, f32, f32, f32, i32);
    F_Ch_SetShadeColEffect => ch_set_shade_col_effect(u32, f32, f32, f32);
    F_Ch_SetTransparent => ch_set_transparent(u32, f32, i32);
    F_Ch_SetSpecularAlpha => ch_set_specular_alpha(u32, f32, i32);
    F_Ch_SetMotionType => ch_set_motion_type(u32, i32);
    F_Ch_SetFieldMode => ch_set_field_mode(u32, i32);
    F_Ch_GetFieldMode => ch_get_field_mode(u32) -> i8;
    F_Ch_SetJimen => ch_set_jimen(u32, f32);
    F_Ch_EnMapID => ch_en_map_id(u32, i32);
    F_Ch_EnGravity => ch_en_gravity(u32, i32);
    F_Ch_EnBodyHit => ch_en_body_hit(u32, i32) -> i32;
    F_Ch_GetBodyHit => ch_get_body_hit(u32) -> i32;
    F_Ch_GetClip => ch_get_clip(u32) -> i32;
    F_Ch_EnClip => ch_en_clip(u32, i32) -> i32;
    F_Ch_DisableID => ch_disable_id(u32, i32);
    F_Ch_DisableGravity => ch_disable_gravity(u32, i32);
    F_Ch_DisableBodyHit => ch_disable_body_hit(u32, i32);
}
