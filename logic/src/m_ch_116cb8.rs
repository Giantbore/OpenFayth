//! Chr textures and CLUT palettes: mapping of the texture data, GS upload packets, CLUT copies, specular texture.
use crate::prelude::*;

/// Global s32 variables, whose address is in their name.
const D_0057F6B8: u32 = 0x0057_f6b8;
const D_0057F6BC: u32 = 0x0057_f6bc;
const D_0057F6C0: u32 = 0x0057_f6c0;

/// ChrParamSub.
mod sub {
    pub const MAPPED_BASE: u32 = 0x00;
    pub const LINK_COUNT: u32 = 0x04;
    pub const PALETTE_COUNT: u32 = 0x08;
    pub const IMAGE_COUNT: u32 = 0x0c;
    pub const VERSION: u32 = 0x10;
    pub const LINKS: u32 = 0x14;
    pub const PALETTES: u32 = 0x18;
    pub const IMAGES: u32 = 0x1c;
    pub const ANIMATION: u32 = 0x20;
}

/// ChrParam.
mod param {
    pub const TEXTURES: u32 = 0x14;
}

/// ChrPaletteSource.
mod palette {
    pub const COUNT: u32 = 0x00;
    pub const DATA: u32 = 0x04;
    pub const STRIDE: u32 = 0x08;
}

/// ChrTextureImage.
mod image {
    pub const BLOCKS: u32 = 0x02;
    pub const X: u32 = 0x04;
    pub const Y: u32 = 0x06;
    pub const W: u32 = 0x08;
    pub const H: u32 = 0x0a;
    pub const PSM: u32 = 0x00;
    pub const DATA: u32 = 0x0c;
    pub const STRIDE: u32 = 0x10;
}

/// ChrTextureLink.
mod link {
    pub const IMAGE_INDEX: u32 = 0x00;
    pub const CLUT_INDEX: u32 = 0x01;
    pub const FORMAT: u32 = 0x02;
    pub const WIDTH: u32 = 0x04;
    pub const HEIGHT: u32 = 0x06;
    pub const OFFSETS: u32 = 0x08;
    pub const STRIDE: u32 = 0x10;
}

/// ChrTextureInfo.
mod info {
    pub const CLUT_INDEX: u32 = 0x00;
    pub const IMAGE_INDEX: u32 = 0x02;
    pub const WIDTH: u32 = 0x08;
    pub const HEIGHT: u32 = 0x0a;
    pub const IMAGE_WIDTH: u32 = 0x0c;
    pub const IMAGE_HEIGHT: u32 = 0x0e;
    pub const ALPHA_MODE: u32 = 0x11;
    pub const ALPHA_FIX: u32 = 0x12;
    pub const TEX0: u32 = 0x18;
    pub const STRIDE: u32 = 0x20;
}

/// ChrTextureUpload.
mod upload {
    pub const PK: u32 = 0x00;
    pub const DATA: u32 = 0x60;
    pub const TBW: u32 = 0x64;
    pub const BLOCKS: u32 = 0x66;
    pub const TBP: u32 = 0x6a;
    pub const CLUT_BLOCKS: u32 = 0x6c;
    pub const STRIDE: u32 = 0x70;
}

/// V0GsLoadPk (the GS load packet inside an upload).
mod pk {
    pub const VIF1: u32 = 0x0c;
    pub const GIFTAG: u32 = 0x10;
    pub const BITBLTBUF: u32 = 0x20;
    pub const BITBLTBUF_ADDR: u32 = 0x28;
    pub const TRXPOS: u32 = 0x30;
    pub const TRXPOS_ADDR: u32 = 0x38;
    pub const TRXREG: u32 = 0x40;
    pub const TRXREG_ADDR: u32 = 0x48;
    pub const TRXDIR: u32 = 0x50;
    pub const TRXDIR_ADDR: u32 = 0x58;
    pub const SIZE: u32 = 0x60;
}

/// QwPkt (16 bytes), its DMA tag part.
mod qw {
    pub const TAG: u32 = 0x0;
    pub const ADDRESS: u32 = 0x4;
    pub const VIF: u32 = 0x8;
    pub const STRIDE: u32 = 0x10;
}

/// The specular texture data file (TexDataHdr).
mod tex_hdr {
    pub const VIF1: u32 = 0x7fec;
    pub const GIF: u32 = 0x7ff0;
}

/// ChrClut.
mod clut {
    pub const COPY: u32 = 0x0;
    pub const SOURCE: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
    pub const COUNT: u32 = 0xc;
    pub const STRIDE: u32 = 0x10;
}

