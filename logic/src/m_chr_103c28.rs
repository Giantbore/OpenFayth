//! Chr texture upload: VRAM bases, offset-table relocation, TIM source and view, TIM to texture buffers, GS transfer.
use crate::prelude::*;

mod tim_header {
    pub const MAGIC: u32 = 0x0;
    pub const FLAGS: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
}

mod tim_view {
    pub const FLAGS: u32 = 0x0;
    pub const PALETTE: u32 = 0x4;
    pub const COLORS: u32 = 0x8;
    pub const IMAGE: u32 = 0xc;
    pub const PIXELS: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
}

mod tim_block {
    pub const BYTES: u32 = 0x0;
    pub const RECT: u32 = 0x4;
    pub const SIZE: u32 = 0xc;
}

mod tim_rect {
    pub const WIDTH_WORDS: u32 = 0x4;
    pub const HEIGHT: u32 = 0x6;
}

mod tex {
    pub const CBP: u32 = 0x0;
    pub const TBP: u32 = 0x2;
    pub const STRIDE: u32 = 0x4;
    pub const BPP: u32 = 0x6;
    pub const CLUT_H: u32 = 0x7;
    pub const IMG_BUF: u32 = 0x8;
    pub const CLUT_BUF: u32 = 0xc;
    pub const IMG_DMA: u32 = 0x10;
    pub const CLUT_DMA: u32 = 0x70;
    pub const TEX_W: u32 = 0xd0;
    pub const TEX_H: u32 = 0xd2;
    pub const SRC_W: u32 = 0xd4;
    pub const SRC_H: u32 = 0xd6;
}

mod chr {
    pub const NAME: u32 = 0x4;
}

pub fn ch_tex_set_vram_bases(c: &mut Ctx, texture_base: i32, palette_base: i32) {
    c.set_int(g_ChrTexTbp, texture_base);
    c.set_int(g_ChrTexCbp, palette_base);
}

pub fn ch_reloc_offset_table(c: &mut Ctx, p: u32) -> u32 {
    let mut i: u32 = 1;
    while i <= c.word(p) {
        let a = p.wrapping_add(i.wrapping_mul(4));
        // offsets to addresses: DISC_ADDR(p) is p itself
        let v = c.word(a).wrapping_add(p);
        c.set_word(a, v);
        i = i.wrapping_add(1);
    }
    c.word(p)
}

pub fn ch_tim_set_source(c: &mut Ctx, tim: u32) {
    c.set_word(g_ChrTimHeader, tim);
}

pub fn ch_tim_get_view(c: &mut Ctx, out: u32) -> u32 {
    let hdr = c.word(g_ChrTimHeader);
    let mut block = hdr.wrapping_add(tim_header::SIZE);
    if c.int(hdr + tim_header::MAGIC) != 0x10 {
        call::<()>(c, F_func_002EA328, &[(-1i32).into()]);
    }
    let flags = c.int(hdr + tim_header::FLAGS);
    c.set_int(out + tim_view::FLAGS, flags);
    if (flags & 8) != 0 {
        c.set_word(out + tim_view::PALETTE, block + tim_block::RECT);
        c.set_word(out + tim_view::COLORS, block + tim_block::SIZE);
        let bytes = c.int(block + tim_block::BYTES) as u32;
        block = block.wrapping_add(bytes);
    }
    c.set_word(out + tim_view::IMAGE, block + tim_block::RECT);
    c.set_word(out + tim_view::PIXELS, block + tim_block::SIZE);
    out
}

