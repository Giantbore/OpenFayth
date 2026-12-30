//! Battle damage numbers: the pool of floating numbers, their placement on screen and their animation.
use crate::prelude::*;

/// Fields of BattleNumberEvent (size 0x14).
mod ev {
    pub const SIZE: u32 = 0x14;
    pub const FLAGS: u32 = 0x0;
    pub const COLOR: u32 = 0x1;
    pub const CHARACTER: u32 = 0x2;
    pub const INDEX: u32 = 0x3;
    pub const GLYPH: u32 = 0x4;
    pub const DELAY: u32 = 0x5;
    pub const AGE: u32 = 0x6;
    pub const LIFETIME: u32 = 0x7;
    pub const OFFSET_X: u32 = 0x8;
    pub const OFFSET_Y: u32 = 0xa;
    pub const WIDTH: u32 = 0xc;
    pub const HEIGHT: u32 = 0xd;
    pub const NEXT: u32 = 0x10;
}

/// Fields of NumAnimEntry (size 3).
mod anim {
    pub const SIZE: u32 = 3;
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x1;
    pub const ALPHA: u32 = 0x2;
}

/// Fields of BattleScreenPoint (size 8): x then y.
mod screen {
    pub const Y: u32 = 0x4;
}

/// Fields of BtlChr used here.
mod btlchr {
    pub const CHR: u32 = 0x0;
    pub const SHOWN: u32 = 0x15;
    pub const IN_USE: u32 = 0x10;
    pub const OPACITY: u32 = 0x40;
    pub const NUMBER_PRINT_ELEMENT: u32 = 0x102;
    pub const CURSOR_ELEMENT: u32 = 0xab9;
    pub const DAMAGE_NUMBER_POS: u32 = 0x1a8;
    pub const STATUS_FLAGS2: u32 = 0x2d6;
    pub const DOOM_COUNT: u32 = 0x288;
    pub const DOOM_DURATION: u32 = 0x289;
    pub const PARTICIPATION_ACTIVE: u32 = 0xa88;
    pub const PROJECTED_CURSOR: u32 = 0xbf4;
    pub const CURSOR: u32 = 0xbfc;
    pub const NUMBER_POS: u32 = 0xc04;
    pub const CLAMPED_NUMBER_POS: u32 = 0xc0c;
    pub const COUNTDOWN_PHASE: u32 = 0xc2c;
}

/// Fields of GameState (global `btl`) used here.
mod btl_state {
    pub const F2103: u32 = 0x2103;
    pub const F2104: u32 = 0x2104;
    pub const NUMBER_COUNT: u32 = 0x2105;
}

/// Bit of statusFlags2 for doom (BTL_ST2_DOOM).
const BTL_ST2_DOOM: i32 = 14;
/// 128 events of sizeof(BattleNumberEvent).
const POOL_BYTES: i32 = 128 * ev::SIZE as i32;

pub fn ms_number_init(c: &mut Ctx) {
    c.set_word(g_BtlNumbers, 0);
}

pub fn ms_number_get_mem(c: &mut Ctx) {
    if c.word(g_BtlNumbers) == 0 {
        let block: u32 = call(c, F_user_malloc, &[POOL_BYTES.into(), 5i32.into(), g_MsNumberMemLabel.into(), (-1i32).into()]);
        c.set_word(g_BtlNumbers, block);
        call::<()>(c, F_MsStructClear, &[block.into(), POOL_BYTES.into()]);
        c.set_word(g_BtlNumberList, 0);
        c.set_word(g_BtlNumberTail, g_BtlNumberList);
    }
}

pub fn ms_number_free_mem(c: &mut Ctx) {
    let block = c.word(g_BtlNumbers);
    if block != 0 {
        call::<()>(c, F_user_free, &[block.into(), 5i32.into()]);
        c.set_word(g_BtlNumbers, 0);
    }
}

fn gs_x(a: i32) -> i32 {
    a / 16 - 0x700
}

fn gs_y(b: i32) -> i32 {
    b / 16 - 0x730
}

