//! Menu scene engine: scene banks, scene records, track playback, UI primitive interpolation and lookups by name.
use crate::prelude::*;

const UI_PRIM_KIND: u16 = 0x7ff;
const UI_PRIM_EASE: u16 = 0x7000;
const UI_PRIM_SCREEN: u16 = 0x8000;
const PI: f32 = 3.14159265358979323846;

/// MenuSceneBank: the header of a scene bank.
mod bank {
    pub const PARAMETER_BUCKETS: u32 = 0x00;
    pub const SCENE_BUCKETS: u32 = 0x40;
    pub const COMMAND_TABLE: u32 = 0x80;
    pub const LAYERS: u32 = 0x90;
}

/// MenuScene: one scene record.
mod scene {
    pub const NAME_OFFSET: u32 = 0x00;
    pub const GROUP_AND_FLAGS: u32 = 0x04;
    pub const X: u32 = 0x08;
    pub const Y: u32 = 0x0a;
    pub const SIZE: u32 = 0x0c;
}

/// MenuTrackGroup: a count followed by its tracks.
mod group {
    pub const COUNT: u32 = 0x00;
    pub const TRACKS: u32 = 0x04;
}

/// MenuTrack: the playback state of one track.
mod track {
    pub const ID_AND_FLAGS: u32 = 0x00;
    pub const REMAINING_FRAMES: u32 = 0x04;
    pub const DURATION: u32 = 0x06;
    pub const POSITION: u32 = 0x08;
    pub const PREVIOUS_POSITION: u32 = 0x0a;
    pub const WAIT_TRACK: u32 = 0x0c;
    pub const LOOP_START: u32 = 0x0e;
    pub const LOOP_COUNT: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
}

/// UiPrim: one drawing primitive.
mod prim {
    pub const FLAGS: u32 = 0x00;
    pub const COL0: u32 = 0x04;
    pub const COL1: u32 = 0x08;
    pub const X: u32 = 0x0c;
    pub const Y: u32 = 0x0e;
    pub const X2: u32 = 0x10;
    pub const Y2: u32 = 0x12;
    pub const LAYOUT: u32 = 0x14;
    pub const P16: u32 = 0x16;
    pub const P18: u32 = 0x18;
    pub const ANIM: u32 = 0x1c;
    pub const P1E: u32 = 0x1e;
    pub const SIZE: u32 = 0x20;
}

/// MenuParameter: a name and its values.
mod param {
    pub const NAME_AND_COUNT: u32 = 0x00;
    pub const VALUES: u32 = 0x04;
}

/// UI_LERP: interpolation between v (a) and w (b).
fn lerp(v: i32, w: i32, t: f32) -> i32 {
    if w == v {
        v
    } else {
        ftoi(fadd(fmul(w as f32, fsub(1.0, t)), fmul(v as f32, t)))
    }
}

/// Interpolation of the four channels of a packed colour.
fn lerp_color(a0: u32, b0: u32, t: f32) -> u32 {
    let r = lerp((a0 & 0xff) as i32, (b0 & 0xff) as i32, t);
    let g = lerp(((a0 >> 8) & 0xff) as i32, ((b0 >> 8) & 0xff) as i32, t);
    let bl = lerp(((a0 >> 16) & 0xff) as i32, ((b0 >> 16) & 0xff) as i32, t);
    let al = lerp((a0 >> 24) as i32, (b0 >> 24) as i32, t);
    (r as u32) | ((g as u32) << 8) | ((bl as u32) << 16) | ((al as u32) << 24)
}

/// Hash of a C string: XOR of its bytes.
fn name_hash(c: &Ctx, name: u32) -> u32 {
    let mut h: u32 = 0;
    let mut p = name;
    loop {
        let ch = c.u8(p);
        p = p.wrapping_add(1);
        if ch == 0 {
            break;
        }
        h ^= ch as u32;
    }
    h
}

