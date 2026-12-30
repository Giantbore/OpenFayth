//! Message windows: albhed letter conversion, text drawing and scrolling steps, and the page setup of each message kind.
use crate::prelude::*;

mod albhed {
    pub const F1: u32 = 1;
    pub const F2: u32 = 2;
    pub const SIZE: u32 = 4;
}

mod save_data {
    /// SaveData.menu.alBhedFlags.
    pub const MENU_AL_BHED_FLAGS: u32 = 0x3d10;
}

mod menu_def {
    pub const FN: u32 = 0x0;
    pub const DRAW: u32 = 0x14;
    pub const INIT_TEXT: u32 = 0x18;
    pub const INIT_WINDOW: u32 = 0x1c;
    pub const SIZE: u32 = 0x24;
}

mod text_item {
    pub const COL: u32 = 0x0;
    pub const BOX_X0: u32 = 0x4;
    pub const BOX_Y0: u32 = 0x6;
    pub const F12: u32 = 0x12;
    pub const F13: u32 = 0x13;
}

mod msg {
    pub const OPEN: u32 = 0x00;
    pub const HIDDEN: u32 = 0x02;
    pub const ID: u32 = 0x04;
    pub const TYPE: u32 = 0x08;
    pub const CENTERED: u32 = 0x0e;
    pub const ALBHED: u32 = 0x10;
    pub const AUTO_PAGE: u32 = 0x12;
    pub const X: u32 = 0x30;
    pub const Y: u32 = 0x32;
    pub const W: u32 = 0x38;
    pub const H: u32 = 0x3a;
    pub const FONT_MODE: u32 = 0x1a;
    pub const INPUT_MODE: u32 = 0x1c;
    pub const HAS_INPUT: u32 = 0x1e;
    pub const CREDIT_NAME: u32 = 0x22;
    pub const PREFIX_WORDS: u32 = 0x24;
    pub const TOTAL_WORDS: u32 = 0x28;
    pub const PREFIX_WIDTH: u32 = 0x2a;
    pub const STATE: u32 = 0x2c;
    pub const STATUS: u32 = 0x2e;
    pub const TEXT_W: u32 = 0x3c;
    pub const TEXT_H: u32 = 0x3e;
    pub const BOX_X0: u32 = 0x40;
    pub const BOX_Y0: u32 = 0x42;
    pub const BOX_X1: u32 = 0x44;
    pub const COLOR: u32 = 0x48;
    pub const PRIMARY_PAGE: u32 = 0x50;
    pub const PRIMARY_END: u32 = 0x54;
    pub const ALTERNATE_PAGE: u32 = 0x68;
    pub const ALTERNATE_END: u32 = 0x6c;
    pub const CURSOR: u32 = 0x7c;
    pub const MESSAGE_START: u32 = 0x80;
    pub const PAGE_START: u32 = 0x84;
    pub const TEXT: u32 = 0x88;
    pub const WORD_INDEX: u32 = 0x8c;
    pub const SHOWN_WORDS: u32 = 0x90;
    pub const DRAWN_WORDS: u32 = 0x94;
    pub const PAGE_WORDS: u32 = 0x98;
    pub const SPEED: u32 = 0x9c;
    pub const REVEAL_TIME: u32 = 0xa0;
    pub const WAIT: u32 = 0xa4;
    pub const PAGE_ITEM: u32 = 0xa8;
    pub const NEXT_ITEM: u32 = 0xbc;
    pub const INIT_TEXT: u32 = 0xd4;
    pub const INIT_WINDOW: u32 = 0xd8;
    pub const FN: u32 = 0xe0;
    pub const DRAW: u32 = 0x10c;
}

/// Size of a TextItem.
const TEXT_ITEM_SIZE: u32 = 0x14;

/// Reads a signed 16-bit field as C promotes it to int.
fn get16(c: &Ctx, a: u32) -> i32 {
    c.i16(a) as i32
}

/// Stores the low 16 bits of an int in a 16-bit field.
fn set16(c: &mut Ctx, a: u32, v: i32) {
    c.set_u16(a, v as u16);
}

/// Copies a TextItem (0x14 bytes), word by word.
fn copy_item(c: &mut Ctx, dst: u32, src: u32) {
    for k in 0..(TEXT_ITEM_SIZE / 4) {
        let v = c.word(src + 4 * k);
        c.set_word(dst + 4 * k, v);
    }
}

fn albhed_bit(c: &Ctx, f2: u8) -> bool {
    (c.int(g_TOAlbhedFlg).wrapping_shr(f2 as u32) & 1) != 0
}

fn clamp_0(x: i32, hi: i32) -> i32 {
    if x > hi {
        return hi;
    }
    if x < 0 {
        return 0;
    }
    x
}

fn group_of(ch: u8) -> i32 {
    match ch {
        0..=3 => 1,
        7 | 8 | 9 | 10 | 11 | 13 | 14 | 16 => 2,
        18..=35 => 3,
        _ => 4,
    }
}

pub fn to_get_ffx_to_albhed_tbl_adrs(_c: &mut Ctx) -> u32 {
    g_TOFFXToAlbhedTable
}

pub fn to_conv_albhed_word(c: &mut Ctx, src: u32, dst: u32) -> i32 {
    let mut src = src;
    let mut dst = dst;
    let ret: i32;
    if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
        if c.u8(src) >= 0xAF {
            let v = c.u8(src);
            c.set_u8(dst, v);
            c.set_u8(dst + 1, 0);
            return 0;
        } else if c.u8(src) >= 0x5F && c.u8(src) < 0xAF {
            let e = g_TOFFXToAlbhedTable + (c.u8(src) as u32 - 0x5F) * albhed::SIZE;
            let f2 = c.u8(e + albhed::F2);
            if albhed_bit(c, f2) {
                let v = c.u8(src);
                c.set_u8(dst, v);
                dst += 1;
                ret = 2;
            } else {
                let v = c.u8(e + albhed::F1);
                c.set_u8(dst, v);
                dst += 1;
                ret = 1;
            }
            c.set_u8(dst, 0);
        } else {
            if c.u8(src) < 0x30 {
                let v = c.u8(src);
                c.set_u8(dst, v);
                dst += 1;
                src += 1;
            }
            let v = c.u8(src);
            c.set_u8(dst, v);
            c.set_u8(dst + 1, 0);
            ret = if c.int(g_TOAlbhedFlg) == 0x3FFFFFF { 2 } else { 0 };
        }
    } else if (c.u8(src) >= 0x50 && c.u8(src) < 0x6A) || (c.u8(src) >= 0x70 && c.u8(src) < 0x8A) {
        let e = g_TOFFXToAlbhedTable + (c.u8(src) as u32 - 0x50) * albhed::SIZE;
        let f2 = c.u8(e + albhed::F2);
        if albhed_bit(c, f2) {
            let v = c.u8(src);
            c.set_u8(dst, v);
            dst += 1;
            ret = 2;
        } else {
            let v = c.u8(e + albhed::F1);
            c.set_u8(dst, v);
            dst += 1;
            ret = 1;
        }
        c.set_u8(dst, 0);
    } else {
        let v = c.u8(src);
        c.set_u8(dst, v);
        c.set_u8(dst + 1, 0);
        ret = if c.int(g_TOAlbhedFlg) == 0x3FFFFFF { 2 } else { 0 };
    }
    ret
}

