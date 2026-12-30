//! Field-script opcode handlers (module name unknown; no source-file string found). See ffx/w1.h.

use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
    pub const SYSTEM_ENTRIES: u32 = 0x44;
}

mod ev_game_state {
    pub const FLAGS_W: u32 = 0x0;
}

mod cam_info {
    pub const F08: u32 = 0x08;
    pub const F0C: u32 = 0x0c;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

pub fn native_00b2_sg_enable_tk_anti(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let on = if v != 0 { 1i32 } else { 0i32 };
    call::<i32>(c, F_Sg_SetTkAntiEnable, &[on.into()]) as i8 as i32
}

pub fn native_00b3_set_tk_anti_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(
            c,
            F_Sg_GetTkAntiXYB,
            &[p.into(), (p + 4).into(), (p + 8).into()],
        );
        let v0 = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(p, v0);
        let v1 = c.int(p + 4);
        let v2 = c.int(p + 8);
        call::<()>(c, F_Sg_SetTkAntiXYB, &[v0.into(), v1.into(), v2.into()]);
        v0
    })
}

pub fn native_00b4_set_tk_anti_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(
            c,
            F_Sg_GetTkAntiXYB,
            &[p.into(), (p + 4).into(), (p + 8).into()],
        );
        let y = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(p + 4, y);
        let x = c.int(p);
        let z = c.int(p + 8);
        call::<()>(c, F_Sg_SetTkAntiXYB, &[x.into(), y.into(), z.into()]);
        y
    })
}

pub fn native_00b5_set_tk_anti_b(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    with_stack(c, 12, |c, p| {
        call::<()>(
            c,
            F_Sg_GetTkAntiXYB,
            &[p.into(), (p + 4).into(), (p + 8).into()],
        );
        let z = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
        c.set_int(p + 8, z);
        let x = c.int(p);
        let y = c.int(p + 4);
        call::<()>(c, F_Sg_SetTkAntiXYB, &[x.into(), y.into(), z.into()]);
        z
    })
}

pub fn native_00b6_get_tk_anti_x(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, p| {
        c.set_int(p, 0);
        call::<()>(c, F_Sg_GetTkAntiXYB, &[p.into(), 0u32.into(), 0u32.into()]);
        c.int(p)
    })
}

pub fn native_00b7_get_tk_anti_y(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, p| {
        c.set_int(p, 0);
        call::<()>(c, F_Sg_GetTkAntiXYB, &[0u32.into(), p.into(), 0u32.into()]);
        c.int(p)
    })
}

pub fn native_00b8_get_tk_anti_b(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, p| {
        c.set_int(p, 0);
        call::<()>(c, F_Sg_GetTkAntiXYB, &[0u32.into(), 0u32.into(), p.into()]);
        c.int(p)
    })
}

pub fn native_00b9_sg_tk_anti_enabled(c: &mut Ctx) -> i32 {
    let v = call::<i32>(c, F_Sg_SetTkAntiEnable, &[0i32.into()]) as i8 as i32;
    call::<i32>(c, F_Sg_SetTkAntiEnable, &[v.into()]);
    v
}

pub fn native_00ba_clear_system_entries(c: &mut Ctx, a: u32) -> i32 {
    c.set_word(a + actor::SYSTEM_ENTRIES, 0);
    1
}

pub fn native_00bc_set_map_fade_type(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetMapFadeType, &[v.into()]);
    v
}

pub fn native_00bb_set_map_fade_frames(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    call::<()>(c, F_AtelSetMapFadeFrames, &[v.into()]);
    v
}

pub fn native_00bd_skip_request_levels(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut n = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    if n <= 0 {
        n = 1;
    }
    let id = c.u16(a + actor::ID) as i32;
    let v = n - 1;
    call::<()>(c, F_AtelSkipReqLevel2, &[id.into(), v.into()]);
    n
}

pub fn native_00be_set_event_jump_enable(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let ctrl = call::<u32>(c, F_AtelGetCurCtrlWork, &[]);
    let w_addr = ctrl + ev_game_state::FLAGS_W;
    let v = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let on = if v != 0 { 1i32 } else { 0i32 };
    let w = c.int(w_addr);
    let new_w = (w & !0x80) | (on << 7);
    c.set_int(w_addr, new_w);
    on
}

pub fn native_00bf_get_entrance_at_x(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let info = call::<u32>(c, F_AtelGetCameraInfo, &[a.into(), id.into()]);
    c.float(info + cam_info::F0C)
}

pub fn native_00c0_get_entrance_at_y(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let info = call::<u32>(c, F_AtelGetCameraInfo, &[a.into(), id.into()]);
    c.float(info + cam_info::F10)
}

pub fn native_00c1_get_entrance_at_z(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let info = call::<u32>(c, F_AtelGetCameraInfo, &[a.into(), id.into()]);
    c.float(info + cam_info::F14)
}

pub fn native_00c2_get_entrance_at_yaw(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()]);
    let info = call::<u32>(c, F_AtelGetCameraInfo, &[a.into(), id.into()]);
    c.float(info + cam_info::F08)
}

game! {
    F_Native_00b2_SgEnableTkAnti => native_00b2_sg_enable_tk_anti(u32, u32, u32) -> i32;
    F_Native_00b3_SetTkAntiX => native_00b3_set_tk_anti_x(u32, u32, u32) -> i32;
    F_Native_00b4_SetTkAntiY => native_00b4_set_tk_anti_y(u32, u32, u32) -> i32;
    F_Native_00b5_SetTkAntiB => native_00b5_set_tk_anti_b(u32, u32, u32) -> i32;
    F_Native_00b6_GetTkAntiX => native_00b6_get_tk_anti_x() -> i32;
    F_Native_00b7_GetTkAntiY => native_00b7_get_tk_anti_y() -> i32;
    F_Native_00b8_GetTkAntiB => native_00b8_get_tk_anti_b() -> i32;
    F_Native_00b9_SgTkAntiEnabled => native_00b9_sg_tk_anti_enabled() -> i32;
    F_Native_00ba_ClearSystemEntries => native_00ba_clear_system_entries(u32) -> i32;
    F_Native_00bb_SetMapFadeFrames => native_00bb_set_map_fade_frames(u32, u32, u32) -> i32;
    F_Native_00bc_SetMapFadeType => native_00bc_set_map_fade_type(u32, u32, u32) -> i32;
    F_Native_00bd_SkipRequestLevels => native_00bd_skip_request_levels(u32, u32, u32) -> i32;
    F_Native_00be_SetEventJumpEnable => native_00be_set_event_jump_enable(u32, u32, u32) -> i32;
    F_Native_00bf_GetEntranceAtX => native_00bf_get_entrance_at_x(u32, u32, u32) -> f32;
    F_Native_00c0_GetEntranceAtY => native_00c0_get_entrance_at_y(u32, u32, u32) -> f32;
    F_Native_00c1_GetEntranceAtZ => native_00c1_get_entrance_at_z(u32, u32, u32) -> f32;
    F_Native_00c2_GetEntranceAtYaw => native_00c2_get_entrance_at_yaw(u32, u32, u32) -> f32;
}
