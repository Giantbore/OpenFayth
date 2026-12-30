//! Kernel-thread and semaphore helpers: busy wait, power-off thread, thread and background-thread tables, vsync handler.
use crate::prelude::*;

mod sema_param {
    pub const SIZE: u32 = 0x18;
    pub const MAX_COUNT: u32 = 0x4;
    pub const NUM_WAIT_THREADS: u32 = 0xc;
    pub const INIT_COUNT: u32 = 0x8;
    pub const OPTION: u32 = 0x14;
}

mod thread_param {
    pub const SIZE: u32 = 0x30;
    pub const ENTRY: u32 = 0x4;
    pub const STACK: u32 = 0x8;
    pub const STACK_SIZE: u32 = 0xc;
    pub const GP_REG: u32 = 0x10;
    pub const INIT_PRIORITY: u32 = 0x14;
    pub const OPTION: u32 = 0x20;
}

/// Index clamped to 0..=2.
fn w10_clamp_idx(a: i32) -> i32 {
    if a < 0 { 0 } else if a < 3 { a } else { 2 }
}

pub fn tk_busy_wait(c: &mut Ctx, n: i32) {
    for _ in 0..n {
        let v = c.int(g_TkBusyWaitCounter).wrapping_add(1);
        c.set_int(g_TkBusyWaitCounter, v);
    }
}

pub fn tk_get_busy_wait_counter(c: &mut Ctx) -> i32 {
    c.int(g_TkBusyWaitCounter)
}

pub fn tk_power_off_thread(c: &mut Ctx, arg: u32) {
    with_stack(c, 16, |c, buf| loop {
        call::<i32>(c, F_WaitSema, &[(arg as i32).into()]);
        let mask = call::<i32>(c, F_TkGetIopModLoadedMask, &[]);
        if (mask & 0x800) != 0 {
            call::<i32>(c, F_sceDevctl, &[g_TkPowerOffPfsDeviceName.into(), 0x5003i32.into(), 0u32.into(), 0i32.into(), 0u32.into(), 0i32.into()]);
        }
        while call::<i32>(c, F_sceDevctl, &[g_TkPowerOffHddDeviceName.into(), 0x4806i32.into(), 0u32.into(), 0i32.into(), 0u32.into(), 0i32.into()]) < 0 {
            tk_busy_wait(c, 0x186A0);
        }
        while call::<i32>(c, F_sceCdPowerOff, &[buf.into()]) == 0 {
            tk_busy_wait(c, 0x186A0);
        }
    })
}

pub fn tk_power_off_callback(c: &mut Ctx, sid: i32) {
    call::<i32>(c, F_iSignalSema, &[sid.into()]);
}

pub fn tk_init_power_off_thread(c: &mut Ctx) {
    with_stack(c, sema_param::SIZE, |c, sem| {
        with_stack(c, thread_param::SIZE, |c, th| {
            c.set_int(sem + sema_param::MAX_COUNT, 1);
            c.set_int(sem + sema_param::INIT_COUNT, 0);
            c.set_int(sem + sema_param::OPTION, 0);
            let sid = call::<i32>(c, F_CreateSema, &[sem.into()]);
            c.set_int(th + thread_param::STACK_SIZE, 0x1000);
            c.set_word(th + thread_param::GP_REG, g_GpValue);
            c.set_word(th + thread_param::ENTRY, F_TkPowerOffThread);
            c.set_word(th + thread_param::STACK, g_TkPowerOffThreadStack);
            c.set_int(th + thread_param::INIT_PRIORITY, 1);
            let tid = call::<i32>(c, F_CreateThread, &[th.into()]);
            call::<()>(c, F_StartThread, &[tid.into(), (sid as u32).into()]);
            let mask = call::<i32>(c, F_TkGetIopModLoadedMask, &[]);
            if (mask & 0x400) != 0 {
                call::<u32>(c, F_sceCdPOffCallback, &[F_TkPowerOffCallback.into(), sid.into()]);
            }
        })
    })
}

