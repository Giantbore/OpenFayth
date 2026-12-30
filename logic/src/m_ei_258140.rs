//! Ability map (sphere grid): node and link graph, move costs, link curves, label placement, map load and save.
use crate::prelude::*;

const ABM_MAX_LINKS: i32 = 5;
const ABM_LINK_VISITING: u8 = 1;
const ABM_LINK_BLOCKED: u8 = 2;
const ABM_LINK_REACHABLE: u8 = 4;
const ABM_COST_PER_LEVEL: i32 = 4;
const MAP_ADDRESS: u32 = 0x01F0_0000;

mod abm_work {
    pub const MARKER_COUNT: u32 = 0x0;
    pub const NODE_COUNT: u32 = 0x2;
    pub const LINK_COUNT: u32 = 0x4;
    pub const MARKERS: u32 = 0x8;
    pub const NODES: u32 = 0x808;
    pub const LINKS: u32 = 0xa808;
    pub const MARKER_SIZES: u32 = 0xf808;
    pub const ICONS: u32 = 0xf828;
    pub const POINTS: u32 = 0x11090;
    pub const ROTATION: u32 = 0x11330;
    pub const SCALE: u32 = 0x11340;
    pub const CURRENT_PLAYER: u32 = 0x1156c;
    pub const TILT_PRESET: u32 = 0x1157b;
    pub const ZOOM_PRESET: u32 = 0x1157c;
    pub const GRID_MIN_X: u32 = 0x115ac;
    pub const GRID_MIN_Y: u32 = 0x115b0;
    pub const GRID_MAX_X: u32 = 0x115b4;
    pub const GRID_MAX_Y: u32 = 0x115b8;
    pub const LIMIT_MIN_X: u32 = 0x115bc;
    pub const LIMIT_MIN_Y: u32 = 0x115c0;
    pub const LIMIT_MAX_X: u32 = 0x115c4;
    pub const LIMIT_MAX_Y: u32 = 0x115c8;
    pub const NEXT_SAMPLE: u32 = 0x1161c;
}
mod abm_marker {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const SIZE_INDEX: u32 = 0x6;
    pub const SIZE: u32 = 0x10;
}
mod abm_node {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const PARAMETER_ID: u32 = 0x6;
    pub const LINKS: u32 = 0xc;
    pub const FLAGS: u32 = 0x21;
    pub const SELECTION_FLAGS: u32 = 0x22;
    pub const QUARTER_COST: u32 = 0x24;
    pub const REVERSED_INDEX: u32 = 0x26;
    pub const SIZE: u32 = 0x28;
}
mod abm_link {
    pub const NODE_A: u32 = 0x0;
    pub const NODE_B: u32 = 0x2;
    pub const CENTER_NODE: u32 = 0x4;
    pub const TRAVERSED_MASK: u32 = 0xc;
    pub const SAMPLE_COUNT: u32 = 0xd;
    pub const LINK_FLAGS: u32 = 0xe;
    pub const SAMPLES: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
}
mod abm_grid_point {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x4;
    pub const Z: u32 = 0x8;
    pub const W: u32 = 0xc;
    pub const LABEL_POS: u32 = 0x10;
    pub const W20: u32 = 0x20;
    pub const W24: u32 = 0x24;
    pub const W28: u32 = 0x28;
    pub const NAME: u32 = 0x2c;
    pub const NAME_WIDTH: u32 = 0x30;
    pub const NAME_HEIGHT: u32 = 0x32;
    pub const HALF_LABEL_HEIGHT: u32 = 0x34;
    pub const LABEL_HEIGHT: u32 = 0x36;
    pub const LABEL_PADDING: u32 = 0x38;
    pub const RADIUS: u32 = 0x3c;
    pub const F40: u32 = 0x40;
    pub const NODE_INDEX: u32 = 0x44;
    pub const LABEL_OFFSET_X16: u32 = 0x46;
    pub const LABEL_OFFSET_Y16: u32 = 0x48;
    pub const TEXT_OFFSET_X: u32 = 0x4a;
    pub const TEXT_OFFSET_Y: u32 = 0x4c;
    pub const PLACEMENT: u32 = 0x4e;
    pub const SIZE: u32 = 0x50;
}
mod abm_node_icon {
    pub const ACTIVE: u32 = 0x0;
    pub const INACTIVE: u32 = 0x4;
    pub const HIGHLIGHT: u32 = 0x8;
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xe;
    pub const SCALE: u32 = 0x10;
    pub const OFFSETS: u32 = 0x14;
    pub const SIZE: u32 = 0x30;
}
mod abm_offset {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const SIZE: u32 = 0x4;
}
mod abm_node_param {
    pub const FLAGS: u32 = 0x10;
    pub const COMMAND_ID: u32 = 0x12;
    pub const AMOUNT: u32 = 0x14;
    pub const ICON: u32 = 0x16;
}
mod abm_sphere_param {
    pub const SPECIAL: u32 = 0xd;
}
mod save_sphere_node {
    pub const CONTENT: u32 = 0x0;
    pub const ACTIVATED_BY: u32 = 0x1;
    pub const SIZE: u32 = 0x2;
}
mod save_sphere_grid {
    pub const LINK_TRAVERSED: u32 = 0xa00;
    pub const POSITION: u32 = 0xf00;
    pub const TILT_PRESET: u32 = 0xf18;
    pub const ZOOM_PRESET: u32 = 0xf19;
}
mod sphere_grid_bonuses {
    pub const HP_UNITS: u32 = 0x0;
    pub const MP_UNITS: u32 = 0x4;
    pub const STATS: u32 = 0x8;
}
mod oef2_texture {
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xe;
}
mod shape_animation {
    pub const FRAME_OFFSET: u32 = 0x10;
}
mod op_shape_packet {
    pub const VERTICES: u32 = 0x20;
}
mod sys_vt {
    pub const READ_FILE: u32 = 0x0;
    pub const F8: u32 = 0x8;
    pub const F10: u32 = 0x10;
}
mod save_menu {
    pub const OPTIONS_FLAGS: u32 = 0x0;
}
mod abm_map_header {
    pub const MAGIC: u32 = 0x0;
    pub const MARKER_COUNT: u32 = 0x2;
    pub const NODE_COUNT: u32 = 0x4;
    pub const LINK_COUNT: u32 = 0x6;
    pub const SIZE: u32 = 0x10;
}

pub fn abmap_find_link(c: &mut Ctx, id: u16, from: u32, other: u32, mask: u8, val: u8) -> u32 {
    let w = c.word(lpamng);
    let count = c.i16(w + abm_work::LINK_COUNT) as i32;
    let end = (w + abm_work::LINKS).wrapping_add((count as u32).wrapping_mul(abm_link::SIZE));
    let mut p = w + abm_work::LINKS;
    if from != 0 {
        p = from.wrapping_add(abm_link::SIZE);
    }
    while p < end {
        if (c.u8(p + abm_link::LINK_FLAGS) & mask) == val {
            if c.u16(p + abm_link::NODE_A) == id {
                let b = c.u16(p + abm_link::NODE_B);
                c.set_u16(other, b);
                return p;
            }
            if c.u16(p + abm_link::NODE_B) == id {
                let a = c.u16(p + abm_link::NODE_A);
                c.set_u16(other, a);
                return p;
            }
        }
        p = p.wrapping_add(abm_link::SIZE);
    }
    0
}

