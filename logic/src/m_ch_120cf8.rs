//! Walkable ground triangles (Sg_Id*) and character collision: walking on the ground, pushing characters apart (Ch_Id*, Sg_Chr*).
use crate::prelude::*;

/// Not in addr.rs: the address of the global `D_00308908` (u8), named after it.
const D_00308908: u32 = 0x0030_8908;

mod guide_src {
    pub const SCALE: u32 = 0xc;
    pub const VTX: u32 = 0x18;
    pub const GRP: u32 = 0x1c;
}

mod guide_grp {
    pub const NTRI: u32 = 0x8;
    pub const TRI: u32 = 0xc;
}

mod guide_vtx {
    pub const X: u32 = 0;
    pub const Y: u32 = 2;
    pub const Z: u32 = 4;
    pub const SIZE: u32 = 8;
}

mod guide_tri {
    pub const V: u32 = 0;
    pub const NEIGHBOR: u32 = 6;
    pub const SURFACE: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

mod vec {
    pub const X: u32 = 0;
    pub const Y: u32 = 4;
    pub const Z: u32 = 8;
}

mod chr {
    pub const ACTIVE: u32 = 0x2;
    pub const POSITION: u32 = 0x10;
    pub const PREVIOUS_POSITION: u32 = 0x20;
    pub const MAP_POSITION: u32 = 0x40;
    pub const DISPLACEMENT: u32 = 0x50;
    pub const SCALE_X: u32 = 0x60;
    pub const SCALE_Z: u32 = 0x68;
    pub const NORMAL: u32 = 0x80;
    pub const TRIANGLE: u32 = 0x90;
    pub const SPEED: u32 = 0x160;
    pub const GROUND_Y: u32 = 0x178;
    pub const HIDE_FLAGS: u32 = 0x18c;
    pub const HIDE_CALC: u32 = 0x18d;
    pub const MOTION_TYPE: u32 = 0x192;
    pub const FLAGS: u32 = 0x1a0;
    pub const WEIGHT: u32 = 0x50c;
    pub const THICKNESS: u32 = 0x4f0;
    pub const COLLISION_RADIUS: u32 = 0x4f4;
    pub const HIT_HEIGHT: u32 = 0x528;
    pub const COLLISION_TOP: u32 = 0x52c;
    pub const BOTTOM: u32 = 0x6a0;
    pub const TOP: u32 = 0x6b0;
    pub const TRIANGLE_INDEX: u32 = 0x82e;
    pub const SURFACE: u32 = 0x830;
    pub const SIZE: u32 = 0x840;
}

fn vertex(verts: u32, idx: i16) -> u32 {
    verts.wrapping_add((idx as i32).wrapping_mul(8) as u32)
}

fn triangle(tris: u32, idx: i32) -> u32 {
    tris.wrapping_add(idx.wrapping_mul(16) as u32)
}

fn slot(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(4))
}

fn table_addr(i: i32) -> u32 {
    g_ChrIdMapTable.wrapping_add((i.wrapping_sub(0x30) as u32).wrapping_mul(4))
}

fn effect_addr(c: &Ctx, i: i32) -> u32 {
    let k = i.wrapping_add((c.i8(g_SgIdEffectTableIndex) as i32).wrapping_mul(4));
    g_SgIdEffectTables.wrapping_add(k as u32)
}

/// `p - q` for one s16 coordinate at `off`, computed as an int then converted to float.
fn sub16(c: &Ctx, p: u32, q: u32, off: u32) -> f32 {
    (c.i16(p + off) as i32 - c.i16(q + off) as i32) as f32
}

fn add_to(c: &mut Ctx, addr: u32, v: f32) {
    let old = c.float(addr);
    c.set_float(addr, fadd(old, v));
}

fn sub_from(c: &mut Ctx, addr: u32, v: f32) {
    let old = c.float(addr);
    c.set_float(addr, fsub(old, v));
}

fn bit(c: &Ctx, ch: u32, n: u32) -> bool {
    (c.long(ch + chr::FLAGS) >> n) & 1 != 0
}

fn or_flags(c: &mut Ctx, ch: u32, mask: u64) {
    let v = c.long(ch + chr::FLAGS) | mask;
    c.set_long(ch + chr::FLAGS, v);
}

fn and_flags(c: &mut Ctx, ch: u32, mask: u64) {
    let v = c.long(ch + chr::FLAGS) & mask;
    c.set_long(ch + chr::FLAGS, v);
}

fn pool_end(c: &Ctx) -> u32 {
    c.word(g_ChrPool).wrapping_add((c.int(g_ChrPoolCount) as u32).wrapping_mul(chr::SIZE))
}

fn live(c: &Ctx, ch: u32) -> bool {
    c.i8(ch + chr::ACTIVE) != 0 && (c.i8(ch + chr::HIDE_FLAGS) == 0 || c.i8(ch + chr::HIDE_CALC) != 0)
}

/// Sign test of the edge a-b against the point (p0, p2), in float, as the C expression.
fn side(c: &Ctx, a: u32, b: u32, p0: f32, p2: f32) -> f32 {
    let ax = c.i16(a + guide_vtx::X) as i32;
    let az = c.i16(a + guide_vtx::Z) as i32;
    let bx = c.i16(b + guide_vtx::X) as i32;
    let bz = c.i16(b + guide_vtx::Z) as i32;
    let t1 = fmul((az - bz) as f32, p0);
    let t2 = fmul((bx - ax) as f32, p2);
    let t3 = ax.wrapping_mul(bz) as f32;
    let t4 = bx.wrapping_mul(az) as f32;
    fsub(fadd(fadd(t1, t2), t3), t4)
}

