//! Script natives for characters (Chr): rotation, neck, bind scale, hide, textures, mouth, cloth, shadow and motion.
use crate::prelude::*;

/// Degrees to radians, wrapped into [-pi, pi].
fn deg_to_rad(deg: f32) -> f32 {
    let mut rad = fdiv(fmul(deg, 3.141592_f32), 180.0_f32);
    while flt(3.141592_f32, rad) {
        rad = fsub(rad, 6.283184_f32);
    }
    while flt(rad, -3.141592_f32) {
        rad = fadd(rad, 6.283184_f32);
    }
    rad
}

pub fn native_506d_chr_set_rot_x(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let deg = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    let rad = deg_to_rad(deg);
    call::<()>(c, F_Ch_SetRotX, &[chr.into(), rad.into(), v.into()]);
    0
}

pub fn native_506e_chr_set_bind_scale(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let r2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    if r1 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_BindSetScale, &[r1.into(), r2.into()]);
    0
}

pub fn native_506f_chr_set_hide_calc(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r1 == 0 {
        return 0;
    }
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_SetHideCalc, &[r1.into(), r2.into()]);
    0
}

pub fn native_5070_chr_get_hide_calc(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let _ = sc;
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_GetHideCalc, &[chr.into()])
}

pub fn native_5071_chr_load_texture_image(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_TextureLoadImage, &[chr.into(), v1.into()]);
    0
}

pub fn native_5072_chr_get_p_num(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let _ = sc;
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i16>(c, F_Ch_IdGetPNum, &[chr.into()]) as i32
}

pub fn native_5073_chr_set_overlap_hit(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_SetOverlapHit, &[chr.into(), v.into()]);
    0
}

pub fn native_5074_chr_get_overlap_hit(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let _ = sc;
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_GetOverlapHit, &[chr.into()])
}

pub fn native_5075_chr_get_motion_frame_of(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i32>(c, F_Ch_MotionGetFrame, &[chr.into()])
}

pub fn native_5076_chr_set_auto_talk(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r1 == 0 {
        return 0;
    }
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_MouthSetAutoTalk, &[r1.into(), r2.into()]);
    0
}

pub fn native_5077_chr_get_auto_talk(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let _ = sc;
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<i8>(c, F_Ch_MouthGetAutoTalk, &[chr.into()]) as i32
}

pub fn native_5078_chr_set_texture_anim(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let v2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_TextureSetAnim, &[chr.into(), v2.into(), v1.into()]);
    0
}

pub fn native_5079_chr_set_neck_enable(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_NeckSetEnable, &[chr.into(), v1.into()]);
    0
}

pub fn native_507a_chr_set_neck_target(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let basic = call::<u32>(c, F_AtelGetBasicWork, &[id.into()]);
    let chr2 = call::<u32>(c, F_AtelGetCharHandle, &[basic.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_NeckSetTarget, &[chr.into(), chr2.into()]);
    0
}

pub fn native_507b_chr_neck_target_pos(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let v1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let v0 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    with_stack(c, 12, |c, p| {
        c.set_float(p, v0);
        c.set_float(p + 4, v1);
        c.set_float(p + 8, v2);
        call::<()>(c, F_Ch_NeckSetTargetPos, &[chr.into(), p.into()]);
    });
    0
}

pub fn native_507c_chr_neck_target_cam(c: &mut Ctx, a: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_NeckSetTargetCamera, &[chr.into()]);
    0
}

pub fn native_507d_chr_set_neck_rot(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let deg2 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let deg1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    let r1 = deg_to_rad(deg1);
    let r2 = deg_to_rad(deg2);
    call::<()>(c, F_Ch_NeckSetRot, &[chr.into(), r1.into(), r2.into()]);
    0
}

pub fn native_507e_chr_set_auto_talk_of(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let r3 = call::<u32>(c, F_AtelGetBasicWork, &[r2.into()]);
    let r4 = call::<u32>(c, F_AtelGetCharHandle, &[r3.into()]);
    if r4 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_MouthSetAutoTalk, &[r4.into(), r1.into()]);
    0
}

pub fn native_507f_chr_set_model_alpha(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let r2 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let r3 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r3 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ModelSetAlpha, &[r3.into(), r2.into(), r1.into()]);
    0
}

pub fn native_5080_chr_set_hit_height(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let r2 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r2 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetHitHeight, &[r2.into(), r1.into()]);
    0
}

pub fn native_5081_chr_set_chocobo(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_SetChocobo, &[chr.into(), v.into()]);
    0
}

pub fn native_5082_chr_set_cloth_enable(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_ClothSetEnable, &[chr.into(), v.into()]);
    0
}

pub fn native_5083_chr_set_clip_mode(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    call::<()>(c, F_Ch_Vu1SetClipmode, &[chr.into(), v.into()]);
    0
}

pub fn native_5084_chr_set_neck_speed(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let r2 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r2 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_NeckSetSpeed, &[r2.into(), r1.into()]);
    0
}

pub fn native_5085_chr_set_shadow_height(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let r1 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    let r2 = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if r2 == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ShadowSetHeight, &[r2.into(), r1.into()]);
    0
}

pub fn native_5086_chr_request_bone_update(c: &mut Ctx, a: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ReserveCalcNorm, &[chr.into()]);
    0
}

pub fn native_5087_chr_refresh_all_bones(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Ch_AllReserveCalcNorm, &[]);
    0
}

pub fn native_5088_chr_set_shade_id(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    let v = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_SetShadeID, &[chr.into(), v.into(), n.into()]);
    0
}

pub fn native_5089_chr_play_motion_incl(c: &mut Ctx, a: u32, b: u32, sc: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrPlayMotionByMode, &[a.into(), sc.into(), 2i32.into(), 0i32.into()]);
    0
}