/// Chr.
mod chr {
    pub const NAME: u32 = 0x004;
    pub const PARAM: u32 = 0x1d0;
    pub const WORK6E8: u32 = 0x6e8;
    pub const TEXTURE_LINKS: u32 = 0x6ec;
    pub const CLUT_UPLOADS: u32 = 0x6f0;
    pub const CLUT_COUNT: u32 = 0x6f4;
    pub const CLUT_BLOCKS: u32 = 0x6f6;
    pub const IMAGE_UPLOADS: u32 = 0x6f8;
    pub const IMAGE_COUNT: u32 = 0x6fc;
    pub const IMAGE_BLOCKS: u32 = 0x6fe;
    pub const TEXTURE_LINK_COUNT: u32 = 0x700;
    pub const TEXTURE_ANIM: u32 = 0x708;
    pub const TEXTURE_ANIM_SLOT: u32 = 0x70c;
    pub const CLUTS: u32 = 0x710;
    pub const CLUT_ENABLED: u32 = 0x714;
}

/// Bit fields of the 64-bit GS words: (low bit, width).
mod gs {
    pub const NLOOP: (u32, u32) = (0, 15);
    pub const EOP: (u32, u32) = (15, 1);
    pub const FLG: (u32, u32) = (58, 2);
    pub const NREG: (u32, u32) = (60, 4);
    pub const REGS0: (u32, u32) = (0, 4);
    pub const DBP: (u32, u32) = (32, 14);
    pub const DBW: (u32, u32) = (48, 6);
    pub const DPSM: (u32, u32) = (56, 6);
    pub const DSAX: (u32, u32) = (32, 11);
    pub const DSAY: (u32, u32) = (48, 11);
    pub const RRW: (u32, u32) = (0, 12);
    pub const RRH: (u32, u32) = (32, 12);
    pub const TBP0: (u32, u32) = (0, 14);
    pub const TBW: (u32, u32) = (14, 6);
    pub const PSM: (u32, u32) = (20, 6);
    pub const TW: (u32, u32) = (26, 4);
    pub const TH: (u32, u32) = (30, 4);
    pub const TCC: (u32, u32) = (34, 1);
    pub const TFX: (u32, u32) = (35, 2);
    pub const CBP: (u32, u32) = (37, 14);
    pub const CPSM: (u32, u32) = (51, 4);
    pub const CSM: (u32, u32) = (55, 1);
    pub const CSA: (u32, u32) = (56, 5);
    pub const CLD: (u32, u32) = (61, 3);
}

/// Address of element `i` of a table whose elements are `stride` bytes long.
fn at(base: u32, i: u32, stride: u32) -> u32 {
    base.wrapping_add(i.wrapping_mul(stride))
}

/// A pointer word of the game's memory moved by `diff` (DISC_MOVE).
fn move_word(c: &mut Ctx, addr: u32, diff: i32) {
    let v = c.word(addr).wrapping_add(diff as u32);
    c.set_word(addr, v);
}

/// C bit-field store into the 64-bit word at `at`: the other bits are kept.
fn put(c: &mut Ctx, at: u32, field: (u32, u32), v: u64) {
    let (lo, width) = field;
    let mask = ((1u64 << width) - 1) << lo;
    let word = c.long(at);
    c.set_long(at, (word & !mask) | ((v << lo) & mask));
}

/// Struct assignment: copies `size` bytes, a multiple of 4. The source is read
/// entirely before the destination is written, as the areas may overlap.
fn copy_struct(c: &mut Ctx, from: u32, to: u32, size: u32) {
    let mut words: Vec<u32> = Vec::new();
    for k in (0..size).step_by(4) {
        words.push(c.word(from + k));
    }
    for (j, v) in words.iter().enumerate() {
        c.set_word(to + 4 * j as u32, *v);
    }
}

/// ChrParam.textures of a Chr.
fn textures_of(c: &Ctx, chr: u32) -> u32 {
    let param = c.word(chr + chr::PARAM);
    c.word(param + param::TEXTURES)
}

fn op_stone(c: &mut Ctx, chr: u32) -> i32 {
    call::<i32>(c, F_op_get_chr_status_stone, &[chr.into()])
}

/// Bytes of a CLUT copy, from its source pointer (the size is in the header before the data).
fn clut_copy_size(c: &Ctx, src: u32) -> i32 {
    (((c.word(src.wrapping_sub(0x10)) & 0x7fff) + 2) << 4) as i32
}

