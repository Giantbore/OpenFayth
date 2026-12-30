//! Sg: PC file reads and writes for the host, and screen capture to a BMP file.
use crate::prelude::*;

/// Address of the function `func_202CF08` (not listed in addr.txt).
const F_FUNC_202CF08: u32 = 0x0202_CF08;
/// sizeof(GsStoreImage).
const GS_STORE_IMAGE_SIZE: u32 = 0x70;

pub fn sg_pc_read_set_err_ignore(c: &mut Ctx, v: i32) {
    c.set_int(g_SgPcReadErrIgnore, v);
}

pub fn sg_pc_read_get_len(c: &mut Ctx) -> i32 {
    c.int(g_SgPcReadSize)
}

pub fn sg_pc_read_l(c: &mut Ctx, filename: u32, buf: u32, offset: i32, len: i32) -> u32 {
    with_stack(c, 0x80, |c, path| {
        let mut fd: i32 = 0;
        let failed = if c.i8(ffx_debugmode) == 0 {
            true
        } else {
            call::<i32>(c, F_sprintf, &[path.into(), g_SgHostPathFmt.into(), filename.into()]);
            fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
            fd < 0
        };
        if failed {
            if c.int(g_SgPcReadErrIgnore) != 0 {
                c.set_int(g_SgPcReadErrIgnore, 1);
                return 0;
            }
            call::<()>(c, F_yiAssert, &[
                0i32.into(),
                g_SgPcReadLAssertName.into(),
                g_SgPcReadLOpenErrorFmt.into(),
                filename.into(),
                offset.into(),
                len.into(),
            ]);
        }
        call::<i32>(c, F_sceLseek, &[fd.into(), offset.into(), 0i32.into()]);
        call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), len.into()]);
        call::<i32>(c, F_sceClose, &[fd.into()]);
        c.set_int(g_SgPcReadErrIgnore, 1);
        buf
    })
}

pub fn _sg_pc_read(c: &mut Ctx, filename: u32, mode: i32) -> u32 {
    with_stack(c, 0x80, |c, path| {
        call::<i32>(c, F_sprintf, &[path.into(), g_SgHostPathFmt.into(), filename.into()]);
        let fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
        if fd < 0 {
            if c.int(g_SgPcReadErrIgnore) != 0 {
                c.set_int(g_SgPcReadErrIgnore, 1);
                return 0;
            }
            call::<()>(c, F_yiAssert, &[
                0i32.into(),
                g_SgPcReadAssertName.into(),
                g_SgPcReadOpenErrorFmt.into(),
                filename.into(),
            ]);
        }
        let size = call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 2i32.into()]);
        c.set_int(g_SgPcReadSize, size);
        let mut buf: u32 = 0;
        call::<i32>(c, F_sceLseek, &[fd.into(), 0i32.into(), 0i32.into()]);
        match mode {
            2 => {
                buf = call::<u32>(c, F_user_mallocTail, &[size.into(), 6i32.into(), g_SgEmptyStr.into(), 0x93i32.into()]);
            }
            1 => {
                buf = call::<u32>(c, F_user_mallocD, &[size.into(), 6i32.into(), g_SgEmptyStr.into(), 0x94i32.into()]);
            }
            0 => {
                buf = call::<u32>(c, F_user_malloc, &[size.into(), 6i32.into(), g_SgEmptyStr.into(), 0x95i32.into()]);
            }
            _ => {}
        }
        call::<i32>(c, F_sceRead, &[fd.into(), buf.into(), size.into()]);
        call::<i32>(c, F_sceClose, &[fd.into()]);
        c.set_int(g_SgPcReadErrIgnore, 1);
        buf
    })
}

pub fn sg_pc_read(c: &mut Ctx, filename: u32) -> u32 {
    let r = _sg_pc_read(c, filename, 0);
    call::<()>(c, F_Sg_MemSetCurrentAddr, &[r.into()]);
    r
}

pub fn sg_pc_read_d(c: &mut Ctx, filename: u32) -> u32 {
    let r = _sg_pc_read(c, filename, 1);
    call::<()>(c, F_Sg_MemSetCurrentAddr, &[r.into()]);
    r
}

