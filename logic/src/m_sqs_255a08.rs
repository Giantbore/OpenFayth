//! LZ unpacking of the sqs_255A08 file: two methods (3 and 4 distance bits), from one piece or from two parts.
use crate::prelude::*;

/// Packed data. `end` is 0 when the data is in one piece; else it is the end of the first part, which goes on at `next`.
struct LzInput {
    src: u32,
    end: u32,
    next: u32,
}

/// Changes to the second part when the first one is used up.
fn lz_check_end(input: &mut LzInput) {
    if input.end != 0 && input.src >= input.end {
        input.src = input.next;
        input.end = 0;
    }
}

fn lz_byte(c: &Ctx, input: &mut LzInput) -> u8 {
    let byte = c.u8(input.src);
    input.src = input.src.wrapping_add(1);
    lz_check_end(input);
    byte
}

/// Returns the end of the output. The output may overwrite packed data that is already read, so everything goes byte by byte.
fn lz_decode(c: &mut Ctx, input: &mut LzInput, mut out: u32, distance_bits: i32) -> u32 {
    let start = out;
    input.src = input.src.wrapping_add(5);
    loop {
        let code = lz_byte(c, input) as i32;
        if code & 0x80 != 0 {
            let mut distance = (code & ((1 << distance_bits) - 1)) << 8;
            let mut count = ((code & 0x7F) >> distance_bits).wrapping_add(3);
            distance |= lz_byte(c, input) as i32;
            distance = distance.wrapping_add(1);
            loop {
                let v = if (out as i64 - start as i64) >= distance as i64 {
                    c.u8(out.wrapping_sub(distance as u32))
                } else {
                    0
                };
                c.set_u8(out, v);
                out = out.wrapping_add(1);
                count = count.wrapping_sub(1);
                if count == 0 {
                    break;
                }
            }
        } else if code >= 0x7E {
            let mut count = lz_byte(c, input) as i32;
            if code == 0x7E {
                count = count.wrapping_add(4);
            } else {
                count |= (lz_byte(c, input) as i32) << 8;
            }
            let byte = lz_byte(c, input);
            loop {
                c.set_u8(out, byte);
                out = out.wrapping_add(1);
                count = count.wrapping_sub(1);
                if count == 0 {
                    break;
                }
            }
        } else if code != 0 {
            let mut n = code;
            loop {
                let b = lz_byte(c, input);
                c.set_u8(out, b);
                out = out.wrapping_add(1);
                n = n.wrapping_sub(1);
                if n == 0 {
                    break;
                }
            }
        } else {
            return out;
        }
    }
}

/// Unpacks data in one piece. Stores the unpacked size and returns the packed size.
fn lz_decode_whole(c: &mut Ctx, src: u32, dst: u32, size: u32, distance_bits: i32) -> i32 {
    let mut input = LzInput { src, end: 0, next: 0 };
    let end = lz_decode(c, &mut input, dst, distance_bits);
    c.set_int(size, end.wrapping_sub(dst) as i32);
    input.src.wrapping_sub(src) as i32
}

pub fn sa_meth01dec(c: &mut Ctx, src: u32, dst: u32, size: u32) -> i32 {
    lz_decode_whole(c, src, dst, size, 3)
}

pub fn sa_meth02dec(c: &mut Ctx, src: u32, dst: u32, size: u32) -> i32 {
    lz_decode_whole(c, src, dst, size, 4)
}

pub fn sa_meth01dec_split(c: &mut Ctx, src: u32, dst: u32, length: i32, next: u32) -> i32 {
    let mut input = LzInput { src, end: src.wrapping_add(length as u32), next };
    lz_decode(c, &mut input, dst, 3);
    0
}

game! {
    F_sa_meth01dec => sa_meth01dec(u32, u32, u32) -> i32;
    F_sa_meth02dec => sa_meth02dec(u32, u32, u32) -> i32;
    F_sa_meth01dec_split => sa_meth01dec_split(u32, u32, i32, u32) -> i32;
}
