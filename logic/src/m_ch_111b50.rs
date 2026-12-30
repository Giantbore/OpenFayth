//! Character motion playback: frame stepping, F-curve channels, hokan blending and copy of the bone transforms.
use crate::prelude::*;

/// Chr (types_chr.h): offsets in bytes.
mod chr {
    pub const ID: u32 = 0x00; // u16
    pub const BIND_TARGET: u32 = 0x1a8;
    pub const FLAGS: u32 = 0x1a0; // s64
    pub const HDR: u32 = 0x1cc;
    pub const PARAM: u32 = 0x1d0;
    pub const SLOTS: u32 = 0x320;
    pub const VM: u32 = 0x718;
    pub const MOTION_FRAME: u32 = 0x74c;
    pub const APPLIED_FRAME: u32 = 0x750;
    pub const CHANNELS: u32 = 0x754;
    pub const ACTIVE_CHANNELS: u32 = 0x758;
    pub const MOTION_SPEED: u32 = 0x75c; // s16
    pub const HOKAN_FRAMES: u32 = 0x75e; // s16
    pub const FRAME_STEP: u32 = 0x760; // s16
    pub const CURRENT_STEP: u32 = 0x762; // s16
    pub const BONE_REMAP: u32 = 0x764;
    pub const CHANNEL_FRAME: u32 = 0x7e8;
    pub const MOTION_FPS: u32 = 0x7ec;
    pub const B7F8: u32 = 0x7f8; // s8
    pub const EVENT_COUNT: u32 = 0x7fc; // s16
    pub const EVENTS: u32 = 0x800;
    pub const MOTION_CLIP: u32 = 0x80c;
}

/// ChrVm, inside Chr at `chr::VM`.
mod vm {
    pub const PC: u32 = 0x08;
    pub const FRAME_START: u32 = 0x0c; // s32
    pub const FRAME_END: u32 = 0x10; // s32
    pub const FRAME_LENGTH: u32 = 0x14; // s32
    pub const LOOPS_LEFT: u32 = 0x18; // s16
    pub const NEXT_LOOP: u32 = 0x1a; // s16
    pub const PLAYING: u32 = 0x1c; // s16
    pub const WAIT_MOTION: u32 = 0x2a; // s8
    pub const HOKAN_FRAMES: u32 = 0x2e; // s16
}

/// ChrFcurve: one animated channel.
mod fcurve {
    pub const SIZE: u32 = 0x28;
    pub const NEXT: u32 = 0x00;
    pub const KIND: u32 = 0x04; // s8
    pub const IS_ANGLE: u32 = 0x05; // s8
    pub const REPEAT: u32 = 0x06; // u16
    pub const DATA: u32 = 0x08;
    pub const CURSOR: u32 = 0x0c;
    pub const DELTA: u32 = 0x14; // s16
    pub const VALUE: u32 = 0x16; // s16
    pub const PREVIOUS_VALUE: u32 = 0x18; // s16
    pub const SAVED_VALUE: u32 = 0x1a; // s16
    pub const TARGET: u32 = 0x1c; // s16
    pub const CURRENT: u32 = 0x1e; // s16
    pub const CHANGED: u32 = 0x24; // s8
}

/// ChrSlot: one bone.
mod slot {
    pub const SIZE: u32 = 0x140;
    pub const ROTATION: u32 = 0xf0; // float[3]
    pub const TRANSLATION: u32 = 0x100; // float[3]
    pub const SCALE: u32 = 0x110; // float[3]
}

/// ChrHdr.
mod chr_hdr {
    pub const BONE_COUNT: u32 = 0x0a; // u16
}

/// ChrParam.
mod param {
    pub const MOTION_SCALE: u32 = 0x38; // float
}

/// ChrMotionClip.
mod clip {
    pub const FRAME_COUNT: u32 = 0x00; // s16
    pub const SAMPLES: u32 = 0x04; // s16 *
}

/// ChrBoneRemap.
mod remap {
    pub const COUNT: u32 = 0x02; // u16
    pub const INDICES: u32 = 0x08; // u16[]
}

