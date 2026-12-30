//! GIF packet sending over DMA channel 2: texture and CLUT packets, and the texture cache flush packet.
use crate::prelude::*;

/// DMA channel registers: the control register is its first byte.
mod dma {
    pub const CHCR: u32 = 0x00;
}

/// A GIF packet: a tag quadword, then a register quadword.
mod packet {
    pub const TAG: u32 = 0x00;
    pub const REG: u32 = 0x10;
}

/// The four words of a quadword.
mod quad {
    pub const W0: u32 = 0x0;
    pub const W4: u32 = 0x4;
    pub const W8: u32 = 0x8;
    pub const WC: u32 = 0xc;
}

/// Clut state and size fields of the object.
mod tex {
    pub const CLUT_STATE: u32 = 0x67f38;
    pub const CLUT_SIZE: u32 = 0x13b10;
    pub const TEX_DATA: u32 = 0x27640;
    pub const CLUT_DATA: u32 = 0x10;
}

pub fn yi_send_gif_dma(c: &mut Ctx, a: u32, b: i32) {
    call::<()>(c, F_Sg_MFIFOSync, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2i32.into()]);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0i32.into(), 0x100i32.into()]);
    let v = c.u8(ch + dma::CHCR) | 1;
    c.set_u8(ch + dma::CHCR, v);
    let v = c.u8(ch + dma::CHCR) | 0x40;
    c.set_u8(ch + dma::CHCR, v);
    let v = c.u8(ch + dma::CHCR) & 0x7f;
    c.set_u8(ch + dma::CHCR, v);
    let v = c.u8(ch + dma::CHCR) & 0xf3;
    c.set_u8(ch + dma::CHCR, v);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    call::<()>(c, F_sceDmaSendN, &[ch.into(), a.into(), b.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
}

pub fn yi_send_tex_packet(c: &mut Ctx, a: u32) {
    yi_send_gif_dma(c, a + tex::TEX_DATA, 0x4007);
    yi_send_tex_flush(c, a);
}

pub fn yi_send_clut_packet(c: &mut Ctx, a: u32) {
    let st = c.word(a + tex::CLUT_STATE);
    if st >= 2 {
        if st < 5 {
            let n = c.int(a + tex::CLUT_SIZE).wrapping_sub(1);
            yi_send_gif_dma(c, a + tex::CLUT_DATA, n);
        }
    }
    yi_send_tex_flush(c, a);
}

pub fn yi_send_tex_flush(c: &mut Ctx, a: u32) {
    with_stack(c, 0x40, |c, p| {
        c.set_int(p + packet::TAG + quad::W4, 0x1000_0000);
        c.set_int(p + packet::TAG + quad::W8, 0xe);
        c.set_int(p + packet::TAG + quad::WC, 0);
        c.set_int(p + packet::REG + quad::W0, 0);
        c.set_int(p + packet::REG + quad::W8, 0x3f);
        c.set_int(p + packet::REG + quad::W4, 0);
        c.set_int(p + packet::REG + quad::WC, 0);
        c.set_int(p + packet::TAG + quad::W0, 0x8001);
        yi_send_gif_dma(c, p, 2);
    });
}

game! {
    F_yiSendGifDma => yi_send_gif_dma(u32, i32);
    F_yiSendTexPacket => yi_send_tex_packet(u32);
    F_yiSendClutPacket => yi_send_clut_packet(u32);
    F_yiSendTexFlush => yi_send_tex_flush(u32);
}
