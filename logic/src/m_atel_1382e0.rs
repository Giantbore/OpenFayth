//! Save and restore the scene lights, and find the largest love parameter index.
use crate::prelude::*;

mod save_data {
    pub const LOVE_PARAMS: u32 = 0x2c;
}

pub fn atel_debug_print_light_color(_c: &mut Ctx, _s: u32, _v: u32) {
}

pub fn atel_debug_print_light_dir(_c: &mut Ctx, _s: u32, _v: u32) {
}

pub fn atel_save_lights(c: &mut Ctx) {
    call::<()>(c, F_Sg_LightGetColor, &[0.into(), g_AtelSavedLightColor0.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor0Label, g_AtelSavedLightColor0);
    call::<()>(c, F_Sg_LightGetColor, &[1.into(), g_AtelSavedLightColor1.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor1Label, g_AtelSavedLightColor1);
    call::<()>(c, F_Sg_LightGetColor, &[2.into(), g_AtelSavedLightColor2.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor2Label, g_AtelSavedLightColor2);
    call::<()>(c, F_Sg_LightGetColor, &[3.into(), g_AtelSavedLightColor3.into()]);
    atel_debug_print_light_color(c, g_AtelSavedAmbientColorLabel, g_AtelSavedLightColor3);
    call::<()>(c, F_Sg_LightGetDir, &[0.into(), g_AtelSavedLightDir0.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir0Label, g_AtelSavedLightDir0);
    call::<()>(c, F_Sg_LightGetDir, &[1.into(), g_AtelSavedLightDir1.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir1Label, g_AtelSavedLightDir1);
    call::<()>(c, F_Sg_LightGetDir, &[2.into(), g_AtelSavedLightDir2.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir2Label, g_AtelSavedLightDir2);
}

pub fn atel_restore_lights(c: &mut Ctx) {
    call::<()>(c, F_Sg_LightSetColor, &[0.into(), g_AtelSavedLightColor0.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor0Label, g_AtelSavedLightColor0);
    call::<()>(c, F_Sg_LightSetColor, &[1.into(), g_AtelSavedLightColor1.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor1Label, g_AtelSavedLightColor1);
    call::<()>(c, F_Sg_LightSetColor, &[2.into(), g_AtelSavedLightColor2.into()]);
    atel_debug_print_light_color(c, g_AtelSavedLightColor2Label, g_AtelSavedLightColor2);
    call::<()>(c, F_Sg_LightSetColor, &[3.into(), g_AtelSavedLightColor3.into()]);
    atel_debug_print_light_color(c, g_AtelSavedAmbientColorLabel, g_AtelSavedLightColor3);
    call::<()>(c, F_Sg_LightSetDir, &[0.into(), g_AtelSavedLightDir0.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir0Label, g_AtelSavedLightDir0);
    call::<()>(c, F_Sg_LightSetDir, &[1.into(), g_AtelSavedLightDir1.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir1Label, g_AtelSavedLightDir1);
    call::<()>(c, F_Sg_LightSetDir, &[2.into(), g_AtelSavedLightDir2.into()]);
    atel_debug_print_light_dir(c, g_AtelSavedLightDir2Label, g_AtelSavedLightDir2);
}

pub fn atel_get_max_love_param_index(c: &mut Ctx) -> i32 {
    let mut best = 0;
    let mut max = -1;
    let base: u32 = call(c, F_TkGetSaveEventAddress, &[]);
    let mut p = base.wrapping_add(save_data::LOVE_PARAMS);
    let mut i = 0;
    while i < 8 {
        let v = c.int(p);
        if v > max {
            max = v;
            best = i;
        }
        p = p.wrapping_add(4);
        i += 1;
    }
    best
}

game! {
    F_AtelDebugPrintLightColor => atel_debug_print_light_color(u32, u32);
    F_AtelDebugPrintLightDir => atel_debug_print_light_dir(u32, u32);
    F_Atel_SaveLights => atel_save_lights();
    F_Atel_RestoreLights => atel_restore_lights();
    F_AtelGetMaxLoveParamIndex => atel_get_max_love_param_index() -> i32;
}
