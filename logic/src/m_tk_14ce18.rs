//! Controller vibration: the rumble slots of the 8 pads, the curves they play, and the volume sent to the pads.
use crate::prelude::*;

const RUMBLE_SEQUENCE: i32 = 1;
const RUMBLE_RAMP: i32 = 2;
const RUMBLE_SEQUENCE_END: i32 = 0x200;
const RUMBLE_RAMP_END: i32 = -2;

mod slot {
    pub const CHANNELS: u32 = 0x0;
    pub const STARTS: u32 = 0x20;
    pub const MODE: u32 = 0x22;
}
mod chan {
    pub const NEXT: u32 = 0x0;
    pub const ELAPSED: u32 = 0x4;
    pub const DURATION: u32 = 0x6;
    pub const START: u32 = 0x8;
    pub const TARGET: u32 = 0x9;
    pub const CURRENT: u32 = 0xa;
    pub const SIZE: u32 = 0x10;
}
mod key {
    pub const STRENGTH: u32 = 0x0;
    pub const DURATION: u32 = 0x1;
    pub const SIZE: u32 = 0x2;
}
mod effect {
    pub const LENGTHS: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}
mod bank {
    pub const OFFSETS: u32 = 0x0;
}

fn rumble_slot_index(i: i32) -> u32 {
    if i >= 0 {
        if i >= 8 {
            return 7;
        }
        return i as u32;
    }
    0
}

pub fn tk_get_vibrate_pad(_c: &mut Ctx, i: i32) -> u32 {
    g_AtelRumbleSlots.wrapping_add(rumble_slot_index(i).wrapping_mul(0x24))
}

pub fn vibrate_reset_stream(c: &mut Ctx, r: u32) {
    c.set_word(r + chan::NEXT, 0);
    c.set_u16(r + chan::ELAPSED, 0);
    c.set_u16(r + chan::DURATION, 0);
    c.set_u8(r + chan::START, 0);
    c.set_u8(r + chan::TARGET, 0);
    c.set_u8(r + chan::CURRENT, 0);
}

pub fn vibrate_reset_pad(c: &mut Ctx, e: u32) {
    c.set_u8(e + slot::MODE, 0);
    c.set_u16(e + slot::STARTS, 0);
    for i in 0..2u32 {
        vibrate_reset_stream(c, e + i * chan::SIZE);
    }
}

pub fn tk_get_vibrate_on(c: &mut Ctx, i: i32) -> i32 {
    let pad = tk_get_vibrate_pad(c, i);
    c.u8(pad + slot::MODE) as i32
}

pub fn tk_set_vibrate_mask_bit(c: &mut Ctx, bit: i32, on: i32) {
    if bit < 0 {
        if on != 0 {
            c.set_u16(g_TkVibrateMask, 0xFF);
        } else {
            c.set_u16(g_TkVibrateMask, 0);
        }
    } else {
        let mask = c.u16(g_TkVibrateMask) as i32;
        let bit_value = 1i32.wrapping_shl(bit as u32);
        let m = if on != 0 { mask | bit_value } else { mask & !bit_value };
        c.set_u16(g_TkVibrateMask, m as u16);
    }
}

pub fn vibrate_reset_all(c: &mut Ctx) {
    for i in 0..8i32 {
        let pad = tk_get_vibrate_pad(c, i);
        vibrate_reset_pad(c, pad);
    }
    tk_set_vibrate_mask_bit(c, -1, 1);
    tk_set_vibrate_off(c, 0);
}

pub fn vibrate_bump_stream(c: &mut Ctx, i: i32) -> u32 {
    let e = tk_get_vibrate_pad(c, i);
    c.set_u8(e + slot::MODE, 0);
    let starts = c.u16(e + slot::STARTS);
    c.set_u16(e + slot::STARTS, starts.wrapping_add(1));
    e
}

