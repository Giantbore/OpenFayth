//! ATEL script native commands c042 to c05d: sound, sync handles, save event record, memory, CD reads, debug strings, language.
use crate::prelude::*;

mod actor {
    pub const ID: u32 = 0x2e;
}

mod save_file {
    pub const BODY: u32 = 0x40;
}

mod save_data {
    /// sizeof(SaveData): the checksum (0x64b4) ends the structure, 4 bytes.
    pub const SIZE: u32 = 0x64b8;
}

fn pop_int(c: &mut Ctx, a: u32, ctx: u32) -> i32 {
    call(c, F_AtelPopStackInteger, &[a.into(), ctx.into()])
}

fn pop_float(c: &mut Ctx, a: u32, ctx: u32) -> f32 {
    call(c, F_AtelPopStackFloat, &[a.into(), ctx.into()])
}

/// REC124828_BASE() + off: the byte address in the save event record.
fn save_event_addr(c: &mut Ctx, off: i32) -> u32 {
    let base: u32 = call(c, F_TkGetSaveEventAddress, &[]);
    base.wrapping_add(off as u32)
}

pub fn native_c042_get_sound_type(c: &mut Ctx) -> i32 {
    let t: u8 = call(c, F_SndGetSoundType, &[]);
    t as i32
}

pub fn native_c043_sep_clear_all(c: &mut Ctx) -> i32 {
    call::<()>(c, F_SndSepClearAll, &[]);
    1
}

pub fn native_c044_restart_sync_h(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_TkFlushSyncH, &[v.into()]);
    0
}

pub fn native_c045_get_sync_h(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<i32>(c, F_TkGetSyncH, &[v.into()])
}

pub fn native_c046_drop_arg(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_TkRestartSyncH, &[v.into()]);
    0
}

pub fn native_c047_save_event_get_float(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.float(addr)
}

pub fn native_c049_save_event_get_u32(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.int(addr)
}

pub fn native_c04b_save_event_get_i16(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.i16(addr) as i32
}

pub fn native_c04d_save_event_get_i8(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.i8(addr) as i32
}

pub fn native_c048_save_event_set_float(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> f32 {
    let f = pop_float(c, a, ctx);
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.set_float(addr, f);
    f
}

pub fn native_c04a_save_event_set_u32(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = ftoi(pop_float(c, a, ctx));
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.set_int(addr, v);
    v
}

pub fn native_c04c_save_event_set_u16(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = ftoi(pop_float(c, a, ctx));
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.set_u16(addr, v as u16);
    v
}

pub fn native_c04e_save_event_set_u8(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = ftoi(pop_float(c, a, ctx));
    let off = pop_int(c, a, ctx);
    let addr = save_event_addr(c, off);
    c.set_u8(addr, v as u8);
    v
}

pub fn native_c04f_always_true(_c: &mut Ctx) -> i32 {
    1
}

pub fn native_c050_movie_stop(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_MovieIsActive, &[]) != 0 {
        call::<()>(c, F_MovieStopAndRelease, &[]);
    }
    1
}

pub fn native_c051_set_tgs(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let on = (pop_int(c, a, ctx) != 0) as i32;
    call::<()>(c, F_TkSetTGS, &[(on as u8).into()]);
    on
}

pub fn native_c052_get_tgs(c: &mut Ctx) -> i32 {
    let t: u8 = call(c, F_TkGetTGS, &[]);
    t as i32
}

pub fn native_c053_drop_four(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    for _ in 0..4 {
        pop_int(c, a, ctx);
    }
    0
}

pub fn native_c054_mem_alloc(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let size = pop_int(c, a, ctx);
    call::<u32>(c, F_TkMalloc, &[size.into()]) as i32
}

pub fn native_c055_mem_free(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let p = pop_int(c, a, ctx);
    call::<()>(c, F_TkFree, &[(p as u32).into()]);
    1
}

pub fn native_c057_copy_to_save_ram(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let src = pop_int(c, a, ctx) as u32;
    call::<i32>(c, F_printf, &[g_AtelMsgCopyToSaveRam.into()]);
    let body = src.wrapping_add(save_file::BODY);
    for i in 0..save_data::SIZE {
        let b = c.u8(body.wrapping_add(i));
        c.set_u8(g_SaveData.wrapping_add(i), b);
    }
    call::<()>(c, F_abmap_copy_to_save_ram_hook_stub, &[]);
    1
}

pub fn native_c056_cd_read(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    let z = pop_int(c, a, ctx);
    call::<i32>(c, F_printf, &[g_AtelCdReadDebugFmt.into(), z.into(), y.into(), x.into()]);
    call::<()>(c, F_TkCdRead, &[z.into(), y.into(), (x as u32).into()]);
    1
}

pub fn native_c058_get_var_address(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<u32>(c, F_AtelGetRealVarAdrs, &[a.into(), (v as u32).into()]) as i32
}

