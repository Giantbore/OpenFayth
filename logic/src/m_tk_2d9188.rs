//! Tk helpers: memory-card path building, HDD enable flag, IOP module copy and loading at boot.
use crate::prelude::*;

/// IOP module entry, 16 bytes: six signed flag bytes, pad, then two 32-bit pointers.
mod iop_mod {
    pub const B0: u32 = 0;
    pub const B2: u32 = 2;
    pub const B3: u32 = 3;
    pub const B4: u32 = 4;
    pub const B5: u32 = 5;
    pub const NAME: u32 = 8;
    pub const ARG: u32 = 12;
    pub const SIZE: u32 = 16;
}

pub fn func_002d9188(_c: &mut Ctx) {}

pub fn tk_debug_tag_print_nop(_c: &mut Ctx, _unused_fmt: u32, _unused_name: u32, _unused_len: i32) {}

pub fn tk_mc_make_file_path(c: &mut Ctx, arg0: u32, arg1: u32, arg2: i32) {
    with_stack(c, 0x400, |c, sp| {
        call::<i32>(c, F_sprintf, &[sp.into(), arg1.into(), arg2.into()]);
        let (a, b) = (c.u8(g_TkMcPathSlash), c.u8(g_TkMcPathSlash + 1));
        c.set_u8(arg0, a);
        c.set_u8(arg0 + 1, b);
        call::<u32>(c, F_strcat, &[arg0.into(), sp.into()]);
        call::<u32>(c, F_strcat, &[arg0.into(), g_TkMcPathSlash.into()]);
        call::<u32>(c, F_strcat, &[arg0.into(), sp.into()]);
    })
}

pub fn tk_mc_make_path(c: &mut Ctx, arg0: u32, arg1: u32) {
    with_stack(c, 0x400, |c, sp| {
        call::<i32>(c, F_sprintf, &[sp.into(), arg1.into(), 0i32.into()]);
        let (a, b) = (c.u8(g_TkMcPathSlash), c.u8(g_TkMcPathSlash + 1));
        c.set_u8(arg0, a);
        c.set_u8(arg0 + 1, b);
        call::<u32>(c, F_strcat, &[arg0.into(), sp.into()]);
        let len = call::<i32>(c, F_strlen, &[arg0.into()]) as u32;
        let end = arg0.wrapping_add(len);
        c.set_u8(end.wrapping_sub(1), b'?');
        c.set_u8(end.wrapping_sub(2), b'?');
    })
}

/// Two trailing ASCII digits of the string, as a number.
pub fn tk_parse_last2_digits(c: &mut Ctx, s: u32) -> i32 {
    let len = call::<i32>(c, F_strlen, &[s.into()]) as u32;
    let end = s.wrapping_add(len);
    let tens = c.i8(end.wrapping_sub(2)) as i32 - 48;
    let ones = c.i8(end.wrapping_sub(1)) as i32 - 48;
    ones.wrapping_add(tens.wrapping_mul(10))
}

pub fn tk_get_iop_mod_loaded_mask(c: &mut Ctx) -> i32 {
    c.int(g_TkIopModLoadedMask)
}

pub fn ffx_get_hdd_enable(c: &mut Ctx) -> i32 {
    c.int(g_TkHddEnable)
}

pub fn tk_init_hdd_enable(c: &mut Ctx) -> i32 {
    let mut ok: i32 = 1;
    if call::<i32>(c, F_FFXGetLang, &[]) == 0 {
        if call::<u8>(c, F_FFXGetAsiaMode, &[]) != 0 {
            ok = 0;
        }
    } else {
        ok = 0;
    }
    let ret = call::<i32>(c, F_printf, &[g_TkHddEnableFmt.into(), ok.into()]);
    c.set_int(g_TkHddEnable, ok);
    ret
}

/// Copies src to dst turning '\n' into '\0'; returns the length including the terminator.
pub fn tk_copy_iop_module_args(c: &mut Ctx, dst: u32, src: u32) -> i32 {
    if src == 0 {
        c.set_u8(dst, 0);
        return 0;
    }
    let len = call::<i32>(c, F_strlen, &[src.into()]).wrapping_add(1);
    let mut i: u32 = 0;
    loop {
        let ch = c.u8(src.wrapping_add(i));
        let d = if ch == b'\n' { 0 } else { ch };
        c.set_u8(dst.wrapping_add(i), d);
        i = i.wrapping_add(1);
        if ch == 0 {
            break;
        }
    }
    len
}

