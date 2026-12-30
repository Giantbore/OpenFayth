//! Draw accumulation of the yi overlay: DMA packet sends, GS clear and frame packets, mesh bounds, UV mapping and the map draw entry.
use crate::prelude::*;

mod dma_fields {
    pub const CHCR: u32 = 0x0;
}

mod mesh_fields {
    pub const V_OFS: u32 = 0x8;
    pub const H10: u32 = 0x10;
    pub const V_CNT: u32 = 0x12;
}

mod omd_blk {
    pub const B01: u32 = 0x1;
    pub const H02: u32 = 0x2;
    pub const W08: u32 = 0x8;
    pub const W0C: u32 = 0xc;
    pub const W10: u32 = 0x10;
    pub const W14: u32 = 0x14;
    pub const Q18: u32 = 0x18;
    pub const SIZE: u32 = 0x20;
}

mod omd_tri {
    pub const C: u32 = 0x0;
    pub const IDX: u32 = 0xc;
    pub const UV: u32 = 0x14;
}

/// C sign extension of an int into a 64-bit value.
fn sx(v: i32) -> u64 {
    v as i64 as u64
}

/// One 16-byte GIF packet entry: 64-bit data, then the register and a zero word.
fn qw_reg(c: &mut Ctx, p: u32, val: u64, reg: u32) {
    c.set_word(p, val as u32);
    c.set_word(p + 4, (val >> 32) as u32);
    c.set_word(p + 8, reg);
    c.set_word(p + 12, 0);
}

fn yi_log2_16(v: i32) -> i32 {
    let mut r = -1;
    for i in 0..16 {
        if (v >> i) & 1 != 0 {
            r = i;
        }
    }
    r
}

pub fn yi_draw_acc_send_packet(c: &mut Ctx, arg0: u32, arg1: i32) {
    call::<()>(c, F_Sg_MFIFOSync, &[]);
    call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
    let ch = call::<u32>(c, F_sceDmaGetChan, &[2.into()]);
    call::<i32>(c, F_sceDmaSync, &[ch.into(), 0.into(), 0x100.into()]);
    let v = c.u8(ch + dma_fields::CHCR);
    c.set_u8(ch + dma_fields::CHCR, v | 1);
    let v = c.u8(ch + dma_fields::CHCR);
    c.set_u8(ch + dma_fields::CHCR, v | 0x40);
    let v = c.u8(ch + dma_fields::CHCR);
    c.set_u8(ch + dma_fields::CHCR, v & 0x7F);
    // DMA_SET_NORMAL_MODE
    let v = c.u8(ch + dma_fields::CHCR);
    c.set_u8(ch + dma_fields::CHCR, v & 0xF3);
    call::<()>(c, F_FlushCache, &[0.into()]);
    call::<()>(c, F_sceDmaSendN, &[ch.into(), arg0.into(), arg1.into()]);
    call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
}