pub fn vibrate_curve_data(c: &mut Ctx, effect_index: u32, channel: i32, bank_address: u32) -> u32 {
    if effect_index >= 64 || bank_address == 0 {
        return 0;
    }
    let off = c.int(bank_address + bank::OFFSETS + effect_index * 4);
    if off == 0 {
        return 0;
    }
    let mut p = bank_address.wrapping_add(off as u32);
    let entry = p;
    if c.u16(entry + effect::LENGTHS + (channel as u32).wrapping_mul(2)) == 0 {
        return 0;
    }
    if channel > 0 {
        let mut length = entry + effect::LENGTHS;
        let mut n = channel;
        while n > 0 {
            p = p.wrapping_add(c.u16(length) as u32);
            n -= 1;
            length += 2;
        }
    }
    p + effect::SIZE
}

pub fn vibrate_hold_stream(c: &mut Ctx, r: u32) {
    c.set_word(r + chan::NEXT, 0);
    c.set_u16(r + chan::ELAPSED, 0);
    c.set_u8(r + chan::START, 0);
    c.set_u8(r + chan::TARGET, 0);
    c.set_u16(r + chan::DURATION, RUMBLE_RAMP_END as u16);
}

pub fn vibrate_start_stream(c: &mut Ctx, r: u32, p: u32) {
    c.set_u16(r + chan::ELAPSED, 0);
    let duration = ((c.u8(p + key::DURATION) as i32) + 1) << 1;
    c.set_u16(r + chan::DURATION, duration as u16);
    let strength = c.u8(p + key::STRENGTH);
    c.set_u8(r + chan::START, strength);
    let target = c.u8(p + key::SIZE + key::STRENGTH);
    c.set_u8(r + chan::TARGET, target);
    c.set_word(r + chan::NEXT, p + key::SIZE);
}

pub fn vibrate_set_stream(c: &mut Ctx, r: u32, p: u32) {
    if p != 0 {
        vibrate_start_stream(c, r, p);
    } else {
        c.set_word(r + chan::NEXT, 0);
        c.set_u16(r + chan::ELAPSED, 0);
        c.set_u8(r + chan::START, 0);
        c.set_u8(r + chan::TARGET, 0);
        c.set_u16(r + chan::DURATION, RUMBLE_SEQUENCE_END as u16);
    }
}

pub fn vibrate_set_streams(c: &mut Ctx, r: u32, p: u32, q: u32) {
    vibrate_set_stream(c, r, p);
    vibrate_set_stream(c, r + chan::SIZE, q);
}

pub fn vibrate_set_streams_mode(c: &mut Ctx, e: u32, on: i32, b: u32, d: u32) {
    let mut mode = on;
    if on == RUMBLE_SEQUENCE {
        vibrate_set_streams(c, e + slot::CHANNELS, b, d);
    } else {
        mode = 0;
    }
    c.set_u8(e + slot::MODE, mode as u8);
}

pub fn vibrate_check_done(c: &mut Ctx, e: u32) {
    let r0 = e + slot::CHANNELS;
    let r1 = e + slot::CHANNELS + chan::SIZE;
    let mode = c.u8(e + slot::MODE) as i32;
    match mode {
        RUMBLE_SEQUENCE => {
            if c.i16(r0 + chan::DURATION) as i32 == RUMBLE_SEQUENCE_END
                && c.i16(r1 + chan::DURATION) as i32 == RUMBLE_SEQUENCE_END
            {
                c.set_u8(e + slot::MODE, 0);
            }
        }
        RUMBLE_RAMP => {
            if c.i16(r0 + chan::DURATION) as i32 == RUMBLE_RAMP_END
                && c.i16(r1 + chan::DURATION) as i32 == RUMBLE_RAMP_END
            {
                c.set_u8(e + slot::MODE, 0);
            }
        }
        _ => {}
    }
}