/// Side of the edge (mapPosition -> pos) against the vertex `v`, in float, as the C expression.
fn cross(c: &Ctx, ch: u32, pos: u32, v: u32) -> f32 {
    let p0 = c.float(pos);
    let p2 = c.float(pos + 8);
    let mp0 = c.float(ch + chr::MAP_POSITION);
    let mp2 = c.float(ch + chr::MAP_POSITION + 8);
    let vx = c.i16(v + guide_vtx::X) as i32 as f32;
    let vz = c.i16(v + guide_vtx::Z) as i32 as f32;
    let t1 = fmul(fsub(mp2, p2), vx);
    let t2 = fmul(fsub(p0, mp0), vz);
    let t3 = fmul(mp0, p2);
    let t4 = fmul(p0, mp2);
    fsub(fadd(fadd(t1, t2), t3), t4)
}

pub fn sg_id_get_zoom(c: &mut Ctx) -> f32 {
    c.float(g_SgIdScale)
}

pub fn sg_id_get_ptr(c: &mut Ctx) -> u32 {
    c.word(g_SgIdMapPtr)
}

pub fn sg_id_set_ptr(c: &mut Ctx, map: u32) {
    c.set_word(g_SgIdMapPtr, map);
    if map != 0 {
        let grp = c.word(map + guide_src::GRP);
        let ntri = c.i16(grp + guide_grp::NTRI) as i32;
        c.set_int(g_SgIdTriangleCount, ntri);
        let tri = c.word(grp + guide_grp::TRI);
        c.set_word(g_SgIdTriangles, tri);
        let vtx = c.word(map + guide_src::VTX);
        c.set_word(g_SgIdVertices, vtx);
        let scale = c.float(map + guide_src::SCALE);
        c.set_float(g_SgIdScale, fdiv(scale, 10.0));
    } else {
        c.set_int(g_SgIdTriangleCount, 0);
        c.set_word(g_SgIdTriangles, 0);
        c.set_word(g_SgIdVertices, 0);
        c.set_float(g_SgIdScale, 1.0);
    }
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if c.i8(p + chr::ACTIVE) != 0 {
            c.set_u16(p + chr::TRIANGLE_INDEX, 0xffff);
        }
        p = p.wrapping_add(chr::SIZE);
    }
}

pub fn sg_calc_triangle_normal(c: &mut Ctx, v0: u32, v1: u32, v2: u32, normal: u32) {
    with_stack(c, 48, |c, p| {
        let (d1, d2, n) = (p, p + 16, p + 32);
        let a = sub16(c, v1, v0, guide_vtx::X);
        c.set_float(d1, a);
        let b = sub16(c, v1, v0, guide_vtx::Y);
        c.set_float(d1 + 4, b);
        let e = sub16(c, v1, v0, guide_vtx::Z);
        c.set_float(d1 + 8, e);
        let f = sub16(c, v2, v0, guide_vtx::X);
        c.set_float(d2, f);
        let g = sub16(c, v2, v0, guide_vtx::Y);
        c.set_float(d2 + 4, g);
        let h = sub16(c, v2, v0, guide_vtx::Z);
        c.set_float(d2 + 8, h);
        call::<()>(c, F_sceVu0OuterProduct, &[n.into(), d2.into(), d1.into()]);
        call::<()>(c, F_sceVu0Normalize, &[normal.into(), n.into()]);
    });
}

pub fn sg_id_get_normal(c: &mut Ctx, a: u32, i: i32) -> i32 {
    let t = c.word(g_SgIdTriangles);
    if t == 0 {
        return -1;
    }
    if i == -1 {
        return -1;
    }
    let e = triangle(t, i);
    let verts = c.word(g_SgIdVertices);
    let v0 = c.i16(e + guide_tri::V);
    let v1 = c.i16(e + guide_tri::V + 2);
    let v2 = c.i16(e + guide_tri::V + 4);
    sg_calc_triangle_normal(c, vertex(verts, v0), vertex(verts, v1), vertex(verts, v2), a);
    0
}

pub fn sg_id_get_height(c: &mut Ctx, a: u32, i: i32) -> f32 {
    let t = c.word(g_SgIdTriangles);
    if t == 0 {
        return 0.0;
    }
    if i == -1 {
        return 0.0;
    }
    let e = triangle(t, i);
    let verts = c.word(g_SgIdVertices);
    let v0 = c.i16(e + guide_tri::V);
    let v1 = c.i16(e + guide_tri::V + 2);
    let v2 = c.i16(e + guide_tri::V + 4);
    with_stack(c, 16, |c, n| {
        sg_calc_triangle_normal(c, vertex(verts, v0), vertex(verts, v1), vertex(verts, v2), n);
        let p = vertex(verts, v0);
        let vx = c.i16(p + guide_vtx::X) as f32;
        let vy = c.i16(p + guide_vtx::Y) as f32;
        let vz = c.i16(p + guide_vtx::Z) as f32;
        let n0 = c.float(n);
        let n1 = c.float(n + 4);
        let n2 = c.float(n + 8);
        let a0 = c.float(a);
        let a2 = c.float(a + 8);
        let top = fadd(fadd(fmul(vx, n0), fmul(vy, n1)), fmul(vz, n2));
        let bottom = fadd(fmul(a0, n0), fmul(a2, n2));
        fdiv(fsub(top, bottom), n1)
    })
}

