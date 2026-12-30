//! Turns values into the message bytes of the FFX text, and drives the number and choice inputs of the message windows.
use crate::prelude::*;

const MESSAGE_INPUT_NUMBER: i32 = 2;

mod msg_window {
    pub const INPUT_MODE: u32 = 0x1c;
}

mod msg_input {
    pub const STATE: u32 = 0x1;
    pub const CURSOR: u32 = 0x2;
    pub const CANCEL_CURSOR: u32 = 0x3;
    pub const FIRST: u32 = 0x4;
    pub const LIMIT: u32 = 0x5;
    pub const REQUIRED_CHOICES: u32 = 0x6;
    pub const CHOICE_COUNT: u32 = 0x7;
    pub const VALUE: u32 = 0xc;
    pub const INITIAL_VALUE: u32 = 0x10;
    pub const CHOICES: u32 = 0x18;
    pub const ENTRIES: u32 = 0x38;
}

mod entry {
    pub const FLAG: u32 = 0x0;
    pub const WIDTH: u32 = 0x2;
    pub const X: u32 = 0x4;
    pub const Y: u32 = 0x6;
    pub const SIZE: u32 = 0x8;
}

mod pad {
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
}

fn input_of(c: &Ctx, id: i32) -> u32 {
    c.word(g_TOMsgSelects + (id as u32).wrapping_mul(4))
}

fn window_of(c: &Ctx, id: i32) -> u32 {
    c.word(g_TOMsgWindows + (id as u32).wrapping_mul(4))
}

fn pow10(c: &Ctx, i: i32) -> i32 {
    c.int(g_TOPowersOfTen + (i as u32).wrapping_mul(4))
}

/// C division; a zero divisor gives the result of the R5900 divider.
fn c_div(a: i32, b: i32) -> i32 {
    if b == 0 {
        if a < 0 { 1 } else { -1 }
    } else {
        a.wrapping_div(b)
    }
}

/// C remainder; a zero divisor gives the dividend, as on the R5900.
fn c_rem(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { a.wrapping_rem(b) }
}

fn click(c: &mut Ctx, sound: u32) {
    call::<()>(c, F_SndPlayClick, &[sound.into()]);
}

pub fn to_value_to_mes_font_l(c: &mut Ctx, val: i32, out: u32, width: i32) {
    with_stack(c, 16, |c, fmt| {
        with_stack(c, 32, |c, buf| {
            if width > 0 {
                call::<i32>(c, F_sprintf, &[fmt.into(), g_TOValueWidthFmtFmt.into(), width.into()]);
                call::<i32>(c, F_sprintf, &[buf.into(), fmt.into(), val.into()]);
            } else {
                call::<i32>(c, F_sprintf, &[buf.into(), g_TOValueToMesFmt.into(), val.into()]);
            }
            let mut dst = out;
            let mut i: i32 = 0;
            while (i as u32) < (call::<i32>(c, F_strlen, &[buf.into()]) as u32) {
                let ch = c.i8(buf.wrapping_add(i as u32)) as i32;
                if ch >= '0' as i32 && ch <= '9' as i32 {
                    c.set_u8(dst, ch as u8);
                    dst = dst.wrapping_add(1);
                } else if ch == ' ' as i32 {
                    let v = if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 {
                        if call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 { 0x5E } else { 0xFE }
                    } else {
                        0xFE
                    };
                    c.set_u8(dst, v);
                    dst = dst.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            c.set_u8(dst, 0);
        })
    })
}

pub fn to_int_to_mes(c: &mut Ctx, val: i32, dst: u32, width: i32, mode: i32) -> i32 {
    let val = if val < 0 { 0 } else { val };
    with_stack(c, 16, |c, buf| {
        let mut val = val;
        let mut dst = dst;
        if mode == 0 {
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOValueToMesFmt.into(), val.into()]);
            let mut len = call::<i32>(c, F_strlen, &[buf.into()]);
            if len > width {
                let max = pow10(c, width);
                val = c_rem(val, max);
                call::<i32>(c, F_sprintf, &[buf.into(), g_TOValueToMesFmt.into(), val.into()]);
                len = call::<i32>(c, F_strlen, &[buf.into()]);
            }
            while len < width {
                let v = if call::<i32>(c, F_TOGetFFXLang, &[]) == 0 && call::<i32>(c, F_MsGetSaveConfigEnglish, &[]) == 0 {
                    0x5D
                } else {
                    0xFE
                };
                c.set_u8(dst, v);
                dst = dst.wrapping_add(1);
                len = len.wrapping_add(1);
            }
            let mut i = len.wrapping_sub(width);
            while i < len {
                let ch = c.u8(buf.wrapping_add(i as u32));
                c.set_u8(dst, ch);
                dst = dst.wrapping_add(1);
                i = i.wrapping_add(1);
            }
        }
        if mode == 1 {
            let max = pow10(c, width).wrapping_sub(1);
            val = if val > max { max } else if val < 0 { 0 } else { val };
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOValueToMesFmt.into(), val.into()]);
            let mut len = call::<i32>(c, F_strlen, &[buf.into()]);
            while len < width {
                c.set_u8(dst, b'0');
                dst = dst.wrapping_add(1);
                len = len.wrapping_add(1);
            }
            for i in 0..len {
                let ch = c.u8(buf.wrapping_add(i as u32));
                c.set_u8(dst, ch);
                dst = dst.wrapping_add(1);
            }
        }
        c.set_u8(dst, 0);
        val
    })
}

