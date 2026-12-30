//! Tim2 image helpers of rcdtTm2: allocation, file loading, sending to GS memory, bounds of the used pixels.
use crate::prelude::*;

/// Tim2Img: fileHdr at 0, pic at 0x10, then image, clut, texType.
mod img {
    pub const FILE_HDR: u32 = 0x00;
    pub const PIC: u32 = 0x10;
    pub const IMAGE: u32 = 0x40;
    pub const CLUT: u32 = 0x44;
    pub const TEX_TYPE: u32 = 0x48;
    pub const SIZE: u32 = 0x50;
}

/// Tim2Pic: offsets inside the picture structure.
mod tim2pic {
    pub const CLUT_SIZE: u32 = 0x04;
    pub const IMAGE_SIZE: u32 = 0x08;
    pub const HEADER_SIZE: u32 = 0x0c;
    pub const CLUT_COLORS: u32 = 0x0e;
    pub const IMAGE_TYPE: u32 = 0x13;
    pub const WIDTH: u32 = 0x14;
    pub const HEIGHT: u32 = 0x16;
    pub const SIZE: u32 = 0x30;
}

pub fn rcdt_tm2_new(c: &mut Ctx) -> u32 {
    let p = call::<u32>(c, F__rcAlloc, &[(img::SIZE as i32).into(), g_RcdtTm2SrcName.into(), 27i32.into()]);
    rcdt_tm2_init(c, p);
    p
}

pub fn rcdt_tm2_delete(c: &mut Ctx, p: u32) {
    rcdt_tm2_fini(c, p);
    call::<()>(c, F__rcFree, &[p.into()]);
}

pub fn rcdt_tm2_init(c: &mut Ctx, p: u32) {
    call::<u32>(c, F_memset, &[p.into(), 0i32.into(), (img::SIZE as i32).into()]);
}

pub fn rcdt_tm2_fini(c: &mut Ctx, o: u32) {
    let image = c.word(o + img::IMAGE);
    if image != 0 {
        call::<()>(c, F__rcFree, &[image.into()]);
        c.set_word(o + img::IMAGE, 0);
    }
    let clut = c.word(o + img::CLUT);
    if clut != 0 {
        call::<()>(c, F__rcFree, &[clut.into()]);
        c.set_word(o + img::CLUT, 0);
    }
}