fn fill_prim(c: &mut Ctx, s: u32, col0: u32, col1: u32, x: i32, y: i32, x2: i32, y2: i32) {
    c.set_word(s + prim::COL0, col0);
    c.set_word(s + prim::COL1, col1);
    c.set_u16(s + prim::X, x as u16);
    c.set_u16(s + prim::Y, y as u16);
    c.set_u16(s + prim::X2, x2 as u16);
    c.set_u16(s + prim::Y2, y2 as u16);
}

pub fn tk_menu_get_scene_data_adrs(c: &mut Ctx, a: i32) -> u32 {
    c.word(g_TkMenuSceneBankTable.wrapping_add((a as u32).wrapping_mul(4)))
}

pub fn tk_menu_set_scene_data_adrs(c: &mut Ctx, i: i32, e: u32) {
    c.set_word(g_TkMenuSceneBankTable.wrapping_add((i as u32).wrapping_mul(4)), e);
}

pub fn tk_menu_get_scene_record(c: &mut Ctx, a: i32, idx: i32) -> u32 {
    if idx != 0 {
        let base = tk_menu_get_scene_data_adrs(c, a);
        if base != 0 {
            return base.wrapping_add(idx as u32);
        }
    }
    0
}

pub fn menu_scene_reset_group(c: &mut Ctx, a: i32, idx: i32, start: i32) -> u32 {
    let e = tk_menu_get_scene_record(c, a, idx);
    if e != 0 {
        let gf = c.word(e + scene::GROUP_AND_FLAGS) & 0x3fff_ffff;
        c.set_word(e + scene::GROUP_AND_FLAGS, gf);
        let grp = tk_menu_get_scene_data_adrs(c, a).wrapping_add(gf);
        let mut n = c.int(grp + group::COUNT);
        let mut an = grp + group::TRACKS;
        while n > 0 {
            if start == 0 {
                let v = c.word(an) & 0x3fff_ffff;
                c.set_word(an, v);
            } else {
                let v = c.word(an) | 0x8000_0000;
                c.set_word(an, v);
            }
            c.set_u16(an + track::POSITION, 0);
            c.set_u16(an + track::PREVIOUS_POSITION, 0);
            c.set_u16(an + track::WAIT_TRACK, (-1i16) as u16);
            c.set_u16(an + track::REMAINING_FRAMES, 0);
            c.set_u16(an + track::LOOP_START, 0);
            c.set_u16(an + track::LOOP_COUNT, 0);
            n = n.wrapping_sub(1);
            an = an.wrapping_add(track::SIZE);
        }
    }
    e
}

pub fn tk_menu_start_scene(c: &mut Ctx, a: i32, idx: i32) {
    let e = menu_scene_reset_group(c, a, idx, 1);
    if e != 0 {
        let v = c.word(e + scene::GROUP_AND_FLAGS) | 0xc000_0000;
        c.set_word(e + scene::GROUP_AND_FLAGS, v);
    }
}

pub fn tk_menu_stop_scene(c: &mut Ctx, a: i32, idx: i32) {
    let e = menu_scene_reset_group(c, a, idx, 0);
    if e != 0 {
        let v = c.word(e + scene::GROUP_AND_FLAGS) & 0x3fff_ffff;
        c.set_word(e + scene::GROUP_AND_FLAGS, v);
    }
}

pub fn tk_menu_is_start_scene(c: &mut Ctx, a: i32, idx: i32) -> u32 {
    let e = tk_menu_get_scene_record(c, a, idx);
    if e != 0 && (c.word(e + scene::GROUP_AND_FLAGS) & 0x8000_0000) != 0 {
        return e;
    }
    0
}

pub fn tk_menu_is_term_scene(c: &mut Ctx, a: i32, idx: i32) -> u32 {
    let e = tk_menu_get_scene_record(c, a, idx);
    if e != 0 && (c.word(e + scene::GROUP_AND_FLAGS) & 0x4000_0000) == 0 {
        return e;
    }
    0
}

