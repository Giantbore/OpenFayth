//! GS packet builder: appends GS register writes (frame, zbuf, scissor, offset, test, alpha, vertices) to the DMA packet in memory.
use crate::prelude::*;

const PSMZ24: i32 = 0x31;

mod gs_reg {
    pub const RGBAQ: u64 = 0x01;
    pub const TEX1_1: u64 = 0x14;
    pub const XYOFFSET_1: u64 = 0x18;
    pub const XYOFFSET_2: u64 = 0x19;
    pub const SCISSOR_1: u64 = 0x40;
    pub const SCISSOR_2: u64 = 0x41;
    pub const ALPHA_1: u64 = 0x42;
    pub const DIMX: u64 = 0x44;
    pub const DTHE: u64 = 0x45;
    pub const TEST_1: u64 = 0x47;
    pub const TEST_2: u64 = 0x48;
    pub const FRAME_1: u64 = 0x4C;
    pub const FRAME_2: u64 = 0x4D;
    pub const ZBUF_1: u64 = 0x4E;
    pub const ZBUF_2: u64 = 0x4F;
}

/// Layout of GsDmaPkt (16 bytes) and of its fields.
mod gs_pkt {
    pub const SIZE: u32 = 16;
    pub const RAW: u32 = 0x0;
    pub const REG: u32 = 0x8;
    pub const TAG: u32 = 0x0;
    pub const XYZ_X: u32 = 0x0;
    pub const XYZ_Y: u32 = 0x2;
    pub const XYZ_Z: u32 = 0x4;
}

/// C int sign-extended to 64 bits, as `(u64)(v)` does.
fn ext(v: i32) -> u64 {
    v as i64 as u64
}

/// Address of packet slot `i` (`&g_SgGsPacket[i]`).
fn slot(c: &Ctx, i: i32) -> u32 {
    c.word(g_SgGsPacket).wrapping_add((i as u32).wrapping_mul(gs_pkt::SIZE))
}

fn clear_qword(c: &mut Ctx, at: u32) {
    c.set_long(at, 0);
    c.set_long(at + 8, 0);
}

/// Bit-field assignment on the 64-bit word at `at`: `bits` bits from bit `lo`, other bits kept.
fn put_bits(c: &mut Ctx, at: u32, lo: u32, bits: u32, v: u64) {
    let mask = ((1u64 << bits) - 1) << lo;
    let old = c.long(at);
    c.set_long(at, (old & !mask) | ((v << lo) & mask));
}

/// Writes a command (`cmd.data.raw`) then its register (`cmd.reg.d`).
fn put_reg(c: &mut Ctx, at: u32, value: u64, reg: u64) {
    c.set_long(at + gs_pkt::RAW, value);
    c.set_long(at + gs_pkt::REG, reg);
}

/// Moves the packet index on by one, after the command at the current slot.
fn next_index(c: &mut Ctx, i: i32) {
    c.set_int(g_SgGsPacketIndex, i.wrapping_add(1));
}

fn gs_rgbaq(r: i32, g: i32, b: i32, a: i32, q: i32) -> u64 {
    ext(r) | (ext(g) << 8) | (ext(b) << 16) | (ext(a) << 24) | (ext(q) << 32)
}

fn gs_zbuf(zbp: i32, psm: i32, zmsk: i32) -> u64 {
    ext(zbp) | (ext(psm) << 24) | (ext(zmsk) << 32)
}

fn gs_scissor(x0: i32, x1: i32, y0: i32, y1: i32) -> u64 {
    ext(x0) | (ext(x1) << 16) | (ext(y0) << 32) | (ext(y1) << 48)
}

fn gs_xyoffset(x: i32, y: i32) -> u64 {
    ext(x) | (ext(y) << 32)
}

fn gs_test(ate: i32, atst: i32, aref: i32, afail: i32, date: i32, datm: i32, zte: i32, ztst: i32) -> u64 {
    ext(ate) | (ext(atst) << 1) | (ext(aref) << 4) | (ext(afail) << 12)
        | (ext(date) << 14) | (ext(datm) << 15) | (ext(zte) << 16) | (ext(ztst) << 17)
}

fn gs_alpha(a: i32, b: i32, c: i32, d: i32, fix: i32) -> u64 {
    ext(a) | (ext(b) << 2) | (ext(c) << 4) | (ext(d) << 6) | (ext(fix) << 32)
}

/// Frame register written through the bit-field view of the packet slot.
fn put_frame(c: &mut Ctx, fbp: i32, fbw: i32, psm: i32, reg: u64, fbmsk: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    c.set_long(at, 0);
    put_bits(c, at, 0, 9, ext(fbp));
    put_bits(c, at, 16, 6, ext(fbw));
    put_bits(c, at, 24, 6, ext(psm));
    c.set_long(at + gs_pkt::REG, reg);
    put_bits(c, at, 32, 32, ext(fbmsk));
    next_index(c, i);
}

