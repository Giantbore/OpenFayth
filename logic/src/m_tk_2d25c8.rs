//! Pad controller layer: button maps, per-port controller state, history ring, and the libpad scan.
use crate::prelude::*;

/// TkControler (0xc0 bytes).
mod ctl {
    pub const RING: u32 = 0x00;
    pub const ID: u32 = 0x80;
    pub const RESULT: u32 = 0x81;
    pub const PRESS: u32 = 0x82;
    pub const INFO_WAIT: u32 = 0x83;
    pub const ANALOG: u32 = 0x84;
    pub const REPT_DELAY: u32 = 0x94;
    pub const REPT_RATE: u32 = 0x96;
    pub const BUTTONS: u32 = 0x98;
    pub const BUTTONS_STICK: u32 = 0x9a;
    pub const HEAD: u32 = 0x9c;
    pub const ACTUATOR_MODE: u32 = 0x9d;
    pub const ENABLED: u32 = 0x9e;
    pub const STATE: u32 = 0x9f;
    pub const REP_CNT: u32 = 0xa0;
    pub const ACT_ALIGN: u32 = 0xb0;
    pub const ACT_SHIFT: u32 = 0xb6;
    pub const ACT_DIRECT: u32 = 0xb8;
    pub const ACTUATOR: u32 = 0xbe;
    pub const SIZE: u32 = 0xc0;
}

/// TkControlerHist (0x20 bytes), one entry of the ring.
mod hist {
    pub const ID: u32 = 0x00;
    pub const PRESS: u32 = 0x01;
    pub const BUTTONS: u32 = 0x02;
    pub const HELD: u32 = 0x04;
    pub const TRIG: u32 = 0x06;
    pub const TRIG_R: u32 = 0x08;
    pub const REPT: u32 = 0x0a;
    pub const ANALOG: u32 = 0x0c;
    pub const REPT2: u32 = 0x1c;
    pub const BUTTONS_STICK: u32 = 0x1e;
    pub const SIZE: u32 = 0x20;
}

fn at(base: u32, off: u32) -> u32 {
    base.wrapping_add(off)
}

/// `&g_TkControlerPads[a][b]`
fn pad_at(a: i32, b: i32) -> u32 {
    g_TkControlerPads.wrapping_add((a as u32).wrapping_add(b as u32).wrapping_mul(ctl::SIZE))
}

/// `g_TkPadButtonMap[a][b]`, 16 bytes each.
fn button_map_at(a: i32, b: i32) -> u32 {
    g_TkPadButtonMap.wrapping_add((a as u32).wrapping_add(b as u32).wrapping_mul(16))
}

/// `g_TkPadInfo[a][b]`, 32 bytes each.
fn pad_info_at(a: i32, b: i32) -> u32 {
    g_TkPadInfo.wrapping_add((a as u32).wrapping_add(b as u32).wrapping_mul(32))
}

/// `&g_TkPadBuffers[a][b]`, 0x100 bytes each.
fn pad_buffer_at(a: i32, b: i32) -> u32 {
    g_TkPadBuffers.wrapping_add((a as u32).wrapping_add(b as u32).wrapping_mul(0x100))
}

/// `&g_TkControlerOpenMask[i]`
fn open_mask_at(i: i32) -> u32 {
    g_TkControlerOpenMask.wrapping_add((i as u32).wrapping_mul(4))
}

fn fill_analog(c: &mut Ctx, base: u32) {
    for i in 0..4u32 {
        c.set_u8(at(base, i), 0x80);
    }
    for i in 4..12u32 {
        c.set_u8(at(base, i), 0);
    }
    for i in 12..16u32 {
        c.set_u8(at(base, i), 0x80);
    }
}

/// Pad_RepeatButtons is not ported (inline assembly): it runs as the original code.
fn repeat_buttons(c: &mut Ctx, p: u32, entry: u32, arg2: i32, arg3: i32, arg4: i32) -> i32 {
    call::<i32>(c, F_Pad_RepeatButtons, &[p.into(), entry.into(), arg2.into(), arg3.into(), arg4.into()])
}

pub fn tk_set_pad_button_map(c: &mut Ctx, a: i32, b: i32, k: i32, d: i32) {
    let addr = button_map_at(a, b).wrapping_add(k as u32);
    c.set_u8(addr, d as u8);
}

pub fn tk_find_pad_button(c: &mut Ctx, a: i32, b: i32, k: i32) -> i32 {
    let target = c.u8(g_TkPadButtonBitTable.wrapping_add(k as u32));
    for i in 0..16u32 {
        if c.u8(at(button_map_at(a, b), i)) == target {
            return i as i32;
        }
    }
    -1
}