pub fn to_set_message_choice(c: &mut Ctx, id: i32, count: i32, x: i32, y: i32, width: i32) {
    let win = window_of(c, id);
    c.set_u16(win + msg_window::INPUT_MODE, MESSAGE_INPUT_NUMBER as u16);
    let sel = input_of(c, id);
    c.set_u8(sel + msg_input::STATE, 0);
    c.set_u8(sel + msg_input::FIRST, 0);
    c.set_u8(sel + msg_input::LIMIT, count as u8);
    let cur = c.i8(sel + msg_input::CURSOR) as i32;
    let cur = if cur > count.wrapping_sub(1) { count.wrapping_sub(1) } else if cur < 0 { 0 } else { cur };
    c.set_u8(sel + msg_input::CURSOR, cur as u8);
    let cancel = c.i8(sel + msg_input::CANCEL_CURSOR) as i32;
    let cancel = if cancel > count.wrapping_sub(1) { count.wrapping_sub(1) } else if cancel < 0 { 0 } else { cancel };
    c.set_u8(sel + msg_input::CANCEL_CURSOR, cancel as u8);
    let width = c_div(width, count);
    let mut x = x;
    for i in 0..count {
        let e = sel + msg_input::ENTRIES + (i as u32).wrapping_mul(entry::SIZE);
        c.set_u16(e + entry::FLAG, 1);
        c.set_u16(e + entry::WIDTH, width as u16);
        c.set_u16(e + entry::X, x as u16);
        c.set_u16(e + entry::Y, y as u16);
        x = x.wrapping_add(width);
    }
}

pub fn to_get_message_input_value(c: &mut Ctx, i: i32) -> i32 {
    let sel = input_of(c, i);
    c.int(sel + msg_input::VALUE)
}

pub fn to_func_pad_message_new_page(c: &mut Ctx, id: i32) {
    if (c.u16(g_TOMenuPadTrigger) & 0x20) != 0 {
        call::<()>(c, F_TOSetNewPageMessage, &[id.into()]);
    }
}

pub fn to_func_pad_message_select(c: &mut Ctx, id: i32) {
    let sel = input_of(c, id);
    let previous = c.i8(sel + msg_input::CURSOR) as i32;
    if (c.u16(toPad + pad::TRIGGER) & 0x40) != 0 {
        let cur = c.i8(sel + msg_input::CURSOR) as i32;
        let cancel = c.i8(sel + msg_input::CANCEL_CURSOR) as i32;
        if cur != cancel {
            c.set_u8(sel + msg_input::CURSOR, cancel as u8);
            click(c, 4);
        }
        return;
    }
    if (c.u16(toPad + pad::TRIGGER) & 0x20) != 0 {
        let count = c.i8(sel + msg_input::CHOICE_COUNT) as i32;
        let cur = c.i8(sel + msg_input::CURSOR);
        c.set_u8(sel + msg_input::CHOICES + (count as u32), cur as u8);
        let new_count = count.wrapping_add(1) as i8;
        c.set_u8(sel + msg_input::CHOICE_COUNT, new_count as u8);
        if new_count as i32 == c.i8(sel + msg_input::REQUIRED_CHOICES) as i32 {
            c.set_u8(sel + msg_input::STATE, 2);
        }
        click(c, 1);
        return;
    }
    let repeat = c.u16(toPad + pad::REPEAT);
    let limit = c.i8(sel + msg_input::LIMIT) as i32;
    let first = c.i8(sel + msg_input::FIRST) as i32;
    let mut cur = c.i8(sel + msg_input::CURSOR);
    if (repeat & 0x6000) != 0 {
        cur = cur.wrapping_add(1);
    }
    if (repeat & 0x9000) != 0 {
        cur = cur.wrapping_sub(1);
    }
    if cur as i32 >= limit {
        cur = first as i8;
    }
    if (cur as i32) < first {
        cur = limit.wrapping_sub(1) as i8;
    }
    c.set_u8(sel + msg_input::CURSOR, cur as u8);
    if cur as i32 != previous {
        click(c, 1);
    }
}

