//! Abmap (world map): node and link cells, drawing of rects, shapes, windows and text, panels, pad reading and item spheres.
use crate::prelude::*;

mod abm_work {
    pub const NODE_COUNT: u32 = 0x2;
    pub const LINK_COUNT: u32 = 0x4;
    pub const NODES: u32 = 0x808;
    pub const LINKS: u32 = 0xa808;
    pub const POINTS: u32 = 0x11090;
    pub const LIGHT_POSITIONS: u32 = 0x114d0;
    pub const LIGHT_COLORS: u32 = 0x11510;
    pub const TEXT_ALPHA: u32 = 0x11569;
    pub const CURRENT_PLAYER: u32 = 0x1156c;
    pub const LABEL_LAYOUT_DIRTY: u32 = 0x11577;
    pub const NOTICE: u32 = 0x11608;
}

mod abm_node {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const PARAMETER_ID: u32 = 0x6;
    pub const CELL: u32 = 0xa;
    pub const FLAGS: u32 = 0x21;
    pub const SELECTION_FLAGS: u32 = 0x22;
    pub const SIZE: u32 = 0x28;
}

mod abm_link {
    pub const NODE_A: u32 = 0x0;
    pub const NODE_B: u32 = 0x2;
    pub const CELL_A: u32 = 0x8;
    pub const CELL_B: u32 = 0xa;
    pub const SIZE: u32 = 0x14;
}

mod abm_grid_point {
    pub const NODE_INDEX: u32 = 0x44;
    pub const SIZE: u32 = 0x50;
}

mod abm_notice {
    pub const TEXT: u32 = 0x0;
    pub const FIRST_TEXT: u32 = 0x4;
    pub const SECOND_TEXT: u32 = 0x8;
    pub const AMOUNT: u32 = 0xc;
    pub const KIND: u32 = 0x10;
    pub const FRAMES_LEFT: u32 = 0x12;
}

mod abm_pad {
    pub const HELD: u32 = 0x0;
    pub const PRESSED: u32 = 0x2;
    pub const PREVIOUS: u32 = 0x4;
    pub const REPEAT: u32 = 0x6;
    pub const SLOW_REPEAT: u32 = 0x8;
    pub const HELD_FRAMES: u32 = 0xa;
    pub const REPEAT_PHASE: u32 = 0x1a;
}

mod abm_node_param {
    pub const NAME: u32 = 0x0;
    pub const HELP: u32 = 0x8;
    pub const FLAGS: u32 = 0x10;
    pub const COMMAND_ID: u32 = 0x12;
    pub const AMOUNT: u32 = 0x14;
    pub const SP_EFFECT: u32 = 0x15;
    pub const ICON: u32 = 0x16;
}

mod abm_sphere_request {
    pub const TBL: u32 = 0x0;
    pub const CH: u32 = 0x4;
    pub const BIT: u32 = 0x8;
    pub const RESULT: u32 = 0xc;
    pub const MASK: u32 = 0x10;
}

mod abm_sphere_param {
    pub const NODE_MASK: u32 = 0xa;
    pub const RANGE: u32 = 0xc;
    pub const SPECIAL: u32 = 0xd;
}

mod battle_item_data {
    pub const SPHERE_INDEX: u32 = 0x5d;
}

mod battle_text_offset {
    pub const SIZE: u32 = 0x4;
}

mod shape_draw_params {
    pub const FLAGS: u32 = 0x2;
    pub const COLOR: u32 = 0x4;
    pub const P0: u32 = 0x8;
    pub const MATRIX: u32 = 0x10;
    pub const PACKET: u32 = 0x14;
    pub const FIELD18: u32 = 0x18;
    pub const SECOND_MATRIX: u32 = 0x1c;
}

mod shape_animation {
    pub const FRAMES: u32 = 0x10;
}

mod ppp_mng {
    pub const SLOT_INDEX: u32 = 0x1e;
}

/// Address of `lpamng->nodes[0]`.
fn node_base(c: &Ctx) -> u32 {
    c.word(lpamng) + abm_work::NODES
}

/// Address of `lpamng->nodes[idx]`.
fn node_at(c: &Ctx, idx: u32) -> u32 {
    node_base(c) + idx.wrapping_mul(abm_node::SIZE)
}

/// Address of `lpamng->points[ch]`.
fn point_at(c: &Ctx, ch: u32) -> u32 {
    c.word(lpamng) + abm_work::POINTS + ch.wrapping_mul(abm_grid_point::SIZE)
}

/// Address of `lpamng->notice`.
fn notice_at(c: &Ctx) -> u32 {
    c.word(lpamng) + abm_work::NOTICE
}

/// `lpamng->textAlpha`.
fn text_alpha(c: &Ctx) -> u8 {
    c.u8(c.word(lpamng) + abm_work::TEXT_ALPHA)
}

/// The X coordinate in the packet: `(x << 4) + 0x7000`.
fn xs(x: i32) -> u32 {
    x.wrapping_shl(4).wrapping_add(0x7000) as u32
}

/// The Y coordinate in the packet: `(y << 4) + 0x7300`.
fn ys(y: i32) -> u32 {
    y.wrapping_shl(4).wrapping_add(0x7300) as u32
}

/// Zeroes a 4x4 float matrix (64 bytes).
fn zero_mat4(c: &mut Ctx, m: u32) {
    for i in 0..16u32 {
        c.set_word(m + i * 4, 0);
    }
}

/// Writes the 4x4 unit matrix at `m`.
fn unit_matrix(c: &mut Ctx, m: u32) {
    for i in 0..16u32 {
        let v = if i % 5 == 0 { 1.0 } else { 0.0 };
        c.set_float(m + i * 4, v);
    }
}

/// End of a text packet: store the new packet pointer and add it to the ordering table.
fn finish_ot(c: &mut Ctx, start: u32, end: u32) {
    c.set_word(g_pppPacketPtr, end);
    call::<()>(c, F_op_packet_add_ot_after_ppp, &[start.into(), ((end.wrapping_sub(start) as i32) >> 4).into(), 1.into(), 0.into()]);
}

