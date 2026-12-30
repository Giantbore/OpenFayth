//! Menu helpers: semicircle table, curved and straight box drawing (GS packets), and menu flag accessors.
use crate::prelude::*;

/// Fields of `TkBoxParam`.
mod box_param {
    pub const C0: u32 = 0x00;
    pub const C1: u32 = 0x04;
    pub const C2: u32 = 0x08;
    pub const C3: u32 = 0x0c;
    pub const X: u32 = 0x10;
    pub const Y: u32 = 0x14;
    pub const W: u32 = 0x18;
    pub const H: u32 = 0x1c;
    pub const ARR: u32 = 0x20;
}

/// Writes one 64-bit word at `*q` and advances the pointer.
fn push(c: &mut Ctx, q: &mut u32, v: u64) {
    c.set_long(*q, v);
    *q = q.wrapping_add(8);
}

/// Packs x (sign-extended) and y (shifted by 16) into one 64-bit word.
fn xy(x: i32, y: i32) -> u64 {
    ((x as i64) | ((y as i64) << 16)) as u64
}

pub fn math_semicircle_table(c: &mut Ctx, arr: u32, n: i32, scale: i32) {
    let base = arr;
    let mut p = arr;
    let mut i = 0i32;
    while i < n {
        let nm1 = fsub(n as f32, 1.0);
        let mut x = fdiv(fsub(fmul(i as f32, 2.0), nm1), nm1);
        if flt(1.0, x) {
            x = 1.0;
        }
        if flt(x, -1.0) {
            x = -1.0;
        }
        let a = call::<f32>(c, F_acosf, &[x.into()]);
        let s = call::<f32>(c, F_sinf, &[a.into()]);
        let v = fmul(fmul(s, scale as f32), 16.0);
        c.set_u16(p, ftoi(v) as i16 as u16);
        p = p.wrapping_add(2);
        i = i.wrapping_add(1);
    }
    c.set_u16(base, 0);
    c.set_u16(base.wrapping_add((n.wrapping_sub(1) as u32).wrapping_mul(2)), 0);
}

fn draw_hline(c: &mut Ctx, p: u32, x: i32, y: i32, w: i32, c0: u32, c1: u32) -> u32 {
    let x1 = x.wrapping_add(w);
    let mut q = p;
    push(c, &mut q, 0x6400000000000001);
    push(c, &mut q, 0xF51510);
    push(c, &mut q, 0x1C9);
    push(c, &mut q, c0 as u64);
    push(c, &mut q, xy(x, y));
    push(c, &mut q, c1 as u64);
    push(c, &mut q, xy(x1, y));
    push(c, &mut q, 0);
    q
}

fn draw_strip_r(c: &mut Ctx, p: u32, x: i32, y: i32, h: i32, arr: u32, col: u32, ofs: i32) -> u32 {
    let mut q = p;
    push(c, &mut q, 0x2400000000000001);
    push(c, &mut q, 0x10);
    push(c, &mut q, 0x1CA);
    push(c, &mut q, col as u64);
    push(c, &mut q, 0x1400000000008000 | (h as i64 as u64));
    push(c, &mut q, 5);
    let mut a = arr;
    let mut yy = y;
    let mut i = 0i32;
    while i < h {
        let v = c.u16(a) as i32;
        push(c, &mut q, xy(x.wrapping_add(v).wrapping_add(ofs), yy));
        a = a.wrapping_add(2);
        yy = yy.wrapping_add(16);
        i = i.wrapping_add(1);
    }
    if (h & 1) != 0 {
        push(c, &mut q, 0);
    }
    q
}

fn draw_strip_l(c: &mut Ctx, p: u32, x: i32, y: i32, h: i32, arr: u32, col: u32, ofs: i32) -> u32 {
    let mut q = p;
    push(c, &mut q, 0x2400000000000001);
    push(c, &mut q, 0x10);
    push(c, &mut q, 0x1CA);
    push(c, &mut q, col as u64);
    push(c, &mut q, 0x1400000000008000 | (h as i64 as u64));
    push(c, &mut q, 5);
    let mut a = arr;
    let mut yy = y;
    let mut i = 0i32;
    while i < h {
        let v = c.u16(a) as i32;
        push(c, &mut q, xy(x.wrapping_sub(v).wrapping_add(ofs), yy));
        a = a.wrapping_add(2);
        yy = yy.wrapping_add(16);
        i = i.wrapping_add(1);
    }
    if (h & 1) != 0 {
        push(c, &mut q, 0);
    }
    q
}