/// Scissor bounds, clamped to the screen.
fn scissor_clamp(c: &Ctx, x0: i32, x1: i32, y0: i32, y1: i32) -> (i32, i32, i32, i32) {
    let w = c.int(g_SgScreenWidth);
    let h = c.int(g_SgScreenHeight);
    let x0 = if x0 < 0 { 0 } else { x0 };
    let x1 = if x1 > w.wrapping_sub(1) { w.wrapping_sub(1) } else { x1 };
    let y0 = if y0 < 0 { 0 } else { y0 };
    let y1 = if y1 > h.wrapping_sub(1) { h.wrapping_sub(1) } else { y1 };
    (x0, x1, y0, y1)
}

fn put_scissor(c: &mut Ctx, x0: i32, x1: i32, y0: i32, y1: i32, reg: u64) {
    let (x0, x1, y0, y1) = scissor_clamp(c, x0, x1, y0, y1);
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_scissor(x0, x1, y0, y1), reg);
    next_index(c, i);
}

/// Half-screen offsets used for the vertex coordinates.
fn vertex_offsets(c: &Ctx) -> (i32, i32) {
    let w = c.int(g_SgScreenWidth);
    let h = c.int(g_SgScreenHeight);
    ((0x1000i32.wrapping_sub(w)) / 2, (0x1000i32.wrapping_sub(h)) / 2)
}

fn put_xyz_f2(c: &mut Ctx, x: i32, y: i32, z: i32) {
    let (ox, oy) = vertex_offsets(c);
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    c.set_u16(at + gs_pkt::XYZ_X, (x.wrapping_add(ox) << 4) as u16);
    c.set_u16(at + gs_pkt::XYZ_Y, (y.wrapping_add(oy) << 4) as u16);
    c.set_int(at + gs_pkt::XYZ_Z, z);
    c.set_long(at + gs_pkt::REG, 4);
    next_index(c, i);
}

pub fn sg_gs_set_packet(c: &mut Ctx, buf: u32) {
    if buf != 0 {
        c.set_word(g_SgGsPacket, buf);
    } else {
        let p = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
        c.set_word(g_SgGsPacket, p);
    }
    c.set_int(g_SgGsPacketIndex, 1);
}

pub fn sg_gs_start(c: &mut Ctx) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    clear_qword(c, at);
    c.set_word(g_SgGsPacketHead, at);
    c.set_int(g_SgGsPacketStartIdx, i);
    put_reg(c, at, 0x1000_0000_0000_04D2, 0xE);
    next_index(c, i);
}

pub fn sg_gs_start_vif(c: &mut Ctx) {
    c.set_int(g_SgGsPacketIndex, 3);
}

pub fn sg_gs_end2(c: &mut Ctx) -> u32 {
    let idx = c.int(g_SgGsPacketIndex);
    let base = slot(c, 0);
    clear_qword(c, base);
    c.set_word(base, (idx.wrapping_sub(1) as u32) | 0x1000_0000);
    let p1 = slot(c, 1);
    c.set_long(p1, 0);
    c.set_word(p1 + 8, 0x1000_0000);
    c.set_word(p1 + 12, (idx.wrapping_sub(2) as u32) | 0x5000_0000);
    let p2 = slot(c, 2);
    c.set_long(p2, (((idx.wrapping_sub(3)) | 0x8000) as u32 as u64) | (1u64 << 60));
    c.set_long(p2 + 8, 0xE);
    slot(c, idx)
}

pub fn sg_gs_sync(c: &mut Ctx) {
    let ch = c.word(dmaGif);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0i32.into(), 0i32.into()]);
}

pub fn sg_gs_end(c: &mut Ctx) {
    let head = c.word(g_SgGsPacketHead);
    let idx = c.int(g_SgGsPacketIndex);
    let start = c.int(g_SgGsPacketStartIdx);
    put_bits(c, head + gs_pkt::TAG, 0, 15, ext(idx.wrapping_sub(start).wrapping_sub(1)));
    let i = idx;
    let at = slot(c, i);
    put_reg(c, at, 0x1000_0000_0000_8001, 0xF);
    let next = i.wrapping_add(1);
    c.set_int(g_SgGsPacketIndex, next);
    let base = slot(c, 0);
    clear_qword(c, base);
    c.set_word(base, (next as u32) | 0x7000_0000);
    call::<()>(c, F_FlushCache, &[0i32.into()]);
    let ch = c.word(dmaGif);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0i32.into(), 0i32.into()]);
    let ch = c.word(dmaGif);
    let pk = c.word(g_SgGsPacket);
    call::<()>(c, F_sceDmaSend, &[ch.into(), pk.into()]);
}