/// Same as `finish_ot`, into the world ordering table.
fn finish_wot(c: &mut Ctx, start: u32, end: u32) {
    c.set_word(g_pppPacketPtr, end);
    call::<()>(c, F_op_packet_add_wot, &[start.into(), ((end.wrapping_sub(start) as i32) >> 4).into(), 1.into(), 0.into()]);
}

pub fn func_002560b8(_c: &mut Ctx) {}

pub fn abmap_copy_to_save_ram_hook_stub(_c: &mut Ctx) {}

pub fn func_002560c8(_c: &mut Ctx) {}

pub fn func_00256278(_c: &mut Ctx) {}

pub fn abmap_run_effect_part(c: &mut Ctx, o: u32) {
    if c.u16(o + ppp_mng::SLOT_INDEX) != 0 {
        call::<()>(c, F_pppSetMatrix, &[o.into()]);
        call::<()>(c, F_sceVu0MulMatrix, &[g_pppWorldViewMatrix.into(), g_pppCameraMatrix.into(), g_pppWorldMatrix.into()]);
        call::<()>(c, F_sceVu0MulMatrix, &[g_pppWorldScreenMatrix.into(), g_pppScreenMatrix.into(), g_pppWorldViewMatrix.into()]);
        c.set_word(g_PppCurrentHeapMgr, g_AbmapHeapMgr);
        if call::<i32>(c, F__pppRunPart, &[o.into(), 0x30.into()]) != 0 {
            c.set_u16(o + ppp_mng::SLOT_INDEX, 0);
        }
    }
}

pub fn dump_matrix(c: &mut Ctx, name: u32, m: u32) {
    let mut a = [Value::I(0); 18];
    a[0] = g_AbmapDumpMatrixFmt.into();
    a[1] = name.into();
    for i in 0..16u32 {
        // C passes each float to printf as a double.
        let d = c.float(m + i * 4) as f64;
        a[2 + i as usize] = Value::I(d.to_bits());
    }
    call::<i32>(c, F_printf, &a);
}

pub fn abmap_copy_words(c: &mut Ctx, mut dst: u32, mut src: u32, mut n: i32) -> u32 {
    while n != 0 {
        n = n.wrapping_sub(1);
        let v = c.word(src);
        c.set_word(dst, v);
        dst += 4;
        src += 4;
    }
    dst
}

pub fn abmap_fill_words(c: &mut Ctx, mut dst: u32, val: i32, mut n: i32) -> u32 {
    while n != 0 {
        n = n.wrapping_sub(1);
        c.set_int(dst, val);
        dst += 4;
    }
    dst
}

pub fn abmap_strlen(c: &mut Ctx, mut s: u32) -> i32 {
    let mut n: i32 = 0;
    while c.u8(s) != 0 {
        s += 1;
        n = n.wrapping_add(1);
    }
    n
}

pub fn abmap_clear_lights(c: &mut Ctx) {
    let colors = c.word(lpamng) + abm_work::LIGHT_COLORS;
    zero_mat4(c, colors);
    let positions = c.word(lpamng) + abm_work::LIGHT_POSITIONS;
    zero_mat4(c, positions);
    // Chained assignment in C: the last element is written first.
    for i in [3u32, 2, 1, 0] {
        let p = c.word(lpamng) + abm_work::LIGHT_POSITIONS + i * 16 + 12;
        c.set_float(p, 1.0);
    }
}

pub fn abmap_get_node_cell(c: &mut Ctx, e: u32) -> i32 {
    let x = c.i16(e + abm_node::X) as i32;
    let y = c.i16(e + abm_node::Y) as i32;
    (x + 0xA00) / 256 + (y + 0x920) / 256 * 20
}

pub fn abmap_set_node_cell(c: &mut Ctx, e: u32) {
    let cell = abmap_get_node_cell(c, e);
    c.set_u16(e + abm_node::CELL, cell as u16);
}

pub fn abmap_set_link_cells(c: &mut Ctx, r: u32) {
    let a = c.u16(r + abm_link::NODE_A) as u32;
    let na = node_at(c, a);
    let cell_a = abmap_get_node_cell(c, na);
    c.set_u16(r + abm_link::CELL_A, cell_a as u16);
    let b = c.u16(r + abm_link::NODE_B) as u32;
    let nb = node_at(c, b);
    let cell_b = abmap_get_node_cell(c, nb);
    c.set_u16(r + abm_link::CELL_B, cell_b as u16);
}

pub fn abmap_alloc_gif_buffers(c: &mut Ctx) {
    let p0 = call::<u32>(c, F_op_spr_alloc, &[0x200.into()]);
    c.set_word(g_AbmapGifPackets, p0);
    let p1 = call::<u32>(c, F_op_spr_alloc, &[0x200.into()]);
    c.set_word(g_AbmapGifPackets + 4, p1);
}

pub fn abmap_draw_rect_outline(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, color: i64) {
    let q = c.word(g_pppPacketPtr);
    c.set_word(g_pppPacketPtr, q + 144);
    c.set_long(q + 16, 0x7021400000008001);
    c.set_long(q + 24, 0x55555EE);
    c.set_long(q + 32, 0x44);
    c.set_long(q + 40, 0x42);
    c.set_long(q + 48, color as u64);
    c.set_long(q + 56, 1);
    let vx0 = xs(x0);
    c.set_word(q + 64, vx0);
    c.set_word(q + 128, vx0);
    let vy0 = ys(y0);
    c.set_word(q + 68, vy0);
    c.set_word(q + 132, vy0);
    c.set_word(q + 96, xs(x1));
    c.set_word(q + 100, ys(y1));
    c.set_word(q + 80, xs(x1));
    c.set_word(q + 84, ys(y0));
    c.set_word(q + 112, xs(x0));
    c.set_word(q + 116, ys(y1));
    c.set_word(q + 136, 0xFFFF00);
    c.set_word(q + 120, 0xFFFF00);
    c.set_word(q + 104, 0xFFFF00);
    c.set_word(q + 88, 0xFFFF00);
    c.set_word(q + 72, 0xFFFF00);
    c.set_word(q + 140, 0);
    c.set_word(q + 124, 0);
    c.set_word(q + 108, 0);
    c.set_word(q + 92, 0);
    c.set_word(q + 76, 0);
    call::<()>(c, F_op_packet_add_ot_after_ppp, &[q.into(), 9.into(), 1.into(), 0.into()]);
}

