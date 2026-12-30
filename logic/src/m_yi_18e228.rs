//! Script natives for the fog and back color, and for the scale of map parts (tu_142).
use crate::prelude::*;

pub fn native_803e_fog_set_color(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        c.set_int(v + 12, 0);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 8, x);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 4, x);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v, x);
        call::<()>(c, F_yiSetFogColor, &[v.into()]);
        1
    })
}

pub fn native_803f_fog_set_red(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v, x);
        call::<()>(c, F_yiSetFogColor, &[v.into()]);
        1
    })
}

pub fn native_8040_fog_set_green(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 4, x);
        call::<()>(c, F_yiSetFogColor, &[v.into()]);
        1
    })
}

pub fn native_8041_fog_set_blue(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 8, x);
        call::<()>(c, F_yiSetFogColor, &[v.into()]);
        1
    })
}

pub fn native_8042_fog_get_red(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        c.int(v)
    })
}

pub fn native_8043_fog_get_green(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        c.int(v + 4)
    })
}

pub fn native_8044_fog_get_blue(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetFogColor, &[v.into()]);
        c.int(v + 8)
    })
}

pub fn native_8045_back_set_color(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        c.set_int(v + 12, 0);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 8, x);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 4, x);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v, x);
        call::<()>(c, F_yiSetBackColor, &[v.into()]);
        1
    })
}

pub fn native_8046_back_set_red(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v, x);
        call::<()>(c, F_yiSetBackColor, &[v.into()]);
        1
    })
}

pub fn native_8047_back_set_green(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 4, x);
        call::<()>(c, F_yiSetBackColor, &[v.into()]);
        1
    })
}

pub fn native_8048_back_set_blue(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(v + 8, x);
        call::<()>(c, F_yiSetBackColor, &[v.into()]);
        1
    })
}

pub fn native_8049_back_get_red(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        c.int(v)
    })
}

pub fn native_804a_back_get_green(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        c.int(v + 4)
    })
}

pub fn native_804b_back_get_blue(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    with_stack(c, 16, |c, v| {
        call::<()>(c, F_yiGetBackColor, &[v.into()]);
        c.int(v + 8)
    })
}

pub fn native_804c_map_part_set_scale(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSet44, &[idx.into(), f.into(), f.into()]);
    1
}

pub fn native_804d_map_part_set_scale_x(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSet44, &[idx.into(), f.into(), 0.0f32.into()]);
    1
}

pub fn native_804e_map_part_set_scale_y(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSet44, &[n0.into(), 0.0f32.into(), f0.into()]);
    1
}

pub fn native_804f_map_part_scale_to(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartScaleTo, &[idx.into(), f.into(), f.into(), n.into()]);
    1
}

pub fn native_8050_map_part_scale_x(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Yn_MapPartGetScaleX, &[idx.into()])
}

pub fn native_8051_map_part_scale_y(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Yn_MapPartGetScaleY, &[idx.into()])
}

game! {
    F_Native_803e_FogSetColor => native_803e_fog_set_color(u32, u32, u32) -> i32;
    F_Native_803f_FogSetRed => native_803f_fog_set_red(u32, u32, u32) -> i32;
    F_Native_8040_FogSetGreen => native_8040_fog_set_green(u32, u32, u32) -> i32;
    F_Native_8041_FogSetBlue => native_8041_fog_set_blue(u32, u32, u32) -> i32;
    F_Native_8042_FogGetRed => native_8042_fog_get_red(u32, u32, u32) -> i32;
    F_Native_8043_FogGetGreen => native_8043_fog_get_green(u32, u32, u32) -> i32;
    F_Native_8044_FogGetBlue => native_8044_fog_get_blue(u32, u32, u32) -> i32;
    F_Native_8045_BackSetColor => native_8045_back_set_color(u32, u32, u32) -> i32;
    F_Native_8046_BackSetRed => native_8046_back_set_red(u32, u32, u32) -> i32;
    F_Native_8047_BackSetGreen => native_8047_back_set_green(u32, u32, u32) -> i32;
    F_Native_8048_BackSetBlue => native_8048_back_set_blue(u32, u32, u32) -> i32;
    F_Native_8049_BackGetRed => native_8049_back_get_red(u32, u32, u32) -> i32;
    F_Native_804a_BackGetGreen => native_804a_back_get_green(u32, u32, u32) -> i32;
    F_Native_804b_BackGetBlue => native_804b_back_get_blue(u32, u32, u32) -> i32;
    F_Native_804c_MapPartSetScale => native_804c_map_part_set_scale(u32, u32, u32) -> i32;
    F_Native_804d_MapPartSetScaleX => native_804d_map_part_set_scale_x(u32, u32, u32) -> i32;
    F_Native_804e_MapPartSetScaleY => native_804e_map_part_set_scale_y(u32, u32, u32) -> i32;
    F_Native_804f_MapPartScaleTo => native_804f_map_part_scale_to(u32, u32, u32) -> i32;
    F_Native_8050_MapPartScaleX => native_8050_map_part_scale_x(u32, u32, u32) -> f32;
    F_Native_8051_MapPartScaleY => native_8051_map_part_scale_y(u32, u32, u32) -> f32;
}
