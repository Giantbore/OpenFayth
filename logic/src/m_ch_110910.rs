//! Character (Chr) accessors: thickness, camera and fixed heights, hokan frames, hide, flags, models and effect level.
use crate::prelude::*;

/// Size of one `Chr` in the pool.
const CHR_SIZE: u32 = 0x840;

mod chr {
    pub const ACTIVE: u32 = 0x02;
    pub const HIDE_CALC: u32 = 0x18d;
    pub const BATTLE_CHR_NUM: u32 = 0x198;
    pub const FLAGS: u32 = 0x1a0;
    pub const ENTS: u32 = 0x1c8;
    pub const PARAM: u32 = 0x1d0;
    pub const TWEENS: u32 = 0x328;
    pub const EFFECT_LEVEL: u32 = 0x404;
    pub const THICKNESS: u32 = 0x4f0;
    pub const THICKNESS_BTL_CAM: u32 = 0x4f8;
    pub const FIX_HEIGHT: u32 = 0x4fc;
    pub const CAM_HEIGHT: u32 = 0x500;
    pub const HIT_HEIGHT: u32 = 0x528;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
    pub const VM: u32 = 0x718;
    pub const U828_FLAGS2: u32 = 0x828;
    pub const U828_TRIANGLE_INDEX: u32 = 0x82e;
}

mod param {
    pub const THICKNESS: u32 = 0x1c;
    pub const THICKNESS_BTL: u32 = 0x20;
    pub const THICKNESS_BTL_CAM: u32 = 0x24;
    pub const FIX_HEIGHT: u32 = 0x28;
    pub const CAM_HEIGHT: u32 = 0x2c;
    pub const DATA_SCALE: u32 = 0x30;
    pub const RESIDENT_EFFECT: u32 = 0x124;
}

mod vm {
    pub const HOKAN_FRAMES: u32 = 0x2e;
    pub const NEXT_HOKAN: u32 = 0x30;
}

mod ent {
    pub const SIZE: u32 = 0x30;
    pub const NORMALS: u32 = 0x4;
    pub const POSITIONS: u32 = 0x8;
    pub const ALPHA: u32 = 0x14;
    pub const HIDDEN: u32 = 0x18;
}

/// Index of the alpha tween in `Chr::tweens`.
const CHR_TWEEN_ALPHA: u32 = 3;
const TWEEN_SIZE: u32 = 0xc;

/// `FLAGS_SET` of the C header: sets bit `n` of the flag word to `v & 1`.
fn flags_set(c: &mut Ctx, chr: u32, n: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS);
    let bit = (v & 1) as u64;
    c.set_long(chr + chr::FLAGS, (raw & !(1u64 << n)) | (bit << n));
}

/// `FLAGS_BIT` of the C header: bit `n` of the flag word.
fn flags_bit(c: &Ctx, chr: u32, n: u32) -> i32 {
    ((c.long(chr + chr::FLAGS) >> n) & 1) as i32
}

fn param_of(c: &Ctx, chr: u32) -> u32 {
    c.word(chr + chr::PARAM)
}

fn ent_of(c: &Ctx, chr: u32, i: i32) -> u32 {
    c.word(chr + chr::ENTS).wrapping_add((i as u32).wrapping_mul(ent::SIZE))
}

pub fn ch_get_thickness(c: &mut Ctx, chr: u32) -> f32 {
    c.float(param_of(c, chr) + param::THICKNESS)
}

pub fn ch_set_thickness(c: &mut Ctx, chr: u32, v: f32) -> f32 {
    let old = c.float(chr + chr::THICKNESS);
    if fle(v, 0.0) {
        let p = param_of(c, chr);
        let t = c.float(p + param::THICKNESS);
        c.set_float(chr + chr::THICKNESS, t);
    } else {
        c.set_float(chr + chr::THICKNESS, v);
    }
    old
}

pub fn ch_get_thickness_btl_cam(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::THICKNESS_BTL_CAM)
}

pub fn ch_set_thickness_btl_cam(c: &mut Ctx, chr: u32, v: f32) {
    if flt(v, 0.0) {
        let p = param_of(c, chr);
        let t = c.float(p + param::THICKNESS_BTL_CAM);
        c.set_float(chr + chr::THICKNESS_BTL_CAM, t);
    } else {
        c.set_float(chr + chr::THICKNESS_BTL_CAM, v);
    }
}

pub fn ch_get_cam_height(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::CAM_HEIGHT)
}