pub fn abmap_mask_link_flags(c: &mut Ctx, mask: u8) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::LINK_COUNT) as i32;
    let mut e = w + abm_work::LINKS;
    while n > 0 {
        n -= 1;
        let f = c.u8(e + abm_link::LINK_FLAGS) & mask;
        c.set_u8(e + abm_link::LINK_FLAGS, f);
        e += abm_link::SIZE;
    }
}

pub fn abmap_set_link_flags(c: &mut Ctx, mask: u8) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::LINK_COUNT) as i32;
    let mut e = w + abm_work::LINKS;
    while n > 0 {
        n -= 1;
        let f = c.u8(e + abm_link::LINK_FLAGS) | mask;
        c.set_u8(e + abm_link::LINK_FLAGS, f);
        e += abm_link::SIZE;
    }
}

pub fn abmap_flag_connected_links(c: &mut Ctx, mask: u8) {
    with_stack(c, 8, |c, tmp| {
        let out = tmp;
        let other = tmp + 4;
        let mut e = c.word(lpamng) + abm_work::NODES;
        let mut i = 0i32;
        while i < c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32 {
            let pid = c.u16(e + abm_node::PARAMETER_ID);
            if pid != 0xFFFF {
                let np = call::<u32>(c, F_abmap_get_node_param, &[pid.into(), out.into()]);
                if (c.u16(np + abm_node_param::FLAGS) & 0x8000) != 0 {
                    let mut p = 0u32;
                    loop {
                        p = abmap_find_link(c, i as u16, p, other, 0, 0);
                        if p == 0 {
                            break;
                        }
                        let f = c.u8(p + abm_link::LINK_FLAGS) | mask;
                        c.set_u8(p + abm_link::LINK_FLAGS, f);
                    }
                }
            }
            e += abm_node::SIZE;
            i += 1;
        }
    });
}

pub fn abmap_mask_node_flags(c: &mut Ctx, mask: u8) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::NODE_COUNT) as i32;
    let mut e = w + abm_work::NODES;
    while n > 0 {
        n -= 1;
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
            let f = c.u8(e + abm_node::SELECTION_FLAGS) & mask;
            c.set_u8(e + abm_node::SELECTION_FLAGS, f);
        }
        e += abm_node::SIZE;
    }
}

pub fn abmap_set_node_flags(c: &mut Ctx, mask: u8) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::NODE_COUNT) as i32;
    let mut e = w + abm_work::NODES;
    while n > 0 {
        n -= 1;
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
            let f = c.u8(e + abm_node::SELECTION_FLAGS) | mask;
            c.set_u8(e + abm_node::SELECTION_FLAGS, f);
        }
        e += abm_node::SIZE;
    }
}

pub fn abmap_select_nodes_by_cost(c: &mut Ctx, a: i32, mask: u8) {
    let lim = (a.wrapping_mul(4) & 0xFFFC) as u32;
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::NODE_COUNT) as i32;
    let mut e = w + abm_work::NODES;
    while n > 0 {
        n -= 1;
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF && (c.u16(e + abm_node::QUARTER_COST) as u32) <= lim {
            let f = c.u8(e + abm_node::SELECTION_FLAGS) | mask;
            c.set_u8(e + abm_node::SELECTION_FLAGS, f);
        }
        e += abm_node::SIZE;
    }
}

pub fn abmap_set_node_costs(c: &mut Ctx, val: u16) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::NODE_COUNT) as i32;
    let mut e = w + abm_work::NODES;
    while n > 0 {
        n -= 1;
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
            c.set_u16(e + abm_node::QUARTER_COST, val);
        }
        e += abm_node::SIZE;
    }
}

/// Relax the cost of each reachable node. A link on the recursion stack
/// cannot be reused until we backtrack. A cheaper route can revisit a node.
pub fn abmap_calc_move_cost(c: &mut Ctx, id: u16, dist: u16) -> i32 {
    let next_dist = c.int(g_AbmapMoveLinkCost).wrapping_add(dist as i32) as u16;
    if next_dist as i32 > c.int(g_AbmapMoveCostLimit) {
        return 1;
    }
    let node = c.word(lpamng) + abm_work::NODES + (id as u32) * abm_node::SIZE;
    if next_dist as i32 >= c.u16(node + abm_node::QUARTER_COST) as i32 {
        return 1;
    }
    c.set_u16(node + abm_node::QUARTER_COST, next_dist);
    let links = node + abm_node::LINKS;
    let mut i = ABM_MAX_LINKS;
    let mut k = 0u32;
    loop {
        let e = c.word(links + k * 4);
        k += 1;
        if e == 0 {
            break;
        }
        if (c.u8(e + abm_link::LINK_FLAGS) & (ABM_LINK_VISITING | ABM_LINK_BLOCKED)) == 0 {
            let traversed = c.u8(e + abm_link::TRAVERSED_MASK) as i32 & c.int(g_AbmapMoveTraversedBit);
            let cost = if traversed != 0 { 1 } else { ABM_COST_PER_LEVEL };
            c.set_int(g_AbmapMoveLinkCost, cost);
            let f = c.u8(e + abm_link::LINK_FLAGS) | (ABM_LINK_VISITING | ABM_LINK_REACHABLE);
            c.set_u8(e + abm_link::LINK_FLAGS, f);
            let node_a = c.u16(e + abm_link::NODE_A);
            let next_id = if node_a == id { c.u16(e + abm_link::NODE_B) } else { node_a };
            if abmap_calc_move_cost(c, next_id, next_dist) != 0 {
                let f = c.u8(e + abm_link::LINK_FLAGS) & !ABM_LINK_REACHABLE;
                c.set_u8(e + abm_link::LINK_FLAGS, f);
            }
            let f = c.u8(e + abm_link::LINK_FLAGS) & !ABM_LINK_VISITING;
            c.set_u8(e + abm_link::LINK_FLAGS, f);
        }
        i -= 1;
        if i == 0 {
            break;
        }
    }
    0
}

pub fn abmap_calc_move_costs(c: &mut Ctx, id: u16, n: u16, bit: i32) {
    abmap_set_node_costs(c, 0xFFFF);
    abmap_mask_link_flags(c, 0xF0);
    abmap_flag_connected_links(c, ABM_LINK_BLOCKED);
    c.set_int(g_AbmapMoveCostLimit, (n as i32).wrapping_mul(ABM_COST_PER_LEVEL));
    c.set_int(g_AbmapMoveTraversedBit, 1i32.wrapping_shl(bit as u32));
    c.set_int(g_AbmapMoveLinkCost, 0);
    abmap_calc_move_cost(c, id, 0);
}

/// Walk downhill from cur until *out is the first link from start.
pub fn abmap_find_next_connecting_node(c: &mut Ctx, start: u16, cur: u16, out: u32) -> u16 {
    if start == cur {
        return cur;
    }
    with_stack(c, 2, |c, other| {
        let mut cur = cur;
        loop {
            let mut best_id: u16 = 0xFFFF;
            let mut best_cost: u16 = 0xFFFF;
            let mut p = 0u32;
            loop {
                p = abmap_find_link(c, cur, p, other, 0, 0);
                if p == 0 {
                    break;
                }
                let o = c.u16(other);
                let cost = c.u16(c.word(lpamng) + abm_work::NODES + (o as u32) * abm_node::SIZE + abm_node::QUARTER_COST);
                if cost < best_cost {
                    best_cost = cost;
                    best_id = o;
                    c.set_word(out, p);
                }
            }
            if best_id == 0xFFFF {
                return 0xFFFF;
            }
            if best_id == start {
                return cur;
            }
            cur = best_id;
        }
    })
}