pub fn ch_tex_init_from_tim(c: &mut Ctx, tex: u32, tim_addr: u32) {
    ch_tim_set_source(c, tim_addr);
    with_stack(c, tim_view::SIZE, |c, rp| {
        ch_tim_get_view(c, rp);
        let mut psm: i32 = 0;
        let flags = c.int(rp + tim_view::FLAGS);
        let image = c.word(rp + tim_view::IMAGE);
        match flags & 7 {
            0 => {
                let w = c.i16(image + tim_rect::WIDTH_WORDS) as i32 * 4;
                c.set_u8(tex + tex::BPP, 4);
                psm = 0x14;
                c.set_u16(tex + tex::SRC_W, w as u16);
            }
            1 => {
                let w = c.i16(image + tim_rect::WIDTH_WORDS) as i32 * 2;
                c.set_u8(tex + tex::BPP, 8);
                psm = 0x13;
                c.set_u16(tex + tex::SRC_W, w as u16);
            }
            _ => {}
        }
        let tbp = c.int(g_ChrTexTbp) as u16;
        c.set_u16(tex + tex::TBP, tbp);
        let cbp = c.int(g_ChrTexCbp) as u16;
        c.set_u16(tex + tex::CBP, cbp);
        let src_h = c.u16(image + tim_rect::HEIGHT);
        c.set_u16(tex + tex::SRC_H, src_h);
        c.set_u16(tex + tex::TEX_W, 1);
        c.set_u16(tex + tex::TEX_H, 1);
        while c.u16(tex + tex::TEX_W) < c.u16(tex + tex::SRC_W) {
            let v = c.u16(tex + tex::TEX_W) << 1;
            c.set_u16(tex + tex::TEX_W, v);
        }
        while c.u16(tex + tex::TEX_H) < c.u16(tex + tex::SRC_H) {
            let v = c.u16(tex + tex::TEX_H) << 1;
            c.set_u16(tex + tex::TEX_H, v);
        }
        let bpp = c.i8(tex + tex::BPP);
        let tex_w = c.u16(tex + tex::TEX_W);
        if bpp == 4 {
            c.set_u16(tex + tex::STRIDE, tex_w >> 1);
        } else {
            c.set_u16(tex + tex::STRIDE, tex_w);
        }
        let stride = c.u16(tex + tex::STRIDE) as i32;
        let src_h_i = c.u16(tex + tex::SRC_H) as i32;
        let size = stride.wrapping_mul(src_h_i);
        let dst = call::<u32>(
            c,
            F_user_malloc,
            &[size.into(), 6i32.into(), g_ChrTexEmptyName.into(), 0x9Ci32.into()],
        );
        c.set_word(tex + tex::IMG_BUF, dst);
        let mut src = c.word(rp + tim_view::PIXELS);
        let tex_w_i = c.u16(tex + tex::TEX_W) as i32;
        let src_w_i = c.u16(tex + tex::SRC_W) as i32;
        if bpp == 4 {
            for i in 0..src_h_i {
                let mut ofs = (i * tex_w_i) / 2;
                for _ in 0..(src_w_i >> 1) {
                    let b = c.u8(src);
                    c.set_u8(dst.wrapping_add(ofs as u32), b);
                    ofs += 1;
                    src = src.wrapping_add(1);
                }
            }
        } else {
            for i in 0..src_h_i {
                let mut ofs = i * tex_w_i;
                for _ in 0..src_w_i {
                    let b = c.u8(src);
                    c.set_u8(dst.wrapping_add(ofs as u32), b);
                    ofs += 1;
                    src = src.wrapping_add(1);
                }
            }
        }
        let stride = c.u16(tex + tex::STRIDE) as i32;
        let tex_h_i = c.u16(tex + tex::TEX_H) as i32;
        let step = stride.wrapping_mul(tex_h_i) / 256;
        let new_tbp = c.int(g_ChrTexTbp).wrapping_add(step);
        c.set_int(g_ChrTexTbp, new_tbp);
        let clut_cnt: i32;
        if bpp == 4 {
            c.set_u8(tex + tex::CLUT_H, 2);
            clut_cnt = 16;
            let new_cbp = c.int(g_ChrTexCbp).wrapping_add(1);
            c.set_int(g_ChrTexCbp, new_cbp);
            let cb = call::<u32>(
                c,
                F_user_malloc,
                &[0x80i32.into(), 6i32.into(), g_ChrTexEmptyName.into(), 0xC3i32.into()],
            );
            c.set_word(tex + tex::CLUT_BUF, cb);
        } else {
            c.set_u8(tex + tex::CLUT_H, 16);
            clut_cnt = 256;
            let new_cbp = c.int(g_ChrTexCbp).wrapping_add(4);
            c.set_int(g_ChrTexCbp, new_cbp);
            let cb = call::<u32>(
                c,
                F_user_malloc,
                &[0x400i32.into(), 6i32.into(), g_ChrTexEmptyName.into(), 0xC8i32.into()],
            );
            c.set_word(tex + tex::CLUT_BUF, cb);
        }
        let cdst = c.word(tex + tex::CLUT_BUF);
        let csrc = c.word(rp + tim_view::COLORS);
        for j in 0..clut_cnt {
            let mut idx = j & 0xE7;
            if (j & 8) != 0 {
                idx += 0x10;
            }
            if (j & 0x10) != 0 {
                idx = (idx + 8) * 4;
            } else {
                idx *= 4;
            }
            let out = cdst.wrapping_add(idx as u32);
            let v = c.i16(csrc.wrapping_add((j as u32).wrapping_mul(2))) as i32;
            c.set_u8(out, ((v & 0x1F) << 3) as u8);
            c.set_u8(out + 1, (((v >> 5) & 0x1F) << 3) as u8);
            c.set_u8(out + 2, ((((v as u16) >> 10) & 0x1F) << 3) as u8);
            // The unconditional alpha overwrite of the C source is the value kept.
            c.set_u8(out + 3, 0x80);
        }
        c.set_u8(cdst + 3, 0);
        let tbp_s = c.i16(tex + tex::TBP);
        let stride_s = (c.u16(tex + tex::STRIDE) as i32 >> 6) as i16;
        let psm_s = psm as i16;
        let w_s = c.i16(tex + tex::TEX_W);
        let h_s = c.i16(tex + tex::TEX_H);
        call::<i32>(
            c,
            F_sceGsSetDefLoadImage,
            &[
                (tex + tex::IMG_DMA).into(),
                tbp_s.into(),
                stride_s.into(),
                psm_s.into(),
                0i16.into(),
                0i16.into(),
                w_s.into(),
                h_s.into(),
            ],
        );
        let cbp_s = c.i16(tex + tex::CBP);
        let clut_h_s = c.i8(tex + tex::CLUT_H) as i16;
        call::<i32>(
            c,
            F_sceGsSetDefLoadImage,
            &[
                (tex + tex::CLUT_DMA).into(),
                cbp_s.into(),
                1i16.into(),
                0i16.into(),
                0i16.into(),
                0i16.into(),
                0x10i16.into(),
                clut_h_s.into(),
            ],
        );
    });
}

