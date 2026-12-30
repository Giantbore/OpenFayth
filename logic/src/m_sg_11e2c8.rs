//! Sg: GS packet writing, debug draw buffer (wireframe primitives drawn through the GS), and test hooks.
use crate::prelude::*;

const TWO_PI: f32 = 3.141592 * 2.0;

/// GsDmaPkt: 0x10 bytes per packet; cmd (GsAdEntry) at offset 0.
mod pkt {
    pub const SIZE: u32 = 0x10;
}

/// GsAdEntry fields.
mod entry {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const Z: u32 = 0x4;
    pub const REG: u32 = 0x8;
}

/// Address of the packet at `index`.
fn gs_packet(c: &Ctx, index: i32) -> u32 {
    c.word(g_SgGsPacket).wrapping_add((index as u32).wrapping_mul(pkt::SIZE))
}

pub fn sg_gs_uv(c: &mut Ctx, x: i32, y: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let e = gs_packet(c, i);
    c.set_long(e + entry::REG, 3);
    c.set_u16(e + entry::X, x.wrapping_shl(4) as u16);
    c.set_u16(e + entry::Y, y.wrapping_shl(4) as u16);
    c.set_int(e + entry::Z, 0);
    c.set_int(g_SgGsPacketIndex, i.wrapping_add(1));
}

pub fn sg_gs_uv2(c: &mut Ctx, x: i32, y: i32) {
    let i = c.int(g_SgGsPacketIndex);
    let e = gs_packet(c, i);
    c.set_long(e + entry::REG, 3);
    c.set_u16(e + entry::X, x.wrapping_shl(4).wrapping_add(0xF) as u16);
    c.set_u16(e + entry::Y, y.wrapping_shl(4).wrapping_add(0xF) as u16);
    c.set_int(e + entry::Z, 0);
    c.set_int(g_SgGsPacketIndex, i.wrapping_add(1));
}

pub fn sg_gs_texflush(c: &mut Ctx) {
    let i = c.int(g_SgGsPacketIndex);
    let e = gs_packet(c, i);
    c.set_long(e + entry::REG, 0x3F);
    c.set_int(g_SgGsPacketIndex, i.wrapping_add(1));
}

pub fn sg_gs0(c: &mut Ctx) {
    let e = gs_packet(c, c.int(g_SgGsPacketIndex));
    c.set_long(e, 0);
    c.set_long(e + 8, 0);
}

pub fn sg_gs_get(c: &mut Ctx) -> u32 {
    gs_packet(c, c.int(g_SgGsPacketIndex))
}

pub fn sg_gs_inc(c: &mut Ctx) {
    let i = c.int(g_SgGsPacketIndex);
    c.set_int(g_SgGsPacketIndex, i.wrapping_add(1));
}

pub fn sg_db_color(c: &mut Ctx, red: i32, green: i32, blue: i32) {
    if c.i8(ffx_debugmode) != 0 {
        let p = c.word(g_SgDbBufferCur);
        c.set_u8(p, 2);
        c.set_u8(p + 1, red as u8);
        c.set_u8(p + 2, green as u8);
        c.set_u8(p + 3, blue as u8);
        c.set_word(g_SgDbBufferCur, p.wrapping_add(4));
    }
}

pub fn sg_db_line(c: &mut Ctx) {
    if c.i8(ffx_debugmode) != 0 {
        let p = c.word(g_SgDbBufferCur);
        c.set_u16(p, 1);
        c.set_u16(p + 2, 1);
        c.set_word(g_SgDbBufferCur, p.wrapping_add(4));
    }
}

pub fn sg_db_line_strip(c: &mut Ctx) {
    if c.i8(ffx_debugmode) != 0 {
        let p = c.word(g_SgDbBufferCur);
        c.set_u16(p, 1);
        c.set_u16(p + 2, 2);
        c.set_word(g_SgDbBufferCur, p.wrapping_add(4));
    }
}

