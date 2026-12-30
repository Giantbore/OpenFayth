//! Screen fade: GS/DMA packets for the screen wipe, the fog defaults and the fade line.
use crate::prelude::*;

/// Offsets in YiRenderWork (from layout.txt).
mod rw {
    pub const CAMERA_MATRIX: u32 = 0x67f90;
    pub const W9F1F8: u32 = 0x9f1f8;
    pub const F68390: u32 = 0x68390;
    pub const WC0DE0: u32 = 0xc0de0;
    pub const FC0DE4: u32 = 0xc0de4;
    pub const FC0DE8: u32 = 0xc0de8;
    pub const FC0DEC: u32 = 0xc0dec;
    pub const WC0DF0: u32 = 0xc0df0;
    pub const WC0DF4: u32 = 0xc0df4;
    pub const FC0DF8: u32 = 0xc0df8;
    pub const FC0DFC: u32 = 0xc0dfc;
    pub const FC0E00: u32 = 0xc0e00;
    pub const FC0E04: u32 = 0xc0e04;
    pub const WC0E08: u32 = 0xc0e08;
    pub const BC0E0C: u32 = 0xc0e0c;
    pub const BC0E0D: u32 = 0xc0e0d;
    pub const BC0E0E: u32 = 0xc0e0e;
    pub const WC0E10: u32 = 0xc0e10;
}

/// DMA channel registers: chcr is the word at offset 0 (byte 0 holds the control bits).
const CHCR: u32 = 0x0;

/// A GS packet quadword (w[4]): the tag or an A+D pair, written word by word.
fn gs_tag(c: &mut Ctx, p: u32, w0: u32, w1: u32, w2: u32) {
    c.set_word(p, w0);
    c.set_word(p + 4, w1);
    c.set_word(p + 8, w2);
    c.set_word(p + 12, 0);
}

fn gs_ad(c: &mut Ctx, p: u32, val: u64, reg: u32) {
    c.set_word(p, val as u32);
    c.set_word(p + 4, (val >> 32) as u32);
    c.set_word(p + 8, reg);
    c.set_word(p + 12, 0);
}

/// TEX0 for a buffer base: the 32-bit value is sign-extended to 64 bits, then the fixed high part is or-ed in.
fn yi_tex0(tbp: u32) -> u64 {
    ((tbp | 0x2412_0000) as i32 as i64 | 0x6000_0006_4000_0000i64) as u64
}

/// Sends a DMA packet on channel 2 (GIF), synchronised and in normal mode.
pub fn yi_screff_send_packet(c: &mut Ctx, arg0: u32, arg1: i32) {
    call::<()>(c, F_Sg_MFIFOSync, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2.into()]);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0.into(), 0x100.into()]);
    let v = c.u8(ch + CHCR);
    c.set_u8(ch + CHCR, v | 1);
    let v = c.u8(ch + CHCR);
    c.set_u8(ch + CHCR, v | 0x40);
    let v = c.u8(ch + CHCR);
    c.set_u8(ch + CHCR, v & 0x7F);
    // DMA_SET_NORMAL_MODE
    let v = c.u8(ch + CHCR);
    c.set_u8(ch + CHCR, v & 0xF3);
    call::<()>(c, F_FlushCache, &[0.into()]);
    call::<i32>(c, F_sceDmaSendN, &[ch.into(), arg0.into(), arg1.into()]);
}

/// Draws the wipe if the display mode is 0, otherwise resets the frame counter.
pub fn yi_screff_entry(c: &mut Ctx, s: u32, _a: i32) {
    let mode = call::<i32>(c, F_Sg_GetDispMode, &[]) as i8;
    if mode == 0 {
        call::<()>(c, F_yiScreff_draw, &[s.into()]);
    } else {
        c.set_int(s + rw::WC0E10, 0);
    }
}

pub fn yi_screff_init(c: &mut Ctx, s: u32) {
    c.set_word(s + rw::WC0DE0, 0);
}