pub fn abmap_draw_filled_rect(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, color: i64) {
    let q = c.word(g_pppPacketPtr);
    c.set_word(g_pppPacketPtr, q + 96);
    c.set_long(q + 16, 0x4023400000008001);
    c.set_long(q + 24, 0x55EE);
    c.set_long(q + 32, 0x44);
    c.set_long(q + 40, 0x42);
    c.set_long(q + 48, color as u64);
    c.set_long(q + 56, 1);
    c.set_word(q + 64, xs(x0));
    c.set_word(q + 68, ys(y0));
    c.set_word(q + 72, 0xFFFF00);
    c.set_word(q + 76, 0);
    c.set_word(q + 80, xs(x1));
    c.set_word(q + 84, ys(y1));
    c.set_word(q + 88, 0xFFFF00);
    c.set_word(q + 92, 0);
    call::<()>(c, F_op_packet_add_ot_after_ppp, &[q.into(), 6.into(), 1.into(), 0.into()]);
}

pub fn abmap_draw_gradient_rect(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32, c0: u64, c1: u64, c2: u64, c3: u64, z: i32) {
    let q = c.word(g_pppPacketPtr);
    c.set_word(g_pppPacketPtr, q + 176);
    c.set_long(q + 16, 0x9026400000008001);
    c.set_long(q + 24, 0x5E5E5E5EE);
    c.set_long(q + 32, 0x42);
    c.set_long(q + 40, 0x42);
    c.set_long(q + 48, c0);
    c.set_long(q + 80, c1);
    c.set_long(q + 112, c2);
    c.set_long(q + 144, c3);
    c.set_long(q + 56, 1);
    c.set_long(q + 88, 1);
    c.set_long(q + 120, 1);
    c.set_long(q + 152, 1);
    let vx0 = xs(x0);
    c.set_word(q + 128, vx0);
    c.set_word(q + 64, vx0);
    let vy0 = ys(y0);
    c.set_word(q + 100, vy0);
    c.set_word(q + 68, vy0);
    let vx1 = xs(x1);
    c.set_word(q + 160, vx1);
    c.set_word(q + 96, vx1);
    let vy1 = ys(y1);
    c.set_word(q + 164, vy1);
    c.set_word(q + 132, vy1);
    let zz = z.wrapping_shl(4) as u32;
    c.set_word(q + 72, zz);
    c.set_word(q + 76, 1);
    c.set_word(q + 104, zz);
    c.set_word(q + 108, 0);
    c.set_word(q + 136, zz);
    c.set_word(q + 140, 0);
    c.set_word(q + 168, zz);
    c.set_word(q + 172, 0);
    call::<()>(c, F_op_packet_add_ot_model, &[q.into(), 11.into(), 0.into(), 0.into()]);
}

pub fn abmap_draw_shape(c: &mut Ctx, arg0: u32, x: f32, y: f32, z: f32) {
    // mats[3][4][4] (192 bytes), then the ShapeDrawWork (48 bytes).
    with_stack(c, 240, |c, base| {
        let mat = base + 64;
        let m2 = base + 128;
        let draw = base + 192;
        c.set_u16(draw + shape_draw_params::FLAGS, 0x90);
        c.set_word(draw + shape_draw_params::COLOR, 0x80808080);
        let alpha = text_alpha(c);
        c.set_u8(draw + shape_draw_params::COLOR + 3, alpha);
        c.set_word(draw + shape_draw_params::MATRIX, mat);
        c.set_word(draw + shape_draw_params::SECOND_MATRIX, m2);
        c.set_word(draw + shape_draw_params::P0, 0);
        c.set_word(draw + shape_draw_params::P0 + 4, 0);
        c.set_u8(draw + shape_draw_params::FIELD18, 0);
        zero_mat4(c, m2);
        c.set_float(base + 184, z);
        c.set_float(base + 188, 1.0);
        unit_matrix(c, mat);
        let mx = fadd(x, 1792.0);
        c.set_float(base + 112, mx);
        let my = fadd(y, 1840.0);
        c.set_float(base + 116, my);
        let off = c.i16(arg0 + shape_animation::FRAMES) as i32;
        let pkt = arg0.wrapping_add(off as u32);
        let packet = c.word(g_pppPacketPtr);
        c.set_word(draw + shape_draw_params::PACKET, packet);
        let next = call::<u32>(c, F_op_shape_draw, &[pkt.into(), draw.into()]);
        c.set_word(g_pppPacketPtr, next);
    });
}