pub fn to_set_albhed_flg(c: &mut Ctx, v: i32) {
    if v == -1 {
        c.set_int(g_TOAlbhedFlg, 0);
    } else if (v as u32) < 0x1A {
        let a = g_SaveData + save_data::MENU_AL_BHED_FLAGS;
        let w = c.word(a) | (1u32 << (v as u32));
        c.set_word(a, w);
    } else if v == 0xFF {
        c.set_int(g_TOAlbhedFlg, 0x3FFFFFF);
    }
}

pub fn to_get_albhed_flg(c: &mut Ctx) -> i32 {
    c.int(g_TOAlbhedFlg)
}

pub fn to_mes_text_get_build_date_string(_c: &mut Ctx) -> u32 {
    g_TOMesTextBuildDateString
}

pub fn to_get_group(_c: &mut Ctx, ch: u8) -> i32 {
    group_of(ch)
}

pub fn to_skip_code(c: &mut Ctx, s: u32) -> u32 {
    match c.u8(s) {
        0 => s,
        7 | 8 | 9 | 10 | 11 | 13 | 14 | 16 | 18..=47 => s.wrapping_add(2),
        _ => s.wrapping_add(1),
    }
}

pub fn to_scan_draw_info(c: &mut Ctx, text: u32, win: u32, out: u32) {
    match c.u8(text) {
        7 => {
            if c.u8(text + 1).wrapping_add(0x20) < 0x10 {
                let v = get16(c, out + text_item::BOX_X0) + (c.u8(text + 1) as i32 - 0xE0);
                set16(c, out + text_item::BOX_X0, v);
            } else {
                with_stack(c, 4, |c, size| {
                    let id = get16(c, win + msg::ID);
                    let fm = get16(c, win + msg::FONT_MODE);
                    call::<u32>(c, F__TOGetMessageWH, &[id.into(), (text + 2).into(), size.into(), (size + 2).into(), fm.into(), 0x103i32.into()]);
                    if c.u8(text + 1) == 0x31 {
                        let v = get16(c, win + msg::BOX_X0) + (get16(c, win + msg::BOX_X1) - get16(c, win + msg::BOX_X0) - get16(c, size)) / 2;
                        set16(c, out + text_item::BOX_X0, v);
                    }
                    if c.u8(text + 1) == 0x32 {
                        let v = get16(c, win + msg::BOX_X1) - get16(c, size);
                        set16(c, out + text_item::BOX_X0, v);
                    }
                    if (c.u8(text + 1).wrapping_sub(0x40) as i8) >= 0 {
                        let v = get16(c, win + msg::BOX_X0) + (c.u8(text + 1) as i32 - 0x40) * 4;
                        set16(c, out + text_item::BOX_X0, v);
                    }
                });
            }
        }
        11 => {
            let id = c.u8(text + 1) as u32;
            let w = call::<i32>(c, F_TOGetButtonIconWidth, &[id.into()]);
            let v = get16(c, out + text_item::BOX_X0) + w;
            set16(c, out + text_item::BOX_X0, v);
        }
        _ => {}
    }
}

pub fn to_set_draw_info(c: &mut Ctx, text: u32, win: u32, out: u32) {
    match c.u8(text) {
        7 => {
            if c.u8(text + 1).wrapping_add(0x20) < 0x10 {
                let v = get16(c, out + text_item::BOX_X0) + (c.u8(text + 1) as i32 - 0xE0);
                set16(c, out + text_item::BOX_X0, v);
            } else {
                with_stack(c, 4, |c, size| {
                    let id = get16(c, win + msg::ID);
                    let fm = get16(c, win + msg::FONT_MODE);
                    call::<u32>(c, F__TOGetMessageWH, &[id.into(), (text + 2).into(), size.into(), (size + 2).into(), fm.into(), 0x103i32.into()]);
                    if c.u8(text + 1) == 0x38 && get16(c, win + msg::PREFIX_WORDS) == 0 {
                        let cur = c.word(win + msg::CURSOR) + 2;
                        to_align_message_center(c, win, cur, out);
                    }
                    if c.u8(text + 1) == 0x31 {
                        let cur = c.word(win + msg::CURSOR) + 2;
                        to_align_message_center(c, win, cur, out);
                    }
                    if c.u8(text + 1) == 0x32 {
                        let v = get16(c, win + msg::BOX_X1) - get16(c, size);
                        set16(c, out + text_item::BOX_X0, v);
                    }
                    if (c.u8(text + 1).wrapping_sub(0x40) as i8) >= 0 {
                        let v = get16(c, win + msg::BOX_X0) + (c.u8(text + 1) as i32 - 0x40) * 4;
                        set16(c, out + text_item::BOX_X0, v);
                    }
                });
            }
        }
        9 => {
            if c.u8(text + 1) == 0x30 {
                c.set_int(win + msg::SPEED, 0);
            }
            if c.u8(text + 1) < 0xC0 && c.u8(text + 1) != 0x30 {
                let v = c.u8(text + 1) as i32 - 0x30;
                c.set_int(win + msg::SPEED, v);
            }
            if c.u8(text + 1) >= 0xC0 {
                let v = c.u8(text + 1) as i32 - 0xC0;
                c.set_int(win + msg::WAIT, v);
            }
        }
        10 => {
            let t = c.u8(text + 1) as i32;
            if (t & 0xF) != 0 {
                let v = (c.u8(out + text_item::F13) as i32 & 0xF0) | ((t & 0xF) - 1);
                c.set_u8(out + text_item::F13, v as u8);
            }
            if (t & 0xF0) >= 0x40 {
                let v = (c.u8(out + text_item::F13) as i32 & 0xF) | ((t & 0xF0) - 0x40);
                c.set_u8(out + text_item::F13, v as u8);
            }
        }
        11 => {
            let icon = c.u8(text + 1) as i32;
            let x = get16(c, out + text_item::BOX_X0);
            let y = get16(c, out + text_item::BOX_Y0);
            call::<()>(c, F_TOMkpButtonIcon, &[icon.into(), x.into(), y.into()]);
            let wi = c.int(win + msg::WORD_INDEX).wrapping_add(1);
            c.set_int(win + msg::WORD_INDEX, wi);
            if c.int(win + msg::SPEED) == 0 && c.int(win + msg::SHOWN_WORDS) < c.int(win + msg::PAGE_WORDS) {
                let s = c.int(win + msg::SHOWN_WORDS).wrapping_add(1);
                c.set_int(win + msg::SHOWN_WORDS, s);
            }
            let id = c.u8(text + 1) as u32;
            let w = call::<i32>(c, F_TOGetButtonIconWidth, &[id.into()]);
            let v = get16(c, out + text_item::BOX_X0) + w;
            set16(c, out + text_item::BOX_X0, v);
        }
        14 => {
            if c.u8(text + 1).wrapping_sub(0x30) < 4 {
                let v = c.u8(text + 1) - 0x30;
                c.set_u8(out + text_item::F12, v);
            }
            if c.u8(out + text_item::F12) == 3 && c.u8(text + 1) == 0x41 {
                let v = get16(c, out + text_item::BOX_X0) + 5;
                set16(c, out + text_item::BOX_X0, v);
            }
            if c.u8(text + 1) == 0x40 {
                c.set_u8(out + text_item::F12, 3);
            }
            if c.u8(text + 1) == 0x41 {
                c.set_u8(out + text_item::F12, 1);
            }
        }
        _ => {}
    }
}

