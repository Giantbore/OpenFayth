//! Atel native script functions 8052-8057: set, move and read the position of map parts.
use crate::prelude::*;

pub fn native_8052_map_part_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSetPos, &[n0.into(), f0.into(), f1.into()]);
    1
}

pub fn native_8053_map_part_set_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<f32>(c, F_Yn_MapPartGetPosY, &[idx.into()]);
    call::<()>(c, F_Yn_MapPartSetPos, &[idx.into(), f.into(), y.into()]);
    1
}

pub fn native_8054_map_part_set_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let x = call::<f32>(c, F_Yn_MapPartGetPosX, &[idx.into()]);
    call::<()>(c, F_Yn_MapPartSetPos, &[idx.into(), x.into(), f.into()]);
    1
}

pub fn native_8055_map_part_move_to(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartMoveTo, &[n0.into(), f0.into(), f1.into(), n1.into()]);
    1
}

pub fn native_8056_map_part_pos_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Yn_MapPartGetPosX, &[idx.into()])
}

pub fn native_8057_map_part_pos_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Yn_MapPartGetPosY, &[idx.into()])
}

game! {
    F_Native_8052_MapPartSetPos => native_8052_map_part_set_pos(u32, u32, u32) -> i32;
    F_Native_8053_MapPartSetX => native_8053_map_part_set_x(u32, u32, u32) -> i32;
    F_Native_8054_MapPartSetY => native_8054_map_part_set_y(u32, u32, u32) -> i32;
    F_Native_8055_MapPartMoveTo => native_8055_map_part_move_to(u32, u32, u32) -> i32;
    F_Native_8056_MapPartPosX => native_8056_map_part_pos_x(u32, u32, u32) -> f32;
    F_Native_8057_MapPartPosY => native_8057_map_part_pos_y(u32, u32, u32) -> f32;
}