pub fn abmap_draw_window_frame(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    let ny = (y1.wrapping_sub(y0).wrapping_add(19)) / 20;
    let nx = (x1.wrapping_sub(x0).wrapping_add(15)) / 16;
    let w = nx.wrapping_mul(16).wrapping_add(1);
    let mut h = ny.wrapping_mul(20);
    let fx = x0 as f32;
    let mut fy = y0 as f32;
    abmap_draw_window_bg(c, x0.wrapping_sub(3), y0.wrapping_sub(7), x1.wrapping_add(4), y1.wrapping_add(8));
    h = h.wrapping_add(1);
    abmap_draw_shape(c, g_AbmapWindowFrameTopLeftShape, fsub(fx, 4.0), fsub(fy, 8.0), 29440.0);
    abmap_draw_shape(c, g_AbmapWindowFrameTopRightShape, fadd(fadd(fx, w as f32), 3.0), fsub(fy, 8.0), 29440.0);
    abmap_draw_shape(c, g_AbmapWindowFrameBottomLeftShape, fsub(fx, 4.0), fadd(fadd(fy, h as f32), 7.0), 29440.0);
    abmap_draw_shape(c, g_AbmapWindowFrameBottomRightShape, fadd(fadd(fx, w as f32), 3.0), fadd(fadd(fy, h as f32), 7.0), 29440.0);
    let mut curx = fx;
    let mut i = nx;
    while i != 0 {
        i = i.wrapping_sub(1);
        abmap_draw_shape(c, g_AbmapWindowFrameTopMidShape, curx, fsub(fy, 8.0), 29440.0);
        abmap_draw_shape(c, g_AbmapWindowFrameBottomMidShape, curx, fadd(fadd(fy, h as f32), 7.0), 29440.0);
        curx = fadd(curx, 16.0);
    }
    i = ny;
    while i != 0 {
        i = i.wrapping_sub(1);
        abmap_draw_shape(c, g_AbmapWindowFrameLeftShape, fsub(fx, 4.0), fy, 29440.0);
        abmap_draw_shape(c, g_AbmapWindowFrameRightShape, fadd(fadd(fx, w as f32), 3.0), fy, 29440.0);
        fy = fadd(fy, 20.0);
    }
}

pub fn abmap_dump_bytes(c: &mut Ctx, a: i32, mut p: u32, n: i32) {
    call::<i32>(c, F_printf, &[g_AbmapDumpBytesHeaderFmt.into(), a.into(), p.into()]);
    let mut i: i32 = 0;
    while i < n {
        let b = c.u8(p);
        if (i & 0xF) == 0xF {
            call::<i32>(c, F_printf, &[g_AbmapDumpBytesByteNewlineFmt.into(), b.into()]);
        } else {
            call::<i32>(c, F_printf, &[g_AbmapDumpBytesByteFmt.into(), b.into()]);
        }
        p += 1;
        i = i.wrapping_add(1);
    }
    call::<i32>(c, F_printf, &[g_AbmapDumpBytesNewlineStr.into()]);
}

pub fn abmap_dump_panel(c: &mut Ctx, d: u32) {
    let a: [Value; 10] = [
        g_AbmapDumpPanelFmt.into(),
        c.u16(d + abm_node_param::NAME).into(),
        c.u16(d + abm_node_param::NAME + battle_text_offset::SIZE).into(),
        c.u16(d + abm_node_param::HELP).into(),
        c.u16(d + abm_node_param::HELP + battle_text_offset::SIZE).into(),
        c.u16(d + abm_node_param::FLAGS).into(),
        c.u16(d + abm_node_param::COMMAND_ID).into(),
        c.u8(d + abm_node_param::AMOUNT).into(),
        c.u8(d + abm_node_param::SP_EFFECT).into(),
        c.u8(d + abm_node_param::ICON).into(),
    ];
    call::<i32>(c, F_printf, &a);
}

pub fn abmap_get_node_param(c: &mut Ctx, a: i32, out: u32) -> u32 {
    let table = c.word(g_AbmapExcelTable);
    call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), out.into()])
}

pub fn abmap_get_sphere_param(c: &mut Ctx, a: i32, out: u32) -> u32 {
    let table = c.word(g_AbmapSphereParams);
    call::<u32>(c, F_MsGetExcelData, &[a.into(), table.into(), out.into()])
}

pub fn abmap_get_text_by_hiragana(c: &mut Ctx, base: u32, tbl: u32) -> u32 {
    let idx = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]) & 1;
    let off = c.u16(tbl + (idx as u32) * battle_text_offset::SIZE) as u32;
    base.wrapping_add(off)
}

pub fn abmap_get_main_mes(c: &mut Ctx, a: i32) -> u32 {
    let h = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]) & 1;
    call::<u32>(c, F_MsMenuGetText, &[9.into(), a.into(), h.into()])
}

pub fn abmap_get_main_help(c: &mut Ctx, a: i32) -> u32 {
    let h = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]) & 1;
    call::<u32>(c, F_MsMenuGetHelp, &[9.into(), a.into(), h.into()])
}

pub fn abmap_get_status_mes(c: &mut Ctx, a: i32) -> u32 {
    let h = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]) & 1;
    call::<u32>(c, F_MsMenuGetText, &[11.into(), a.into(), h.into()])
}

pub fn abmap_packet_add_gs_reg(c: &mut Ctx, a: i64, b: i64) {
    let p = c.word(g_pppPacketPtr);
    c.set_word(g_pppPacketPtr, p + 48);
    c.set_long(p + 16, 0x1000000000008001);
    c.set_long(p + 24, 0xE);
    c.set_long(p + 32, a as u64);
    c.set_long(p + 40, b as u64);
    call::<()>(c, F_op_packet_add_ot_after_ppp, &[p.into(), 3.into(), 1.into(), 0.into()]);
}

pub fn abmap_draw_window_bg(c: &mut Ctx, x0: i32, y0: i32, x1: i32, y1: i32) {
    let mut a: u32 = 0x30;
    let alpha = text_alpha(c);
    if alpha != 0x80 {
        a = a.wrapping_mul(alpha as u32) >> 7;
    }
    let hi = (a as u64) << 24;
    abmap_draw_gradient_rect(c, x0, y0, x1, y1, hi | 0x28326E, hi | 0x5C5286, hi | 0x5C5286, hi | 0x4B739E, 0x7300);
}

pub fn abmap_draw_mes_font_default(c: &mut Ctx, text: u32, b: i32, cc: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = if alpha != 0x80 {
        call::<u32>(c, F_TOAddPktBaseMesFontLClutRGBA, &[(start + 0x10).into(), 7.into(), text.into(), b.into(), cc.into(), 0.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()])
    } else {
        call::<u32>(c, F_TOAddPktBaseMesFontPlain, &[(start + 0x10).into(), text.into(), b.into(), cc.into()])
    };
    finish_ot(c, start, end);
}

