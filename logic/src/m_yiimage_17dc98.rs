//! yiImage: GS video memory (texture regions, CLUT area, resource manager) and loading of TIM1 and TIM2 images.
use crate::prelude::*;

/// The yiImage part of YiRenderWork.
mod render {
    pub const MODE: u32 = 0x67F38;
    pub const IMAGE_COUNT: u32 = 0x9E7D0;
    pub const IMAGES: u32 = 0x9E7D4;
    pub const RES_COUNT: u32 = 0x9E7D8;
    pub const RES: u32 = 0x9E7E0;
}

/// Q3Res: one GS memory block of the resource manager (YiRenderWork.res), 0x28 bytes each.
mod q3res {
    pub const USED: u32 = 0x00;
    pub const BP: u32 = 0x04;
    pub const TBW: u32 = 0x08;
    pub const PSM: u32 = 0x0C;
    pub const W: u32 = 0x10;
    pub const H: u32 = 0x14;
    pub const W18: u32 = 0x18;
    pub const LIST: u32 = 0x1C;
    pub const SIZE: u32 = 0x28;
}

/// YiImage, 0x178 bytes.
mod img {
    pub const FLAGS: u32 = 0x000;
    pub const NAME: u32 = 0x004;
    pub const BP: u32 = 0x108;
    pub const PSM: u32 = 0x10C;
    pub const TBW: u32 = 0x10E;
    pub const REFERENCE_COUNT: u32 = 0x110;
    pub const W114: u32 = 0x114;
    pub const RES: u32 = 0x118;
    pub const X: u32 = 0x11C;
    pub const Y: u32 = 0x120;
    pub const FADE_INDEX: u32 = 0x124;
    pub const CBP: u32 = 0x12C;
    pub const CLUT_PSM: u32 = 0x130;
    pub const CLUT_FLAG: u32 = 0x132;
    pub const CSA: u32 = 0x134;
    pub const CLUT_INDEX: u32 = 0x138;
    pub const W: u32 = 0x13C;
    pub const H: u32 = 0x140;
    pub const TEX_DATA: u32 = 0x144;
    pub const CLUT_DATA: u32 = 0x148;
    pub const TEX0: u32 = 0x150;
    pub const TEX0_INDEXED: u32 = 0x158;
    pub const REGION_REPEAT: u32 = 0x160;
    pub const REGION_CLAMP: u32 = 0x168;
    pub const NEXT: u32 = 0x170;
    pub const W174: u32 = 0x174;
    pub const SIZE: u32 = 0x178;
}

/// Tim2Img, offsets from its start.
mod tim2 {
    pub const FILE_HDR: u32 = 0x00;
    pub const FILE_HDR_SIZE: u32 = 0x10;
    pub const PICTURE_COUNT: u32 = 0x06;
    pub const PIC: u32 = 0x10;
    pub const PIC_CLUT_SIZE: u32 = 0x14;
    pub const PIC_IMAGE_SIZE: u32 = 0x18;
    pub const PIC_HEADER_SIZE: u32 = 0x1C;
    pub const PIC_CLUT_TYPE: u32 = 0x22;
    pub const PIC_IMAGE_TYPE: u32 = 0x23;
    pub const PIC_WIDTH: u32 = 0x24;
    pub const PIC_HEIGHT: u32 = 0x26;
    pub const PIC_SIZE: u32 = 0x30;
}

/// GS pixel storage modes (SCE_GS_PSM*).
mod psm {
    pub const CT32: u32 = 0x00;
    pub const CT24: u32 = 0x01;
    pub const CT16: u32 = 0x02;
    pub const T8: u32 = 0x13;
    pub const T4: u32 = 0x14;
    pub const T8H: u32 = 0x1B;
    pub const T4HL: u32 = 0x24;
    pub const T4HH: u32 = 0x2C;
}

/// Address of Q3Res number `i` of the render work `s`.
fn res_at(s: u32, i: u32) -> u32 {
    s + render::RES + i * q3res::SIZE
}

/// Address of image number `j` of the render work `s`.
fn image_at(c: &Ctx, s: u32, j: u32) -> u32 {
    c.word(s + render::IMAGES) + j * img::SIZE
}

/// `o->flags |= bits`
fn set_flags(c: &mut Ctx, o: u32, bits: u32) {
    let f = c.word(o + img::FLAGS) | bits;
    c.set_word(o + img::FLAGS, f);
}

/// A double argument of printf: the float converted exactly.
fn dbl(v: f32) -> Value {
    Value::I(f64::from(v).to_bits())
}

/// `a % b` for unsigned values; a zero divisor gives 0 (no trap on the EE).
fn urem(a: u32, b: u32) -> u32 {
    a.checked_rem(b).unwrap_or(0)
}

pub fn yi_image_gss_init(c: &mut Ctx, a: i32, mode: i32) {
    match mode {
        0 => {
            c.set_word(g_YiVramRegion2Next, 0);
            c.set_word(g_YiVramRegion2Start, 0);
            c.set_word(g_YiVramRegion2Limit, 0x90000);
            c.set_word(g_YiVramRegion3Limit, 0);
            c.set_word(g_YiVramRegion3Next, 0);
            c.set_word(g_YiVramRegion3Start, 0);
            c.set_word(g_YiLastAreaNext, 0x90000);
            c.set_word(g_YiLastAreaStart, 0x90000);
            c.set_word(g_YiLastAreaEnd, 0x9C000);
        }
        1 => {
            c.set_word(g_YiVramRegion2Next, 0x1C000);
            c.set_word(g_YiVramRegion2Start, 0x1C000);
            c.set_word(g_YiVramRegion2Limit, 0xAC000);
            c.set_word(g_YiVramRegion3Limit, 0);
            c.set_word(g_YiVramRegion3Next, 0);
            c.set_word(g_YiVramRegion3Start, 0);
            c.set_word(g_YiLastAreaNext, 0xAC000);
            c.set_word(g_YiLastAreaStart, 0xAC000);
            c.set_word(g_YiLastAreaEnd, 0xB8000);
        }
        2 => {
            c.set_word(g_YiVramRegion2Next, 0);
            c.set_word(g_YiVramRegion2Start, 0);
            c.set_word(g_YiVramRegion2Limit, 0x60000);
            c.set_word(g_YiVramRegion3Next, 0x84000);
            c.set_word(g_YiVramRegion3Start, 0x84000);
            c.set_word(g_YiVramRegion3Limit, 0xB4000);
            c.set_word(g_YiLastAreaNext, 0x60000);
            c.set_word(g_YiLastAreaStart, 0x60000);
            c.set_word(g_YiLastAreaEnd, 0x68000);
        }
        _ => {}
    }
    c.set_word(g_YiVramRegion0Next, 0xBC000);
    c.set_word(g_YiVramRegion0Start, 0xBC000);
    c.set_word(g_YiVramRegion0Limit, 0xE0000u32.wrapping_sub(a.wrapping_shl(14) as u32));
    c.set_word(g_YiVramRegion1Next, 0xF0000);
    c.set_word(g_YiVramRegion1Start, 0xF0000);
    c.set_word(g_YiVramRegion1Limit, 0x100000);
    c.set_word(g_YiPsmt4PageCache, 0xFFFF_FFFF);
}

