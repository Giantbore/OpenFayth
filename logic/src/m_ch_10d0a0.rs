//! Character texture uploads (GIF DMA of image and CLUT blocks), GS clear packet, shadow-hide flag.
use crate::prelude::*;

mod chr {
    pub const CLUT_UPLOADS: u32 = 0x6f0;
    pub const CLUT_COUNT: u32 = 0x6f4;
    pub const IMAGE_UPLOADS: u32 = 0x6f8;
    pub const IMAGE_COUNT: u32 = 0x6fc;
    pub const MOTION_TYPE: u32 = 0x192;
}

mod tex {
    pub const SIZE: u32 = 0x70;
    pub const GIF_TAG: u32 = 0x10;
    pub const DATA: u32 = 0x60;
    pub const BLOCKS: u32 = 0x66;
    pub const FIXED_BASE: u32 = 0x68;
    pub const TBP: u32 = 0x6a;
}

mod gs_ad {
    pub const SIZE: u32 = 0x10;
    pub const RAW: u32 = 0x0;
    pub const Z: u32 = 0x4;
    pub const REG_D: u32 = 0x8;
}

mod save {
    pub const SHADOW_HIDE: u32 = 0xd2;
}

pub fn ch_texture_set_base(c: &mut Ctx, tbl: u32, cnt: i32, base: i32, idx: i32) -> i32 {
    let mut tbl = tbl;
    let mut base = base;
    if idx == -1 {
        for _ in 0..cnt {
            c.set_u16(tbl.wrapping_add(tex::FIXED_BASE), base as u16);
            c.set_u16(tbl.wrapping_add(tex::TBP), base as u16);
            call::<()>(c, F_Sg_GsloadSetBase, &[tbl.into()]);
            if base != -1 {
                base = base.wrapping_add(c.u16(tbl.wrapping_add(tex::BLOCKS)) as i32);
            }
            tbl = tbl.wrapping_add(tex::SIZE);
        }
    } else {
        tbl = tbl.wrapping_add((idx as u32).wrapping_mul(tex::SIZE));
        c.set_u16(tbl.wrapping_add(tex::FIXED_BASE), base as u16);
        c.set_u16(tbl.wrapping_add(tex::TBP), base as u16);
        call::<()>(c, F_Sg_GsloadSetBase, &[tbl.into()]);
        if base != -1 {
            base = base.wrapping_add(c.u16(tbl.wrapping_add(tex::BLOCKS)) as i32);
        }
    }
    base
}

pub fn ch_texture_load(c: &mut Ctx, arg0: u32, cnt: i32, _v: i32) {
    with_stack(c, 48, |c, pk| {
        let mut tbl = arg0;
        let mut loaded = 0;
        for _ in 0..cnt {
            if c.i16(tbl.wrapping_add(tex::FIXED_BASE)) as i32 != -1 {
                let fixed = c.u16(tbl.wrapping_add(tex::FIXED_BASE));
                c.set_u16(tbl.wrapping_add(tex::TBP), fixed);
                call::<()>(c, F_Sg_GsloadSetBase, &[tbl.into()]);
                let p = c.int(tbl.wrapping_add(tex::DATA));
                if p != 0 {
                    let gif = c.word(dmaGif);
                    call::<i32>(c, F_sceDmaSync, &[gif.into(), 0i32.into(), 0i32.into()]);
                    loaded = 1;
                    c.set_int(pk.wrapping_add(4), tbl.wrapping_add(tex::GIF_TAG) as i32);
                    c.set_int(pk, 0x30000005);
                    c.set_long(pk.wrapping_add(8), 0);
                    c.set_long(pk.wrapping_add(24), 0);
                    let qwc = c.int((p as u32).wrapping_sub(0x10)) & 0x7fff;
                    c.set_int(pk.wrapping_add(20), p.wrapping_sub(0x10));
                    c.set_int(pk.wrapping_add(16), qwc.wrapping_add(1));
                    call::<()>(c, F_FlushCache, &[0u32.into()]);
                    call::<()>(c, F_sceDmaSend, &[gif.into(), pk.into()]);
                }
            }
            tbl = tbl.wrapping_add(tex::SIZE);
        }
        if loaded != 0 {
            let gif = c.word(dmaGif);
            call::<i32>(c, F_sceDmaSync, &[gif.into(), 0i32.into(), 0i32.into()]);
            c.set_long(pk, 0x70000002);
            c.set_long(pk.wrapping_add(8), 0);
            c.set_long(pk.wrapping_add(16), 0x1000000000008001);
            c.set_long(pk.wrapping_add(24), 0xE);
            c.set_long(pk.wrapping_add(40), 0x3F);
            call::<()>(c, F_FlushCache, &[0u32.into()]);
            call::<()>(c, F_sceDmaSend, &[gif.into(), pk.into()]);
        }
        let gif = c.word(dmaGif);
        call::<i32>(c, F_sceDmaSync, &[gif.into(), 0i32.into(), 0i32.into()]);
    });
}

