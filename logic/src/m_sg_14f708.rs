//! Native script commands of the Sg module: map, camera, light, focus, menu and cache, with their arguments popped from the script stack.
use crate::prelude::*;

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

pub fn native_400e_enable_calc_map(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let _ = call::<i32>(c, F_Sg_EnableDrawMap, &[v.into()]) as i8;
    0
}

pub fn native_400f_enable_draw_map(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    let _ = call::<i32>(c, F_Sg_EnableDrawChr, &[v.into()]) as i8;
    0
}

pub fn native_4010_drop_args(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    pop_float(c, a, ctx);
    pop_float(c, a, ctx);
    pop_int(c, a, ctx);
    0
}

pub fn native_4011_light_set_dir(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = pop_float(c, a, ctx);
    let r2 = pop_float(c, a, ctx);
    let r3 = pop_float(c, a, ctx);
    let r4 = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_LightSetDirXYZ, &[r4.into(), r3.into(), r2.into(), r1.into()]);
    0
}

pub fn native_4012_light_set_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = pop_float(c, a, ctx);
    let r2 = pop_float(c, a, ctx);
    let r3 = pop_float(c, a, ctx);
    let r4 = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_LightSetColorRGB, &[r4.into(), r3.into(), r2.into(), r1.into()]);
    0
}

pub fn native_4013_light_set(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let v4 = pop_int(c, a, ctx);
    let v5 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Light_Set, &[idx.into(), v5.into(), v4.into(), v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_4014_en_focus(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_EnFocus, &[v.into()])
}

pub fn native_4015_set_focus(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let v1 = pop_int(c, a, ctx);
    let i = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_SetFocus, &[i.into(), v1.into()]);
}

pub fn native_4016_player_set_speed(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_float(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PlayerSetSpeed, &[idx.into(), v1.into()]);
    0
}

pub fn native_4017_id_set_map_table(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_IdSetMapTable, &[idx.into(), v1.into()]);
    0
}

pub fn native_4018_id_get_map_table(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_IdGetMapTable, &[v.into()])
}

pub fn native_4019_acc_request_current(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_AccRequestCurrent, &[v.into()]);
    0
}

pub fn native_401a_acc_set_alpha(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_AccSetAlpha, &[idx.into(), v1.into()]);
    0
}

pub fn native_401b_acc_set_draw_map(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_AccSetDrawMap, &[v.into()]);
    0
}

pub fn native_401c_acc_enable_bg(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_AccSetDrawChr, &[v.into()]);
    0
}

pub fn native_401d_menu_open(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_MenuSetReserve, &[v.into()]);
    c.set_int(g_AtelMenuOpenPollCount, 1);
    1
}

pub fn native_401d_menu_open_poll(c: &mut Ctx) -> i32 {
    let v = c.int(g_AtelMenuOpenPollCount).wrapping_sub(1);
    c.set_int(g_AtelMenuOpenPollCount, v);
    (v == -1) as i32
}

pub fn native_401d_menu_open_result(c: &mut Ctx) -> i32 {
    call::<i32>(c, F_Sg_MenuGetResult, &[])
}

pub fn native_401e_sg_test(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_Test, &[v.into()])
}

pub fn native_401f_cache_clear(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_CacheClear, &[]);
    0
}

pub fn native_4020_cache_clear_fast(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_CacheClearFast, &[]);
    0
}

pub fn native_4021_cache_dispose_chr(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_CacheDisposeChr, &[v.into()])
}

pub fn native_4022_set_keep_fps(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_SetKeepFps, &[v.into()])
}

pub fn native_4023_plight_allocate(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightAllocate, &[v.into()]);
    0
}

pub fn native_4024_plight_dispose(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_PLightDispose, &[]);
    0
}

pub fn native_4025_plight_define(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let v4 = pop_int(c, a, ctx);
    let f1 = pop_float(c, a, ctx);
    let f2 = pop_float(c, a, ctx);
    let f3 = pop_float(c, a, ctx);
    let f4 = pop_float(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightDefine, &[
        idx.into(), f4.into(), f3.into(), f2.into(), f1.into(), v4.into(), v3.into(), v2.into(), v1.into(),
    ]);
    0
}

pub fn native_4026_plight_set_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = pop_float(c, a, ctx);
    let r2 = pop_float(c, a, ctx);
    let r3 = pop_float(c, a, ctx);
    let r4 = pop_int(c, a, ctx);
    let r5 = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightSetPos, &[r5.into(), r4.into(), r3.into(), r2.into(), r1.into()]);
    0
}

pub fn native_4027_plight_get_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let z = pop_int(c, a, ctx) as u32;
    let y = pop_int(c, a, ctx) as u32;
    let x = pop_int(c, a, ctx) as u32;
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightGetPos, &[idx.into(), x.into(), y.into(), z.into()]);
    0
}