pub fn yi_image_alloc_vram(c: &mut Ctx, bytes: u32, fmt: i32) -> u32 {
    let mut size = bytes as i32;
    let n = size.wrapping_add(0x3F) / 64;
    size = n.wrapping_shl(6);

    let r0 = c.word(g_YiVramRegion0Next);
    if r0.wrapping_add(size as u32) <= c.word(g_YiVramRegion0Limit) {
        c.set_word(g_YiVramRegion0Next, r0.wrapping_add(size as u32));
        return r0 >> 6;
    }
    let r1 = c.word(g_YiVramRegion1Next);
    if r1.wrapping_add(size as u32) <= c.word(g_YiVramRegion1Limit) {
        c.set_word(g_YiVramRegion1Next, r1.wrapping_add(size as u32));
        return r1 >> 6;
    }
    size = match fmt {
        0x14 => n.wrapping_shl(9),
        0x13 => n.wrapping_shl(8),
        _ => return 0xFFFF_FFFF,
    };
    let r3 = c.word(g_YiVramRegion3Next);
    if r3.wrapping_add(size as u32) <= c.word(g_YiVramRegion3Limit) {
        c.set_word(g_YiVramRegion3Next, r3.wrapping_add(size as u32));
        return r3 >> 6;
    }
    let r2 = c.word(g_YiVramRegion2Next);
    if r2.wrapping_add(size as u32) <= c.word(g_YiVramRegion2Limit) {
        c.set_word(g_YiVramRegion2Next, r2.wrapping_add(size as u32));
        return r2 >> 6;
    }
    0xFFFF_FFFF
}

pub fn yi_vram_is_region1_partly_used(c: &mut Ctx) -> i32 {
    let next = c.word(g_YiVramRegion1Next);
    if next != c.word(g_YiVramRegion1Limit) && next != 0xF0000 {
        return 1;
    }
    0
}

pub fn yi_vram_set_limit(c: &mut Ctx, arg0: i32) {
    c.set_word(g_YiVramRegion0Limit, 0xE0000u32.wrapping_sub(arg0.wrapping_shl(14) as u32));
}

pub fn yi_image_printusemem(c: &mut Ctx, ctx: u32) {
    let (mut total, mut used, mut ratio) = (0.0f32, 0.0f32, 0.0f32);

    total = c.word(g_YiVramRegion0Limit).wrapping_sub(c.word(g_YiVramRegion0Start)) as f32;
    used = c.word(g_YiVramRegion0Next).wrapping_sub(c.word(g_YiVramRegion0Start)) as f32;
    call::<i32>(c, F_printf, &[g_YiImageMemUseTexMFmt.into(), dbl(fmul(fdiv(used, total), 100.0)), dbl(fdiv(used, 16384.0)), dbl(fdiv(total, 16384.0))]);

    total = c.word(g_YiVramRegion1Limit).wrapping_sub(c.word(g_YiVramRegion1Start)) as f32;
    used = c.word(g_YiVramRegion1Next).wrapping_sub(c.word(g_YiVramRegion1Start)) as f32;
    call::<i32>(c, F_printf, &[g_YiImageMemUseTexLFmt.into(), dbl(fmul(fdiv(used, total), 100.0)), dbl(fdiv(used, 16384.0)), dbl(fdiv(total, 16384.0))]);

    if c.word(g_YiVramRegion3Limit) != c.word(g_YiVramRegion3Start) {
        total = c.word(g_YiVramRegion3Limit).wrapping_sub(c.word(g_YiVramRegion3Start)) as f32;
        used = c.word(g_YiVramRegion3Next).wrapping_sub(c.word(g_YiVramRegion3Start)) as f32;
        total = fmul(total, 0.25);
        used = fmul(used, 0.25);
        call::<i32>(c, F_printf, &[g_YiImageMemUseTexULFmt.into(), dbl(fmul(fdiv(used, total), 100.0)), dbl(fdiv(used, 16384.0)), dbl(fdiv(total, 16384.0))]);
    }

    total = c.word(g_YiVramRegion2Limit).wrapping_sub(c.word(g_YiVramRegion2Start)) as f32;
    used = c.word(g_YiVramRegion2Next).wrapping_sub(c.word(g_YiVramRegion2Start)) as f32;
    total = fmul(total, 0.25);
    used = fmul(used, 0.25);
    ratio = fdiv(used, total);
    call::<i32>(c, F_printf, &[g_YiImageMemUseTexUUFmt.into(), dbl(fmul(ratio, 100.0)), dbl(fdiv(used, 16384.0)), dbl(fdiv(total, 16384.0))]);

    if c.word(g_YiLastAreaEnd) != c.word(g_YiLastAreaStart) {
        total = c.word(g_YiLastAreaEnd).wrapping_sub(c.word(g_YiLastAreaStart)) as f32;
        used = c.word(g_YiLastAreaNext).wrapping_sub(c.word(g_YiLastAreaStart)) as f32;
        total = fmul(total, 0.25);
        used = fmul(used, 0.25);
        ratio = fdiv(used, total);
        call::<i32>(c, F_printf, &[g_YiImageMemUseTexEFmt.into(), dbl(fmul(ratio, 100.0)), dbl(fdiv(used, 16384.0)), dbl(fdiv(total, 16384.0))]);
    }

    match c.word(ctx + render::MODE) {
        0 | 1 => {
            total = c.word(g_YiClutEnd).wrapping_sub(c.word(g_YiClutBase)) as f32;
            used = c.word(g_YiClutNext).wrapping_sub(c.word(g_YiClutBase)) as f32;
            total = fmul(total, 0.25);
            used = fmul(used, 0.25);
            ratio = fdiv(used, total);
        }
        2 | 3 | 4 => {
            used = call::<i32>(c, F_yiClutAlloc_get256idx, &[]) as f32;
            total = 72.0;
            ratio = fdiv(used, total);
        }
        _ => {}
    }
    call::<i32>(c, F_printf, &[g_YiImageMemUseClutFmt.into(), dbl(fmul(ratio, 100.0)), dbl(used), dbl(total)]);
}

pub fn yi_vram_alloc(c: &mut Ctx, arg0: i32) -> i32 {
    let temp2 = c.word(g_YiVramRegion0Next);
    let temp3 = temp2.wrapping_add((arg0.wrapping_add(0x3F) / 64).wrapping_shl(6) as u32);
    if c.word(g_YiVramRegion0Limit) >= temp3 {
        c.set_word(g_YiVramRegion0Next, temp3);
        return (temp2 >> 6) as i32;
    }
    -1
}