/// MotionFcurveHdr: the header of a motion, read from the `arg` of Ch_MotionSetupFcurve.
mod motion_hdr {
    pub const BONE_COUNT: u32 = 0x02; // s16
    pub const FPS: u32 = 0x04; // s16
    pub const EVENT_COUNT: u32 = 0x06; // s16
    pub const BITS_OFFSET: u32 = 0x08; // s32
    pub const DATA_OFFSET: u32 = 0x0c; // s32
    pub const EVENTS_OFFSET: u32 = 0x10; // s32
}

fn s16_at(c: &Ctx, a: u32) -> i32 {
    c.i16(a) as i32
}

fn put16(c: &mut Ctx, a: u32, v: i32) {
    c.set_u16(a, v as u16)
}

fn put8(c: &mut Ctx, a: u32, v: i32) {
    c.set_u8(a, v as u8)
}

fn bone_count(c: &Ctx, chr: u32) -> i32 {
    let h = c.word(chr + chr::HDR);
    c.u16(h + chr_hdr::BONE_COUNT) as i32
}

fn flags_bit(c: &Ctx, chr: u32, n: u32) -> i32 {
    ((c.long(chr + chr::FLAGS) >> n) as i32) & 1
}

fn flags_set(c: &mut Ctx, chr: u32, n: u32, v: i32) {
    let raw = c.long(chr + chr::FLAGS);
    let raw = (raw & !(1u64 << n)) | (((v & 1) as u64) << n);
    c.set_long(chr + chr::FLAGS, raw);
}

fn wrap_motion_angle(mut radians: f32) -> f32 {
    while flt(3.141592, radians) {
        radians = fsub(radians, fmul(3.141592, 2.0));
    }
    while flt(radians, -3.141592) {
        radians = fadd(radians, fmul(3.141592, 2.0));
    }
    radians
}

pub fn ch_motion_get_frame(c: &mut Ctx, chr: u32) -> i32 {
    c.int(chr + chr::MOTION_FRAME)
}

/// Copies the rotation (16 bytes: rotation[0..3] and the float after it) of one bone to another.
fn copy_rotation(c: &mut Ctx, src: u32, dst: u32) {
    let a = c.long(src + slot::ROTATION);
    c.set_long(dst + slot::ROTATION, a);
    let b = c.long(src + slot::ROTATION + 8);
    c.set_long(dst + slot::ROTATION + 8, b);
}

pub fn sg_step_channels(c: &mut Ctx, chr: u32, mode: i32) {
    let mut link = c.word(chr + chr::ACTIVE_CHANNELS);
    while link != 0 {
        let mut i = 0;
        while i < mode {
            if c.u16(link + fcurve::REPEAT) != 0 {
                let r = c.u16(link + fcurve::REPEAT).wrapping_sub(1);
                c.set_u16(link + fcurve::REPEAT, r);
            } else {
                let cur = c.word(link + fcurve::CURSOR);
                let mut ch = c.i8(cur) as i32;
                c.set_word(link + fcurve::CURSOR, cur.wrapping_add(1));
                if ch & 0x80 != 0 {
                    let mut v = ch & 0x3F;
                    if ch & 0x40 != 0 {
                        let cur2 = c.word(link + fcurve::CURSOR);
                        let b = c.i8(cur2) as i32;
                        c.set_word(link + fcurve::CURSOR, cur2.wrapping_add(1));
                        v |= b << 6;
                        put16(c, link + fcurve::DELTA, v);
                    } else {
                        c.set_u16(link + fcurve::REPEAT, v as u16);
                    }
                } else {
                    ch = (ch << 25) >> 25;
                    put16(c, link + fcurve::DELTA, ch);
                }
            }
            let value = s16_at(c, link + fcurve::VALUE);
            put16(c, link + fcurve::PREVIOUS_VALUE, value);
            let delta = s16_at(c, link + fcurve::DELTA);
            put16(c, link + fcurve::VALUE, s16_at(c, link + fcurve::VALUE).wrapping_add(delta));
            i += 1;
        }
        link = c.word(link + fcurve::NEXT);
    }
}