pub fn sg_db_vertex(c: &mut Ctx, v: u32) {
    if c.i8(ffx_debugmode) != 0 {
        let p = c.word(g_SgDbBufferCur);
        c.set_int(p, 3);
        let (x, y, z) = (c.float(v), c.float(v + 4), c.float(v + 8));
        c.set_float(p + 4, x);
        c.set_float(p + 8, y);
        c.set_float(p + 12, z);
        c.set_word(g_SgDbBufferCur, p.wrapping_add(0x10));
    }
}

pub fn sg_db_2d_vertex(c: &mut Ctx, a: i32, b: i32) {
    if c.i8(ffx_debugmode) != 0 {
        let p = c.word(g_SgDbBufferCur);
        c.set_u16(p, 4);
        c.set_u16(p + 2, a as u16);
        c.set_u16(p + 4, b as u16);
        c.set_word(g_SgDbBufferCur, p.wrapping_add(8));
    }
}

pub fn sg_db_box(c: &mut Ctx, x: i32, y: i32, width: i32, height: i32) {
    sg_db_line_strip(c);
    let right = x.wrapping_add(width);
    sg_db_2d_vertex(c, x, y);
    let bottom = y.wrapping_add(height);
    sg_db_2d_vertex(c, right, y);
    sg_db_2d_vertex(c, right, bottom);
    sg_db_2d_vertex(c, x, bottom);
    sg_db_2d_vertex(c, x, y);
}

pub fn sg_db_box_x(c: &mut Ctx, left: i32, top: i32, right: i32, bottom: i32) {
    sg_db_line_strip(c);
    sg_db_2d_vertex(c, left, top);
    sg_db_2d_vertex(c, right, top);
    sg_db_2d_vertex(c, right, bottom);
    sg_db_2d_vertex(c, left, bottom);
    sg_db_2d_vertex(c, left, top);
}

pub fn sg_db_init_tables(c: &mut Ctx) {
    for i in 0..13i32 {
        let a: f32 = fdiv(fmul(i as f32, TWO_PI), 12.0);
        let cs: f32 = call(c, F_cosf, &[a.into()]);
        c.set_float(g_SgDbCosTable + (i as u32) * 4, cs);
        let sn: f32 = call(c, F_sinf, &[a.into()]);
        c.set_float(g_SgDbSinTable + (i as u32) * 4, sn);
    }
}

pub fn sg_db_null(c: &mut Ctx, v: u32, r: f32) {
    with_stack(c, 16, |c, p| {
        sg_db_line(c);
        c.set_float(p, fsub(c.float(v), r));
        c.set_float(p + 4, c.float(v + 4));
        c.set_float(p + 8, c.float(v + 8));
        sg_db_vertex(c, p);
        c.set_float(p, fadd(c.float(v), r));
        sg_db_vertex(c, p);
        c.set_float(p + 4, fsub(c.float(v + 4), r));
        c.set_float(p, c.float(v));
        sg_db_vertex(c, p);
        c.set_float(p + 4, fadd(c.float(v + 4), r));
        sg_db_vertex(c, p);
        c.set_float(p + 8, fsub(c.float(v + 8), r));
        c.set_float(p + 4, c.float(v + 4));
        sg_db_vertex(c, p);
        c.set_float(p + 8, fadd(c.float(v + 8), r));
        sg_db_vertex(c, p);
    });
}

pub fn sg_db_circle(c: &mut Ctx, v: u32, r: f32) {
    with_stack(c, 16, |c, p| {
        sg_db_line_strip(c);
        for i in 0..13u32 {
            let s = c.float(g_SgDbSinTable + i * 4);
            let co = c.float(g_SgDbCosTable + i * 4);
            c.set_float(p, fadd(c.float(v), fmul(s, r)));
            c.set_float(p + 8, fadd(c.float(v + 8), fmul(co, r)));
            c.set_float(p + 4, c.float(v + 4));
            sg_db_vertex(c, p);
        }
    });
}

pub fn sg_db_circle_xy(c: &mut Ctx, v: u32, r: f32) {
    with_stack(c, 16, |c, p| {
        sg_db_line_strip(c);
        for i in 0..13u32 {
            let s = c.float(g_SgDbSinTable + i * 4);
            let co = c.float(g_SgDbCosTable + i * 4);
            c.set_float(p, fadd(c.float(v), fmul(s, r)));
            c.set_float(p + 4, fadd(c.float(v + 4), fmul(co, r)));
            c.set_float(p + 8, c.float(v + 8));
            sg_db_vertex(c, p);
        }
    });
}