pub fn yi_image_vram_alloc(c: &mut Ctx, r: u32) -> i32 {
    match c.word(r + q3res::PSM) {
        0x14 => {
            if c.word(g_YiPsmt4PageCache) != 0xFFFF_FFFF {
                let cache = c.word(g_YiPsmt4PageCache);
                c.set_word(r + q3res::BP, cache);
                c.set_word(r + q3res::PSM, 0x24);
                c.set_word(g_YiPsmt4PageCache, 0xFFFF_FFFF);
            } else {
                let bp = yi_image_alloc_vram(c, 0x2000, 0x14);
                c.set_word(r + q3res::BP, bp);
                if c.word(r + q3res::BP) < 0x2E00 {
                    c.set_word(r + q3res::PSM, 0x2C);
                    let bp = c.word(r + q3res::BP);
                    c.set_word(g_YiPsmt4PageCache, bp);
                }
            }
        }
        0x13 => {
            let bp = yi_image_alloc_vram(c, 0x4000, 0x13);
            c.set_word(r + q3res::BP, bp);
            if c.word(r + q3res::BP) < 0x2E00 {
                c.set_word(r + q3res::PSM, 0x1B);
            }
        }
        2 => {
            let bp = yi_image_alloc_vram(c, 0x8000, 2);
            c.set_word(r + q3res::BP, bp);
        }
        0 | 1 => {
            let bp = yi_image_alloc_vram(c, 0x10000, 0);
            c.set_word(r + q3res::BP, bp);
        }
        _ => {}
    }
    0
}

pub fn yi_image_take_last_page(c: &mut Ctx, a: u32, b: u32) -> i32 {
    let diff = c.word(g_YiLastAreaEnd).wrapping_sub(c.word(g_YiLastAreaStart)) >> 8;
    if diff < c.word(b + img::H) {
        return 0;
    }
    if c.word(g_YiLastAreaNext) == c.word(g_YiLastAreaStart) {
        c.set_u8(g_YiLastAreaPsmt4Flag, 0);
        match c.word(a + q3res::PSM) {
            0x14 => {
                c.set_u8(g_YiLastAreaPsmt4Flag, 1);
                c.set_word(a + q3res::PSM, 0x2C);
            }
            0x13 => {
                c.set_word(a + q3res::PSM, 0x1B);
            }
            _ => return 0,
        }
        c.set_word(a + q3res::H, diff);
        let start = c.word(g_YiLastAreaStart) >> 6;
        c.set_word(a + q3res::BP, start);
        let end = c.word(g_YiLastAreaEnd);
        c.set_word(g_YiLastAreaNext, end);
    } else {
        if c.u8(g_YiLastAreaPsmt4Flag) != 0 && c.word(a + q3res::PSM) == 0x14 {
            c.set_word(a + q3res::PSM, 0x24);
            let start = c.word(g_YiLastAreaStart) >> 6;
            c.set_word(a + q3res::BP, start);
            c.set_word(a + q3res::H, diff);
            c.set_u8(g_YiLastAreaPsmt4Flag, 0);
            return 1;
        }
        return 0;
    }
    // The original leaves the page address in $v0, which is not zero: the caller tests it.
    1
}

pub fn yi_image_set_clut_range(c: &mut Ctx, arg0: i32, arg1: i32) {
    c.set_word(g_YiClutNext, arg0 as u32);
    c.set_word(g_YiClutBase, arg0 as u32);
    c.set_word(g_YiClutEnd, arg1 as u32);
    c.set_word(g_YiClutCbp, 0);
    c.set_word(g_YiClutCsaCounter, 0);
}

pub fn yi_image_alloc_upload_clut(c: &mut Ctx, ctx: u32, d: u32, clut: u32) -> i32 {
    with_stack(c, 0x60, |c, buf| {
        match c.u16(d + img::PSM) {
            0x14 | 0x24 | 0x2C => {
                let counter = c.word(g_YiClutCsaCounter);
                c.set_u16(d + img::CSA, counter as u16);
                if c.u16(d + img::CSA) == 0 {
                    if c.word(ctx + render::MODE) >= 2 {
                        if c.word(ctx + render::MODE) < 5 {
                            let idx = call::<i32>(c, F_yiClutAlloc_get256idx, &[]);
                            c.set_word(g_YiClutIndex, idx as u32);
                            let mode = c.word(ctx + render::MODE);
                            let cbp = call::<i32>(c, F_yiClutAlloc_get256, &[mode.into()]);
                            c.set_word(g_YiClutCbp, cbp as u32);
                        }
                    } else {
                        let cbp = yi_image_gsmalloclut(c, 0x100);
                        c.set_word(g_YiClutCbp, cbp as u32);
                    }
                }
                let cbp = c.word(g_YiClutCbp);
                c.set_word(d + img::CBP, cbp);
                let index = c.word(g_YiClutIndex);
                c.set_u16(d + img::CLUT_INDEX, index as u16);
                if c.word(ctx + render::MODE) >= 2 && c.word(ctx + render::MODE) < 5 {
                    let idx = c.u16(d + img::CLUT_INDEX) as i32;
                    let sub = c.u16(d + img::CSA) as i32;
                    call::<()>(c, F_yiClutAlloc_copy16, &[ctx.into(), clut.into(), idx.into(), sub.into()]);
                }
                let cbp16 = c.word(d + img::CBP) as i16;
                let csa = c.u16(d + img::CSA) as i32;
                let x = ((csa & 1) << 3) as i16;
                let y = (((csa >> 1) << 1) as i16) as i16;
                call::<i32>(c, F_sceGsSetDefLoadImage, &[buf.into(), cbp16.into(), 1i16.into(), 0i16.into(), x.into(), y.into(), 8i16.into(), 2i16.into()]);
                let counter = c.word(g_YiClutCsaCounter).wrapping_add(1);
                c.set_word(g_YiClutCsaCounter, counter);
                if c.word(g_YiClutCsaCounter) >= 0x10 {
                    c.set_word(g_YiClutCsaCounter, 0);
                }
            }
            0x13 | 0x1B => {
                if c.word(ctx + render::MODE) < 2 {
                    let cbp = yi_image_gsmalloclut(c, 0x100);
                    c.set_word(d + img::CBP, cbp as u32);
                } else if c.word(ctx + render::MODE) < 5 {
                    let idx = call::<i32>(c, F_yiClutAlloc_get256idx, &[]);
                    c.set_u16(d + img::CLUT_INDEX, idx as u16);
                    let mode = c.word(ctx + render::MODE);
                    let cbp = call::<i32>(c, F_yiClutAlloc_get256, &[mode.into()]);
                    c.set_word(d + img::CBP, cbp as u32);
                    let index = c.u16(d + img::CLUT_INDEX) as i32;
                    call::<()>(c, F_yiClutAlloc_copy256, &[ctx.into(), clut.into(), index.into()]);
                }
                c.set_u16(d + img::CSA, 0);
                let cbp16 = c.word(d + img::CBP) as i16;
                call::<i32>(c, F_sceGsSetDefLoadImage, &[buf.into(), cbp16.into(), 1i16.into(), 0i16.into(), 0i16.into(), 0i16.into(), 0x10i16.into(), 0x10i16.into()]);
            }
            _ => return 0,
        }
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<i32>(c, F_sceGsExecLoadImage, &[buf.into(), clut.into()]);
        0
    })
}

pub fn yi_image_get_clut_next(c: &mut Ctx) -> u32 {
    c.word(g_YiClutNext)
}

pub fn yi_image_gsmalloclut(c: &mut Ctx, n: i32) -> i32 {
    let p = c.word(g_YiClutNext);
    let next = p.wrapping_add((n.wrapping_add(63) as u32) >> 6);
    c.set_word(g_YiClutNext, next);
    if c.word(g_YiClutNext) > c.word(g_YiClutEnd) {
        call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageGsMallocImageAssertName.into(), g_YiImageClutOverflowMsg.into()]);
    }
    // The original does not return here, the host returns p.
    p as i32
}