pub fn abmap_draw_mes_font_rgba(c: &mut Ctx, text: u32, arg1: i32, arg2: i32, arg3: i32, arg4: i32, arg5: i32, arg6: i32, arg7: i32) {
    call::<()>(c, F_abmap_push_gs_env, &[]);
    let start = c.word(g_pppPacketPtr);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontLClutRGBA, &[
        (start + 0x10).into(), 7.into(), text.into(), arg1.into(), arg2.into(), arg3.into(), arg4.into(), arg5.into(), arg6.into(), arg7.into(),
    ]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_notice(c: &mut Ctx, fallback: u32) {
    let frames = c.i16(notice_at(c) + abm_notice::FRAMES_LEFT);
    if frames > 0 {
        let n = notice_at(c);
        let kind = c.i16(n + abm_notice::KIND);
        let left = c.i16(n + abm_notice::FRAMES_LEFT);
        c.set_u16(n + abm_notice::FRAMES_LEFT, left.wrapping_sub(1) as u16);
        match kind {
            0 => {
                call::<()>(c, F_TOMenuSetMacroCommandType, &[7.into(), 0.into(), 0.into()]);
                let n = notice_at(c);
                let first = c.word(n + abm_notice::FIRST_TEXT) as i32;
                call::<()>(c, F_TOMenuSetMacroCommandValue, &[7.into(), 0.into(), first.into()]);
                call::<()>(c, F_TOMenuSetMacroCommandType, &[7.into(), 1.into(), 0.into()]);
                let n = notice_at(c);
                let second = c.word(n + abm_notice::SECOND_TEXT) as i32;
                call::<()>(c, F_TOMenuSetMacroCommandValue, &[7.into(), 1.into(), second.into()]);
                call::<()>(c, F_TOMenuSetMacroCommandType, &[7.into(), 2.into(), 1.into()]);
                let n = notice_at(c);
                let amount = c.int(n + abm_notice::AMOUNT);
                call::<()>(c, F_TOMenuSetMacroCommandValue, &[7.into(), 2.into(), amount.into()]);
            }
            1 | 2 => {
                call::<()>(c, F_TOMenuSetMacroCommandType, &[7.into(), 0.into(), 0.into()]);
                let n = notice_at(c);
                let first = c.word(n + abm_notice::FIRST_TEXT) as i32;
                call::<()>(c, F_TOMenuSetMacroCommandValue, &[7.into(), 0.into(), first.into()]);
                call::<()>(c, F_TOMenuSetMacroCommandType, &[7.into(), 1.into(), 0.into()]);
                let n = notice_at(c);
                let second = c.word(n + abm_notice::SECOND_TEXT) as i32;
                call::<()>(c, F_TOMenuSetMacroCommandValue, &[7.into(), 1.into(), second.into()]);
            }
            _ => {}
        }
        let n = notice_at(c);
        let text = c.word(n + abm_notice::TEXT);
        if text != 0 {
            let alpha = text_alpha(c);
            abmap_draw_mes_font_rgba(c, text, 0x28, 4, 0, 0x80, 0x80, 0x80, alpha as i32);
        }
    } else if fallback != 0 {
        abmap_draw_mes_font_default(c, fallback, 0x28, 4);
    }
}

pub fn abmap_draw_mes_font_clut(c: &mut Ctx, text: u32, b: i32, cc: i32, d: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontRGBA, &[(start + 0x10).into(), text.into(), b.into(), cc.into(), d.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_str_font_mcode(c: &mut Ctx, a: u32, b: i32, cc: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAdpStrFontMCode, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), 0.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_mes_font1612_wot(c: &mut Ctx, a: u32, b: i32, cc: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAddPktMesFont1612, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), 0.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into(), 1.into()]);
    finish_wot(c, start, end);
}

pub fn abmap_draw_mes_font_wot(c: &mut Ctx, a: u32, b: i32, cc: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontRGBA, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), 0.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()]);
    finish_wot(c, start, end);
}