pub fn native_508a_chr_play_incl_of(c: &mut Ctx, a: u32, b: u32, sc: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrPlayMotionByMode, &[a.into(), sc.into(), 2i32.into(), 1i32.into()]);
    0
}

pub fn native_508b_chr_play_motion_incl(c: &mut Ctx, a: u32, b: u32, sc: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrPlayMotionByMode, &[a.into(), sc.into(), 2i32.into(), 0i32.into()]);
    0
}

pub fn native_508c_chr_play_incl_of(c: &mut Ctx, a: u32, b: u32, sc: u32) -> i32 {
    call::<i32>(c, F_Atel_ChrPlayMotionByMode, &[a.into(), sc.into(), 2i32.into(), 1i32.into()]);
    0
}

pub fn native_508d_chr_tex_anim_timer(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_TextureSetAnimTimer, &[chr.into(), v1.into()]);
    0
}

pub fn native_508e_chr_set_cloth_gravity(c: &mut Ctx, a: u32, _op: u32, sc: u32) -> i32 {
    let chr = call::<u32>(c, F_AtelGetCharHandle, &[a.into()]);
    let v1 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), sc.into()]);
    if chr == 0 {
        return 0;
    }
    call::<()>(c, F_Ch_ClothEnableGrav, &[chr.into(), v1.into()]);
    0
}

game! {
    F_Native_506d_ChrSetRotX => native_506d_chr_set_rot_x(u32, u32, u32) -> i32;
    F_Native_506e_ChrSetBindScale => native_506e_chr_set_bind_scale(u32, u32, u32) -> i32;
    F_Native_506f_ChrSetHideCalc => native_506f_chr_set_hide_calc(u32, u32, u32) -> i32;
    F_Native_5070_ChrGetHideCalc => native_5070_chr_get_hide_calc(u32, u32, u32) -> i32;
    F_Native_5071_ChrLoadTextureImage => native_5071_chr_load_texture_image(u32, u32, u32) -> i32;
    F_Native_5072_ChrGetPNum => native_5072_chr_get_p_num(u32, u32, u32) -> i32;
    F_Native_5073_ChrSetOverlapHit => native_5073_chr_set_overlap_hit(u32, u32, u32) -> i32;
    F_Native_5074_ChrGetOverlapHit => native_5074_chr_get_overlap_hit(u32, u32, u32) -> i32;
    F_Native_5075_ChrGetMotionFrameOf => native_5075_chr_get_motion_frame_of(u32, u32, u32) -> i32;
    F_Native_5076_ChrSetAutoTalk => native_5076_chr_set_auto_talk(u32, u32, u32) -> i32;
    F_Native_5077_ChrGetAutoTalk => native_5077_chr_get_auto_talk(u32, u32, u32) -> i32;
    F_Native_5078_ChrSetTextureAnim => native_5078_chr_set_texture_anim(u32, u32, u32) -> i32;
    F_Native_5079_ChrSetNeckEnable => native_5079_chr_set_neck_enable(u32, u32, u32) -> i32;
    F_Native_507a_ChrSetNeckTarget => native_507a_chr_set_neck_target(u32, u32, u32) -> i32;
    F_Native_507b_ChrNeckTargetPos => native_507b_chr_neck_target_pos(u32, u32, u32) -> i32;
    F_Native_507c_ChrNeckTargetCam => native_507c_chr_neck_target_cam(u32) -> i32;
    F_Native_507d_ChrSetNeckRot => native_507d_chr_set_neck_rot(u32, u32, u32) -> i32;
    F_Native_507e_ChrSetAutoTalkOf => native_507e_chr_set_auto_talk_of(u32, u32, u32) -> i32;
    F_Native_507f_ChrSetModelAlpha => native_507f_chr_set_model_alpha(u32, u32, u32) -> i32;
    F_Native_5080_ChrSetHitHeight => native_5080_chr_set_hit_height(u32, u32, u32) -> i32;
    F_Native_5081_ChrSetChocobo => native_5081_chr_set_chocobo(u32, u32, u32) -> i32;
    F_Native_5082_ChrSetClothEnable => native_5082_chr_set_cloth_enable(u32, u32, u32) -> i32;
    F_Native_5083_ChrSetClipMode => native_5083_chr_set_clip_mode(u32, u32, u32) -> i32;
    F_Native_5084_ChrSetNeckSpeed => native_5084_chr_set_neck_speed(u32, u32, u32) -> i32;
    F_Native_5085_ChrSetShadowHeight => native_5085_chr_set_shadow_height(u32, u32, u32) -> i32;
    F_Native_5086_ChrRequestBoneUpdate => native_5086_chr_request_bone_update(u32) -> i32;
    F_Native_5087_ChrRefreshAllBones => native_5087_chr_refresh_all_bones() -> i32;
    F_Native_5088_ChrSetShadeId => native_5088_chr_set_shade_id(u32, u32, u32) -> i32;
    F_Native_5089_ChrPlayMotionIncl => native_5089_chr_play_motion_incl(u32, u32, u32) -> i32;
    F_Native_508a_ChrPlayInclOf => native_508a_chr_play_incl_of(u32, u32, u32) -> i32;
    F_Native_508b_ChrPlayMotionIncl => native_508b_chr_play_motion_incl(u32, u32, u32) -> i32;
    F_Native_508c_ChrPlayInclOf => native_508c_chr_play_incl_of(u32, u32, u32) -> i32;
    F_Native_508d_ChrTexAnimTimer => native_508d_chr_tex_anim_timer(u32, u32, u32) -> i32;
    F_Native_508e_ChrSetClothGravity => native_508e_chr_set_cloth_gravity(u32, u32, u32) -> i32;
}