pub fn yi_image_reset_entry(c: &mut Ctx, o: u32) {
    c.set_word(o + img::FLAGS, 0);
    c.set_word(o + img::W114, 0);
    c.set_word(o + img::REFERENCE_COUNT, 0);
    let empty = c.u8(g_YiImageEmptyName);
    c.set_u8(o + img::NAME, empty);
    c.set_word(o + img::NEXT, 0);
    c.set_word(o + img::TEX_DATA, 0);
    c.set_word(o + img::W174, 0);
    c.set_word(o + img::FADE_INDEX, 0xFFFF_FFFF);
}

pub fn yi_log2_ceil16(_c: &mut Ctx, mask: i32) -> i32 {
    let mut first: i32 = -1;
    for i in 0..16i32 {
        if (mask >> i) & 1 != 0 {
            if first != -1 {
                first = i + 1;
            } else {
                first = i;
            }
        }
    }
    first
}

pub fn yi_is_pow2(_c: &mut Ctx, mask: i32) -> i32 {
    let mut first: i32 = -1;
    for i in 0..16i32 {
        if (mask >> i) & 1 != 0 {
            if first != -1 {
                return 0;
            }
            first = i;
        }
    }
    1
}

pub fn yi_image_size_to_region_mask(_c: &mut Ctx, a: i32) -> i32 {
    a.wrapping_sub(1)
}

pub fn yi_image_width_to_tbw(_c: &mut Ctx, a: i32) -> i32 {
    let mut v = a / 64;
    if v <= 0 {
        v = 1;
    }
    v
}

pub fn yi_image_build_tex_regs(c: &mut Ctx, s: u32, img_: u32) {
    let psm = c.u16(img_ + img::PSM);
    let res = res_at(s, c.int(img_ + img::RES) as u32);
    let rw = c.word(res + q3res::W);
    let rh = c.word(res + q3res::H);
    let log_w = yi_log2_ceil16(c, rw as i32) as i64 as u64;
    let log_h = yi_log2_ceil16(c, rh as i32) as i64 as u64;
    let bp = c.word(img_ + img::BP) as u64;
    let tbw = c.u16(img_ + img::TBW) as u64;
    let cbp = c.word(img_ + img::CBP) as u64;
    let csa = c.u16(img_ + img::CSA) as u64;
    if psm == 0x14 || psm == 0x2C || psm == 0x24 {
        let tex0 = bp | (tbw << 14) | (0x13u64 << 20) | (log_w << 26) | (log_h << 30) | (1u64 << 34) | (cbp << 37) | (3u64 << 61);
        c.set_long(img_ + img::TEX0, tex0);
        let indexed = bp | (tbw << 14) | ((psm as u64) << 20) | (log_w << 26) | (log_h << 30) | (1u64 << 34) | (cbp << 37) | (csa << 56);
        c.set_long(img_ + img::TEX0_INDEXED, indexed);
    } else {
        let tex0 = bp | (tbw << 14) | ((psm as u64) << 20) | (log_w << 26) | (log_h << 30) | (1u64 << 34) | (cbp << 37) | (3u64 << 61);
        c.set_long(img_ + img::TEX0, tex0);
    }
    let w = c.word(img_ + img::W);
    let h = c.word(img_ + img::H);
    let x = c.word(img_ + img::X);
    let y = c.word(img_ + img::Y);
    let mask_w = yi_image_size_to_region_mask(c, w as i32) as i64 as u64;
    let mask_h = yi_image_size_to_region_mask(c, h as i32) as i64 as u64;
    let repeat = 0xFu64 | (mask_w << 4) | ((x as u64) << 14) | (mask_h << 24) | ((y as u64) << 34);
    c.set_long(img_ + img::REGION_REPEAT, repeat);
    let x1 = x.wrapping_add(w).wrapping_sub(1);
    let y1 = y.wrapping_add(h).wrapping_sub(1);
    let clamp = 0xAu64 | ((x as u64) << 4) | ((x1 as u64) << 14) | ((y as u64) << 24) | ((y1 as u64) << 34);
    c.set_long(img_ + img::REGION_CLAMP, clamp);
}

pub fn yi_pow2_ceil(_c: &mut Ctx, a: i32) -> i32 {
    for i in 0..16i32 {
        if (1i32 << i) >= a {
            return 1i32 << i;
        }
    }
    0
}

pub fn yi_image_rman_entry(c: &mut Ctx, s: u32, img_: u32) -> i32 {
    let mut i: u32 = 0;
    while i < c.word(s + render::RES_COUNT) {
        let rb = res_at(s, i);
        if (c.int(rb + q3res::USED) & 2) == 0 {
            let mut psm_v = c.word(rb + q3res::PSM);
            if psm_v == psm::T4HL || psm_v == psm::T4HH {
                psm_v = psm::T4;
            }
            if psm_v == psm::T8H {
                psm_v = psm::T8;
            }
            let img_psm = c.u16(img_ + img::PSM) as u32;
            if psm_v == img_psm && yi_image_rman_serch(c, s, rb, img_) != 0 {
                break;
            }
        }
        i += 1;
    }
    if i < c.word(s + render::RES_COUNT) {
        let rb = res_at(s, i);
        let mut p = c.word(rb + q3res::LIST);
        while c.word(p + img::NEXT) != 0 {
            p = c.word(p + img::NEXT);
        }
        c.set_word(p + img::NEXT, img_);
        let bp = c.word(rb + q3res::BP);
        c.set_word(img_ + img::BP, bp);
        let tbw = c.word(rb + q3res::TBW) as u16;
        c.set_u16(img_ + img::TBW, tbw);
        let psm_now = c.word(rb + q3res::PSM) as u16;
        c.set_u16(img_ + img::PSM, psm_now);
        c.set_int(img_ + img::RES, i as i32);
        return 1;
    }

    let n = c.word(s + render::RES_COUNT);
    let rb = res_at(s, n);
    c.set_int(rb + q3res::USED, 1);
    let new_psm = c.u16(img_ + img::PSM) as u32;
    c.set_word(rb + q3res::PSM, new_psm);
    c.set_word(rb + q3res::TBW, 4);
    c.set_int(rb + q3res::W18, 0);
    c.set_word(rb + q3res::LIST, 0);
    c.set_word(rb + q3res::W, 256);
    c.set_word(rb + q3res::H, 256);
    c.set_word(rb + q3res::LIST, img_);
    // The block size is only checked here: the color mode must be a known one.
    match c.word(rb + q3res::PSM) {
        psm::CT32 | psm::CT24 | psm::CT16 | psm::T8 | psm::T4 => {}
        _ => {
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageRmanEntryAssertName.into(), g_YiImageRmanColorModeMsg.into()]);
            return 0;
        }
    }
    yi_image_vram_alloc(c, rb);
    if c.word(rb + q3res::BP) == 0xFFFF_FFFF && yi_image_take_last_page(c, rb, img_) == 0 {
        yi_image_dumpall(c, s);
        let w = c.word(img_ + img::W);
        let h = c.word(img_ + img::H);
        call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageRmanEntryAssertName.into(), g_YiImageGsMemOverflowFmt.into(), w.into(), h.into(), (img_ + img::NAME).into()]);
    }
    let bp = c.word(rb + q3res::BP);
    c.set_word(img_ + img::BP, bp);
    let tbw = c.word(rb + q3res::TBW) as u16;
    c.set_u16(img_ + img::TBW, tbw);
    let psm_now = c.word(rb + q3res::PSM) as u16;
    c.set_u16(img_ + img::PSM, psm_now);
    c.set_int(img_ + img::Y, 0);
    c.set_int(img_ + img::X, 0);
    c.set_int(img_ + img::RES, n as i32);
    c.set_int(s + render::RES_COUNT, n.wrapping_add(1) as i32);
    1
}

