//! Effect packet writer: stores the current texture, material and program indices, writes the end marker,
//! and gives the write pointer and size of the packet being built.
use crate::prelude::*;

/// Layout of the end marker written at the write pointer (local structure of the file).
mod marker {
    pub const B0: u32 = 0x00;
    pub const B1: u32 = 0x01;
    pub const H2: u32 = 0x02;
    pub const W8: u32 = 0x08;
    pub const WC: u32 = 0x0c;
}

pub fn ch_effect_packet_store_tex(c: &mut Ctx, v: i16) {
    c.set_u16(g_EffectPacketTexIdx, v as u16);
}

pub fn ch_effect_packet_store_mat(c: &mut Ctx, v: i16) {
    c.set_u16(g_EffectPacketMat, v as u16);
}

pub fn ch_effect_packet_store_prg(c: &mut Ctx, v: i16) {
    c.set_u16(g_EffectPacketPrg, v as u16);
}

pub fn ch_effect_packet_store_end(c: &mut Ctx) {
    let s = c.word(g_EffectPacketWritePtr);
    if s != 0 {
        c.set_u8(s.wrapping_add(marker::B0), 0);
        c.set_u8(s.wrapping_add(marker::B1), 0xff);
        c.set_word(s.wrapping_add(marker::WC), 0);
        c.set_word(s.wrapping_add(marker::W8), 0);
        c.set_u16(s.wrapping_add(marker::H2), 0);
        let p = c.word(g_EffectPacketWritePtr);
        c.set_word(g_EffectPacketWritePtr, p.wrapping_add(0x10));
    } else {
        let size = c.int(g_EffectPacketSize);
        c.set_int(g_EffectPacketSize, size.wrapping_add(0x10));
    }
}

pub fn ch_effect_packet_get_cur_ptr(c: &mut Ctx) -> u32 {
    c.word(g_EffectPacketWritePtr)
}

pub fn ch_effect_packet_get_size(c: &mut Ctx) -> i32 {
    c.int(g_EffectPacketSize)
}

game! {
    F_Ch_EffectPacketStoreTEX => ch_effect_packet_store_tex(i16);
    F_Ch_EffectPacketStoreMAT => ch_effect_packet_store_mat(i16);
    F_Ch_EffectPacketStorePRG => ch_effect_packet_store_prg(i16);
    F_Ch_EffectPacketStoreEND => ch_effect_packet_store_end();
    F_Ch_EffectPacketGetCurPtr => ch_effect_packet_get_cur_ptr() -> u32;
    F_Ch_EffectPacketGetSize => ch_effect_packet_get_size() -> i32;
}
