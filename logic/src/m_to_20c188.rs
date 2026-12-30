//! Text overlay: font and texture transfers to the GS, save character names, pad reset and DVD file reads.
use crate::prelude::*;

mod menu_font {
    pub const PIXELS: u32 = 0x0;
    pub const WIDTHS: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xe;
    pub const SIZE: u32 = 0x10;
}

mod ftc_hdr {
    pub const H04: u32 = 0x4;
    pub const H08: u32 = 0x8;
    pub const W10: u32 = 0x10;
    pub const W20: u32 = 0x20;
    pub const W24: u32 = 0x24;
    pub const H28: u32 = 0x28;
    pub const H2A: u32 = 0x2a;
    pub const W30: u32 = 0x30;
}

mod pad_block {
    pub const LEFT_X: u32 = 0x1e;
    pub const LEFT_Y: u32 = 0x1f;
    pub const B20: u32 = 0x20;
    pub const B21: u32 = 0x21;
}

mod sys_vt {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
}

mod save_chr_name {
    pub const SIZE: u32 = 0x20;
}

mod gs_store_image {
    pub const SIZE: u32 = 0x70;
}

/// Address of `g_TOFonts[index]`.
fn font_at(index: i32) -> u32 {
    g_TOFonts.wrapping_add((index as u32).wrapping_mul(menu_font::SIZE))
}

/// Address of `g_TOSaveChrNames[index]`.
fn save_chr_name_at(index: i32) -> u32 {
    g_TOSaveChrNames.wrapping_add((index as u32).wrapping_mul(save_chr_name::SIZE))
}

/// Address of the packet word `g_TOGsCopyPacket[index]`.
fn packet(index: u32) -> u32 {
    g_TOGsCopyPacket + 8 * index
}

pub fn to_get_save_chr_name(c: &mut Ctx, i: i32) -> u32 {
    if i >= 20 {
        return call::<u32>(c, F_MsGetRamChrName, &[i.into()]);
    }
    if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
        let src = call::<u32>(c, F_MsGetSaveChrName, &[i.into()]);
        let dst = save_chr_name_at(i);
        call::<()>(c, F_Atel_NameFromLang1, &[src.into(), dst.into()]);
        return dst;
    }
    call::<u32>(c, F_MsGetSaveChrName, &[i.into()])
}

pub fn to_init_pad_data(c: &mut Ctx) {
    call::<u32>(c, F_memset, &[toPad.into(), 0i32.into(), 0x40i32.into()]);
    c.set_u8(toPad + pad_block::LEFT_X, 0x80);
    c.set_u8(toPad + pad_block::LEFT_Y, 0x80);
    c.set_u8(toPad + pad_block::B20, 0x80);
    c.set_u8(toPad + pad_block::B21, 0x80);
}

pub fn to_ftc_transfer(c: &mut Ctx, p: u32) -> i32 {
    if c.u16(p + ftc_hdr::H04) < 0xc8 {
        return 1;
    }
    let h08 = c.u16(p + ftc_hdr::H08);
    let font = font_at(h08 as i32);
    let pixels = p.wrapping_add(c.word(p + ftc_hdr::W20));
    c.set_word(font + menu_font::PIXELS, pixels);
    let w24 = c.word(p + ftc_hdr::W24);
    c.set_word(font + menu_font::W8, w24);
    let h28 = c.u16(p + ftc_hdr::H28);
    c.set_u16(font + menu_font::WIDTH, h28);
    let h2a = c.u16(p + ftc_hdr::H2A);
    c.set_u16(font + menu_font::HEIGHT, h2a);
    if h08 == 0 {
        let src = p.wrapping_add(c.word(p + ftc_hdr::W20));
        call::<u32>(c, F_memcpy, &[g_TOFont0PixelBuf.into(), src.into(), w24.into()]);
        c.set_word(font + menu_font::PIXELS, g_TOFont0PixelBuf);
    }
    if h08 == 4 {
        let src = p.wrapping_add(c.word(p + ftc_hdr::W20));
        call::<u32>(c, F_memcpy, &[g_TOFontPixelBuf.into(), src.into(), w24.into()]);
        c.set_word(font + menu_font::PIXELS, g_TOFontPixelBuf);
    }
    let widths = match h08 {
        0 => g_TOFont0Widths,
        1 => g_TOFont1Widths,
        2 => g_TOFont2Widths,
        3 => g_TOFont3Widths,
        4 => g_TOFont4Widths,
        _ => {
            c.set_word(font + menu_font::WIDTHS, 0);
            return 1;
        }
    };
    c.set_word(font + menu_font::WIDTHS, widths);
    let src = p.wrapping_add(c.word(p + ftc_hdr::W30));
    let size = c.word(p + ftc_hdr::W10);
    call::<u32>(c, F_memcpy, &[widths.into(), src.into(), size.into()]);
    0
}