pub fn sg_rewind_channels(c: &mut Ctx, chr: u32) {
    let mut link = c.word(chr + chr::ACTIVE_CHANNELS);
    if link != 0 {
        loop {
            let value = s16_at(c, link + fcurve::VALUE);
            put16(c, link + fcurve::SAVED_VALUE, value);
            let data = c.word(link + fcurve::DATA);
            c.set_word(link + fcurve::CURSOR, data);
            c.set_u16(link + fcurve::REPEAT, 0);
            put16(c, link + fcurve::VALUE, 0);
            put16(c, link + fcurve::DELTA, 0);
            link = c.word(link + fcurve::NEXT);
            if link == 0 {
                break;
            }
        }
    }
    sg_step_channels(c, chr, 1);
    link = c.word(chr + chr::ACTIVE_CHANNELS);
    if link != 0 {
        loop {
            let saved = s16_at(c, link + fcurve::SAVED_VALUE);
            put16(c, link + fcurve::PREVIOUS_VALUE, saved);
            link = c.word(link + fcurve::NEXT);
            if link == 0 {
                break;
            }
        }
    }
    c.set_int(chr + chr::CHANNEL_FRAME, 1);
}

pub fn ch_motion_remapping_fcurve(c: &mut Ctx, chr: u32, d: i32) {
    if c.word(chr + chr::ACTIVE_CHANNELS) != 0 {
        let active = c.word(chr + chr::ACTIVE_CHANNELS).wrapping_add(d as u32);
        c.set_word(chr + chr::ACTIVE_CHANNELS, active);
        let mut p = c.word(chr + chr::CHANNELS);
        let mut i = 0i32;
        while i < bone_count(c, chr).wrapping_mul(9) {
            let next = c.word(p + fcurve::NEXT);
            if next != 0 {
                c.set_word(p + fcurve::NEXT, next.wrapping_add(d as u32));
            }
            i += 1;
            p = p.wrapping_add(fcurve::SIZE);
        }
    }
}

pub fn ch_motion_setup_fcurve(c: &mut Ctx, chr: u32, arg: u32) {
    if arg == 0 {
        return;
    }
    let fps = s16_at(c, arg + motion_hdr::FPS);
    let bits_off = c.int(arg + motion_hdr::BITS_OFFSET);
    let mut bits = arg.wrapping_add(bits_off as u32);
    let data_off = c.int(arg + motion_hdr::DATA_OFFSET);
    let mut bones = s16_at(c, arg + motion_hdr::BONE_COUNT);
    c.set_int(chr + chr::MOTION_FPS, fps);
    let mut data = arg.wrapping_add(data_off as u32);

    let mut bits_left = 0i32;
    let mut cur_bits: u64 = 0;
    let mut head: u32 = 0;
    let mut p = c.word(chr + chr::CHANNELS);
    let event_count = s16_at(c, arg + motion_hdr::EVENT_COUNT);
    if event_count != 0 {
        put16(c, chr + chr::EVENT_COUNT, event_count);
        let events = arg.wrapping_add(c.int(arg + motion_hdr::EVENTS_OFFSET) as u32);
        c.set_word(chr + chr::EVENTS, events);
    } else {
        c.set_word(chr + chr::EVENTS, 0);
    }
    if bone_count(c, chr) < bones {
        bones = bone_count(c, chr);
    }
    let mut i = 0i32;
    while i < bones.wrapping_mul(9) {
        if bits_left == 0 {
            cur_bits = c.long(bits);
            bits = bits.wrapping_add(8);
            bits_left = 32;
        }
        let kind = (cur_bits & 3) as i32;
        put8(c, p + fcurve::KIND, kind);
        match kind {
            0 => put16(c, p + fcurve::TARGET, 0),
            1 => put16(c, p + fcurve::TARGET, 0x1000),
            2 => {
                let v = c.u16(data) as i32;
                put16(c, p + fcurve::TARGET, v);
                data = data.wrapping_add(2);
            }
            3 => {
                put8(c, p + fcurve::IS_ANGLE, ((i % 9) < 3) as i32);
                c.set_u16(p + fcurve::REPEAT, 0);
                put16(c, p + fcurve::VALUE, 0);
                put16(c, p + fcurve::DELTA, 0);
                c.set_word(p + fcurve::DATA, data.wrapping_add(2));
                c.set_word(p + fcurve::CURSOR, data.wrapping_add(2));
                c.set_word(p + fcurve::NEXT, head);
                head = p;
                let len = s16_at(c, data);
                data = data.wrapping_add(((len / 2) * 2) as u32);
            }
            _ => {}
        }
        put8(c, p + fcurve::CHANGED, 1);
        cur_bits >>= 2;
        bits_left -= 1;
        i += 1;
        p = p.wrapping_add(fcurve::SIZE);
    }
    c.set_word(chr + chr::ACTIVE_CHANNELS, head);
    sg_step_channels(c, chr, 1);
    let mut p = c.word(chr + chr::ACTIVE_CHANNELS);
    while p != 0 {
        let value = s16_at(c, p + fcurve::VALUE);
        put16(c, p + fcurve::PREVIOUS_VALUE, value);
        p = c.word(p + fcurve::NEXT);
    }
    c.set_int(chr + chr::CHANNEL_FRAME, 1);
}