pub fn ch_tex_data_mapping(c: &mut Ctx, s: u32) {
    if s == 0 || c.u16(s + sub::VERSION) < 0x1029 {
        return;
    }
    let diff = s.wrapping_sub(c.word(s + sub::MAPPED_BASE)) as i32;
    if diff == 0 {
        return;
    }
    move_word(c, s + sub::LINKS, diff);
    move_word(c, s + sub::PALETTES, diff);
    move_word(c, s + sub::IMAGES, diff);
    c.set_word(s + sub::MAPPED_BASE, s);
    if c.u16(s + sub::VERSION) >= 0x1126 && c.word(s + sub::ANIMATION) != 0 {
        move_word(c, s + sub::ANIMATION, diff);
    }
    let palette_count = c.u16(s + sub::PALETTE_COUNT) as u32;
    for i in 0..palette_count {
        let data = at(c.word(s + sub::PALETTES), i, palette::STRIDE) + palette::DATA;
        move_word(c, data, diff);
        let d = c.word(data);
        if c.u8(d) == 0 && c.u8(d + 1) == 0xff && c.u8(d + 2) == 0 {
            for k in (0..4).rev() {
                c.set_u8(d + k, 0);
            }
        }
        let d = c.word(data);
        if c.u8(d) == 0xff && c.u8(d + 1) == 0 && c.u8(d + 2) == 0 {
            for k in (0..4).rev() {
                c.set_u8(d + k, 0);
            }
        }
    }
    let image_count = c.u16(s + sub::IMAGE_COUNT) as u32;
    for i in 0..image_count {
        let data = at(c.word(s + sub::IMAGES), i, image::STRIDE) + image::DATA;
        if c.word(data) != 0 {
            move_word(c, data, diff);
        }
    }
}

pub fn sg_gsload_set_base(c: &mut Ctx, t: u32) {
    let tbp = c.u16(t + upload::TBP) as u64;
    put(c, t + upload::PK + pk::BITBLTBUF, gs::DBP, tbp);
}

pub fn ch_texture_upload_pkt_write(c: &mut Ctx, pkt: u32, t: u32) -> u32 {
    c.set_word(pkt + qw::ADDRESS, 0);
    c.set_long(pkt + qw::VIF, 0);
    c.set_word(pkt + qw::TAG, 0x1000_0006);
    let pkt = pkt.wrapping_add(qw::STRIDE);
    // Header first, then 32-byte blocks: the order matters when the two overlap.
    for block in (0..pk::SIZE).step_by(32) {
        let from = t.wrapping_add(upload::PK).wrapping_add(block);
        let values = [c.long(from), c.long(from + 8), c.long(from + 16), c.long(from + 24)];
        for (j, v) in values.iter().enumerate() {
            c.set_long(pkt + block + 8 * j as u32, *v);
        }
    }
    pkt.wrapping_add(6 * qw::STRIDE)
}

pub fn sg_gsload_init_packet(c: &mut Ctx, p: u32, dbw: i32, dpsm: i32, dsax: i32, dsay: i32, rrw: i32, rrh: i32) {
    let _: u32 = call(c, F_memset, &[p.into(), 0.into(), pk::SIZE.into()]);
    c.set_word(p + pk::VIF1, 0x5100_0005);
    let giftag = p + pk::GIFTAG;
    put(c, giftag, gs::NLOOP, 4);
    put(c, giftag, gs::EOP, 1);
    put(c, giftag, gs::FLG, 0);
    put(c, giftag, gs::NREG, 1);
    put(c, giftag + 8, gs::REGS0, 0xe);
    c.set_long(p + pk::BITBLTBUF_ADDR, 0x50);
    put(c, p + pk::BITBLTBUF, gs::DBW, dbw as u64);
    put(c, p + pk::BITBLTBUF, gs::DPSM, dpsm as u64);
    c.set_long(p + pk::TRXPOS_ADDR, 0x51);
    put(c, p + pk::TRXPOS, gs::DSAX, dsax as u64);
    put(c, p + pk::TRXPOS, gs::DSAY, dsay as u64);
    c.set_long(p + pk::TRXREG_ADDR, 0x52);
    put(c, p + pk::TRXREG, gs::RRW, rrw as u64);
    put(c, p + pk::TRXREG, gs::RRH, rrh as u64);
    c.set_long(p + pk::TRXDIR_ADDR, 0x53);
}