pub fn yi_image_rman_foecrentry(c: &mut Ctx, s: u32, img_: u32) -> i32 {
    if c.word(img_ + img::W) < 64 || (c.word(img_ + img::W) & 63) != 0 {
        return -1;
    }
    let n = c.word(s + render::RES_COUNT);
    let rb = res_at(s, n);
    c.set_int(rb + q3res::USED, 1);
    let new_psm = c.u16(img_ + img::PSM) as u32;
    c.set_word(rb + q3res::PSM, new_psm);
    let iw = c.word(img_ + img::W) as i32;
    let tbw = (yi_pow2_ceil(c, iw) / 64) as u32;
    c.set_word(rb + q3res::TBW, tbw);
    c.set_int(rb + q3res::W18, 0);
    c.set_word(rb + q3res::LIST, 0);
    let w = yi_pow2_ceil(c, iw);
    c.set_word(rb + q3res::W, w as u32);
    let ih = c.word(img_ + img::H) as i32;
    let h = yi_pow2_ceil(c, ih);
    c.set_word(rb + q3res::H, h as u32);
    c.set_word(rb + q3res::LIST, img_);
    let size: i32 = match c.word(rb + q3res::PSM) {
        20 => w.wrapping_mul(h) / 8,
        19 => w.wrapping_mul(h) / 4,
        2 => w.wrapping_mul(h) / 2,
        0 | 1 => w.wrapping_mul(h),
        _ => {
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageRmanEntryAssertName.into(), g_YiImageRmanColorModeMsg.into()]);
            return 0;
        }
    };
    let alloc_psm = c.word(rb + q3res::PSM) as i32;
    let bp = yi_image_alloc_vram(c, size as u32, alloc_psm);
    c.set_word(rb + q3res::BP, bp);
    if c.word(rb + q3res::BP) == 0xFFFF_FFFF {
        yi_image_dumpall(c, s);
        call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageRmanEntryAssertName.into(), g_YiImageGsMemOverflowMsg.into()]);
    }
    let bp = c.word(rb + q3res::BP);
    c.set_word(img_ + img::BP, bp);
    let tbw = c.word(rb + q3res::TBW) as u16;
    c.set_u16(img_ + img::TBW, tbw);
    let psm_now = c.word(rb + q3res::PSM) as u16;
    c.set_u16(img_ + img::PSM, psm_now);
    c.set_int(img_ + img::Y, 0);
    c.set_int(img_ + img::X, 0);
    c.set_int(img_ + img::RES, n as i32);
    c.set_int(s + render::RES_COUNT, n.wrapping_add(1) as i32);
    1
}

pub fn yi_image_rect_free(c: &mut Ctx, r: u32, list: u32, img_: u32) -> i32 {
    let x0 = c.int(img_ + img::X);
    let y0 = c.int(img_ + img::Y);
    let x1 = (x0 as u32).wrapping_add(c.word(img_ + img::W)).wrapping_sub(1) as i32;
    let y1 = (y0 as u32).wrapping_add(c.word(img_ + img::H)).wrapping_sub(1) as i32;
    if (x1 as u32) >= c.word(r + q3res::W) || (y1 as u32) >= c.word(r + q3res::H) {
        return 0;
    }
    if x0 < 0 || y0 < 0 {
        return 0;
    }
    let w = c.word(img_ + img::W);
    if yi_is_pow2(c, w as i32) != 0 && urem(c.word(img_ + img::X), w) != 0 {
        return 0;
    }
    let h = c.word(img_ + img::H);
    if yi_is_pow2(c, h as i32) != 0 && urem(c.word(img_ + img::Y), h) != 0 {
        return 0;
    }
    let mut p = list;
    while p != 0 {
        if p == img_ {
            p = c.word(p + img::NEXT);
            continue;
        }
        let px0 = c.int(p + img::X);
        let py0 = c.int(p + img::Y);
        let px1 = (px0 as u32).wrapping_add(c.word(p + img::W)).wrapping_sub(1) as i32;
        let py1 = (py0 as u32).wrapping_add(c.word(p + img::H)).wrapping_sub(1) as i32;
        let across_x = (x0 >= px0 && x0 <= px1) || (x1 >= px0 && x1 <= px1) || (px0 >= x0 && px0 <= x1) || (px1 >= x0 && px1 <= x1);
        let across_y = (y0 >= py0 && y0 <= py1) || (y1 >= py0 && y1 <= py1) || (py0 >= y0 && py0 <= y1) || (py1 >= y0 && py1 <= y1);
        if across_x && across_y {
            break;
        }
        p = c.word(p + img::NEXT);
    }
    (p == 0) as i32
}

pub fn yi_image_rman_serch(c: &mut Ctx, s: u32, r: u32, img_: u32) -> i32 {
    let _ = s;
    let mut p = c.word(r + q3res::LIST);
    while p != 0 {
        let x = (c.int(p + img::X) as u32).wrapping_add(c.word(p + img::W)) as i32;
        c.set_int(img_ + img::X, x);
        let y = c.int(p + img::Y);
        c.set_int(img_ + img::Y, y);
        let list = c.word(r + q3res::LIST);
        if yi_image_rect_free(c, r, list, img_) != 0 {
            return 1;
        }

        let x = c.int(p + img::X);
        c.set_int(img_ + img::X, x);
        let y = (c.int(p + img::Y) as u32).wrapping_add(c.word(p + img::H)) as i32;
        c.set_int(img_ + img::Y, y);
        let list = c.word(r + q3res::LIST);
        if yi_image_rect_free(c, r, list, img_) != 0 {
            return 1;
        }

        let x = (c.int(p + img::X) as u32).wrapping_sub(c.word(img_ + img::W)) as i32;
        c.set_int(img_ + img::X, x);
        let y = c.int(p + img::Y);
        c.set_int(img_ + img::Y, y);
        let list = c.word(r + q3res::LIST);
        if yi_image_rect_free(c, r, list, img_) != 0 {
            return 1;
        }

        let x = c.int(p + img::X);
        c.set_int(img_ + img::X, x);
        let y = (c.int(p + img::Y) as u32).wrapping_sub(c.word(img_ + img::H)) as i32;
        c.set_int(img_ + img::Y, y);
        let list = c.word(r + q3res::LIST);
        if yi_image_rect_free(c, r, list, img_) != 0 {
            return 1;
        }

        p = c.word(p + img::NEXT);
    }
    c.set_int(img_ + img::X, 0);
    let y = (c.word(r + q3res::H)).wrapping_sub(c.word(img_ + img::H)) as i32;
    c.set_int(img_ + img::Y, y);
    let list = c.word(r + q3res::LIST);
    if yi_image_rect_free(c, r, list, img_) != 0 {
        return 1;
    }
    let x = (c.word(r + q3res::W)).wrapping_sub(c.word(img_ + img::W)) as i32;
    c.set_int(img_ + img::X, x);
    let y = (c.word(r + q3res::H)).wrapping_sub(c.word(img_ + img::H)) as i32;
    c.set_int(img_ + img::Y, y);
    let list = c.word(r + q3res::LIST);
    (yi_image_rect_free(c, r, list, img_) != 0) as i32
}