pub fn tk_get_controler_bind_analog_index(c: &mut Ctx, a: i32, b: i32, k: i32) -> i32 {
    if k < 4 {
        return k;
    }
    if k >= 12 {
        return k;
    }
    let k = k - 4;
    let v = tk_find_pad_button(c, a, b, k);
    if v < 0 {
        call::<i32>(c, F_printf, &[g_TkPadIllegalControllerFmt.into(), k.into()]);
        return 0;
    }
    let mut i: i32 = 0;
    let mut p = g_TkPadButtonBitTable;
    loop {
        let entry = c.u8(p) as i8 as i32;
        p = p.wrapping_add(1);
        if v == entry {
            return i.wrapping_add(4);
        }
        i = i.wrapping_add(1);
    }
}

pub fn tk_get_controler_bind(c: &mut Ctx, a: i32, b: i32, mask_arg: i32) -> i32 {
    let mask = mask_arg as u16;
    let map = button_map_at(a, b);
    let mut v: u16 = 0;
    for i in 0..16u32 {
        if ((mask as u32).wrapping_shr(i) & 1) != 0 {
            let bit = 1i32.wrapping_shl(c.u8(at(map, i)) as u32);
            v |= bit as u16;
        }
    }
    v as i32
}

pub fn pad_get_frame(c: &mut Ctx, a: i32, b: i32, k: i32) -> u32 {
    let p = pad_at(a, b);
    let head = c.u8(at(p, ctl::HEAD)) as i32;
    let idx = head.wrapping_add(k) & 3;
    at(p, (idx as u32).wrapping_mul(hist::SIZE))
}

pub fn tk_set_controler_pad_actuator_mode(c: &mut Ctx, a: i32, b: i32, v: i32) {
    let p = pad_at(a, b);
    c.set_u8(at(p, ctl::ACTUATOR_MODE), v as u8);
}

pub fn tk_get_controler_actuator_mode(c: &mut Ctx, a: i32, b: i32) -> u8 {
    let p = pad_at(a, b);
    c.u8(at(p, ctl::ACTUATOR_MODE))
}

pub fn tk_get_controler_actuator_count(c: &mut Ctx, a: i32, b: i32) -> i32 {
    let p = pad_at(a, b);
    let mut v: i32 = 0;
    if c.u8(at(p, ctl::STATE)) == 5 {
        v = (c.u8(at(p, ctl::ACT_SHIFT)) != 8) as i32;
        if c.u8(at(p, ctl::ACT_SHIFT + 1)) != 8 {
            v += 1;
        }
    }
    v
}

pub fn pad_set_actuator_fe(c: &mut Ctx, a: i32, b: i32, v: i32) {
    let p = pad_at(a, b);
    c.set_u8(at(p, ctl::ACTUATOR), v as u8);
}

pub fn pad_set_actuator_ff(c: &mut Ctx, a: i32, b: i32, v: i32) {
    let p = pad_at(a, b);
    c.set_u8(at(p, ctl::ACTUATOR + 1), v as u8);
}

pub fn tk_get_controler_id(c: &mut Ctx, a: i32, b: i32) -> u8 {
    let p = pad_at(a, b);
    c.u8(at(p, ctl::ID))
}

pub fn tk_get_controler_press(c: &mut Ctx, a: i32, b: i32) -> u8 {
    let p = pad_at(a, b);
    c.u8(at(p, ctl::PRESS))
}

pub fn tk_get_controler_id_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u8 {
    let f = pad_get_frame(c, a, b, k);
    c.u8(at(f, hist::ID))
}

pub fn tk_get_controler_press_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u8 {
    let f = pad_get_frame(c, a, b, k);
    c.u8(at(f, hist::PRESS))
}

pub fn tk_get_controler_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> i32 {
    let f = pad_get_frame(c, a, b, k);
    c.u16(at(f, hist::HELD)) as i32
}

pub fn tk_clear_controler_hist(c: &mut Ctx, a: i32, b: i32, k: i32) {
    let s = pad_get_frame(c, a, b, k);
    c.set_u16(at(s, hist::HELD), 0);
    c.set_u16(at(s, hist::TRIG), 0);
    c.set_u16(at(s, hist::REPT), 0);
    c.set_u16(at(s, hist::REPT2), 0);
}

pub fn tk_get_controler_rept_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u16 {
    let f = pad_get_frame(c, a, b, k);
    c.u16(at(f, hist::REPT))
}

pub fn tk_get_controler_rept2_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u16 {
    let f = pad_get_frame(c, a, b, k);
    c.u16(at(f, hist::REPT2))
}