pub fn to_init_message_call_back(c: &mut Ctx, m: u32) {
    let typ = c.int(m + msg::TYPE) as u32;
    let entry = g_TOMessageCallbackTable + typ.wrapping_mul(menu_def::SIZE);
    for i in 0..5 {
        let v = c.word(entry + menu_def::FN + 4 * i);
        c.set_word(m + msg::FN + 4 * i, v);
    }
    let mode = call::<i32>(c, F_TOGetMessageWindowMode, &[]);
    if mode == 1 {
        c.set_word(m + msg::DRAW, F__TODrawMovieMessageWaitNamesp);
    } else {
        let v = c.word(entry + menu_def::DRAW);
        c.set_word(m + msg::DRAW, v);
    }
    let v = c.word(entry + menu_def::INIT_TEXT);
    c.set_word(m + msg::INIT_TEXT, v);
    let v = c.word(entry + menu_def::INIT_WINDOW);
    c.set_word(m + msg::INIT_WINDOW, v);
}

pub fn to_nop_message(_c: &mut Ctx, _window: u32) -> i32 {
    0
}

pub fn to_shift_up_message_restart(c: &mut Ctx, win: u32) -> i32 {
    let v = get16(c, win + msg::BOX_Y0) - 12;
    set16(c, win + msg::BOX_Y0, v);
    set16(c, win + msg::STATE, 1);
    let f1 = c.word(win + msg::FN + 4);
    c.set_word(win + msg::FN + 20, f1);
    0
}

pub fn to_init_message_wait_normal(c: &mut Ctx, win: u32) -> i32 {
    c.set_int(win + msg::SHOWN_WORDS, 0);
    c.set_int(win + msg::WAIT, 0);
    match call::<i32>(c, F_TOGetFFXLang, &[]) {
        0 | 1 | 16 | 17 | 18 => c.set_int(win + msg::SPEED, 30),
        2 | 3 | 4 | 5 | 6 => c.set_int(win + msg::SPEED, 25),
        _ => {}
    }
    let id = get16(c, win + msg::ID);
    let start = c.word(win + msg::PAGE_START);
    let words = call::<i32>(c, F_TOGetWordCount, &[id.into(), start.into()]);
    c.set_int(win + msg::PAGE_WORDS, words);
    c.set_word(win + msg::FN + 24, F__TOInitMessageWaitNormal);
    for i in 0..4 {
        c.set_u8(win + msg::COLOR + i, 0x80);
    }
    set16(c, win + msg::STATUS, 1);
    0
}

pub fn to_text_scroll_step_lang(c: &mut Ctx, arg0: u32) -> i32 {
    let v = clamp_0(c.int(arg0 + msg::SHOWN_WORDS), c.int(arg0 + msg::PAGE_WORDS));
    c.set_int(arg0 + msg::SHOWN_WORDS, v);
    if c.int(arg0 + msg::SHOWN_WORDS) >= c.int(arg0 + msg::PAGE_WORDS) {
        set16(c, arg0 + msg::STATE, 2);
        set16(c, arg0 + msg::STATUS, 2);
        if c.u8(c.word(arg0 + msg::TEXT)) == 0 {
            set16(c, arg0 + msg::STATUS, 3);
        }
        c.set_word(arg0 + msg::FN + 20, F__TOWaitMessageWaitNormal);
        c.set_word(arg0 + msg::FN + 28, F_TOTextScrollStepLang);
    }
    call::<()>(c, F_TOTextScrollTick, &[arg0.into()]);
    let v = clamp_0(c.int(arg0 + msg::SHOWN_WORDS), c.int(arg0 + msg::PAGE_WORDS));
    c.set_int(arg0 + msg::SHOWN_WORDS, v);
    0
}

pub fn to_wait_message_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    c.set_word(m + msg::FN + 32, F__TOWaitMessageWaitNormal);
    if get16(c, m + msg::AUTO_PAGE) == 1 {
        let id = get16(c, m + msg::ID);
        call::<()>(c, F_TOSetNewPageMessage, &[id.into()]);
    }
    0
}

pub fn to_close_message_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    set16(c, m + msg::STATE, 4);
    c.set_word(m + msg::FN + 36, F__TOCloseMessageWaitNormal);
    0
}

pub fn to_clear_message_wait_normal(c: &mut Ctx, win: u32) -> i32 {
    set16(c, win + msg::OPEN, 0);
    set16(c, win + msg::STATE, 0);
    set16(c, win + msg::STATUS, 0);
    0
}