pub fn menu_draw_curved_box(c: &mut Ctx, p_in: u32, flags: i32, s: u32) -> u32 {
    let mut p = p_in;
    let c0 = c.word(s + box_param::C0);
    let x0_raw = c.int(s + box_param::X);
    let mut x1 = x0_raw.wrapping_add(c.int(s + box_param::W)).wrapping_mul(16);
    let h = c.int(s + box_param::H);
    let mut yy = c.int(s + box_param::Y);
    yy = yy.wrapping_mul(16).wrapping_add(0x7300);
    let c3 = c.word(s + box_param::C3);
    let c2 = c.word(s + box_param::C2);
    let arr = c.word(s + box_param::ARR);
    let c1 = c.word(s + box_param::C1);
    let mut ap = arr;
    let y1 = yy.wrapping_add(h.wrapping_sub(1).wrapping_mul(16));
    x1 = x1.wrapping_add(0x6FF0);
    let x0 = x0_raw.wrapping_mul(16).wrapping_add(0x7000);

    push(c, &mut p, 0x8400000000000001);
    push(c, &mut p, 0xF5515510);
    push(c, &mut p, 0x14C);
    push(c, &mut p, c3 as u64);
    push(c, &mut p, xy(x0, yy));
    push(c, &mut p, xy(x0, y1.wrapping_add(16)));
    push(c, &mut p, c2 as u64);
    push(c, &mut p, xy(x1.wrapping_add(16), yy));
    push(c, &mut p, xy(x1.wrapping_add(16), y1.wrapping_add(16)));
    push(c, &mut p, 0);
    let y0 = yy;

    if (flags & 1) != 0 {
        let mut i = 0i32;
        while i < h {
            let w = c.i16(ap) as i32 + 16;
            p = draw_hline(c, p, x1, yy, w, c2, c2);
            ap = ap.wrapping_add(2);
            yy = yy.wrapping_add(16);
            i = i.wrapping_add(1);
        }
        yy = y0;
        ap = arr;
        p = draw_strip_r(c, p, x1, yy, h, arr, c0, -7);
        p = draw_strip_r(c, p, x1, yy, h, arr, c0, 0);
        p = draw_strip_r(c, p, x1, yy, h, arr, c0, 7);
    }

    if (flags & 2) != 0 {
        let mut i = 0i32;
        while i < h {
            let w = (-(c.i16(ap) as i32)).wrapping_sub(16);
            p = draw_hline(c, p, x0, yy, w, c3, c3);
            ap = ap.wrapping_add(2);
            yy = yy.wrapping_add(16);
            i = i.wrapping_add(1);
        }
        p = draw_strip_l(c, p, x0, y0, h, arr, c1, -7);
        p = draw_strip_l(c, p, x0, y0, h, arr, c1, 0);
        p = draw_strip_l(c, p, x0, y0, h, arr, c1, 7);
    }

    yy = y0;
    let width = x1.wrapping_sub(x0).wrapping_add(16);
    p = draw_hline(c, p, x0, yy, width, c1, c0);
    let last = p;
    p = draw_hline(c, p, x0, y1, width, c1, c0);
    let v = c.long(last) | 0x8000;
    c.set_long(last, v);
    p
}

pub fn menu_draw_line(c: &mut Ctx, p: u32, x: i32, y: i32, w: i32, c0: u32, c1: u32) -> u32 {
    let x = x.wrapping_mul(16).wrapping_add(0x7000);
    let x1 = x.wrapping_add(w.wrapping_mul(16));
    let y = y.wrapping_mul(16).wrapping_add(0x7300);
    let mut q = p;
    push(c, &mut q, 0x6400000000008001);
    push(c, &mut q, 0xF51510);
    push(c, &mut q, 0x1C9);
    push(c, &mut q, c0 as u64);
    push(c, &mut q, xy(x, y));
    push(c, &mut q, c1 as u64);
    push(c, &mut q, xy(x1, y));
    push(c, &mut q, 0);
    q
}

pub fn tk_menu_get_build_date_string_a(_c: &mut Ctx) -> u32 {
    g_TkMenuBuildDateStringA
}

pub fn tk_menu_set_screen_x2_flag(c: &mut Ctx, v: i32) {
    c.set_u8(g_TkMenuScreenX2Flag, v as u8);
}

pub fn tk_mn2_get_menu_mode(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuMainMode)
}

pub fn tk_menu_get_draw_shade_ratio(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuDrawShadeRatio)
}

pub fn tk_menu_draw_shade_ratio_diff(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMenuDrawShadeRatio, v);
}

pub fn tk_menu_set_draw_shade_ratio_step(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMenuDrawShadeRatioStep, v);
}

pub fn menu_main_get_task(c: &mut Ctx) -> u32 {
    c.word(g_TkMenuMainSaTask)
}

pub fn tk_menu_main_set_ignore_join_flag(c: &mut Ctx, v: i32) {
    c.set_int(g_TkMenuMainIgnoreJoinFlag, v);
}

pub fn tk_menu_main_get_ignore_join_flag(c: &mut Ctx) -> i32 {
    c.int(g_TkMenuMainIgnoreJoinFlag)
}

pub fn tk_menu_full_daiji(c: &mut Ctx) {
    let mut i = 0i32;
    while i < call::<i32>(c, F_TkMenuImportantListMax, &[]) {
        call::<()>(c, F_TkMsImportantSet, &[i.wrapping_add(0xA000).into()]);
        i = i.wrapping_add(1);
    }
}

game! {
    F_Math_SemicircleTable => math_semicircle_table(u32, i32, i32);
    F_MenuDraw_CurvedBox => menu_draw_curved_box(u32, i32, u32) -> u32;
    F_MenuDraw_Line => menu_draw_line(u32, i32, i32, i32, u32, u32) -> u32;
    F_TkMenuGetBuildDateStringA => tk_menu_get_build_date_string_a() -> u32;
    F_TkMenuSetScreenX2Flag => tk_menu_set_screen_x2_flag(i32);
    F_TkMn2GetMenuMode => tk_mn2_get_menu_mode() -> i32;
    F_TkMenuGetDrawShadeRatio => tk_menu_get_draw_shade_ratio() -> i32;
    F_TkMenuDrawShadeRatioDiff => tk_menu_draw_shade_ratio_diff(i32);
    F_TkMenuSetDrawShadeRatioStep => tk_menu_set_draw_shade_ratio_step(i32);
    F_MenuMain_GetTask => menu_main_get_task() -> u32;
    F_TkMenuMainSetIgnoreJoinFlag => tk_menu_main_set_ignore_join_flag(i32);
    F_TkMenuMainGetIgnoreJoinFlag => tk_menu_main_get_ignore_join_flag() -> i32;
    F_TkMenuFullDaiji => tk_menu_full_daiji();
}