pub fn abmap_store_save_and_para(c: &mut Ctx) {
    abmap_store_save(c);
    abmap_update_all_para(c);
}

pub fn abmap_try_use_item(c: &mut Ctx, ch: i32, idx: i32, item: i32) {
    let w = c.word(lpamng);
    let node = w + abm_work::NODES + (idx as u32).wrapping_mul(abm_node::SIZE);
    let sel = c.u8(node + abm_node::SELECTION_FLAGS);
    if (sel & 3) != 0 {
        let effect = call::<i32>(c, F_AbmapItemEffectAtNode, &[ch.into(), idx.into(), item.into()]);
        if effect != 0 {
            let used = call::<i32>(c, F_MsSaveItemUse, &[item.into(), (-1i32).into()]);
            if used == 0 {
                let p = with_stack(c, 4, |c, out| {
                    call::<u32>(c, F_abmap_get_item_sphere_param, &[item.into(), out.into()])
                });
                let special = c.u8(p + abm_sphere_param::SPECIAL);
                if special != 0 {
                    call::<i32>(c, F_abmap_para_get_special, &[special.into(), idx.into(), ch.into()]);
                } else {
                    call::<()>(c, F_abmap_get_panel, &[ch.into(), idx.into()]);
                }
            }
        }
    }
}

pub fn ei_abm_para_get(c: &mut Ctx, a: i32) {
    let mut tbl = [0i32; 7];
    for k in 0..7u32 {
        tbl[k as usize] = c.int(g_EiAbmParaChrIds + k * 4);
    }
    let chr = tbl[a as usize];
    let dst = call::<u32>(c, F_MsGetAbilityMap, &[chr.into()]);
    let save = call::<u32>(c, F_MsGetSaveAbilityMap, &[]);
    let mut s0: i64 = 0;
    let mut s1: i64 = 0;
    let mut b = [0i32; 8];
    for i in 0..0x400u32 {
        let sn = save + i * save_sphere_node::SIZE;
        let activated = c.u8(sn + save_sphere_node::ACTIVATED_BY);
        if (((activated as i32) >> a) & 1) != 0 {
            let content = c.u8(sn + save_sphere_node::CONTENT);
            let ent = with_stack(c, 4, |c, out| {
                call::<u32>(c, F_abmap_get_node_param, &[content.into(), out.into()])
            });
            let f = c.u16(ent + abm_node_param::FLAGS);
            let amount = c.u8(ent + abm_node_param::AMOUNT) as i32;
            for k in 0..8usize {
                if ((f >> k) & 1) != 0 {
                    b[k] += amount;
                }
            }
            if (f & 0x100) != 0 {
                s0 += amount as i64;
            }
            if (f & 0x200) != 0 {
                s1 += amount as i64;
            }
            let cmd = c.u16(ent + abm_node_param::COMMAND_ID);
            call::<()>(c, F_MsAbilityMapSetCommand, &[chr.into(), cmd.into()]);
        }
    }
    if s0 > 0xFFFF_FFFF {
        s0 = 0xFFFF_FFFF;
    }
    if s1 > 0xFFFF_FFFF {
        s1 = 0xFFFF_FFFF;
    }
    for k in 0..8usize {
        if b[k] > 0xFF {
            b[k] = 0xFF;
        }
    }
    c.set_int(dst + sphere_grid_bonuses::HP_UNITS, s0 as i32);
    c.set_int(dst + sphere_grid_bonuses::MP_UNITS, s1 as i32);
    for k in 0..8usize {
        c.set_u8(dst + sphere_grid_bonuses::STATS + k as u32, b[k] as u8);
    }
}

pub fn abmap_update_all_para(c: &mut Ctx) {
    call::<()>(c, F_MsInitChrAbilityMap, &[]);
    for i in 0..7 {
        ei_abm_para_get(c, i);
    }
    call::<()>(c, F_MsSetSaveParamAll, &[]);
}

pub fn abmap_get_node_pos_radius(c: &mut Ctx, id: u16, out: u32) -> f32 {
    if id != 0xFFFF {
        let w = c.word(lpamng);
        let e = w + abm_work::NODES + (id as u32) * abm_node::SIZE;
        let x = c.i16(e + abm_node::X) as f32;
        c.set_float(out, x);
        let y = c.i16(e + abm_node::Y) as f32;
        c.set_float(out + 4, y);
        c.set_float(out + 8, 0.0);
        c.set_float(out + 12, 1.0);
        let pid = c.u16(e + abm_node::PARAMETER_ID) as u32;
        let v = c.i16(w + abm_work::ICONS + pid * abm_node_icon::SIZE + abm_node_icon::WIDTH) as i32;
        return (v / 2) as f32;
    }
    c.set_float(out + 12, 1.0);
    c.set_float(out + 4, 0.0);
    c.set_float(out, 0.0);
    c.set_float(out + 8, 0.0);
    0.0
}

pub fn abmap_calc_one_link_points(c: &mut Ctx, l: u32) -> u32 {
    with_stack(c, 48, |c, v| {
        let v0 = v;
        let v1 = v + 16;
        let v2 = v + 32;
        let mut sample = c.word(l + abm_link::SAMPLES);
        let na = c.u16(l + abm_link::NODE_A);
        let r0 = abmap_get_node_pos_radius(c, na, v0);
        let nb = c.u16(l + abm_link::NODE_B);
        let r1 = abmap_get_node_pos_radius(c, nb, v1);
        let center = c.u16(l + abm_link::CENTER_NODE);
        let cnt = l + abm_link::SAMPLE_COUNT;
        if center == 0xFFFF {
            sample = call::<u32>(
                c,
                F_AbmapCalcLinkPointsStraight,
                &[sample.into(), v0.into(), v1.into(), r0.into(), r1.into(), cnt.into()],
            );
        } else {
            abmap_get_node_pos_radius(c, center, v2);
            sample = call::<u32>(
                c,
                F_AbmapCalcLinkPointsCurved,
                &[sample.into(), v0.into(), v1.into(), v2.into(), r0.into(), r1.into(), cnt.into()],
            );
        }
        sample
    })
}

pub fn abmap_calc_link_points(c: &mut Ctx) {
    let w = c.word(lpamng);
    let mut l = w + abm_work::LINKS;
    let mut n = c.i16(w + abm_work::LINK_COUNT) as i32;
    let mut v = c.word(w + abm_work::NEXT_SAMPLE);
    while n > 0 {
        n -= 1;
        c.set_word(l + abm_link::SAMPLES, v);
        v = abmap_calc_one_link_points(c, l);
        l += abm_link::SIZE;
    }
    c.set_word(w + abm_work::NEXT_SAMPLE, v);
}