pub fn tk_get_thread_id(c: &mut Ctx, mode: i32) -> i32 {
    let m = w10_clamp_idx(mode);
    c.int(g_TkThreadIds + m as u32 * 4)
}

pub fn tk_set_thread_func(c: &mut Ctx, mode: i32, v: u32) {
    if mode < 3 {
        let m = w10_clamp_idx(mode);
        c.set_word(g_TkThreadFuncs + m as u32 * 4, v);
    }
}

pub fn tk_get_thread_func(c: &mut Ctx, mode: i32) -> u32 {
    let m = w10_clamp_idx(mode);
    c.word(g_TkThreadFuncs + m as u32 * 4)
}

pub fn tk_signal_thread_sema(c: &mut Ctx, i: i32) {
    let sema = c.int(g_TkThreadSemas + (i as u32).wrapping_mul(4));
    call::<i32>(c, F_iSignalSema, &[sema.into()]);
}

pub fn tk_signal_sema_bg_thread(c: &mut Ctx) {
    let sema = c.int(g_TkBGThreadSemas);
    call::<i32>(c, F_SignalSema, &[sema.into()]);
}

pub fn tk_regist_bg_thread_func(c: &mut Ctx, f: u32) -> u32 {
    let old = c.word(g_TkBgThreadFuncs);
    c.set_word(g_TkBgThreadFuncs, f);
    old
}

pub fn tk_wait_sema_bg_thread(c: &mut Ctx) {
    let sema = c.int(g_TkBGThreadSemas);
    call::<i32>(c, F_WaitSema, &[sema.into()]);
}

pub fn tk_i_signal_sync_v_sema(c: &mut Ctx) {
    let sema = c.int(g_TkSyncVSema);
    call::<i32>(c, F_iSignalSema, &[sema.into()]);
}

pub fn tk_signal_sync_v_sema_if_waiting(c: &mut Ctx) {
    with_stack(c, sema_param::SIZE, |c, st| {
        let sema = c.int(g_TkSyncVSema);
        call::<i32>(c, F_ReferSemaStatus, &[sema.into(), st.into()]);
        if c.int(st + sema_param::NUM_WAIT_THREADS) != 0 {
            let sema = c.int(g_TkSyncVSema);
            call::<i32>(c, F_SignalSema, &[sema.into()]);
        }
    })
}

pub fn tk_get_sync_v_sema(c: &mut Ctx) -> i32 {
    c.int(g_TkSyncVSema)
}

pub fn tk_thread_entry(c: &mut Ctx, p: u32) {
    loop {
        let _tid = call::<i32>(c, F_GetThreadId, &[]);
        let sema = c.int(g_TkThreadSemas + c.word(p + thread_param::OPTION).wrapping_mul(4));
        call::<i32>(c, F_WaitSema, &[sema.into()]);
        let func = c.word(g_TkThreadFuncs + c.word(p + thread_param::OPTION).wrapping_mul(4));
        if func != 0 {
            call::<()>(c, func, &[]);
        }
    }
}

pub fn tk_set_vsync_handler(c: &mut Ctx, handler: u32) {
    if c.int(g_TkVsyncHandlerId) != -1 {
        call::<i32>(c, F_DisableIntc, &[2i32.into()]);
        let id = c.int(g_TkVsyncHandlerId);
        call::<()>(c, F_RemoveIntcHandler, &[2i32.into(), id.into()]);
        c.set_int(g_TkVsyncHandlerId, -1);
    }
    if handler != 0 && c.int(g_TkVsyncHandlerId) == -1 {
        let id = call::<i32>(c, F_AddIntcHandler, &[2i32.into(), handler.into(), (-1i32).into()]);
        c.set_int(g_TkVsyncHandlerId, id);
        call::<i32>(c, F_EnableIntc, &[2i32.into()]);
    }
}