pub fn tk_get_controler_trig_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u16 {
    let f = pad_get_frame(c, a, b, k);
    c.u16(at(f, hist::TRIG))
}

pub fn tk_get_controler_trig_r_hist(c: &mut Ctx, a: i32, b: i32, k: i32) -> u16 {
    let f = pad_get_frame(c, a, b, k);
    c.u16(at(f, hist::TRIG_R))
}

pub fn tk_get_controler_analog_hist(c: &mut Ctx, a: i32, b: i32, idx: i32, k: i32) -> u8 {
    let f = pad_get_frame(c, a, b, k);
    c.u8(at(at(f, hist::ANALOG), idx as u32))
}

pub fn tk_get_controler_analog(c: &mut Ctx, a: i32, b: i32, idx: i32) -> u8 {
    let p = pad_at(a, b);
    c.u8(at(at(p, ctl::ANALOG), idx as u32))
}

pub fn pad_reset_analog_at0c(c: &mut Ctx, e: u32) {
    fill_analog(c, at(e, hist::ANALOG));
}

pub fn pad_reset_analog(c: &mut Ctx, p: u32) {
    fill_analog(c, at(p, ctl::ANALOG));
}

pub fn pad_reset_work(c: &mut Ctx, e: u32) {
    c.set_u8(at(e, hist::ID), 0xff);
    c.set_u16(at(e, hist::HELD), 0);
    c.set_u16(at(e, hist::TRIG), 0);
    c.set_u16(at(e, hist::TRIG_R), 0);
    c.set_u16(at(e, hist::REPT), 0);
    c.set_u16(at(e, hist::REPT2), 0);
    pad_reset_analog_at0c(c, e);
}

pub fn pad_reset_mode(c: &mut Ctx, p: u32) {
    c.set_u8(at(p, ctl::ACT_SHIFT), 8);
    c.set_u8(at(p, ctl::ACT_SHIFT + 1), 8);
}

pub fn op_slot_bytes_reset(c: &mut Ctx, p: u32) {
    c.set_u8(at(p, ctl::ACTUATOR), 0);
    c.set_u8(at(p, ctl::ACTUATOR + 1), 0);
    c.set_u8(at(p, ctl::ACT_SHIFT), 8);
    c.set_u8(at(p, ctl::ACT_SHIFT + 1), 8);
    for i in 0..6u32 {
        c.set_u8(at(p, ctl::ACT_ALIGN + i), 0xff);
        c.set_u8(at(p, ctl::ACT_DIRECT + i), 0);
    }
}

pub fn pad_reset_slots(c: &mut Ctx, p: u32) {
    let mut e = at(p, ctl::RING);
    for _ in 0..4 {
        pad_reset_work(c, e);
        c.set_u16(at(e, hist::BUTTONS), 0);
        c.set_u16(at(e, hist::BUTTONS_STICK), 0);
        e = e.wrapping_add(hist::SIZE);
    }
}