pub fn ch_texture_set_image(c: &mut Ctx, h: u32, t: u32) {
    let tbw = c.u16(h + image::W) >> 6;
    c.set_u16(t + upload::TBW, tbw);
    let data = c.word(h + image::DATA);
    c.set_word(t + upload::DATA, data);
    let blocks = c.u16(h + image::BLOCKS);
    c.set_u16(t + upload::BLOCKS, blocks);
    let psm = c.u16(h + image::PSM) as i32;
    let x = c.u16(h + image::X) as i32;
    let y = c.u16(h + image::Y) as i32;
    let w = c.u16(h + image::W) as i32;
    let ht = c.u16(h + image::H) as i32;
    sg_gsload_init_packet(c, t, tbw as i32, psm, x, y, w, ht);
}

pub fn ch_texture_set_clut(c: &mut Ctx, src: u32, t: u32) {
    let count = c.int(src + palette::COUNT);
    let (clut_blocks, rrh): (i32, i32) = if count <= 16 { (1, 2) } else { (4, 16) };
    c.set_int(t + upload::CLUT_BLOCKS, clut_blocks);
    let data = c.word(src + palette::DATA);
    c.set_word(t + upload::DATA, data);
    c.set_u16(t + upload::BLOCKS, clut_blocks as u16);
    sg_gsload_init_packet(c, t, 1, 0, 0, 0, 16, rrh);
}

pub fn ch_texture_set_regs(c: &mut Ctx, src: u32, dst: u32) {
    let clut_index = c.u8(src + link::CLUT_INDEX) as u16;
    c.set_u16(dst + info::CLUT_INDEX, clut_index);
    let image_index = c.u8(src + link::IMAGE_INDEX) as u16;
    c.set_u16(dst + info::IMAGE_INDEX, image_index);
    let width = c.u16(src + link::WIDTH);
    c.set_u16(dst + info::IMAGE_WIDTH, width);
    let height = c.u16(src + link::HEIGHT);
    c.set_u16(dst + info::IMAGE_HEIGHT, height);
    let offsets = c.u16(src + link::OFFSETS);
    c.set_u8(dst + info::ALPHA_MODE, (offsets & 0xff) as u8);
    c.set_u8(dst + info::ALPHA_FIX, (offsets >> 8) as u8);
    c.set_u16(dst + info::HEIGHT, 1);
    c.set_u16(dst + info::WIDTH, 1);
    let mut th: i32 = 0;
    let mut tw: i32 = 0;
    while (c.u16(dst + info::HEIGHT) as i32) < height as i32 {
        let v = c.u16(dst + info::HEIGHT) << 1;
        c.set_u16(dst + info::HEIGHT, v);
        th += 1;
    }
    while (c.u16(dst + info::WIDTH) as i32) < width as i32 {
        let v = c.u16(dst + info::WIDTH) << 1;
        c.set_u16(dst + info::WIDTH, v);
        tw += 1;
    }
    let image_width = c.u16(dst + info::IMAGE_WIDTH) as u64;
    put(c, dst + info::TEX0, gs::TBW, image_width >> 6);
    put(c, dst + info::TEX0, gs::TW, tw as u64);
    put(c, dst + info::TEX0, gs::TH, th as u64);
    let format = c.u16(src + link::FORMAT) as u64;
    put(c, dst + info::TEX0, gs::PSM, format);
    put(c, dst + info::TEX0, gs::TCC, 1);
    put(c, dst + info::TEX0, gs::TFX, 0);
    put(c, dst + info::TEX0, gs::CPSM, 0);
    put(c, dst + info::TEX0, gs::CSM, 0);
    put(c, dst + info::TEX0, gs::CSA, 0);
    put(c, dst + info::TEX0, gs::CLD, 1);
}

pub fn ch_texture_get_clut_uploads(c: &mut Ctx) -> u32 {
    c.word(g_ChrTexClutUploads)
}

pub fn func_00117340(c: &mut Ctx) -> i32 {
    c.int(D_0057F6BC)
}

pub fn ch_texture_get_image_uploads(c: &mut Ctx) -> u32 {
    c.word(g_ChrTexImageUploads)
}

pub fn func_00117360(c: &mut Ctx) -> i32 {
    c.int(D_0057F6B8)
}

pub fn func_00117370(c: &mut Ctx) -> i32 {
    c.int(D_0057F6C0)
}

