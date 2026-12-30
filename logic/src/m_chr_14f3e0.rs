//! Atel natives for screen flash, fade, filter, and motion blur effects.
use crate::prelude::*;

pub fn func_0014f3e0(_c: &mut Ctx) {}

pub fn native_4000_empty(_c: &mut Ctx) -> i32 {
    0
}

pub fn native_4003_flash(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v4: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Flash, &[v4.into(), v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_4004_fade_in(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Fade_Common, &[v.into(), 1i32.into(), 0i32.into()]);
    0
}

pub fn native_4005_fade_out(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Fade_Common, &[v.into(), 0i32.into(), 0i32.into()]);
    0
}

pub fn native_4006_fade_in_white(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Fade_Common, &[v.into(), 1i32.into(), 1i32.into()]);
    0
}

pub fn native_4007_fade_out_white(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Fade_Common, &[v.into(), 0i32.into(), 1i32.into()]);
    0
}

pub fn native_400a_motion_blur(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_Blur, &[v.into()]);
    0
}

pub fn native_400b_fade_reset(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_FadeReset, &[]);
    0
}

pub fn native_4008_filter_add(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v4: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_FilterAdd, &[v4.into(), v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_4009_filter_sub(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v1: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v2: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v3: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let v4: i32 = call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Sg_FilterSub, &[v4.into(), v3.into(), v2.into(), v1.into()]);
    0
}

pub fn native_400c_filter_reset(c: &mut Ctx) -> i32 {
    call::<()>(c, F_Sg_FilterReset, &[]);
    0
}

pub fn native_400d_fade_wait(_c: &mut Ctx) {}

pub fn native_400d_fade_wait_poll(c: &mut Ctx) -> i32 {
    (call::<i16>(c, F_Sg_FadeGetCounter, &[]) == 0) as i32
}

game! {
    F_func_0014F3E0 => func_0014f3e0();
    F_Native_4000_Empty => native_4000_empty() -> i32;
    F_Native_4003_Flash => native_4003_flash(u32, u32, u32) -> i32;
    F_Native_4004_FadeIn => native_4004_fade_in(u32, u32, u32) -> i32;
    F_Native_4005_FadeOut => native_4005_fade_out(u32, u32, u32) -> i32;
    F_Native_4006_FadeInWhite => native_4006_fade_in_white(u32, u32, u32) -> i32;
    F_Native_4007_FadeOutWhite => native_4007_fade_out_white(u32, u32, u32) -> i32;
    F_Native_400a_MotionBlur => native_400a_motion_blur(u32, u32, u32) -> i32;
    F_Native_400b_FadeReset => native_400b_fade_reset() -> i32;
    F_Native_4008_FilterAdd => native_4008_filter_add(u32, u32, u32) -> i32;
    F_Native_4009_FilterSub => native_4009_filter_sub(u32, u32, u32) -> i32;
    F_Native_400c_FilterReset => native_400c_filter_reset() -> i32;
    F_Native_400d_FadeWait => native_400d_fade_wait();
    F_Native_400d_FadeWait_Poll => native_400d_fade_wait_poll() -> i32;
}
