//! Sg: SPR (scratchpad) ping-pong buffers sent to the VIF1 MFIFO by DMA, and the effect packet builder of Ch
//! (vertex strips and triangle lists stored through the Ch_EffectPacketStore* functions).
use crate::prelude::*;

/// The two halves of the scratchpad used as ping-pong buffers.
const SPAD0: u32 = 0x7000_0000;
const SPAD1: u32 = 0x7000_2000;

mod dma {
    pub const D1_CHCR: u32 = 0x1000_9000; // VIF1
    pub const D1_MADR: u32 = 0x1000_9010;
    pub const D1_QWC: u32 = 0x1000_9020;
    pub const D1_TADR: u32 = 0x1000_9030;
    pub const D8_CHCR: u32 = 0x1000_D000; // fromSPR
    pub const D8_MADR: u32 = 0x1000_D010;
    pub const D8_QWC: u32 = 0x1000_D020;
    pub const D8_SADR: u32 = 0x1000_D080;
    pub const D_CTRL: u32 = 0x1000_E000;
    pub const D_RBSR: u32 = 0x1000_E040;
    pub const D_RBOR: u32 = 0x1000_E050;
    pub const VIF1_FBRST: u32 = 0x1000_3C10;
}

mod ent {
    pub const DATA: u32 = 0x0;
    pub const NORMALS: u32 = 0x4;
    pub const POSITIONS: u32 = 0x8;
}

mod slot {
    pub const PART_COUNT: u32 = 0x6;
    pub const PARTS: u32 = 0x10;
}

mod part {
    pub const SIZE: u32 = 12;
    pub const FLAGS: u32 = 0x0;
    pub const MATERIAL: u32 = 0x1;
    pub const TEXTURE: u32 = 0x2;
    pub const COUNT: u32 = 0x4;
    pub const DATA: u32 = 0x8;
}

mod strip {
    pub const QUADWORDS: u32 = 0x0;
    pub const VERTEX_OFFSET: u32 = 0x1;
    pub const STRIP_COUNT: u32 = 0x2;
    pub const LENGTHS: u32 = 0x4;
}

mod vtx {
    pub const SIZE: u32 = 8;
    pub const N: u32 = 2;
    pub const U: u32 = 4;
    pub const T: u32 = 6;
}

/// Adds `d` to the 32-bit signed word at `a`.
fn add(c: &mut Ctx, a: u32, d: i32) {
    let v = c.int(a);
    c.set_int(a, v.wrapping_add(d));
}

/// Vertex index word at `p + field`: with the top bit set, it counts back in the list (`-(x * 4) / 3`, plus `extra`).
fn resolve(c: &Ctx, p: u32, field: u32, extra: i32) -> u16 {
    let w = c.u16(p.wrapping_add(field));
    if (w & 0x8000) != 0 {
        let back = -(((w & 0x7FFF) as i32) * 4) / 3 + extra;
        c.u16(p.wrapping_add((back * 2) as u32))
    } else {
        w
    }
}

/// Address of the ring entry `i`, taken modulo 3.
fn ring(i: i32) -> u32 {
    g_ChrStripRing + vtx::SIZE * ((i % 3) as u32)
}

pub fn sg_mfifo_init_state(c: &mut Ctx, a: i32) -> i32 {
    c.set_int(g_SgMfifoBusyWaits, 0);
    c.set_int(g_SgMfifoBase, a);
    c.set_int(g_SgMfifoSide, 0);
    c.set_int(g_SgMfifoFullWaits, 0);
    0x7000_0000
}

pub fn sg_get_spad_ptr(c: &mut Ctx) -> u32 {
    if c.int(g_SgMfifoSide) != 0 { SPAD1 } else { SPAD0 }
}

pub fn sg_get_spad_ptr_other(c: &mut Ctx) -> u32 {
    if c.int(g_SgMfifoSide) != 0 { SPAD0 } else { SPAD1 }
}

pub fn sg_get_spad_ptr_thunk(c: &mut Ctx) -> u32 {
    sg_get_spad_ptr(c)
}

