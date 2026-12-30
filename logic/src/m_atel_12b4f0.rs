//! Field-script opcode handlers: message windows, macro commands, splines and worker positions.
use crate::prelude::*;

mod actor {
    pub const HDR: u32 = 0x00;
}

mod actor_hdr {
    pub const TYPE: u32 = 0x00;
}

mod actor_state {
    pub const X: u32 = 0x00;
    pub const Y: u32 = 0x04;
    pub const Z: u32 = 0x08;
    pub const TARGET_ACTOR: u32 = 0x28;
}

mod mes_win {
    pub const COL_W: u32 = 0x10;
    pub const STATUS: u32 = 0x14;
}

fn pop(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call::<i32>(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn push(c: &mut Ctx, a: u32, ctx: u32, v: u32) {
    call::<()>(c, F_AtelPushStackInteger, &[a.into(), ctx.into(), v.into()]);
}

fn get_mes_win_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetMesWinWork, &[id.into()])
}

fn get_basic_work(c: &mut Ctx, id: i32) -> u32 {
    call::<u32>(c, F_AtelGetBasicWork, &[id.into()])
}

fn get_pos_work_adrs(c: &mut Ctx, a: u32) -> u32 {
    call::<u32>(c, F_AtelGetPosWorkAdrs, &[a.into()])
}

fn get_real_var_adrs(c: &mut Ctx, a: u32, operand: i32) -> u32 {
    call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (operand as u32).into()])
}

fn set_pos_3d(c: &mut Ctx, a: u32, x: f32, y: f32, z: f32) {
    call::<()>(c, F_AtelSetPos3d, &[a.into(), 0i32.into(), x.into(), y.into(), z.into()]);
}

fn set_pos_on_spline(c: &mut Ctx, a: u32, ctx: u32, calc: u32) -> i32 {
    // `v` sits where the original has it (0x50 below the entry), for the case where the spline writes nothing.
    with_stack(c, 0x40, |c, v| {
        let f = pop(c, a, ctx) as f32;
        let operand = pop(c, a, ctx);
        let path = get_real_var_adrs(c, a, operand);
        call::<()>(c, calc, &[v.into(), path.into(), f.into()]);
        let (x, y, z) = (c.float(v), c.float(v + 4), c.float(v + 8));
        set_pos_3d(c, a, x, y, z);
    });
    1
}

pub fn native_0097_msg_get_state(c: &mut Ctx, a: u32, _unused: i32, ctx: u32) -> u16 {
    let id = pop(c, a, ctx);
    let w = get_mes_win_work(c, id);
    c.u16(w + mes_win::STATUS)
}

pub fn native_0098_var_set_cur_level(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let f = pop(c, a, ctx) as f32;
    let operand = pop(c, a, ctx);
    let spline = get_real_var_adrs(c, a, operand);
    call::<()>(c, F_AtelSetCurMoveSpline, &[a.into(), spline.into()]);
    call::<()>(c, F_AtelSetCurMoveDuration, &[a.into(), f.into()]);
    call::<()>(c, F_AtelSetCurMoveProgress, &[a.into(), 0.0f32.into()]);
    1
}

pub fn native_0099_set_pos_on_spline(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    set_pos_on_spline(c, a, ctx, F_Atel_CalcSpline)
}

pub fn native_009c_set_pos_on_spline3(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    set_pos_on_spline(c, a, ctx, F_Atel_CalcSpline3)
}

pub fn native_009a_set_target_actor(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop(c, a, ctx);
    let st = get_pos_work_adrs(c, a);
    let hdr = c.word(a + actor::HDR);
    let t = c.u8(hdr + actor_hdr::TYPE) as i32;
    if t < 7 {
        if t >= 5 {
            c.set_u16(st + actor_state::TARGET_ACTOR, v as u16);
        }
    }
    v
}

pub fn native_009e_msg_set_value(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let number = pop(c, a, ctx);
    let base_type = pop(c, a, ctx);
    let b = pop(c, a, ctx);
    let v = pop(c, a, ctx);
    call::<()>(c, F_TOSetMacroCommandBaseType, &[v.into(), b.into(), base_type.into()]);
    call::<()>(c, F_TOSetMacroCommandNumber, &[v.into(), b.into(), number.into()]);
    v
}

pub fn native_00a0_msg_set_macro_type(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let base_type = pop(c, a, ctx);
    let b = pop(c, a, ctx);
    let v = pop(c, a, ctx);
    call::<()>(c, F_TOSetMacroCommandBaseType, &[v.into(), b.into(), base_type.into()]);
    v
}