pub fn yi_image_dumpall(c: &mut Ctx, s: u32) -> i32 {
    let mut i: u32 = 0;
    while i < c.word(s + render::RES_COUNT) {
        let rb = res_at(s, i);
        let mut k: u32 = 0;
        while c.word(g_YiPsmNameTable + k * 8) != 0 {
            if c.word(rb + q3res::PSM) == c.word(g_YiPsmNameTable + k * 8 + 4) {
                break;
            }
            k += 1;
        }
        let name = c.word(g_YiPsmNameTable + k * 8);
        let bp = c.word(rb + q3res::BP).wrapping_shl(6);
        call::<i32>(c, F_printf, &[g_YiImageDumpModeFmt.into(), name.into(), bp.into()]);
        let mut used: u32 = 0;
        let mut o = c.word(rb + q3res::LIST);
        while o != 0 {
            call::<i32>(c, F_printf, &[g_YiImageDumpNameFmt.into(), (o + img::NAME).into()]);
            let x = c.int(o + img::X);
            let y = c.int(o + img::Y);
            let w = c.word(o + img::W);
            let h = c.word(o + img::H);
            call::<i32>(c, F_printf, &[g_YiImageDumpRectFmt.into(), x.into(), y.into(), w.into(), h.into()]);
            let cbp = c.word(o + img::CBP).wrapping_shl(6);
            let csa = c.u16(o + img::CSA);
            call::<i32>(c, F_printf, &[g_YiImageDumpClutFmt.into(), cbp.into(), csa.into()]);
            used = used.wrapping_add(c.word(o + img::W).wrapping_mul(c.word(o + img::H)));
            o = c.word(o + img::NEXT);
        }
        let total = c.word(rb + q3res::W).wrapping_mul(c.word(rb + q3res::H));
        let pct = fdiv(used as f32, total as f32);
        call::<i32>(c, F_printf, &[g_YiImageDumpTotalFmt.into(), dbl(fmul(pct, 100.0))]);
        i += 1;
    }
    0
}

pub fn yi_image_readonly_tim2(c: &mut Ctx, unused: u32, name: u32, img_: u32) -> u32 {
    let _ = unused;
    // Stack layout: Tim2Img 0 (0x50 bytes), path 0x50 (0x560 bytes).
    with_stack(c, 0x50 + 0x560, |c, tim| {
        let path = tim + 0x50;
        yi_image_reset_entry(c, img_);
        call::<i32>(c, F_sprintf, &[path.into(), g_YiImageHostPathFmt.into(), name.into()]);
        let fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
        if fd < 0 {
            set_flags(c, img_, 2);
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTimAssertName.into(), g_YiImageFileMissingFmt.into(), path.into()]);
            return 0xFFFF_FFFF;
        }
        call::<i32>(c, F_sceRead, &[fd.into(), (tim + tim2::FILE_HDR).into(), tim2::FILE_HDR_SIZE.into()]);
        if c.u16(tim + tim2::PICTURE_COUNT) != 0 {
            call::<i32>(c, F_sceRead, &[fd.into(), (tim + tim2::PIC).into(), tim2::PIC_SIZE.into()]);
            if c.u16(tim + tim2::PIC_HEADER_SIZE) as u32 != tim2::PIC_SIZE {
                call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTim2AssertNameA.into(), g_YiImageTim2InvalidParamMsg.into()]);
            }
            let image_size = c.word(tim + tim2::PIC_IMAGE_SIZE);
            let tex = call::<u32>(c, F_yiMalloc, &[image_size.into()]);
            c.set_word(img_ + img::TEX_DATA, tex);
            if c.word(tim + tim2::PIC_IMAGE_SIZE) != 0 {
                let dst = c.word(img_ + img::TEX_DATA);
                let size = c.word(tim + tim2::PIC_IMAGE_SIZE);
                call::<i32>(c, F_sceRead, &[fd.into(), dst.into(), size.into()]);
            }
            let width = c.u16(tim + tim2::PIC_WIDTH) as u32;
            c.set_word(img_ + img::W, width);
            let height = c.u16(tim + tim2::PIC_HEIGHT) as u32;
            c.set_word(img_ + img::H, height);
            let image_type = (c.u8(tim + tim2::PIC_IMAGE_TYPE) & 0x7F) as u32;
            let psm_v = c.word(g_YiTim2ImagePsmTable + image_type * 4);
            c.set_u16(img_ + img::PSM, psm_v as u16);

            let clut_type = c.u8(tim + tim2::PIC_CLUT_TYPE);
            if clut_type & 0x1F != 0 {
                c.set_u16(img_ + img::CLUT_FLAG, 1);
                let clut_psm = c.word(g_YiTim2ClutPsmTable + ((clut_type & 0x1F) as u32) * 4);
                c.set_u16(img_ + img::CLUT_PSM, clut_psm as u16);
                let mut clut: u32 = 0;
                if c.word(tim + tim2::PIC_CLUT_SIZE) != 0 {
                    let clut_size = c.word(tim + tim2::PIC_CLUT_SIZE);
                    let data = call::<u32>(c, F_yiMalloc, &[clut_size.into()]);
                    c.set_word(img_ + img::CLUT_DATA, data);
                    clut = c.word(img_ + img::CLUT_DATA);
                    call::<i32>(c, F_sceRead, &[fd.into(), clut.into(), clut_size.into()]);
                }
                if c.u16(img_ + img::CLUT_PSM) != 0 {
                    set_flags(c, img_, 2);
                    call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTim2AssertNameB.into(), g_YiImageTim2ClutModeMsg.into()]);
                }
                match c.u16(img_ + img::PSM) {
                    0x14 => {
                        for i in 0..0x10u32 {
                            if c.u8(clut + i * 4 + 3) == 0 {
                                set_flags(c, img_, 1);
                                break;
                            }
                        }
                    }
                    0x13 => {
                        for i in 0..0x100u32 {
                            if c.u8(clut + i * 4 + 3) == 0 {
                                set_flags(c, img_, 1);
                                break;
                            }
                        }
                    }
                    _ => {
                        let psm_now = c.u16(img_ + img::PSM) as u32;
                        call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTim2AssertNameB.into(), g_YiImageTim2ClutModeFmt.into(), psm_now.into(), (clut_type as u32).into()]);
                        return 0xFFFF_FFFF;
                    }
                }
            }
        }
        call::<i32>(c, F_sceClose, &[fd.into()]);
        0
    })
}