pub fn sg_db_circle_yz(c: &mut Ctx, v: u32, r: f32) {
    with_stack(c, 16, |c, p| {
        sg_db_line_strip(c);
        for i in 0..13u32 {
            let s = c.float(g_SgDbSinTable + i * 4);
            let co = c.float(g_SgDbCosTable + i * 4);
            c.set_float(p + 4, fadd(c.float(v + 4), fmul(s, r)));
            c.set_float(p + 8, fadd(c.float(v + 8), fmul(co, r)));
            c.set_float(p, c.float(v));
            sg_db_vertex(c, p);
        }
    });
}

pub fn sg_db_sphere(c: &mut Ctx, v: u32, r: f32) {
    with_stack(c, 16, |c, p| {
        sg_db_circle(c, v, r);
        sg_db_circle_xy(c, v, r);
        sg_db_circle_yz(c, v, r);
        let r2 = fmul(r, r);
        let h = fmul(r, 0.5);
        let nr = fsqrt(fdiv(fsub(fmul(r2, r2), fmul(r2, fmul(h, h))), r2));
        c.set_float(p, c.float(v));
        c.set_float(p + 4, fsub(c.float(v + 4), h));
        c.set_float(p + 8, c.float(v + 8));
        sg_db_circle(c, p, nr);
        c.set_float(p + 4, fadd(c.float(v + 4), h));
        sg_db_circle(c, p, nr);
    });
}

pub fn sg_db_color8(c: &mut Ctx, f: i32) {
    let red = if (f & 2) != 0 { 0xFF } else { 0 };
    let green = if (f & 4) != 0 { 0xFF } else { 0 };
    let blue = if (f & 1) != 0 { 0xFF } else { 0 };
    sg_db_color(c, red, green, blue);
}

pub fn sg_db_init_all(c: &mut Ctx) {
    if c.i8(ffx_debugmode) != 0 {
        let buf: u32 = call(
            c,
            F_user_mallocD,
            &[0x10000i32.into(), 6i32.into(), g_SgDbSrcFileName.into(), 0x209i32.into()],
        );
        c.set_word(g_SgDbBufferCur, buf);
        c.set_word(g_SgDbBufferStart, buf);
        sg_db_init_tables(c);
    }
}

pub fn sg_db_draw(c: &mut Ctx) {
    if c.i8(ffx_debugmode) != 0 {
        // Layout of the locals: m[16] at 0, v[4] at 64, out[4] at 80.
        with_stack(c, 96, |c, base| {
            let (m, v, out) = (base, base + 64, base + 80);
            call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);
            let cam: u32 = call(c, F_Ch_SysGetCameraMatrixPtr, &[]);
            let scr: u32 = call(c, F_Ch_SysGetScreenMatrixPtr, &[]);
            call::<()>(c, F_sceVu0MulMatrix, &[m.into(), cam.into(), scr.into()]);
            let mut p = c.word(g_SgDbBufferCur);
            c.set_u8(p, 0);
            let packet: u32 = call(c, F_Sg_PacketGetPtr, &[]);
            call::<()>(c, F_Sg_GsSetPacket, &[packet.into()]);
            call::<()>(c, F_Sg_GsStart, &[]);
            call::<()>(
                c,
                F_Sg_GsTEST,
                &[
                    1i32.into(),
                    1i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                    0i32.into(),
                ],
            );
            p = c.word(g_SgDbBufferStart);
            while c.u8(p) != 0 {
                match c.u8(p) {
                    1 => {
                        let prim = c.u16(p + 2) as i64;
                        call::<()>(c, F_Sg_GsPRIM, &[prim.into()]);
                        p = p.wrapping_add(4);
                    }
                    2 => {
                        let (r, g, b) = (c.u8(p + 1) as i32, c.u8(p + 2) as i32, c.u8(p + 3) as i32);
                        call::<()>(c, F_Sg_GsRGBAQ, &[r.into(), g.into(), b.into(), 0x80i32.into()]);
                        p = p.wrapping_add(4);
                    }
                    4 => {
                        let (x, y) = (c.u16(p + 2) as i32, c.u16(p + 4) as i32);
                        call::<()>(c, F_Sg_GsXYZF2L, &[x.into(), y.into(), 0i32.into()]);
                        p = p.wrapping_add(8);
                    }
                    3 => {
                        let (x, y, z) = (c.float(p + 4), c.float(p + 8), c.float(p + 12));
                        c.set_float(v, x);
                        c.set_float(v + 4, y);
                        c.set_float(v + 8, z);
                        c.set_float(v + 12, 1.0);
                        p = p.wrapping_add(0x10);
                        call::<()>(
                            c,
                            F_sceVu0RotTransPers,
                            &[out.into(), m.into(), v.into(), 0i32.into()],
                        );
                        let (x, y, z) = (c.int(out), c.int(out + 4), c.int(out + 8));
                        call::<()>(c, F_Sg_GsXYZF2L, &[x.into(), y.into(), z.into()]);
                    }
                    _ => {}
                }
            }
            call::<()>(c, F_Sg_GsEnd, &[]);
            c.set_word(g_SgDbBufferCur, c.word(g_SgDbBufferStart));
        });
    }
}