pub fn yi_draw_acc_send_clear_packet(c: &mut Ctx, frame: u64, scissor: u64, w: i32, h: i32) {
    with_stack(c, 0x200, |c, buf| {
        let mut frame = frame;
        let (mut w, mut h) = (w, h);
        let mut p = buf;
        c.set_word(p, 0x8000);
        c.set_word(p + 4, 0x10000000);
        c.set_word(p + 8, 0xE);
        c.set_word(p + 12, 0);
        p += 16;
        qw_reg(c, p, 0x8000 | (0x8000u64 << 32), 0x18);
        p += 16;
        qw_reg(c, p, 0x01080108, 0x4C);
        p += 16;
        qw_reg(c, p, 0x31000108 | (1u64 << 32), 0x4E);
        p += 16;
        qw_reg(c, p, 0x30000, 0x47);
        p += 16;
        qw_reg(c, p, 6, 0);
        p += 16;
        qw_reg(c, p, 1u64 << 32, 1);
        p += 16;
        qw_reg(c, p, 0x73007000, 5);
        p += 16;
        qw_reg(c, p, 0x8D009000, 5);
        p += 16;
        if frame != 0 {
            frame &= 0xFFFF_FFFF;
            qw_reg(c, p, frame, 0x4C);
        } else {
            qw_reg(c, p, 0x020800D0, 0x4C);
        }
        p += 16;
        let ox: i32;
        let oy: i32;
        let ex: i32;
        let ey: i32;
        if scissor != 0 {
            let x0 = scissor & 0x7FF;
            let x1 = (scissor >> 16) & 0x7FF;
            let y0 = (scissor >> 32) & 0x7FF;
            let y1 = (scissor >> 48) & 0x7FF;
            w = x1.wrapping_sub(x0).wrapping_add(1) as i32;
            h = y1.wrapping_sub(y0).wrapping_add(1) as i32;
            let ty = (y1 as i32 + 1) >> 1;
            let tx = (x1 as i32 + 1) >> 1;
            let oy0 = 0x800 - ty;
            let ox0 = 0x800 - tx;
            qw_reg(c, p, scissor, 0x40);
            p += 16;
            qw_reg(c, p, sx(ox0 << 4) | (((oy0 << 4) as u32 as u64) << 32), 0x18);
            p += 16;
            ox = ox0 + x0 as i32;
            oy = oy0 + y0 as i32;
            ex = ox.wrapping_add(w);
            ey = oy.wrapping_add(h);
        } else {
            let oy0 = 0x800 - h / 2;
            let ox0 = 0x800 - w / 2;
            qw_reg(c, p, sx(ox0 << 4) | (((oy0 << 4) as u32 as u64) << 32), 0x18);
            p += 16;
            ox = ox0;
            oy = oy0;
            ex = ox.wrapping_add(w);
            ey = oy.wrapping_add(h);
        }
        qw_reg(c, p, 0x31000108, 0x4E);
        p += 16;
        qw_reg(c, p, 0x30000, 0x47);
        p += 16;
        qw_reg(c, p, 6, 0);
        p += 16;
        qw_reg(c, p, 0xFF000000 | (1u64 << 32), 1);
        p += 16;
        qw_reg(c, p, sx(ox << 4) | (sx(oy << 4) << 16), 0xD);
        p += 16;
        qw_reg(c, p, sx(ex << 4) | (sx(ey << 4) << 16), 5);
        p += 16;
        qw_reg(c, p, 0x70000, 0x47);
        p += 16;
        qw_reg(c, p, 0, 0x3F);
        p += 16;
        if frame != 0 {
            frame = (frame & 0xFFFF_FFFF) | (0xFF000000u64 << 32);
            qw_reg(c, p, frame, 0x4C);
        } else {
            qw_reg(c, p, 0xFF000000020800D0, 0x4C);
        }
        p += 16;
        let n = ((p - buf) / 16) as i32;
        let w0 = c.word(buf);
        c.set_word(buf, w0 | (n - 1) as u32);
        yi_draw_acc_send_packet(c, buf, n);
    });
}

pub fn yi_draw_acc_send_frame_packet(c: &mut Ctx) {
    with_stack(c, 0x100, |c, pkt| {
        let dbuff = with_stack(c, 4, |c, d| {
            call::<u32>(c, F_Sg_GetDBuffDC, &[d.into()]);
            c.int(d)
        });
        let fbp: u32 = if (dbuff & 1) != 0 { 0 } else { 0x34000 };
        let frame: u64 = ((fbp >> 11) | 0x01080000) as u64;

        c.set_word(pkt, 0x8003);
        c.set_word(pkt + 4, 0x10000000);
        c.set_word(pkt + 8, 0xE);
        c.set_word(pkt + 12, 0);

        let p1 = pkt + 16;
        c.set_word(p1, frame as u32);
        c.set_word(p1 + 4, (frame >> 32) as u32);
        c.set_word(p1 + 8, 0x4C);
        c.set_word(p1 + 12, 0);

        let p2 = pkt + 32;
        c.set_word(p2, 0x02000000);
        c.set_word(p2 + 12, 0);
        c.set_word(p2 + 8, 0x40);
        c.set_word(p2 + 4, 0x01A00000);

        let p3 = pkt + 48;
        c.set_word(p3, 0x7000);
        c.set_word(p3 + 12, 0);
        c.set_word(p3 + 8, 0x18);
        c.set_word(p3 + 4, 0x7300);

        yi_draw_acc_send_packet(c, pkt, 4);
    });
}