pub fn ms_gs_pos_to_screen_pos(c: &mut Ctx, a: i32, b: i32, outa: u32, outb: u32) {
    if outa != 0 {
        c.set_int(outa, gs_x(a));
    }
    if outb != 0 {
        c.set_int(outb, gs_y(b));
    }
}

pub fn ms_calc_cursor_pos(c: &mut Ctx) {
    // Layout of the locals: mat at +0 (16 floats), pos40 at +64, pos50 at +80, out60 at +96 (4 ints).
    with_stack(c, 112, |c, p| {
        let scr: u32 = call(c, F_MsGetScreenMatrix, &[]);
        let cam: u32 = call(c, F_MsGetCameraMatrix, &[]);
        call::<()>(c, F_MsMulMatrix, &[p.into(), scr.into(), cam.into()]);
        for i in 0..0x1F_i32 {
            let bc: u32 = call(c, F_MsGetChr, &[i.into()]);
            if c.i8(bc + btlchr::IN_USE) == 0 {
                continue;
            }
            let chr_ptr = c.word(bc + btlchr::CHR);
            if chr_ptr != 0 {
                let elem = c.i8(bc + btlchr::CURSOR_ELEMENT);
                call::<()>(c, F_Ch_OptposGet, &[chr_ptr.into(), elem.into(), (p + 80).into()]);
            } else {
                call::<i32>(c, F_MsGetChrCenterPos, &[i.into(), (p + 80).into()]);
            }
            let w: f32 = call(c, F_MsRotTransPers, &[(p + 96).into(), p.into(), (p + 80).into(), 1i32.into()]);
            let px = c.int(p + 96);
            let py = c.int(p + 100);
            c.set_int(bc + btlchr::PROJECTED_CURSOR, px);
            c.set_int(bc + btlchr::PROJECTED_CURSOR + screen::Y, py);
            let mut x = gs_x(px);
            let mut y = gs_y(py);
            if fle(w, 0.0) {
                x = -0x200;
            }
            c.set_int(bc + btlchr::CURSOR, x);
            c.set_int(bc + btlchr::CURSOR + screen::Y, y);

            let opt = c.u8(bc + btlchr::NUMBER_PRINT_ELEMENT);
            if opt == 0xFF || chr_ptr == 0 {
                call::<i32>(c, F_MsGetChrOrgCenterPos, &[i.into(), (p + 64).into()]);
            } else {
                call::<()>(c, F_Ch_OptposGet, &[chr_ptr.into(), opt.into(), (p + 64).into()]);
            }
            let h = c.float(bc + btlchr::DAMAGE_NUMBER_POS);
            // MMI_COPY_VEC_T0: 16 bytes, pos40 to pos50.
            for k in 0..4 {
                let v = c.word(p + 64 + 4 * k);
                c.set_word(p + 80 + 4 * k, v);
            }
            let py50 = c.float(p + 84);
            c.set_float(p + 84, fsub(py50, h));

            let w2: f32 = call(c, F_MsRotTransPers, &[(p + 96).into(), p.into(), (p + 80).into(), 1i32.into()]);
            let px2 = c.int(p + 96);
            let py2 = c.int(p + 100);
            let mut nx = gs_x(px2);
            let mut ny = gs_y(py2);
            if fle(w2, 0.0) {
                nx = -0x200;
            }
            c.set_int(bc + btlchr::NUMBER_POS, nx);
            c.set_int(bc + btlchr::NUMBER_POS + screen::Y, ny);
            if nx < 0x24 {
                nx = 0x24;
            }
            if nx > 0x1DC {
                nx = 0x1DC;
            }
            if ny < 0x22 {
                ny = 0x22;
            }
            if ny > 0x188 {
                ny = 0x188;
            }
            c.set_int(bc + btlchr::CLAMPED_NUMBER_POS, nx);
            c.set_int(bc + btlchr::CLAMPED_NUMBER_POS + screen::Y, ny);
        }
    });
}