pub fn to_func_pad_message_input_value(c: &mut Ctx, id: i32) {
    let sel = input_of(c, id);
    let mut digits = [0i8; 16];
    let mut val = c.int(sel + msg_input::VALUE);
    for i in (0..8i32).rev() {
        let p = pow10(c, i);
        digits[i as usize] = c_div(val, p) as i8;
        val = c_rem(val, p);
    }
    let repeat = c.u16(toPad + pad::REPEAT);
    let limit = c.i8(sel + msg_input::LIMIT) as i32;
    let first = c.i8(sel + msg_input::FIRST) as i32;
    let mut cur = c.i8(sel + msg_input::CURSOR);
    if (repeat & 0x2000) != 0 {
        cur = cur.wrapping_add(1);
        c.set_u8(sel + msg_input::CURSOR, cur as u8);
        click(c, 1);
    }
    if (repeat & 0x8000) != 0 {
        cur = cur.wrapping_sub(1);
        c.set_u8(sel + msg_input::CURSOR, cur as u8);
        click(c, 1);
    }
    if (repeat & 0x1000) != 0 {
        let pos = cur as i32 + 1;
        let idx = limit.wrapping_sub(pos);
        let digit = digits.get(idx as usize).copied().unwrap_or(0);
        let step = pow10(c, idx);
        let v = c.int(sel + msg_input::VALUE);
        if digit == 9 {
            c.set_int(sel + msg_input::VALUE, v.wrapping_sub(step.wrapping_mul(9)));
        } else {
            c.set_int(sel + msg_input::VALUE, v.wrapping_add(step));
        }
        click(c, 1);
    }
    if (repeat & 0x4000) != 0 {
        let pos = cur as i32 + 1;
        let idx = limit.wrapping_sub(pos);
        let digit = digits.get(idx as usize).copied().unwrap_or(0);
        let step = pow10(c, idx);
        let v = c.int(sel + msg_input::VALUE);
        if digit == 0 {
            c.set_int(sel + msg_input::VALUE, v.wrapping_add(step.wrapping_mul(9)));
        } else {
            c.set_int(sel + msg_input::VALUE, v.wrapping_sub(step));
        }
        click(c, 1);
    }
    let cur32 = cur as i32;
    let clamped = if cur32 > limit.wrapping_sub(1) {
        cur32.wrapping_sub(limit.wrapping_sub(first)) as i8
    } else if cur32 < first {
        cur32.wrapping_add(limit.wrapping_sub(first)) as i8
    } else {
        cur
    };
    c.set_u8(sel + msg_input::CURSOR, clamped as u8);
    if (c.u16(toPad + pad::TRIGGER) & 0x40) != 0 {
        let cancel = c.i8(sel + msg_input::CANCEL_CURSOR);
        c.set_u8(sel + msg_input::CURSOR, cancel as u8);
        let initial = c.int(sel + msg_input::INITIAL_VALUE);
        c.set_int(sel + msg_input::VALUE, initial);
        click(c, 4);
    }
    if (c.u16(toPad + pad::TRIGGER) & 0x20) != 0 {
        c.set_u8(sel + msg_input::STATE, 2);
        click(c, 1);
    }
}

pub fn to_is_message_status3_pressed(c: &mut Ctx, a: i32) -> i32 {
    let a = call::<i32>(c, F_TOGetMessageStatus, &[a.into()]);
    if a == 3 && (c.u16(g_TOMenuPadTrigger) & 0x20) != 0 {
        return 1;
    }
    0
}

pub fn to_get_message7_decided_cursor(c: &mut Ctx) -> i32 {
    if call::<i32>(c, F_TOGetTableKind, &[7i32.into()]) == 2 {
        return c.i8(g_TOMsgSelectBufA7Cursor) as i32;
    }
    -1
}

game! {
    F_TOValueToMesFontL => to_value_to_mes_font_l(i32, u32, i32);
    F_TOIntToMes => to_int_to_mes(i32, u32, i32, i32) -> i32;
    F_TOSetMessageChoice => to_set_message_choice(i32, i32, i32, i32, i32);
    F_TOGetMessageInputValue => to_get_message_input_value(i32) -> i32;
    F_TOFuncPadMessageNewPage => to_func_pad_message_new_page(i32);
    F_TOFuncPadMessageSelect => to_func_pad_message_select(i32);
    F_TOFuncPadMessageInputValue => to_func_pad_message_input_value(i32);
    F_TOIsMessageStatus3Pressed => to_is_message_status3_pressed(i32) -> i32;
    F_TOGetMessage7DecidedCursor => to_get_message7_decided_cursor() -> i32;
}