pub fn sg_mfifo_reset(c: &mut Ctx) {
    while (c.word(dma::D1_CHCR) & 0x100) != 0 {}
    while (c.word(dma::D8_CHCR) & 0x100) != 0 {}
    let ctrl = c.int(dma::D_CTRL);
    c.set_int(dma::D_CTRL, (ctrl & !0xC) | 0x8);
    c.set_word(dma::D_RBOR, 0x80_0000);
    c.set_word(dma::D_RBSR, 0x1F_FFF0);
    c.set_word(dma::D8_MADR, 0x80_0000);
    c.set_word(dma::D1_TADR, 0x80_0000);
    c.set_word(dma::D1_MADR, 0);
    c.set_word(dma::D1_QWC, 0);
    c.set_word(dma::D1_CHCR, 0x1C5);
    sg_mfifo_init_state(c, 0x80_0000);
}

pub fn sg_get_spad_qwc(c: &mut Ctx, a: i32) -> i32 {
    let base = (if c.int(g_SgMfifoSide) != 0 { SPAD1 } else { SPAD0 }) as i32;
    a.wrapping_sub(base) >> 4
}

pub fn send_spad_to_mfifo(c: &mut Ctx, addr: u32) -> u32 {
    if c.int(g_SgMfifoSide) != 0 {
        let qwc = (addr as i32).wrapping_sub(SPAD1 as i32) >> 4;
        if qwc == 0 {
            return addr;
        }
        while (c.word(dma::D8_CHCR) & 0x100) != 0 {
            add(c, g_SgMfifoBusyWaits, 1);
        }
        let bytes = (qwc as u32) << 4;
        c.set_word(dma::D8_SADR, 0x2000);
        c.set_word(dma::D8_QWC, qwc as u32);
        add(c, g_SgMfifoFullWaits, -1);
        loop {
            let a = c.word(dma::D1_TADR);
            let mut b = c.word(dma::D8_MADR);
            let free_bytes = if a != b {
                b = b.wrapping_sub(0x20_0000);
                a.wrapping_sub(b) & 0x1F_FFF0
            } else {
                0x20_0000
            };
            add(c, g_SgMfifoFullWaits, 1);
            if bytes < free_bytes {
                break;
            }
        }
        // SYNC_DMA: a memory barrier, nothing to do in this port.
        c.set_word(dma::D8_CHCR, 0x100);
        c.set_int(g_SgMfifoSide, 0);
        SPAD0
    } else {
        let qwc = (addr as i32).wrapping_sub(SPAD0 as i32) >> 4;
        if qwc == 0 {
            return addr;
        }
        while (c.word(dma::D8_CHCR) & 0x100) != 0 {
            add(c, g_SgMfifoBusyWaits, 1);
        }
        let bytes = (qwc as u32) << 4;
        c.set_word(dma::D8_SADR, 0);
        c.set_word(dma::D8_QWC, qwc as u32);
        add(c, g_SgMfifoFullWaits, -1);
        loop {
            let a = c.word(dma::D1_TADR);
            let mut b = c.word(dma::D8_MADR);
            let free_bytes = if a != b {
                b = b.wrapping_sub(0x20_0000);
                a.wrapping_sub(b) & 0x1F_FFF0
            } else {
                0x20_0000
            };
            add(c, g_SgMfifoFullWaits, 1);
            if bytes < free_bytes {
                break;
            }
        }
        // SYNC_DMA: a memory barrier, nothing to do in this port.
        c.set_word(dma::D8_CHCR, 0x100);
        c.set_int(g_SgMfifoSide, 1);
        SPAD1
    }
}

pub fn sg_mfifo_get_spad_ptr(c: &mut Ctx) -> u32 {
    sg_get_spad_ptr(c)
}

pub fn sg_mfifo_send_or_get_spad_ptr(c: &mut Ctx, addr: u32) -> u32 {
    if addr != 0 {
        send_spad_to_mfifo(c, addr)
    } else {
        sg_get_spad_ptr(c)
    }
}

pub fn sg_db_report(c: &mut Ctx) {
    if c.int(g_SgMfifoBusyWaits) < 4 {
        let _ = c.int(g_SgMfifoFullWaits);
    }
}