pub fn yi_image_read_tim1_file(c: &mut Ctx, unused: u32, name: u32, img_: u32) -> u32 {
    let _ = unused;
    // Stack layout: hdr 0 (8 bytes), clutHdr 8 (16), imgHdr 24 (16), path 40 (256), clutBuf 296 (512), tmp 808 (32).
    with_stack(c, 840, |c, base| {
        let hdr = base;
        let clut_hdr = base + 8;
        let img_hdr = base + 24;
        let path = base + 40;
        let clut_buf = base + 296;
        let tmp = base + 808;
        let work = g_YiTimClutWork;

        yi_image_reset_entry(c, img_);
        call::<i32>(c, F_sprintf, &[path.into(), g_YiImageHostPathFmt.into(), name.into()]);
        let fd = call::<i32>(c, F_sceOpen, &[path.into(), 1i32.into()]);
        if fd < 0 {
            set_flags(c, img_, 2);
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTimAssertName.into(), g_YiImageFileMissingFmt.into(), path.into()]);
            return 0xFFFF_FFFF;
        }
        call::<i32>(c, F_sceRead, &[fd.into(), hdr.into(), 8i32.into()]);
        if c.word(hdr) == 0x324D_4954 {
            call::<i32>(c, F_sceClose, &[fd.into()]);
            return 0xFFFF_FFFF;
        }
        let bits = c.word(hdr + 4);
        let pmode = bits & 7;
        let cf = (bits >> 3) & 1;
        let mut clut_size: i32 = 0;
        if cf == 1 {
            call::<i32>(c, F_sceRead, &[fd.into(), clut_hdr.into(), 0xCi32.into()]);
            call::<()>(c, F_FlushCache, &[0i32.into()]);
            clut_size = c.int(clut_hdr).wrapping_sub(0xC);
            call::<i32>(c, F_sceRead, &[fd.into(), clut_buf.into(), clut_size.into()]);
            call::<()>(c, F_FlushCache, &[0i32.into()]);
            for i in 0..clut_size / 2 {
                let k = i as u32;
                let v = c.u16(clut_buf + k * 2) as u32;
                let e = work + k * 4;
                c.set_u8(e, ((v & 0x1F) << 3) as u8);
                c.set_u8(e + 1, (((v >> 5) & 0x1F) << 3) as u8);
                c.set_u8(e + 2, (((v >> 10) & 0x1F) << 3) as u8);
                if (v >> 15) & 1 == 1 {
                    c.set_u8(e + 3, 0);
                    set_flags(c, img_, 1);
                } else {
                    c.set_u8(e + 3, 0x80);
                }
            }
            for i in 0..clut_size / 64 {
                let k = (i as u32) * 32;
                for j in 0..8u32 {
                    let v = c.word(work + (k + 8 + j) * 4);
                    c.set_word(tmp + j * 4, v);
                }
                for j in 0..8u32 {
                    let v = c.word(work + (k + 16 + j) * 4);
                    c.set_word(work + (k + 8 + j) * 4, v);
                }
                for j in 0..8u32 {
                    let v = c.word(tmp + j * 4);
                    c.set_word(work + (k + 16 + j) * 4, v);
                }
            }
        }
        let alloc_size = clut_size.wrapping_mul(2);
        let data = call::<u32>(c, F_yiMalloc, &[alloc_size.into()]);
        c.set_word(img_ + img::CLUT_DATA, data);
        let dst = c.word(img_ + img::CLUT_DATA);
        call::<u32>(c, F_memcpy, &[dst.into(), work.into(), (alloc_size as u32).into()]);
        call::<i32>(c, F_sceRead, &[fd.into(), img_hdr.into(), 0xCi32.into()]);
        let img_size = c.int(img_hdr).wrapping_sub(0xC);
        let tex = call::<u32>(c, F_yiMalloc, &[img_size.into()]);
        c.set_word(img_ + img::TEX_DATA, tex);
        let tex = c.word(img_ + img::TEX_DATA);
        call::<i32>(c, F_sceRead, &[fd.into(), tex.into(), img_size.into()]);
        call::<i32>(c, F_sceClose, &[fd.into()]);
        let width = c.u16(img_hdr + 8) as u32;
        c.set_word(img_ + img::W, width);
        let height = c.u16(img_hdr + 10) as u32;
        c.set_word(img_ + img::H, height);
        match pmode {
            0 => {
                c.set_u16(img_ + img::PSM, psm::T4 as u16);
                let w = c.word(img_ + img::W).wrapping_mul(4);
                c.set_word(img_ + img::W, w);
            }
            1 => {
                c.set_u16(img_ + img::PSM, psm::T8 as u16);
                let w = c.word(img_ + img::W).wrapping_mul(2);
                c.set_word(img_ + img::W, w);
            }
            2 => {
                c.set_u16(img_ + img::PSM, psm::CT16 as u16);
            }
            3 => {
                c.set_u16(img_ + img::PSM, psm::CT24 as u16);
                let w = (c.word(img_ + img::W) / 3).wrapping_mul(2);
                c.set_word(img_ + img::W, w);
            }
            _ => {
                call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageLoadTim1AssertName.into(), g_YiImageTim1ColorModeMsg.into()]);
            }
        }
        0
    })
}

pub fn yi_image_readonly_tim1(c: &mut Ctx, s: u32, img_: u32) -> i32 {
    with_stack(c, 0x60, |c, buf| {
        if yi_image_rman_entry(c, s, img_) == 0 {
            set_flags(c, img_, 2);
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageReadTim2AssertName.into(), g_YiImageAllocErrorMsg.into()]);
            return -1;
        }
        let bp = c.word(img_ + img::BP) as i16;
        let tbw = c.u16(img_ + img::TBW) as i16;
        let psm_v = c.u16(img_ + img::PSM) as i16;
        let x = c.int(img_ + img::X) as i16;
        let y = c.int(img_ + img::Y) as i16;
        let w = c.word(img_ + img::W) as i16;
        let h = c.word(img_ + img::H) as i16;
        call::<i32>(c, F_sceGsSetDefLoadImage, &[buf.into(), bp.into(), tbw.into(), psm_v.into(), x.into(), y.into(), w.into(), h.into()]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        let tex = c.word(img_ + img::TEX_DATA);
        call::<i32>(c, F_sceGsExecLoadImage, &[buf.into(), tex.into()]);
        let clut = c.word(img_ + img::CLUT_DATA);
        yi_image_alloc_upload_clut(c, s, img_, clut);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        yi_image_build_tex_regs(c, s, img_);
        set_flags(c, img_, 0x10);
        0
    })
}

pub fn yi_image_upload(c: &mut Ctx, s: u32, img_: u32) -> i32 {
    with_stack(c, 0x60, |c, buf| {
        if yi_image_rman_foecrentry(c, s, img_) == 0 {
            set_flags(c, img_, 2);
            call::<()>(c, F_yiAssert, &[0i32.into(), g_YiImageReadTim2AssertName.into(), g_YiImageAllocErrorMsg.into()]);
            return -1;
        }
        let bp = c.word(img_ + img::BP) as i16;
        let tbw = c.u16(img_ + img::TBW) as i16;
        let psm_v = c.u16(img_ + img::PSM) as i16;
        let x = c.int(img_ + img::X) as i16;
        let y = c.int(img_ + img::Y) as i16;
        let w = c.word(img_ + img::W) as i16;
        let h = c.word(img_ + img::H) as i16;
        call::<i32>(c, F_sceGsSetDefLoadImage, &[buf.into(), bp.into(), tbw.into(), psm_v.into(), x.into(), y.into(), w.into(), h.into()]);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        let tex = c.word(img_ + img::TEX_DATA);
        call::<i32>(c, F_sceGsExecLoadImage, &[buf.into(), tex.into()]);
        let clut = c.word(img_ + img::CLUT_DATA);
        yi_image_alloc_upload_clut(c, s, img_, clut);
        yi_image_build_tex_regs(c, s, img_);
        set_flags(c, img_, 0x10);
        0
    })
}

