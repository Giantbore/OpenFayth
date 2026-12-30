//! Memory card (McSave) access: wrappers around the sceMc* calls, the sync loop, the execution port and the debug lock.
use crate::prelude::*;

pub fn tk_mc_set_debug_lock(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMcDebugLock, v);
}

pub fn tk_mc_get_debug_lock(c: &mut Ctx) -> i32 {
    c.int(g_TkMcDebugLock)
}

pub fn tk_mc_set_load_file_pos(c: &mut Ctx, i: i32, v: i32) {
    c.set_int(g_TkMcLoadFilePos.wrapping_add((i as u32).wrapping_mul(4)), v);
}

pub fn tk_mc_get_load_file_pos(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_TkMcLoadFilePos.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn tk_mc_sync(c: &mut Ctx, mode: i32, command: u32, result: u32) -> i32 {
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 1;
    }
    with_stack(c, 8, |c, p| {
        let r = call::<i32>(c, F_sceMcSync, &[mode.into(), p.into(), p.wrapping_add(4).into()]);
        let (v0, v1) = (c.int(p), c.int(p.wrapping_add(4)));
        if r == 1 && v0 == 1 && v1 < 0 {
            let last = c.int(g_TkMcLastPort);
            if tk_mc_get_load_file_pos(c, last) >= 0 {
                tk_mc_set_load_file_pos(c, last, -1);
            }
        }
        if command != 0 {
            c.set_int(command, v0);
        }
        if result != 0 {
            c.set_int(result, v1);
        }
        r
    })
}

pub fn menu_save_mc_sync(c: &mut Ctx, mode: i32, command: u32, result: u32) -> i32 {
    if mode == 0 {
        loop {
            let r = tk_mc_sync(c, 1, command, result);
            call::<()>(c, F_TkBusyWait, &[1000000i32.into()]);
            if r != 0 {
                return r;
            }
        }
    }
    tk_mc_sync(c, mode, command, result)
}

pub fn tk_mc_set_file_info(c: &mut Ctx, name: u32, info: u32, flags: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcSetFileInfo, &[port.into(), 0i32.into(), name.into(), info.into(), flags.into()])
}

pub fn tk_mc_seek(c: &mut Ctx, a: i32, b: i32, d: i32) -> i32 {
    // The game tests the whole result register, not only its u8.
    if call::<u64>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcSeek, &[a.into(), b.into(), d.into()])
}

pub fn tk_mc_rename(c: &mut Ctx, path: u32, new_name: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcRename, &[port.into(), 0i32.into(), path.into(), new_name.into()])
}

pub fn menu_save_mc_write(c: &mut Ctx, fd: i32, buffer: u32, size: i32) -> i32 {
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcWrite, &[fd.into(), buffer.into(), size.into()])
}

pub fn tk_mc_read(c: &mut Ctx, fd: i32, buffer: u32, size: i32) -> i32 {
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcRead, &[fd.into(), buffer.into(), size.into()])
}

pub fn tk_mc_open(c: &mut Ctx, path: u32, flags: i32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcOpen, &[port.into(), 0i32.into(), path.into(), flags.into()])
}

pub fn tk_mc_mkdir(c: &mut Ctx, path: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcMkdir, &[port.into(), 0i32.into(), path.into()])
}

pub fn tk_mc_get_ent_space(c: &mut Ctx, path: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcGetEntSpace, &[port.into(), 0i32.into(), path.into()])
}

pub fn tk_mc_get_dir(c: &mut Ctx, name: u32, flags: i32, maxent: i32, table: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcGetDir, &[port.into(), 0i32.into(), name.into(), flags.into(), maxent.into(), table.into()])
}

pub fn tk_mc_format(c: &mut Ctx) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcFormat, &[port.into(), 0i32.into()])
}

pub fn tk_mc_flush(c: &mut Ctx, a: i32) -> i32 {
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcFlush, &[a.into()])
}

pub fn tk_mc_delete(c: &mut Ctx, path: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcDelete, &[port.into(), 0i32.into(), path.into()])
}

pub fn tk_mc_close(c: &mut Ctx, a: i32) -> i32 {
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcClose, &[a.into()])
}