pub fn menu_scene_key_lerp(c: &mut Ctx, flags: u16, a: u32, b: u32, t: f32) {
    let kind = (flags & UI_PRIM_KIND) as i32;
    match kind {
        0 | 1 | 2 | 3 | 8 | 9 => return,
        _ => {}
    }
    let (col0, col1) = if a == b {
        (c.word(a + prim::COL0), c.word(a + prim::COL1))
    } else {
        (
            lerp_color(c.word(a + prim::COL0), c.word(b + prim::COL0), t),
            lerp_color(c.word(a + prim::COL1), c.word(b + prim::COL1), t),
        )
    };
    let x0 = lerp(c.i16(a + prim::X) as i32, c.i16(b + prim::X) as i32, t);
    let y0 = lerp(c.i16(a + prim::Y) as i32, c.i16(b + prim::Y) as i32, t);
    let (x, y) = if flags & UI_PRIM_SCREEN != 0 {
        (
            x0.wrapping_add(c.int(g_TkMenuSceneOffsetX)),
            y0.wrapping_add(c.int(g_TkMenuSceneOffsetY)),
        )
    } else {
        (x0, y0)
    };
    // Each kind has its own primitive in the original's 0xb0-byte frame; its unset fields keep what was there.
    match kind {
        4 => {
            let x2 = lerp(c.i16(a + prim::X2) as i32, c.i16(b + prim::X2) as i32, t);
            let y2 = lerp(c.i16(a + prim::Y2) as i32, c.i16(b + prim::Y2) as i32, t);
            with_stack(c, 0xa0, |c, frame| {
                let s = frame;
                fill_prim(c, s, col0, col1, x, y, x2, y2);
                call::<()>(c, F_TOSeqDrawRect, &[s.into()]);
            });
        }
        5 => {
            let mut x2 = lerp(c.i16(a + prim::X2) as i32, c.i16(b + prim::X2) as i32, t);
            let mut y2 = lerp(c.i16(a + prim::Y2) as i32, c.i16(b + prim::Y2) as i32, t);
            if flags & UI_PRIM_SCREEN != 0 {
                x2 = x2.wrapping_add(c.int(g_TkMenuSceneOffsetX));
                y2 = y2.wrapping_add(c.int(g_TkMenuSceneOffsetY));
            }
            with_stack(c, 0xa0, |c, frame| {
                let s = frame + 0x20;
                fill_prim(c, s, col0, col1, x, y, x2, y2);
                call::<()>(c, F_TOMkpUiPrimLine, &[s.into()]);
            });
        }
        6 => {
            let a14 = c.u16(a + prim::LAYOUT) as i32;
            let b14 = c.u16(b + prim::LAYOUT) as i32;
            let p14 = lerp(a14, b14, t);
            let x2 = lerp(c.i16(a + prim::X2) as i32, c.i16(b + prim::X2) as i32, t);
            let y2 = lerp(c.i16(a + prim::Y2) as i32, c.i16(b + prim::Y2) as i32, t);
            with_stack(c, 0xa0, |c, frame| {
                let s = frame + 0x40;
                fill_prim(c, s, col0, col1, x, y, x2, y2);
                c.set_u16(s + prim::LAYOUT, p14 as u16);
                call::<()>(c, F_TOMakePktSeqPrimLayout, &[s.into()]);
            });
        }
        7 => {
            let x2 = lerp(c.i16(a + prim::X2) as i32, c.i16(b + prim::X2) as i32, t);
            let y2 = lerp(c.i16(a + prim::Y2) as i32, c.i16(b + prim::Y2) as i32, t);
            let p14 = lerp(c.i16(a + prim::LAYOUT) as i32, c.i16(b + prim::LAYOUT) as i32, t);
            with_stack(c, 0xa0, |c, frame| {
                let s = frame + 0x60;
                fill_prim(c, s, col0, col1, x, y, x2, y2);
                c.set_u16(s + prim::LAYOUT, p14 as u16);
                call::<()>(c, F_TOMakePktSeqPrimMes, &[s.into()]);
            });
        }
        10 => {
            let p14 = lerp(c.i16(a + prim::LAYOUT) as i32, c.i16(b + prim::LAYOUT) as i32, t);
            let p16 = lerp(c.i16(a + prim::P16) as i32, c.i16(b + prim::P16) as i32, t);
            let p18 = lerp(c.i16(a + prim::P18) as i32, c.i16(b + prim::P18) as i32, t);
            let x2 = lerp(c.i16(a + prim::X2) as i32, c.i16(b + prim::X2) as i32, t);
            let y2 = lerp(c.i16(a + prim::Y2) as i32, c.i16(b + prim::Y2) as i32, t);
            let p1c = lerp(c.i16(a + prim::ANIM) as i32, c.i16(b + prim::ANIM) as i32, t);
            let p1e = lerp(c.i16(a + prim::P1E) as i32, c.i16(b + prim::P1E) as i32, t);
            with_stack(c, 0xa0, |c, frame| {
                let s = frame + 0x80;
                fill_prim(c, s, col0, col1, x, y, x2, y2);
                c.set_u16(s + prim::LAYOUT, p14 as u16);
                c.set_u16(s + prim::P16, p16 as u16);
                c.set_u16(s + prim::P18, p18 as u16);
                c.set_u16(s + prim::ANIM, p1c as u16);
                c.set_u16(s + prim::P1E, p1e as u16);
                call::<()>(c, F_TOMakePktSeqPrimFunc, &[s.into()]);
            });
        }
        _ => {}
    }
}