pub fn to_draw_message_wait_normal(c: &mut Ctx, win: u32) -> i32 {
    with_stack(c, 0x44, |c, base| {
        let item = base;
        let font_buf = base + 0x14;
        let albhed_buf = base + 0x34;
        let ps = c.word(win + msg::PAGE_START);
        c.set_word(win + msg::CURSOR, ps);
        copy_item(c, item, win + msg::PAGE_ITEM);
        let (b0, b1) = (c.word(win + msg::BOX_X0), c.word(win + msg::BOX_X1));
        c.set_word(item + text_item::BOX_X0, b0);
        c.set_word(item + text_item::BOX_X0 + 4, b1);
        let col = c.word(win + msg::COLOR);
        c.set_word(item + text_item::COL, col);
        let fm = c.u8(win + msg::FONT_MODE);
        c.set_u8(item + text_item::F12, fm);
        c.set_int(win + msg::WORD_INDEX, 0);
        while c.int(win + msg::WORD_INDEX) < c.int(win + msg::SHOWN_WORDS) {
            let cur = c.word(win + msg::CURSOR);
            match group_of(c.u8(cur)) {
                4 => {
                    let wi = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                    c.set_int(win + msg::WORD_INDEX, wi);
                    if c.int(win + msg::WAIT) == 0 && c.int(win + msg::SPEED) == 0 && c.int(win + msg::SHOWN_WORDS) < c.int(win + msg::PAGE_WORDS) {
                        let s = c.int(win + msg::SHOWN_WORDS).wrapping_add(1);
                        c.set_int(win + msg::SHOWN_WORDS, s);
                    }
                    if c.u16(win + msg::ALBHED) == 0x4000 {
                        let cur = c.word(win + msg::CURSOR);
                        let r = to_conv_albhed_word(c, cur, albhed_buf);
                        match r {
                            0 | 1 => c.set_u8(item + text_item::F13, 0x60),
                            2 => c.set_u8(item + text_item::F13, 0x56),
                            _ => {}
                        }
                        call::<u32>(c, F_TOGetFontInfo, &[albhed_buf.into(), font_buf.into()]);
                    } else {
                        call::<u32>(c, F_TOGetFontInfo, &[cur.into(), font_buf.into()]);
                    }
                    call::<()>(c, F_TOMakePktFont1612, &[item.into(), font_buf.into()]);
                }
                1 => {
                    let x0 = c.u16(win + msg::BOX_X0);
                    c.set_u16(item + text_item::BOX_X0, x0);
                    let fm = get16(c, win + msg::FONT_MODE);
                    let dy = if fm == 1 || fm == 3 { 0x16 } else { 0x14 };
                    let y = get16(c, item + text_item::BOX_Y0) + dy;
                    set16(c, item + text_item::BOX_Y0, y);
                    if get16(c, win + msg::CENTERED) == 1 {
                        let next = c.word(win + msg::CURSOR) + 1;
                        to_align_message_center(c, win, next, item);
                    }
                }
                2 => {
                    let b0 = c.u8(cur);
                    let b1 = c.u8(cur + 1);
                    if b0 == 0x10 && b1.wrapping_sub(0x50) < 8 {
                        call::<()>(c, F_TODrawChangeMacro2, &[win.into(), cur.into(), item.into()]);
                    } else if b0 == 9 {
                        if b1 >= 0xC0 {
                            let wi1 = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                            if c.int(win + msg::SHOWN_WORDS) != c.int(win + msg::DRAWN_WORDS) && wi1 == c.int(win + msg::SHOWN_WORDS) {
                                to_set_draw_info(c, cur, win, item);
                            }
                            let wi = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                            c.set_int(win + msg::WORD_INDEX, wi);
                        } else if c.int(win + msg::WORD_INDEX) >= c.int(win + msg::DRAWN_WORDS) {
                            to_set_draw_info(c, cur, win, item);
                        }
                    } else {
                        to_set_draw_info(c, cur, win, item);
                    }
                }
                3 => {
                    if c.u16(win + msg::ALBHED) == 0x4000 {
                        c.set_u8(item + text_item::F13, 0x56);
                    }
                    call::<()>(c, F_TODrawChangeMacro2, &[win.into(), cur.into(), item.into()]);
                }
                _ => {}
            }
            let cur = c.word(win + msg::CURSOR);
            let next = to_skip_code(c, cur);
            c.set_word(win + msg::CURSOR, next);
        }
        let shown = c.int(win + msg::SHOWN_WORDS);
        c.set_int(win + msg::DRAWN_WORDS, shown);
        copy_item(c, win + msg::NEXT_ITEM, item);
        0
    })
}

pub fn to_first_init_message_normal(c: &mut Ctx, win: u32) -> i32 {
    let id = get16(c, win + msg::ID);
    let text = c.word(win + msg::MESSAGE_START);
    let fm = get16(c, win + msg::FONT_MODE);
    call::<u32>(c, F__TOGetMessageWH, &[id.into(), text.into(), (win + msg::W).into(), (win + msg::H).into(), fm.into(), 0x100i32.into()]);
    0
}