pub fn vibrate_step_level(c: &mut Ctx, e: u32, r: u32, duration: i32) -> i32 {
    if duration >= 0 {
        let elapsed = ((c.i16(r + chan::ELAPSED) as i32) + 1) as i16;
        c.set_u16(r + chan::ELAPSED, elapsed as u16);
        if elapsed as i32 >= duration {
            let mode = c.u8(e + slot::MODE) as i32;
            match mode {
                RUMBLE_SEQUENCE => {
                    let next = c.word(r + chan::NEXT);
                    if next != 0 {
                        vibrate_start_stream(c, r, next);
                    }
                }
                RUMBLE_RAMP => {
                    c.set_u16(r + chan::DURATION, RUMBLE_RAMP_END as u16);
                    let target = c.u8(r + chan::TARGET);
                    c.set_u8(r + chan::START, target);
                }
                _ => {}
            }
        }
        let start = c.u8(r + chan::START) as i32;
        let target = c.u8(r + chan::TARGET) as i32;
        let dur = c.i16(r + chan::DURATION) as i32;
        let el = c.i16(r + chan::ELAPSED) as i32;
        if start != target && dur > 0 {
            return (target.wrapping_mul(el) + start.wrapping_mul(dur.wrapping_sub(el))) / dur;
        }
    }
    c.u8(r + chan::START) as i32
}

pub fn vibrate_entry_level(c: &mut Ctx, e: u32, idx: i32) -> i32 {
    let r = e + (idx as u32).wrapping_mul(chan::SIZE);
    let mode = c.u8(e + slot::MODE) as i32;
    let duration = c.i16(r + chan::DURATION) as i32;
    if mode >= 3 || mode == 0 {
        c.set_u8(r + chan::CURRENT, 0);
        return 0;
    }
    if duration >= 0 {
        let mut v = 0;
        if !(mode == RUMBLE_SEQUENCE && duration >= RUMBLE_SEQUENCE_END) {
            v = vibrate_step_level(c, e, r, duration);
        }
        c.set_u8(r + chan::CURRENT, v as u8);
        v
    } else {
        let v = c.u8(r + chan::START) as i32;
        c.set_u8(r + chan::CURRENT, v as u8);
        v
    }
}

pub fn vibrate_start_level(c: &mut Ctx, a: i32, idx: i32, v0: i32, v1: i32, dur: i32) {
    let e = vibrate_bump_stream(c, a);
    let idx = if idx < 0 {
        0
    } else if idx >= 2 {
        1
    } else {
        idx
    };
    let r = e + (idx as u32).wrapping_mul(chan::SIZE);
    c.set_word(r + chan::NEXT, 0);
    c.set_u8(e + slot::MODE, RUMBLE_RAMP as u8);
    vibrate_hold_stream(c, r);
    let mut v0 = v0;
    if v0 < 0 {
        v0 = c.u8(r + chan::CURRENT) as i32;
    }
    let mut v1 = v1;
    if v1 < 0 {
        v1 = 0;
    }
    let c0 = if v0 < 0 {
        0
    } else if v0 >= 0x80 {
        0x7F
    } else {
        v0
    };
    let c1 = if v1 < 0 {
        0
    } else if v1 >= 0x80 {
        0x7F
    } else {
        v1
    };
    c.set_u16(r + chan::ELAPSED, 0);
    let mut dur = dur;
    if dur < 0 {
        dur = -1;
    }
    c.set_u16(r + chan::DURATION, dur as u16);
    let target = if (dur as i16) >= 0 { c1 } else { c0 };
    c.set_u8(r + chan::TARGET, target as u8);
    c.set_u8(r + chan::START, c0 as u8);
}

pub fn tk_set_vibrate_stream(c: &mut Ctx, index: i32, effect_index: i32, bank_address: u32) {
    let e = vibrate_bump_stream(c, index);
    let first = vibrate_curve_data(c, effect_index as u32, 0, bank_address);
    let second = vibrate_curve_data(c, effect_index as u32, 1, bank_address);
    vibrate_set_streams_mode(c, e, RUMBLE_SEQUENCE, second, first);
}