pub fn yi_bounds_min_max(c: &mut Ctx, m: u32, min: u32, max: u32) {
    let v_ofs = c.int(m + mesh_fields::V_OFS);
    let mut v = m.wrapping_add(v_ofs as u32);
    for i in 0..3u32 {
        let lo = c.float(g_YiBoundsMinInit);
        c.set_float(min + i * 4, lo);
        let hi = c.float(g_YiBoundsMaxInit);
        c.set_float(max + i * 4, hi);
    }
    c.set_float(min + 12, 1.0);
    c.set_float(max + 12, 1.0);
    let mut i: i32 = 0;
    while i < c.i16(m + mesh_fields::V_CNT) as i32 {
        for j in 0..3u32 {
            if flt(c.float(v + j * 4), c.float(min + j * 4)) {
                let x = c.float(v + j * 4);
                c.set_float(min + j * 4, x);
            }
            if flt(c.float(max + j * 4), c.float(v + j * 4)) {
                let x = c.float(v + j * 4);
                c.set_float(max + j * 4, x);
            }
        }
        v = v.wrapping_add(16);
        i += 1;
    }
}

pub fn yi_poly_tex_map_xz(c: &mut Ctx, mesh_p: u32, min: u32, max: u32, h_arg: i32, _scale: f32, frame: u64, scissor: u64) {
    let mesh = mesh_p;
    let tw: i32;
    let th: i32;
    let clamp: u64;
    let u_off: f32;
    let v_off: f32;
    let u_scale: f32;
    let v_scale: f32;
    if scissor == 0 {
        tw = 0x100;
        th = 0x100;
        clamp = 0x000003FC003FC00A;
        u_off = 0.0;
        v_off = 0.0;
        u_scale = 1.0;
        v_scale = 1.0;
    } else {
        let x0 = scissor & 0x7FF;
        let x1 = (scissor >> 16) & 0x7FF;
        let y0 = (scissor >> 32) & 0x7FF;
        let y1 = (scissor >> 48) & 0x7FF;
        let sw = ftoi(fadd(fsub(x1 as f32, x0 as f32), 1.0));
        let sh = ftoi(fadd(fsub(y1 as f32, y0 as f32), 1.0));
        let fbw = ((frame >> 16) & 0x3F) as u32;
        tw = (fbw << 6) as i32;
        clamp = ((((x0 << 4) | (y0 << 24)) | ((x1 << 14) | 0xA)) | (y1 << 34));
        th = h_arg;
        u_off = fdiv(x0 as f32, tw as f32);
        v_off = fdiv(y0 as f32, th as f32);
        u_scale = fdiv(sw as f32, tw as f32);
        v_scale = fdiv(sh as f32, th as f32);
    }

    let du = fdiv(0.5, tw as f32);
    let dv = fdiv(0.5, th as f32);

    let tex0: u64 = if frame == 0 {
        let lw = yi_log2_16(tw);
        let lh = yi_log2_16(th);
        let t1 = (sx(lw) << 26) | (1u64 << 52);
        let t2 = (sx(lh) << 30) | 0x00221A00u64;
        (t1 | t2) | 0x6000000400000000
    } else {
        let lh = yi_log2_16(th);
        let lw = yi_log2_16(tw);
        let fbp = (frame & 0x1FF) as u32;
        let fbw = ((frame >> 16) & 0x3F) as u32;
        let psm_f = ((frame >> 24) & 0x3F) as u32;
        let tbp = fbp << 5;
        let tbw = fbw << 14;
        let psm = psm_f << 20;
        let t1 = ((psm | (tbp | tbw)) as u64) | (1u64 << 52);
        let t2 = (sx(lh) << 30) | (sx(lw) << 26);
        (t1 | t2) | 0x6000000400000000
    };

    let mut size = [0f32; 4];
    for j in 0..3u32 {
        size[j as usize] = fsub(c.float(max + j * 4), c.float(min + j * 4));
    }

    let verts = mesh.wrapping_add(c.int(mesh + mesh_fields::V_OFS) as u32);
    let h10 = c.u16(mesh + mesh_fields::H10);
    let mut cur = mesh + 0x20;
    if (h10 as i16) > 0 {
        let mut blk = cur;
        let mut blk_cnt: i32 = 1;
        cur += omd_blk::SIZE;
        while c.i8(blk + omd_blk::B01) != -1 {
            c.set_word(blk + omd_blk::W08, tex0 as u32);
            c.set_word(blk + omd_blk::W0C, (tex0 >> 32) as u32);
            c.set_word(blk + omd_blk::W10, tex0 as u32);
            c.set_word(blk + omd_blk::W14, (tex0 >> 32) as u32);
            c.set_long(blk + omd_blk::Q18, clamp);
            let mut i: i32 = 0;
            while i < c.i16(blk + omd_blk::H02) as i32 {
                match c.i8(blk + omd_blk::B01) {
                    0x20 => {
                        for k in 0..12u32 {
                            c.set_u8(cur + omd_tri::C + k, 0x80);
                        }
                        cur += 0x14;
                        blk_cnt = blk_cnt.wrapping_add(1);
                    }
                    0x22 => {
                        let t = cur;
                        cur += 0x20;
                        for k in 0..12u32 {
                            c.set_u8(t + omd_tri::C + k, 0x80);
                        }
                        let ids = [
                            c.u16(t + omd_tri::IDX) as u32,
                            c.u16(t + omd_tri::IDX + 2) as u32,
                            c.u16(t + omd_tri::IDX + 4) as u32,
                        ];
                        let mut uv = [[0f32; 4]; 3];
                        for k in 0..3usize {
                            let vx = c.float(verts.wrapping_add(ids[k].wrapping_mul(16)));
                            uv[k][0] = fdiv(fsub(vx, c.float(min)), size[0]);
                            let vz = c.float(verts.wrapping_add(ids[k].wrapping_mul(16)).wrapping_add(8));
                            uv[k][1] = fdiv(fsub(-vz, c.float(min + 8)), size[2]);
                        }
                        for j in 0..3usize {
                            let p0 = fadd(fadd(fmul(uv[j][0], u_scale), u_off), du);
                            uv[j][0] = p0;
                            let p1 = fadd(fadd(fmul(uv[j][1], v_scale), v_off), dv);
                            uv[j][1] = p1;
                        }
                        for k in 0..3usize {
                            for l in 0..2usize {
                                let s = ftoi(fmul(uv[k][l], 4096.0)) as i16;
                                c.set_u16(t + omd_tri::UV + (k * 4 + l * 2) as u32, s as u16);
                            }
                        }
                        blk_cnt = blk_cnt.wrapping_add(1);
                    }
                    _ => {}
                }
                i += 1;
            }
            if blk_cnt >= c.i16(mesh + mesh_fields::H10) as i32 {
                break;
            }
            blk = cur;
            blk_cnt = blk_cnt.wrapping_add(1);
            cur += omd_blk::SIZE;
        }
    }
}