pub fn pad_update_analog(c: &mut Ctx, p: u32, buf: u32, buttons: u16) {
    let mut src = buf.wrapping_add(4);
    let mut rem = c.u8(at(buf, 1)) as i32;
    let ty = (rem as u32) >> 4;
    rem &= 0xf;
    rem <<= 1;
    rem -= 2;
    if rem == 0 {
        rem = -1;
    }
    pad_reset_analog(c, p);
    if ty != 5 && ty != 7 {
        return;
    }
    let mut i: i32 = 0;
    while rem > 0 && i < 4 {
        let v = c.u8(src);
        src = src.wrapping_add(1);
        c.set_u8(at(p, ctl::ANALOG + i as u32), v);
        rem -= 1;
        i += 1;
    }
    let dpad = src;
    src = src.wrapping_add(4);
    if rem > 0 {
        let mut i: i32 = 0;
        while rem > 0 && i < 8 {
            let sh = c.u8(g_TkPadButtonBitTable.wrapping_add(i as u32)) as u32;
            if ((buttons as u32).wrapping_shr(sh) & 1) != 0 {
                let v = c.u8(src);
                c.set_u8(at(p, ctl::ANALOG + (i + 4) as u32), v);
            }
            rem -= 1;
            i += 1;
            src = src.wrapping_add(1);
        }
    } else {
        for i in 0..8u32 {
            let sh = c.u8(at(g_TkPadButtonBitTable, i)) as u32;
            if ((buttons as u32).wrapping_shr(sh) & 1) != 0 {
                c.set_u8(at(p, ctl::ANALOG + 4 + i), 0x3f);
            }
        }
    }
    if rem > 0 {
        if (buttons & 0x2000) != 0 {
            let v = c.u8(dpad) as i32;
            c.set_u8(at(p, ctl::ANALOG + 12), ((v >> 1) - 0x80) as u8);
        }
        if (buttons & 0x8000) != 0 {
            let v = c.u8(at(dpad, 1)) as i32;
            c.set_u8(at(p, ctl::ANALOG + 12), (0x7f - (v >> 1)) as u8);
        }
        if (buttons & 0x1000) != 0 {
            let v = c.u8(at(dpad, 2)) as i32;
            c.set_u8(at(p, ctl::ANALOG + 13), (0x7f - (v >> 1)) as u8);
        }
        if (buttons & 0x4000) != 0 {
            let v = c.u8(at(dpad, 3)) as i32;
            c.set_u8(at(p, ctl::ANALOG + 13), ((v >> 1) - 0x80) as u8);
        }
    } else {
        if (buttons & 0x2000) != 0 {
            c.set_u8(at(p, ctl::ANALOG + 12), 0xbf);
        }
        if (buttons & 0x8000) != 0 {
            c.set_u8(at(p, ctl::ANALOG + 12), 0x40);
        }
        if (buttons & 0x1000) != 0 {
            c.set_u8(at(p, ctl::ANALOG + 13), 0x40);
        }
        if (buttons & 0x4000) != 0 {
            c.set_u8(at(p, ctl::ANALOG + 13), 0xbf);
        }
    }
    let a2 = c.u8(at(p, ctl::ANALOG + 2));
    if a2 < 0x20 {
        let s = c.u16(at(p, ctl::BUTTONS_STICK));
        c.set_u16(at(p, ctl::BUTTONS_STICK), (s | 0x8000) & 0xdfff);
    } else if a2 >= 0xe1 {
        let s = c.u16(at(p, ctl::BUTTONS_STICK));
        c.set_u16(at(p, ctl::BUTTONS_STICK), (s | 0x2000) & 0x7fff);
    }
    let a3 = c.u8(at(p, ctl::ANALOG + 3));
    if a3 >= 0xe1 {
        let s = c.u16(at(p, ctl::BUTTONS_STICK));
        c.set_u16(at(p, ctl::BUTTONS_STICK), (s | 0x4000) & 0xefff);
    } else if a3 < 0x20 {
        let s = c.u16(at(p, ctl::BUTTONS_STICK));
        c.set_u16(at(p, ctl::BUTTONS_STICK), (s | 0x1000) & 0xbfff);
    }
}

pub fn pad_update_frame(c: &mut Ctx, port: i32, slot: i32, buf: u32) {
    let _ = buf;
    let p = pad_at(port, slot);
    let old_head = c.u8(at(p, ctl::HEAD));
    let st0 = c.u8(at(p, ctl::ID));
    let st1 = c.u8(at(p, ctl::RESULT));
    let b0 = c.u16(at(p, ctl::BUTTONS));
    let new_head = old_head.wrapping_add(1) & 3;
    c.set_u8(at(p, ctl::HEAD), new_head);
    let b1 = c.u16(at(p, ctl::BUTTONS_STICK));
    let prev = at(p, ((old_head & 3) as u32).wrapping_mul(hist::SIZE));
    let cur = at(p, ((new_head & 3) as u32).wrapping_mul(hist::SIZE));
    c.set_u8(at(cur, hist::ID), st0);
    let press = c.u8(at(p, ctl::PRESS));
    c.set_u8(at(cur, hist::PRESS), press);
    match st1 {
        1 => {
            c.set_u16(at(cur, hist::BUTTONS), b0);
            c.set_u16(at(cur, hist::HELD), b0);
            c.set_u16(at(cur, hist::BUTTONS_STICK), b1);
            let p_w2 = c.u16(at(prev, hist::BUTTONS));
            let p_w1e = c.u16(at(prev, hist::BUTTONS_STICK));
            c.set_u16(at(cur, hist::TRIG), b0 & (p_w2 ^ b0));
            c.set_u16(at(cur, hist::TRIG_R), p_w2 & (p_w2 ^ b0));
            for i in 0..16u32 {
                let v = c.u8(at(p, ctl::ANALOG + i));
                c.set_u8(at(cur, hist::ANALOG + i), v);
            }
            let rept = repeat_buttons(c, p, cur, b0 as i32, p_w2 as i32, 0);
            c.set_u16(at(cur, hist::REPT), rept as u16);
            let rept2 = repeat_buttons(c, p, cur, b1 as i32, p_w1e as i32, 1);
            c.set_u16(at(cur, hist::REPT2), rept2 as u16);
        }
        2 => {
            for i in 0..hist::SIZE {
                let v = c.u8(at(prev, i));
                c.set_u8(at(cur, i), v);
            }
            c.set_u16(at(cur, hist::TRIG), 0);
            c.set_u16(at(cur, hist::TRIG_R), 0);
            c.set_u16(at(cur, hist::REPT), 0);
            c.set_u16(at(cur, hist::REPT2), 0);
        }
        _ => {}
    }
    if c.u8(at(p, ctl::ENABLED)) == 0 {
        pad_reset_work(c, cur);
    }
}