pub fn sg_pc_read_h(c: &mut Ctx, filename: u32) -> u32 {
    let r = _sg_pc_read(c, filename, 2);
    call::<()>(c, F_Sg_MemSetCurrentAddr, &[r.into()]);
    r
}

pub fn sg_pc_write(c: &mut Ctx, data: u32, bytes: i32, index: i32) {
    if c.i8(ffx_debugmode) != 0 {
        with_stack(c, 0x100, |c, path| {
            call::<i32>(c, F_sprintf, &[path.into(), g_SgPathConcatFmt.into(), g_SgHostPrefix.into(), index.into()]);
            let fd = call::<i32>(c, F_sceOpen, &[path.into(), 0x602i32.into()]);
            if fd < 0 {
                call::<()>(c, F_yiAssert, &[
                    0i32.into(),
                    g_SgPcWriteAssertName.into(),
                    g_SgPcWriteOpenErrorFmt.into(),
                    index.into(),
                ]);
                return;
            }
            call::<i32>(c, F_sceWrite, &[fd.into(), data.into(), bytes.into()]);
            call::<i32>(c, F_sceClose, &[fd.into()]);
        });
    }
}

pub fn sg_capture_set_mode(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgCaptureMode, v as u8);
}

pub fn sg_capture_set_select(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgCaptureSelect, v as u8);
}

pub fn sg_capture_get_select(c: &mut Ctx) -> i8 {
    c.i8(g_SgCaptureSelect)
}

pub fn sg_capture_set_gui(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgCaptureGui, v as u8);
}

pub fn sg_capture_get_gui(c: &mut Ctx) -> i8 {
    c.i8(g_SgCaptureGui)
}

pub fn sg_capture_set_filter(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgCaptureFilter, v as u8);
}

pub fn sg_capture_get_filter(c: &mut Ctx) -> i8 {
    c.i8(g_SgCaptureFilter)
}

/// Average of two bytes, as C computes `(a + b) >> 1`.
fn blend(c: &Ctx, a: u32, b: u32) -> u8 {
    ((c.u8(a) as u32 + c.u8(b) as u32) >> 1) as u8
}

/// Gray level of the 24-bit pixel whose bytes start at `p - 1`, scaled down by 10 bits.
fn gray(c: &Ctx, p: u32) -> u8 {
    let t = c.u8(p.wrapping_sub(1)) as i32;
    let g = c.u8(p) as i32;
    let b = c.u8(p.wrapping_add(1)) as i32;
    ((t | (g << 8) | (b << 16)) >> 10) as u8
}