pub fn ms_number_digits(c: &mut Ctx, v: i32, out: u32) -> i32 {
    let mut v = v;
    let mut n: i32 = 0;
    if v >= 0 {
        loop {
            c.set_u8(g_BtlNumberDigits + n as u32, (v % 10) as u8);
            n += 1;
            v /= 10;
            if !(v != 0 && n < 9) {
                break;
            }
        }
    }
    if out != 0 {
        c.set_word(out, g_BtlNumberDigits);
    }
    n
}

pub fn ms_number_calc_process(c: &mut Ctx) {
    let mut prev: u32 = g_BtlNumberList;
    let mut c1: i32 = 0;
    let mut c2: i32 = 0;
    let mut total: i32 = 0;
    let mut e: u32 = c.word(g_BtlNumberList);
    while e != 0 {
        let delay = c.i8(e + ev::DELAY);
        if delay > 0 {
            c.set_u8(e + ev::DELAY, (delay - 1) as u8);
        }
        let age: i8 = c.i8(e + ev::AGE).wrapping_add(1);
        c.set_u8(e + ev::AGE, age as u8);
        let lifetime = c.i8(e + ev::LIFETIME);
        if (lifetime as i32) < age as i32 {
            c.set_u8(e + ev::FLAGS, 0);
            let next = c.word(e + ev::NEXT);
            c.set_word(prev, next);
        } else {
            prev = e + ev::NEXT;
            match (c.i8(e + ev::FLAGS) as i32) & 0x7F {
                1 => {
                    c1 += 1;
                    c2 += 1;
                }
                2 => c2 += 1,
                _ => {}
            }
            total += 1;
        }
        e = c.word(e + ev::NEXT);
    }
    c.set_word(g_BtlNumberTail, prev);
    c.set_u8(btl + btl_state::F2103, c1 as u8);
    c.set_u8(btl + btl_state::F2104, c2 as u8);
    c.set_u8(btl + btl_state::NUMBER_COUNT, total as u8);
}