pub fn native_4028_plight_set_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let v2 = pop_int(c, a, ctx);
    let v3 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightSetColor, &[idx.into(), v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_4029_plight_get_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let blue = pop_int(c, a, ctx) as u32;
    let green = pop_int(c, a, ctx) as u32;
    let red = pop_int(c, a, ctx) as u32;
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightGetColor, &[idx.into(), red.into(), green.into(), blue.into()]);
    0
}

pub fn native_402a_plight_set_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1 = pop_int(c, a, ctx);
    let idx = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightSetEnable, &[idx.into(), v1.into()]);
    0
}

pub fn native_402b_plight_get_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_Sg_PLightGetEnable, &[v.into()])
}

pub fn native_402c_plight_set_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let r1 = pop_float(c, a, ctx);
    let r2 = pop_int(c, a, ctx);
    call::<()>(c, F_Sg_PLightSetRadius, &[r2.into(), r1.into()]);
    0
}

pub fn native_402d_plight_get_radius(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let v = pop_int(c, a, ctx);
    call::<f32>(c, F_Sg_PLightGetRadius, &[v.into()])
}

game! {
    F_Native_400e_EnableCalcMap => native_400e_enable_calc_map(u32, u32, u32) -> i32;
    F_Native_400f_EnableDrawMap => native_400f_enable_draw_map(u32, u32, u32) -> i32;
    F_Native_4010_DropArgs => native_4010_drop_args(u32, u32, u32) -> i32;
    F_Native_4011_LightSetDir => native_4011_light_set_dir(u32, u32, u32) -> i32;
    F_Native_4012_LightSetColor => native_4012_light_set_color(u32, u32, u32) -> i32;
    F_Native_4013_LightSet => native_4013_light_set(u32, u32, u32) -> i32;
    F_Native_4014_EnFocus => native_4014_en_focus(u32, u32, u32) -> i32;
    F_Native_4015_SetFocus => native_4015_set_focus(u32, u32, u32);
    F_Native_4016_PlayerSetSpeed => native_4016_player_set_speed(u32, u32, u32) -> i32;
    F_Native_4017_IdSetMapTable => native_4017_id_set_map_table(u32, u32, u32) -> i32;
    F_Native_4018_IdGetMapTable => native_4018_id_get_map_table(u32, u32, u32) -> i32;
    F_Native_4019_AccRequestCurrent => native_4019_acc_request_current(u32, u32, u32) -> i32;
    F_Native_401a_AccSetAlpha => native_401a_acc_set_alpha(u32, u32, u32) -> i32;
    F_Native_401b_AccSetDrawMap => native_401b_acc_set_draw_map(u32, u32, u32) -> i32;
    F_Native_401c_AccEnableBG => native_401c_acc_enable_bg(u32, u32, u32) -> i32;
    F_Native_401d_MenuOpen => native_401d_menu_open(u32, u32, u32) -> i32;
    F_Native_401d_MenuOpen_Poll => native_401d_menu_open_poll() -> i32;
    F_Native_401d_MenuOpen_Result => native_401d_menu_open_result() -> i32;
    F_Native_401e_SgTest => native_401e_sg_test(u32, u32, u32) -> i32;
    F_Native_401f_CacheClear => native_401f_cache_clear() -> i32;
    F_Native_4020_CacheClearFast => native_4020_cache_clear_fast() -> i32;
    F_Native_4021_CacheDisposeChr => native_4021_cache_dispose_chr(u32, u32, u32) -> i32;
    F_Native_4022_SetKeepFps => native_4022_set_keep_fps(u32, u32, u32) -> i32;
    F_Native_4023_PLightAllocate => native_4023_plight_allocate(u32, u32, u32) -> i32;
    F_Native_4024_PLightDispose => native_4024_plight_dispose() -> i32;
    F_Native_4025_PLightDefine => native_4025_plight_define(u32, u32, u32) -> i32;
    F_Native_4026_PLightSetPos => native_4026_plight_set_pos(u32, u32, u32) -> i32;
    F_Native_4027_PLightGetPos => native_4027_plight_get_pos(u32, u32, u32) -> i32;
    F_Native_4028_PLightSetColor => native_4028_plight_set_color(u32, u32, u32) -> i32;
    F_Native_4029_PLightGetColor => native_4029_plight_get_color(u32, u32, u32) -> i32;
    F_Native_402a_PLightSetEnable => native_402a_plight_set_enable(u32, u32, u32) -> i32;
    F_Native_402b_PLightGetEnable => native_402b_plight_get_enable(u32, u32, u32) -> i32;
    F_Native_402c_PLightSetRadius => native_402c_plight_set_radius(u32, u32, u32) -> i32;
    F_Native_402d_PLightGetRadius => native_402d_plight_get_radius(u32, u32, u32) -> f32;
}