pub fn to_set_new_page_message_normal(c: &mut Ctx, win: u32) -> i32 {
    if c.word(win + msg::TEXT) != 0 {
        let v = c.word(win + msg::TEXT) + 1;
        c.set_word(win + msg::PAGE_START, v);
    }
    let ps = c.word(win + msg::PAGE_START);
    let t = call::<u32>(c, F_TOGetPageEndAddress, &[ps.into()]);
    c.set_word(win + msg::TEXT, t);
    if c.word(win + msg::PRIMARY_END) != 0 {
        let v = c.word(win + msg::PRIMARY_END) + 1;
        c.set_word(win + msg::PRIMARY_PAGE, v);
    }
    let pp = c.word(win + msg::PRIMARY_PAGE);
    let e = call::<u32>(c, F_TOGetPageEndAddress, &[pp.into()]);
    c.set_word(win + msg::PRIMARY_END, e);
    if c.word(win + msg::ALTERNATE_END) != 0 {
        let v = c.word(win + msg::ALTERNATE_END) + 1;
        c.set_word(win + msg::ALTERNATE_PAGE, v);
    }
    let ap = c.word(win + msg::ALTERNATE_PAGE);
    let e = call::<u32>(c, F_TOGetPageEndAddress, &[ap.into()]);
    c.set_word(win + msg::ALTERNATE_END, e);
    c.set_int(win + msg::SHOWN_WORDS, 0);
    c.set_int(win + msg::DRAWN_WORDS, 0);
    let id = get16(c, win + msg::ID);
    let ps = c.word(win + msg::PAGE_START);
    let pw = call::<i32>(c, F_TOGetWordCount, &[id.into(), ps.into()]);
    c.set_int(win + msg::PAGE_WORDS, pw);
    if c.int(win + msg::SPEED) == 0 {
        let s = c.int(win + msg::SHOWN_WORDS).wrapping_add(1);
        c.set_int(win + msg::SHOWN_WORDS, s);
    }
    let fm = get16(c, win + msg::FONT_MODE);
    let ps = c.word(win + msg::PAGE_START);
    call::<u32>(c, F__TOGetMessageWH, &[id.into(), ps.into(), (win + msg::TEXT_W).into(), (win + msg::TEXT_H).into(), fm.into(), 1i32.into()]);
    let is_movie = call::<i32>(c, F_TOGetMessageWindowMode, &[]) == 1;
    let x = (get16(c, win + msg::X) + (get16(c, win + msg::W) - get16(c, win + msg::TEXT_W)) / 2) as i16 as i32;
    let y = if is_movie {
        1
    } else {
        (get16(c, win + msg::Y) + (get16(c, win + msg::H) - get16(c, win + msg::TEXT_H)) / 2) as i16 as i32
    };
    let tw = get16(c, win + msg::TEXT_W);
    let th = get16(c, win + msg::TEXT_H);
    call::<()>(c, F_TOSetRectDirect, &[(win + msg::BOX_X0).into(), x.into(), y.into(), tw.into(), th.into()]);
    if get16(c, win + msg::HAS_INPUT) == 1 {
        let ps = c.word(win + msg::PAGE_START);
        let fm = get16(c, win + msg::FONT_MODE);
        call::<()>(c, F__TOScanSelecterWH, &[id.into(), ps.into(), fm.into(), 1i32.into()]);
    }
    set16(c, win + msg::STATE, 1);
    set16(c, win + msg::STATUS, 1);
    let f7 = c.word(win + msg::FN + 28);
    c.set_word(win + msg::FN + 20, f7);
    copy_item(c, win + msg::PAGE_ITEM, win + msg::NEXT_ITEM);
    0
}

pub fn to_init_message_no_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    c.set_int(m + msg::SHOWN_WORDS, 0);
    let vm = call::<i32>(c, F_TOGetFFXVideoMode, &[]);
    if vm != 0 {
        c.set_int(m + msg::SPEED, 0x19);
    } else {
        c.set_int(m + msg::SPEED, 0x1E);
    }
    let id = get16(c, m + msg::ID);
    let ps = c.word(m + msg::PAGE_START);
    let pw = call::<i32>(c, F_TOGetWordCount, &[id.into(), ps.into()]);
    c.set_int(m + msg::PAGE_WORDS, pw);
    c.set_word(m + msg::FN + 24, F__TOInitMessageNoWaitNormal);
    0
}

pub fn to_open_message_no_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    set16(c, m + msg::STATE, 2);
    let pw = c.int(m + msg::PAGE_WORDS);
    c.set_int(m + msg::SHOWN_WORDS, pw);
    c.set_word(m + msg::FN + 20, F__TONopMessage);
    c.set_word(m + msg::FN + 28, F_TOTextScrollStepLang);
    0
}

pub fn to_wait_message_no_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    set16(c, m + msg::STATUS, 2);
    if c.u8(c.word(m + msg::TEXT)) == 0 {
        set16(c, m + msg::STATUS, 3);
    }
    c.set_word(m + msg::FN + 32, F__TOWaitMessageNoWaitNormal);
    0
}

pub fn to_close_message_no_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    set16(c, m + msg::STATE, 4);
    c.set_word(m + msg::FN + 36, F__TOCloseMessageNoWaitNormal);
    0
}

pub fn to_clear_message_no_wait_normal(c: &mut Ctx, m: u32) -> i32 {
    set16(c, m + msg::OPEN, 0);
    set16(c, m + msg::STATE, 0);
    0
}

pub fn to_draw_message_no_wait_normal(_c: &mut Ctx) -> i32 {
    0
}

pub fn to_first_init_message_namesp(c: &mut Ctx, win: u32) -> i32 {
    with_stack(c, 4, |c, sb| -> i32 {
        set16(c, win + msg::W, 0);
        set16(c, win + msg::H, 0);
        set16(c, win + msg::TEXT_W, 0);
        set16(c, win + msg::TEXT_H, 0);
        set16(c, sb, 0);
        set16(c, sb + 2, 0);
        let mut p = c.word(win + msg::MESSAGE_START);
        while c.u8(p) != 0 {
            let id = get16(c, win + msg::ID);
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            p = call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), sb.into(), (sb + 2).into(), fm.into(), (albhed | 3).into()]);
            let w0: i32;
            if get16(c, win + msg::CREDIT_NAME) == 1 {
                if get16(c, sb) > 0 {
                    let tw = call::<i32>(c, F_TOGetChangeMacroWidth, &[0i32.into(), g_TONameSeparatorMacro.into(), fm.into()]);
                    let v = get16(c, sb) + tw;
                    set16(c, sb, v);
                }
                w0 = get16(c, sb);
                set16(c, sb + 2, 0);
            } else {
                set16(c, sb + 2, 0);
                w0 = 0;
            }
            let id = get16(c, win + msg::ID);
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            p = call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), sb.into(), (sb + 2).into(), fm.into(), (albhed | 1).into()]);
            let w = get16(c, sb);
            if get16(c, win + msg::W) < w0 + w {
                set16(c, win + msg::W, w0 + w);
            }
            let h = get16(c, sb + 2);
            if get16(c, win + msg::H) < h {
                set16(c, win + msg::H, h);
            }
        }
        0
    })
}