pub fn yi_render_initfog(c: &mut Ctx, s: u32) {
    c.set_float(s + rw::FC0DE8, 0.0);
    c.set_float(s + rw::FC0DEC, 0.0);
    c.set_word(s + rw::WC0DF0, 0);
    c.set_word(s + rw::WC0DF4, 0);
    c.set_float(s + rw::FC0DE4, 0.0);
    c.set_float(s + rw::FC0DF8, 0.03);
    c.set_float(s + rw::FC0DFC, 0.02);
    c.set_float(s + rw::FC0E00, 0.005);
    c.set_float(s + rw::FC0E04, 64.0);
    c.set_int(s + rw::WC0E08, 0x60);
    c.set_u8(s + rw::BC0E0C, 0x80);
    c.set_u8(s + rw::BC0E0D, 0x80);
    c.set_u8(s + rw::BC0E0E, 0x80);
}

/// Vertical position of the fade line on screen, from the camera matrix (inverted) and the fade point.
pub fn yi_screff_calc_fade_line(c: &mut Ctx, s: u32) -> f32 {
    // Stack block: m (64 bytes, YiMatrix) at 0, v (YiVec4) at 64, out (YiVec4) at 80.
    with_stack(c, 96, |c, base| {
        let (m, v, out) = (base, base + 64, base + 80);
        let g = g_YiScreffFadeLinePointInit;
        for i in 0..4u32 {
            let f = c.float(g + i * 4);
            c.set_float(v + i * 4, f);
        }
        let fade = c.float(s + rw::FC0DE4);
        c.set_float(v + 4, -fade);
        for i in 0..16u32 {
            let w = c.word(s + rw::CAMERA_MATRIX + i * 4);
            c.set_word(m + i * 4, w);
        }
        call::<()>(c, F_sceVu0InversMatrix, &[m.into(), m.into()]);
        call::<()>(c, F_sceVu0ApplyMatrix, &[out.into(), m.into(), v.into()]);
        let oy = c.float(out + 4);
        let f68390 = c.float(s + rw::F68390);
        let d = fmul(fdiv(208.0, f68390), 64.0);
        fsub(fmul(fdiv(oy, d), 208.0), 208.0)
    })
}

/// Clear packet: built in a local array only, nothing outside sees it.
pub fn yi_screff_build_clear_packet(_c: &mut Ctx) {
    let mut pkt = [0u32; 64];

    pkt[0] = 0x8008;
    pkt[1] = 0x10000000;
    pkt[2] = 0xE;
    pkt[3] = 0;

    pkt[4] = 0x010800D0;
    pkt[5] = 0;
    pkt[6] = 0x4C;
    pkt[7] = 0;

    pkt[8] = 0x20000;
    pkt[9] = 0;
    pkt[10] = 0x47;
    pkt[11] = 0;

    pkt[12] = 6;
    pkt[13] = 0;
    pkt[14] = 0;
    pkt[15] = 0;

    pkt[16] = 0x80000000;
    pkt[19] = 0;
    pkt[18] = 1;
    pkt[17] = 0x3F800000;

    pkt[20] = 0x73007000;
    pkt[21] = 0;
    pkt[22] = 0xD;
    pkt[23] = 0;

    pkt[24] = 0x8D009000;
    pkt[25] = 0;
    pkt[26] = 5;
    pkt[27] = 0;

    pkt[28] = 0;
    pkt[29] = 0;
    pkt[30] = 0x3F;
    pkt[31] = 0;
}