pub fn abmap_reset_link_points(c: &mut Ctx) {
    let w = c.word(lpamng);
    c.set_word(w + abm_work::NEXT_SAMPLE, 0x01E5_2998);
    abmap_calc_link_points(c);
}

pub fn abmap_get_icon_radius(c: &mut Ctx, a: i32) -> f32 {
    let w = c.word(lpamng);
    let v = c.i16(w + abm_work::ICONS + (a as u32).wrapping_mul(abm_node_icon::SIZE) + abm_node_icon::WIDTH) as i32;
    fadd((v >> 1) as f32, 3.0)
}

pub fn abmap_node_radius(c: &mut Ctx, i: i32) -> f32 {
    let w = c.word(lpamng);
    let pid = c.u16(w + abm_work::NODES + (i as u32).wrapping_mul(abm_node::SIZE) + abm_node::PARAMETER_ID) as i32;
    abmap_get_icon_radius(c, pid)
}

pub fn abmap_init_ply_tag(c: &mut Ctx, i: i32, idx: i32, f: f32, a2: i32, a3: i32, a4: i32) -> u32 {
    let w = c.word(lpamng);
    let p = w + abm_work::POINTS + (i as u32).wrapping_mul(abm_grid_point::SIZE);
    let e = w + abm_work::NODES + (idx as u32).wrapping_mul(abm_node::SIZE);
    c.set_u16(p + abm_grid_point::NODE_INDEX, idx as u16);
    let x = c.i16(e + abm_node::X) as f32;
    c.set_float(p + abm_grid_point::X, x);
    let y = c.i16(e + abm_node::Y) as f32;
    c.set_float(p + abm_grid_point::Y, y);
    c.set_int(p + abm_grid_point::Z, 0);
    c.set_float(p + abm_grid_point::W, 1.0);
    let radius = abmap_node_radius(c, idx);
    c.set_float(p + abm_grid_point::RADIUS, radius);
    c.set_float(p + abm_grid_point::F40, f);
    c.set_int(p + abm_grid_point::W20, a2);
    c.set_int(p + abm_grid_point::W24, a3);
    c.set_int(p + abm_grid_point::W28, a4);
    c.set_u8(p + abm_grid_point::PLACEMENT, 0);
    if i < 7 {
        if call::<i32>(c, F_FFXGetLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
            let name = call::<u32>(c, F_MsGetSaveChrName, &[i.into()]);
            c.set_word(p + abm_grid_point::NAME, name);
        } else {
            let name = call::<u32>(c, F_TOGetSaveChrName, &[i.into()]);
            c.set_word(p + abm_grid_point::NAME, name);
        }
        if call::<i32>(c, F_FFXGetLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
            let name = c.word(p + abm_grid_point::NAME);
            let mut w = call::<i32>(c, F_TOGetTextWidth, &[name.into(), 1.into()]);
            if w < 0x20 {
                w = 0x20;
            }
            c.set_u16(p + abm_grid_point::NAME_WIDTH, w as u16);
            c.set_u16(p + abm_grid_point::NAME_HEIGHT, 15);
        } else {
            let name = c.word(p + abm_grid_point::NAME);
            let w = with_stack(c, 8, |c, wh| {
                call::<i32>(c, F_TOGetEasyMesWHFontL, &[name.into(), wh.into(), (wh + 4).into()]);
                c.int(wh)
            });
            let w = if w < 0x20 { 0x20 } else { w };
            c.set_u16(p + abm_grid_point::NAME_WIDTH, w as u16);
            match call::<i32>(c, F_FFXGetLang, &[]) {
                0 | 1 => c.set_u16(p + abm_grid_point::NAME_HEIGHT, 15),
                _ => c.set_u16(p + abm_grid_point::NAME_HEIGHT, 18),
            }
        }
    }
    p
}

pub fn abmap_setup_ply_tag(c: &mut Ctx, h: u32) {
    let w = 14i32;
    let x = c.i16(h + abm_grid_point::NAME_WIDTH) as i32;
    let y = c.i16(h + abm_grid_point::NAME_HEIGHT) as i32;
    c.set_int(g_AbmapPlyTagNameWidth, x);
    c.set_int(g_AbmapPlyTagLabelHeight, y + 2);
    let label_height = c.int(g_AbmapPlyTagLabelHeight);
    c.set_u16(h + abm_grid_point::LABEL_HEIGHT, label_height as u16);
    c.set_int(g_AbmapPlyTagNameHeight, y);
    c.set_int(g_AbmapPlyTagLabelWidth, x + w);
    c.set_int(g_AbmapPlyTagLabelOffsetX, 0);
    c.set_int(g_AbmapPlyTagLabelOffsetY, 0);
    c.set_int(g_AbmapPlyTagLabelOffsetXAlt, ((y + 4) / 2) << 4);
    c.set_int(g_AbmapPlyTagLabelOffsetYAlt, (y + 4) << 4);
    c.set_int(g_AbmapPlyTagTextOffsetXRight, 11);
    c.set_int(g_AbmapPlyTagTextMarginLeft, 10);
    c.set_int(g_AbmapPlyTagTextOffsetYUpper, -18);
    c.set_int(g_AbmapPlyTagTextOffsetYLower, 0);
    let half = c.int(g_AbmapPlyTagLabelHeight) >> 1;
    c.set_u16(h + abm_grid_point::HALF_LABEL_HEIGHT, half as u16);
    c.set_u16(h + abm_grid_point::LABEL_PADDING, w as u16);
}

pub fn abmap_position_ply_tag(c: &mut Ctx, i: i32) -> u32 {
    let w = c.word(lpamng);
    let p = w + abm_work::POINTS + (i as u32).wrapping_mul(abm_grid_point::SIZE);
    let placement = c.u8(p + abm_grid_point::PLACEMENT) as u32;
    let ang = ((placement & 3) << 14) | 0x2000;
    abmap_setup_ply_tag(c, p);
    let radius = c.float(p + abm_grid_point::RADIUS);
    let x = c.float(p + abm_grid_point::X);
    let y = c.float(p + abm_grid_point::Y);
    let idx0 = ((ang + 0x4000) & 0xFFFF) >> 4;
    let sin0 = c.float(eff_sin_t + idx0 * 4);
    let lx = fadd(fmul(sin0, radius), x);
    let idx1 = ang >> 4;
    let sin1 = c.float(eff_sin_t + idx1 * 4);
    let ly = fadd(fmul(-sin1, radius), y);
    c.set_float(p + abm_grid_point::LABEL_POS, lx);
    c.set_float(p + abm_grid_point::LABEL_POS + 4, ly);
    c.set_float(p + abm_grid_point::LABEL_POS + 8, 0.0);
    c.set_float(p + abm_grid_point::LABEL_POS + 12, 1.0);
    let (dx, dy) = if (placement & 4) == 0 {
        (c.int(g_AbmapPlyTagLabelOffsetX), c.int(g_AbmapPlyTagLabelOffsetY))
    } else {
        (c.int(g_AbmapPlyTagLabelOffsetXAlt), c.int(g_AbmapPlyTagLabelOffsetYAlt))
    };
    let (lox, loy, tx, ty) = match placement & 3 {
        0 => (
            dx,
            dy.wrapping_neg(),
            c.int(g_AbmapPlyTagTextOffsetXRight),
            c.int(g_AbmapPlyTagTextOffsetYUpper),
        ),
        1 => (
            dx.wrapping_neg(),
            dy.wrapping_neg(),
            c.int(g_AbmapPlyTagTextMarginLeft).wrapping_neg().wrapping_sub(c.int(g_AbmapPlyTagNameWidth)),
            c.int(g_AbmapPlyTagTextOffsetYUpper),
        ),
        2 => (
            dx.wrapping_neg(),
            dy,
            c.int(g_AbmapPlyTagTextMarginLeft).wrapping_neg().wrapping_sub(c.int(g_AbmapPlyTagNameWidth)),
            c.int(g_AbmapPlyTagTextOffsetYLower),
        ),
        _ => (
            dx,
            dy,
            c.int(g_AbmapPlyTagTextOffsetXRight),
            c.int(g_AbmapPlyTagTextOffsetYLower),
        ),
    };
    c.set_u16(p + abm_grid_point::LABEL_OFFSET_X16, lox as u16);
    c.set_u16(p + abm_grid_point::LABEL_OFFSET_Y16, loy as u16);
    c.set_u16(p + abm_grid_point::TEXT_OFFSET_X, tx as u16);
    c.set_u16(p + abm_grid_point::TEXT_OFFSET_Y, ty as u16);
    p
}