pub fn rcdt_tm2_load_ex(c: &mut Ctx, t: u32, file: u32, swizzle: i32) -> i32 {
    let pic = t + img::PIC;
    let blk = call::<u32>(c, F_rcdtChunkNew, &[]);
    if call::<i32>(c, F_rcdtChunkLoadFromFile, &[blk.into(), file.into()]) == 0 {
        if blk != 0 {
            call::<()>(c, F_rcdtChunkDelete, &[blk.into()]);
        }
        call::<()>(c, F_rcPrint, &[g_RcdtTm2ErrorFmt.into(), g_RcdtTm2SrcName.into(), 63i32.into()]);
        call::<()>(c, F_rcPrint, &[g_RcdtTm2NotFoundMsg.into()]);
        return 0;
    }
    rcdt_tm2_fini(c, t);
    let rd = call::<u32>(c, F_rcdtParseNew, &[]);
    call::<()>(c, F_rcdtParseSet, &[rd.into(), blk.into()]);
    call::<()>(c, F_rcdtParseGetBin, &[rd.into(), (t + img::FILE_HDR).into(), 0x10i32.into()]);
    call::<()>(c, F_rcdtParseGetBin, &[rd.into(), pic.into(), (tim2pic::SIZE as i32).into()]);
    let tex = rcdt_tm2_get_psm(c, pic);
    c.set_int(t + img::TEX_TYPE, tex);
    let w = c.u16(pic + tim2pic::WIDTH) as i32;
    let h = c.u16(pic + tim2pic::HEIGHT) as i32;
    let size = match c.u8(pic + tim2pic::IMAGE_TYPE) {
        4 => w.wrapping_mul(h) / 2,
        5 => w.wrapping_mul(h),
        _ => {
            call::<()>(c, F_rcPrint, &[g_RcdtTm2ErrorFmt.into(), g_RcdtTm2SrcName.into(), 88i32.into()]);
            call::<()>(c, F_rcPrint, &[g_RcdtTm2ImageTypeErrorMsg.into()]);
            return 0;
        }
    };
    let ofs = (c.u16(pic + tim2pic::HEADER_SIZE) as i32).wrapping_add(0x10);
    call::<()>(c, F_rcdtParseSetPos, &[rd.into(), ofs.into()]);
    let image = call::<u32>(c, F__rcAlloc, &[size.into(), g_RcdtTm2SrcName.into(), 94i32.into()]);
    c.set_word(t + img::IMAGE, image);
    let image = c.word(t + img::IMAGE);
    call::<()>(c, F_rcdtParseGetBin, &[rd.into(), image.into(), size.into()]);
    let next = ofs.wrapping_add(c.word(pic + tim2pic::IMAGE_SIZE) as i32);
    call::<()>(c, F_rcdtParseSetPos, &[rd.into(), next.into()]);
    let clut_size = c.word(pic + tim2pic::CLUT_SIZE);
    let clut = call::<u32>(c, F__rcAlloc, &[clut_size.into(), g_RcdtTm2SrcName.into(), 99i32.into()]);
    c.set_word(t + img::CLUT, clut);
    let clut = c.word(t + img::CLUT);
    call::<()>(c, F_rcdtParseGetBin, &[rd.into(), clut.into(), clut_size.into()]);
    if swizzle != 0 {
        let clut = c.word(t + img::CLUT);
        rcdt_tm2_clut_alpha_to_ps2(c, clut);
    }
    if rd != 0 {
        call::<()>(c, F_rcdtParseDelete, &[rd.into()]);
    }
    if blk != 0 {
        call::<()>(c, F_rcdtChunkDelete, &[blk.into()]);
    }
    1
}

pub fn rcdt_tm2_load(c: &mut Ctx, o: u32, file: u32) -> i32 {
    rcdt_tm2_load_ex(c, o, file, 1)
}

pub fn rcdt_tm2_load_eff(c: &mut Ctx, o: u32, file: u32) -> i32 {
    rcdt_tm2_load_ex(c, o, file, 0)
}