fn hokan_angle(cur: i32, tgt: i32, n: i32) -> i32 {
    let mut cur = cur & 0xFFF;
    let d = cur.wrapping_sub(tgt) & 0xFFF;
    if d != 0 {
        if d < 0x800 {
            cur = cur.wrapping_sub(d.wrapping_div(n));
        } else {
            cur = cur.wrapping_add((0x1000 - d).wrapping_div(n));
        }
    }
    cur
}

fn hokan_lin(c: &mut Ctx, q: u32, n: i32) {
    let d = s16_at(c, q + fcurve::TARGET).wrapping_sub(s16_at(c, q + fcurve::CURRENT));
    if d != 0 {
        let cur = s16_at(c, q + fcurve::CURRENT);
        put16(c, q + fcurve::CURRENT, cur.wrapping_add(d.wrapping_div(n)));
    }
}

pub fn ch_motion_calc_hokan(c: &mut Ctx, chr: u32, n: i32) {
    if (((c.long(chr + chr::FLAGS) >> 16) as i32) & 1) != 0 {
        let mut p = c.word(chr + chr::ACTIVE_CHANNELS);
        while p != 0 {
            if c.i8(p + fcurve::IS_ANGLE) != 0 {
                let cur = s16_at(c, p + fcurve::CURRENT);
                let tgt = s16_at(c, p + fcurve::TARGET);
                put16(c, p + fcurve::CURRENT, hokan_angle(cur, tgt, n));
            } else {
                hokan_lin(c, p, n);
            }
            put8(c, p + fcurve::CHANGED, 1);
            p = c.word(p + fcurve::NEXT);
        }
    } else {
        let mut i = 0i32;
        let mut p = c.word(chr + chr::CHANNELS);
        while i < bone_count(c, chr) {
            for k in 0..3u32 {
                let q = p + k * fcurve::SIZE;
                let cur = s16_at(c, q + fcurve::CURRENT);
                let tgt = s16_at(c, q + fcurve::TARGET);
                put16(c, q + fcurve::CURRENT, hokan_angle(cur, tgt, n));
            }
            for k in 3..9u32 {
                hokan_lin(c, p + k * fcurve::SIZE, n);
            }
            for k in 0..9u32 {
                put8(c, p + k * fcurve::SIZE + fcurve::CHANGED, 1);
            }
            i += 1;
            p = p.wrapping_add(9 * fcurve::SIZE);
        }
        if n == 1 {
            let raw = c.long(chr + chr::FLAGS);
            c.set_long(chr + chr::FLAGS, raw | 0x10000);
        }
    }
}

pub fn ch_motion_set_loop(c: &mut Ctx, chr: u32, v: i32) {
    put16(c, chr + chr::VM + vm::NEXT_LOOP, v);
}

pub fn ch_motion_get_loop(c: &mut Ctx, chr: u32) -> i16 {
    c.i16(chr + chr::VM + vm::LOOPS_LEFT)
}

pub fn ch_get_wait_motion(c: &mut Ctx, chr: u32) -> i8 {
    c.i8(chr + chr::VM + vm::WAIT_MOTION)
}