pub fn menu_scene_key_ease(c: &mut Ctx, mode: u16, elapsed: i32, duration: i32) -> f32 {
    let mut t = fdiv(elapsed as f32, duration as f32);
    if duration != 0 {
        match mode & UI_PRIM_EASE {
            0x1000 => {}
            0x2000 => {
                t = fsub(1.0, t);
                t = fmul(t, t);
                t = fsub(1.0, t);
            }
            0x3000 => {
                t = fmul(t, t);
            }
            0x4000 => {
                t = fsub(1.0, t);
                t = fmul(t, PI);
                if flt(PI, t) {
                    t = PI;
                }
                if flt(t, 0.0) {
                    t = 0.0;
                }
                let cs: f32 = call(c, F_cosf, &[t.into()]);
                t = fadd(cs, 1.0);
                t = fmul(t, 0.5);
            }
            _ => {}
        }
    } else {
        t = 1.0;
    }
    t
}

pub fn menu_scene_key_pick(c: &mut Ctx, code: u32, an: u32, t: i32, dur: i32) {
    let cur = code.wrapping_add(c.u16(an + track::POSITION) as u32 * 2);
    let prev = code.wrapping_add(c.u16(an + track::PREVIOUS_POSITION) as u32 * 2);
    let fc = c.u16(cur);
    let fp = c.u16(prev);

    if c.i16(an + track::DURATION) < 0 {
        menu_scene_key_lerp(c, fp, prev, prev, 0.0);
        return;
    }
    if t == 0 {
        menu_scene_key_lerp(c, fc, cur, cur, 0.0);
        return;
    }
    if t == dur {
        menu_scene_key_lerp(c, fp, prev, prev, 0.0);
        return;
    }
    let f = menu_scene_key_ease(c, fp, t, dur);
    if (fc & UI_PRIM_KIND) == (fp & UI_PRIM_KIND) {
        menu_scene_key_lerp(c, fc, prev, cur, f);
        return;
    }
    if fle(0.5, f) {
        menu_scene_key_lerp(c, fp, prev, prev, 0.0);
        return;
    }
    menu_scene_key_lerp(c, fc, cur, cur, 0.0);
}