pub fn to_trans_image_hl(c: &mut Ctx, addr: u32, dbp: i32, psm: i32, x: i32, y: i32, w: i32, h: i32) {
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    // Formats not listed in C leave `size` unset: it is whatever the register held.
    let size: i32 = match psm {
        0 => w.wrapping_mul(h << 2),
        1 => w.wrapping_mul((h << 1).wrapping_add(h)),
        2 | 10 => w.wrapping_mul(h << 1),
        19 | 27 => w.wrapping_mul(h),
        20 | 36 | 44 => (w / 2).wrapping_mul(h),
        _ => c.u32(16) as i32, // the original keeps the caller's s0
    };
    let mut bw = w / 64;
    let qwc = size / 16;
    if bw == 0 {
        bw = 1;
    }
    with_stack(c, 32, |c, tag| {
        c.set_word(tag, 0x30000006);
        c.set_word(tag + 4, g_TOGsCopyPacket);
        c.set_word(tag + 8, 0);
        c.set_word(tag + 12, 0);
        c.set_word(tag + 16, qwc as u32);
        c.set_word(tag + 20, addr);
        c.set_word(tag + 24, 0);
        c.set_word(tag + 28, 0);
        c.set_long(packet(0), 0x1000000000000004);
        c.set_long(packet(1), 0xE);
        c.set_long(packet(2), (dbp as u64) << 32 | (bw as u64) << 48 | (psm as u64) << 56);
        c.set_long(packet(3), 0x50);
        c.set_long(packet(4), (x as u64) << 32 | (y as u64) << 48);
        c.set_long(packet(5), 0x51);
        c.set_long(packet(6), (w as u64) | (h as u64) << 32);
        c.set_long(packet(7), 0x52);
        c.set_long(packet(8), 0);
        c.set_long(packet(9), 0x53);
        c.set_long(packet(10), (qwc as u64) | 0x8000 | (0x8000u64 << 44));
        c.set_long(packet(11), 0x54);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_sceDmaSend, &[ch.into(), tag.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

pub fn to_trans_image_lh(c: &mut Ctx, dst: u32, a: i32, b: i32, c_arg: i32, d: i32, e: i32, f: i32) {
    with_stack(c, gs_store_image::SIZE, |c, ctx| {
        call::<i32>(
            c,
            F_sceGsSetDefStoreImage,
            &[ctx.into(), (a as i16).into(), ((e / 64) as i16).into(), (b as i16).into(), (c_arg as i16).into(), (d as i16).into(), (e as i16).into(), (f as i16).into()],
        );
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<i32>(c, F_sceGsExecStoreImage, &[ctx.into(), dst.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

pub fn to_copy_gs_local_image(
    c: &mut Ctx,
    sbp: i32,
    spsm: i32,
    ssax: i32,
    ssay: i32,
    _unused4: i32,
    _unused5: i32,
    dbp: i32,
    dpsm: i32,
    dsax: i32,
    dsay: i32,
    rrw: i32,
    rrh: i32,
) {
    let dma = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    let mut bw = rrw / 64;
    if bw == 0 {
        bw = 1;
    }
    with_stack(c, 16, |c, dmatag| {
        c.set_word(dmatag, 5);
        c.set_word(dmatag + 4, g_TOGsCopyPacket);
        c.set_word(dmatag + 8, 0);
        c.set_word(dmatag + 12, 0);
        c.set_long(packet(0), 0x1000000000008004);
        c.set_long(packet(1), 0xE);
        c.set_long(
            packet(2),
            (sbp as u64) | (bw as u64) << 16 | (spsm as u64) << 24 | (dbp as u64) << 32 | (bw as u64) << 48 | (dpsm as u64) << 56,
        );
        c.set_long(packet(3), 0x50);
        c.set_long(packet(4), (ssax as u64) | (ssay as u64) << 16 | (dsax as u64) << 32 | (dsay as u64) << 48);
        c.set_long(packet(5), 0x51);
        c.set_long(packet(6), (rrw as u64) | (rrh as u64) << 32);
        c.set_long(packet(7), 0x52);
        c.set_long(packet(8), 2);
        c.set_long(packet(9), 0x53);
        call::<()>(c, F_FlushCache, &[0i32.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
        call::<()>(c, F_sceDmaSend, &[dma.into(), dmatag.into()]);
        call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    });
}

/// Transfers the font at `index` (the 0x14 format) to the GS at `dbp`.
fn trans_font(c: &mut Ctx, index: i32, dbp: i32) {
    let font = font_at(index);
    let pixels = c.word(font + menu_font::PIXELS);
    let w = c.i16(font + menu_font::WIDTH) as i32;
    let h = c.i16(font + menu_font::HEIGHT) as i32;
    to_trans_image_hl(c, pixels, dbp, 0x14, 0, 0, w, h);
}

/// Transfers the image whose address is stored in the pointer variable `var`.
fn trans_var(c: &mut Ctx, var: u32, dbp: i32, psm: i32, w: i32, h: i32) {
    let addr = c.word(var);
    to_trans_image_hl(c, addr, dbp, psm, 0, 0, w, h);
}

pub fn to_trans_texture(c: &mut Ctx) {
    let ty = call::<i32>(c, F_TOGetInternationalBaseDicType, &[]);
    trans_font(c, ty, 0x3C00);
    if call::<i8>(c, F_MsBattleGetStatus, &[]) != 0 {
        if call::<u32>(c, F_MsBattleGetFontAddress, &[]) != 0 {
            trans_font(c, 2, 0x3D00);
        }
        if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 {
            trans_font(c, 4, 0x3D40);
        }
    } else if call::<i32>(c, F_AtelGetExpandFTCAdrs, &[]) != 0 {
        trans_font(c, 1, 0x3D00);
    }
    trans_var(c, g_TOTextureImage, 0x3D80, 0x14, 0x80, 0x100);
    trans_var(c, g_TOIconTexAdrs, 0x3DC0, 0x14, 0x100, 0x80);
    trans_var(c, g_TOMenuTexAdrs, 0x3E00, 0x13, 0x100, 0x100);
    let btl_tex = call::<u32>(c, F_TOGetBtlMenuTexAdrs, &[]);
    to_trans_image_hl(c, btl_tex, 0x3F00, 0x13, 0, 0, 0x100, 0x100);
    trans_var(c, g_TOClutPackAdrs, 0x2EA0, 0, 0x40, 0x40);
}

pub fn to_trans_texture_menu(c: &mut Ctx) {
    let ty = call::<i32>(c, F_TOGetInternationalBaseDicType, &[]);
    if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 {
        trans_font(c, 0, 0x3C00);
        trans_font(c, 4, 0x3D40);
    } else {
        trans_font(c, ty, 0x3C00);
    }
    if call::<i32>(c, F_SaMenuGetFtcBuf, &[]) != 0 {
        trans_font(c, 3, 0x3D00);
    }
    trans_var(c, g_TOTextureImage, 0x3D80, 0x14, 0x80, 0x100);
    trans_var(c, g_TOIconTexAdrs, 0x3DC0, 0x14, 0x100, 0x80);
    trans_var(c, g_TOStrTexAdrs, 0x3F00, 0x14, 0x200, 0x80);
    if call::<i32>(c, F_TOGetSwapEnvExecFlag, &[]) == 0 {
        trans_var(c, g_TOMenuTexAdrs, 0x3E00, 0x13, 0x100, 0x100);
        trans_var(c, g_TOClutPackAdrs, 0x2EA0, 0, 0x40, 0x40);
    }
}

pub fn to_trans_btl_menu_texture(c: &mut Ctx) {
    let btl_tex = call::<u32>(c, F_TOGetBtlMenuTexAdrs, &[]);
    to_trans_image_hl(c, btl_tex, 0x3F00, 0x13, 0, 0, 0x100, 0x100);
}

pub fn to_dvd_file_read(c: &mut Ctx, group: i32, id: i32, buf: u32) {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(vt + sys_vt::F10);
    call::<i16>(c, f10, &[group.into()]);
    let read_file = c.word(vt + sys_vt::READ_FILE);
    call::<i32>(c, read_file, &[id.into(), buf.into(), 0u32.into(), 0u32.into()]);
    let f8 = c.word(vt + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
}

/// Two integers taken from the registers together: `game!` takes at most ten arguments.
pub struct Pair(i32, i32);

/// Next integer argument: a0-a3 and t0-t3 hold the first eight, the others are on the stack.
fn int_arg(c: &Ctx, i: &mut usize) -> i32 {
    *i += 1;
    if *i <= 8 {
        c.u32(3 + *i) as i32
    } else {
        c.word(c.u32(29) + (*i as u32 - 9) * 8) as i32
    }
}

impl Arg for Pair {
    fn take(c: &Ctx, i: &mut usize, _: &mut usize) -> Self {
        let a = int_arg(c, i);
        let b = int_arg(c, i);
        Pair(a, b)
    }
}

/// Entry of `TOCopyGsLocalImage` for the translated code: its twelve arguments, six pairs.
fn copy_gs_local_image_entry(c: &mut Ctx, a: Pair, b: Pair, d: Pair, e: Pair, f: Pair, g: Pair) {
    to_copy_gs_local_image(c, a.0, a.1, b.0, b.1, d.0, d.1, e.0, e.1, f.0, f.1, g.0, g.1);
}

game! {
    F_TOGetSaveChrName => to_get_save_chr_name(i32) -> u32;
    F_TOInitPadData => to_init_pad_data();
    F_TOFTCTransfer => to_ftc_transfer(u32) -> i32;
    F_TOTransImageHL => to_trans_image_hl(u32, i32, i32, i32, i32, i32, i32);
    F_TOTransImageLH => to_trans_image_lh(u32, i32, i32, i32, i32, i32, i32);
    F_TOCopyGsLocalImage => copy_gs_local_image_entry(Pair, Pair, Pair, Pair, Pair, Pair);
    F_TOTransTexture => to_trans_texture();
    F_TOTransTextureMenu => to_trans_texture_menu();
    F_TOTransBtlMenuTexture => to_trans_btl_menu_texture();
    F_TODVDFileRead => to_dvd_file_read(i32, i32, u32);
}