pub fn sg_mfifo_end(c: &mut Ctx) {
    let p = sg_get_spad_ptr(c);
    c.set_long(p, 0xF000_0000);
    c.set_long(p.wrapping_add(8), 0);
    send_spad_to_mfifo(c, p.wrapping_add(16));
    sg_db_report(c);
}

/// Waits until the DMA channel has cleared its transfer-in-progress bit.
pub fn sg_mfifo_spad_sync(c: &mut Ctx) {
    while (c.word(dma::D8_CHCR) & 0x100) != 0 {}
}

pub fn sg_mfifo_sync(c: &mut Ctx) {
    let mut cnt: i32 = 0x1234;
    while (c.int(dma::D1_CHCR) & 0x100) != 0 && cnt != 0 {
        let mut j: i32 = 0x4D2;
        loop {
            j -= 1;
            if j == -1 {
                break;
            }
        }
        cnt -= 1;
    }
    if cnt == 0 {
        c.set_int(dma::VIF1_FBRST, 9);
        let v = c.int(dma::D1_CHCR);
        c.set_int(dma::D1_CHCR, v & !0x100);
        let frame = c.int(g_SgFrameCount);
        call::<()>(c, F_DebugPrintf, &[g_SgVifResetFmt.into(), frame.into()]);
    }
    let v = c.int(dma::D_CTRL);
    c.set_int(dma::D_CTRL, v & !0xC);
}

pub fn ch_effect_packet_store_strip(c: &mut Ctx, p: u32) {
    if p == 0 {
        c.set_u16(g_ChrStripIndex, 0);
        return;
    }
    let index = c.u16(g_ChrStripIndex) as i32;
    let cur = ring(index);
    c.set_word(g_ChrStripCurVtx, cur);
    let v = resolve(c, p, 0, 0);
    let n = resolve(c, p, vtx::N, -1);
    let u = c.u16(p.wrapping_add(vtx::U));
    let t = c.u16(p.wrapping_add(vtx::T));
    c.set_u16(cur, v);
    c.set_u16(cur.wrapping_add(vtx::N), n);
    c.set_u16(cur.wrapping_add(vtx::U), u);
    c.set_u16(cur.wrapping_add(vtx::T), t);
    if index >= 2 {
        let (a, b) = if (index & 1) != 0 {
            (ring(index - 2), ring(index - 1))
        } else {
            (ring(index - 1), ring(index - 2))
        };
        call::<()>(c, F_Ch_EffectPacketStorePoly, &[a.into(), b.into(), cur.into(), 3i32.into()]);
    }
    c.set_u16(g_ChrStripIndex, (index as u16).wrapping_add(1));
}