pub fn menu_scene_track_advance(c: &mut Ctx, pc: u32, a: u32, op: i32, flag: i32) -> u32 {
    let st = c.u8(g_TkMenuSceneOpLengthTable.wrapping_add(op as u32)) as u32;
    let r = pc.wrapping_add(st * 2);
    if flag != 0 {
        let p = c.u16(a + track::POSITION);
        c.set_u16(a + track::PREVIOUS_POSITION, p);
    }
    let p = c.u16(a + track::POSITION).wrapping_add(st as u16);
    c.set_u16(a + track::POSITION, p);
    r
}

pub fn menu_scene_track_jump(c: &mut Ctx, _pc: u32, a: u32, root: u32, pos: i32, ofs: u32, flag: i32) -> u32 {
    if flag != 0 {
        let p = c.u16(a + track::POSITION);
        c.set_u16(a + track::PREVIOUS_POSITION, p);
    }
    c.set_u16(a + track::POSITION, pos as u16);
    let idx = c.int(a + track::ID_AND_FLAGS);
    let base = root.wrapping_add(c.word(ofs.wrapping_add((idx as u32).wrapping_mul(4))));
    base.wrapping_add((pos as u32).wrapping_mul(2))
}

pub fn menu_scene_track_step(c: &mut Ctx, root: u32, grp: u32, an: u32, ofs: u32) -> i32 {
    let mut ret = 1;
    let mut looping = true;
    let id = c.int(an + track::ID_AND_FLAGS);
    let code = root.wrapping_add(c.word(ofs.wrapping_add((id as u32).wrapping_mul(4))));
    let mut pc = code.wrapping_add(c.u16(an + track::POSITION) as u32 * 2);

    if c.u16(an + track::REMAINING_FRAMES) != 0 {
        let rem = c.u16(an + track::REMAINING_FRAMES).wrapping_sub(1);
        c.set_u16(an + track::REMAINING_FRAMES, rem);
        let dur = c.i16(an + track::DURATION) as i32;
        menu_scene_key_pick(c, code, an, rem as i32, dur);
    } else {
        while looping {
            let op = c.u16(pc);
            let kind = (op & 0x7ff) as i32;
            match kind {
                2 => {
                    c.set_u16(an + track::DURATION, (-1i16) as u16);
                    c.set_u16(an + track::REMAINING_FRAMES, 0);
                    if c.i16(an + track::WAIT_TRACK) < 0 {
                        let n = c.word(grp + group::COUNT);
                        let mut e = grp + group::TRACKS;
                        let want = c.u16(pc + 2) as i32;
                        let mut i: u32 = 0;
                        while i < n {
                            if want == (c.int(e) & 0x3fff_ffff) {
                                c.set_u16(an + track::WAIT_TRACK, i as u16);
                                break;
                            }
                            i += 1;
                            e = e.wrapping_add(track::SIZE);
                        }
                    }
                    let wt = c.i16(an + track::WAIT_TRACK) as i32;
                    if wt >= 0 && c.int(grp.wrapping_add(group::TRACKS).wrapping_add((wt as u32).wrapping_mul(track::SIZE))) < 0 {
                        looping = false;
                    } else {
                        c.set_u16(an + track::DURATION, 0);
                        c.set_u16(an + track::WAIT_TRACK, (-1i16) as u16);
                        pc = menu_scene_track_advance(c, pc, an, kind, 0);
                    }
                }
                3 => {
                    let dur = c.u16(pc + 2);
                    c.set_u16(an + track::DURATION, (-1i16) as u16);
                    c.set_u16(an + track::REMAINING_FRAMES, dur);
                    if dur != 0 {
                        c.set_u16(an + track::REMAINING_FRAMES, dur - 1);
                        looping = false;
                    }
                    pc = menu_scene_track_advance(c, pc, an, kind, 1);
                }
                4 | 5 | 6 | 7 | 10 => {
                    let dur = c.u16(pc + 2);
                    pc = menu_scene_track_advance(c, pc, an, kind, 1);
                    c.set_u16(an + track::REMAINING_FRAMES, dur);
                    c.set_u16(an + track::DURATION, dur);
                    if dur != 0 {
                        c.set_u16(an + track::REMAINING_FRAMES, dur - 1);
                        looping = false;
                    }
                }
                8 => {
                    if (op & 0x800) != 0 {
                        c.set_u16(an + track::LOOP_COUNT, 1);
                    } else if c.i16(an + track::LOOP_COUNT) <= 0 {
                        let v = c.u16(pc + 2);
                        c.set_u16(an + track::LOOP_COUNT, v);
                    } else {
                        let v = c.i16(an + track::LOOP_COUNT).wrapping_sub(1);
                        c.set_u16(an + track::LOOP_COUNT, v as u16);
                    }
                    if c.i16(an + track::LOOP_COUNT) > 0 {
                        let ls = c.u16(an + track::LOOP_START) as i32;
                        pc = menu_scene_track_jump(c, pc, an, root, ls, ofs, 0);
                    } else {
                        pc = menu_scene_track_advance(c, pc, an, kind, 0);
                        c.set_u16(an + track::LOOP_COUNT, 0);
                    }
                }
                9 => {
                    pc = menu_scene_track_advance(c, pc, an, kind, 0);
                    let p = c.u16(an + track::POSITION);
                    c.set_u16(an + track::LOOP_START, p);
                }
                1 => {
                    pc = menu_scene_track_advance(c, pc, an, kind, 1);
                }
                0 => {
                    let v = c.word(an + track::ID_AND_FLAGS) & 0x3fff_ffff;
                    c.set_word(an + track::ID_AND_FLAGS, v);
                    c.set_u16(an + track::DURATION, (-1i16) as u16);
                    c.set_u16(an + track::REMAINING_FRAMES, 0);
                    ret = 0;
                    looping = false;
                }
                _ => {}
            }
        }
        let rem = c.u16(an + track::REMAINING_FRAMES) as i32;
        let dur = c.i16(an + track::DURATION) as i32;
        menu_scene_key_pick(c, code, an, rem, dur);
    }
    ret
}