pub fn tk_set_default_vsync_handler(c: &mut Ctx) {
    tk_set_vsync_handler(c, F_VsyncHandler);
}

pub fn tk_clear_vsync_handler(c: &mut Ctx) {
    tk_set_vsync_handler(c, 0);
}

pub fn tk_get_thread_status(c: &mut Ctx) -> i32 {
    with_stack(c, thread_param::SIZE, |c, st| {
        let tid = call::<i32>(c, F_GetThreadId, &[]);
        call::<i32>(c, F_ReferThreadStatus, &[tid.into(), st.into()])
    })
}

pub fn tk_bg_thread_entry(c: &mut Ctx, p: u32) {
    loop {
        let sema = c.int(g_TkBGThreadSemas + c.word(p + thread_param::OPTION).wrapping_mul(4));
        call::<i32>(c, F_WaitSema, &[sema.into()]);
        let func = c.word(g_TkBgThreadFuncs + c.word(p + thread_param::OPTION).wrapping_mul(4));
        if func != 0 {
            call::<()>(c, func, &[]);
        }
    }
}

pub fn tk_init_bg_thread(c: &mut Ctx) {
    for i in 0..1i32 {
        let k = i as u32;
        let sem = g_TkBGThreadSemaParams + k * sema_param::SIZE;
        c.set_int(sem + sema_param::INIT_COUNT, 0);
        c.set_int(sem + sema_param::MAX_COUNT, 0x10000);
        c.set_int(sem + sema_param::OPTION, i);
        let sema = call::<i32>(c, F_CreateSema, &[sem.into()]);
        c.set_int(g_TkBGThreadSemas + k * 4, sema);
        let th = g_TkBGThreadParams + k * thread_param::SIZE;
        c.set_word(th + thread_param::ENTRY, F_TkBGThreadEntry);
        c.set_word(th + thread_param::STACK, g_TkBGThreadStack + k * 0x1000);
        c.set_int(th + thread_param::STACK_SIZE, 0x1000);
        c.set_word(th + thread_param::GP_REG, g_GpValue);
        c.set_int(th + thread_param::INIT_PRIORITY, 0x21);
        c.set_int(th + thread_param::OPTION, i);
        let tid = call::<i32>(c, F_CreateThread, &[th.into()]);
        c.set_int(g_TkBgThreadIds + k * 4, tid);
        call::<()>(c, F_StartThread, &[tid.into(), th.into()]);
    }
}

pub fn tk_init_sync_v_sema(c: &mut Ctx) {
    c.set_int(g_TkSyncVSemaParam + sema_param::MAX_COUNT, 0x10000);
    c.set_int(g_TkSyncVSemaParam + sema_param::INIT_COUNT, 0);
    c.set_int(g_TkSyncVSemaParam + sema_param::OPTION, 0);
    let sema = call::<i32>(c, F_CreateSema, &[g_TkSyncVSemaParam.into()]);
    c.set_int(g_TkSyncVSema, sema);
}

pub fn tk_init_threads(c: &mut Ctx) {
    call::<i32>(c, F_TkSyncVDI, &[]);
    c.set_int(g_TkVsyncHandlerId, -1);
    let mut j: i32 = 0;
    while j >= 0 {
        c.set_word(g_TkBgThreadFuncs + j as u32 * 4, 0);
        j -= 1;
    }
    tk_init_power_off_thread(c);
    for i in 0..3i32 {
        let k = i as u32;
        let sem = g_TkThreadSemaParams + k * sema_param::SIZE;
        c.set_int(sem + sema_param::INIT_COUNT, 0);
        c.set_int(sem + sema_param::MAX_COUNT, 0x10000);
        c.set_int(sem + sema_param::OPTION, i);
        let sema = call::<i32>(c, F_CreateSema, &[sem.into()]);
        c.set_int(g_TkThreadSemas + k * 4, sema);
        let th = g_TkThreadParams + k * thread_param::SIZE;
        c.set_word(th + thread_param::ENTRY, F_TkThreadEntry);
        c.set_word(th + thread_param::STACK, g_TkThreadStacks + k * 0x1000);
        c.set_int(th + thread_param::STACK_SIZE, 0x1000);
        c.set_word(th + thread_param::GP_REG, g_GpValue);
        c.set_int(th + thread_param::INIT_PRIORITY, 0x1F);
        c.set_int(th + thread_param::OPTION, i);
        let tid = call::<i32>(c, F_CreateThread, &[th.into()]);
        c.set_int(g_TkThreadIds + k * 4, tid);
        call::<()>(c, F_StartThread, &[tid.into(), th.into()]);
    }
    tk_init_bg_thread(c);
    tk_init_sync_v_sema(c);
    call::<i32>(c, F_TkSyncVEI, &[]);
    tk_set_vsync_handler(c, F_VsyncHandler);
}