pub fn abmap_draw_item_icon_name(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let start = c.word(g_pppPacketPtr);
    let end = call::<u32>(c, F_TOAdpMenuIconItemAbmap, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), d.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_command_icon_name(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let start = c.word(g_pppPacketPtr);
    let end = call::<u32>(c, F_TOAddPktCommandIconName, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), d.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_mes_value(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAddPktMesValueRGBA, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), d.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_draw_value_right(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let start = c.word(g_pppPacketPtr);
    let alpha = text_alpha(c);
    let end = call::<u32>(c, F_TOAdpValueFontLClutRightRGBA, &[(start + 0x10).into(), a.into(), b.into(), cc.into(), d.into(), 0x80.into(), 0x80.into(), 0x80.into(), alpha.into()]);
    finish_ot(c, start, end);
}

pub fn abmap_check_getpanel(c: &mut Ctx, ch: i32, i: i32) -> i32 {
    let node = node_at(c, i as u32);
    (c.u8(node + abm_node::FLAGS) as i32) & 1i32.wrapping_shl(ch as u32)
}

pub fn abmap_check_getpanel_other(c: &mut Ctx, skip: i32, i: i32) -> i32 {
    let node = node_at(c, i as u32);
    let bits = c.u8(node + abm_node::FLAGS) as i32;
    for j in 0..7i32 {
        if j == skip {
            continue;
        }
        if call::<i32>(c, F_MsGetSavePlyJoined, &[j.into()]) != 1 {
            continue;
        }
        if ((bits >> j) & 1) != 0 {
            return 1;
        }
    }
    0
}

pub fn abmap_cheng_panel_thunk(c: &mut Ctx, parameter_id: i32, node_index: i32) {
    call::<()>(c, F_abmap_cheng_panel, &[parameter_id.into(), node_index.into()]);
}

pub fn abmap_get_panel(c: &mut Ctx, a: i32, b: i32) {
    call::<()>(c, F_SndSepPlaySimple, &[(0x80000050u32 as i32).into()]);
    call::<()>(c, F_AbmapGetNodePanel, &[a.into(), b.into()]);
}

pub fn abmap_lost_panel(c: &mut Ctx, ch: i32, i: i32) {
    let node = node_at(c, i as u32);
    let f = c.u8(node + abm_node::FLAGS) as i32;
    c.set_u8(node + abm_node::FLAGS, (f & !(1i32.wrapping_shl(ch as u32))) as u8);
}

pub fn abmap_set_chr_pos(c: &mut Ctx, player: i32, node_index: i32) {
    call::<()>(c, F_AbmapStartWarp, &[player.into(), node_index.into()]);
    let w = c.word(lpamng);
    c.set_u8(w + abm_work::LABEL_LAYOUT_DIRTY, 1);
}

pub fn abmap_chr_node(c: &mut Ctx, ch: i32) -> i32 {
    if call::<i32>(c, F_MsGetSavePlyJoined, &[ch.into()]) == 0 {
        return -1;
    }
    let p = point_at(c, ch as u32);
    c.u16(p + abm_grid_point::NODE_INDEX) as i32
}

pub fn abmap_snd_chg_panel0(c: &mut Ctx) {
    call::<()>(c, F_SndSepPlaySimple, &[(0x8000006Du32 as i32).into()]);
}

pub fn abmap_snd_chg_panel1(c: &mut Ctx) {
    call::<()>(c, F_SndSepPlaySimple, &[(0x8000006Eu32 as i32).into()]);
}

pub fn abmap_read_pad(c: &mut Ctx, a: i32, p: u32) {
    let held0 = call::<u16>(c, F_TOMenuGetControlPad2, &[]);
    c.set_u16(p + abm_pad::HELD, held0);
    if a == 0 {
        let raw = call::<i32>(c, F_TOMenuGetControlPadAnalogHist, &[0.into(), 0.into(), 3.into(), (-1).into()]).wrapping_add(0x80);
        let v = raw as i8;
        if v < -0x40 {
            let h = c.u16(p + abm_pad::HELD);
            c.set_u16(p + abm_pad::HELD, h | 0x1000);
        } else if v > 0x40 {
            let h = c.u16(p + abm_pad::HELD);
            c.set_u16(p + abm_pad::HELD, h | 0x4000);
        }
    }
    let held = c.u16(p + abm_pad::HELD);
    let previous = c.u16(p + abm_pad::PREVIOUS);
    c.set_u16(p + abm_pad::PRESSED, held & !previous);
    let held = c.u16(p + abm_pad::HELD);
    c.set_u16(p + abm_pad::PREVIOUS, held);
    c.set_u16(p + abm_pad::SLOW_REPEAT, 0);
    c.set_u16(p + abm_pad::REPEAT, 0);
    let mut bit: u16 = 1;
    let mut p0 = p + abm_pad::HELD_FRAMES;
    let mut p1 = p + abm_pad::REPEAT_PHASE;
    for _ in 0..16 {
        if (c.u16(p + abm_pad::PRESSED) & bit) != 0 {
            let r = c.u16(p + abm_pad::REPEAT) | bit;
            c.set_u16(p + abm_pad::REPEAT, r);
            let s = c.u16(p + abm_pad::SLOW_REPEAT) | bit;
            c.set_u16(p + abm_pad::SLOW_REPEAT, s);
        } else if (c.u16(p + abm_pad::HELD) & bit) != 0 {
            let f = c.u8(p0).wrapping_add(1);
            c.set_u8(p0, f);
            if f >= 6 {
                c.set_u8(p0, 6);
                let r = c.u16(p + abm_pad::REPEAT) | bit;
                c.set_u16(p + abm_pad::REPEAT, r);
                if c.u8(p1) == 0 {
                    let s = c.u16(p + abm_pad::SLOW_REPEAT) | bit;
                    c.set_u16(p + abm_pad::SLOW_REPEAT, s);
                }
                let g = c.u8(p1).wrapping_add(1);
                c.set_u8(p1, g);
                if g >= 3 {
                    c.set_u8(p1, 0);
                }
            }
        } else {
            c.set_u8(p0, 0);
            c.set_u8(p1, 0);
        }
        bit = bit.wrapping_shl(1);
        p0 += 1;
        p1 += 1;
    }
}

pub fn abmap_find_linked_node(c: &mut Ctx, p: u32, id: i32, out: u32) -> u32 {
    let g = c.word(lpamng);
    let count = c.i16(g + abm_work::LINK_COUNT) as i32;
    let end = (g + abm_work::LINKS).wrapping_add((count as u32).wrapping_mul(abm_link::SIZE));
    let mut p = if p != 0 { p + abm_link::SIZE } else { g + abm_work::LINKS };
    while p < end {
        if c.u16(p + abm_link::NODE_A) == (id as u16) {
            let b = c.u16(p + abm_link::NODE_B);
            c.set_u16(out, b);
            return p;
        }
        if c.u16(p + abm_link::NODE_B) == (id as u16) {
            let a = c.u16(p + abm_link::NODE_A);
            c.set_u16(out, a);
            return p;
        }
        p += abm_link::SIZE;
    }
    0
}

pub fn abmap_for_each_node(c: &mut Ctx, visit: u32, req: u32) {
    let mut e = node_base(c);
    let mut n = c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32;
    loop {
        n = n.wrapping_sub(1);
        if n == -1 {
            break;
        }
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
            if call::<i32>(c, visit, &[e.into(), req.into()]) != 0 {
                break;
            }
        }
        e += abm_node::SIZE;
    }
}

pub fn abmap_for_node_and_linked(c: &mut Ctx, id: u16, visit: u32, req: u32) {
    let first = node_at(c, id as u32);
    if call::<i32>(c, visit, &[first.into(), req.into()]) != 0 {
        return;
    }
    with_stack(c, 4, |c, out| {
        let mut h: u32 = 0;
        loop {
            h = abmap_find_linked_node(c, h, id as i32, out);
            if h == 0 {
                break;
            }
            let e = c.u16(out) as u32;
            let n = node_at(c, e);
            if call::<i32>(c, visit, &[n.into(), req.into()]) != 0 {
                break;
            }
        }
    });
}

pub fn abmap_read_current_node_param(c: &mut Ctx) {
    let w = c.word(lpamng);
    let cp = c.u8(w + abm_work::CURRENT_PLAYER) as u32;
    let p = w + abm_work::POINTS + cp.wrapping_mul(abm_grid_point::SIZE);
    let idx = c.u16(p + abm_grid_point::NODE_INDEX) as u32;
    let node = node_at(c, idx);
    let id = c.u16(node + abm_node::PARAMETER_ID) as i32;
    with_stack(c, 4, |c, out| {
        abmap_get_node_param(c, id, out);
    });
}

pub fn abmap_get_item_sphere_param(c: &mut Ctx, a: i32, out: u32) -> u32 {
    let p = call::<u32>(c, F_MsGetRomItem, &[a.into(), out.into()]);
    if c.u8(p + battle_item_data::SPHERE_INDEX) == 0xFF {
        0
    } else {
        let idx = c.u8(p + battle_item_data::SPHERE_INDEX) as i32;
        abmap_get_sphere_param(c, idx, out)
    }
}

pub fn abmap_item_add_node_effect(c: &mut Ctx, e: u32, req: u32) -> i32 {
    let pid = c.u16(e + abm_node::PARAMETER_ID) as i32;
    let p = with_stack(c, 4, |c, out| abmap_get_node_param(c, pid, out));
    let tbl = c.word(req + abm_sphere_request::TBL);
    let special = c.u8(tbl + abm_sphere_param::SPECIAL) as i32;
    if special != 0 {
        let node = (e.wrapping_sub(node_base(c)) as i32) / 0x28;
        let ch = c.int(req + abm_sphere_request::CH);
        let v = call::<i32>(c, F_abmap_special_sphere_select_check, &[special.into(), node.into(), p.into(), ch.into()]);
        let r = c.int(req + abm_sphere_request::RESULT) | v;
        c.set_int(req + abm_sphere_request::RESULT, r);
    } else if ((c.u8(e + abm_node::FLAGS) as i32) & c.int(req + abm_sphere_request::BIT)) == 0 {
        let x = c.u16(p + abm_node_param::FLAGS) as i32;
        let m = c.u16(tbl + abm_sphere_param::NODE_MASK) as i32;
        if (x & 0x8000) == 0 {
            let r = c.int(req + abm_sphere_request::RESULT) | (x & m);
            c.set_int(req + abm_sphere_request::RESULT, r);
        }
    }
    c.int(req + abm_sphere_request::RESULT)
}

pub fn abmap_item_effect_at_node(c: &mut Ctx, ch: i32, idx: i32, id: i32) -> i32 {
    if call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]) == 0 {
        return 0;
    }
    with_stack(c, 0x14, |c, req| {
        with_stack(c, 4, |c, out| {
            c.set_int(req + abm_sphere_request::CH, ch);
            c.set_int(req + abm_sphere_request::BIT, 1i32.wrapping_shl(ch as u32));
            c.set_int(req + abm_sphere_request::RESULT, 0);
            let tbl = abmap_get_item_sphere_param(c, id, out);
            c.set_word(req + abm_sphere_request::TBL, tbl);
        });
        let node = node_at(c, idx as u32);
        abmap_item_add_node_effect(c, node, req)
    })
}