pub fn sg_capture_to_file(c: &mut Ctx, name: u32) {
    with_stack(c, 0x100, |c, path| {
        let (tbp1, tbp2): (i32, i32) = if (c.int(g_SgFrameCount) & 1) != 0 { (0, 0xD00) } else { (0xD00, 0) };
        call::<i32>(c, F_sprintf, &[path.into(), g_SgPathConcatFmt.into(), g_SgHostPrefix.into(), name.into()]);
        let fd = call::<i32>(c, F_sceOpen, &[path.into(), 0x602i32.into()]);
        let buf1 = call::<u32>(c, F_user_mallocD, &[0xD0000i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x103i32.into()]);
        let buf2 = call::<u32>(c, F_user_mallocD, &[0xD0000i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x104i32.into()]);
        let out = call::<u32>(c, F_user_mallocD, &[0x138000i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x105i32.into()]);
        let store0 = g_SgCaptureStoreImages;
        let store1 = g_SgCaptureStoreImages.wrapping_add(GS_STORE_IMAGE_SIZE);
        call::<i32>(c, F_sceGsSetDefStoreImage, &[
            store0.into(), (tbp1 as i16).into(), 8i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x200i16.into(), 0x1A0i16.into(),
        ]);
        call::<i32>(c, F_sceGsSetDefStoreImage, &[
            store1.into(), (tbp2 as i16).into(), 8i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x200i16.into(), 0x1A0i16.into(),
        ]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[store0.into(), buf1.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[store1.into(), buf2.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        let hdr = g_SgCaptureBmpHeader;
        c.set_u8(hdr.wrapping_add(0x16), 0xA0);
        c.set_u8(hdr.wrapping_add(0x17), 1);
        call::<i32>(c, F_sceWrite, &[fd.into(), hdr.into(), 0x36i32.into()]);

        let mut bytes: i32 = 0;
        let mut dst = out;
        if c.i8(g_SgCaptureMode) != 0 {
            if c.i8(g_SgCaptureFilter) != 0 {
                for y in (0..=0x19Fi32).rev() {
                    let mut src = buf1.wrapping_add((y as u32) << 11);
                    if y != 0 {
                        for _ in 0..0x200 {
                            let v2 = blend(c, src, src.wrapping_add(0x800));
                            let v1 = blend(c, src.wrapping_add(1), src.wrapping_add(0x801));
                            let v0 = blend(c, src.wrapping_add(2), src.wrapping_add(0x802));
                            c.set_u8(dst.wrapping_add(2), v2);
                            c.set_u8(dst.wrapping_add(1), v1);
                            c.set_u8(dst, v0);
                            src = src.wrapping_add(4);
                            dst = dst.wrapping_add(3);
                        }
                        bytes += 0x600;
                    } else {
                        for _ in 0..0x200 {
                            let v2 = c.u8(src);
                            let v1 = c.u8(src.wrapping_add(1));
                            let v0 = c.u8(src.wrapping_add(2));
                            c.set_u8(dst.wrapping_add(2), v2);
                            c.set_u8(dst.wrapping_add(1), v1);
                            c.set_u8(dst, v0);
                            src = src.wrapping_add(4);
                            dst = dst.wrapping_add(3);
                        }
                        bytes += 0x600;
                    }
                }
            } else {
                for y in (0..=0x19Fi32).rev() {
                    let mut src = buf1.wrapping_add((y as u32) << 11).wrapping_add(1);
                    for _ in 0..0x200 {
                        let v2 = c.u8(src.wrapping_sub(1));
                        let v1 = c.u8(src);
                        let v0 = c.u8(src.wrapping_add(1));
                        c.set_u8(dst.wrapping_add(2), v2);
                        c.set_u8(dst.wrapping_add(1), v1);
                        c.set_u8(dst, v0);
                        src = src.wrapping_add(4);
                        dst = dst.wrapping_add(3);
                    }
                    bytes += 0x600;
                }
            }
        } else {
            for y in (0..=0x19Ei32).rev().step_by(2) {
                let mut src = buf1.wrapping_add((y as u32) << 11).wrapping_add(1);
                for _ in 0..0x200 {
                    let v2 = c.u8(src.wrapping_sub(1));
                    c.set_u8(dst.wrapping_add(2), v2);
                    c.set_u8(dst.wrapping_add(0x602), v2);
                    let v1 = c.u8(src);
                    c.set_u8(dst.wrapping_add(1), v1);
                    c.set_u8(dst.wrapping_add(0x601), v1);
                    let v0 = c.u8(src.wrapping_add(1));
                    c.set_u8(dst, v0);
                    c.set_u8(dst.wrapping_add(0x600), v0);
                    src = src.wrapping_add(4);
                    dst = dst.wrapping_add(3);
                }
                dst = dst.wrapping_add(0x600);
                bytes += 0xC00;
            }
        }
        call::<i32>(c, F_sceWrite, &[fd.into(), out.into(), bytes.into()]);
        call::<i32>(c, F_sceClose, &[fd.into()]);
        call::<i32>(c, F_sprintf, &[path.into(), g_SgChmodCmdFmt.into(), name.into()]);
        call::<()>(c, F_FUNC_202CF08, &[path.into(), out.into()]);
        call::<()>(c, F_user_free, &[buf2.into(), 6i32.into()]);
        call::<()>(c, F_user_free, &[buf1.into(), 6i32.into()]);
        call::<()>(c, F_user_free, &[out.into(), 6i32.into()]);
    });
}

pub fn sg_capture_to_file_z(c: &mut Ctx, name: u32) {
    with_stack(c, 0x100, |c, path| {
        call::<i32>(c, F_sprintf, &[path.into(), g_SgPathConcatFmt.into(), g_SgHostPrefix.into(), name.into()]);
        let fd = call::<i32>(c, F_sceOpen, &[path.into(), 0x602i32.into()]);
        let buf1 = call::<u32>(c, F_user_malloc, &[0xD0000i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x19Di32.into()]);
        let buf2 = call::<u32>(c, F_user_malloc, &[0xD0000i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x19Ei32.into()]);
        let line = call::<u32>(c, F_user_malloc, &[0xC00i32.into(), 6i32.into(), g_SgEmptyStr.into(), 0x19Fi32.into()]);
        let store = g_SgCaptureStoreImageZ;
        call::<i32>(c, F_sceGsSetDefStoreImage, &[
            store.into(), 0x1A00i16.into(), 8i16.into(), 0x30i16.into(), 0i16.into(), 0i16.into(), 0x200i16.into(), 0x1A0i16.into(),
        ]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[store.into(), buf1.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<i32>(c, F_sceGsSetDefStoreImage, &[
            store.into(), 0x1A00i16.into(), 8i16.into(), 0x30i16.into(), 0i16.into(), 0i16.into(), 0x200i16.into(), 0x1A0i16.into(),
        ]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[store.into(), buf2.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<i32>(c, F_sceWrite, &[fd.into(), g_SgCaptureBmpHeader.into(), 0x36i32.into()]);
        for y in (0..=0x1A0i32).rev() {
            let mut dst = line;
            let mut s1 = buf1.wrapping_add((y as u32) << 11).wrapping_add(1);
            for _ in 0..0x200 {
                let z = gray(c, s1);
                s1 = s1.wrapping_add(4);
                c.set_u8(dst, z);
                c.set_u8(dst.wrapping_add(1), z);
                c.set_u8(dst.wrapping_add(2), z);
                dst = dst.wrapping_add(3);
            }
            let mut s2 = buf2.wrapping_add((y as u32) << 11).wrapping_add(1);
            for _ in 0..0x200 {
                let z = gray(c, s2);
                s2 = s2.wrapping_add(4);
                c.set_u8(dst, z);
                c.set_u8(dst.wrapping_add(1), z);
                c.set_u8(dst.wrapping_add(2), z);
                dst = dst.wrapping_add(3);
            }
            call::<i32>(c, F_sceWrite, &[fd.into(), line.into(), 0xC00i32.into()]);
        }
        call::<i32>(c, F_sceClose, &[fd.into()]);
        call::<i32>(c, F_sprintf, &[path.into(), g_SgChmodCmdFmt.into(), name.into()]);
        call::<()>(c, F_FUNC_202CF08, &[path.into(), line.into()]);
        call::<()>(c, F_user_free, &[line.into(), 6i32.into()]);
        call::<()>(c, F_user_free, &[buf2.into(), 6i32.into()]);
        call::<()>(c, F_user_free, &[buf1.into(), 6i32.into()]);
    });
}

game! {
    F_Sg_PcReadSetErrIgnore => sg_pc_read_set_err_ignore(i32);
    F_Sg_PcReadGetLen => sg_pc_read_get_len() -> i32;
    F_Sg_PcReadL => sg_pc_read_l(u32, u32, i32, i32) -> u32;
    F__Sg_PcRead => _sg_pc_read(u32, i32) -> u32;
    F_Sg_PcRead => sg_pc_read(u32) -> u32;
    F_Sg_PcReadD => sg_pc_read_d(u32) -> u32;
    F_Sg_PcReadH => sg_pc_read_h(u32) -> u32;
    F_Sg_PcWrite => sg_pc_write(u32, i32, i32);
    F_Sg_CaptureSetMode => sg_capture_set_mode(i8);
    F_Sg_CaptureSetSelect => sg_capture_set_select(i8);
    F_Sg_CaptureGetSelect => sg_capture_get_select() -> i8;
    F_Sg_CaptureSetGui => sg_capture_set_gui(i8);
    F_Sg_CaptureGetGui => sg_capture_get_gui() -> i8;
    F_Sg_CaptureSetFilter => sg_capture_set_filter(i8);
    F_Sg_CaptureGetFilter => sg_capture_get_filter() -> i8;
    F_Sg_CaptureToFile => sg_capture_to_file(u32);
    F_Sg_CaptureToFileZ => sg_capture_to_file_z(u32);
}