pub fn abmap_ranges_overlap(_c: &mut Ctx, a: f32, b: f32, lo: f32, hi: f32) -> i32 {
    if flt(a, lo) {
        return fle(lo, b) as i32;
    }
    if flt(lo, a) {
        return fle(a, hi) as i32;
    }
    1
}

pub fn abmap_rects_overlap(c: &mut Ctx, a: u32, b: u32) -> i32 {
    let sentinel = 99999997952.0f32;
    if feq(c.float(a), sentinel) {
        return 0;
    }
    if feq(c.float(b), sentinel) {
        return 0;
    }
    let a0 = c.float(a);
    let a1 = c.float(a + 4);
    let a2 = c.float(a + 8);
    let a3 = c.float(a + 12);
    let b0 = c.float(b);
    let b1 = c.float(b + 4);
    let b2 = c.float(b + 8);
    let b3 = c.float(b + 12);
    if abmap_ranges_overlap(c, a0, a2, b0, b2) == 0 {
        return 0;
    }
    (abmap_ranges_overlap(c, a1, a3, b1, b3) != 0) as i32
}

pub fn abmap_spread_ply_tags(c: &mut Ctx) {
    with_stack(c, 112, |c, bx| {
        for i in 0..7i32 {
            let w = c.word(lpamng);
            c.set_u8(w + abm_work::POINTS + (i as u32) * abm_grid_point::SIZE + abm_grid_point::PLACEMENT, 0);
            abmap_position_ply_tag(c, i);
        }
        let mut idx = c.u8(c.word(lpamng) + abm_work::CURRENT_PLAYER) as i32;
        for i in 0..7i32 {
            let ent = c.word(lpamng) + abm_work::POINTS + (idx as u32).wrapping_mul(abm_grid_point::SIZE);
            let bi = bx + (i as u32) * 16;
            call::<()>(c, F_AbmapPlyTagRect, &[ent.into(), bi.into()]);
            loop {
                let mut j = 0i32;
                while j < i {
                    if abmap_rects_overlap(c, bi, bx + (j as u32) * 16) != 0 {
                        let pl = c.u8(ent + abm_grid_point::PLACEMENT).wrapping_add(1);
                        c.set_u8(ent + abm_grid_point::PLACEMENT, pl);
                        abmap_position_ply_tag(c, idx);
                        call::<()>(c, F_AbmapPlyTagRect, &[ent.into(), bi.into()]);
                        break;
                    }
                    j += 1;
                }
                if j >= i || c.u8(ent + abm_grid_point::PLACEMENT) >= 7 {
                    break;
                }
            }
            idx += 1;
            if idx >= 7 {
                idx = 0;
            }
        }
        idx = c.u8(c.word(lpamng) + abm_work::CURRENT_PLAYER) as i32;
        for i in 0..7i32 {
            let ent = c.word(lpamng) + abm_work::POINTS + (idx as u32).wrapping_mul(abm_grid_point::SIZE);
            let bi = bx + (i as u32) * 16;
            'retry: loop {
                for j in 0..7i32 {
                    if i != j && abmap_rects_overlap(c, bi, bx + (j as u32) * 16) != 0 {
                        let pl = c.u8(ent + abm_grid_point::PLACEMENT).wrapping_add(1);
                        c.set_u8(ent + abm_grid_point::PLACEMENT, pl);
                        abmap_position_ply_tag(c, idx);
                        call::<()>(c, F_AbmapPlyTagRect, &[ent.into(), bi.into()]);
                        if c.u8(ent + abm_grid_point::PLACEMENT) < 7 {
                            continue 'retry;
                        }
                        break;
                    }
                }
                break;
            }
            idx += 1;
            if idx >= 7 {
                idx = 0;
            }
        }
    });
}

pub fn abmap_set_chr_marker(c: &mut Ctx, i: i32) -> u32 {
    let w = c.word(lpamng);
    let p = w + abm_work::POINTS + (i as u32).wrapping_mul(abm_grid_point::SIZE);
    let node_index = c.u16(p + abm_grid_point::NODE_INDEX);
    let e = w + abm_work::NODES + (node_index as u32) * abm_node::SIZE;
    let x = c.i16(e + abm_node::X) as f32;
    c.set_float(p + abm_grid_point::X, x);
    let y = c.i16(e + abm_node::Y) as f32;
    c.set_float(p + abm_grid_point::Y, y);
    c.set_int(p + abm_grid_point::Z, 0);
    c.set_float(p + abm_grid_point::W, 1.0);
    let radius = abmap_node_radius(c, node_index as i32);
    c.set_float(p + abm_grid_point::RADIUS, radius);
    p
}

pub fn abmap_load_cd_file(c: &mut Ctx, id: i32, buf: u32) {
    let vt = call::<u32>(c, F_GetCD, &[]);
    let f10 = c.word(vt + sys_vt::F10);
    call::<i16>(c, f10, &[0x25.into()]);
    let read_file = c.word(vt + sys_vt::READ_FILE);
    call::<i32>(
        c,
        read_file,
        &[(id.wrapping_add(8)).into(), buf.into(), 0u32.into(), 0u32.into()],
    );
    let f8 = c.word(vt + sys_vt::F8);
    call::<i32>(c, f8, &[0i32.into()]);
}