pub fn sg_id_find_triangle(c: &mut Ctx, pos: u32) -> i32 {
    if c.word(g_SgIdTriangles) == 0 {
        return -1;
    }
    let verts = c.word(g_SgIdVertices);
    let mut poly = c.word(g_SgIdTriangles);
    let mut best: i32 = -1;
    let mut last: i32 = -1;
    let mut best_y: i32 = 0;
    let mut i: i32 = 0;
    while i < c.int(g_SgIdTriangleCount) {
        let v0 = vertex(verts, c.i16(poly + guide_tri::V));
        let v1 = vertex(verts, c.i16(poly + guide_tri::V + 2));
        let v2 = vertex(verts, c.i16(poly + guide_tri::V + 4));
        let p0 = c.float(pos);
        let p2 = c.float(pos + 8);
        let inside = !flt(0.0, side(c, v0, v1, p0, p2))
            && !flt(0.0, side(c, v1, v2, p0, p2))
            && !flt(0.0, side(c, v2, v0, p0, p2));
        if inside {
            last = i;
            let y = ftoi(sg_id_get_height(c, pos, last));
            if !flt(y as f32, c.float(pos + 4)) && (best == -1 || y < best_y) {
                best_y = y;
                best = last;
            }
        }
        i += 1;
        poly = poly.wrapping_add(guide_tri::SIZE);
    }
    if best == -1 {
        if last == -1 {
            return -1;
        }
        best = last;
    }
    best
}

pub fn sg_id_find_triangle_xyz_over_scale(c: &mut Ctx, x: f32, y: f32, z: f32) -> f32 {
    with_stack(c, 12, |c, v| {
        c.set_float(v, x);
        c.set_float(v + 4, y);
        c.set_float(v + 8, z);
        let r = sg_id_find_triangle(c, v);
        let scale = c.float(g_SgIdScale);
        fdiv(r as f32, scale)
    })
}

pub fn sg_id_match_chr(c: &mut Ctx, ch: u32, i: i32) -> i32 {
    let tri = c.word(g_SgIdTriangles);
    let mut v = c.word(triangle(tri, i) + guide_tri::SURFACE) & 0x7f;
    loop {
        match v {
            1 => return 1,
            2 => {
                let player = call::<u32>(c, F_Sg_GetPlayer, &[]);
                return if ch == player { 0 } else { 1 };
            }
            14 => {
                let player = call::<u32>(c, F_Sg_GetPlayer, &[]);
                return (ch == player) as i32;
            }
            13 => return ((c.long(ch + chr::FLAGS) >> 34) & 1) as i32,
            0x30..=0x3F => {
                v = c.int(table_addr(v as i32)) as u32;
            }
            _ => return 0,
        }
    }
}

pub fn sg_id_set_max_step_height(c: &mut Ctx, v: f32) {
    c.set_float(g_SgIdMaxStepHeight, v);
}

pub fn sg_id_walk(c: &mut Ctx, ch: u32, pos: u32, idx: i32) -> i32 {
    if idx == -1 {
        return 1;
    }
    let poly = triangle(c.word(g_SgIdTriangles), idx);
    let verts = c.word(g_SgIdVertices);
    let v0 = vertex(verts, c.i16(poly + guide_tri::V));
    let v1 = vertex(verts, c.i16(poly + guide_tri::V + 2));
    let v2 = vertex(verts, c.i16(poly + guide_tri::V + 4));
    let mut next_idx: i32 = 0;
    let mut e0: u32 = 0;
    let mut e1: u32 = 0;
    let mut hit = 0;
    let p0 = c.float(pos);
    let p2 = c.float(pos + 8);
    'check: {
        if flt(0.0, side(c, v0, v1, p0, p2)) {
            next_idx = c.i16(poly + guide_tri::NEIGHBOR) as i32;
            e0 = v0;
            e1 = v1;
            hit = 1;
        }
        if flt(0.0, side(c, v1, v2, p0, p2)) {
            if hit != 0 && flt(cross(c, ch, pos, v1), 0.0) {
                break 'check;
            }
            next_idx = c.i16(poly + guide_tri::NEIGHBOR + 2) as i32;
            e0 = v1;
            e1 = v2;
            hit = 2;
        }
        if flt(0.0, side(c, v2, v0, p0, p2)) {
            if hit == 1 && flt(0.0, cross(c, ch, pos, v0)) {
                break 'check;
            }
            if (hit == 1 || hit == 2) && flt(cross(c, ch, pos, v2), 0.0) {
                break 'check;
            }
            e0 = v2;
            e1 = v0;
            next_idx = c.i16(poly + guide_tri::NEIGHBOR + 4) as i32;
        } else if hit == 0 {
            let vs = [v0, v1, v2];
            for (k, &vk) in vs.iter().enumerate() {
                for (j, off) in [guide_vtx::X, guide_vtx::Y, guide_vtx::Z].iter().enumerate() {
                    let f = c.i16(vk + off) as f32;
                    c.set_float(ch + chr::TRIANGLE + (k as u32) * 12 + (j as u32) * 4, f);
                }
            }
            c.set_u16(ch + chr::TRIANGLE_INDEX, idx as u16);
            return 0;
        }
    }
    if next_idx != -1 && sg_id_match_chr(c, ch, next_idx) != 0 {
        c.set_word(g_SgIdEdgeV0, e0);
        c.set_word(g_SgIdEdgeV1, e1);
        return 1;
    }
    if c.int(g_SgIdWalkDepth) >= 11 {
        c.set_word(g_SgIdEdgeV0, e0);
        c.set_word(g_SgIdEdgeV1, e1);
        return 1;
    }
    if next_idx == -1 {
        c.set_word(g_SgIdEdgeV0, e0);
        c.set_word(g_SgIdEdgeV1, e1);
        return 1;
    }
    let stop = with_stack(c, 16, |c, nrm| {
        let _ = sg_id_get_normal(c, nrm, next_idx);
        let ny = c.float(nrm + 4);
        let height = sg_id_get_height(c, pos, next_idx);
        let mp1 = c.float(ch + chr::MAP_POSITION + 4);
        let step = c.float(g_SgIdStepHeight);
        !feq(ny, 0.0) && flt(height, fsub(mp1, step))
    });
    if stop {
        c.set_word(g_SgIdEdgeV0, e0);
        c.set_word(g_SgIdEdgeV1, e1);
        return 1;
    }
    let depth = c.int(g_SgIdWalkDepth).wrapping_add(1);
    c.set_int(g_SgIdWalkDepth, depth);
    sg_id_walk(c, ch, pos, next_idx)
}