pub fn sg_gs_prim(c: &mut Ctx, v: i64) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, v as u64, 0);
    next_index(c, i);
}

pub fn sg_gs_rgbaq(c: &mut Ctx, r: i32, g: i32, b: i32, a: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_rgbaq(r, g, b, a, 0), gs_reg::RGBAQ);
    next_index(c, i);
}

pub fn sg_gs_rgbaqz(c: &mut Ctx, r: i32, g: i32, b: i32, a: i32, q: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_rgbaq(r, g, b, a, q), gs_reg::RGBAQ);
    next_index(c, i);
}

pub fn sg_gs_zbuf(c: &mut Ctx, zmsk: i32) {
    let zbp = call::<i32>(c, F_Sg_VramGetAddrZ, &[]) / 2048;
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_zbuf(zbp, PSMZ24, zmsk), gs_reg::ZBUF_1);
    next_index(c, i);
}

pub fn sg_gs_zbuf2(c: &mut Ctx, zmsk: i32) {
    let zbp = call::<i32>(c, F_Sg_VramGetAddrZ, &[]) / 2048;
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_zbuf(zbp, PSMZ24, zmsk), gs_reg::ZBUF_2);
    next_index(c, i);
}

pub fn sg_gs_frame(c: &mut Ctx, a: i32, b: i32) {
    let w = c.int(g_SgScreenWidth) / 64;
    put_frame(c, a, w, 1, gs_reg::FRAME_1, b);
}

pub fn sg_gs_frame2(c: &mut Ctx, a: i32, b: i32) {
    let w = c.int(g_SgScreenWidth) / 64;
    put_frame(c, a, w, 1, gs_reg::FRAME_2, b);
}

pub fn sg_gs_frame_16(c: &mut Ctx, a: i32, b: i32) {
    put_frame(c, a, 8, 10, gs_reg::FRAME_1, b);
}

pub fn sg_gs_frame2_16(c: &mut Ctx, a: i32, b: i32) {
    put_frame(c, a, 8, 10, gs_reg::FRAME_2, b);
}

pub fn sg_gs_scissor2(c: &mut Ctx, x0: i32, x1: i32, y0: i32, y1: i32) {
    put_scissor(c, x0, x1, y0, y1, gs_reg::SCISSOR_2);
}

pub fn sg_gs_scissor(c: &mut Ctx, x0: i32, x1: i32, y0: i32, y1: i32) {
    put_scissor(c, x0, x1, y0, y1, gs_reg::SCISSOR_1);
}

/// XYOFFSET value for the screen centre shifted by (x, y).
fn xyoffset_value(c: &Ctx, x: i32, y: i32) -> u64 {
    let w = c.int(g_SgScreenWidth);
    let h = c.int(g_SgScreenHeight);
    gs_xyoffset(
        0x8000i32.wrapping_sub((w / 2).wrapping_add(x) << 4),
        0x8000i32.wrapping_sub((h / 2).wrapping_add(y) << 4),
    )
}

pub fn sg_gs_xyoffset2(c: &mut Ctx, x: i32, y: i32) {
    let v = xyoffset_value(c, x, y);
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, v, gs_reg::XYOFFSET_2);
    next_index(c, i);
}

pub fn sg_gs_xyoffset(c: &mut Ctx, x: i32, y: i32) {
    let v = xyoffset_value(c, x, y);
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, v, gs_reg::XYOFFSET_1);
    next_index(c, i);
}

pub fn sg_gs_xyoffset2h(c: &mut Ctx, x: i32, y: i32, w: i32) {
    let v = gs_xyoffset(
        0x8000i32.wrapping_sub(x.wrapping_add(0x100) << 4),
        0x8000i32.wrapping_sub(y.wrapping_add(0xD0) << 4).wrapping_add(w),
    );
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, v, gs_reg::XYOFFSET_2);
    next_index(c, i);
}

pub fn sg_gs_dthe(c: &mut Ctx, v: i64) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, v as u64, gs_reg::DTHE);
    next_index(c, i);
}

pub fn sg_gs_dimx(c: &mut Ctx) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, (-4i64) as u64, gs_reg::DIMX);
    next_index(c, i);
}

pub fn sg_gs_test(c: &mut Ctx, ate: i32, atst: i32, aref: i32, afail: i32, date: i32, datm: i32, zte: i32, ztst: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_test(ate, atst, aref, afail, date, datm, zte, ztst), gs_reg::TEST_1);
    next_index(c, i);
}

pub fn sg_gs_test2(c: &mut Ctx, ate: i32, atst: i32, aref: i32, afail: i32, date: i32, datm: i32, zte: i32, ztst: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    put_reg(c, at, gs_test(ate, atst, aref, afail, date, datm, zte, ztst), gs_reg::TEST_2);
    next_index(c, i);
}