/// Frame capture: once the counter reaches 10, sends two GIF packets that copy the frame buffer.
pub fn yi_screff_capture_frame_after_delay(c: &mut Ctx, s: u32) {
    let frames = c.int(s + rw::WC0E10);
    if frames != 10 {
        c.set_int(s + rw::WC0E10, frames.wrapping_add(1));
        return;
    }

    let dbuf = with_stack(c, 4, |c, d| {
        call::<u32>(c, F_Sg_GetDBuffDC, &[d.into()]);
        c.int(d)
    });
    let mut fbp: u32 = 0x34000;
    if (dbuf & 1) != 0 {
        fbp = 0;
    }

    let pkt = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
    gs_tag(c, pkt, 0x8000, 0x10000000, 0xE);
    let mut p = pkt + 16;
    gs_ad(c, p, 0x020800D0, 0x4C);
    p += 16;
    // Q register: zeroed quadword with 0x3F written in the low word of w[2].
    let q = p;
    p += 16;
    c.set_word(q, 0);
    c.set_word(q + 4, 0);
    c.set_word(q + 8, 0x3F);
    c.set_word(q + 12, 0);
    let w9 = c.word(s + rw::W9F1F8);
    gs_ad(c, p, ((w9 >> 11) | 0x01000000) as u64 | (1u64 << 32), 0x4E);
    p += 16;
    gs_ad(c, p, 0, 0x45);
    p += 16;
    gs_ad(c, p, 0x20000, 0x47);
    p += 16;
    let c1: u32 = 1;
    call::<i32>(c, F_yiHighestBit16, &[0x200.into()]);
    call::<i32>(c, F_yiHighestBit16, &[0x1A0.into()]);
    gs_ad(c, p, 0x68000800005u64, 8);
    p += 16;
    gs_ad(c, p, 0x8000000080u64, 0x3B);
    p += 16;
    gs_ad(c, p, yi_tex0(fbp / 64), 6);
    p += 16;
    gs_ad(c, p, 0x261, 0x14);
    p += 16;
    gs_ad(c, p, 0x16, 0);
    p += 16;
    gs_ad(c, p, 0x3F80000080808080u64, c1);
    p += 16;
    gs_ad(c, p, 0, 2);
    p += 16;
    gs_ad(c, p, 0x73007000, 0xD);
    p += 16;
    gs_ad(c, p, 0x3F5000003F800000u64, 2);
    p += 16;
    gs_ad(c, p, 0x8D009000, 5);
    p += 16;
    gs_ad(c, p, 0, 0x3F);
    p += 16;
    let n = ((p - pkt) / 16) as i32;
    let tag = c.word(pkt) | (n - 1) as u32;
    c.set_word(pkt, tag);
    yi_screff_send_packet(c, pkt, n);

    let pkt = p;
    gs_tag(c, pkt, 0x8000, 0x10000000, 0xE);
    p = pkt + 16;
    gs_ad(c, p, (0x01080000 | (fbp / 2048)) as i32 as i64 as u64, 0x4C);
    p += 16;
    gs_ad(c, p, 0, 0x45);
    p += 16;
    let w9 = c.word(s + rw::W9F1F8);
    gs_ad(c, p, ((w9 >> 11) | 0x31000000) as u64, 0x4E);
    p += 16;
    gs_ad(c, p, 0x20000, 0x47);
    p += 16;
    let n = ((p - pkt) / 16) as i32;
    let tag = c.word(pkt) | (n - 1) as u32;
    c.set_word(pkt, tag);
    yi_screff_send_packet(c, pkt, n);

    call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
    let frames = c.int(s + rw::WC0E10);
    c.set_int(s + rw::WC0E10, frames.wrapping_add(1));
}

game! {
    F_yiScreff_SendPacket => yi_screff_send_packet(u32, i32);
    F_yiScreff_entry => yi_screff_entry(u32, i32);
    F_yiScreff_init => yi_screff_init(u32);
    F_yiRender_initfog => yi_render_initfog(u32);
    F_yiScreff_CalcFadeLine => yi_screff_calc_fade_line(u32) -> f32;
    F_yiScreff_BuildClearPacket => yi_screff_build_clear_packet();
    F_yiScreff_CaptureFrameAfterDelay => yi_screff_capture_frame_after_delay(u32);
}
