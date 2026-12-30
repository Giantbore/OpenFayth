//! Byte-by-byte LZ decompressors FUN_00255cf8 and FUN_00255ec8 (batch 601).
//!
//! ~28 % of the blocks executed by the EE thread (measured with FFX_HIST). The recompiled code makes a
//! round trip through the dispatcher for EACH source byte read (helper 0x255ea4 /
//! 0x256074 called by `jal`). Here: same memory writes, same
//! final registers, and the same consumption of the `tick_front` budget (same
//! pc and same n), but the helper is inline and the registers live in local variables.
//!
//! Format (read from the code, not guessed): 5-byte header skipped; a2 += a0
//! (end of the source buffer); when the source pointer reaches a2 it jumps to a3 (only
//! once, flag t0). Control byte t9:
//!   bit 7: back copy, length ((t9 >> LSH) & LMASK) + 3, distance
//!           (((t9 & HMASK) << 8) | next byte) + 1; if the destination is in
//!           the first window (a1 <= start + WIN) and the source falls before the
//!           start of the destination, the byte written is 0;
//!   0: end (return to the original caller, ra = t4);
//!   1..125: t9 literal bytes;
//!   126: repetition, count = byte1 + 4, value byte2;
//!   127: repetition, 16-bit count (byte1 | byte2 << 8), value byte3.
//! Variant 1 (0x255cf8): WIN 0x7ff, LSH 3, LMASK 0xf, HMASK 7.
//! Variant 2 (0x255ec8): WIN 0xfff, LSH 4, LMASK 7,   HMASK 0xf.
//! A 16-bit or 8-bit count of zero loops 2^32 times, as the original does.

use crate::{Ctx, Rewritten};

const AT: usize = 1;
const A0: usize = 4;
const A1: usize = 5;
const A2: usize = 6;
const A3: usize = 7;
const T0: usize = 8;
const T1: usize = 9;
const T2: usize = 10;
const T3: usize = 11;
const T4: usize = 12;
const T5: usize = 13;
const T6: usize = 14;
const T7: usize = 15;
const T8: usize = 24;
const T9: usize = 25;
const RA: usize = 31;
const TRACKING: [usize; 17] = [AT, A0, A1, A2, A3, T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, RA, 0];

pub static TABLE: &[Rewritten] = &[
    Rewritten { address_value: 0x0025_5cf8, name_value: "decompress_lz_a", f: decompress_a },
    Rewritten { address_value: 0x0025_5ec8, name_value: "decompress_lz_b", f: decompress_b },
];

struct State {
    r: [u32; 32],
    dirty: u32,
}

impl State {
    #[inline(always)]
    fn w(&mut self, i: usize, v: u32) {
        self.r[i] = v;
        self.dirty |= 1 << i;
    }
    /// Writes into the context only the registers that were modified (as the recompiled code does).
    #[inline(never)]
    fn empty_value(&self, c: &mut Ctx) {
        for i in 1..32 {
            if self.dirty >> i & 1 == 1 {
                c.set32(i, self.r[i]);
            }
        }
    }
}

#[inline(always)]
fn sx(x: u32) -> u64 {
    x as i32 as i64 as u64
}

pub fn decompress_a(c: &mut Ctx) {
    decompress::<0>(c)
}
pub fn decompress_b(c: &mut Ctx) {
    decompress::<1>(c)
}