pub fn to_init_message_wait_namesp(c: &mut Ctx, o: u32) -> i32 {
    c.set_int(o + msg::SHOWN_WORDS, 0);
    c.set_int(o + msg::REVEAL_TIME, 0);
    c.set_int(o + msg::WAIT, 0);
    let vm = call::<i32>(c, F_TOGetFFXVideoMode, &[]);
    if vm != 0 {
        c.set_int(o + msg::SPEED, 0x19);
    } else {
        c.set_int(o + msg::SPEED, 0x1E);
    }
    c.set_word(o + msg::FN + 24, F__TOInitMessageWaitNormal);
    for i in 0..4 {
        c.set_u8(o + msg::COLOR + i, 0x80);
    }
    set16(c, o + msg::STATUS, 1);
    0
}

pub fn to_text_scroll_step(c: &mut Ctx, m: u32) -> i32 {
    let v = clamp_0(c.int(m + msg::SHOWN_WORDS), c.int(m + msg::PAGE_WORDS));
    c.set_int(m + msg::SHOWN_WORDS, v);
    if c.int(m + msg::SHOWN_WORDS) >= c.int(m + msg::PAGE_WORDS) && c.int(m + msg::WAIT) == 0 {
        set16(c, m + msg::STATE, 2);
        set16(c, m + msg::STATUS, 2);
        if c.u8(c.word(m + msg::TEXT)) == 0 {
            set16(c, m + msg::STATUS, 3);
        }
        c.set_word(m + msg::FN + 20, F__TOWaitMessageWaitNormal);
        c.set_word(m + msg::FN + 28, F_TOTextScrollStep);
    }
    call::<()>(c, F_TOTextScrollTick, &[m.into()]);
    let v = clamp_0(c.int(m + msg::SHOWN_WORDS), c.int(m + msg::PAGE_WORDS));
    c.set_int(m + msg::SHOWN_WORDS, v);
    0
}

pub fn to_close_message_wait_namesp(c: &mut Ctx, m: u32) -> i32 {
    c.set_word(m + msg::FN + 36, F__TOCloseMessageWaitNormal);
    let a = c.u8(m + msg::COLOR + 3).wrapping_sub(0x10);
    c.set_u8(m + msg::COLOR + 3, a);
    set16(c, m + msg::STATE, 4);
    0
}

pub fn to_draw_movie_message_wait_namesp(c: &mut Ctx, win: u32) -> i32 {
    with_stack(c, 0x44, |c, base| {
        let p = base;
        let font_buf = base + 0x14;
        let albhed_buf = base + 0x34;
        let mut line: i32 = 0;
        let ps = c.word(win + msg::PAGE_START);
        c.set_word(win + msg::CURSOR, ps);
        copy_item(c, p, win + msg::PAGE_ITEM);
        let (b0, b1) = (c.word(win + msg::BOX_X0), c.word(win + msg::BOX_X1));
        c.set_word(p + text_item::BOX_X0, b0);
        c.set_word(p + text_item::BOX_X0 + 4, b1);
        let col = c.word(win + msg::COLOR);
        c.set_word(p + text_item::COL, col);
        let fm = c.u8(win + msg::FONT_MODE);
        c.set_u8(p + text_item::F12, fm);
        c.set_int(win + msg::WORD_INDEX, 0);
        let mut start_x = get16(c, win + msg::BOX_X0);
        while c.int(win + msg::WORD_INDEX) < c.int(win + msg::SHOWN_WORDS) {
            let cur = c.word(win + msg::CURSOR);
            match group_of(c.u8(cur)) {
                4 => {
                    let wi = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                    c.set_int(win + msg::WORD_INDEX, wi);
                    if c.int(win + msg::WAIT) == 0 && c.int(win + msg::SPEED) == 0 && c.int(win + msg::SHOWN_WORDS) < c.int(win + msg::PAGE_WORDS) {
                        let s = c.int(win + msg::SHOWN_WORDS).wrapping_add(1);
                        c.set_int(win + msg::SHOWN_WORDS, s);
                    }
                    let mut draw = true;
                    if line == 0 {
                        if get16(c, win + msg::CREDIT_NAME) != 1 {
                            draw = false;
                        } else {
                            if c.u16(win + msg::ALBHED) == 0x4000 {
                                c.set_u8(p + text_item::F13, 0);
                            }
                            call::<u32>(c, F_TOGetFontInfo, &[cur.into(), font_buf.into()]);
                        }
                    } else if c.u16(win + msg::ALBHED) == 0x4000 {
                        let cur = c.word(win + msg::CURSOR);
                        let r = to_conv_albhed_word(c, cur, albhed_buf);
                        match r {
                            0 | 1 => c.set_u8(p + text_item::F13, 0x60),
                            2 => c.set_u8(p + text_item::F13, 0x56),
                            _ => {}
                        }
                        call::<u32>(c, F_TOGetFontInfo, &[albhed_buf.into(), font_buf.into()]);
                    } else {
                        call::<u32>(c, F_TOGetFontInfo, &[cur.into(), font_buf.into()]);
                    }
                    if draw {
                        call::<()>(c, F_TOMakePktMovieFont1612, &[p.into(), font_buf.into()]);
                    }
                }
                1 => {
                    if line == 0 {
                        if get16(c, win + msg::CREDIT_NAME) == 1 && get16(c, win + msg::PREFIX_WORDS) > 0 {
                            call::<()>(c, F_TODrawChangeMacro2, &[win.into(), g_TONameSeparatorMacro.into(), p.into()]);
                        }
                        start_x = get16(c, p + text_item::BOX_X0);
                    } else {
                        set16(c, p + text_item::BOX_X0, start_x);
                        let y = get16(c, p + text_item::BOX_Y0) + 0x16;
                        set16(c, p + text_item::BOX_Y0, y);
                    }
                    line += 1;
                    if get16(c, win + msg::CENTERED) == 1 {
                        let next = c.word(win + msg::CURSOR) + 1;
                        to_align_message_center(c, win, next, p);
                    }
                }
                2 => {
                    let cur = c.word(win + msg::CURSOR);
                    if c.u8(cur) == 9 {
                        if c.u8(cur + 1) >= 0xC0 {
                            if c.int(win + msg::WORD_INDEX) >= c.int(win + msg::DRAWN_WORDS) {
                                to_set_draw_info(c, cur, win, p);
                                let v = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                                c.set_int(win + msg::WORD_INDEX, v);
                                c.set_int(win + msg::SHOWN_WORDS, v);
                            } else {
                                let wi = c.int(win + msg::WORD_INDEX).wrapping_add(1);
                                c.set_int(win + msg::WORD_INDEX, wi);
                            }
                        } else if c.int(win + msg::WORD_INDEX) >= c.int(win + msg::DRAWN_WORDS) {
                            to_set_draw_info(c, cur, win, p);
                        }
                    } else {
                        to_set_draw_info(c, cur, win, p);
                    }
                }
                3 => {
                    if line == 0 && get16(c, win + msg::CREDIT_NAME) == 0 {
                        let id = get16(c, win + msg::ID);
                        let cur = c.word(win + msg::CURSOR);
                        let n = call::<i32>(c, F_TOGetChangeMacroWordCount, &[id.into(), cur.into()]);
                        let v = c.int(win + msg::WORD_INDEX).wrapping_add(n);
                        c.set_int(win + msg::WORD_INDEX, v);
                    } else {
                        if c.u16(win + msg::ALBHED) == 0x4000 && line > 0 {
                            c.set_u8(p + text_item::F13, 0x56);
                        }
                        call::<()>(c, F_TODrawMovieChangeMacro2, &[win.into(), cur.into(), p.into()]);
                    }
                }
                _ => {}
            }
            let cur = c.word(win + msg::CURSOR);
            let next = to_skip_code(c, cur);
            c.set_word(win + msg::CURSOR, next);
        }
        let shown = c.int(win + msg::SHOWN_WORDS);
        c.set_int(win + msg::DRAWN_WORDS, shown);
        copy_item(c, win + msg::NEXT_ITEM, p);
        0
    })
}