/// sends the whole image to GS memory at bp
pub fn rcdt_tm2_send_image(c: &mut Ctx, t: u32, bp: i32, bw: i32) {
    let pic = t + img::PIC;
    with_stack(c, 0x60, |c, li| {
        let tex = c.int(t + img::TEX_TYPE);
        let width = c.u16(pic + tim2pic::WIDTH);
        let height = c.u16(pic + tim2pic::HEIGHT);
        call::<i32>(
            c,
            F_sceGsSetDefLoadImage,
            &[li.into(), (bp as i16).into(), (bw as i16).into(), (tex as i16).into(), 0i16.into(), 0i16.into(), (width as i16).into(), (height as i16).into()],
        );
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        let image = c.word(t + img::IMAGE);
        call::<i32>(c, F_sceGsExecLoadImage, &[li.into(), image.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

/// sends the w x h block at (x, y) of the image to GS memory at bp, position (dx, dy)
pub fn rcdt_tm2_send_rect(c: &mut Ctx, t: u32, bp: i32, bw: i32, x: i32, y: i32, w: i32, h: i32, dx: i32, dy: i32) {
    with_stack(c, 0x60, |c, li| {
        let bw8 = w.wrapping_add(7) & !7;
        let bh2 = h.wrapping_add(1) & !1;
        let buf = call::<u32>(c, F__rcCalloc, &[1i32.into(), bw8.wrapping_mul(bh2).into(), g_RcdtTm2SrcName.into(), 162i32.into()]);
        rcdt_tm2_copy_rect(c, t, buf, x, y, w, h);
        let tex = c.int(t + img::TEX_TYPE);
        call::<i32>(
            c,
            F_sceGsSetDefLoadImage,
            &[li.into(), (bp as i16).into(), (bw as i16).into(), (tex as i16).into(), (dx as i16).into(), (dy as i16).into(), (bw8 as i16).into(), (bh2 as i16).into()],
        );
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsExecLoadImage, &[li.into(), buf.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F__rcFree, &[buf.into()]);
    });
}

pub fn rcdt_tm2_copy_rect(c: &mut Ctx, t: u32, dst: u32, x: i32, y: i32, w: i32, h: i32) {
    let pic = t + img::PIC;
    let bw8 = w.wrapping_add(7) & !7;
    let width = c.u16(pic + tim2pic::WIDTH) as i32;
    let image = c.word(t + img::IMAGE);
    let mut dst = dst;
    let mut src = image.wrapping_add(y.wrapping_mul(width).wrapping_add(x) as u32);
    let mut i = 0;
    while i < h {
        call::<u32>(c, F_memcpy, &[dst.into(), src.into(), (w as u32).into()]);
        dst = dst.wrapping_add(bw8 as u32);
        src = src.wrapping_add(width as u32);
        i += 1;
    }
}

pub fn rcdt_tm2_send_clut(c: &mut Ctx, t: u32, bp: i32) {
    let pic = t + img::PIC;
    with_stack(c, 0x60, |c, li| {
        with_stack(c, 0x400, |c, buf| {
            let colors = c.u16(pic + tim2pic::CLUT_COLORS);
            if colors == 0x100 {
                let height = (colors as i32 / 16) as i16;
                call::<i32>(
                    c,
                    F_sceGsSetDefLoadImage,
                    &[li.into(), (bp as i16).into(), 1i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x10i16.into(), height.into()],
                );
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                let clut = c.word(t + img::CLUT);
                call::<i32>(c, F_sceGsExecLoadImage, &[li.into(), clut.into()]);
                call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
            } else if colors == 0x10 {
                call::<u32>(c, F_memset, &[buf.into(), 0i32.into(), 0x400i32.into()]);
                let clut = c.word(t + img::CLUT);
                for k in 0..8u32 {
                    let v = c.word(clut + k * 4);
                    c.set_word(buf + k * 4, v);
                }
                for k in 0..8u32 {
                    let v = c.word(clut + 0x20 + k * 4);
                    c.set_word(buf + 0x40 + k * 4, v);
                }
                call::<i32>(
                    c,
                    F_sceGsSetDefLoadImage,
                    &[li.into(), (bp as i16).into(), 1i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x10i16.into(), 0x10i16.into()],
                );
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                call::<i32>(c, F_sceGsExecLoadImage, &[li.into(), buf.into()]);
                call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
            }
        });
    });
}

/// Fills tbl (256 ints) with the entries of the clut that match, then scans the image for the
/// bounds of the pixels whose index is marked. Returns (minx, maxx, miny, maxy).
fn scan_bounds(c: &mut Ctx, t: u32, tbl: u32) -> (i32, i32, i32, i32) {
    let pic = t + img::PIC;
    let image = c.word(t + img::IMAGE);
    let mut src = image;
    let width = c.u16(pic + tim2pic::WIDTH) as i32;
    let height = c.u16(pic + tim2pic::HEIGHT) as i32;
    let mut minx = width - 1;
    let mut maxx = 0;
    let mut miny = height - 1;
    let mut maxy = 0;
    for y in 0..height {
        for x in 0..width {
            let idx = c.u8(src) as u32;
            if c.int(tbl + idx * 4) != 0 {
                if x < minx {
                    minx = x;
                }
                if x > maxx {
                    maxx = x;
                }
                if y < miny {
                    miny = y;
                }
                if y > maxy {
                    maxy = y;
                }
            }
            src = src.wrapping_add(1);
        }
    }
    (minx, maxx, miny, maxy)
}

pub fn rcdt_tm2_key_bounds(c: &mut Ctx, t: u32, px: u32, py: u32, pw: u32, ph: u32) {
    with_stack(c, 0x400, |c, tbl| {
        call::<u32>(c, F_memset, &[tbl.into(), 0i32.into(), 0x400i32.into()]);
        let clut = c.word(t + img::CLUT);
        for y in 0..256u32 {
            if c.word(clut + y * 4) & 0x00ff_ffff == 0 {
                c.set_int(tbl + y * 4, 1);
            }
        }
        let (minx, maxx, miny, maxy) = scan_bounds(c, t, tbl);
        let sw = maxx.wrapping_sub(minx).wrapping_add(1);
        let sh = maxy.wrapping_sub(miny).wrapping_add(1);
        c.set_int(px, minx);
        c.set_int(py, miny);
        c.set_int(pw, sw);
        c.set_int(ph, sh);
    });
}

pub fn rcdt_tm2_opaque_bounds(c: &mut Ctx, t: u32, px: u32, py: u32, pw: u32, ph: u32) {
    with_stack(c, 0x400, |c, tbl| {
        call::<u32>(c, F_memset, &[tbl.into(), 0i32.into(), 0x400i32.into()]);
        let clut = c.word(t + img::CLUT);
        for y in 0..256u32 {
            if (c.word(clut + y * 4) & 0xff00_0000) != 0 {
                c.set_int(tbl + y * 4, 1);
            }
        }
        let (minx, maxx, miny, maxy) = scan_bounds(c, t, tbl);
        let mut sx = minx;
        let mut sw = maxx.wrapping_sub(sx).wrapping_add(1);
        let sh = maxy.wrapping_sub(miny).wrapping_add(1);
        if (sx & 1) != 0 {
            sw = sw.wrapping_add(1);
            sx = sx.wrapping_sub(1);
        }
        c.set_int(px, sx);
        c.set_int(py, miny);
        sw = sw.wrapping_add(sw & 1);
        c.set_int(pw, sw);
        c.set_int(ph, sh);
    });
}

pub fn rcdt_tm2_get_psm(c: &mut Ctx, o: u32) -> i32 {
    let mut v = 0;
    let image_type = c.u8(o + tim2pic::IMAGE_TYPE);
    if image_type != 0 {
        let idx = (image_type as i32).wrapping_sub(1) as u32;
        v = c.int(g_RcdtTm2PsmTable + idx.wrapping_mul(4));
    }
    v
}

pub fn rcdt_tm2_clut_alpha_to_ps2(c: &mut Ctx, clut: u32) {
    let mut p = clut;
    for _ in 0..256 {
        let v = c.word(p);
        let a = (v & 0xff00_0000) >> 24;
        if a != 0 {
            let a = (a << 7) / 0xff;
            c.set_word(p, (v & 0x00ff_ffff) | (a << 24));
        } else {
            c.set_word(p, 0);
        }
        p = p.wrapping_add(4);
    }
}

pub fn func_0019fbf8(_c: &mut Ctx) -> i32 {
    -1
}

game! {
    F_rcdtTm2New => rcdt_tm2_new() -> u32;
    F_rcdtTm2Delete => rcdt_tm2_delete(u32);
    F_rcdtTm2Init => rcdt_tm2_init(u32);
    F_rcdtTm2Fini => rcdt_tm2_fini(u32);
    F_rcdtTm2LoadEx => rcdt_tm2_load_ex(u32, u32, i32) -> i32;
    F_rcdtTm2Load => rcdt_tm2_load(u32, u32) -> i32;
    F_rcdtTm2LoadEff => rcdt_tm2_load_eff(u32, u32) -> i32;
    F_rcdtTm2SendImage => rcdt_tm2_send_image(u32, i32, i32);
    F_rcdtTm2SendRect => rcdt_tm2_send_rect(u32, i32, i32, i32, i32, i32, i32, i32, i32);
    F_rcdtTm2CopyRect => rcdt_tm2_copy_rect(u32, u32, i32, i32, i32, i32);
    F_rcdtTm2SendClut => rcdt_tm2_send_clut(u32, i32);
    F_rcdtTm2KeyBounds => rcdt_tm2_key_bounds(u32, u32, u32, u32, u32);
    F_rcdtTm2OpaqueBounds => rcdt_tm2_opaque_bounds(u32, u32, u32, u32, u32);
    F_rcdtTm2GetPsm => rcdt_tm2_get_psm(u32) -> i32;
    F_rcdtTm2ClutAlphaToPs2 => rcdt_tm2_clut_alpha_to_ps2(u32);
    F_func_0019FBF8 => func_0019fbf8() -> i32;
}