pub fn tk_stop_vibrate(c: &mut Ctx, v: i32) {
    let e = tk_get_vibrate_pad(c, v);
    c.set_u8(e + slot::MODE, 0);
    for i in 0..2u32 {
        vibrate_reset_stream(c, e + i * chan::SIZE);
    }
}

pub fn tk_stop_vibrate_all(c: &mut Ctx) {
    for i in 0..8i32 {
        tk_stop_vibrate(c, i);
    }
}

pub fn tk_set_vibrate_off(c: &mut Ctx, v: u8) {
    c.set_u8(g_TkVibrateOff, v);
}

pub fn vibrate_update_volume(c: &mut Ctx) {
    let mut m0: u32 = 0;
    let mut m1: u32 = 0;
    if c.u8(g_TkVibrateOff) == 0 {
        for i in 0..8i32 {
            let mut v0: u32 = 0;
            let mut v1: u32 = 0;
            if ((c.u16(g_TkVibrateMask) as i32) >> i) & 1 != 0 {
                let e = tk_get_vibrate_pad(c, i);
                vibrate_check_done(c, e);
                v0 = vibrate_entry_level(c, e, 0) as u32;
                v1 = vibrate_entry_level(c, e, 1) as u32;
            }
            if m0 < v0 {
                m0 = v0;
            }
            if m1 < v1 {
                m1 = v1;
            }
        }
        c.set_u8(g_TkVibrateVolume0, m0 as u8);
        c.set_u8(g_TkVibrateVolume1, m1 as u8);
    }
}

pub fn tk_get_vibrate_volume(c: &mut Ctx, a: u32, b: u32) {
    if c.u8(g_TkVibrateOff) != 0 {
        c.set_int(a, 0);
        c.set_int(b, 0);
    } else {
        let v0 = c.u8(g_TkVibrateVolume0) as i32;
        c.set_int(a, v0);
        let v1 = c.u8(g_TkVibrateVolume1) as i32;
        c.set_int(b, v1);
    }
}

game! {
    F_TkGetVibratePad => tk_get_vibrate_pad(i32) -> u32;
    F_Vibrate_ResetStream => vibrate_reset_stream(u32);
    F_Vibrate_ResetPad => vibrate_reset_pad(u32);
    F_TkGetVibrateOn => tk_get_vibrate_on(i32) -> i32;
    F_TkSetVibrateMaskBit => tk_set_vibrate_mask_bit(i32, i32);
    F_Vibrate_ResetAll => vibrate_reset_all();
    F_Vibrate_BumpStream => vibrate_bump_stream(i32) -> u32;
    F_Vibrate_CurveData => vibrate_curve_data(u32, i32, u32) -> u32;
    F_Vibrate_HoldStream => vibrate_hold_stream(u32);
    F_Vibrate_StartStream => vibrate_start_stream(u32, u32);
    F_Vibrate_SetStream => vibrate_set_stream(u32, u32);
    F_Vibrate_SetStreams => vibrate_set_streams(u32, u32, u32);
    F_Vibrate_SetStreamsMode => vibrate_set_streams_mode(u32, i32, u32, u32);
    F_Vibrate_CheckDone => vibrate_check_done(u32);
    F_Vibrate_StepLevel => vibrate_step_level(u32, u32, i32) -> i32;
    F_Vibrate_EntryLevel => vibrate_entry_level(u32, i32) -> i32;
    F_Vibrate_StartLevel => vibrate_start_level(i32, i32, i32, i32, i32);
    F_TkSetVibrateStream => tk_set_vibrate_stream(i32, i32, u32);
    F_TkStopVibrate => tk_stop_vibrate(i32);
    F_TkStopVibrateAll => tk_stop_vibrate_all();
    F_TkSetVibrateOff => tk_set_vibrate_off(u8);
    F_Vibrate_UpdateVolume => vibrate_update_volume();
    F_TkGetVibrateVolume => tk_get_vibrate_volume(u32, u32);
}