pub fn tk_menu_exec_scene(c: &mut Ctx, a: i32, idx: i32) -> i32 {
    let e = tk_menu_is_start_scene(c, a, idx);
    if e == 0 {
        return 0;
    }
    let mut res: i32 = 0;
    let ox = c.i16(e + scene::X) as i32;
    c.set_int(g_TkMenuSceneOffsetX, ox);
    let oy = c.i16(e + scene::Y) as i32;
    c.set_int(g_TkMenuSceneOffsetY, oy);
    let root = tk_menu_get_scene_data_adrs(c, a);
    let command_table = c.int(root + bank::COMMAND_TABLE);
    let ofs = root.wrapping_add(command_table as u32);
    let grp = root.wrapping_add(c.word(e + scene::GROUP_AND_FLAGS) & 0x3fff_ffff);
    let mut n = c.int(grp + group::COUNT);
    let mut an = grp + group::TRACKS;
    while n > 0 {
        res |= menu_scene_track_step(c, root, grp, an, ofs);
        n = n.wrapping_sub(1);
        an = an.wrapping_add(track::SIZE);
    }
    if res == 0 {
        let v = c.word(e + scene::GROUP_AND_FLAGS) & 0xbfff_ffff;
        c.set_word(e + scene::GROUP_AND_FLAGS, v);
    }
    res
}

pub fn tk_menu_exec_layer(c: &mut Ctx, a: i32, g: i32) {
    let g = if g < 0 { 0 } else if g < 16 { g } else { 15 };
    let root = tk_menu_get_scene_data_adrs(c, a);
    if root == 0 || c.int(root + bank::LAYERS + (g as u32) * 4) == 0 {
        return;
    }
    let mut p = root.wrapping_add(c.word(root + bank::LAYERS + (g as u32) * 4));
    let mut n = c.int(p);
    p = p.wrapping_add(4);
    while n != 0 {
        let idx = c.int(p);
        p = p.wrapping_add(4);
        tk_menu_exec_scene(c, a, idx);
        n = n.wrapping_sub(1);
    }
}