pub fn abmap_calc_bounds(c: &mut Ctx) {
    let w = c.word(lpamng);
    let mut n = c.i16(w + abm_work::MARKER_COUNT) as i32;
    c.set_float(w + abm_work::GRID_MAX_Y, 0.0);
    c.set_float(w + abm_work::GRID_MAX_X, 0.0);
    c.set_float(w + abm_work::GRID_MIN_Y, 0.0);
    c.set_float(w + abm_work::GRID_MIN_X, 0.0);
    let mut e = w + abm_work::MARKERS;
    while n > 0 {
        n -= 1;
        let size_index = c.u16(e + abm_marker::SIZE_INDEX) as u32;
        let pt = w + abm_work::MARKER_SIZES + size_index * 4;
        let hw = c.i16(pt) as i32 / 2;
        let hh = c.i16(pt + 2) as i32 / 2;
        let ex = c.i16(e + abm_marker::X) as i32;
        let ey = c.i16(e + abm_marker::Y) as i32;
        let x0 = (ex - hw) as f32;
        let y0 = (ey - hh) as f32;
        let x1 = (ex + hw) as f32;
        let y1 = (ey + hh) as f32;
        let gmin_x = c.float(w + abm_work::GRID_MIN_X);
        if flt(x0, gmin_x) {
            c.set_float(w + abm_work::GRID_MIN_X, x0);
        }
        let gmin_y = c.float(w + abm_work::GRID_MIN_Y);
        if flt(y0, gmin_y) {
            c.set_float(w + abm_work::GRID_MIN_Y, y0);
        }
        let gmax_x = c.float(w + abm_work::GRID_MAX_X);
        if flt(gmax_x, x1) {
            c.set_float(w + abm_work::GRID_MAX_X, x1);
        }
        let gmax_y = c.float(w + abm_work::GRID_MAX_Y);
        if flt(gmax_y, y1) {
            c.set_float(w + abm_work::GRID_MAX_Y, y1);
        }
        e += abm_marker::SIZE;
    }
    let v = c.float(w + abm_work::GRID_MIN_X);
    c.set_float(w + abm_work::LIMIT_MIN_X, v);
    let v = c.float(w + abm_work::GRID_MAX_X);
    c.set_float(w + abm_work::LIMIT_MAX_X, v);
    let v = c.float(w + abm_work::GRID_MIN_Y);
    c.set_float(w + abm_work::LIMIT_MIN_Y, v);
    let v = c.float(w + abm_work::GRID_MAX_Y);
    c.set_float(w + abm_work::LIMIT_MAX_Y, v);
}

pub fn set_sphe_cone_prim(c: &mut Ctx) {
    with_stack(c, 2, |c, other| {
        let mut i = 0i32;
        let mut e = c.word(lpamng) + abm_work::NODES;
        while i < c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32 {
            if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
                let mut j = 0i32;
                let mut p = 0u32;
                loop {
                    p = abmap_find_link(c, i as u16, p, other, 0, 0);
                    if p == 0 {
                        break;
                    }
                    if j >= ABM_MAX_LINKS {
                        call::<i32>(c, F_printf, &[g_AbmapMaxSpheConeErrFmt.into(), ABM_MAX_LINKS.into()]);
                    }
                    c.set_word(e + abm_node::LINKS + (j as u32).wrapping_mul(4), p);
                    j += 1;
                }
                while j < ABM_MAX_LINKS {
                    c.set_word(e + abm_node::LINKS + (j as u32).wrapping_mul(4), 0);
                    j += 1;
                }
            }
            e += abm_node::SIZE;
            i += 1;
        }
    });
}

pub fn abmap_copy_bytes(c: &mut Ctx, dst: u32, src: u32, n: i32) -> u32 {
    let mut d = dst;
    let mut s = src;
    let mut n = n;
    while n != 0 {
        n = n.wrapping_sub(1);
        let v = c.u8(s);
        c.set_u8(d, v);
        d = d.wrapping_add(1);
        s = s.wrapping_add(1);
    }
    s
}

pub fn load_abmap(c: &mut Ctx) {
    let map = MAP_ADDRESS;
    let mut src = map + abm_map_header::SIZE;
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    c.set_u8(map + abm_map_header::MAGIC, 0);
    let mode = (c.int(menu + save_menu::OPTIONS_FLAGS) >> 14) & 3;
    match mode {
        0 => abmap_load_cd_file(c, 1, map),
        1 => abmap_load_cd_file(c, 2, map),
        _ => abmap_load_cd_file(c, 3, map),
    }
    if c.u8(map + abm_map_header::MAGIC) == 0x31 {
        let w = c.word(lpamng);
        let marker_count = c.u16(map + abm_map_header::MARKER_COUNT);
        c.set_u16(w + abm_work::MARKER_COUNT, marker_count);
        let mut marker = w + abm_work::MARKERS;
        let mut remaining = c.i16(w + abm_work::MARKER_COUNT) as i32;
        let node_count = c.u16(map + abm_map_header::NODE_COUNT);
        c.set_u16(w + abm_work::NODE_COUNT, node_count);
        let link_count = c.u16(map + abm_map_header::LINK_COUNT);
        c.set_u16(w + abm_work::LINK_COUNT, link_count);
        while remaining > 0 {
            remaining -= 1;
            src = abmap_copy_bytes(c, marker, src, abm_marker::SIZE as i32);
            marker += abm_marker::SIZE;
        }
        // Only the first 12 bytes of each node and 8 of each link are on disk.
        let mut node = w + abm_work::NODES;
        let mut n = c.i16(w + abm_work::NODE_COUNT) as i32;
        while n > 0 {
            n -= 1;
            let mut rev = 0i32;
            if (n & 1) != 0 {
                rev |= 0x200;
            }
            if (n & 2) != 0 {
                rev |= 0x100;
            }
            if (n & 4) != 0 {
                rev |= 0x80;
            }
            if (n & 8) != 0 {
                rev |= 0x40;
            }
            if (n & 0x10) != 0 {
                rev |= 0x20;
            }
            if (n & 0x20) != 0 {
                rev |= 0x10;
            }
            if (n & 0x40) != 0 {
                rev |= 8;
            }
            if (n & 0x80) != 0 {
                rev |= 4;
            }
            if (n & 0x100) != 0 {
                rev |= 2;
            }
            if (n & 0x200) != 0 {
                rev |= 1;
            }
            src = abmap_copy_bytes(c, node, src, 0xC);
            c.set_u16(node + abm_node::REVERSED_INDEX, (rev << 6) as u16);
            call::<()>(c, F_abmap_set_node_cell, &[node.into()]);
            node += abm_node::SIZE;
        }
        let mut valid = 0i32;
        let mut link = w + abm_work::LINKS;
        let mut n = c.i16(w + abm_work::LINK_COUNT) as i32;
        while n > 0 {
            n -= 1;
            src = abmap_copy_bytes(c, link, src, 8);
            let na = c.u16(link + abm_link::NODE_A);
            let nb = c.u16(link + abm_link::NODE_B);
            let node_count = c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32;
            if na != nb && (na as i32) < node_count && (nb as i32) < node_count {
                valid += 1;
                call::<()>(c, F_abmap_set_link_cells, &[link.into()]);
                link += abm_link::SIZE;
            }
        }
        c.set_u16(w + abm_work::LINK_COUNT, valid as u16);
    }
    set_sphe_cone_prim(c);
    abmap_calc_bounds(c);
}

