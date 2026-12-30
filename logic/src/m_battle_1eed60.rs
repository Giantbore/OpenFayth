//! Battle script natives: wakka limit reads, camera flag, and effect/after-image/bind helpers called from the battle scripts.
use crate::prelude::*;

mod btl_chr {
    pub const CHR: u32 = 0x0;
    pub const BIND_EFFECT_REQUESTED: u32 = 0x36;
    pub const TARGETS: u32 = 0xa80;
    pub const NORMAL_EFFECT_COUNT: u32 = 0xad2;
    pub const AFTERIMAGE_ALLOWED: u32 = 0xad5;
    pub const AFTERIMAGE_ID: u32 = 0xb68;
}

pub fn native_710e_btl_get_wakka_limit_skill(c: &mut Ctx) -> i32 {
    for i in 0..4u32 {
        let p = call::<u32>(c, F_MsGetReelEntry, &[i.into()]);
        let v = c.u8(p);
        if v != 0 {
            return v as i32;
        }
    }
    0
}

pub fn native_710f_btl_get_wakka_limit_num(c: &mut Ctx) -> i32 {
    for i in 0..4u32 {
        let p = call::<u32>(c, F_MsGetReelEntry, &[i.into()]);
        if c.u8(p) != 0 {
            return c.u8(p + 1) as i32;
        }
    }
    0
}

pub fn native_711b_btl_set_camera_standard(c: &mut Ctx, a: u32, _op: u32, ctx: u32) {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_u8(g_BtlForceActionEndCamera, (v & 1) as u8);
}

pub fn native_711e_btl_get_command3029_count(c: &mut Ctx) -> i8 {
    c.i8(g_BtlDoublecastActions)
}

pub fn native_7017_btl_set_normal_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let r = call::<i32>(c, F_MsSetChrEffect, &[id.into(), y.into(), 7i32.into(), x.into(), 1i32.into()]);
    if r != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
        let n = c.u8(ch + btl_chr::NORMAL_EFFECT_COUNT);
        c.set_u8(ch + btl_chr::NORMAL_EFFECT_COUNT, n.wrapping_add(1));
    }
    0
}

pub fn native_7082_btl_set_free_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsSetChrEffect, &[id.into(), y.into(), 1i32.into(), x.into(), 1i32.into()])
}

pub fn native_7083_btl_set_after_image(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if n > 0 && c.i8(ch + btl_chr::AFTERIMAGE_ALLOWED) != 0 && c.int(ch + btl_chr::AFTERIMAGE_ID) == 0 {
        let chr = c.word(ch + btl_chr::CHR);
        let v = call::<i32>(
            c,
            F_op_et_weapon_afterimage,
            &[chr.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()],
        );
        if v != 0 {
            c.set_int(ch + btl_chr::AFTERIMAGE_ID, v);
        }
    }
    0
}

pub fn native_7084_btl_reset_after_image(c: &mut Ctx, ctx: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    call::<()>(c, F_MsResetAfterImage, &[ch.into()]);
    0
}

pub fn native_7062_btl_set_hit_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<i32>(c, F_MsSetChrEffect8, &[id.into(), y.into(), x.into(), 1i32.into()])
}

pub fn native_7090_btl_set_critical_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<u32>(c, F_MsEtCriticalEffect, &[id.into(), v.into()]);
    0
}

pub fn native_70d3_btl_set_nom_eff(c: &mut Ctx, a: u32, _unused: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let mut i = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    i = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), i.into(), 0i32.into(), 1i32.into()]);
    let r = call::<i32>(c, F_MsSetChrEffect, &[i.into(), y.into(), 7i32.into(), x.into(), 1i32.into()]);
    if r != 0 {
        let ch = call::<u32>(c, F_MsGetChr, &[i.into()]);
        let n = c.u8(ch + btl_chr::NORMAL_EFFECT_COUNT);
        c.set_u8(ch + btl_chr::NORMAL_EFFECT_COUNT, n.wrapping_add(1));
    }
    0
}

pub fn native_70e5_btl_set_nom_eff_reg(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let target = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), z.into(), 0i32.into(), 1i32.into()]);
    call::<i32>(c, F_MsSetCommonEffect7, &[target.into(), y.into(), x.into()]);
    0
}

pub fn native_70e6_btl_set_hit_eff_reg(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let target = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), z.into(), 0i32.into(), 1i32.into()]);
    call::<i32>(c, F_MsSetCommonEffect8, &[target.into(), y.into(), x.into()]);
    0
}