pub fn abmap_item_usable_at(c: &mut Ctx, ch: i32, idx: i32, id: i32) -> i32 {
    if call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]) == 0 {
        return 0;
    }
    with_stack(c, 0x14, |c, req| {
        with_stack(c, 4, |c, out| {
            c.set_int(req + abm_sphere_request::CH, ch);
            c.set_int(req + abm_sphere_request::BIT, 1i32.wrapping_shl(ch as u32));
            c.set_int(req + abm_sphere_request::RESULT, 0);
            let tbl = abmap_get_item_sphere_param(c, id, out);
            c.set_word(req + abm_sphere_request::TBL, tbl);
        });
        let tbl = c.word(req + abm_sphere_request::TBL);
        if tbl != 0 {
            if c.u8(tbl + abm_sphere_param::RANGE) == 0x20 {
                abmap_for_each_node(c, F_AbmapItemAddNodeEffect, req);
            } else {
                abmap_for_node_and_linked(c, idx as u16, F_AbmapItemAddNodeEffect, req);
            }
        }
        c.int(req + abm_sphere_request::RESULT)
    })
}

pub fn abmap_item_apply_node(c: &mut Ctx, e: u32, req: u32) -> i32 {
    if abmap_item_add_node_effect(c, e, req) != 0 {
        let m = c.u8(req + abm_sphere_request::MASK);
        let s = c.u8(e + abm_node::SELECTION_FLAGS) | m;
        c.set_u8(e + abm_node::SELECTION_FLAGS, s);
        c.set_int(req + abm_sphere_request::RESULT, 0);
    }
    0
}

pub fn abmap_item_apply_at(c: &mut Ctx, ch: i32, idx: i32, id: i32, mask: u8) -> i32 {
    with_stack(c, 0x14, |c, req| {
        with_stack(c, 4, |c, out| {
            c.set_int(req + abm_sphere_request::CH, ch);
            c.set_int(req + abm_sphere_request::BIT, 1i32.wrapping_shl(ch as u32));
            c.set_u8(req + abm_sphere_request::MASK, mask);
            c.set_int(req + abm_sphere_request::RESULT, 0);
            let tbl = abmap_get_item_sphere_param(c, id, out);
            c.set_word(req + abm_sphere_request::TBL, tbl);
        });
        let tbl = c.word(req + abm_sphere_request::TBL);
        if tbl != 0 {
            if c.u8(tbl + abm_sphere_param::RANGE) == 0x20 {
                abmap_for_each_node(c, F_AbmapItemApplyNode, req);
            } else {
                abmap_for_node_and_linked(c, idx as u16, F_AbmapItemApplyNode, req);
            }
        }
        c.int(req + abm_sphere_request::RESULT)
    })
}