pub fn sg_id_slide_edge(c: &mut Ctx, pos: u32, out: u32) {
    with_stack(c, 208, |c, s| {
        let (dir, d, n, v, w, m, inv) = (s, s + 16, s + 32, s + 48, s + 64, s + 80, s + 144);
        let e0 = c.word(g_SgIdEdgeV0);
        let e1 = c.word(g_SgIdEdgeV1);
        let dx = sub16(c, e1, e0, guide_vtx::X);
        c.set_float(dir, dx);
        let dz = sub16(c, e1, e0, guide_vtx::Z);
        c.set_float(dir + 8, dz);
        c.set_float(dir + 4, 0.0);
        let ox = fsub(c.float(out), c.float(pos));
        c.set_float(d, ox);
        let oz = fsub(c.float(out + 8), c.float(pos + 8));
        c.set_float(d + 8, oz);
        c.set_float(d + 4, 0.0);
        call::<()>(c, F_sceVu0Normalize, &[n.into(), dir.into()]);
        call::<()>(c, F_sceVu0UnitMatrix, &[m.into()]);
        c.set_float(m + 24, 0.0); // m[1][2]
        c.set_float(m + 36, 0.0); // m[2][1]
        c.set_float(m + 4, 0.0); // m[0][1]
        c.set_float(m + 16, 0.0); // m[1][0]
        c.set_float(m + 20, 1.0); // m[1][1]
        let n0 = c.float(n);
        let n2 = c.float(n + 8);
        c.set_float(m + 40, n0); // m[2][2]
        c.set_float(m, n0); // m[0][0]
        c.set_float(m + 32, n2); // m[2][0]
        c.set_float(m + 8, -n2); // m[0][2]
        call::<()>(c, F_sceVu0ApplyMatrix, &[v.into(), m.into(), d.into()]);
        call::<()>(c, F_sceVu0InversMatrix, &[inv.into(), m.into()]);
        c.set_float(v + 8, 0.0);
        loop {
            call::<()>(c, F_sceVu0ApplyMatrix, &[w.into(), inv.into(), v.into()]);
            let nz = -c.float(n + 8);
            let t1 = fmul(nz, c.float(w));
            let t2 = fmul(c.float(n), c.float(w + 8));
            if !flt(0.0, fadd(t1, t2)) {
                break;
            }
            let vz = c.float(v + 8);
            c.set_float(v + 8, fsub(vz, 1.0));
        }
        let px = c.float(pos);
        let pz = c.float(pos + 8);
        let wx = c.float(w);
        let wz = c.float(w + 8);
        c.set_float(out, fadd(px, wx));
        c.set_float(out + 8, fadd(pz, wz));
    });
}

pub fn ch_id_get_map_b(c: &mut Ctx, ch: u32) -> i32 {
    c.int(ch + chr::SURFACE) & 0x7f
}

pub fn ch_id_get_map(c: &mut Ctx, ch: u32) -> i32 {
    let v = c.int(ch + chr::SURFACE) & 0x7f;
    if (0x30..0x40).contains(&v) {
        return c.int(table_addr(v));
    }
    v
}

pub fn ch_id_get_sound(c: &mut Ctx, ch: u32) -> i32 {
    (c.int(ch + chr::SURFACE) >> 15) & 3
}

pub fn ch_id_get_dictionary(c: &mut Ctx, ch: u32) -> i32 {
    (c.int(ch + chr::SURFACE) >> 11) & 3
}

pub fn ch_id_get_encount(c: &mut Ctx, ch: u32) -> i32 {
    (c.int(ch + chr::SURFACE) >> 7) & 3
}

pub fn ch_id_get_water(c: &mut Ctx, ch: u32) -> i32 {
    (c.int(ch + chr::SURFACE) >> 13) & 3
}

pub fn ch_id_get_shade0(c: &mut Ctx, ch: u32) -> u32 {
    let v = c.word(ch + chr::SURFACE);
    let cc: u16 = if call::<i32>(c, F_Sg_IdExistShade, &[]) != 0 {
        (v >> 17) as u16
    } else {
        0x4210
    };
    (cc & 0x1f) as u32
}

pub fn ch_id_get_shade1(c: &mut Ctx, ch: u32) -> u32 {
    let v = c.word(ch + chr::SURFACE);
    let cc: i16 = if call::<i32>(c, F_Sg_IdExistShade, &[]) != 0 {
        (v >> 17) as i16
    } else {
        0x4210
    };
    (((cc as i32) >> 5) & 0x1f) as u32
}