pub fn load_save_abmap(c: &mut Ctx) {
    let save = call::<u32>(c, F_MsGetSaveAbilityMap, &[]);
    let mut i = 0i32;
    while i < c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32 {
        let e = c.word(lpamng) + abm_work::NODES + (i as u32).wrapping_mul(abm_node::SIZE);
        if c.u16(e + abm_node::PARAMETER_ID) != 0xFFFF {
            let sn = save + (i as u32).wrapping_mul(save_sphere_node::SIZE);
            let content = c.u8(sn + save_sphere_node::CONTENT);
            if content == 0xFF {
                c.set_u16(e + abm_node::PARAMETER_ID, 0xFFFF);
            } else {
                c.set_u16(e + abm_node::PARAMETER_ID, content as u16);
            }
            let activated = c.u8(sn + save_sphere_node::ACTIVATED_BY);
            c.set_u8(e + abm_node::FLAGS, activated);
        }
        i += 1;
    }
    let mut j = 0i32;
    while j < c.i16(c.word(lpamng) + abm_work::LINK_COUNT) as i32 {
        let link = c.word(lpamng) + abm_work::LINKS + (j as u32).wrapping_mul(abm_link::SIZE);
        let t = c.u8(save + save_sphere_grid::LINK_TRAVERSED + j as u32);
        c.set_u8(link + abm_link::TRAVERSED_MASK, t);
        j += 1;
    }
    for k in 0..7u32 {
        let pos = c.u16(save + save_sphere_grid::POSITION + k * 2);
        let w = c.word(lpamng);
        c.set_u16(w + abm_work::POINTS + k * abm_grid_point::SIZE + abm_grid_point::NODE_INDEX, pos);
    }
    let tilt = c.u8(save + save_sphere_grid::TILT_PRESET);
    let w = c.word(lpamng);
    c.set_u8(w + abm_work::TILT_PRESET, tilt);
    let zoom = c.u8(save + save_sphere_grid::ZOOM_PRESET);
    let w = c.word(lpamng);
    c.set_u8(w + abm_work::ZOOM_PRESET, zoom);
    let angle = call::<f32>(c, F_abmap_get_tilt_angle, &[]);
    let w = c.word(lpamng);
    c.set_int(w + abm_work::ROTATION, ftoi(angle));
    let zoom_scale = call::<f32>(c, F_AbmapZoomScale, &[]);
    let w = c.word(lpamng);
    c.set_float(w + abm_work::SCALE + 4, zoom_scale);
    c.set_float(w + abm_work::SCALE, zoom_scale);
}

pub fn abmap_store_save(c: &mut Ctx) {
    let save = call::<u32>(c, F_MsGetSaveAbilityMap, &[]);
    let mut i = 0i32;
    while i < c.i16(c.word(lpamng) + abm_work::NODE_COUNT) as i32 {
        let e = c.word(lpamng) + abm_work::NODES + (i as u32).wrapping_mul(abm_node::SIZE);
        let sn = save + (i as u32).wrapping_mul(save_sphere_node::SIZE);
        let pid = c.u16(e + abm_node::PARAMETER_ID);
        c.set_u8(sn + save_sphere_node::CONTENT, pid as u8);
        let flags = c.u8(e + abm_node::FLAGS);
        c.set_u8(sn + save_sphere_node::ACTIVATED_BY, flags);
        i += 1;
    }
    let mut i = 0i32;
    while i < c.i16(c.word(lpamng) + abm_work::LINK_COUNT) as i32 {
        let link = c.word(lpamng) + abm_work::LINKS + (i as u32).wrapping_mul(abm_link::SIZE);
        let t = c.u8(link + abm_link::TRAVERSED_MASK);
        c.set_u8(save + save_sphere_grid::LINK_TRAVERSED + i as u32, t);
        i += 1;
    }
    for j in 0..7u32 {
        let w = c.word(lpamng);
        let idx = c.u16(w + abm_work::POINTS + j * abm_grid_point::SIZE + abm_grid_point::NODE_INDEX);
        c.set_u16(save + save_sphere_grid::POSITION + j * 2, idx);
    }
    let w = c.word(lpamng);
    let tilt = c.u8(w + abm_work::TILT_PRESET);
    c.set_u8(save + save_sphere_grid::TILT_PRESET, tilt);
    let w = c.word(lpamng);
    let zoom = c.u8(w + abm_work::ZOOM_PRESET);
    c.set_u8(save + save_sphere_grid::ZOOM_PRESET, zoom);
}

pub fn abmap_set_kind_sizes(c: &mut Ctx, oef: u32) {
    for i in 0..8u32 {
        let w = c.word(lpamng);
        let dst = w + abm_work::MARKER_SIZES + i * 4;
        let index = c.u8(g_AbmapKindSizeIndexTable + i) as i32;
        let src = call::<u32>(c, F_op_oef2_a_get, &[oef.into(), 2.into(), index.into()]);
        let width = c.u16(src + oef2_texture::WIDTH);
        c.set_u16(dst, width);
        let height = c.u16(src + oef2_texture::HEIGHT);
        c.set_u16(dst + 2, height);
    }
}

pub fn abmap_setup_kind_shapes(c: &mut Ctx) {
    let c16 = 0x10i32;
    for i in 0..0x82i32 {
        let w = c.word(lpamng);
        let dst = w + abm_work::ICONS + (i as u32).wrapping_mul(abm_node_icon::SIZE);
        let p = with_stack(c, 4, |c, out| {
            call::<u32>(c, F_abmap_get_node_param, &[i.into(), out.into()])
        });
        let icon = c.u8(p + abm_node_param::ICON) as u32;
        let primary = c.word(g_AbmapIconShapePrimaryTable + icon * 4);
        let off = c.i16(primary + shape_animation::FRAME_OFFSET) as i32;
        let tmp = primary.wrapping_add(off as u32);
        c.set_word(dst + abm_node_icon::ACTIVE, tmp);
        let tex = tmp;
        let secondary = c.word(g_AbmapIconShapeSecondaryTable + icon * 4);
        let off2 = c.i16(secondary + shape_animation::FRAME_OFFSET) as i32;
        let tmp2 = secondary.wrapping_add(off2 as u32);
        c.set_word(dst + abm_node_icon::INACTIVE, tmp2);
        let (width, height) = if tex != 0 {
            let v = tex + op_shape_packet::VERTICES;
            let v0 = c.i16(v) as i32;
            let v1 = c.i16(v + 2) as i32;
            let v6 = c.i16(v + 12) as i32;
            let v7 = c.i16(v + 14) as i32;
            ((v6 - v0) >> 4, (v7 - v1) >> 4)
        } else {
            (c16, c16)
        };
        c.set_u16(dst + abm_node_icon::WIDTH, width as u16);
        c.set_u16(dst + abm_node_icon::HEIGHT, height as u16);
        let wcmp = c.i16(dst + abm_node_icon::WIDTH) as i32;
        let w16 = c.u16(dst + abm_node_icon::WIDTH) as u32;
        let hdr = if wcmp < 0x18 {
            g_AbmapNodeHighlightShapeSmall
        } else if wcmp < 0x20 {
            g_AbmapNodeHighlightShapeMedium
        } else {
            g_AbmapNodeHighlightShapeLarge
        };
        let wshift = (w16 << 16) as i32;
        let off3 = c.i16(hdr + shape_animation::FRAME_OFFSET) as i32;
        let flags = c.u16(p + abm_node_param::FLAGS) as u32;
        let tmp3 = hdr.wrapping_add(off3 as u32);
        c.set_word(dst + abm_node_icon::HIGHLIGHT, tmp3);
        c.set_float(dst + abm_node_icon::SCALE, fmul((wshift >> 16) as f32, 0.000078125));
        if flags == 0 || (flags & 0x8000) != 0 {
            c.set_u16(dst + abm_node_icon::OFFSETS, 0x1000);
        } else {
            let w2 = (wshift >> 17) as u32;
            let rad = fadd((w2 as i32) as f32, 3.0);
            let mut ang = 0.0f32;
            let mut q = dst + abm_node_icon::OFFSETS;
            for _ in 0..7 {
                let idx = ftoi(ang);
                ang = fadd(ang, fdiv(65536.0, 7.0));
                let ix = ((idx as u16) >> 4) as u32;
                let sx = c.float(eff_sin_t + ix * 4);
                let xv = ftoi(fmul(sx, rad));
                c.set_u16(q + abm_offset::X, xv as u16);
                let iy = (((idx.wrapping_add(0x4000)) as u16) >> 4) as u32;
                let sy = c.float(eff_sin_t + iy * 4);
                let yv = ftoi(fmul(sy, rad)).wrapping_neg();
                c.set_u16(q + abm_offset::Y, yv as u16);
                q += abm_offset::SIZE;
            }
        }
    }
}