pub fn ch_texture_re_mapping(c: &mut Ctx, chr: u32) {
    let s = textures_of(c, chr);
    if s == 0 || c.u16(s + sub::VERSION) < 0x1029 {
        return;
    }
    let work = c.word(chr + chr::WORK6E8);
    if work == 0 {
        return;
    }
    let link_count = c.u16(s + sub::LINK_COUNT) as u32;
    let palette_count = c.u16(s + sub::PALETTE_COUNT) as u32;
    let i = link_count.wrapping_mul(info::STRIDE);
    let n = palette_count.wrapping_mul(upload::STRIDE);
    let clut_uploads = work.wrapping_add(i);
    c.set_word(chr + chr::CLUT_UPLOADS, clut_uploads);
    c.set_u16(chr + chr::CLUT_COUNT, palette_count as u16);
    let image_count = c.u16(s + sub::IMAGE_COUNT);
    c.set_u16(chr + chr::IMAGE_COUNT, image_count);
    c.set_word(g_ChrTexClutUploads, clut_uploads);
    c.set_word(chr + chr::TEXTURE_LINKS, work);
    let image_uploads = n.wrapping_add(clut_uploads);
    c.set_word(g_ChrTexImageUploads, image_uploads);
    c.set_word(chr + chr::IMAGE_UPLOADS, image_uploads);
    c.set_int(chr + chr::TEXTURE_LINK_COUNT, link_count as i32);
    let mut total: i32 = 0;
    for i in 0..palette_count {
        let src = at(c.word(s + sub::PALETTES), i, palette::STRIDE);
        let up = at(clut_uploads, i, upload::STRIDE);
        ch_texture_set_clut(c, src, up);
        total = total.wrapping_add(c.u16(up + upload::BLOCKS) as i32);
    }
    c.set_u16(chr + chr::CLUT_BLOCKS, total as u16);
    total = 0;
    for i in 0..image_count as u32 {
        let src = at(c.word(s + sub::IMAGES), i, image::STRIDE);
        let up = at(image_uploads, i, upload::STRIDE);
        ch_texture_set_image(c, src, up);
        total = total.wrapping_add(c.u16(up + upload::BLOCKS) as i32);
    }
    c.set_u16(chr + chr::IMAGE_BLOCKS, total as u16);
    for i in 0..link_count {
        let src = at(c.word(s + sub::LINKS), i, link::STRIDE);
        let dst = at(work, i, info::STRIDE);
        ch_texture_set_regs(c, src, dst);
    }
    if c.i8(chr + chr::CLUT_ENABLED) != 0 {
        ch_clut_enable(c, chr, 1);
    }
    if c.u16(s + sub::VERSION) >= 0x1126 {
        let anim = c.word(s + sub::ANIMATION);
        c.set_word(chr + chr::TEXTURE_ANIM, anim);
    }
}

pub fn ch_texture_get_nb_image(c: &mut Ctx, chr: u32) -> u16 {
    let s = textures_of(c, chr);
    if s == 0 {
        return 0;
    }
    c.u16(s + sub::IMAGE_COUNT)
}

pub fn ch_texture_get_nb_clut(c: &mut Ctx, chr: u32) -> u16 {
    let s = textures_of(c, chr);
    if s == 0 {
        return 0;
    }
    c.u16(s + sub::PALETTE_COUNT)
}

pub fn ch_texture_get_image_ptr(c: &mut Ctx, chr: u32, i: i32, width: u32, height: u32) -> u32 {
    let s = textures_of(c, chr);
    if s == 0 {
        return 0;
    }
    let e = at(c.word(s + sub::IMAGES), i as u32, image::STRIDE);
    let w = c.u16(e + image::W) as i32;
    c.set_int(width, w);
    let h = c.u16(e + image::H) as i32;
    c.set_int(height, h);
    c.word(e + image::DATA)
}

pub fn ch_texture_get_clut_ptr(c: &mut Ctx, chr: u32, i: i32, out: u32) -> u32 {
    let sub_ = textures_of(c, chr);
    if sub_ == 0 {
        return 0;
    }
    let p = at(c.word(sub_ + sub::PALETTES), i as u32, palette::STRIDE);
    let data = c.word(p + palette::DATA);
    let count = c.int(p + palette::COUNT);
    c.set_int(out, count);
    data
}