pub fn native_009f_msg_set_macro_value(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let number = pop(c, a, ctx);
    let b = pop(c, a, ctx);
    let v = pop(c, a, ctx);
    call::<()>(c, F_TOSetMacroCommandNumber, &[v.into(), b.into(), number.into()]);
    v
}

pub fn native_00a1_msg_win_set_color(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop(c, a, ctx);
    let id = pop(c, a, ctx);
    let w = get_mes_win_work(c, id);
    c.set_int(w + mes_win::COL_W, v);
    v
}

pub fn native_00a2_msg_win_set_color_bytes(c: &mut Ctx, a: u32, op: u32, ctx: u32) -> i32 {
    let p0 = pop(c, a, ctx);
    let p1 = pop(c, a, ctx) & 0xFF;
    let p2 = pop(c, a, ctx) & 0xFF;
    let p3 = pop(c, a, ctx) & 0xFF;
    let rgba = ((p0 as u32) << 24) | ((p3 as u32) << 16) | ((p2 as u32) << 8) | (p1 as u32);
    push(c, a, ctx, rgba);
    native_00a1_msg_win_set_color(c, a, op, ctx)
}

pub fn native_00a4_worker_distance(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = pop(c, a, ctx);
    let owner = pop(c, a, ctx);
    let o = get_basic_work(c, owner);
    let p = get_basic_work(c, id);
    let s = get_pos_work_adrs(c, o);
    let t = get_pos_work_adrs(c, p);
    let dx = fsub(c.float(s + actor_state::X), c.float(t + actor_state::X));
    let dy = fsub(c.float(s + actor_state::Y), c.float(t + actor_state::Y));
    let dz = fsub(c.float(s + actor_state::Z), c.float(t + actor_state::Z));
    let sum = fadd(fadd(fmul(dx, dx), fmul(dy, dy)), fmul(dz, dz));
    call::<f32>(c, F_sqrtf, &[sum.into()])
}

pub fn native_00a5_worker_distance_xz(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let id = pop(c, a, ctx);
    let owner = pop(c, a, ctx);
    let o = get_basic_work(c, owner);
    let p = get_basic_work(c, id);
    let s = get_pos_work_adrs(c, o);
    let t = get_pos_work_adrs(c, p);
    let dx = fsub(c.float(s + actor_state::X), c.float(t + actor_state::X));
    let dz = fsub(c.float(s + actor_state::Z), c.float(t + actor_state::Z));
    let sum = fadd(fmul(dx, dx), fmul(dz, dz));
    call::<f32>(c, F_sqrtf, &[sum.into()])
}

pub fn native_00a3_get_worker_pos(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop(c, a, ctx);
    let q = pop(c, a, ctx);
    let r = pop(c, a, ctx);
    let v = pop(c, a, ctx);
    let r = get_real_var_adrs(c, a, r);
    let q = get_real_var_adrs(c, a, q);
    let pz = get_real_var_adrs(c, a, p);
    call::<()>(c, F_Script_GetWorkerPos, &[v.into(), r.into(), q.into(), pz.into()]);
    0
}

game! {
    F_Native_0097_MsgGetState => native_0097_msg_get_state(u32, i32, u32) -> u16;
    F_Native_0098_VarSetCurLevel => native_0098_var_set_cur_level(u32, u32, u32) -> i32;
    F_Native_0099_SetPosOnSpline => native_0099_set_pos_on_spline(u32, u32, u32) -> i32;
    F_Native_009c_SetPosOnSpline3 => native_009c_set_pos_on_spline3(u32, u32, u32) -> i32;
    F_Native_009a_SetTargetActor => native_009a_set_target_actor(u32, u32, u32) -> i32;
    F_Native_009e_MsgSetValue => native_009e_msg_set_value(u32, u32, u32) -> i32;
    F_Native_00a0_MsgSetMacroType => native_00a0_msg_set_macro_type(u32, u32, u32) -> i32;
    F_Native_009f_MsgSetMacroValue => native_009f_msg_set_macro_value(u32, u32, u32) -> i32;
    F_Native_00a1_MsgWinSetColor => native_00a1_msg_win_set_color(u32, u32, u32) -> i32;
    F_Native_00a2_MsgWinSetColorBytes => native_00a2_msg_win_set_color_bytes(u32, u32, u32) -> i32;
    F_Native_00a4_WorkerDistance => native_00a4_worker_distance(u32, u32, u32) -> f32;
    F_Native_00a5_WorkerDistanceXZ => native_00a5_worker_distance_xz(u32, u32, u32) -> f32;
    F_Native_00a3_GetWorkerPos => native_00a3_get_worker_pos(u32, u32, u32) -> i32;
}
