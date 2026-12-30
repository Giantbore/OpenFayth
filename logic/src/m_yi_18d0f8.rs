//! Native script functions (ids 0x8000-0x8015) of the map: draw status, render bits, field particles, map parts.
use crate::prelude::*;

mod particle {
    pub const EFFECT: u32 = 0x0;
    pub const WAIT: u32 = 0x4;
}

const ATEL_POLL_DONE: i32 = 1;
const ATEL_POLL_CONTINUE: i32 = 4;
const FP_STATE_INACTIVE: i32 = 0;
const FP_STATE_ACTIVE: i32 = 1;
const FP_STATE_STOPPING: i32 = 2;

pub fn native_8000_set_map_group_draw(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let temp_18: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let temp_2: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_TkSetMapGroupDrawStatus, &[temp_2.into(), temp_18.into()]);
    temp_2
}

pub fn native_8001_render_bit4_on_off(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let temp_2: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if temp_2 != 0 {
        call::<()>(c, F_yiRenderEnable, &[0x10i32.into()]);
    } else {
        call::<()>(c, F_yiRenderDisable, &[0x10i32.into()]);
    }
    temp_2
}

pub fn native_8002_fp_run(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let temp_18: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let temp_2: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if temp_18 != 0 {
        call::<()>(c, F_pppFpIDon, &[(temp_2 & 0xFFFF).into()]);
    } else {
        call::<()>(c, F_pppFpIDoff, &[((temp_2 & 0xFFFF) as u16).into()]);
    }
    temp_18
}

pub fn native_800d_fp_show(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let temp_18: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let temp_2: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if temp_18 != 0 {
        call::<()>(c, F_pppFpIDdispOn, &[(temp_2 & 0xFFFF).into()]);
    } else {
        call::<()>(c, F_pppFpIDdispOff, &[(temp_2 & 0xFFFF).into()]);
    }
    temp_18
}

pub fn native_8003_fp_stop_after_start(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let id: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_pppFpIDonThenStop, &[((id & 0xFFFF) as u16).into()]);
    1
}

pub fn native_map_sprite_wait_end(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let wait: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let effect: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    c.set_int(op + particle::EFFECT, effect);
    c.set_int(op + particle::WAIT, wait);
}

pub fn native_8005_map_sprite_wait_end_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    let mut ret = ATEL_POLL_DONE | ATEL_POLL_CONTINUE;
    let id = c.u16(op + particle::EFFECT);
    let state: i32 = call::<i32>(c, F_Fp_IdState, &[id.into()]);
    match state {
        FP_STATE_INACTIVE => {}
        FP_STATE_ACTIVE => {
            ret = 0;
        }
        FP_STATE_STOPPING => {
            if c.int(op + particle::WAIT) != 0 {
                ret = 0;
            }
        }
        _ => {}
    }
    ret
}

pub fn native_map_sprite_wait(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), 1i32.into()]);
    native_map_sprite_wait_end(c, a, op, ctx);
}

pub fn native_8004_map_sprite_wait_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    native_8005_map_sprite_wait_end_poll(c, a, op)
}

pub fn native_8006_map_jump_to_entrance(c: &mut Ctx, a: u32, op: u32, ctx: u32) {
    let v: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Atel_JumpToEntrance, &[v.into()]);
}

pub fn native_8006_map_jump_to_entrance_poll(c: &mut Ctx, a: u32, op: u32) -> i32 {
    1
}

pub fn native_8007_fp_run_all(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_pppFpIDonAll, &[]);
    1
}

pub fn native_8008_fp_free_all(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<()>(c, F_pppFpFreeAll, &[]);
    1
}

pub fn native_8009_fp_bind(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let n1: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n0: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelBindFp, &[a.into(), n0.into(), n1.into()]);
    1
}

pub fn native_800a_mpfpbindpos(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let z: f32 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let y: f32 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let x: f32 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let id: i32 = ftoi(call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]));
    // printf is variadic: the floats are passed as doubles (default promotion), exact conversion.
    call::<i32>(
        c,
        F_printf,
        &[
            g_YiFpBindPosDebugFmt.into(),
            id.into(),
            Value::I((x as f64).to_bits()),
            Value::I((y as f64).to_bits()),
            Value::I((z as f64).to_bits()),
        ],
    );
    call::<()>(c, F_AtelBindFpPos, &[a.into(), id.into(), x.into(), y.into(), z.into()]);
    1
}