pub fn ch_id_get_shade2(c: &mut Ctx, ch: u32) -> u32 {
    let v = c.word(ch + chr::SURFACE);
    let cc: u16 = if call::<i32>(c, F_Sg_IdExistShade, &[]) != 0 {
        (v >> 17) as u16
    } else {
        0x4210
    };
    (cc >> 10) as u32
}

pub fn sg_id_set_map_table(_c: &mut Ctx, i: i32, v: i32) {
    _c.set_int(table_addr(i), v);
}

pub fn sg_id_get_map_table(c: &mut Ctx, i: i32) -> i32 {
    c.int(table_addr(i))
}

pub fn func_00121bc8(_c: &mut Ctx) {
    let mut remaining: i32 = 0xF;
    loop {
        remaining = remaining.wrapping_sub(1);
        if remaining < 0 {
            break;
        }
    }
}

pub fn ch_id_set_def_pid(c: &mut Ctx, ch: u32) {
    c.set_word(ch + chr::SURFACE, 0xFFFE_0000);
}

pub fn ch_id_get_effect(c: &mut Ctx, ch: u32) -> i32 {
    (c.int(ch + chr::SURFACE) >> 9) & 3
}

pub fn sg_id_set_effect_table_index(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgIdEffectTableIndex, v as u8);
}

pub fn sg_id_set_effect_table(c: &mut Ctx, i: i32, v_arg: i32) {
    let v = v_arg as u8;
    let addr = effect_addr(c, i);
    c.set_u8(addr, v);
}

pub fn ch_id_get_effect_table(c: &mut Ctx, ch: u32) -> i32 {
    if c.i8(ch + chr::MOTION_TYPE) == 2 {
        return if (c.long(ch + chr::FLAGS) >> 29) & 1 == 0 { 9 } else { 8 };
    }
    let k = ch_id_get_effect(c, ch).wrapping_add(c.i8(g_SgIdEffectTableIndex) as i32 * 4);
    c.u8(g_SgIdEffectTables.wrapping_add(k as u32)) as i32
}

pub fn sg_id_event_init_all(c: &mut Ctx) {
    let mut i: i32 = 19;
    while i >= 0 {
        c.set_int(g_ChrIdMapTable + (i as u32) * 4, 0);
        i -= 1;
    }
    for i in 0..4u32 {
        c.set_u8(g_SgIdEffectTables + i, 0);
        c.set_u8(g_SgIdEffectTables + i + 4, 0);
    }
    sg_id_set_effect_table_index(c, 0);
}

pub fn sg_id_chr_move(c: &mut Ctx, ch: u32) {
    if c.word(g_SgIdTriangles) == 0 {
        let dx = c.float(ch + chr::DISPLACEMENT);
        add_to(c, ch + chr::POSITION + vec::X, dx);
        let dz = c.float(ch + chr::DISPLACEMENT + 8);
        add_to(c, ch + chr::POSITION + vec::Z, dz);
        c.set_word(ch + chr::SURFACE, 0xFFFE_0000);
        c.set_float(ch + chr::NORMAL, 0.0);
        c.set_float(ch + chr::NORMAL + 4, -1.0);
        c.set_float(ch + chr::NORMAL + 8, 0.0);
        c.set_float(ch + chr::GROUND_Y, 0.0);
        return;
    }
    let scale = c.float(g_SgIdScale);
    with_stack(c, 16, |c, pos| {
        let x = fmul(c.float(ch + chr::POSITION + vec::X), scale);
        let y = fmul(c.float(ch + chr::POSITION + vec::Y), scale);
        c.set_float(pos, x);
        c.set_float(pos + 4, y);
        let z = fmul(c.float(ch + chr::POSITION + vec::Z), scale);
        c.set_float(pos + 8, z);
        let step = fmul(c.float(g_SgIdMaxStepHeight), scale);
        c.set_float(g_SgIdStepHeight, step);
        c.set_float(ch + chr::MAP_POSITION, x);
        c.set_float(ch + chr::MAP_POSITION + 4, y);
        c.set_float(ch + chr::MAP_POSITION + 8, z);

        let mut flag = 0;
        if call::<i32>(c, F_Sg_GetIgnoreID, &[]) != 0 && bit(c, ch, 9) {
            flag = 1;
            c.set_u16(ch + chr::TRIANGLE_INDEX, 0xffff);
        }
        if c.i16(ch + chr::TRIANGLE_INDEX) == -1 {
            let found = sg_id_find_triangle(c, pos);
            c.set_u16(ch + chr::TRIANGLE_INDEX, found as u16);
        }
        let saved_idx = c.i16(ch + chr::TRIANGLE_INDEX);
        let dx = fmul(c.float(ch + chr::DISPLACEMENT), scale);
        add_to(c, pos, dx);
        c.set_float(pos + 4, 0.0);
        let dz = fmul(c.float(ch + chr::DISPLACEMENT + 8), scale);
        add_to(c, pos + 8, dz);
        if saved_idx == -1 {
            if flag != 0 {
                let dx = c.float(ch + chr::DISPLACEMENT);
                add_to(c, ch + chr::POSITION + vec::X, dx);
                let dz = c.float(ch + chr::DISPLACEMENT + 8);
                add_to(c, ch + chr::POSITION + vec::Z, dz);
            } else {
                let dx = fmul(c.float(ch + chr::DISPLACEMENT), 10.0);
                add_to(c, ch + chr::POSITION + vec::X, dx);
                let dz = fmul(c.float(ch + chr::DISPLACEMENT + 8), 10.0);
                add_to(c, ch + chr::POSITION + vec::Z, dz);
            }
            return;
        }
        if flag == 0 {
            let mut i = 0;
            loop {
                if i >= 4 {
                    return;
                }
                c.set_int(g_SgIdWalkDepth, 0);
                let idx = c.i16(ch + chr::TRIANGLE_INDEX) as i32;
                if sg_id_walk(c, ch, pos, idx) == 0 {
                    break;
                }
                if call::<i32>(c, F_Sg_GetIgnoreID, &[]) != 0 && bit(c, ch, 9) {
                    break;
                }
                if c.i16(ch + chr::TRIANGLE_INDEX) != -1 {
                    sg_id_slide_edge(c, ch + chr::MAP_POSITION, pos);
                }
                c.set_u16(ch + chr::TRIANGLE_INDEX, saved_idx as u16);
                i += 1;
            }
        }
        let ti = c.i16(ch + chr::TRIANGLE_INDEX);
        let tris = c.word(g_SgIdTriangles);
        if ti != -1 && tris != 0 {
            let surface = c.word(triangle(tris, ti as i32) + guide_tri::SURFACE);
            c.set_word(ch + chr::SURFACE, surface);
        } else {
            c.set_word(ch + chr::SURFACE, 0xFFFE_0000);
        }
        let ti = c.i16(ch + chr::TRIANGLE_INDEX) as i32;
        let _ = sg_id_get_normal(c, ch + chr::NORMAL, ti);
        let height = sg_id_get_height(c, pos, ti);
        let ground = fdiv(height, scale);
        c.set_float(ch + chr::GROUND_Y, ground);
        let px = fdiv(c.float(pos), scale);
        c.set_float(ch + chr::POSITION + vec::X, px);
        let pz = fdiv(c.float(pos + 8), scale);
        c.set_float(ch + chr::POSITION + vec::Z, pz);
    });
}