pub fn to_menu_exec_layer_handle(c: &mut Ctx, a: i32, g: i32, idx: i32) {
    let g = if g < 0 { 0 } else if g < 16 { g } else { 15 };
    let root = tk_menu_get_scene_data_adrs(c, a);
    if root == 0 || c.int(root + bank::LAYERS + (g as u32) * 4) == 0 {
        return;
    }
    let mut p = root.wrapping_add(c.word(root + bank::LAYERS + (g as u32) * 4));
    let mut n = c.int(p);
    p = p.wrapping_add(4);
    while n != 0 {
        let v = c.int(p);
        p = p.wrapping_add(4);
        if idx == v {
            tk_menu_exec_scene(c, a, idx);
        }
        n = n.wrapping_sub(1);
    }
}

pub fn tk_menu_get_scene_offset_x(c: &mut Ctx, a: i32, idx: i32) -> i32 {
    if idx == 0 {
        return 0;
    }
    let base = tk_menu_get_scene_data_adrs(c, a);
    if base == 0 {
        return 0;
    }
    let e = base.wrapping_add(idx as u32);
    c.i16(e + scene::X) as i32
}

pub fn tk_menu_get_scene_offset_y(c: &mut Ctx, a: i32, idx: i32) -> i32 {
    if idx == 0 {
        return 0;
    }
    let base = tk_menu_get_scene_data_adrs(c, a);
    if base == 0 {
        return 0;
    }
    let e = base.wrapping_add(idx as u32);
    c.i16(e + scene::Y) as i32
}

pub fn tk_menu_set_scene_offset(c: &mut Ctx, a: i32, idx: i32, v0: i32, v1: i32) {
    if idx != 0 {
        let base = tk_menu_get_scene_data_adrs(c, a);
        if base != 0 {
            let e = base.wrapping_add(idx as u32);
            c.set_u16(e + scene::X, v0 as u16);
            c.set_u16(e + scene::Y, v1 as u16);
        }
    }
}

pub fn tk_menu_get_scene_handle(c: &mut Ctx, a: i32, name: u32) -> i32 {
    let a = if a < 0 { 0 } else if a < 8 { a } else { 7 };
    let root = tk_menu_get_scene_data_adrs(c, a);
    if root == 0 {
        return 0;
    }
    let h = name_hash(c, name);
    let mut p = c.word(root + bank::SCENE_BUCKETS + (h & 0xf) * 4);
    if p != 0 {
        p = p.wrapping_add(root);
        let mut n = c.int(p);
        p = p.wrapping_add(4);
        while n != 0 {
            let name_off = c.word(p + scene::NAME_OFFSET);
            let r = call::<i32>(c, F_strcmp, &[root.wrapping_add(name_off).into(), name.into()]);
            if r == 0 {
                return p.wrapping_sub(root) as i32;
            }
            n = n.wrapping_sub(1);
            p = p.wrapping_add(scene::SIZE);
        }
    }
    0
}

pub fn tk_menu_get_param(c: &mut Ctx, a: i32, idx: i32) -> u32 {
    if idx < 0 {
        return 0;
    }
    let base = tk_menu_get_scene_data_adrs(c, a);
    if base == 0 {
        return 0;
    }
    let e = base.wrapping_add(idx as u32);
    c.word(e + scene::GROUP_AND_FLAGS)
}

pub fn tk_menu_get_param_offset(c: &mut Ctx, a: i32, idx: i32, i: i32) -> i32 {
    if idx < 0 {
        return 0;
    }
    let base = tk_menu_get_scene_data_adrs(c, a);
    if base == 0 {
        0
    } else {
        let p = base.wrapping_add(idx as u32);
        c.int(p.wrapping_add(param::VALUES).wrapping_add((i as u32).wrapping_mul(4)))
    }
}