pub fn ch_increment_frame(c: &mut Ctx, chr: u32) -> i32 {
    let mf_a = chr + chr::MOTION_FRAME;
    let loops_a = chr + chr::VM + vm::LOOPS_LEFT;
    let playing_a = chr + chr::VM + vm::PLAYING;
    if c.int(mf_a) < 0 {
        c.set_int(mf_a, 0);
    }
    let end = c.int(chr + chr::VM + vm::FRAME_END);
    let sum = c.int(mf_a).wrapping_add(s16_at(c, chr + chr::CURRENT_STEP)).wrapping_add(0x1FF);
    if (sum >> 8) > (end.wrapping_add(1) >> 8) {
        if s16_at(c, loops_a) == 1 {
            put16(c, playing_a, 0);
            c.set_int(mf_a, ((end as u32) & 0xFFFF_FF00) as i32);
            return 1;
        }
    }
    while c.int(mf_a) > end {
        if s16_at(c, loops_a) != 0 {
            let left = c.i16(loops_a).wrapping_sub(1);
            c.set_u16(loops_a, left as u16);
            if left != 0 {
                let len = c.int(chr + chr::VM + vm::FRAME_LENGTH);
                c.set_int(mf_a, c.int(mf_a).wrapping_sub(len));
            } else {
                c.set_int(mf_a, ((end as u32) & 0xFFFF_FF00) as i32);
                put16(c, playing_a, 0);
                put16(c, chr + chr::FRAME_STEP, 0);
                return 1;
            }
        } else {
            if c.int(chr + chr::VM + vm::FRAME_LENGTH) == 0 {
                let start = c.int(chr + chr::VM + vm::FRAME_START);
                c.set_int(mf_a, start);
                return 1;
            }
            let len = c.int(chr + chr::VM + vm::FRAME_LENGTH);
            c.set_int(mf_a, c.int(mf_a).wrapping_sub(len));
        }
    }
    0
}

pub fn ch_motion_apply(c: &mut Ctx, chr: u32) {
    let mut f74c = c.int(chr + chr::MOTION_FRAME);
    let mut frame = f74c.wrapping_add(0x1FF) >> 8;
    let end = c.int(chr + chr::VM + vm::FRAME_END).wrapping_add(1) >> 8;
    c.set_int(chr + chr::APPLIED_FRAME, f74c);
    if frame > end {
        if s16_at(c, chr + chr::VM + vm::LOOPS_LEFT) == 1 {
            frame = end;
        } else {
            let len = c.int(chr + chr::VM + vm::FRAME_LENGTH);
            frame = frame.wrapping_sub(len >> 8);
        }
    }
    let mut diff = frame.wrapping_sub(c.int(chr + chr::CHANNEL_FRAME));
    if diff < 0 {
        sg_rewind_channels(c, chr);
        diff = frame.wrapping_sub(1);
    }
    if c.int(chr + chr::CHANNEL_FRAME) < frame {
        sg_step_channels(c, chr, diff);
        let cf = c.int(chr + chr::CHANNEL_FRAME).wrapping_add(diff);
        c.set_int(chr + chr::CHANNEL_FRAME, cf);
    }
    f74c &= 0xFF;
    let mut link = c.word(chr + chr::ACTIVE_CHANNELS);
    if f74c != 0 {
        while link != 0 {
            if c.i8(link + fcurve::IS_ANGLE) != 0 {
                let mut a = s16_at(c, link + fcurve::PREVIOUS_VALUE);
                let mut b = s16_at(c, link + fcurve::VALUE);
                a &= 0xFFF;
                b &= 0xFFF;
                let mut d = b.wrapping_sub(a);
                if d >= 0x800 {
                    a = a.wrapping_add(0x1000);
                    d = b.wrapping_sub(a);
                }
                if d < -0x7FF {
                    b = b.wrapping_add(0x1000);
                    d = b.wrapping_sub(a);
                }
                put16(c, link + fcurve::TARGET, a.wrapping_add(d.wrapping_mul(f74c) >> 8));
            } else {
                let prev = s16_at(c, link + fcurve::PREVIOUS_VALUE);
                let val = s16_at(c, link + fcurve::VALUE);
                let t = prev.wrapping_add(val.wrapping_sub(prev).wrapping_mul(f74c) >> 8);
                put16(c, link + fcurve::TARGET, t);
            }
            link = c.word(link + fcurve::NEXT);
        }
    } else {
        while link != 0 {
            let value = s16_at(c, link + fcurve::VALUE);
            put16(c, link + fcurve::TARGET, value);
            link = c.word(link + fcurve::NEXT);
        }
    }
}