pub fn ms_number_draw_process(c: &mut Ctx) {
    let state = c.i8(g_BtlStatus) as i32;
    if state != 0x1F && state != 0x20 && state != 0x21 {
        for i in 0..0x1F_i32 {
            let bc: u32 = call(c, F_MsGetChr, &[i.into()]);
            let doomed = c.i8(bc + btlchr::IN_USE) != 0
                && c.i8(bc + btlchr::PARTICIPATION_ACTIVE) != 0
                && ((((c.u16(bc + btlchr::STATUS_FLAGS2) as i32) >> BTL_ST2_DOOM) & 1) != 0)
                && c.i8(bc + btlchr::SHOWN) != 0
                && !feq(c.float(bc + btlchr::OPACITY), 0.0);
            if doomed {
                let cnt = c.u8(bc + btlchr::DOOM_COUNT);
                let spd = c.u8(bc + btlchr::DOOM_DURATION);
                let phase0 = c.float(bc + btlchr::COUNTDOWN_PHASE);
                let step = fmul(fdiv(spd as f32, (cnt as i32 + 1) as f32), 0.125);
                let phase = fadd(phase0, step);
                c.set_float(bc + btlchr::COUNTDOWN_PHASE, phase);
                let s = fadd(call::<f32>(c, F_sinf, &[phase.into()]), 1.0);
                let r = ftoi(fadd(fmul(s, 12.0), 140.0)) as u8 as i32;
                let g = ftoi(fadd(fmul(s, 12.0), 50.0)) as u8 as i32;
                let b = ftoi(fadd(fmul(s, 6.0), 60.0)) as u8 as i32;
                let n = ms_number_digits(c, cnt as i32, 0);
                let mut xoff = n * 6;
                for j in 0..n {
                    xoff -= 12;
                    let x = c.int(bc + btlchr::CURSOR) + xoff;
                    let y = c.int(bc + btlchr::CURSOR + screen::Y) - 18;
                    if x >= -12 && x <= 512 && y >= -16 && y <= 416 {
                        let dv = c.u8(g_BtlNumberDigits + j as u32) as i32;
                        call::<i32>(
                            c,
                            F_TOBtlSetDamageValue,
                            &[(x as i16).into(), (y as i16).into(), dv.into(), (r as u8).into(), (g as u8).into(), (b as u8).into(), 0x80u8.into()],
                        );
                    }
                }
            }
        }
    }

    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    let mut e: u32 = c.word(g_BtlNumberList);
    while e != 0 {
        if c.i8(e + ev::DELAY) == 0 {
            let ch = c.i8(e + ev::CHARACTER);
            let bc: u32 = call(c, F_MsGetChr, &[ch.into()]);
            let col = c.i8(e + ev::COLOR) as i32;
            let t = c.i8(e + ev::AGE) as i32 - 1;
            match col {
                0 | 2 => {
                    r = 0x80;
                    g = 0x80;
                    b = 0x80;
                }
                1 => {
                    r = 0x4A;
                    g = 0xA0;
                    b = 0x58;
                }
                _ => {}
            }
            let idx = t.wrapping_sub(c.i8(e + ev::INDEX) as i32);
            let tbl = g_BtlNumberFrames.wrapping_add((idx as u32).wrapping_mul(anim::SIZE));
            let tbl_x = c.i8(tbl + anim::X) as i32;
            let tbl_y = c.i8(tbl + anim::Y) as i32;
            let mut alpha = c.u8(tbl + anim::ALPHA);
            let lifetime = c.i8(e + ev::LIFETIME) as i32;
            if lifetime - 5 < t {
                alpha = (lifetime - t).wrapping_mul(32) as u8;
            }
            let flags = c.i8(e + ev::FLAGS) as i32;
            let (mut x, mut y) = if (flags & 0x80) != 0 {
                (c.int(bc + btlchr::CLAMPED_NUMBER_POS), c.int(bc + btlchr::CLAMPED_NUMBER_POS + screen::Y))
            } else {
                (c.int(bc + btlchr::NUMBER_POS), c.int(bc + btlchr::NUMBER_POS + screen::Y))
            };
            let off_x = c.i16(e + ev::OFFSET_X) as i32;
            let off_y = c.i16(e + ev::OFFSET_Y) as i32;
            match col {
                0 => {
                    x = x.wrapping_add(off_x + tbl_x);
                    y = y.wrapping_add(off_y - tbl_y);
                }
                1 => {
                    x = x.wrapping_add(off_x);
                    y = y.wrapping_add(off_y - t / 2);
                }
                2 => {
                    x = x.wrapping_add(off_x);
                    y = y.wrapping_add(off_y - t);
                }
                _ => {}
            }
            let width = c.u8(e + ev::WIDTH) as i32;
            let height = c.u8(e + ev::HEIGHT) as i32;
            if x + width >= 0 && x <= 0x200 && y + height >= 0 && y <= 0x1A0 {
                let glyph = c.i8(e + ev::GLYPH) as i32;
                call::<i32>(
                    c,
                    F_TOBtlSetDamageValue,
                    &[(x as i16).into(), (y as i16).into(), glyph.into(), (r as u8).into(), (g as u8).into(), (b as u8).into(), alpha.into()],
                );
            }
        }
        e = c.word(e + ev::NEXT);
    }
}