pub fn native_70d4_btl_set_hit_eff(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let target = call::<i32>(c, F_Battle_FirstSelectedActor, &[id.into(), z.into(), 0i32.into(), 1i32.into()]);
    call::<i32>(c, F_MsSetChrEffect8, &[target.into(), y.into(), x.into(), 1i32.into()])
}

pub fn native_705d_btl_set_bind_effect(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    c.set_u8(ch + btl_chr::BIND_EFFECT_REQUESTED, 1);
    id
}

pub fn native_705e_btl_reset_bind_effect(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    call::<()>(c, F_MsResetBindEffect, &[id.into()]);
    0
}

pub fn native_7020_btl_check_start_effect(c: &mut Ctx, a: u32) -> i32 {
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id == 255 {
        return 0;
    }
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    let targets = c.int(ch + btl_chr::TARGETS);
    call::<i32>(c, F_MsCheckStartEffect, &[id.into(), targets.into()])
}

pub fn native_7040_btl_magic_start(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    let id = c.u8(p) as i32;
    if id == 255 {
        return 0;
    }
    call::<i32>(c, F_MsMagicEffectStart, &[id.into(), v.into()])
}

pub fn native_7041_btl_magic_end(c: &mut Ctx, a: u32) -> i32 {
    call::<u32>(c, F_AtelGetBattleIdAdrs2, &[a.into()]);
    0
}

pub fn native_7051_btl_wait_normal_effect(c: &mut Ctx, ctx: u32) -> i32 {
    let mut r = 5;
    let p = call::<u32>(c, F_AtelGetBattleIdAdrs2, &[ctx.into()]);
    let id = c.u8(p) as i32;
    let ch = call::<u32>(c, F_MsGetChr, &[id.into()]);
    if c.u8(ch + btl_chr::NORMAL_EFFECT_COUNT) != 0 {
        r = 0;
    }
    r
}

game! {
    F_Native_710e_btlGetWakkaLimitSkill => native_710e_btl_get_wakka_limit_skill() -> i32;
    F_Native_710f_btlGetWakkaLimitNum => native_710f_btl_get_wakka_limit_num() -> i32;
    F_Native_711b_btlSetCameraStandard => native_711b_btl_set_camera_standard(u32, u32, u32);
    F_Native_711e_BtlGetCommand3029Count => native_711e_btl_get_command3029_count() -> i8;
    F_Native_7017_btlSetNormalEffect => native_7017_btl_set_normal_effect(u32, u32, u32) -> i32;
    F_Native_7082_btlSetFreeEffect => native_7082_btl_set_free_effect(u32, u32, u32) -> i32;
    F_Native_7083_btlSetAfterImage => native_7083_btl_set_after_image(u32, u32, u32) -> i32;
    F_Native_7084_btlResetAfterImage => native_7084_btl_reset_after_image(u32) -> i32;
    F_Native_7062_btlSetHitEffect => native_7062_btl_set_hit_effect(u32, u32, u32) -> i32;
    F_Native_7090_btlSetCriticalEffect => native_7090_btl_set_critical_effect(u32, u32, u32) -> i32;
    F_Native_70d3_btlSetNomEff => native_70d3_btl_set_nom_eff(u32, u32, u32) -> i32;
    F_Native_70e5_btlSetNomEffReg => native_70e5_btl_set_nom_eff_reg(u32, u32, u32) -> i32;
    F_Native_70e6_btlSetHitEffReg => native_70e6_btl_set_hit_eff_reg(u32, u32, u32) -> i32;
    F_Native_70d4_btlSetHitEff => native_70d4_btl_set_hit_eff(u32, u32, u32) -> i32;
    F_Native_705d_btlSetBindEffect => native_705d_btl_set_bind_effect(u32, u32, u32) -> i32;
    F_Native_705e_btlResetBindEffect => native_705e_btl_reset_bind_effect(u32) -> i32;
    F_Native_7020_btlCheckStartEffect => native_7020_btl_check_start_effect(u32) -> i32;
    F_Native_7040_btlMagicStart => native_7040_btl_magic_start(u32, u32, u32) -> i32;
    F_Native_7041_btlMagicEnd => native_7041_btl_magic_end(u32) -> i32;
    F_Native_7051_btlWaitNormalEffect => native_7051_btl_wait_normal_effect(u32) -> i32;
}