#[inline(always)]
fn decompress<const V: u8>(c: &mut Ctx) {
    let d: u32 = if V == 0 { 0 } else { 0x1d0 };
    let (win, lsh, lmask, hmask): (u32, u32, u32, u32) =
        if V == 0 { (0x7ff, 3, 0xf, 7) } else { (0xfff, 4, 7, 0xf) };
    let mut s = State { r: [0; 32], dirty: 0 };
    for &i in TRACKING.iter() {
        s.r[i] = c.u32(i);
    }
    let mut count_value: u32 = 0;

    // Budget: same call as the recompiled code; on failure, registers written
    // then exit (resume happens at the pc noted by tick_front).
    macro_rules! tick {
        ($pc:expr, $n:expr) => {
            if !c.tick_front($pc + d, $n) {
                s.empty_value(c);
                c.jump = ps2_rt::OptAddr::Some(s.r[RA]);
                return;
            }
        };
    }
    // Reads one source byte (calling block + helper 0x255ea4 inline).
    macro_rules! read_data {
        ($dest:expr, $ret:expr) => {{
            let b = c.lbu(s.r[A0]);
            s.w($dest, b);
            s.w(RA, $ret + d);
            s.w(A0, s.r[A0].wrapping_add(1));
            tick!(0x0025_5ea4u32, 1);
            let mut nbh = 0u32;
            if s.r[T0] == 0 {
                nbh = 1;
                let t1 = s.r[A0].wrapping_sub(s.r[A2]);
                s.w(T1, t1);
                if (t1 as i32) >= 0 {
                    nbh = 2;
                    s.w(T0, 1);
                    s.w(A0, s.r[A3]);
                }
            }
            tick!(0x0025_5ec0u32, nbh + 1);
            count_value = 0;
        }};
    }

    // 0x255cf8
    tick!(0x0025_5cf8u32, count_value + 1);
    count_value = 0;
    s.w(T4, s.r[RA]);
    s.w(A2, s.r[A2].wrapping_add(s.r[A0]));
    s.w(T0, 0);
    s.w(A0, s.r[A0].wrapping_add(5));
    s.w(T2, s.r[A1].wrapping_add(win));
    s.w(T3, s.r[A1]);

    'principal: loop {
        // 0x255d10
        tick!(0x0025_5d10u32, count_value + 1);
        read_data!(T9, 0x0025_5d1c);
        // 0x255d1c
        count_value += 1;
        let t9 = s.r[T9];
        let cond_copy = t9 & 0x80 != 0;
        s.w(AT, t9.wrapping_sub(126));
        if cond_copy {
            // 0x255dc8: back copy
            tick!(0x0025_5dc8u32, count_value + 1);
            let n = ((t9 >> lsh) & lmask).wrapping_add(3);
            s.w(T7, n);
            s.w(AT, t9 & hmask);
            read_data!(T6, 0x0025_5de4);
            // 0x255de4
            count_value += 1;
            let at = s.r[AT] << 8;
            let t6 = (s.r[T6] | at).wrapping_add(1);
            s.w(T6, t6);
            let outside_window = sx(s.r[T2]) < sx(s.r[A1]);
            s.w(AT, outside_window as u32);
            if outside_window {
                // 0x255dfc
                count_value += 1;
                s.w(T5, s.r[A1].wrapping_sub(t6));
                loop {
                    // 0x255e00
                    tick!(0x0025_5e00u32, count_value + 1);
                    count_value = 0;
                    let v = c.lbu(s.r[T5]);
                    s.w(AT, v);
                    s.w(T7, s.r[T7].wrapping_sub(1));
                    s.w(T5, s.r[T5].wrapping_add(1));
                    c.wb(s.r[A1], v as u8);
                    s.w(A1, s.r[A1].wrapping_add(1));
                    if s.r[T7] == 0 {
                        break;
                    }
                }
                count_value += 1; // 0x255e1c
                continue 'principal;
            }
            // 0x255e24
            loop {
                tick!(0x0025_5e24u32, count_value + 1);
                count_value = 0;
                let at = s.r[T6].wrapping_add(s.r[T3]);
                let before_value = sx(s.r[A1]) < sx(at);
                s.w(AT, before_value as u32);
                if before_value {
                    // 0x255e54: zero byte
                    tick!(0x0025_5e54u32, count_value + 1);
                    count_value = 0;
                    c.wb(s.r[A1], 0);
                    s.w(T7, s.r[T7].wrapping_sub(1));
                    let again = s.r[T7] != 0;
                    s.w(A1, s.r[A1].wrapping_add(1));
                    if again {
                        continue;
                    }
                    count_value += 1; // 0x255e64
                    continue 'principal;
                }
                // 0x255e34
                count_value += 1;
                s.w(T5, s.r[A1].wrapping_sub(s.r[T6]));
                let v = c.lbu(s.r[T5]);
                s.w(AT, v);
                s.w(T7, s.r[T7].wrapping_sub(1));
                c.wb(s.r[A1], v as u8);
                let again = s.r[T7] != 0;
                s.w(A1, s.r[A1].wrapping_add(1));
                if again {
                    continue;
                }
                count_value += 1; // 0x255e4c
                continue 'principal;
            }
        }
        // 0x255d28
        count_value += 1;
        if ((t9.wrapping_sub(126)) as i32) < 0 {
            // 0x255e6c: t9 literal bytes
            tick!(0x0025_5e6cu32, count_value + 1);
            count_value = 0;
            if t9 == 0 {
                // 0x255e98 : fin
                tick!(0x0025_5e98u32, count_value + 1);
                s.w(RA, s.r[T4]);
                s.empty_value(c);
                c.jump = ps2_rt::OptAddr::Some(s.r[RA]);
                return;
            }
            loop {
                // 0x255e74
                tick!(0x0025_5e74u32, count_value + 1);
                read_data!(AT, 0x0025_5e80);
                // 0x255e80
                count_value += 1;
                s.w(T9, s.r[T9].wrapping_sub(1));
                c.wb(s.r[A1], s.r[AT] as u8);
                let again = s.r[T9] != 0;
                s.w(A1, s.r[A1].wrapping_add(1));
                if again {
                    continue;
                }
                count_value += 1; // 0x255e90
                continue 'principal;
            }
        }
        // 0x255d30
        count_value += 1;
        if t9.wrapping_sub(126) == 0 {
            // 0x255d88 : repetition courte
            tick!(0x0025_5d88u32, count_value + 1);
            read_data!(T7, 0x0025_5d94);
            // 0x255d94
            count_value += 1;
            read_data!(T6, 0x0025_5da0);
            // 0x255da0
            count_value += 1;
            s.w(T7, s.r[T7].wrapping_add(4));
            loop {
                // 0x255da4
                tick!(0x0025_5da4u32, count_value + 1);
                count_value = 0;
                s.w(T7, s.r[T7].wrapping_sub(1));
                c.wb(s.r[A1], s.r[T6] as u8);
                let again = s.r[T7] != 0;
                s.w(A1, s.r[A1].wrapping_add(1));
                if again {
                    continue;
                }
                count_value += 1; // 0x255dc0
                continue 'principal;
            }
        }
        // 0x255d38: long repetition (t9 == 127)
        count_value += 1;
        read_data!(T8, 0x0025_5d44);
        count_value += 1; // 0x255d44
        read_data!(T7, 0x0025_5d50);
        // 0x255d50
        count_value += 1;
        s.w(T7, (s.r[T7] << 8) | s.r[T8]);
        read_data!(T6, 0x0025_5d64);
        loop {
            // 0x255d64
            tick!(0x0025_5d64u32, count_value + 1);
            count_value = 0;
            s.w(T7, s.r[T7].wrapping_sub(1));
            c.wb(s.r[A1], s.r[T6] as u8);
            let again = s.r[T7] != 0;
            s.w(A1, s.r[A1].wrapping_add(1));
            if again {
                continue;
            }
            count_value += 1; // 0x255d80
            continue 'principal;
        }
    }
}