pub fn ch_set_motion_seq(c: &mut Ctx, chr: u32, arg: u32, id: i32, x: i32, y: i32) -> i32 {
    let vm_a = chr + chr::VM;
    c.set_int(chr + chr::MOTION_FPS, 0x1E00);
    ch_motion_setup_fcurve(c, chr, arg);
    c.set_int(vm_a + vm::FRAME_START, x);
    let mut y = y;
    if y < 0 {
        y = (c.i16(arg) as i32) << 8;
    }
    c.set_int(vm_a + vm::FRAME_LENGTH, y.wrapping_sub(x));
    c.set_int(vm_a + vm::FRAME_END, y.wrapping_sub(1));
    if s16_at(c, vm_a + vm::NEXT_LOOP) == -1 {
        put16(c, vm_a + vm::LOOPS_LEFT, id);
    } else {
        let next = s16_at(c, vm_a + vm::NEXT_LOOP);
        put16(c, vm_a + vm::LOOPS_LEFT, next);
    }
    put16(c, vm_a + vm::NEXT_LOOP, -1);
    put16(c, chr + chr::FRAME_STEP, 0x100);
    let start = c.int(vm_a + vm::FRAME_START);
    c.set_int(chr + chr::MOTION_FRAME, start);
    let hokan = s16_at(c, vm_a + vm::HOKAN_FRAMES);
    put16(c, chr + chr::HOKAN_FRAMES, hokan);
    if s16_at(c, chr + chr::HOKAN_FRAMES) == 0 {
        put16(c, chr + chr::HOKAN_FRAMES, 1);
    }
    let raw = c.long(chr + chr::FLAGS);
    c.set_long(chr + chr::FLAGS, raw & !0x10000u64);
    put16(c, vm_a + vm::PLAYING, 1);
    0
}

pub fn ch_anim_copy2(c: &mut Ctx, chr: u32) {
    let param_p = c.word(chr + chr::PARAM);
    let scale = c.float(param_p + param::MOTION_SCALE);
    let angle = |cur: i32| wrap_motion_angle(fmul(fmul(cur as f32, 3.141592), fdiv(1.0, 2048.0)));
    let translate = |cur: i32| fmul(cur as f32, scale);
    let quarter = |cur: i32| fmul(cur as f32, fdiv(1.0, 4096.0));

    let mut remap_cnt = 0i32;
    let mut p = c.word(chr + chr::CHANNELS);
    let remap = c.word(chr + chr::BONE_REMAP);
    if remap != 0 {
        remap_cnt = c.u16(remap + remap::COUNT) as i32;
    }
    let mut i = 0i32;
    while i < bone_count(c, chr) {
        let mut target: Option<u32> = None;
        if remap != 0 {
            if i >= remap_cnt {
                break;
            }
            let idx = c.u16(remap + remap::INDICES + (i as u32).wrapping_mul(2)) as u32;
            if idx != 0xFFFF {
                let slots = c.word(chr + chr::SLOTS);
                target = Some(slots.wrapping_add(idx.wrapping_mul(slot::SIZE)));
            }
        } else {
            let slots = c.word(chr + chr::SLOTS);
            target = Some(slots.wrapping_add((i as u32).wrapping_mul(slot::SIZE)));
        }
        if let Some(bone) = target {
            for k in 0..9u32 {
                let q = p + k * fcurve::SIZE;
                if c.i8(q + fcurve::CHANGED) != 0 {
                    put8(c, q + fcurve::CHANGED, 0);
                    let cur = s16_at(c, q + fcurve::CURRENT);
                    match k {
                        0..=2 => c.set_float(bone + slot::ROTATION + 4 * k, angle(cur)),
                        3..=5 => c.set_float(bone + slot::TRANSLATION + 4 * (k - 3), translate(cur)),
                        _ => c.set_float(bone + slot::SCALE + 4 * (k - 6), quarter(cur)),
                    }
                }
            }
        }
        i += 1;
        p = p.wrapping_add(9 * fcurve::SIZE);
    }
}