pub fn sg_vector_get_length_xz(c: &mut Ctx, a: u32, b: u32) -> f32 {
    let d0 = fsub(c.float(b), c.float(a));
    let d2 = fsub(c.float(b + 8), c.float(a + 8));
    let sum = fadd(fmul(d0, d0), fmul(d2, d2));
    call::<f32>(c, F_sqrtf, &[sum.into()])
}

pub fn sg_chr_push_apart(c: &mut Ctx, a: u32, b: u32, r: f32, d: f32) -> i32 {
    let mut mode = 0;
    let mut w1: f32 = 1.0;
    let mut w0: f32 = 1.0;
    if flt(c.float(b + chr::WEIGHT), 0.0) {
        w0 = 0.0;
        if flt(c.float(a + chr::WEIGHT), 0.0) {
            w0 = sg_vector_get_length_xz(c, a + chr::PREVIOUS_POSITION, a + chr::POSITION);
            mode = 1;
            w1 = sg_vector_get_length_xz(c, b + chr::PREVIOUS_POSITION, b + chr::POSITION);
            if feq(w0, w1) {
                return 0;
            }
            let p1 = if flt(w0, w1) { w1 } else { w0 };
            w0 = fdiv(w0, p1);
            w1 = fdiv(w1, p1);
        }
    } else if flt(c.float(a + chr::WEIGHT), 0.0) {
        w1 = 0.0;
    } else {
        w0 = c.float(a + chr::WEIGHT);
        w1 = c.float(b + chr::WEIGHT);
        if feq(w0, 0.0) && feq(w1, 0.0) {
            w1 = 1.0;
            w0 = 1.0;
        }
    }
    let r = fsub(r, d);
    with_stack(c, 16, |c, diff| -> i32 {
        let dx = fsub(c.float(a + chr::POSITION + vec::X), c.float(b + chr::POSITION + vec::X));
        c.set_float(diff, dx);
        c.set_float(diff + 4, 0.0);
        let dz = fsub(c.float(a + chr::POSITION + vec::Z), c.float(b + chr::POSITION + vec::Z));
        c.set_float(diff + 8, dz);
        call::<()>(c, F_sceVu0Normalize, &[diff.into(), diff.into()]);
        let nx = c.float(diff);
        let nz = c.float(diff + 8);
        let d = fdiv(fmul(w0, r), fadd(w0, w1));
        if flt(d, 0.0) {
            return 0;
        }
        let p1 = fsub(r, d);
        if mode != 0 {
            if !feq(d, 0.0) {
                add_to(c, a + chr::DISPLACEMENT, fmul(nx, d));
                add_to(c, a + chr::DISPLACEMENT + 8, fmul(nz, d));
                if !feq(c.float(a + chr::DISPLACEMENT), 0.0) || !feq(c.float(a + chr::DISPLACEMENT + 8), 0.0) {
                    or_flags(c, a, 0x20);
                }
            }
            if !feq(p1, 0.0) {
                sub_from(c, b + chr::DISPLACEMENT, fmul(nx, p1));
                sub_from(c, b + chr::DISPLACEMENT + 8, fmul(nz, p1));
                if !feq(c.float(b + chr::DISPLACEMENT), 0.0) || !feq(c.float(b + chr::DISPLACEMENT + 8), 0.0) {
                    or_flags(c, b, 0x20);
                }
            }
        } else {
            if !feq(p1, 0.0) {
                add_to(c, a + chr::DISPLACEMENT, fmul(nx, p1));
                add_to(c, a + chr::DISPLACEMENT + 8, fmul(nz, p1));
                if !feq(c.float(a + chr::DISPLACEMENT), 0.0) || !feq(c.float(a + chr::DISPLACEMENT + 8), 0.0) {
                    or_flags(c, a, 0x20);
                }
            }
            if !feq(d, 0.0) {
                sub_from(c, b + chr::DISPLACEMENT, fmul(nx, d));
                sub_from(c, b + chr::DISPLACEMENT + 8, fmul(nz, d));
                if !feq(c.float(b + chr::DISPLACEMENT), 0.0) || !feq(c.float(b + chr::DISPLACEMENT + 8), 0.0) {
                    or_flags(c, b, 0x20);
                }
            }
        }
        (bit(c, a, 5) as i32) | (bit(c, b, 5) as i32)
    })
}