pub fn tk_term_threads(c: &mut Ctx) {
    call::<i32>(c, F_TkSyncVDI, &[]);
    for i in 0..3i32 {
        let tid = tk_get_thread_id(c, i);
        call::<()>(c, F_TerminateThread, &[tid.into()]);
        call::<()>(c, F_DeleteThread, &[tid.into()]);
        let sema = c.int(g_TkThreadSemas + i as u32 * 4);
        call::<i32>(c, F_DeleteSema, &[sema.into()]);
    }
    let sema = c.int(g_TkSyncVSema);
    call::<i32>(c, F_DeleteSema, &[sema.into()]);
    for j in 0..1i32 {
        let sema = c.int(g_TkBGThreadSemas + j as u32 * 4);
        call::<i32>(c, F_DeleteSema, &[sema.into()]);
        let tid = c.int(g_TkBgThreadIds + j as u32 * 4);
        call::<()>(c, F_TerminateThread, &[tid.into()]);
        call::<()>(c, F_DeleteThread, &[tid.into()]);
    }
    call::<i32>(c, F_TkSyncVEI, &[]);
    tk_set_vsync_handler(c, 0);
}

game! {
    F_TkBusyWait => tk_busy_wait(i32);
    F_TkGetBusyWaitCounter => tk_get_busy_wait_counter() -> i32;
    F_TkPowerOffThread => tk_power_off_thread(u32);
    F_TkPowerOffCallback => tk_power_off_callback(i32);
    F_TkInitPowerOffThread => tk_init_power_off_thread();
    F_TkGetThreadId => tk_get_thread_id(i32) -> i32;
    F_TkSetThreadFunc => tk_set_thread_func(i32, u32);
    F_TkGetThreadFunc => tk_get_thread_func(i32) -> u32;
    F_TkSignalThreadSema => tk_signal_thread_sema(i32);
    F_TkSignalSemaBGThread => tk_signal_sema_bg_thread();
    F_TkRegistBGThreadFunc => tk_regist_bg_thread_func(u32) -> u32;
    F_TkWaitSemaBGThread => tk_wait_sema_bg_thread();
    F_TkISignalSyncVSema => tk_i_signal_sync_v_sema();
    F_TkSignalSyncVSemaIfWaiting => tk_signal_sync_v_sema_if_waiting();
    F_TkGetSyncVSema => tk_get_sync_v_sema() -> i32;
    F_TkThreadEntry => tk_thread_entry(u32);
    F_TkSetVsyncHandler => tk_set_vsync_handler(u32);
    F_TkSetDefaultVsyncHandler => tk_set_default_vsync_handler();
    F_TkClearVsyncHandler => tk_clear_vsync_handler();
    F_TkGetThreadStatus => tk_get_thread_status() -> i32;
    F_TkBGThreadEntry => tk_bg_thread_entry(u32);
    F_TkInitBGThread => tk_init_bg_thread();
    F_TkInitSyncVSema => tk_init_sync_v_sema();
    F_TkInitThreads => tk_init_threads();
    F_TkTermThreads => tk_term_threads();
}