pub fn yi_image_duplicate_pixel_pairs(c: &mut Ctx, s: u32, img_: u32) -> i32 {
    let _ = s;
    match c.u16(img_ + img::PSM) {
        0 => {}
        0x14 => {
            let mut p = c.word(img_ + img::TEX_DATA);
            let mut y: u32 = 0;
            while y < c.word(img_ + img::H) {
                let mut x: u32 = 0;
                while x < c.word(img_ + img::W) / 2 {
                    let b = c.u8(p) as u32;
                    c.set_u8(p, ((b << 4) | (b & 0xF)) as u8);
                    x += 1;
                    p += 1;
                }
                y += 1;
            }
        }
        0x13 => {
            let mut p = c.word(img_ + img::TEX_DATA);
            let mut y: u32 = 0;
            while y < c.word(img_ + img::H) {
                let mut x: u32 = 0;
                while x < c.word(img_ + img::W) / 2 {
                    let b = c.u8(p);
                    c.set_u8(p + 1, b);
                    x += 1;
                    p += 2;
                }
                y += 1;
            }
        }
        _ => {}
    }
    0
}

pub fn func_00180370(_c: &mut Ctx) {}

pub fn yi_image_pack_half_width(c: &mut Ctx, s: u32, img_: u32) {
    let _ = s;
    let size = c.word(img_ + img::H).wrapping_mul(c.word(img_ + img::W)) as i32;
    let buf: u32;
    match c.u16(img_ + img::PSM) {
        0 => return,
        0x14 => {
            buf = call::<u32>(c, F_yiMalloc, &[(size / 4).into()]);
            let mut dst = buf;
            let mut p = c.word(img_ + img::TEX_DATA);
            let mut y: u32 = 0;
            while y < c.word(img_ + img::H) {
                let mut x: u32 = 0;
                while x < c.word(img_ + img::W) / 4 {
                    let c0 = c.u8(p) & 0xF;
                    p += 1;
                    let c1 = c.u8(p) & 0xF;
                    p += 1;
                    c.set_u8(dst, c0 | c1.wrapping_shl(4));
                    dst += 1;
                    x += 1;
                }
                y += 1;
            }
        }
        0x13 => {
            buf = call::<u32>(c, F_yiMalloc, &[(size / 2).into()]);
            let mut dst = buf;
            let mut p = c.word(img_ + img::TEX_DATA);
            let mut y: u32 = 0;
            while y < c.word(img_ + img::H) {
                let mut x: u32 = 0;
                while x < c.word(img_ + img::W) / 2 {
                    let v = c.u8(p);
                    c.set_u8(dst, v);
                    p += 2;
                    dst += 1;
                    x += 1;
                }
                y += 1;
            }
        }
        _ => return,
    }
    let old = c.word(img_ + img::TEX_DATA);
    call::<()>(c, F_yiFree, &[old.into()]);
    c.set_word(img_ + img::TEX_DATA, buf);
    let w = c.word(img_ + img::W) / 2;
    c.set_word(img_ + img::W, w);
    set_flags(c, img_, 0x100);
}

pub fn func_00180520(_c: &mut Ctx) {}

pub fn yi_image_upload_by_ref_count(c: &mut Ctx, s: u32) -> i32 {
    let mut i: u32 = 0;
    while i < c.word(s + render::IMAGE_COUNT) {
        let mut max_val: u32 = 0;
        let mut best: u32 = 0;
        let mut j: u32 = 0;
        while j < c.word(s + render::IMAGE_COUNT) {
            let o = image_at(c, s, j);
            if (c.word(o + img::FLAGS) & 0x10) == 0 {
                let rc = c.word(o + img::REFERENCE_COUNT);
                if max_val < rc {
                    max_val = rc;
                    best = j;
                }
            }
            j += 1;
        }
        if max_val == 0 {
            break;
        }
        let target = image_at(c, s, best);
        yi_image_readonly_tim1(c, s, target);
        i += 1;
    }
    0
}

game! {
    F_yiImage_GSSInit => yi_image_gss_init(i32, i32);
    F_yiImage_AllocVram => yi_image_alloc_vram(u32, i32) -> u32;
    F_yiVramIsRegion1PartlyUsed => yi_vram_is_region1_partly_used() -> i32;
    F_yiVramSetLimit => yi_vram_set_limit(i32);
    F_yiImage_printusemem => yi_image_printusemem(u32);
    F_yiVramAlloc => yi_vram_alloc(i32) -> i32;
    F_yiImageVramAlloc => yi_image_vram_alloc(u32) -> i32;
    F_yiImageTakeLastPage => yi_image_take_last_page(u32, u32) -> i32;
    F_yiImage_SetClutRange => yi_image_set_clut_range(i32, i32);
    F_yiImage_AllocUploadClut => yi_image_alloc_upload_clut(u32, u32, u32) -> i32;
    F_yiImage_GetClutNext => yi_image_get_clut_next() -> u32;
    F_yiImage_GSmallocclut => yi_image_gsmalloclut(i32) -> i32;
    F_yiImage_ResetEntry => yi_image_reset_entry(u32);
    F_yiLog2Ceil16 => yi_log2_ceil16(i32) -> i32;
    F_yiIsPow2 => yi_is_pow2(i32) -> i32;
    F_yiImage_SizeToRegionMask => yi_image_size_to_region_mask(i32) -> i32;
    F_yiImage_WidthToTbw => yi_image_width_to_tbw(i32) -> i32;
    F_yiImage_BuildTexRegs => yi_image_build_tex_regs(u32, u32);
    F_yiImageRman_entry => yi_image_rman_entry(u32, u32) -> i32;
    F_yiPow2Ceil => yi_pow2_ceil(i32) -> i32;
    F_yiImageRman_foecrentry => yi_image_rman_foecrentry(u32, u32) -> i32;
    F_yiImageRectFree => yi_image_rect_free(u32, u32, u32) -> i32;
    F_yiImageRman_serch => yi_image_rman_serch(u32, u32, u32) -> i32;
    F_yiImage_dumpall => yi_image_dumpall(u32) -> i32;
    F_yiImage_readonlyTIM2 => yi_image_readonly_tim2(u32, u32, u32) -> u32;
    F_yiImage_ReadTim1File => yi_image_read_tim1_file(u32, u32, u32) -> u32;
    F_yiImage_readonlyTIM1 => yi_image_readonly_tim1(u32, u32) -> i32;
    F_yiImage_Upload => yi_image_upload(u32, u32) -> i32;
    F_yiImage_DuplicatePixelPairs => yi_image_duplicate_pixel_pairs(u32, u32) -> i32;
    F_func_00180370 => func_00180370();
    F_yiImage_PackHalfWidth => yi_image_pack_half_width(u32, u32);
    F_func_00180520 => func_00180520();
    F_yiImage_UploadByRefCount => yi_image_upload_by_ref_count(u32) -> i32;
}