pub fn ch_set_cam_height(c: &mut Ctx, chr: u32, v: f32) {
    if flt(v, 0.0) {
        let p = param_of(c, chr);
        let h = c.float(p + param::CAM_HEIGHT);
        c.set_float(chr + chr::CAM_HEIGHT, h);
    } else {
        c.set_float(chr + chr::CAM_HEIGHT, v);
    }
}

pub fn ch_get_fix_height(c: &mut Ctx, chr: u32) -> f32 {
    c.float(chr + chr::FIX_HEIGHT)
}

pub fn ch_set_fix_height(c: &mut Ctx, chr: u32, v: f32) {
    if flt(v, 0.0) {
        let p = param_of(c, chr);
        let h = c.float(p + param::FIX_HEIGHT);
        c.set_float(chr + chr::FIX_HEIGHT, h);
    } else {
        c.set_float(chr + chr::FIX_HEIGHT, v);
    }
}

pub fn ch_get_thickness_btl(c: &mut Ctx, chr: u32) -> f32 {
    let p = param_of(c, chr);
    c.float(p + param::THICKNESS_BTL)
}

/// Sets the thickness of every active character of the pool.
pub fn ch_all_set_thickness_event(c: &mut Ctx, fparg0: f32) {
    let mut p = c.word(g_ChrPool);
    if p != pool_end(c) {
        loop {
            if c.i8(p + chr::ACTIVE) != 0 {
                ch_set_thickness(c, p, fparg0);
            }
            p = p.wrapping_add(CHR_SIZE);
            if p == pool_end(c) {
                break;
            }
        }
    }
}

/// `&g_ChrPool[g_ChrPoolCount]`.
fn pool_end(c: &Ctx) -> u32 {
    c.word(g_ChrPool).wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(CHR_SIZE))
}

pub fn ch_motion_set_hokan(c: &mut Ctx, chr: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS);
    c.set_long(chr + chr::FLAGS, raw & !0x10000u64);
    c.set_u16(chr + chr::VM + vm::HOKAN_FRAMES, v as u16);
    if v == 0 {
        let f = c.long(chr + chr::U828_FLAGS2);
        c.set_long(chr + chr::U828_FLAGS2, f | (1u64 << 34));
    }
}

pub fn ch_motion_set_next_hokan(c: &mut Ctx, chr: u32, v: i32) {
    if v == -1 {
        c.set_u16(chr + chr::VM + vm::NEXT_HOKAN, 0);
    } else if v != 0 {
        c.set_u16(chr + chr::VM + vm::NEXT_HOKAN, v as u16);
    } else {
        c.set_u16(chr + chr::VM + vm::NEXT_HOKAN, 1);
    }
}

pub fn ch_get_data_scale(c: &mut Ctx, chr: u32) -> f32 {
    let p = param_of(c, chr);
    c.float(p + param::DATA_SCALE)
}

pub fn ch_set_hide_calc(c: &mut Ctx, chr: u32, v: i32) {
    c.set_u8(chr + chr::HIDE_CALC, v as u8);
}

pub fn ch_get_hide_calc(c: &mut Ctx, chr: u32) -> i32 {
    let mut r = 0;
    if c.i8(chr + chr::HIDE_CALC) != 0
        || flags_bit(c, chr, 13) != 0
        || feq(c.float(chr + chr::TWEENS + CHR_TWEEN_ALPHA * TWEEN_SIZE), 0.0)
    {
        r = 1;
    }
    r
}

pub fn ch_set_battle_chr_num(c: &mut Ctx, chr: u32, v: i32) {
    c.set_int(chr + chr::BATTLE_CHR_NUM, v);
}

pub fn ch_id_get_p_num(c: &mut Ctx, chr: u32) -> i16 {
    c.i16(chr + chr::U828_TRIANGLE_INDEX)
}

pub fn ch_effect_get_resident_ptr(c: &mut Ctx, chr: u32) -> u32 {
    let p = param_of(c, chr);
    c.word(p + param::RESIDENT_EFFECT)
}

pub fn ch_texture_get_anim_id(c: &mut Ctx, chr: u32) -> i32 {
    c.int(chr + chr::TEXTURE_ANIM_SLOT)
}

pub fn ch_effect_get_effect_level(c: &mut Ctx, chr: u32) -> i32 {
    c.int(chr + chr::EFFECT_LEVEL)
}

pub fn ch_effect_set_effect_level(c: &mut Ctx, chr: u32, v: i32) {
    c.set_int(chr + chr::EFFECT_LEVEL, v);
}

pub fn ch_get_overlap_hit(c: &mut Ctx, chr: u32) -> i32 {
    flags_bit(c, chr, 30)
}