pub fn sg_gs_alpha(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32, fix: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    clear_qword(c, at);
    put_reg(c, at, gs_alpha(a, b, cc, d, fix), gs_reg::ALPHA_1);
    next_index(c, i);
}

pub fn sg_gs_tex_hokan(c: &mut Ctx, on: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    let raw: u64 = if on != 0 { 0x25 } else { 5 };
    c.set_long(at + gs_pkt::RAW, raw);
    next_index(c, i);
    c.set_long(at + gs_pkt::REG, gs_reg::TEX1_1);
}

pub fn sg_gs_xyzf2(c: &mut Ctx, x: i32, y: i32) {
    let (ox, oy) = vertex_offsets(c);
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    c.set_long(at + gs_pkt::REG, 4);
    c.set_u16(at + gs_pkt::XYZ_X, (x.wrapping_add(ox) << 4) as u16);
    c.set_u16(at + gs_pkt::XYZ_Y, (y.wrapping_add(oy) << 4) as u16);
    c.set_int(at + gs_pkt::XYZ_Z, 0);
    next_index(c, i);
}

pub fn sg_gs_xyzf2_xyz(c: &mut Ctx, x: i32, y: i32, z: i32) {
    put_xyz_f2(c, x, y, z);
}

pub fn sg_gs_xyzf2l(c: &mut Ctx, arg0: i32, arg1: i32, arg2: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let at = slot(c, i);
    c.set_u16(at + gs_pkt::XYZ_X, arg0 as u16);
    c.set_u16(at + gs_pkt::XYZ_Y, arg1 as u16);
    c.set_int(at + gs_pkt::XYZ_Z, 0);
    c.set_long(at + gs_pkt::REG, if arg2 < 0 { 0xC } else { 4 });
    next_index(c, i);
}

pub fn sg_gs_xyzf2v(c: &mut Ctx, x: i32, y: i32, z: i32) {
    put_xyz_f2(c, x, y, z);
}

game! {
    F_Sg_GsSetPacket => sg_gs_set_packet(u32);
    F_Sg_GsStart => sg_gs_start();
    F_Sg_GsStartVIF => sg_gs_start_vif();
    F_Sg_GsEnd2 => sg_gs_end2() -> u32;
    F_Sg_GsSync => sg_gs_sync();
    F_Sg_GsEnd => sg_gs_end();
    F_Sg_GsPRIM => sg_gs_prim(i64);
    F_Sg_GsRGBAQ => sg_gs_rgbaq(i32, i32, i32, i32);
    F_Sg_GsRGBAQZ => sg_gs_rgbaqz(i32, i32, i32, i32, i32);
    F_Sg_GsZBUF => sg_gs_zbuf(i32);
    F_Sg_GsZBUF2 => sg_gs_zbuf2(i32);
    F_Sg_GsFRAME => sg_gs_frame(i32, i32);
    F_Sg_GsFRAME2 => sg_gs_frame2(i32, i32);
    F_Sg_GsFRAME_16 => sg_gs_frame_16(i32, i32);
    F_Sg_GsFRAME2_16 => sg_gs_frame2_16(i32, i32);
    F_Sg_GsSCISSOR2 => sg_gs_scissor2(i32, i32, i32, i32);
    F_Sg_GsSCISSOR => sg_gs_scissor(i32, i32, i32, i32);
    F_Sg_GsXYOFFSET2 => sg_gs_xyoffset2(i32, i32);
    F_Sg_GsXYOFFSET => sg_gs_xyoffset(i32, i32);
    F_Sg_GsXYOFFSET2H => sg_gs_xyoffset2h(i32, i32, i32);
    F_Sg_GsDTHE => sg_gs_dthe(i64);
    F_Sg_GsDIMX => sg_gs_dimx();
    F_Sg_GsTEST => sg_gs_test(i32, i32, i32, i32, i32, i32, i32, i32);
    F_Sg_GsTEST2 => sg_gs_test2(i32, i32, i32, i32, i32, i32, i32, i32);
    F_Sg_GsALPHA => sg_gs_alpha(i32, i32, i32, i32, i32);
    F_Sg_GsTexHokan => sg_gs_tex_hokan(i32);
    F_Sg_GsXYZF2 => sg_gs_xyzf2(i32, i32);
    F_Sg_GsXYZF2_XYZ => sg_gs_xyzf2_xyz(i32, i32, i32);
    F_Sg_GsXYZF2L => sg_gs_xyzf2l(i32, i32, i32);
    F_Sg_GsXYZF2V => sg_gs_xyzf2v(i32, i32, i32);
}