pub fn ch_texture_spec_init_all(c: &mut Ctx) {
    let s = c.word(g_ChrSpecularTexData);
    ch_tex_data_mapping(c, s);
    let palettes = c.word(s + sub::PALETTES);
    ch_texture_set_clut(c, palettes, g_ChrSpecularClutUpload);
    let images = c.word(s + sub::IMAGES);
    ch_texture_set_image(c, images, g_ChrSpecularImageUpload);
    let links = c.word(s + sub::LINKS);
    ch_texture_set_regs(c, links, g_ChrSpecularInfo);
    c.set_u16(g_ChrSpecularImageUpload + upload::TBP, 0x2ea0);
    c.set_u16(g_ChrSpecularClutUpload + upload::TBP, 0x2ef8);
    sg_gsload_set_base(c, g_ChrSpecularImageUpload);
    sg_gsload_set_base(c, g_ChrSpecularClutUpload);
    let tbp0 = c.u16(g_ChrSpecularImageUpload + upload::TBP) as u64;
    put(c, g_ChrSpecularInfo + info::TEX0, gs::TBP0, tbp0);
    let cbp = c.u16(g_ChrSpecularClutUpload + upload::TBP) as u64;
    put(c, g_ChrSpecularInfo + info::TEX0, gs::CBP, cbp);
}

pub fn sg_texture_get_specular(_c: &mut Ctx) -> u32 {
    g_ChrSpecularInfo
}

pub fn ch_texture_send_specular(c: &mut Ctx, pkt: u32) -> u32 {
    let t = g_ChrSpecularImageUpload;
    c.set_word(pkt + qw::TAG, 0x3000_0006);
    c.set_word(pkt + qw::ADDRESS, t);
    c.set_long(pkt + qw::VIF, 0);
    let pkt = pkt.wrapping_add(qw::STRIDE);
    let d = c.word(t + upload::DATA);
    let h = d.wrapping_sub(0x8000);
    let vif1 = c.u16(h + tex_hdr::VIF1) as u32 | 0x5100_0000;
    c.set_word(h + tex_hdr::VIF1, vif1);
    let gif = c.word(h + tex_hdr::GIF);
    c.set_word(pkt + qw::TAG, ((gif & 0x7fff) + 2) | 0x3000_0000);
    let data = c.word(t + upload::DATA);
    c.set_word(pkt + qw::ADDRESS, data.wrapping_sub(0x20));
    c.set_long(pkt + qw::VIF, 0);
    let pkt = pkt.wrapping_add(qw::STRIDE);
    let t = g_ChrSpecularClutUpload;
    c.set_word(pkt + qw::TAG, 0x3000_0006);
    c.set_word(pkt + qw::ADDRESS, t);
    c.set_long(pkt + qw::VIF, 0);
    let pkt = pkt.wrapping_add(qw::STRIDE);
    let d = c.word(t + upload::DATA);
    let h = d.wrapping_sub(0x8000);
    let vif1 = c.u16(h + tex_hdr::VIF1) as u32 | 0x5100_0000;
    c.set_word(h + tex_hdr::VIF1, vif1);
    let gif = c.word(h + tex_hdr::GIF);
    c.set_word(pkt + qw::TAG, ((gif & 0x7fff) + 2) | 0x3000_0000);
    let data = c.word(t + upload::DATA);
    c.set_word(pkt + qw::ADDRESS, data.wrapping_sub(0x20));
    c.set_long(pkt + qw::VIF, 0);
    pkt.wrapping_add(qw::STRIDE)
}

pub fn ch_texture_setup(c: &mut Ctx, chr: u32) {
    let parameters = textures_of(c, chr);
    if parameters != 0 && c.u16(parameters + sub::VERSION) >= 0x1029 {
        let link_count = c.u16(parameters + sub::LINK_COUNT) as u32;
        let palette_count = c.u16(parameters + sub::PALETTE_COUNT) as u32;
        let image_count = c.u16(parameters + sub::IMAGE_COUNT) as u32;
        let size = link_count
            .wrapping_mul(info::STRIDE)
            .wrapping_add(palette_count.wrapping_mul(upload::STRIDE))
            .wrapping_add(image_count.wrapping_mul(upload::STRIDE));
        let work = call::<u32>(c, F_user_malloc, &[size.into(), 6.into(), g_ChrTextureSrcFileName.into(), 0x170.into()]);
        let work_size = call::<i32>(c, F_Sg_MemGetSize, &[work.into()]);
        let _: u32 = call(c, F_memset, &[work.into(), 0.into(), work_size.into()]);
        call::<()>(c, F_Sg_MemSetStr, &[work.into(), g_ChrTextureMemLabel.into(), (-1i32).into()]);
        c.set_word(chr + chr::WORK6E8, work);
        ch_texture_re_mapping(c, chr);
        let anim = c.word(chr + chr::TEXTURE_ANIM);
        if anim != 0 {
            let texs = textures_of(c, chr);
            let slot = call::<i32>(c, F_chr_texanim_set, &[texs.into(), chr.into()]);
            c.set_int(chr + chr::TEXTURE_ANIM_SLOT, slot);
        }
    }
}