pub fn ms_number_regist(c: &mut Ctx, chr: i32, kind: i32, val: i32, flag: i32, _unused: i32, a5: i32, a6: i32) -> i32 {
    let mut val = val;
    let mut color: i32 = 0;
    if val < 0 {
        color = 1;
        val = val.wrapping_neg();
    }
    if val == 0 {
        if flag < 0 {
            color = 1;
        }
    }
    let mut str_addr: u32 = 0;
    let mut w: i32 = 0;
    let mut h: i32 = 0;
    let mut yoff: i32 = 0;
    let mut dy: i32 = 0;
    match kind {
        1 => {
            str_addr = g_BtlNumberLabelKind1;
            yoff = if (a5 & 1) != 0 { 0xE } else { 0 };
            w = 0x2D;
            h = 0xA;
            dy = 4;
        }
        3 => {
            str_addr = g_BtlNumberLabelKind3;
            w = 0x61;
            val = -1;
            h = 0xE;
        }
        4 => {
            str_addr = g_BtlNumberLabelKind4;
            yoff = if a5 != 0 { -0x1A } else { 0 };
            w = 0x43;
            h = 0x16;
            val = -1;
        }
        5 => {
            str_addr = g_BtlNumberLabelKind5;
            color = 2;
            w = 0xA4;
            h = 0x11;
            val = -1;
        }
        _ => {}
    }
    match a6 & 0x7F {
        1 => {
            c.set_u8(btl + btl_state::F2103, 1);
            c.set_u8(btl + btl_state::F2104, 1);
        }
        2 => c.set_u8(btl + btl_state::F2104, 1),
        _ => {}
    }
    c.set_u8(btl + btl_state::NUMBER_COUNT, 1);
    let n = ms_number_digits(c, val, 0);
    let mut x = (n * 12 + w) / 2;
    for i in 0..n {
        x -= 12;
        let dg = c.u8(g_BtlNumberDigits + i as u32) as i32;
        if ms_number_put(c, chr, i, dg, x, yoff, 12, 16, 30, color, a6) == 0 {
            return -1;
        }
    }
    if str_addr != 0 {
        x -= w;
        let mut sp = str_addr;
        while c.i8(sp) != 0 {
            let ch = c.i8(sp) as i32;
            if ms_number_put(c, chr, n, ch, x, yoff + dy, w, h, 30, color, a6) == 0 {
                return -1;
            }
            sp += 1;
        }
    }
    0
}

pub fn ms_number_put(
    c: &mut Ctx,
    character: i32,
    index: i32,
    glyph: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    lifetime: i32,
    color: i32,
    flags: i32,
) -> i32 {
    let mut e: u32 = c.word(g_BtlNumbers);
    for _ in 0..0x80 {
        if c.i8(e + ev::FLAGS) == 0 {
            let tail = c.word(g_BtlNumberTail);
            c.set_word(tail, e);
            c.set_u8(e + ev::FLAGS, flags as u8);
            c.set_u8(e + ev::COLOR, color as u8);
            c.set_u8(e + ev::CHARACTER, character as u8);
            c.set_u8(e + ev::INDEX, index as u8);
            c.set_u8(e + ev::GLYPH, glyph as u8);
            c.set_u8(e + ev::DELAY, (index + 1) as u8);
            c.set_u8(e + ev::AGE, 0);
            c.set_u8(e + ev::LIFETIME, lifetime as u8);
            c.set_u16(e + ev::OFFSET_X, x as u16);
            c.set_u16(e + ev::OFFSET_Y, y as u16);
            c.set_u8(e + ev::WIDTH, width as u8);
            c.set_u8(e + ev::HEIGHT, height as u8);
            c.set_word(g_BtlNumberTail, e + ev::NEXT);
            c.set_word(e + ev::NEXT, 0);
            return 1;
        }
        e += ev::SIZE;
    }
    0
}

/// The 9th and 10th arguments are on the stack, in 8-byte slots.
fn ms_number_put_entry(
    c: &mut Ctx,
    character: i32,
    index: i32,
    glyph: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    lifetime: i32,
) -> i32 {
    let sp = c.u32(29);
    let color = c.word(sp) as i32;
    let flags = c.word(sp + 8) as i32;
    ms_number_put(c, character, index, glyph, x, y, width, height, lifetime, color, flags)
}

game! {
    F_MsNumberInit => ms_number_init();
    F_MsNumberGetMem => ms_number_get_mem();
    F_MsNumberFreeMem => ms_number_free_mem();
    F_MsGsPosToScreenPos => ms_gs_pos_to_screen_pos(i32, i32, u32, u32);
    F_MsCalcCursorPos => ms_calc_cursor_pos();
    F_MsNumberDigits => ms_number_digits(i32, u32) -> i32;
    F_MsNumberCalcProcess => ms_number_calc_process();
    F_MsNumberDrawProcess => ms_number_draw_process();
    F_MsNumberRegist => ms_number_regist(i32, i32, i32, i32, i32, i32, i32) -> i32;
    F_MsNumberPut => ms_number_put_entry(i32, i32, i32, i32, i32, i32, i32, i32) -> i32;
}