pub fn pad_check_press_mode(c: &mut Ctx, port: i32, slot: i32, state: i32, info: u32) -> i32 {
    let p = pad_at(port, slot);
    let mut state = state;
    if call::<i32>(c, F_scePadInfoPressMode, &[port.into(), slot.into()]) == 1 {
        if (c.u8(at(info, 1)) & 0xf) != 9 {
            if call::<i32>(c, F_scePadEnterPressMode, &[port.into(), slot.into()]) != 0 {
                state = 7;
            }
        }
    } else {
        c.set_u8(at(p, ctl::PRESS), 0);
    }
    state
}

pub fn pad_actuator_ids(c: &mut Ctx, port: i32, slot: i32) -> i32 {
    let mut a: i32 = 0xff;
    let mut b: i32 = 0xff;
    let mut r = call::<i32>(c, F_scePadInfoAct, &[port.into(), slot.into(), (-1i32).into(), 0i32.into()]);
    if r != 0 {
        let n = call::<i32>(c, F_scePadInfoComb, &[port.into(), slot.into(), (-1i32).into(), 0i32.into()]);
        let mut i: i32 = 0;
        while i < n {
            let m = call::<i32>(c, F_scePadInfoComb, &[port.into(), slot.into(), i.into(), (-1i32).into()]);
            a = 0xff;
            b = 0xff;
            let mut j: i32 = 0;
            while j < m {
                let id = call::<i32>(c, F_scePadInfoComb, &[port.into(), slot.into(), i.into(), j.into()]);
                r = call::<i32>(c, F_scePadInfoAct, &[port.into(), slot.into(), id.into(), 2i32.into()]);
                if r == 1 {
                    a = id;
                }
                if r == 2 {
                    b = id;
                }
                j += 1;
            }
            if (a | b) != 0xff {
                break;
            }
            i += 1;
        }
    }
    a | b.wrapping_shl(8)
}

pub fn tk_update_controler_actuator(c: &mut Ctx, o: u32) {
    let mut r0: i32 = 0;
    let mut r1: i32 = 0;
    if c.u8(at(o, ctl::ACTUATOR_MODE)) != 0 {
        r0 = c.u8(at(o, ctl::ACTUATOR)) as i32;
        r1 = c.u8(at(o, ctl::ACTUATOR + 1)) as i32;
        r0 = r0.wrapping_shr(c.u8(at(o, ctl::ACT_SHIFT)) as u32);
        r1 = r1.wrapping_shr(c.u8(at(o, ctl::ACT_SHIFT + 1)) as u32);
    }
    c.set_u8(at(o, ctl::ACT_DIRECT), r0 as u8);
    c.set_u8(at(o, ctl::ACT_DIRECT + 1), r1 as u8);
}

pub fn tk_pad_info_act(c: &mut Ctx, a: i32, b: i32, k: i32) -> i32 {
    if k == 0xff {
        return 0;
    }
    if call::<i32>(c, F_scePadInfoAct, &[a.into(), b.into(), k.into(), 3i32.into()]) == 0 {
        1
    } else {
        8
    }
}

pub fn pad_set_actuator_pair(c: &mut Ctx, p: u32, first: u8, second: u8) {
    c.set_u8(at(p, ctl::ACT_ALIGN), first);
    c.set_u8(at(p, ctl::ACT_ALIGN + 1), second);
    c.set_u8(at(p, ctl::ACT_DIRECT), 0);
    c.set_u8(at(p, ctl::ACT_DIRECT + 1), 0);
}