pub fn ch_texture_get_image_base(c: &mut Ctx, o: u32, i: i32) -> u16 {
    let e = c.word(o + chr::IMAGE_UPLOADS);
    if (c.i16(o + chr::IMAGE_COUNT) as i32) < i {
        return 0;
    }
    let entry = e.wrapping_add((i as u32).wrapping_mul(tex::SIZE));
    c.u16(entry.wrapping_add(tex::TBP))
}

pub fn ch_texture_get_clut_base(c: &mut Ctx, o: u32, i: i32) -> u16 {
    let e = c.word(o + chr::CLUT_UPLOADS);
    if (c.i16(o + chr::CLUT_COUNT) as i32) < i {
        return 0;
    }
    let entry = e.wrapping_add((i as u32).wrapping_mul(tex::SIZE));
    c.u16(entry.wrapping_add(tex::TBP))
}

pub fn ch_texture_get_image_addr(c: &mut Ctx, o: u32, i: i32) -> i32 {
    let e = c.word(o + chr::IMAGE_UPLOADS);
    if (c.i16(o + chr::IMAGE_COUNT) as i32) < i {
        return 0;
    }
    let entry = e.wrapping_add((i as u32).wrapping_mul(tex::SIZE));
    c.int(entry.wrapping_add(tex::DATA))
}

pub fn ch_texture_get_clut_addr(c: &mut Ctx, o: u32, i: i32) -> i32 {
    let e = c.word(o + chr::CLUT_UPLOADS);
    if (c.i16(o + chr::CLUT_COUNT) as i32) < i {
        return 0;
    }
    let entry = e.wrapping_add((i as u32).wrapping_mul(tex::SIZE));
    c.int(entry.wrapping_add(tex::DATA))
}

pub fn ch_texture_set_image_base(c: &mut Ctx, chr: u32, v: i32, w: i32) -> i32 {
    let tbl = c.word(chr + chr::IMAGE_UPLOADS);
    let cnt = c.i16(chr + chr::IMAGE_COUNT) as i32;
    ch_texture_set_base(c, tbl, cnt, w, v)
}

pub fn ch_texture_set_clut_base(c: &mut Ctx, chr: u32, v: i32, w: i32) -> i32 {
    let tbl = c.word(chr + chr::CLUT_UPLOADS);
    let cnt = c.i16(chr + chr::CLUT_COUNT) as i32;
    ch_texture_set_base(c, tbl, cnt, w, v)
}

pub fn ch_texture_load_image(c: &mut Ctx, chr: u32, v: i32) {
    let tbl = c.word(chr + chr::IMAGE_UPLOADS);
    let cnt = c.i16(chr + chr::IMAGE_COUNT) as i32;
    ch_texture_load(c, tbl, cnt, v);
    call::<()>(c, F_Ch_TextureLoadAnim, &[chr.into()]);
}

pub fn ch_texture_load_clut(c: &mut Ctx, chr: u32, v: i32) {
    let tbl = c.word(chr + chr::CLUT_UPLOADS);
    let cnt = c.i16(chr + chr::CLUT_COUNT) as i32;
    ch_texture_load(c, tbl, cnt, v);
}