pub fn tk_sg_iop_init(c: &mut Ctx) {
    with_stack(c, 0x40, |c, buf| {
        with_stack(c, 0x100, |c, argbuf| {
            tk_init_hdd_enable(c);
            let dir: u32 = if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
                g_TkIopCdDemoDirPath
            } else {
                g_TkIopCdRootDirPath
            };
            let mut hdd_ok: i32 = if ffx_get_hdd_enable(c) != 0 { 1 } else { 0 };
            let mut hdd_flag: i32 = hdd_ok;

            call::<()>(c, F_sceSifInitRpc, &[0i32.into()]);
            call::<i32>(c, F_sceCdInit, &[0i32.into()]);
            call::<i32>(
                c,
                F_sprintf,
                &[buf.into(), g_TkIopImagePathFmt.into(), dir.into(), g_TkIopImageFileName.into()],
            );

            if c.i8(g_FFXPcFlag) == 0 {
                if c.i8(g_TkIopRebootFlag) != 0 {
                    while call::<i32>(c, F_sceSifRebootIop, &[buf.into()]) == 0 {}
                    while call::<i32>(c, F_sceSifSyncIop, &[]) == 0 {}
                    call::<()>(c, F_sceSifInitRpc, &[0i32.into()]);
                    call::<i32>(c, F_sceCdInit, &[0i32.into()]);
                }
                let mode: i32 = if c.i8(g_TkIopCdMediaFlag) == 0 { 2 } else { 1 };
                call::<i32>(c, F_sceCdMmode, &[mode.into()]);
                call::<i32>(c, F_sceFsReset, &[]);
            }

            c.set_int(g_TkIopModLoadedMask, 0);
            let (cnt, mods): (i32, u32) = if call::<u8>(c, F_TkGetTGS, &[]) != 0 {
                (6, g_TkIopModListSecondary)
            } else {
                (0xC, g_TkIopModListPrimary)
            };

            let mut i: i32 = 0;
            while i < cnt {
                let m = mods.wrapping_add((i as u32).wrapping_mul(iop_mod::SIZE));
                let b0 = c.i8(m + iop_mod::B0);
                let b4 = c.i8(m + iop_mod::B4);
                let skip = (c.i8(ffx_debugmode) == 0 && b0 != 0) || (b4 > 0 && hdd_ok == 0);
                if !skip {
                    let mut retry = c.i8(m + iop_mod::B5) as i32;
                    let b2 = c.i8(m + iop_mod::B2);
                    let b3 = c.i8(m + iop_mod::B3);
                    let name = c.word(m + iop_mod::NAME);
                    let arg = c.word(m + iop_mod::ARG);

                    if (b3 != 0 && c.i8(g_TkIopModFromHostFlag) != 0) || c.i8(g_FFXPcFlag) != 0 {
                        if b2 != 0 && c.i8(g_TkIopModHostRootFlag) != 0 {
                            call::<i32>(c, F_sprintf, &[buf.into(), g_TkIopIrxHostPathFmt.into(), name.into()]);
                        } else {
                            call::<i32>(c, F_sprintf, &[buf.into(), g_TkIopIrxHostProjPathFmt.into(), name.into()]);
                        }
                    } else {
                        call::<i32>(c, F_sprintf, &[buf.into(), g_TkIopIrxCdPathFmt.into(), dir.into(), name.into()]);
                        let len = call::<i32>(c, F_strlen, &[dir.into()]) as u32;
                        let mut p = buf.wrapping_add(len);
                        while c.u8(p) != 0 {
                            let ch = c.u8(p);
                            if ch.wrapping_sub(b'a') < 26 {
                                c.set_u8(p, ch.wrapping_sub(0x20));
                            }
                            p = p.wrapping_add(1);
                        }
                    }

                    let arglen = tk_copy_iop_module_args(c, argbuf, arg);
                    let argp: u32 = if arglen != 0 { argbuf } else { 0 };
                    let mut r: i32;
                    loop {
                        r = call::<i32>(c, F_sceSifLoadModule, &[buf.into(), arglen.into(), argp.into()]);
                        if r >= 0 {
                            break;
                        }
                        if retry < 0 {
                            // The C busy-wait loop leaves its counter at 100000.
                            i = 100000;
                        } else {
                            if retry > 0 {
                                retry -= 1;
                            }
                            if retry == 0 {
                                if b4 == 1 {
                                    hdd_ok = 0;
                                    hdd_flag = 0;
                                }
                                if b4 != 0 {
                                    hdd_flag = 0;
                                }
                                break;
                            }
                        }
                    }
                    if r >= 0 {
                        let mask = c.int(g_TkIopModLoadedMask) | 1i32.wrapping_shl(i as u32);
                        c.set_int(g_TkIopModLoadedMask, mask);
                    }
                }
                i = i.wrapping_add(1);
            }

            call::<()>(c, F_hdd_IopInitHookStub, &[]);
            call::<()>(c, F_CdSetHddAvailable, &[hdd_flag.into()]);
            if c.i8(ffx_debugmode) != 0 {
                // func_2031988: address from its name, not listed in addr.txt.
                call::<()>(c, 0x0203_1988, &[]);
            }
        })
    })
}

game! {
    F_func_002D9188 => func_002d9188();
    F_TkDebugTagPrintNop => tk_debug_tag_print_nop(u32, u32, i32);
    F_TkMcMakeFilePath => tk_mc_make_file_path(u32, u32, i32);
    F_TkMcMakePath => tk_mc_make_path(u32, u32);
    F_TkParseLast2Digits => tk_parse_last2_digits(u32) -> i32;
    F_TkGetIopModLoadedMask => tk_get_iop_mod_loaded_mask() -> i32;
    F_FFXGetHddEnable => ffx_get_hdd_enable() -> i32;
    F_TkInitHddEnable => tk_init_hdd_enable() -> i32;
    F_TkCopyIopModuleArgs => tk_copy_iop_module_args(u32, u32) -> i32;
    F_TkSg_IOPInit => tk_sg_iop_init();
}
