//! Script natives for scene waves, background scroll bank, map parts and guide map limit (tu_140).
use crate::prelude::*;

pub fn native_8026_scene_wave_c0_start(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let n3 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_SceneWaveC0Start, &[n0.into(), f0.into(), n1.into(), n2.into(), n3.into()]);
    1
}

pub fn native_8027_scene_wave_c0_stop(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = (a, op, ctx);
    call::<()>(c, F_Yn_SceneWaveC0Stop, &[]);
    1
}

pub fn native_8028_bg_set_scr_bank(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_PreBgSetScrBank, &[f.into()]);
    1
}

pub fn native_8029_bg_get_scr_bank(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let _ = (a, op, ctx);
    call::<f32>(c, F_Yn_PreBgGetScrBank, &[])
}

pub fn native_802a_scene_wave_dc_start(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let f1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let f0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_SceneSetDC, &[n0.into(), f0.into(), n1.into(), f1.into()]);
    1
}

pub fn native_802b_scene_wave_dc_stop(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = (a, op, ctx);
    call::<()>(c, F_Yn_SceneWaveDCStop, &[]);
    1
}

pub fn native_802c_bg_layer_draw_on(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = (a, op, ctx);
    call::<()>(c, F_YnMapChain_setBit0, &[]);
    1
}

pub fn native_802d_bg_layer_draw_off(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = (a, op, ctx);
    call::<()>(c, F_YnMapChain_clearBit0, &[]);
    1
}

pub fn native_802e_map_part_anim_rate(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartAnimeSetRate, &[n0.into(), n1.into()]);
    1
}

pub fn native_802f_map_part_last_frame(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartAnimeSetLastFrame, &[idx.into()]);
    1
}

pub fn native_8030_map_part_set_alpha(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let n1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSetAlpha, &[n0.into(), n1.into()]);
    1
}

pub fn native_8031_map_part_get_alpha(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let idx = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Yn_MapPartGetAlpha, &[idx.into()])
}

pub fn native_8032_guide_map_set_limit(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let _ = op;
    let f = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_GuideMapSetLimit, &[f.into()]);
    1
}

pub fn native_8033_guide_map_get_limit(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let _ = (a, op, ctx);
    call::<f32>(c, F_Yn_GuideMapGetLimit, &[])
}

game! {
    F_Native_8026_SceneWaveC0Start => native_8026_scene_wave_c0_start(u32, u32, u32) -> i32;
    F_Native_8027_SceneWaveC0Stop => native_8027_scene_wave_c0_stop(u32, u32, u32) -> i32;
    F_Native_8028_BgSetScrBank => native_8028_bg_set_scr_bank(u32, u32, u32) -> i32;
    F_Native_8029_BgGetScrBank => native_8029_bg_get_scr_bank(u32, u32, u32) -> f32;
    F_Native_802a_SceneWaveDCStart => native_802a_scene_wave_dc_start(u32, u32, u32) -> i32;
    F_Native_802b_SceneWaveDCStop => native_802b_scene_wave_dc_stop(u32, u32, u32) -> i32;
    F_Native_802c_BgLayerDrawOn => native_802c_bg_layer_draw_on(u32, u32, u32) -> i32;
    F_Native_802d_BgLayerDrawOff => native_802d_bg_layer_draw_off(u32, u32, u32) -> i32;
    F_Native_802e_MapPartAnimRate => native_802e_map_part_anim_rate(u32, u32, u32) -> i32;
    F_Native_802f_MapPartLastFrame => native_802f_map_part_last_frame(u32, u32, u32) -> i32;
    F_Native_8030_MapPartSetAlpha => native_8030_map_part_set_alpha(u32, u32, u32) -> i32;
    F_Native_8031_MapPartGetAlpha => native_8031_map_part_get_alpha(u32, u32, u32) -> i32;
    F_Native_8032_GuideMapSetLimit => native_8032_guide_map_set_limit(u32, u32, u32) -> i32;
    F_Native_8033_GuideMapGetLimit => native_8033_guide_map_get_limit(u32, u32, u32) -> f32;
}
