//! Script natives of the map parts (textures, sizes, animations) and of the background scroll offset.
use crate::prelude::*;

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

pub fn native_8016_map_part_set_tex_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n2 = pop_int(c, a, ctx);
    let n1 = pop_int(c, a, ctx);
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartSet24, &[n0.into(), n1.into(), n2.into()]);
    1
}

pub fn native_8017_map_part_get_tex_pos_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<i32>(c, F_Yn_MapPartGet24, &[n0.into()])
}

pub fn native_8018_map_part_get_tex_pos_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<i32>(c, F_Yn_MapPartGet28, &[n0.into()])
}

pub fn native_8019_map_part_set_size(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n2 = pop_int(c, a, ctx);
    let n1 = pop_int(c, a, ctx);
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartSetSize, &[n0.into(), n1.into(), n2.into()]);
    1
}

pub fn native_801a_map_part_get_width(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<i32>(c, F_Yn_MapPartGetWidth, &[n0.into()])
}

pub fn native_801b_map_part_get_height(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<i32>(c, F_Yn_MapPartGetHeight, &[n0.into()])
}

pub fn native_801c_map_part_anim_count(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<i32>(c, F_Yn_MapPartAnimeGetCount, &[n0.into()])
}

pub fn native_801d_map_part_set_frame(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n1 = pop_int(c, a, ctx);
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeSetFrame, &[n0.into(), n1.into()]);
    1
}

pub fn native_801e_map_part_anime_flag0_on(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeFlag0On, &[n0.into()]);
    1
}

pub fn native_801f_map_part_anime_flag0_off(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeFlag0Off, &[n0.into()]);
    1
}

pub fn native_8020_map_part_anim_on(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeOn, &[n0.into()]);
    1
}

pub fn native_8021_map_part_anim_off(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeOff, &[n0.into()]);
    1
}

pub fn native_8022_map_part_anim_mode(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n1 = pop_int(c, a, ctx);
    let n0 = pop_int(c, a, ctx);
    call::<()>(c, F_Yn_MapPartAnimeSetMode, &[n0.into(), n1.into()]);
    1
}

pub fn native_8023_bg_set_scr_offset(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f1 = pop_float(c, a, ctx);
    let f0 = pop_float(c, a, ctx);
    call::<()>(c, F_Yn_PreBgSetScrOffset, &[f0.into(), f1.into()]);
    1
}

pub fn native_8024_bg_get_scr_offset_x(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> f32 {
    call::<f32>(c, F_Yn_PreBgGetScrOffsetX, &[])
}

pub fn native_8025_bg_get_scr_offset_y(c: &mut Ctx, _a: u32, _op: u32, _ctx: u32) -> f32 {
    call::<f32>(c, F_Yn_PreBgGetScrOffsetY, &[])
}

game! {
    F_Native_8016_MapPartSetTexPos => native_8016_map_part_set_tex_pos(u32, u32, u32) -> i32;
    F_Native_8017_MapPartGetTexPosX => native_8017_map_part_get_tex_pos_x(u32, u32, u32) -> i32;
    F_Native_8018_MapPartGetTexPosY => native_8018_map_part_get_tex_pos_y(u32, u32, u32) -> i32;
    F_Native_8019_MapPartSetSize => native_8019_map_part_set_size(u32, u32, u32) -> i32;
    F_Native_801a_MapPartGetWidth => native_801a_map_part_get_width(u32, u32, u32) -> i32;
    F_Native_801b_MapPartGetHeight => native_801b_map_part_get_height(u32, u32, u32) -> i32;
    F_Native_801c_MapPartAnimCount => native_801c_map_part_anim_count(u32, u32, u32) -> i32;
    F_Native_801d_MapPartSetFrame => native_801d_map_part_set_frame(u32, u32, u32) -> i32;
    F_Native_801e_MapPartAnimeFlag0On => native_801e_map_part_anime_flag0_on(u32, u32, u32) -> i32;
    F_Native_801f_MapPartAnimeFlag0Off => native_801f_map_part_anime_flag0_off(u32, u32, u32) -> i32;
    F_Native_8020_MapPartAnimOn => native_8020_map_part_anim_on(u32, u32, u32) -> i32;
    F_Native_8021_MapPartAnimOff => native_8021_map_part_anim_off(u32, u32, u32) -> i32;
    F_Native_8022_MapPartAnimMode => native_8022_map_part_anim_mode(u32, u32, u32) -> i32;
    F_Native_8023_BgSetScrOffset => native_8023_bg_set_scr_offset(u32, u32, u32) -> i32;
    F_Native_8024_BgGetScrOffsetX => native_8024_bg_get_scr_offset_x(u32, u32, u32) -> f32;
    F_Native_8025_BgGetScrOffsetY => native_8025_bg_get_scr_offset_y(u32, u32, u32) -> f32;
}