pub fn ch_sys_get_keep_speed(c: &mut Ctx) -> i8 {
    call::<i32>(c, F_Sg_GetKeepFps, &[]) as i8
}

pub fn ch_sys_set_keep_speed(c: &mut Ctx, a: i32) {
    call::<i32>(c, F_Sg_SetKeepFps, &[a.into()]);
}

pub fn ch_set_keep_fps(c: &mut Ctx, chr: u32, v: i32) -> i32 {
    let old = flags_bit(c, chr, 20);
    flags_set(c, chr, 20, v);
    old
}

pub fn ch_get_keep_fps(c: &mut Ctx, chr: u32) -> i32 {
    flags_bit(c, chr, 20)
}

pub fn ch_motion_set_half(c: &mut Ctx, v: i32) {
    c.set_int(g_ChrMotionHalf, v);
}

pub fn ch_motion_get_half(c: &mut Ctx) -> i32 {
    c.int(g_ChrMotionHalf)
}

fn apply_motion_frame(c: &mut Ctx, chr: u32) {
    ch_motion_apply(c, chr);
    let hokan = s16_at(c, chr + chr::HOKAN_FRAMES);
    ch_motion_calc_hokan(c, chr, hokan);
    ch_anim_copy2(c, chr);
    if s16_at(c, chr + chr::HOKAN_FRAMES) >= 2 {
        let v = s16_at(c, chr + chr::HOKAN_FRAMES) - 1;
        put16(c, chr + chr::HOKAN_FRAMES, v);
        if s16_at(c, chr + chr::HOKAN_FRAMES) <= 0 {
            put16(c, chr + chr::HOKAN_FRAMES, 1);
        }
    }
}