pub fn ch_clut_enable(c: &mut Ctx, chr: u32, v: i32) {
    let p = c.word(chr + chr::CLUTS);
    let d = c.word(chr + chr::CLUT_UPLOADS);
    if p != 0 {
        c.set_u8(chr + chr::CLUT_ENABLED, v as u8);
        let count = c.i16(chr + chr::CLUT_COUNT) as i32;
        for i in 0..count {
            let entry = at(p, i as u32, clut::STRIDE);
            let src = if v != 0 { c.word(entry + clut::COPY) } else { c.word(entry + clut::SOURCE) };
            c.set_word(at(d, i as u32, upload::STRIDE) + upload::DATA, src);
        }
    }
}

pub fn ch_clut_dispose(c: &mut Ctx, p: u32) {
    let chr = p;
    if c.word(chr + chr::CLUTS) != 0 && op_stone(c, chr) == 0 {
        ch_clut_enable(c, chr, 0);
        let cluts = c.word(chr + chr::CLUTS);
        call::<()>(c, F_user_free, &[cluts.into(), 6.into()]);
        c.set_word(chr + chr::CLUTS, 0);
    }
}

pub fn ch_clut_mapping(c: &mut Ctx, chr: u32, copy: i32) {
    let sub_ = textures_of(c, chr);
    let tbl = c.word(chr + chr::CLUTS);
    if tbl != 0 {
        let mut off = (c.i16(chr + chr::CLUT_COUNT) as i32).wrapping_mul(clut::STRIDE as i32);
        let mut i: i32 = 0;
        while i < c.i16(chr + chr::CLUT_COUNT) as i32 {
            while ((off.wrapping_add(0x20)) & 0x7f) != 0 {
                off = off.wrapping_add(1);
            }
            let data_off = off.wrapping_add(0x20);
            let pal = at(c.word(sub_ + sub::PALETTES), i as u32, palette::STRIDE);
            let src = c.word(pal + palette::DATA);
            let entry = at(tbl, i as u32, clut::STRIDE);
            let copy_addr = tbl.wrapping_add(data_off as u32);
            c.set_word(entry + clut::COPY, copy_addr);
            let size = clut_copy_size(c, src);
            c.set_int(entry + clut::SIZE, size);
            c.set_word(entry + clut::SOURCE, src);
            let count = c.int(pal + palette::COUNT);
            c.set_int(entry + clut::COUNT, count);
            if copy != 0 {
                let _: u32 = call(c, F_memcpy, &[copy_addr.wrapping_sub(0x20).into(), src.wrapping_sub(0x20).into(), size.into()]);
            }
            off = data_off.wrapping_add(size);
            i += 1;
        }
    }
}

pub fn ch_clut_create(c: &mut Ctx, chr: u32) {
    if op_stone(c, chr) == 0 {
        ch_clut_dispose(c, chr);
        let sub_ = textures_of(c, chr);
        let mut off = (c.i16(chr + chr::CLUT_COUNT) as i32).wrapping_mul(clut::STRIDE as i32);
        let mut i: i32 = 0;
        while i < c.i16(chr + chr::CLUT_COUNT) as i32 {
            while ((off.wrapping_add(0x20)) & 0x7f) != 0 {
                off = off.wrapping_add(1);
            }
            let data_off = off.wrapping_add(0x20);
            let pal = at(c.word(sub_ + sub::PALETTES), i as u32, palette::STRIDE);
            let src = c.word(pal + palette::DATA);
            off = data_off.wrapping_add(clut_copy_size(c, src));
            i += 1;
        }
        call::<()>(c, F_Sg_MemSetAlign, &[0x40.into()]);
        let cluts = call::<u32>(c, F_user_malloc, &[off.into(), 6.into(), g_ChrTextureSrcFileName.into(), 0x1ca.into()]);
        c.set_word(chr + chr::CLUTS, cluts);
        with_stack(c, 0x20, |c, name| {
            let label = c.word(chr + chr::NAME);
            let _: i32 = call(c, F_sprintf, &[name.into(), g_ChrClutMemLabelFmt.into(), label.into()]);
            let cl = c.word(chr + chr::CLUTS);
            call::<()>(c, F_Sg_MemSetStr, &[cl.into(), name.into(), (-1i32).into()]);
        });
        ch_clut_mapping(c, chr, 1);
        ch_clut_enable(c, chr, 1);
    }
}