pub fn tk_menu_get_param_handle(c: &mut Ctx, a: i32, name: u32) -> i32 {
    let a = if a < 0 { 0 } else if a < 8 { a } else { 7 };
    let root = tk_menu_get_scene_data_adrs(c, a);
    if root == 0 {
        return 0;
    }
    let h = name_hash(c, name);
    let mut p = c.word(root + bank::PARAMETER_BUCKETS + (h & 0xf) * 4);
    if p != 0 {
        p = p.wrapping_add(root);
        let mut n = c.int(p);
        p = p.wrapping_add(4);
        while n != 0 {
            let w = c.word(p + param::NAME_AND_COUNT);
            let r = call::<i32>(c, F_strcmp, &[root.wrapping_add(w & 0xff_ffff).into(), name.into()]);
            if r == 0 {
                return p.wrapping_sub(root) as i32;
            }
            let step = (w >> 24) + 1;
            p = p.wrapping_add(step.wrapping_mul(4));
            n = n.wrapping_sub(1);
        }
    }
    0
}

pub fn tk_menu_init_seq(c: &mut Ctx) {
    for i in 0..8 {
        tk_menu_set_scene_data_adrs(c, i, 0);
    }
}

game! {
    F_TkMenuGetSceneDataAdrs => tk_menu_get_scene_data_adrs(i32) -> u32;
    F_TkMenuSetSceneDataAdrs => tk_menu_set_scene_data_adrs(i32, u32);
    F_TkMenuGetSceneRecord => tk_menu_get_scene_record(i32, i32) -> u32;
    F_MenuScene_ResetGroup => menu_scene_reset_group(i32, i32, i32) -> u32;
    F_TkMenuStartScene => tk_menu_start_scene(i32, i32);
    F_TkMenuStopScene => tk_menu_stop_scene(i32, i32);
    F_TkMenuIsStartScene => tk_menu_is_start_scene(i32, i32) -> u32;
    F_TkMenuIsTermScene => tk_menu_is_term_scene(i32, i32) -> u32;
    F_MenuScene_KeyLerp => menu_scene_key_lerp(u16, u32, u32, f32);
    F_MenuScene_KeyEase => menu_scene_key_ease(u16, i32, i32) -> f32;
    F_MenuScene_KeyPick => menu_scene_key_pick(u32, u32, i32, i32);
    F_MenuScene_TrackAdvance => menu_scene_track_advance(u32, u32, i32, i32) -> u32;
    F_MenuScene_TrackJump => menu_scene_track_jump(u32, u32, u32, i32, u32, i32) -> u32;
    F_MenuScene_TrackStep => menu_scene_track_step(u32, u32, u32, u32) -> i32;
    F_TkMenuExecScene => tk_menu_exec_scene(i32, i32) -> i32;
    F_TkMenuExecLayer => tk_menu_exec_layer(i32, i32);
    F_TOMenuExecLayerHandle => to_menu_exec_layer_handle(i32, i32, i32);
    F_TkMenuGetSceneOffsetX => tk_menu_get_scene_offset_x(i32, i32) -> i32;
    F_TkMenuGetSceneOffsetY => tk_menu_get_scene_offset_y(i32, i32) -> i32;
    F_TkMenuSetSceneOffset => tk_menu_set_scene_offset(i32, i32, i32, i32);
    F_TkMenuGetSceneHandle => tk_menu_get_scene_handle(i32, u32) -> i32;
    F_TkMenuGetParam => tk_menu_get_param(i32, i32) -> u32;
    F_TkMenuGetParamOffset => tk_menu_get_param_offset(i32, i32, i32) -> i32;
    F_TkMenuGetParamHandle => tk_menu_get_param_handle(i32, u32) -> i32;
    F_TkMenuInitSeq => tk_menu_init_seq();
}