pub fn pad_read_curr_device(c: &mut Ctx, a0: i32, a1: i32, a2: u32, a3: u32) {
    let hi = c.u8(at(a3, 2)) as u32;
    let lo = c.u8(at(a3, 3)) as u32;
    let mut s0: u16 = (!((hi << 8) | lo)) as u16;
    if (s0 & 0xa000) == 0xa000 {
        s0 &= 0x5fff;
    }
    if (s0 & 0x5000) == 0x5000 {
        s0 &= 0xafff;
    }
    let len0 = c.u8(at(a3, 1)) as i32;
    let ty = ((len0 as u32) >> 4) as i32;
    let len = (len0 & 0xf) << 1;
    match ty {
        6 => {
            s0 = 0;
            let mut i: i32 = 3;
            while i < len {
                c.set_u8(at(a3, i as u32), 0x80);
                i += 1;
            }
            c.set_u8(at(a3, 1), 0x42);
        }
        2 => {
            c.set_u8(at(a3, 1), 0x22);
        }
        _ => {}
    }
    if call::<u8>(c, F_TkGetSavedLang, &[]) != 0 && a0 == 0 && a1 == 0 {
        let old = s0;
        s0 &= 0xff9f;
        if (old & 0x40) != 0 {
            s0 |= 0x20;
        }
        if (old & 0x20) != 0 {
            s0 |= 0x40;
        }
    }
    c.set_u16(at(a2, ctl::BUTTONS), s0);
    c.set_u16(at(a2, ctl::BUTTONS_STICK), s0);
}

pub fn pad_read_and_update(c: &mut Ctx, port: i32, slot: i32, buf: u32) {
    let p = pad_at(port, slot);
    call::<i32>(c, F_scePadRead, &[port.into(), slot.into(), buf.into()]);
    pad_read_curr_device(c, port, slot, p, buf);
    let buttons = c.u16(at(p, ctl::BUTTONS));
    pad_update_analog(c, p, buf, buttons);
}

pub fn pad_scan_port(c: &mut Ctx, port: i32, slot: i32, buf: u32) {
    let p = pad_at(port, slot);
    let mut ret: i32 = 0;
    let r = call::<i32>(c, F_scePadGetState, &[port.into(), slot.into()]);
    let mut st = c.u8(at(p, ctl::STATE)) as i32;
    match r {
        0 => {
            st = 1;
            op_slot_bytes_reset(c, p);
            pad_reset_slots(c, p);
            c.set_u8(at(p, ctl::PRESS), 0);
        }
        7 => {
            ret = 2;
        }
        2 | 6 => {
            'ready: {
                pad_read_and_update(c, port, slot, buf);
                if st == 6 && call::<i32>(c, F_scePadGetReqState, &[port.into(), slot.into()]) == 1 {
                    st = 1;
                    break 'ready;
                }
                if st == 7 {
                    let r2 = call::<i32>(c, F_scePadGetReqState, &[port.into(), slot.into()]);
                    if r2 == 1 {
                        st = pad_check_press_mode(c, port, slot, 3, buf);
                        break 'ready;
                    }
                    if r2 == 0 {
                        c.set_u8(at(p, ctl::PRESS), 1);
                        st = 3;
                    }
                }
                if st == 4 {
                    st = 5;
                }
                match st {
                    2 => {
                        if call::<i32>(c, F_scePadInfoMode, &[port.into(), slot.into(), 4i32.into(), (-1i32).into()]) != 0 {
                            st = if call::<i32>(c, F_scePadSetMainMode, &[port.into(), slot.into(), 1i32.into(), 3i32.into()]) != 0 {
                                6
                            } else {
                                1
                            };
                        } else {
                            st = 5;
                        }
                    }
                    6 => {
                        c.set_u8(at(p, ctl::PRESS), 0);
                        st = pad_check_press_mode(c, port, slot, 3, buf);
                    }
                    1 => {
                        c.set_u8(at(p, ctl::PRESS), 0);
                        let info_wait = c.u8(at(p, ctl::INFO_WAIT));
                        if info_wait == 0 {
                            c.set_u8(at(p, ctl::INFO_WAIT), info_wait.wrapping_add(1));
                        } else {
                            let mut m = call::<i32>(c, F_scePadInfoMode, &[port.into(), slot.into(), 1i32.into(), 0i32.into()]);
                            if m != 0 {
                                let m2 = call::<i32>(c, F_scePadInfoMode, &[port.into(), slot.into(), 2i32.into(), 0i32.into()]) as u16;
                                if m2 != 0 {
                                    m = m2 as i32;
                                }
                                match m {
                                    7 => st = 6,
                                    4 => st = 2,
                                    _ => st = 5,
                                }
                            }
                        }
                    }
                    3 => {
                        let mut lo = pad_actuator_ids(c, port, slot) as u32;
                        let mut hi = (lo >> 8) & 0xff;
                        lo &= 0xff;
                        pad_set_actuator_pair(c, p, lo as u8, hi as u8);
                        hi = tk_pad_info_act(c, port, slot, hi as i32) as u32;
                        lo = tk_pad_info_act(c, port, slot, lo as i32) as u32;
                        c.set_u8(at(p, ctl::ACT_SHIFT + 1), 8u32.wrapping_sub(hi) as u8);
                        c.set_u8(at(p, ctl::ACT_SHIFT), 8u32.wrapping_sub(lo) as u8);
                        if (hi | lo) == 0 {
                            st = 5;
                        } else {
                            call::<i32>(c, F_scePadSetActAlign, &[port.into(), slot.into(), at(p, ctl::ACT_ALIGN).into()]);
                            st = 4;
                        }
                    }
                    _ => {}
                }
                if st == 5 {
                    st = pad_check_press_mode(c, port, slot, 5, buf);
                    if st == 5 {
                        ret = 2;
                        tk_update_controler_actuator(c, p);
                        call::<i32>(c, F_scePadSetActDirect, &[port.into(), slot.into(), at(p, ctl::ACT_DIRECT).into()]);
                        if c.u8(buf) == 0 {
                            ret = 1;
                        }
                    } else {
                        c.set_u8(at(p, ctl::PRESS), 0);
                    }
                }
            }
        }
        _ => {}
    }
    c.set_u8(at(p, ctl::STATE), st as u8);
    if ret == 1 {
        let b1 = c.u8(at(buf, 1));
        c.set_u8(at(p, ctl::ID), b1 >> 4);
    } else if ret != 2 {
        c.set_u8(at(p, ctl::ID), 0xff);
    }
    c.set_u8(at(p, ctl::RESULT), ret as u8);
}