pub fn to_set_new_page_message_namesp(c: &mut Ctx, win: u32) -> i32 {
    with_stack(c, 4, |c, sb| -> i32 {
        if c.word(win + msg::TEXT) != 0 {
            let v = c.word(win + msg::TEXT) + 1;
            c.set_word(win + msg::PAGE_START, v);
        }
        let ps = c.word(win + msg::PAGE_START);
        let t = call::<u32>(c, F_TOGetPageEndAddress, &[ps.into()]);
        c.set_word(win + msg::TEXT, t);
        let mut p = c.word(win + msg::PAGE_START);
        if c.word(win + msg::PRIMARY_END) != 0 {
            let v = c.word(win + msg::PRIMARY_END) + 1;
            c.set_word(win + msg::PRIMARY_PAGE, v);
        }
        let pp = c.word(win + msg::PRIMARY_PAGE);
        let e = call::<u32>(c, F_TOGetPageEndAddress, &[pp.into()]);
        c.set_word(win + msg::PRIMARY_END, e);
        if c.word(win + msg::ALTERNATE_END) != 0 {
            let v = c.word(win + msg::ALTERNATE_END) + 1;
            c.set_word(win + msg::ALTERNATE_PAGE, v);
        }
        let ap = c.word(win + msg::ALTERNATE_PAGE);
        let e = call::<u32>(c, F_TOGetPageEndAddress, &[ap.into()]);
        c.set_word(win + msg::ALTERNATE_END, e);
        let id = get16(c, win + msg::ID);
        let pw = call::<i32>(c, F_TOGetWordCountLimit, &[id.into(), p.into(), 3i32.into()]);
        set16(c, win + msg::PREFIX_WORDS, pw);
        let prefix = get16(c, win + msg::PREFIX_WORDS);
        set16(c, win + msg::TOTAL_WORDS, prefix);
        if get16(c, win + msg::PREFIX_WORDS) > 0 {
            let n = call::<i32>(c, F_TOGetWordCountLimit, &[id.into(), g_TONameSeparatorMacro.into(), 0i32.into()]);
            let v = get16(c, win + msg::TOTAL_WORDS) + n;
            set16(c, win + msg::TOTAL_WORDS, v);
        }
        if get16(c, win + msg::CREDIT_NAME) == 1 {
            set16(c, sb, 0);
            set16(c, sb + 2, 0);
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            p = call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), sb.into(), (sb + 2).into(), fm.into(), (albhed | 3).into()]);
            if get16(c, sb) > 0 {
                let fm = get16(c, win + msg::FONT_MODE);
                let tw = call::<i32>(c, F_TOGetChangeMacroWidth, &[id.into(), g_TONameSeparatorMacro.into(), fm.into()]);
                let v = get16(c, sb) + tw;
                set16(c, sb, v);
            }
            let w = get16(c, sb);
            set16(c, win + msg::PREFIX_WIDTH, w);
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), (win + msg::TEXT_W).into(), (win + msg::TEXT_H).into(), fm.into(), (albhed | 1).into()]);
            let v = get16(c, win + msg::TEXT_W) + get16(c, sb);
            set16(c, win + msg::TEXT_W, v);
            let total = get16(c, win + msg::TOTAL_WORDS);
            c.set_int(win + msg::SHOWN_WORDS, total);
        } else {
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            p = call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), sb.into(), (sb + 2).into(), fm.into(), (albhed | 3).into()]);
            let fm = get16(c, win + msg::FONT_MODE);
            let albhed = c.u16(win + msg::ALBHED) as i32;
            call::<u32>(c, F__TOGetMessageWH, &[id.into(), p.into(), (win + msg::TEXT_W).into(), (win + msg::TEXT_H).into(), fm.into(), (albhed | 1).into()]);
            let total = get16(c, win + msg::TOTAL_WORDS);
            c.set_int(win + msg::SHOWN_WORDS, total);
        }
        if c.int(win + msg::SPEED) == 0 {
            let s = c.int(win + msg::SHOWN_WORDS).wrapping_add(1);
            c.set_int(win + msg::SHOWN_WORDS, s);
        }
        c.set_int(win + msg::DRAWN_WORDS, 0);
        let ps = c.word(win + msg::PAGE_START);
        let pw = call::<i32>(c, F_TOGetWordCount, &[id.into(), ps.into()]);
        c.set_int(win + msg::PAGE_WORDS, pw);
        if get16(c, win + msg::CREDIT_NAME) == 1 && get16(c, win + msg::PREFIX_WORDS) > 0 {
            let addr = call::<u32>(c, F_TOGetChangeMacroAddress, &[0i32.into(), g_TONameSeparatorMacro.into()]);
            let n = call::<i32>(c, F_TOGetWordCount, &[0i32.into(), addr.into()]);
            let v = c.int(win + msg::PAGE_WORDS).wrapping_add(n);
            c.set_int(win + msg::PAGE_WORDS, v);
        }
        if get16(c, win + msg::PREFIX_WORDS) > 0 {
            let cnt = if get16(c, win + msg::CREDIT_NAME) == 1 {
                get16(c, win + msg::TOTAL_WORDS)
            } else {
                get16(c, win + msg::PREFIX_WORDS)
            };
            if c.int(win + msg::PAGE_WORDS) == cnt {
                set16(c, win + msg::HIDDEN, 1);
            }
        }
        let x = (get16(c, win + msg::X) + (get16(c, win + msg::W) - get16(c, win + msg::TEXT_W)) / 2) as i16 as i32;
        let y = (get16(c, win + msg::Y) + (get16(c, win + msg::H) - get16(c, win + msg::TEXT_H)) / 2) as i16 as i32;
        let tw = get16(c, win + msg::TEXT_W);
        let th = get16(c, win + msg::TEXT_H);
        call::<()>(c, F_TOSetRectDirect, &[(win + msg::BOX_X0).into(), x.into(), y.into(), tw.into(), th.into()]);
        if get16(c, win + msg::TOTAL_WORDS) > 0 {
            set16(c, win + msg::CENTERED, 0);
        }
        if get16(c, win + msg::HAS_INPUT) == 1 && get16(c, win + msg::INPUT_MODE) > 0 {
            let ps = c.word(win + msg::PAGE_START);
            let fm = get16(c, win + msg::FONT_MODE);
            call::<()>(c, F__TOScanSelecterWH, &[id.into(), ps.into(), fm.into(), 1i32.into()]);
        }
        set16(c, win + msg::STATE, 1);
        set16(c, win + msg::STATUS, 1);
        let f7 = c.word(win + msg::FN + 28);
        c.set_word(win + msg::FN + 20, f7);
        copy_item(c, win + msg::PAGE_ITEM, win + msg::NEXT_ITEM);
        0
    })
}