pub fn tk_mc_chdir(c: &mut Ctx, path: u32) -> i32 {
    let exec = c.int(g_TkMcExecPort);
    c.set_int(g_TkMcLastPort, exec);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    let port = c.int(g_TkMcExecPort);
    call::<i32>(c, F_sceMcChdir, &[port.into(), 0i32.into(), path.into(), 0u32.into()])
}

pub fn tk_mc_set_exec_port(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMcExecPort, v);
}

pub fn tk_mc_get_exec_port(c: &mut Ctx) -> i32 {
    c.int(g_TkMcExecPort)
}

pub fn tk_mc_get_info(c: &mut Ctx, port: i32, type_: u32, free: u32, format: u32) -> i32 {
    c.set_int(g_TkMcLastPort, port);
    if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
        return 0;
    }
    call::<i32>(c, F_sceMcGetInfo, &[port.into(), 0i32.into(), type_.into(), free.into(), format.into()])
}

pub fn tk_mc_get_info_port_sel(c: &mut Ctx) {
    let port = c.int(g_TkMcPortSel);
    c.set_int(g_TkMcLastPort, port);
    if call::<u8>(c, F_TkGetTGS, &[]) == 0 {
        // The type output goes to g_TkMcPortSel itself, as in the C source.
        let sel = c.int(g_TkMcPortSel);
        tk_mc_get_info(c, sel, g_TkMcPortSel, 0, 0);
    }
}

pub fn tk_mc_reset_ports(c: &mut Ctx) {
    tk_mc_set_exec_port(c, 0);
    c.set_int(g_TkMcPortSel, 0);
    tk_mc_set_debug_lock(c, 0);
}

pub fn tk_init_mc(c: &mut Ctx) {
    if call::<u8>(c, F_TkGetTGS, &[]) == 0 {
        call::<i32>(c, F_sceMcInit, &[]);
        tk_mc_reset_ports(c);
        call::<i32>(c, F_printf, &[g_TkInitMcDoneMsg.into()]);
    }
}

game! {
    F_TkMcSetDebugLock => tk_mc_set_debug_lock(i32);
    F_TkMcGetDebugLock => tk_mc_get_debug_lock() -> i32;
    F_TkMcSetLoadFilePos => tk_mc_set_load_file_pos(i32, i32);
    F_TkMcGetLoadFilePos => tk_mc_get_load_file_pos(i32) -> i32;
    F_TkMcSync => tk_mc_sync(i32, u32, u32) -> i32;
    F_MenuSave_McSync => menu_save_mc_sync(i32, u32, u32) -> i32;
    F_TkMcSetFileInfo => tk_mc_set_file_info(u32, u32, u32) -> i32;
    F_TkMcSeek => tk_mc_seek(i32, i32, i32) -> i32;
    F_TkMcRename => tk_mc_rename(u32, u32) -> i32;
    F_MenuSave_McWrite => menu_save_mc_write(i32, u32, i32) -> i32;
    F_TkMcRead => tk_mc_read(i32, u32, i32) -> i32;
    F_TkMcOpen => tk_mc_open(u32, i32) -> i32;
    F_TkMcMkdir => tk_mc_mkdir(u32) -> i32;
    F_TkMcGetEntSpace => tk_mc_get_ent_space(u32) -> i32;
    F_TkMcGetDir => tk_mc_get_dir(u32, i32, i32, u32) -> i32;
    F_TkMcFormat => tk_mc_format() -> i32;
    F_TkMcFlush => tk_mc_flush(i32) -> i32;
    F_TkMcDelete => tk_mc_delete(u32) -> i32;
    F_TkMcClose => tk_mc_close(i32) -> i32;
    F_TkMcChdir => tk_mc_chdir(u32) -> i32;
    F_TkMcSetExecPort => tk_mc_set_exec_port(i32);
    F_TkMcGetExecPort => tk_mc_get_exec_port() -> i32;
    F_TkMcGetInfo => tk_mc_get_info(i32, u32, u32, u32) -> i32;
    F_TkMcGetInfoPortSel => tk_mc_get_info_port_sel();
    F_TkMcResetPorts => tk_mc_reset_ports();
    F_TkInitMc => tk_init_mc();
}