pub fn ch_set_overlap_hit(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 30, v);
}

pub fn ch_model_set_hide(c: &mut Ctx, chr: u32, i: i32, v: i32) -> i8 {
    let e = ent_of(c, chr, i);
    let old = c.i8(e + ent::HIDDEN);
    c.set_u8(e + ent::HIDDEN, (v & 1) as u8);
    old
}

pub fn ch_model_get_hide(c: &mut Ctx, chr: u32, i: i32) -> i8 {
    let e = ent_of(c, chr, i);
    c.i8(e + ent::HIDDEN)
}

pub fn ch_model_get_nrom_ptr(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    let e = ent_of(c, chr, i);
    c.word(e + ent::NORMALS) as i32
}

pub fn ch_model_get_vtex_ptr(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    let e = ent_of(c, chr, i);
    c.word(e + ent::POSITIONS) as i32
}

pub fn ch_model_set_alpha(c: &mut Ctx, chr: u32, i: i32, v: f32) {
    let e = ent_of(c, chr, i);
    c.set_float(e + ent::ALPHA, v);
}

pub fn ch_set_hit_height(c: &mut Ctx, chr: u32, v: f32) {
    c.set_float(chr + chr::HIT_HEIGHT, v);
}

pub fn ch_set_chocobo(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 34, v);
}

pub fn ch_cloth_set_enable(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 22, v);
}

pub fn ch_vu1_set_clipmode(c: &mut Ctx, chr: u32, v: i32) {
    flags_set(c, chr, 35, v);
}

game! {
    F_Ch_GetThickness => ch_get_thickness(u32) -> f32;
    F_Ch_SetThickness => ch_set_thickness(u32, f32) -> f32;
    F_Ch_GetThicknessBtlCam => ch_get_thickness_btl_cam(u32) -> f32;
    F_Ch_SetThicknessBtlCam => ch_set_thickness_btl_cam(u32, f32);
    F_Ch_GetCamHeight => ch_get_cam_height(u32) -> f32;
    F_Ch_SetCamHeight => ch_set_cam_height(u32, f32);
    F_Ch_GetFixHeight => ch_get_fix_height(u32) -> f32;
    F_Ch_SetFixHeight => ch_set_fix_height(u32, f32);
    F_Ch_GetThicknessBtl => ch_get_thickness_btl(u32) -> f32;
    F_Ch_AllSetThicknessEvent => ch_all_set_thickness_event(f32);
    F_Ch_MotionSetHokan => ch_motion_set_hokan(u32, i32);
    F_Ch_MotionSetNextHokan => ch_motion_set_next_hokan(u32, i32);
    F_Ch_GetDataScale => ch_get_data_scale(u32) -> f32;
    F_Ch_SetHideCalc => ch_set_hide_calc(u32, i32);
    F_Ch_GetHideCalc => ch_get_hide_calc(u32) -> i32;
    F_Ch_SetBattleChrNum => ch_set_battle_chr_num(u32, i32);
    F_Ch_IdGetPNum => ch_id_get_p_num(u32) -> i16;
    F_Ch_EffectGetResidentPtr => ch_effect_get_resident_ptr(u32) -> u32;
    F_Ch_TextureGetAnimId => ch_texture_get_anim_id(u32) -> i32;
    F_Ch_EffectGetEffectLevel => ch_effect_get_effect_level(u32) -> i32;
    F_Ch_EffectSetEffectLevel => ch_effect_set_effect_level(u32, i32);
    F_Ch_GetOverlapHit => ch_get_overlap_hit(u32) -> i32;
    F_Ch_SetOverlapHit => ch_set_overlap_hit(u32, i32);
    F_Ch_ModelSetHide => ch_model_set_hide(u32, i32, i32) -> i8;
    F_Ch_ModelGetHide => ch_model_get_hide(u32, i32) -> i8;
    F_Ch_ModelGetNromPtr => ch_model_get_nrom_ptr(u32, i32) -> i32;
    F_Ch_ModelGetVtexPtr => ch_model_get_vtex_ptr(u32, i32) -> i32;
    F_Ch_ModelSetAlpha => ch_model_set_alpha(u32, i32, f32);
    F_Ch_SetHitHeight => ch_set_hit_height(u32, f32);
    F_Ch_SetChocobo => ch_set_chocobo(u32, i32);
    F_Ch_ClothSetEnable => ch_cloth_set_enable(u32, i32);
    F_Ch_Vu1SetClipmode => ch_vu1_set_clipmode(u32, i32);
}