pub fn native_800b_fp_unbind(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let v: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelBindFpOff, &[a.into(), (if v >= 0 { v } else { 0 }).into()]);
    1
}

pub fn native_800c_fp_set_disp(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let on: i32 = (call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]) != 0) as i32;
    call::<()>(c, F_pppFpSetDisp, &[on.into()]);
    on
}

pub fn native_800e_map_part_get_count(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_Yn_MapPartCount, &[])
}

pub fn native_800f_map_part_show(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let idx: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_PreBgLayerDispOn, &[idx.into()]);
    1
}

pub fn native_8010_map_part_hide(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let idx: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_PreBgLayerDispOff, &[idx.into()]);
    1
}

pub fn native_8011_map_part_set_offset(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let n2: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n1: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let n0: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSetOffset, &[n0.into(), n1.into(), n2.into()]);
    1
}

pub fn native_8012_map_part_get_offset_x(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let idx: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Yn_MapPartGet0C, &[idx.into()])
}

pub fn native_8013_map_part_get_offset_y(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let idx: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<i32>(c, F_Yn_MapPartGet10, &[idx.into()])
}

pub fn native_8014_map_part_set_z(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let f0: f32 = call::<f32>(c, F_AtelPopStackFloat, &[a.into(), ctx.into()]);
    let n0: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_Yn_MapPartSet14, &[n0.into(), f0.into()]);
    1
}

pub fn native_8015_map_part_get_z(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> f32 {
    let idx: i32 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<f32>(c, F_Yn_MapPartGet14, &[idx.into()])
}

game! {
    F_Native_8000_SetMapGroupDraw => native_8000_set_map_group_draw(u32, u32, u32) -> i32;
    F_Native_8001_RenderBit4OnOff => native_8001_render_bit4_on_off(u32, u32, u32) -> i32;
    F_Native_8002_FpRun => native_8002_fp_run(u32, u32, u32) -> i32;
    F_Native_800d_FpShow => native_800d_fp_show(u32, u32, u32) -> i32;
    F_Native_8003_FpStopAfterStart => native_8003_fp_stop_after_start(u32, u32, u32) -> i32;
    F_Native_MapSpriteWaitEnd => native_map_sprite_wait_end(u32, u32, u32);
    F_Native_8005_MapSpriteWaitEnd_Poll => native_8005_map_sprite_wait_end_poll(u32, u32) -> i32;
    F_Native_MapSpriteWait => native_map_sprite_wait(u32, u32, u32);
    F_Native_8004_MapSpriteWait_Poll => native_8004_map_sprite_wait_poll(u32, u32) -> i32;
    F_Native_8006_MapJumpToEntrance => native_8006_map_jump_to_entrance(u32, u32, u32);
    F_Native_8006_MapJumpToEntrance_Poll => native_8006_map_jump_to_entrance_poll(u32, u32) -> i32;
    F_Native_8007_FpRunAll => native_8007_fp_run_all(u32, u32, u32) -> i32;
    F_Native_8008_FpFreeAll => native_8008_fp_free_all(u32, u32, u32) -> i32;
    F_Native_8009_FpBind => native_8009_fp_bind(u32, u32, u32) -> i32;
    F_Native_800a_mpfpbindpos => native_800a_mpfpbindpos(u32, u32, u32) -> i32;
    F_Native_800b_FpUnbind => native_800b_fp_unbind(u32, u32, u32) -> i32;
    F_Native_800c_FpSetDisp => native_800c_fp_set_disp(u32, u32, u32) -> i32;
    F_Native_800e_MapPartGetCount => native_800e_map_part_get_count(u32, u32, u32) -> i32;
    F_Native_800f_MapPartShow => native_800f_map_part_show(u32, u32, u32) -> i32;
    F_Native_8010_MapPartHide => native_8010_map_part_hide(u32, u32, u32) -> i32;
    F_Native_8011_MapPartSetOffset => native_8011_map_part_set_offset(u32, u32, u32) -> i32;
    F_Native_8012_MapPartGetOffsetX => native_8012_map_part_get_offset_x(u32, u32, u32) -> i32;
    F_Native_8013_MapPartGetOffsetY => native_8013_map_part_get_offset_y(u32, u32, u32) -> i32;
    F_Native_8014_MapPartSetZ => native_8014_map_part_set_z(u32, u32, u32) -> i32;
    F_Native_8015_MapPartGetZ => native_8015_map_part_get_z(u32, u32, u32) -> f32;
}