pub fn to_align_message_center(c: &mut Ctx, win: u32, text: u32, out: u32) {
    with_stack(c, 4, |c, size| {
        let id = get16(c, win + msg::ID);
        let fm = get16(c, win + msg::FONT_MODE);
        call::<u32>(c, F__TOGetMessageWH, &[id.into(), text.into(), size.into(), (size + 2).into(), fm.into(), 0x103i32.into()]);
        let v = get16(c, win + msg::BOX_X0) + (get16(c, win + msg::BOX_X1) - get16(c, win + msg::BOX_X0) - get16(c, size)) / 2;
        set16(c, out + text_item::BOX_X0, v);
    });
}

pub fn to_align_message_left(c: &mut Ctx, win: u32, _unused: i32, out: u32) {
    let v = get16(c, win + msg::BOX_X0);
    set16(c, out + text_item::BOX_X0, v);
}

pub fn to_align_message_right(c: &mut Ctx, win: u32, text: u32, out: u32) {
    with_stack(c, 4, |c, size| {
        let id = get16(c, win + msg::ID);
        let fm = get16(c, win + msg::FONT_MODE);
        call::<u32>(c, F__TOGetMessageWH, &[id.into(), text.into(), size.into(), (size + 2).into(), fm.into(), 3i32.into()]);
        let v = get16(c, win + msg::BOX_X1) - get16(c, size);
        set16(c, out + text_item::BOX_X0, v);
    });
}

game! {
    F_TOGetFFXToAlbhedTblAdrs => to_get_ffx_to_albhed_tbl_adrs() -> u32;
    F_TOConvAlbhedWord => to_conv_albhed_word(u32, u32) -> i32;
    F_TOSetAlbhedFlg => to_set_albhed_flg(i32);
    F_TOGetAlbhedFlg => to_get_albhed_flg() -> i32;
    F_TOMesTextGetBuildDateString => to_mes_text_get_build_date_string() -> u32;
    F_TOGetGroup => to_get_group(u8) -> i32;
    F_TOSkipCode => to_skip_code(u32) -> u32;
    F_TOScanDrawInfo => to_scan_draw_info(u32, u32, u32);
    F_TOSetDrawInfo => to_set_draw_info(u32, u32, u32);
    F_TOInitMessageCallBack => to_init_message_call_back(u32);
    F__TONopMessage => to_nop_message(u32) -> i32;
    F__TOShiftUpMessageRestart => to_shift_up_message_restart(u32) -> i32;
    F__TOInitMessageWaitNormal => to_init_message_wait_normal(u32) -> i32;
    F_TOTextScrollStepLang => to_text_scroll_step_lang(u32) -> i32;
    F__TOWaitMessageWaitNormal => to_wait_message_wait_normal(u32) -> i32;
    F__TOCloseMessageWaitNormal => to_close_message_wait_normal(u32) -> i32;
    F__TOClearMessageWaitNormal => to_clear_message_wait_normal(u32) -> i32;
    F__TODrawMessageWaitNormal => to_draw_message_wait_normal(u32) -> i32;
    F_TOFirstInitMessageNormal => to_first_init_message_normal(u32) -> i32;
    F__TOSetNewPageMessageNormal => to_set_new_page_message_normal(u32) -> i32;
    F__TOInitMessageNoWaitNormal => to_init_message_no_wait_normal(u32) -> i32;
    F__TOOpenMessageNoWaitNormal => to_open_message_no_wait_normal(u32) -> i32;
    F__TOWaitMessageNoWaitNormal => to_wait_message_no_wait_normal(u32) -> i32;
    F__TOCloseMessageNoWaitNormal => to_close_message_no_wait_normal(u32) -> i32;
    F__TOClearMessageNoWaitNormal => to_clear_message_no_wait_normal(u32) -> i32;
    F__TODrawMessageNoWaitNormal => to_draw_message_no_wait_normal() -> i32;
    F__TOFirstInitMessageNamesp => to_first_init_message_namesp(u32) -> i32;
    F__TOInitMessageWaitNamesp => to_init_message_wait_namesp(u32) -> i32;
    F_TOTextScrollStep => to_text_scroll_step(u32) -> i32;
    F__TOCloseMessageWaitNamesp => to_close_message_wait_namesp(u32) -> i32;
    F__TODrawMovieMessageWaitNamesp => to_draw_movie_message_wait_namesp(u32) -> i32;
    F__TOSetNewPageMessageNamesp => to_set_new_page_message_namesp(u32) -> i32;
    F_TOAlignMessageCenter => to_align_message_center(u32, u32, u32);
    F_TOAlignMessageLeft => to_align_message_left(u32, i32, u32);
    F_TOAlignMessageRight => to_align_message_right(u32, u32, u32);
}
