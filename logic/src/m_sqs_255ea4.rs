//! LZ decompressor for packed data that may come in two parts (method 2), and the step run after each byte to switch to the second part.
use crate::prelude::*;

/// Offsets in SaLzInput.
mod lz_input {
    pub const SRC: u32 = 0x0;
    pub const END: u32 = 0x4;
    pub const NEXT: u32 = 0x8;
}

/// Bits of the distance in the first byte of a copy, for method 2.
const DISTANCE_BITS: u32 = 4;

/// The packed data read by the decoder, kept in local variables.
#[derive(Clone, Copy)]
struct Input {
    src: u32,
    end: u32,
    next: u32,
}

/// Changes to the second part when the first one is used up (on the structure in memory).
fn check_end_in_memory(c: &mut Ctx, p: u32) {
    let end = c.word(p + lz_input::END);
    if end != 0 && c.word(p + lz_input::SRC) >= end {
        let next = c.word(p + lz_input::NEXT);
        c.set_word(p + lz_input::SRC, next);
        c.set_word(p + lz_input::END, 0);
    }
}

/// Changes to the second part when the first one is used up (local input).
fn check_end(input: &mut Input) {
    if input.end != 0 && input.src >= input.end {
        input.src = input.next;
        input.end = 0;
    }
}

/// Reads one packed byte, then checks the end of the first part.
fn read_byte(c: &Ctx, input: &mut Input) -> u8 {
    let byte = c.u8(input.src);
    input.src = input.src.wrapping_add(1);
    check_end(input);
    byte
}

/// Decodes into dst from the packed data; returns the end of the output.
fn decode(c: &mut Ctx, input: &mut Input, mut out: u32) -> u32 {
    let start = out;

    input.src = input.src.wrapping_add(5);
    loop {
        let code = read_byte(c, input) as i32;

        if code & 0x80 != 0 {
            let mut distance = (code & ((1 << DISTANCE_BITS) - 1)) << 8;
            let mut count = ((code & 0x7f) >> DISTANCE_BITS) + 3;

            distance |= read_byte(c, input) as i32;
            distance += 1;
            loop {
                let value = if out.wrapping_sub(start) >= distance as u32 {
                    c.u8(out.wrapping_sub(distance as u32))
                } else {
                    0
                };
                c.set_u8(out, value);
                out = out.wrapping_add(1);
                count -= 1;
                if count == 0 {
                    break;
                }
            }
        } else if code >= 0x7e {
            let mut count = read_byte(c, input) as u32;

            if code == 0x7e {
                count += 4;
            } else {
                count |= (read_byte(c, input) as u32) << 8;
            }
            let byte = read_byte(c, input);
            loop {
                c.set_u8(out, byte);
                out = out.wrapping_add(1);
                count = count.wrapping_sub(1);
                if count == 0 {
                    break;
                }
            }
        } else if code != 0 {
            let mut count = code;
            loop {
                let byte = read_byte(c, input);
                c.set_u8(out, byte);
                out = out.wrapping_add(1);
                count -= 1;
                if count == 0 {
                    break;
                }
            }
        } else {
            return out;
        }
    }
}

/// The step after each byte of the method 1 decompressor.
pub fn sa_meth01dec_split_check_end(c: &mut Ctx, input: u32) {
    check_end_in_memory(c, input);
}

/// Unpacks data whose first `length` bytes are at src and whose rest is at next.
pub fn sa_meth02dec_split(c: &mut Ctx, src: u32, dst: u32, length: i32, next: u32) -> i32 {
    let mut input = Input { src, end: src.wrapping_add(length as u32), next };
    decode(c, &mut input, dst);
    0
}

/// The same as sa_meth01dec_split_check_end, for sa_meth02dec_split.
pub fn sa_meth02dec_split_check_end(c: &mut Ctx, input: u32) {
    check_end_in_memory(c, input);
}

game! {
    F_sa_meth01dec_split_check_end => sa_meth01dec_split_check_end(u32);
    F_sa_meth02dec_split => sa_meth02dec_split(u32, u32, i32, u32) -> i32;
    F_sa_meth02dec_split_check_end => sa_meth02dec_split_check_end(u32);
}