pub fn sg_gs_clear(c: &mut Ctx, fbp: i32, fbw: i32, h: i32, rgba: i32) {
    call::<()>(c, F_Sg_GsSetPacket, &[0u32.into()]);
    call::<()>(c, F_Sg_GsStart, &[]);
    let p = call::<u32>(c, F_Sg_GsGet, &[]);
    let raw0 = (((fbp / 0x800) & 0x1ff) as i64) | ((((fbw / 0x40) & 0x3f) as i64).wrapping_shl(16));
    c.set_long(p + gs_ad::RAW, raw0 as u64);
    c.set_long(p + gs_ad::REG_D, 0x4c);
    c.set_int(p + gs_ad::Z, 0);
    let p1 = p.wrapping_add(gs_ad::SIZE);
    c.set_long(p1 + gs_ad::REG_D, 0x18);
    c.set_long(p1 + gs_ad::RAW, 0);
    let p2 = p1.wrapping_add(gs_ad::SIZE);
    let raw2 = ((fbw.wrapping_sub(1) as i64).wrapping_shl(16)) | ((h.wrapping_sub(1) as i64).wrapping_shl(48));
    c.set_long(p2 + gs_ad::RAW, raw2 as u64);
    c.set_long(p2 + gs_ad::REG_D, 0x40);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsInc, &[]);
    call::<()>(c, F_Sg_GsTEST, &[0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsZBUF, &[1i32.into()]);
    call::<()>(c, F_Sg_GsPRIM, &[6i64.into()]);
    call::<()>(c, F_Sg_GsRGBAQ, &[(rgba & 0xff).into(), ((rgba >> 8) & 0xff).into(), ((rgba >> 16) & 0xff).into(), ((rgba >> 24) & 0xff).into()]);
    call::<()>(c, F_Sg_GsXYZF2L, &[0i32.into(), 0i32.into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsXYZF2L, &[fbw.wrapping_shl(4).into(), h.wrapping_shl(4).into(), 0i32.into()]);
    call::<()>(c, F_Sg_GsZBUF, &[0i32.into()]);
    call::<()>(c, F_Sg_GsEnd, &[]);
}

pub fn ch_is_shadow_hidden(c: &mut Ctx, chr: u32) -> i32 {
    let p = call::<u32>(c, F_TkGetSaveEventAddress, &[]);
    let ptr = p.wrapping_add(save::SHADOW_HIDE);
    c.set_word(g_ChrShadowHideFlagPtr, ptr);
    c.set_word(0x00100000, ptr);
    if call::<i32>(c, F_MsBattleCheck, &[]) == 0 {
        return 0;
    }
    if c.i8(chr + chr::MOTION_TYPE) as i32 == 2 {
        return 0;
    }
    if c.i8(chr + chr::MOTION_TYPE) as i32 == 3 {
        return 0;
    }
    c.u8(p.wrapping_add(save::SHADOW_HIDE)) as i32
}

pub fn sg_p_light_get_ptr(_c: &mut Ctx) -> u32 {
    g_SgPLightList
}

game! {
    F_Ch_TextureSetBase => ch_texture_set_base(u32, i32, i32, i32) -> i32;
    F_ch_TextureLoad => ch_texture_load(u32, i32, i32);
    F_Ch_TextureGetImageBase => ch_texture_get_image_base(u32, i32) -> u16;
    F_Ch_TextureGetClutBase => ch_texture_get_clut_base(u32, i32) -> u16;
    F_Ch_TextureGetImageAddr => ch_texture_get_image_addr(u32, i32) -> i32;
    F_Ch_TextureGetClutAddr => ch_texture_get_clut_addr(u32, i32) -> i32;
    F_Ch_TextureSetImageBase => ch_texture_set_image_base(u32, i32, i32) -> i32;
    F_Ch_TextureSetClutBase => ch_texture_set_clut_base(u32, i32, i32) -> i32;
    F_Ch_TextureLoadImage => ch_texture_load_image(u32, i32);
    F_Ch_TextureLoadClut => ch_texture_load_clut(u32, i32);
    F_Sg_GsClear => sg_gs_clear(i32, i32, i32, i32);
    F_Ch_IsShadowHidden => ch_is_shadow_hidden(u32) -> i32;
    F_Sg_PLightGetPtr => sg_p_light_get_ptr() -> u32;
}