pub fn ch_tex_send_to_gs(c: &mut Ctx, p: u32) {
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let img_buf = c.word(p + tex::IMG_BUF);
    call::<i32>(c, F_sceGsExecLoadImage, &[(p + tex::IMG_DMA).into(), img_buf.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let clut_buf = c.word(p + tex::CLUT_BUF);
    call::<i32>(c, F_sceGsExecLoadImage, &[(p + tex::CLUT_DMA).into(), clut_buf.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

pub fn func_001041b8(c: &mut Ctx, chr: u32) -> u32 {
    c.word(chr + chr::NAME)
}

pub fn func_001041c0(_c: &mut Ctx) {}

game! {
    F_Ch_TexSetVramBases => ch_tex_set_vram_bases(i32, i32);
    F_Ch_RelocOffsetTable => ch_reloc_offset_table(u32) -> u32;
    F_Ch_TimSetSource => ch_tim_set_source(u32);
    F_Ch_TimGetView => ch_tim_get_view(u32) -> u32;
    F_Ch_TexInitFromTim => ch_tex_init_from_tim(u32, u32);
    F_Ch_TexSendToGs => ch_tex_send_to_gs(u32);
    F_func_001041B8 => func_001041b8(u32) -> u32;
    F_func_001041C0 => func_001041c0();
}