pub fn yi_packet_conv_to_omd_drawacc(c: &mut Ctx, a0: u32, a1: u32, a2: u32, a3: u32, a4: i32, a5: u64, scissor: u64, scale: f32) -> i32 {
    with_stack(c, 32, |c, min| {
        with_stack(c, 32, |c, max| {
            with_stack(c, 64, |c, mat| {
                let (w, h) = if scissor != 0 {
                    let x0 = (scissor & 0x7FF) as i32;
                    let x1 = ((scissor >> 16) & 0x7FF) as i32;
                    let y0 = ((scissor >> 32) & 0x7FF) as i32;
                    let y1 = ((scissor >> 48) & 0x7FF) as i32;
                    (x1 - x0 + 1, y1 - y0 + 1)
                } else {
                    (0x100, 0x100)
                };

                if a2 == 0 || a3 == 0 {
                    yi_bounds_min_max(c, a1, min, max);
                } else {
                    yi_bounds_min_max(c, a1, min, max);
                    if flt(c.float(a2), c.float(a3)) {
                        let x = c.float(a2);
                        c.set_float(min, x);
                        let y = c.float(a3);
                        c.set_float(max, y);
                    } else {
                        let x = c.float(a3);
                        c.set_float(min, x);
                        let y = c.float(a2);
                        c.set_float(max, y);
                    }
                    if flt(c.float(a2 + 8), c.float(a3 + 8)) {
                        let x = c.float(a2 + 8);
                        c.set_float(min + 8, x);
                        let y = c.float(a3 + 8);
                        c.set_float(max + 8, y);
                    } else {
                        let x = c.float(a3 + 8);
                        c.set_float(min + 8, x);
                        let y = c.float(a2 + 8);
                        c.set_float(max + 8, y);
                    }
                }

                let fw = w as f32;
                let fh = h as f32;
                let t0 = -c.float(min + 8);
                let t1 = -c.float(max + 8);
                c.set_float(max + 8, t0);
                c.set_float(min + 8, t1);

                for i in 0..16u32 {
                    c.set_float(mat + i * 4, 0.0);
                }

                let dz = fsub(c.float(max + 8), c.float(min + 8));
                let dx = fsub(c.float(max), c.float(min));
                let sz = fmul(fdiv(fh, dz), scale);
                let sx = fmul(fdiv(fw, dx), scale);
                let cz = fmul(fadd(fmul(dz, 0.5), c.float(min + 8)), sz);
                let cx = fmul(fadd(fmul(dx, 0.5), c.float(min)), sx);

                c.set_float(mat, sx);
                c.set_float(mat + 24, -1.0);
                c.set_float(mat + 36, -sz);
                // The scissor fields are read from the scissor value (0 when there is no scissor).
                let x0 = (scissor & 0x7FF) as i32 >> 1;
                let y0 = ((scissor >> 32) & 0x7FF) as i32 >> 1;
                c.set_float(mat + 48, fsub((x0 + 0x800) as f32, cx));
                c.set_float(mat + 52, fsub((y0 + 0x800) as f32, cz));
                c.set_float(mat + 56, fsub(1000.0, c.float(min + 4)));
                c.set_float(mat + 60, 1.0);

                call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
                call::<()>(c, F_op_gs1_transfer, &[]);
                call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
                yi_draw_acc_send_clear_packet(c, a5, scissor, w, h);
                call::<()>(c, F_yiSendTexPacket, &[a0.into()]);
                call::<()>(c, F_yiSendClutPacket, &[a0.into()]);
                let packet = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
                call::<()>(c, F_op_md_draw_map_test, &[a1.into(), mat.into(), packet.into()]);
                call::<i32>(c, F_sceGsSyncPath, &[0.into(), 0.into()]);
                yi_draw_acc_send_frame_packet(c);
                yi_poly_tex_map_xz(c, a1, min, max, a4, scale, a5, scissor);
                0
            })
        })
    })
}

game! {
    F_yiDrawAcc_SendPacket => yi_draw_acc_send_packet(u32, i32);
    F_yiDrawAcc_SendClearPacket => yi_draw_acc_send_clear_packet(u64, u64, i32, i32);
    F_yiDrawAcc_SendFramePacket => yi_draw_acc_send_frame_packet();
    F_yiBoundsMinMax => yi_bounds_min_max(u32, u32, u32);
    F_yiPolyTexMapXZ => yi_poly_tex_map_xz(u32, u32, u32, i32, f32, u64, u64);
    F_yiPacketConvToOMD_DRAWACC => yi_packet_conv_to_omd_drawacc(u32, u32, u32, u32, i32, u64, u64, f32) -> i32;
}