pub fn ch_anim(c: &mut Ctx, chr: u32, apply: i32) {
    let mut step: i32;
    if flags_bit(c, chr, 6) != 0 {
        let clip_p = c.word(chr + chr::MOTION_CLIP);
        if clip_p == 0 {
            return;
        }
        if flags_bit(c, chr, 31) == 0 {
            ch_increment_frame(c, chr);
            step = s16_at(c, chr + chr::FRAME_STEP).wrapping_mul(s16_at(c, chr + chr::MOTION_SPEED)) >> 8;
            step = step.wrapping_mul(c.int(chr + chr::MOTION_FPS)).wrapping_div(0x1E00);
            if c.int(g_ChrMotionHalf) != 0 {
                step = step.wrapping_div(2);
            }
            apply_motion_frame(c, chr);
            let mf = c.int(chr + chr::MOTION_FRAME).wrapping_add(step);
            c.set_int(chr + chr::MOTION_FRAME, mf);
        } else {
            step = s16_at(c, chr + chr::FRAME_STEP);
            if c.int(g_ChrMotionHalf) != 0 {
                step = step.wrapping_div(2);
            }
            let mf = c.int(chr + chr::MOTION_FRAME).wrapping_add(step);
            c.set_int(chr + chr::MOTION_FRAME, mf);
            while c.int(chr + chr::MOTION_FRAME) >= (c.i16(clip_p + clip::FRAME_COUNT) as i32) << 8 {
                let v = c.int(chr + chr::MOTION_FRAME).wrapping_sub((c.i16(clip_p + clip::FRAME_COUNT) as i32) << 8);
                c.set_int(chr + chr::MOTION_FRAME, v);
            }
            while c.int(chr + chr::MOTION_FRAME) < 0 {
                let v = c.int(chr + chr::MOTION_FRAME).wrapping_add((c.i16(clip_p + clip::FRAME_COUNT) as i32) << 8);
                c.set_int(chr + chr::MOTION_FRAME, v);
            }
            let mut n = (c.int(chr + chr::MOTION_FRAME) >> 8).wrapping_add(1);
            while n >= c.i16(clip_p + clip::FRAME_COUNT) as i32 {
                n = n.wrapping_sub(c.i16(clip_p + clip::FRAME_COUNT) as i32);
            }
            while n < 0 {
                n = n.wrapping_add(c.i16(clip_p + clip::FRAME_COUNT) as i32);
            }
            let samples = c.word(clip_p + clip::SAMPLES);
            let mf = c.int(chr + chr::MOTION_FRAME);
            call::<()>(c, F_SG_ApplyRawClip, &[chr.into(), samples.into(), mf.into(), n.into()]);
        }
    } else if c.word(chr + chr::VM + vm::PC) != 0 {
        step = s16_at(c, chr + chr::FRAME_STEP).wrapping_mul(s16_at(c, chr + chr::MOTION_SPEED)) >> 8;
        step = step.wrapping_mul(c.int(chr + chr::MOTION_FPS)).wrapping_div(0x1E00);
        if flags_bit(c, chr, 20) != 0 {
            let keep = call::<i32>(c, F_Sg_GetKeepFps, &[]) as i8;
            if keep != 0 {
                let fixed = c.int(g_SgFrameStepFixed);
                let prod = step.wrapping_mul(fixed) as u32;
                step = (prod >> 8) as i32;
            }
        }
        put16(c, chr + chr::CURRENT_STEP, step);
        call::<()>(c, F_Ch_SeqFrame, &[chr.into()]);
        if c.int(g_ChrMotionHalf) != 0 {
            step = step.wrapping_div(2);
        }
        if apply != 0 {
            apply_motion_frame(c, chr);
        }
        let mf = c.int(chr + chr::MOTION_FRAME).wrapping_add(step);
        c.set_int(chr + chr::MOTION_FRAME, mf);
    }
    let bind = c.word(chr + chr::BIND_TARGET);
    if bind != 0 {
        if ((c.u16(chr + chr::ID) as i32).wrapping_sub(0x403D) as u32) < 5 {
            for (dst_i, src_i) in [(1u32, 9u32), (2, 10), (3, 11)] {
                let dst = c.word(chr + chr::SLOTS).wrapping_add(dst_i * slot::SIZE);
                let src = c.word(bind + chr::SLOTS).wrapping_add(src_i * slot::SIZE);
                copy_rotation(c, src, dst);
            }
        }
    }
}

game! {
    F_Ch_MotionGetFrame => ch_motion_get_frame(u32) -> i32;
    F_SG_StepChannels => sg_step_channels(u32, i32);
    F_SG_RewindChannels => sg_rewind_channels(u32);
    F_Ch_MotionRemappingFcurve => ch_motion_remapping_fcurve(u32, i32);
    F_Ch_MotionSetupFcurve => ch_motion_setup_fcurve(u32, u32);
    F_Ch_MotionCalcHokan => ch_motion_calc_hokan(u32, i32);
    F_Ch_MotionSetLoop => ch_motion_set_loop(u32, i32);
    F_Ch_MotionGetLoop => ch_motion_get_loop(u32) -> i16;
    F_Ch_GetWaitMotion => ch_get_wait_motion(u32) -> i8;
    F_Ch_IncrementFrame => ch_increment_frame(u32) -> i32;
    F_Ch_MotionApply => ch_motion_apply(u32);
    F_Ch_SetMotionSeq => ch_set_motion_seq(u32, u32, i32, i32, i32) -> i32;
    F_Ch_AnimCopy2 => ch_anim_copy2(u32);
    F_Ch_SysGetKeepSpeed => ch_sys_get_keep_speed() -> i8;
    F_Ch_SysSetKeepSpeed => ch_sys_set_keep_speed(i32);
    F_Ch_SetKeepFps => ch_set_keep_fps(u32, i32) -> i32;
    F_Ch_GetKeepFps => ch_get_keep_fps(u32) -> i32;
    F_Ch_MotionSetHalf => ch_motion_set_half(i32);
    F_Ch_MotionGetHalf => ch_motion_get_half() -> i32;
    F_Ch_Anim => ch_anim(u32, i32);
}