pub fn tk_update_scan_controler(c: &mut Ctx) {
    for i in 0..2i32 {
        let mask = c.int(open_mask_at(i));
        for j in 0..1i32 {
            if (mask.wrapping_shr(j as u32) & 1) != 0 {
                pad_scan_port(c, i, j, pad_info_at(i, j));
            }
        }
    }
}

pub fn tk_scan_controler(c: &mut Ctx) {
    for i in 0..2i32 {
        let mask = c.int(open_mask_at(i));
        for j in 0..1i32 {
            if (mask.wrapping_shr(j as u32) & 1) != 0 {
                pad_update_frame(c, i, j, pad_info_at(i, j));
            }
        }
    }
}

pub fn tk_open_controler(c: &mut Ctx, port: i32, slot: i32) {
    if (c.int(open_mask_at(port)).wrapping_shr(slot as u32) & 1) != 0 {
        return;
    }
    let r = loop {
        let r = call::<i32>(c, F_scePadPortOpen, &[port.into(), slot.into(), pad_buffer_at(port, slot).into()]);
        if r == 1 {
            break r;
        }
        call::<i32>(c, F_TkSyncV, &[0i32.into()]);
    };
    let m = c.int(open_mask_at(port));
    c.set_int(open_mask_at(port), m | r.wrapping_shl(slot as u32));
}

pub fn pad_port_close(c: &mut Ctx, a: i32, b: i32) {
    if a < 0 {
        let mut v17: i32 = 0;
        loop {
            let mut v16: i32 = 0;
            loop {
                pad_port_close(c, v17, v16);
                v16 += 1;
                if v16 > 0 {
                    break;
                }
            }
            v17 += 1;
            if v17 >= 2 {
                break;
            }
        }
    }
    if (c.int(open_mask_at(a)).wrapping_shr(b as u32) & 1) != 0 {
        call::<i32>(c, F_scePadPortClose, &[a.into(), b.into()]);
        let m = c.int(open_mask_at(a));
        c.set_int(open_mask_at(a), m & !(1i32.wrapping_shl(b as u32)));
    }
}

pub fn tk_init_controler_work(c: &mut Ctx) {
    for i in 0..2i32 {
        c.set_int(open_mask_at(i), 0);
    }
}

pub fn pad_clear_analog_work(c: &mut Ctx, port: i32, slot: i32) {
    let p = pad_at(port, slot);
    for i in 0..2u32 {
        for j in 0..4u32 {
            c.set_u16(at(p, ctl::REP_CNT + (i * 4 + j) * 2), 0);
        }
    }
}

pub fn pad_init_work(c: &mut Ctx, port: i32, slot: i32) {
    let p = pad_at(port, slot);
    c.set_u8(at(p, ctl::ENABLED), 1);
    c.set_u8(at(p, ctl::STATE), 1);
    c.set_u8(at(p, ctl::ACTUATOR_MODE), 0);
    c.set_u16(at(p, ctl::REPT_DELAY), 0xc);
    c.set_u16(at(p, ctl::REPT_RATE), 5);
    pad_reset_mode(c, p);
    op_slot_bytes_reset(c, p);
    pad_reset_slots(c, p);
    pad_clear_analog_work(c, port, slot);
    c.set_u8(at(p, ctl::HEAD), 0);
    c.set_u8(at(p, ctl::INFO_WAIT), 0);
    for i in 0..0x10i32 {
        tk_set_pad_button_map(c, port, slot, i, i);
    }
}