game! {
    F_func_002560B8 => func_002560b8();
    F_abmap_copy_to_save_ram_hook_stub => abmap_copy_to_save_ram_hook_stub();
    F_func_002560C8 => func_002560c8();
    F_func_00256278 => func_00256278();
    F_abmap_run_effect_part => abmap_run_effect_part(u32);
    F_dumpMatrix => dump_matrix(u32, u32);
    F_abmap_copy_words => abmap_copy_words(u32, u32, i32) -> u32;
    F_abmap_fill_words => abmap_fill_words(u32, i32, i32) -> u32;
    F_abmap_strlen => abmap_strlen(u32) -> i32;
    F_abmap_clear_lights => abmap_clear_lights();
    F_abmap_get_node_cell => abmap_get_node_cell(u32) -> i32;
    F_abmap_set_node_cell => abmap_set_node_cell(u32);
    F_abmap_set_link_cells => abmap_set_link_cells(u32);
    F_abmap_alloc_gif_buffers => abmap_alloc_gif_buffers();
    F_abmap_draw_rect_outline => abmap_draw_rect_outline(i32, i32, i32, i32, i64);
    F_abmap_draw_filled_rect => abmap_draw_filled_rect(i32, i32, i32, i32, i64);
    F_abmap_draw_gradient_rect => abmap_draw_gradient_rect(i32, i32, i32, i32, u64, u64, u64, u64, i32);
    F_abmap_draw_shape => abmap_draw_shape(u32, f32, f32, f32);
    F_abmap_draw_window_frame => abmap_draw_window_frame(i32, i32, i32, i32);
    F_abmap_dump_bytes => abmap_dump_bytes(i32, u32, i32);
    F_abmap_dump_panel => abmap_dump_panel(u32);
    F_abmap_get_node_param => abmap_get_node_param(i32, u32) -> u32;
    F_abmap_get_sphere_param => abmap_get_sphere_param(i32, u32) -> u32;
    F_abmap_get_text_by_hiragana => abmap_get_text_by_hiragana(u32, u32) -> u32;
    F_abmap_get_main_mes => abmap_get_main_mes(i32) -> u32;
    F_abmap_get_main_help => abmap_get_main_help(i32) -> u32;
    F_abmap_get_status_mes => abmap_get_status_mes(i32) -> u32;
    F_abmap_packet_add_gs_reg => abmap_packet_add_gs_reg(i64, i64);
    F_abmap_draw_window_bg => abmap_draw_window_bg(i32, i32, i32, i32);
    F_abmap_draw_mes_font_default => abmap_draw_mes_font_default(u32, i32, i32);
    F_abmap_draw_mes_font_rgba => abmap_draw_mes_font_rgba(u32, i32, i32, i32, i32, i32, i32, i32);
    F_abmap_draw_notice => abmap_draw_notice(u32);
    F_abmap_draw_mes_font_clut => abmap_draw_mes_font_clut(u32, i32, i32, i32);
    F_abmap_draw_str_font_mcode => abmap_draw_str_font_mcode(u32, i32, i32);
    F_abmap_draw_mes_font1612_wot => abmap_draw_mes_font1612_wot(u32, i32, i32);
    F_abmap_draw_mes_font_wot => abmap_draw_mes_font_wot(u32, i32, i32);
    F_abmap_draw_item_icon_name => abmap_draw_item_icon_name(i32, i32, i32, i32);
    F_abmap_draw_command_icon_name => abmap_draw_command_icon_name(i32, i32, i32, i32);
    F_abmap_draw_mes_value => abmap_draw_mes_value(i32, i32, i32, i32);
    F_abmap_draw_value_right => abmap_draw_value_right(i32, i32, i32, i32);
    F_abmap_check_getpanel => abmap_check_getpanel(i32, i32) -> i32;
    F_abmap_check_getpanel_other => abmap_check_getpanel_other(i32, i32) -> i32;
    F_abmap_cheng_panel_thunk => abmap_cheng_panel_thunk(i32, i32);
    F_abmap_get_panel => abmap_get_panel(i32, i32);
    F_abmap_lost_panel => abmap_lost_panel(i32, i32);
    F_abmap_set_chr_pos => abmap_set_chr_pos(i32, i32);
    F_abmap_chr_node => abmap_chr_node(i32) -> i32;
    F_abmap_snd_chg_panel0 => abmap_snd_chg_panel0();
    F_abmap_snd_chg_panel1 => abmap_snd_chg_panel1();
    F_AbmapReadPad => abmap_read_pad(i32, u32);
    F_abmap_find_linked_node => abmap_find_linked_node(u32, i32, u32) -> u32;
    F_AbmapForEachNode => abmap_for_each_node(u32, u32);
    F_AbmapForNodeAndLinked => abmap_for_node_and_linked(u16, u32, u32);
    F_abmap_read_current_node_param => abmap_read_current_node_param();
    F_abmap_get_item_sphere_param => abmap_get_item_sphere_param(i32, u32) -> u32;
    F_AbmapItemAddNodeEffect => abmap_item_add_node_effect(u32, u32) -> i32;
    F_AbmapItemEffectAtNode => abmap_item_effect_at_node(i32, i32, i32) -> i32;
    F_AbmapItemUsableAt => abmap_item_usable_at(i32, i32, i32) -> i32;
    F_AbmapItemApplyNode => abmap_item_apply_node(u32, u32) -> i32;
    F_AbmapItemApplyAt => abmap_item_apply_at(i32, i32, i32, u8) -> i32;
}