pub fn ch_effect_packet_create_main(c: &mut Ctx, arg: u32) {
    let hdr = c.word(arg.wrapping_add(ent::DATA));
    let mut prev_mode: i32 = -1;
    let mut cur_mode: i32 = 0;
    let mut sub = c.word(hdr.wrapping_add(slot::PARTS));
    let mut prev = [0xFFu8; 3];
    let positions = c.word(arg.wrapping_add(ent::POSITIONS));
    let normals = c.word(arg.wrapping_add(ent::NORMALS));
    call::<i32>(c, F_sg_setvtex_and_normal, &[positions.into(), normals.into()]);
    let mut i: i32 = 0;
    while i < c.u16(hdr.wrapping_add(slot::PART_COUNT)) as i32 {
        let material = c.u8(sub.wrapping_add(part::MATERIAL));
        if prev[1] != material {
            prev[1] = material;
            prev_mode = -1;
            call::<()>(c, F_Ch_EffectPacketStoreMAT, &[(material as i16).into()]);
        }
        let texture = c.u8(sub.wrapping_add(part::TEXTURE));
        if prev[2] != texture {
            prev[2] = texture;
            prev_mode = -1;
            call::<()>(c, F_Ch_EffectPacketStoreTEX, &[(texture as i16).into()]);
        }
        let flags = c.u8(sub.wrapping_add(part::FLAGS));
        if prev[0] != flags {
            prev[0] = flags;
            call::<()>(c, F_Ch_EffectPacketStoreTexAttr, &[(flags as i16).into()]);
            cur_mode = ((flags as i32) >> 2) & 1;
        }
        if prev_mode != cur_mode {
            prev_mode = cur_mode;
            call::<()>(c, F_Ch_EffectPacketStorePRG, &[(cur_mode as i16).into()]);
        }
        let mut j: i32 = 0;
        if (flags & 1) != 0 {
            let mut s = c.word(sub.wrapping_add(part::DATA));
            while j < c.u16(sub.wrapping_add(part::COUNT)) as i32 {
                let mut p = s.wrapping_add(c.u8(s.wrapping_add(strip::VERTEX_OFFSET)) as u32);
                let mut k: i32 = 0;
                while k < c.u8(s.wrapping_add(strip::STRIP_COUNT)) as i32 {
                    ch_effect_packet_store_strip(c, 0);
                    let mut m: i32 = 0;
                    while m < c.u8(s.wrapping_add(strip::LENGTHS).wrapping_add(k as u32)) as i32 {
                        ch_effect_packet_store_strip(c, p);
                        p = p.wrapping_add(8);
                        m += 1;
                    }
                    k += 1;
                }
                s = s.wrapping_add(c.u8(s.wrapping_add(strip::QUADWORDS)) as u32 * 16);
                j += 1;
            }
        } else {
            let p0 = c.word(sub.wrapping_add(part::DATA));
            with_stack(c, 3 * vtx::SIZE, |c, tri| {
                let mut p = p0;
                let mut j: i32 = 0;
                while j < ((c.u16(sub.wrapping_add(part::COUNT)) as u32) / 3) as i32 {
                    for k in 0..3u32 {
                        let t = tri.wrapping_add(k * vtx::SIZE);
                        let v = resolve(c, p, 0, 0);
                        let n = resolve(c, p, vtx::N, -1);
                        let u = c.u16(p.wrapping_add(vtx::U));
                        let tt = c.u16(p.wrapping_add(vtx::T));
                        c.set_u16(t, v);
                        c.set_u16(t.wrapping_add(vtx::N), n);
                        c.set_u16(t.wrapping_add(vtx::U), u);
                        c.set_u16(t.wrapping_add(vtx::T), tt);
                        p = p.wrapping_add(8);
                    }
                    // Only three arguments: the count register keeps its value, as in the original.
                    call::<()>(c, F_Ch_EffectPacketStorePoly, &[tri.into(), tri.wrapping_add(8).into(), tri.wrapping_add(16).into()]);
                    j += 1;
                }
            });
        }
        i += 1;
        sub = sub.wrapping_add(part::SIZE);
    }
    call::<()>(c, F_Ch_EffectPacketStoreEND, &[]);
}

game! {
    F_Sg_MFIFOInitState => sg_mfifo_init_state(i32) -> i32;
    F_Sg_GetSpadPtr => sg_get_spad_ptr() -> u32;
    F_Sg_GetSpadPtrOther => sg_get_spad_ptr_other() -> u32;
    F_Sg_GetSpadPtr_thunk => sg_get_spad_ptr_thunk() -> u32;
    F_Sg_MFIFOReset => sg_mfifo_reset();
    F_Sg_GetSpadQwc => sg_get_spad_qwc(i32) -> i32;
    F_SendSpadToMFIFO => send_spad_to_mfifo(u32) -> u32;
    F_Sg_MFIFOGetSpadPtr => sg_mfifo_get_spad_ptr() -> u32;
    F_Sg_MFIFOSendOrGetSpadPtr => sg_mfifo_send_or_get_spad_ptr(u32) -> u32;
    F_Sg_DbReport => sg_db_report();
    F_Sg_MFIFOEnd => sg_mfifo_end();
    F_Sg_MFIFOSpadSync => sg_mfifo_spad_sync();
    F_Sg_MFIFOSync => sg_mfifo_sync();
    F_Ch_EffectPacketStoreStrip => ch_effect_packet_store_strip(u32);
    F_Ch_EffectPacketCreateMain => ch_effect_packet_create_main(u32);
}
