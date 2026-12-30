//! Build date string access and the native script functions of the ATEL engine: stack pops, control slot entries, and math helpers.
use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
}

mod ctrl_work {
    pub const ENTRIES: u32 = 0xa4;
}

mod entry {
    pub const A: u32 = 0;
    pub const B: u32 = 1;
    pub const C: u32 = 2;
    pub const D: u32 = 4;
    pub const SIZE: u32 = 8;
}

pub fn tk_get_build_date_string_a(_c: &mut Ctx) -> u32 {
    g_TkBuildDateStringA
}

pub fn native_100a_echo(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

pub fn native_100b_shift_left15(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    v.wrapping_shl(15)
}

pub fn native_100c_float_to_fixed15(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    ftoi(fmul(v, 32768.0))
}

pub fn native_100d_angle_to15_bits(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Math_AngleTo15Bits, &[v.into()])
}

pub fn native_100e_angle_to12_bits(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Math_AngleTo12Bits, &[v.into()])
}

pub fn native_100f_angle_from15_bits(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> f32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Math_AngleFrom15Bits, &[v.into()])
}

pub fn native_1010_angle_from12_bits(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> f32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Math_AngleFrom12Bits, &[v.into()])
}

pub fn native_1000_ctrl_set_slot_entry(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let s4 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);

    let s0 = if s0 >= 0 { if s0 < 0x20 { s0 } else { 0x1f } } else { 0 };
    let work = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let p = work + ctrl_work::ENTRIES + (s0 as u32) * entry::SIZE;
    if s1 < 0 || s2 < 0 {
        c.set_u8(p + entry::A, 0);
        c.set_u8(p + entry::B, 0);
    } else {
        let s1 = s1 / 8;
        let s2 = s2 / 4;
        c.set_u8(p + entry::A, ((s1 & 0x3f) | 0x80) as u8);
        c.set_u8(p + entry::B, (s2 & 0x7f) as u8);
        c.set_int(p + entry::D, s4);
        let id = c.u16(a + actor::ID);
        c.set_u16(p + entry::C, id);
    }
    1
}

pub fn native_1001_sin(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_CIsin, &[v.into()])
}

pub fn native_1002_cos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_CIcos, &[v.into()])
}

pub fn native_1003_tan(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_CItan, &[v.into()])
}

pub fn native_1004_atan(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_atanf, &[v.into()])
}

pub fn native_1005_atan2(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_atan2f, &[y.into(), x.into()])
}

pub fn native_1006_sqrt(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    fsqrt(v)
}

pub fn native_1007_rsqrt(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    fdiv(1.0, fsqrt(v))
}

pub fn native_1008_sin_table(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Math_SinTable2, &[v.into()])
}

pub fn native_1009_cos_table(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Math_CosTable, &[v.into()])
}

pub fn native_1011_atan2_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let w = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Math_Atan2XZ, &[x.into(), y.into(), z.into(), w.into()])
}

pub fn native_1012_yaw_pitch_to(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let f25 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f24 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f23 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f22 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f21 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f20 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let s2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let operand = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let s0 = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), operand.into()]);

    let second = call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), s2.into()]);
    call::<()>(
        c,
        F_Math_YawPitchTo,
        &[s0.into(), second.into(), f20.into(), f21.into(), f22.into(), f23.into(), f24.into(), f25.into()],
    );
    c.float(s0)
}

pub fn native_1013_wrap_angle(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> f32 {
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Math_WrapAngle, &[v.into()])
}

pub fn native_1014_angle_step(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let saved_s0 = c.u32(16);
    let saved_s1 = c.u32(17);
    c.set32(16, a);
    c.set32(17, ctx);
    let x = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let z = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let r = call::<f32>(c, F_Math_AngleStep, &[z.into(), y.into(), x.into()]);
    c.set32(16, saved_s0);
    c.set32(17, saved_s1);
    r
}

game! {
    F_TkGetBuildDateStringA => tk_get_build_date_string_a() -> u32;
    F_Native_100a_Echo => native_100a_echo(u32, u32, u32) -> i32;
    F_Native_100b_ShiftLeft15 => native_100b_shift_left15(u32, u32, u32) -> i32;
    F_Native_100c_FloatToFixed15 => native_100c_float_to_fixed15(u32, u32, u32) -> i32;
    F_Native_100d_AngleTo15Bits => native_100d_angle_to15_bits(u32, u32, u32) -> i32;
    F_Native_100e_AngleTo12Bits => native_100e_angle_to12_bits(u32, u32, u32) -> i32;
    F_Native_100f_AngleFrom15Bits => native_100f_angle_from15_bits(u32, u32, u32) -> f32;
    F_Native_1010_AngleFrom12Bits => native_1010_angle_from12_bits(u32, u32, u32) -> f32;
    F_Native_1000_CtrlSetSlotEntry => native_1000_ctrl_set_slot_entry(u32, u32, u32) -> i32;
    F_Native_1001_Sin => native_1001_sin(u32, u32, u32) -> f32;
    F_Native_1002_Cos => native_1002_cos(u32, u32, u32) -> f32;
    F_Native_1003_Tan => native_1003_tan(u32, u32, u32) -> f32;
    F_Native_1004_Atan => native_1004_atan(u32, u32, u32) -> f32;
    F_Native_1005_Atan2 => native_1005_atan2(u32, u32, u32) -> f32;
    F_Native_1006_Sqrt => native_1006_sqrt(u32, u32, u32) -> f32;
    F_Native_1007_Rsqrt => native_1007_rsqrt(u32, u32, u32) -> f32;
    F_Native_1008_SinTable => native_1008_sin_table(u32, u32, u32) -> i32;
    F_Native_1009_CosTable => native_1009_cos_table(u32, u32, u32) -> i32;
    F_Native_1011_Atan2XZ => native_1011_atan2_xz(u32, u32, u32) -> f32;
    F_Native_1012_YawPitchTo => native_1012_yaw_pitch_to(u32, u32, u32) -> f32;
    F_Native_1013_WrapAngle => native_1013_wrap_angle(u32, u32, u32) -> f32;
    F_Native_1014_AngleStep => native_1014_angle_step(u32, u32, u32) -> f32;
}