pub fn pad_init_works(c: &mut Ctx) {
    for i in 0..2i32 {
        for j in 0..1i32 {
            pad_init_work(c, i, j);
        }
    }
}

game! {
    F_TkSetPadButtonMap => tk_set_pad_button_map(i32, i32, i32, i32);
    F_TkFindPadButton => tk_find_pad_button(i32, i32, i32) -> i32;
    F_TkGetControlerBindAnalogIndex => tk_get_controler_bind_analog_index(i32, i32, i32) -> i32;
    F_TkGetControlerBind => tk_get_controler_bind(i32, i32, i32) -> i32;
    F_Pad_GetFrame => pad_get_frame(i32, i32, i32) -> u32;
    F_TkSetControlerPadActuatorMode => tk_set_controler_pad_actuator_mode(i32, i32, i32);
    F_TkGetControlerActuatorMode => tk_get_controler_actuator_mode(i32, i32) -> u8;
    F_TkGetControlerActuatorCount => tk_get_controler_actuator_count(i32, i32) -> i32;
    F_Pad_SetActuatorFE => pad_set_actuator_fe(i32, i32, i32);
    F_Pad_SetActuatorFF => pad_set_actuator_ff(i32, i32, i32);
    F_TkGetControlerId => tk_get_controler_id(i32, i32) -> u8;
    F_TkGetControlerPress => tk_get_controler_press(i32, i32) -> u8;
    F_TkGetControlerIdHist => tk_get_controler_id_hist(i32, i32, i32) -> u8;
    F_TkGetControlerPressHist => tk_get_controler_press_hist(i32, i32, i32) -> u8;
    F_TkGetControlerHist => tk_get_controler_hist(i32, i32, i32) -> i32;
    F_TkClearControlerHist => tk_clear_controler_hist(i32, i32, i32);
    F_TkGetControlerReptHist => tk_get_controler_rept_hist(i32, i32, i32) -> u16;
    F_TkGetControlerRept2Hist => tk_get_controler_rept2_hist(i32, i32, i32) -> u16;
    F_TkGetControlerTrigHist => tk_get_controler_trig_hist(i32, i32, i32) -> u16;
    F_TkGetControlerTrigRHist => tk_get_controler_trig_r_hist(i32, i32, i32) -> u16;
    F_TkGetControlerAnalogHist => tk_get_controler_analog_hist(i32, i32, i32, i32) -> u8;
    F_TkGetControlerAnalog => tk_get_controler_analog(i32, i32, i32) -> u8;
    F_Pad_ResetAnalogAt0C => pad_reset_analog_at0c(u32);
    F_Pad_ResetAnalog => pad_reset_analog(u32);
    F_Pad_ResetWork => pad_reset_work(u32);
    F_Pad_ResetMode => pad_reset_mode(u32);
    F_op_slot_bytes_reset => op_slot_bytes_reset(u32);
    F_Pad_ResetSlots => pad_reset_slots(u32);
    F_Pad_UpdateAnalog => pad_update_analog(u32, u32, u16);
    F_Pad_UpdateFrame => pad_update_frame(i32, i32, u32);
    F_Pad_CheckPressMode => pad_check_press_mode(i32, i32, i32, u32) -> i32;
    F_Pad_ActuatorIds => pad_actuator_ids(i32, i32) -> i32;
    F_TkUpdateControlerActuator => tk_update_controler_actuator(u32);
    F_TkPadInfoAct => tk_pad_info_act(i32, i32, i32) -> i32;
    F_Pad_SetActuatorPair => pad_set_actuator_pair(u32, u8, u8);
    F_Pad_ReadCurrDevice => pad_read_curr_device(i32, i32, u32, u32);
    F_Pad_ReadAndUpdate => pad_read_and_update(i32, i32, u32);
    F_Pad_ScanPort => pad_scan_port(i32, i32, u32);
    F_TkUpdateScanControler => tk_update_scan_controler();
    F_TkScanControler => tk_scan_controler();
    F_TkOpenControler => tk_open_controler(i32, i32);
    F_Pad_PortClose => pad_port_close(i32, i32);
    F_TkInitControlerWork => tk_init_controler_work();
    F_Pad_ClearAnalogWork => pad_clear_analog_work(i32, i32);
    F_Pad_InitWork => pad_init_work(i32, i32);
    F_Pad_InitWorks => pad_init_works();
}