pub fn sg_chr_sort_by_z(c: &mut Ctx, n: i32) {
    let mut i: i32 = 0;
    while i < n {
        let mut k = i;
        let mut j = i;
        while j < n {
            let zk = c.float(c.word(slot(g_SgPushChrs, k)) + chr::POSITION + vec::Z);
            let zj = c.float(c.word(slot(g_SgPushChrs, j)) + chr::POSITION + vec::Z);
            if fle(zj, zk) {
                k = j;
            }
            j += 1;
        }
        let tmp = c.word(slot(g_SgPushChrs, i));
        let other = c.word(slot(g_SgPushChrs, k));
        c.set_word(slot(g_SgPushChrs, i), other);
        c.set_word(slot(g_SgPushChrs, k), tmp);
        i += 1;
    }
}

pub fn func_00122430(c: &mut Ctx, a: i32, b: i32) {
    if a == 0x1113 {
        c.set_u8(D_00308908, b as u8);
    } else {
        call::<()>(c, F_func_002EA328, &[0i32.into()]);
    }
}

/// The pair of characters `a` and `b` (the body of the inner loop of Sg_ChrMovePushApart).
/// Returns the amount added to `moved`; 0 where the C code skips the pair.
fn push_pair(c: &mut Ctx, a: u32, b: u32) -> i32 {
    let ax = c.float(a + chr::POSITION + vec::X);
    let bx = c.float(b + chr::POSITION + vec::X);
    let ar2 = fmul(c.float(a + chr::COLLISION_RADIUS), 2.0);
    let br2 = fmul(c.float(b + chr::COLLISION_RADIUS), 2.0);
    if flt(fadd(ax, ar2), fsub(bx, br2)) {
        return 0;
    }
    if flt(fadd(bx, br2), fsub(ax, ar2)) {
        return 0;
    }
    if bit(c, a, 30) && bit(c, b, 30) {
        let a_top = c.float(a + chr::COLLISION_TOP);
        let b_top = c.float(b + chr::COLLISION_TOP);
        let a_bottom = c.float(a + chr::BOTTOM + vec::Y);
        let b_bottom = c.float(b + chr::BOTTOM + vec::Y);
        if flt(b_bottom, a_top) || flt(a_bottom, b_top) {
            return 0;
        }
    }
    let rsum = fadd(c.float(a + chr::COLLISION_RADIUS), c.float(b + chr::COLLISION_RADIUS));
    let dist = sg_vector_get_length_xz(c, a + chr::POSITION, b + chr::POSITION);
    if fle(rsum, dist) {
        return 0;
    }
    let moved = sg_chr_push_apart(c, a, b, rsum, dist);
    if bit(c, a, 9) && !feq(c.float(a + chr::SPEED), 0.0) {
        or_flags(c, b, 0x4000);
    }
    if bit(c, b, 9) && !feq(c.float(b + chr::SPEED), 0.0) {
        or_flags(c, a, 0x4000);
    }
    moved
}

