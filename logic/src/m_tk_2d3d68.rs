//! Vsync and sound-sync counters, flags and waiting for the Tk layer.
use crate::prelude::*;

pub fn func_002d3d68(c: &mut Ctx) -> i32 {
    12
}

pub fn func_002d3d70(c: &mut Ctx) -> i32 {
    12
}

pub fn tk_clear_sound_sync_v_flag(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag, 0);
}

pub fn tk_set_sound_sync_v_flag(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag, 1);
}

pub fn tk_get_sound_sync_v_flag(c: &mut Ctx) -> i32 {
    c.int(g_TkSoundSyncVFlag)
}

pub fn tk_clear_sound_sync_v_flag2(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag2, 0);
}

pub fn tk_set_sound_sync_v_flag2(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag2, 1);
}

pub fn tk_get_sound_sync_v_flag2(c: &mut Ctx) -> i32 {
    c.int(g_TkSoundSyncVFlag2)
}

pub fn tk_clear_sound_sync_v_flag3(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag3, 0);
}

pub fn tk_set_sound_sync_v_flag3(c: &mut Ctx) {
    c.set_int(g_TkSoundSyncVFlag3, 1);
}

pub fn tk_get_sound_sync_v_flag3(c: &mut Ctx) -> i32 {
    c.int(g_TkSoundSyncVFlag3)
}

pub fn tk_inc_sync_v_counter(c: &mut Ctx) {
    let total = c.long(g_TkTotalSyncVCounter).wrapping_add(1);
    c.set_long(g_TkTotalSyncVCounter, total);
    let n = c.int(g_TkSyncVCounter).wrapping_add(1);
    c.set_int(g_TkSyncVCounter, n);
}

pub fn tk_get_sync_v_counter(c: &mut Ctx) -> i32 {
    c.int(g_TkSyncVCounter)
}

pub fn tk_set_sync_v_callback(c: &mut Ctx, a: i32, f: u32) {
    call::<i32>(c, F_TkSetSyncVActive, &[0i32.into()]);
    call::<i32>(c, F_TkGetThreadId, &[a.into()]);
    call::<()>(c, F_TkSetThreadFunc, &[a.into(), f.into()]);
    call::<i32>(c, F_TkSetSyncVActive, &[1i32.into()]);
}

pub fn tk_sync_vdi(c: &mut Ctx) -> i32 {
    let n = c.int(g_TkSyncVDICount).wrapping_add(1);
    c.set_int(g_TkSyncVDICount, n);
    call::<i32>(c, F_TkSetSyncVActive, &[0i32.into()])
}

pub fn tk_sync_vei(c: &mut Ctx) -> i32 {
    if c.int(g_TkSyncVDICount) > 0 {
        let n = c.int(g_TkSyncVDICount).wrapping_sub(1);
        c.set_int(g_TkSyncVDICount, n);
    } else {
        c.set_int(g_TkSyncVDICount, 0);
    }
    call::<i32>(c, F_TkSetSyncVActive, &[1i32.into()])
}

pub fn tk_sync_v(c: &mut Ctx, a: i32) -> i32 {
    let mut s1: i32 = 1;
    let mut s0: i32;
    let zero: i32 = 0;

    if a > zero {
        s1 = a;
    }
    s0 = c.int(g_TkSyncVCounter);

    while s0 < s1 {
        let sema = call::<i32>(c, F_TkGetSyncVSema, &[]);
        call::<i32>(c, F_WaitSema, &[sema.into()]);
        s0 = c.int(g_TkSyncVCounter);
    }
    s1 = s0;
    loop {
        let sema = call::<i32>(c, F_TkGetSyncVSema, &[]);
        call::<i32>(c, F_WaitSema, &[sema.into()]);
        s0 = c.int(g_TkSyncVCounter);
        if s1 != s0 {
            break;
        }
    }
    s0 = s0.wrapping_sub(1);
    let csr = c.int(g_TkGsCsrLatest);
    c.set_int(g_TkGsCsrSaved, csr);
    call::<()>(c, F_TkSyncVStub, &[]);
    tk_sync_vdi(c);
    c.set_int(g_TkSyncVCounter, 1);
    tk_sync_vei(c);
    c.set_int(g_TkLastSyncVCounter, s0);
    tk_set_sound_sync_v_flag(c);
    tk_set_sound_sync_v_flag2(c);
    tk_set_sound_sync_v_flag3(c);
    call::<()>(c, F_TkSndClearKickFlag, &[]);
    s0
}

pub fn tk_get_gs_register_csr(c: &mut Ctx) -> i32 {
    c.int(g_TkGsCsrSaved)
}

pub fn tk_get_last_sync_v_counter(c: &mut Ctx) -> i32 {
    c.int(g_TkLastSyncVCounter)
}

pub fn tk_get_total_sync_v_counter(c: &mut Ctx) -> i64 {
    c.long(g_TkTotalSyncVCounter) as i64
}

pub fn tk_init_sync_v(c: &mut Ctx) {
    c.set_int(g_TkLastSyncVCounter, 0);
    c.set_int(g_TkSyncVCounter, 0);
    c.set_long(g_TkTotalSyncVCounter, 0);
    c.set_int(g_TkSyncVActive, 0);
    c.set_int(g_TkSyncVDICount, 0);
    tk_set_sync_v_callback(c, 0, F_TkSyncVCallback);
    tk_set_sound_sync_v_flag(c);
    tk_set_sound_sync_v_flag2(c);
    tk_set_sound_sync_v_flag3(c);
}

game! {
    F_func_002D3D68 => func_002d3d68() -> i32;
    F_func_002D3D70 => func_002d3d70() -> i32;
    F_TkClearSoundSyncVFlag => tk_clear_sound_sync_v_flag();
    F_TkSetSoundSyncVFlag => tk_set_sound_sync_v_flag();
    F_TkGetSoundSyncVFlag => tk_get_sound_sync_v_flag() -> i32;
    F_TkClearSoundSyncVFlag2 => tk_clear_sound_sync_v_flag2();
    F_TkSetSoundSyncVFlag2 => tk_set_sound_sync_v_flag2();
    F_TkGetSoundSyncVFlag2 => tk_get_sound_sync_v_flag2() -> i32;
    F_TkClearSoundSyncVFlag3 => tk_clear_sound_sync_v_flag3();
    F_TkSetSoundSyncVFlag3 => tk_set_sound_sync_v_flag3();
    F_TkGetSoundSyncVFlag3 => tk_get_sound_sync_v_flag3() -> i32;
    F_TkIncSyncVCounter => tk_inc_sync_v_counter();
    F_TkGetSyncVCounter => tk_get_sync_v_counter() -> i32;
    F_TkSetSyncVCallback => tk_set_sync_v_callback(i32, u32);
    F_TkSyncVDI => tk_sync_vdi() -> i32;
    F_TkSyncVEI => tk_sync_vei() -> i32;
    F_TkSyncV => tk_sync_v(i32) -> i32;
    F_TkGetGsRegisterCSR => tk_get_gs_register_csr() -> i32;
    F_TkGetLastSyncVCounter => tk_get_last_sync_v_counter() -> i32;
    F_TkGetTotalSyncVCounter => tk_get_total_sync_v_counter() -> i64;
    F_TkInitSyncV => tk_init_sync_v();
}