pub fn ch_clut_get_nb(c: &mut Ctx, chr: u32) -> i16 {
    c.i16(chr + chr::CLUT_COUNT)
}

pub fn ch_clut_get_size(c: &mut Ctx, chr: u32, i: i32) -> i32 {
    let cluts = c.word(chr + chr::CLUTS);
    if cluts == 0 {
        return 0;
    }
    let size = c.int(at(cluts, i as u32, clut::STRIDE) + clut::SIZE);
    size.wrapping_sub(32) / 4
}

pub fn ch_clut_get_ptr(c: &mut Ctx, chr: u32, i: i32) -> u32 {
    let tbl = c.word(chr + chr::CLUTS);
    if tbl == 0 {
        return 0;
    }
    c.word(at(tbl, i as u32, clut::STRIDE) + clut::COPY)
}

pub fn ch_clut_get_org_ptr(c: &mut Ctx, chr: u32, i: i32) -> u32 {
    let tbl = c.word(chr + chr::CLUTS);
    if tbl == 0 {
        return 0;
    }
    c.word(at(tbl, i as u32, clut::STRIDE) + clut::SOURCE)
}

pub fn ch_clut_set_gray(c: &mut Ctx, chr: u32) {
    let n = ch_clut_get_nb(c, chr) as i32;
    for i in 0..n {
        let size = ch_clut_get_size(c, chr, i);
        let mut dst = ch_clut_get_ptr(c, chr, i);
        let mut src = ch_clut_get_org_ptr(c, chr, i);
        for _j in 0..size {
            let v = (c.u8(src) as i32 + c.u8(src + 1) as i32 + c.u8(src + 2) as i32) / 3;
            src = src.wrapping_add(4);
            c.set_u8(dst + 2, v as u8);
            c.set_u8(dst + 1, v as u8);
            c.set_u8(dst, v as u8);
            dst = dst.wrapping_add(4);
        }
    }
}

game! {
    F_Ch_TexDataMapping => ch_tex_data_mapping(u32);
    F_Sg_GsloadSetBase => sg_gsload_set_base(u32);
    F_Ch_TextureUploadPktWrite => ch_texture_upload_pkt_write(u32, u32) -> u32;
    F_Sg_GsloadInitPacket => sg_gsload_init_packet(u32, i32, i32, i32, i32, i32, i32);
    F_Ch_TextureSetImage => ch_texture_set_image(u32, u32);
    F_Ch_TextureSetClut => ch_texture_set_clut(u32, u32);
    F_Ch_TextureSetRegs => ch_texture_set_regs(u32, u32);
    F_Ch_TextureGetClutUploads => ch_texture_get_clut_uploads() -> u32;
    F_func_00117340 => func_00117340() -> i32;
    F_Ch_TextureGetImageUploads => ch_texture_get_image_uploads() -> u32;
    F_func_00117360 => func_00117360() -> i32;
    F_func_00117370 => func_00117370() -> i32;
    F_Ch_TextureReMapping => ch_texture_re_mapping(u32);
    F_Ch_TextureGetNbImage => ch_texture_get_nb_image(u32) -> u16;
    F_Ch_TextureGetNbClut => ch_texture_get_nb_clut(u32) -> u16;
    F_Ch_TextureGetImagePtr => ch_texture_get_image_ptr(u32, i32, u32, u32) -> u32;
    F_Ch_TextureGetClutPtr => ch_texture_get_clut_ptr(u32, i32, u32) -> u32;
    F_Ch_TextureSpecInitAll => ch_texture_spec_init_all();
    F_Sg_TextureGetSpecular => sg_texture_get_specular() -> u32;
    F_Ch_TextureSendSpecular => ch_texture_send_specular(u32) -> u32;
    F_Ch_TextureSetup => ch_texture_setup(u32);
    F_Ch_ClutEnable => ch_clut_enable(u32, i32);
    F_Ch_ClutDispose => ch_clut_dispose(u32);
    F_Ch_ClutMapping => ch_clut_mapping(u32, i32);
    F_Ch_ClutCreate => ch_clut_create(u32);
    F_Ch_ClutGetNb => ch_clut_get_nb(u32) -> i16;
    F_Ch_ClutGetSize => ch_clut_get_size(u32, i32) -> i32;
    F_Ch_ClutGetPtr => ch_clut_get_ptr(u32, i32) -> u32;
    F_Ch_ClutGetOrgPtr => ch_clut_get_org_ptr(u32, i32) -> u32;
    F_Ch_ClutSetGray => ch_clut_set_gray(u32);
}