pub fn abmap_load_oef(c: &mut Ctx) {
    let menu = call::<u32>(c, F_MsGetSaveMenu, &[]);
    if call::<i32>(c, F_FFXGetLang, &[]) != 0 {
        let cd = if ((c.int(menu + save_menu::OPTIONS_FLAGS) >> 14) & 3) == 2 { 0xC } else { 0 };
        let buf = c.word(g_OpEffectPacketBufPtr);
        abmap_load_cd_file(c, cd, buf);
    } else if call::<i32>(c, F_FFXGetLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
        let cd = if ((c.int(menu + save_menu::OPTIONS_FLAGS) >> 14) & 3) == 2 { 0xC } else { 0 };
        let buf = c.word(g_OpEffectPacketBufPtr);
        abmap_load_cd_file(c, cd, buf);
    } else {
        let cd = if ((c.int(menu + save_menu::OPTIONS_FLAGS) >> 14) & 3) == 2 { 0xE } else { 0xD };
        let buf = c.word(g_OpEffectPacketBufPtr);
        abmap_load_cd_file(c, cd, buf);
    }
    let oef = c.word(g_OpEffectPacketBufPtr);
    c.set_word(g_AbmapOef, oef);
    let oef = c.word(g_AbmapOef);
    call::<()>(c, F_op_oef2_set2, &[oef.into()]);
    call::<i32>(c, F_op_oef2_tex_clut_cue_multi, &[oef.into(), 0u16.into(), 0x23u16.into(), 0x100i32.into()]);
    call::<()>(c, F_op_oef2_tex_clut_cue_trans, &[0x100i32.into()]);
    let oef = c.word(g_AbmapOef);
    call::<i32>(c, F_op_oef2_tex_clut_cue_multi, &[oef.into(), 0x24u16.into(), 1000u16.into(), 0x100i32.into()]);
    call::<()>(c, F_op_oef2_tex_clut_cue_trans, &[0x100i32.into()]);
    call::<()>(c, F_op_oef2_tex_clut_ovl_trans, &[0x100u32.into()]);
    call::<()>(c, F_op_oef2_tex_clut_ovl_clear, &[0x100u32.into()]);
    let oef = c.word(g_AbmapOef);
    abmap_set_kind_sizes(c, oef);
    abmap_setup_kind_shapes(c);
}

pub fn abmap_init_ppp(c: &mut Ctx) {
    c.set_int(g_AbmapRunning, 0);
    call::<()>(c, F_op_et_tex_load_triger, &[0i32.into()]);
    call::<()>(c, F_op_tex_vdisp_load_triger, &[0u8.into()]);
    if c.int(g_AbmapPppInitDone) == 0 {
        c.set_int(g_AbmapPppInitDone, 1);
        call::<()>(c, F__pppInitData, &[g_AbmapPppHeapCfg.into(), g_AbmapPppProps.into()]);
    }
}

pub fn ei_abm_term(c: &mut Ctx) {
    call::<()>(c, F_op_et_tex_load_triger, &[1i32.into()]);
    call::<()>(c, F_op_tex_vdisp_load_triger, &[1u8.into()]);
}

game! {
    F_abmap_find_link => abmap_find_link(u16, u32, u32, u8, u8) -> u32;
    F_abmap_mask_link_flags => abmap_mask_link_flags(u8);
    F_abmap_set_link_flags => abmap_set_link_flags(u8);
    F_AbmapFlagConnectedLinks => abmap_flag_connected_links(u8);
    F_AbmapMaskNodeFlags => abmap_mask_node_flags(u8);
    F_abmap_set_node_flags => abmap_set_node_flags(u8);
    F_abmap_select_nodes_by_cost => abmap_select_nodes_by_cost(i32, u8);
    F_abmap_set_node_costs => abmap_set_node_costs(u16);
    F_AbmapCalcMoveCost => abmap_calc_move_cost(u16, u16) -> i32;
    F_AbmapCalcMoveCosts => abmap_calc_move_costs(u16, u16, i32);
    F_AbmapFindNextConnectingNode => abmap_find_next_connecting_node(u16, u16, u32) -> u16;
    F_abmap_store_save_and_para => abmap_store_save_and_para();
    F_AbmapTryUseItem => abmap_try_use_item(i32, i32, i32);
    F_eiAbmParaGet => ei_abm_para_get(i32);
    F_abmap_update_all_para => abmap_update_all_para();
    F_AbmapGetNodePosRadius => abmap_get_node_pos_radius(u16, u32) -> f32;
    F_abmap_calc_one_link_points => abmap_calc_one_link_points(u32) -> u32;
    F_AbmapCalcLinkPoints => abmap_calc_link_points();
    F_abmap_reset_link_points => abmap_reset_link_points();
    F_abmap_get_icon_radius => abmap_get_icon_radius(i32) -> f32;
    F_AbmapNodeRadius => abmap_node_radius(i32) -> f32;
    F_AbmapInitPlyTag => abmap_init_ply_tag(i32, i32, f32, i32, i32, i32) -> u32;
    F_AbmapSetupPlyTag => abmap_setup_ply_tag(u32);
    F_AbmapPositionPlyTag => abmap_position_ply_tag(i32) -> u32;
    F_AbmapRangesOverlap => abmap_ranges_overlap(f32, f32, f32, f32) -> i32;
    F_AbmapRectsOverlap => abmap_rects_overlap(u32, u32) -> i32;
    F_AbmapSpreadPlyTags => abmap_spread_ply_tags();
    F_AbmapSetChrMarker => abmap_set_chr_marker(i32) -> u32;
    F_abmap_load_cd_file => abmap_load_cd_file(i32, u32);
    F_AbmapCalcBounds => abmap_calc_bounds();
    F_setSpheConePrim => set_sphe_cone_prim();
    F_abmap_copy_bytes => abmap_copy_bytes(u32, u32, i32) -> u32;
    F_LoadAbmap => load_abmap();
    F_LoadSaveAbmap => load_save_abmap();
    F_AbmapStoreSave => abmap_store_save();
    F_AbmapSetKindSizes => abmap_set_kind_sizes(u32);
    F_AbmapSetupKindShapes => abmap_setup_kind_shapes();
    F_AbmapLoadOef => abmap_load_oef();
    F_abmap_init_ppp => abmap_init_ppp();
    F_eiAbmTerm => ei_abm_term();
}