pub fn sg_chr_move_push_apart(c: &mut Ctx) {
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if live(c, p) {
            let raw = c.long(p + chr::FLAGS) & !0x4000u64;
            c.set_long(p + chr::FLAGS, raw);
        }
        p = p.wrapping_add(chr::SIZE);
    }
    let mut iter: i32 = 0;
    loop {
        c.set_int(g_SgPushChrCount, 0);
        let mut p = c.word(g_ChrPool);
        while p != pool_end(c) {
            if live(c, p) {
                if !bit(c, p, 8) {
                    let n = c.int(g_SgPushChrCount);
                    c.set_word(slot(g_SgPushChrs, n), p);
                    c.set_int(g_SgPushChrCount, n.wrapping_add(1));
                }
                if bit(c, p, 7) {
                    let dx = c.float(p + chr::DISPLACEMENT);
                    add_to(c, p + chr::POSITION + vec::X, dx);
                    let dy = c.float(p + chr::DISPLACEMENT + 4);
                    add_to(c, p + chr::POSITION + vec::Y, dy);
                    let dz = c.float(p + chr::DISPLACEMENT + 8);
                    add_to(c, p + chr::POSITION + vec::Z, dz);
                } else {
                    sg_id_chr_move(c, p);
                    let dy = c.float(p + chr::DISPLACEMENT + 4);
                    add_to(c, p + chr::POSITION + vec::Y, dy);
                }
                c.set_float(p + chr::DISPLACEMENT + 8, 0.0);
                c.set_float(p + chr::DISPLACEMENT + 4, 0.0);
                c.set_float(p + chr::DISPLACEMENT, 0.0);
                let sx = c.float(p + chr::SCALE_X);
                let sz = c.float(p + chr::SCALE_Z);
                let half = fmul(fadd(sx, sz), 0.5);
                let thickness = c.float(p + chr::THICKNESS);
                c.set_float(p + chr::COLLISION_RADIUS, fmul(thickness, half));
                if !feq(c.float(p + chr::HIT_HEIGHT), 0.0) {
                    let y = c.float(p + chr::POSITION + vec::Y);
                    let hh = c.float(p + chr::HIT_HEIGHT);
                    c.set_float(p + chr::COLLISION_TOP, fsub(y, hh));
                } else {
                    let top = c.float(p + chr::TOP + vec::Y);
                    c.set_float(p + chr::COLLISION_TOP, top);
                }
            }
            p = p.wrapping_add(chr::SIZE);
        }
        let count = c.int(g_SgPushChrCount);
        sg_chr_sort_by_z(c, count);
        let mut moved: i32 = 0;
        let mut i: i32 = 0;
        while i < c.int(g_SgPushChrCount) {
            let a = c.word(slot(g_SgPushChrs, i));
            let mut j = i + 1;
            while j < c.int(g_SgPushChrCount) {
                let b = c.word(slot(g_SgPushChrs, j));
                let lhs = fadd(c.float(a + chr::POSITION + vec::Z), fmul(c.float(a + chr::COLLISION_RADIUS), 2.0));
                let rhs = fsub(c.float(b + chr::POSITION + vec::Z), fmul(c.float(b + chr::COLLISION_RADIUS), 2.0));
                if flt(lhs, rhs) {
                    break;
                }
                moved = moved.wrapping_add(push_pair(c, a, b));
                j += 1;
            }
            i += 1;
        }
        iter += 1;
        if moved == 0 || iter >= 2 {
            break;
        }
    }
    let mut p = c.word(g_ChrPool);
    while p != pool_end(c) {
        if live(c, p) {
            if c.long(p + chr::FLAGS) & 0xC000 == 0x4000 {
                call::<i32>(c, F_AtelEventSystemRequestByChar, &[p.into(), 2i32.into()]);
            }
            let b14 = bit(c, p, 14);
            let raw = c.long(p + chr::FLAGS);
            let raw = if b14 { raw | 0x8000 } else { raw & !0x8000u64 };
            c.set_long(p + chr::FLAGS, raw);
        }
        p = p.wrapping_add(chr::SIZE);
    }
}

game! {
    F_Sg_IdGetZoom => sg_id_get_zoom() -> f32;
    F_Sg_IdGetPtr => sg_id_get_ptr() -> u32;
    F_Sg_IdSetPtr => sg_id_set_ptr(u32);
    F_Sg_CalcTriangleNormal => sg_calc_triangle_normal(u32, u32, u32, u32);
    F_Sg_IdGetNormal => sg_id_get_normal(u32, i32) -> i32;
    F_Sg_IdGetHeight => sg_id_get_height(u32, i32) -> f32;
    F_Sg_IdFindTriangle => sg_id_find_triangle(u32) -> i32;
    F_Sg_IdFindTriangleXYZOverScale => sg_id_find_triangle_xyz_over_scale(f32, f32, f32) -> f32;
    F_Sg_IdMatchChr => sg_id_match_chr(u32, i32) -> i32;
    F_Sg_IdSetMaxStepHeight => sg_id_set_max_step_height(f32);
    F_Sg_IdWalk => sg_id_walk(u32, u32, i32) -> i32;
    F_Sg_IdSlideEdge => sg_id_slide_edge(u32, u32);
    F_Ch_IdGetMapB => ch_id_get_map_b(u32) -> i32;
    F_Ch_IdGetMap => ch_id_get_map(u32) -> i32;
    F_Ch_IdGetSound => ch_id_get_sound(u32) -> i32;
    F_Ch_IdGetDictionary => ch_id_get_dictionary(u32) -> i32;
    F_Ch_IdGetEncount => ch_id_get_encount(u32) -> i32;
    F_Ch_IdGetWater => ch_id_get_water(u32) -> i32;
    F_Ch_IdGetShade0 => ch_id_get_shade0(u32) -> u32;
    F_Ch_IdGetShade1 => ch_id_get_shade1(u32) -> u32;
    F_Ch_IdGetShade2 => ch_id_get_shade2(u32) -> u32;
    F_Sg_IdSetMapTable => sg_id_set_map_table(i32, i32);
    F_Sg_IdGetMapTable => sg_id_get_map_table(i32) -> i32;
    F_func_00121BC8 => func_00121bc8();
    F_Ch_IdSetDefPid => ch_id_set_def_pid(u32);
    F_Ch_IdGetEffect => ch_id_get_effect(u32) -> i32;
    F_Sg_IdSetEffectTableIndex => sg_id_set_effect_table_index(i8);
    F_Sg_IdSetEffectTable => sg_id_set_effect_table(i32, i32);
    F_Ch_IdGetEffectTable => ch_id_get_effect_table(u32) -> i32;
    F_Sg_IdEventInitAll => sg_id_event_init_all();
    F_Sg_IdChrMove => sg_id_chr_move(u32);
    F_Sg_VectorGetLengthXZ => sg_vector_get_length_xz(u32, u32) -> f32;
    F_Sg_ChrPushApart => sg_chr_push_apart(u32, u32, f32, f32) -> i32;
    F_Sg_ChrSortByZ => sg_chr_sort_by_z(i32);
    F_func_00122430 => func_00122430(i32, i32);
    F_Sg_ChrMovePushApart => sg_chr_move_push_apart();
}