pub fn native_c059_set_cmd_menu_panel(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let mut x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    if x != 0 {
        x = 1;
    }
    let r = call::<i32>(c, F_MsGetSaveCommandMenuPanel, &[y.into()]);
    call::<i32>(c, F_MsSetSaveCommandMenuPanel, &[y.into(), x.into()]);
    r
}

pub fn native_c05a_snd_kick_event(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let x = pop_int(c, a, ctx);
    let y = pop_int(c, a, ctx);
    call::<()>(c, F_SndKickFoot, &[0xFF_i32.into(), y.into(), 0_i32.into(), x.into()]);
    1
}

pub fn native_c05b_debug_ps2_string(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    with_stack(c, 32, |c, buf| {
        let id = c.u16(a.wrapping_add(actor::ID));
        call::<i32>(c, F_sprintf, &[buf.into(), g_AtelDebugPs2DecFmt.into(), id.into(), v.into()]);
        call::<()>(c, F_AtelPs2DebugString2, &[buf.into()]);
    });
    v
}

pub fn native_c05c_debug_ps2_string(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    with_stack(c, 32, |c, buf| {
        let id = c.u16(a.wrapping_add(actor::ID));
        call::<i32>(c, F_sprintf, &[buf.into(), g_AtelDebugPs2HexFmt.into(), id.into(), v.into()]);
        call::<()>(c, F_AtelPs2DebugString2, &[buf.into()]);
    });
    v
}

pub fn native_c05d_set_lang(c: &mut Ctx, a: u32, _op: u32, ctx: u32) -> i32 {
    let v = pop_int(c, a, ctx);
    call::<()>(c, F_FFXSetLang, &[v.into()]);
    v
}

game! {
    F_Native_c042_GetSoundType => native_c042_get_sound_type() -> i32;
    F_Native_c043_SepClearAll => native_c043_sep_clear_all() -> i32;
    F_Native_c044_RestartSyncH => native_c044_restart_sync_h(u32, u32, u32) -> i32;
    F_Native_c045_GetSyncH => native_c045_get_sync_h(u32, u32, u32) -> i32;
    F_Native_c046_DropArg => native_c046_drop_arg(u32, u32, u32) -> i32;
    F_Native_c047_SaveEventGetFloat => native_c047_save_event_get_float(u32, u32, u32) -> f32;
    F_Native_c049_SaveEventGetU32 => native_c049_save_event_get_u32(u32, u32, u32) -> i32;
    F_Native_c04b_SaveEventGetI16 => native_c04b_save_event_get_i16(u32, u32, u32) -> i32;
    F_Native_c04d_SaveEventGetI8 => native_c04d_save_event_get_i8(u32, u32, u32) -> i32;
    F_Native_c048_SaveEventSetFloat => native_c048_save_event_set_float(u32, u32, u32) -> f32;
    F_Native_c04a_SaveEventSetU32 => native_c04a_save_event_set_u32(u32, u32, u32) -> i32;
    F_Native_c04c_SaveEventSetU16 => native_c04c_save_event_set_u16(u32, u32, u32) -> i32;
    F_Native_c04e_SaveEventSetU8 => native_c04e_save_event_set_u8(u32, u32, u32) -> i32;
    F_Native_c04f_AlwaysTrue => native_c04f_always_true() -> i32;
    F_Native_c050_MovieStop => native_c050_movie_stop() -> i32;
    F_Native_c051_SetTgs => native_c051_set_tgs(u32, u32, u32) -> i32;
    F_Native_c052_GetTGS => native_c052_get_tgs() -> i32;
    F_Native_c053_DropFour => native_c053_drop_four(u32, u32, u32) -> i32;
    F_Native_c054_MemAlloc => native_c054_mem_alloc(u32, u32, u32) -> i32;
    F_Native_c055_MemFree => native_c055_mem_free(u32, u32, u32) -> i32;
    F_Native_c057_CopyToSaveRam => native_c057_copy_to_save_ram(u32, u32, u32) -> i32;
    F_Native_c056_CdRead => native_c056_cd_read(u32, u32, u32) -> i32;
    F_Native_c058_GetVarAddress => native_c058_get_var_address(u32, u32, u32) -> i32;
    F_Native_c059_SetCmdMenuPanel => native_c059_set_cmd_menu_panel(u32, u32, u32) -> i32;
    F_Native_c05a_SndKickEvent => native_c05a_snd_kick_event(u32, u32, u32) -> i32;
    F_Native_c05b_DebugPs2String => native_c05b_debug_ps2_string(u32, u32, u32) -> i32;
    F_Native_c05c_DebugPs2String => native_c05c_debug_ps2_string(u32, u32, u32) -> i32;
    F_Native_c05d_SetLang => native_c05d_set_lang(u32, u32, u32) -> i32;
}