pub fn sg_dmy(_c: &mut Ctx) {}

pub fn sg_test(c: &mut Ctx, cmd: i32) -> i32 {
    match cmd {
        2 => {
            let buf: u32 = call(
                c,
                F_user_malloc,
                &[0x10000i32.into(), 6i32.into(), g_SgTestSrcFileName.into(), 0xBi32.into()],
            );
            c.set_word(g_SgTestBuf, buf);
        }
        3 => {
            let buf = c.word(g_SgTestBuf);
            call::<()>(c, F_user_free, &[buf.into(), 6i32.into()]);
            call::<()>(c, F_Ch_MemMoveSetTrigger, &[]);
        }
        0 => {
            call::<()>(c, F_Sg_MapSetName, &[g_SgTestMapDirName.into(), 0i32.into()]);
            call::<()>(c, F_Sg_MapSetName, &[g_SgTestMapName.into(), 1i32.into()]);
            call::<()>(c, F_Sg_MapInit, &[]);
        }
        _ => {}
    }
    cmd
}

game! {
    F_Sg_GsUV => sg_gs_uv(i32, i32);
    F_Sg_GsUV2 => sg_gs_uv2(i32, i32);
    F_Sg_GsTEXFLUSH => sg_gs_texflush();
    F_Sg_Gs0 => sg_gs0();
    F_Sg_GsGet => sg_gs_get() -> u32;
    F_Sg_GsInc => sg_gs_inc();
    F_Sg_DbColor => sg_db_color(i32, i32, i32);
    F_Sg_DbLine => sg_db_line();
    F_Sg_DbLineStrip => sg_db_line_strip();
    F_Sg_DbVertex => sg_db_vertex(u32);
    F_Sg_Db2DVertex => sg_db_2d_vertex(i32, i32);
    F_Sg_DbBox => sg_db_box(i32, i32, i32, i32);
    F_Sg_DbBoxX => sg_db_box_x(i32, i32, i32, i32);
    F_Sg_DbInitTables => sg_db_init_tables();
    F_Sg_DbNull => sg_db_null(u32, f32);
    F_Sg_DbCircle => sg_db_circle(u32, f32);
    F_Sg_DbCircleXY => sg_db_circle_xy(u32, f32);
    F_Sg_DbCircleYZ => sg_db_circle_yz(u32, f32);
    F_Sg_DbSphere => sg_db_sphere(u32, f32);
    F_Sg_DbColor8 => sg_db_color8(i32);
    F_Sg_DbInitAll => sg_db_init_all();
    F_Sg_DbDraw => sg_db_draw();
    F_Sg_Dmy => sg_dmy();
    F_Sg_Test => sg_test(i32) -> i32;
}
