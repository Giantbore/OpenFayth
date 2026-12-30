//! German (SCES-50492) and Spanish (SCES-50494) discs.
//!
//! Their program is that of the French, English and Italian discs plus 16 instructions: the code after them is shifted, the
//! data keep their addresses. Here the program and the battle modules are brought back to the addresses this build was
//! translated for. `eu_discs.bin` holds only positions and checksums. `tools/generate.py` does the same conversion.
use crate::{Ctx, Rewritten};
use std::sync::{atomic::{AtomicBool, Ordering::Relaxed}, OnceLock};

/// The loaded disc is the German or the Spanish one.
static SHIFT: AtomicBool = AtomicBool::new(false);
/// A German or Spanish language pack is in use: its data needs the extra effect, whatever the disc.
static EXTRA_EFFECT: AtomicBool = AtomicBool::new(false);
pub fn set_extra_effect(on: bool) { EXTRA_EFFECT.store(on, Relaxed); }
static BYTES: &[u8] = include_bytes!("eu_discs.bin");
const MODULES: u32 = 0x01b0_0000;
/// Position of the program in its file, then end of its code (in bytes from this position).
const START_VALUE: usize = 0x1000;
const CODE_END: usize = 0x20_049c;
const SIZE: usize = 0x47_cb0c;
/// Added instructions: 2 to 0x1CEAE8, 14 (empty) to 0x2F7FC8.
const ADDITION_1: usize = 0xc_eae8;
const ADDITION_2: usize = 0x1f_7fc8;

struct Module { size_value: u32, jumps: usize, pointers: usize, after: u32 }
struct Table {
    jumps: Vec<u32>, immediate: Vec<u32>, pointers: Vec<u32>,
    blocks: Vec<&'static [u8]>, modules: std::collections::HashMap<u32, Module>,
}

/// Address of the French code matching a German or Spanish address.
fn address_value(v: u32) -> u32 { if v < 0x1c_eae8 { v } else if v < 0x2f_7fc8 { v - 8 } else { v - 0x40 } }
fn jump_value(m: u32) -> u32 { m & 0xfc00_0000 | address_value((m & 0x03ff_ffff) << 2) >> 2 }
/// CRC-32 usuel.
fn fingerprint(o: &[u8]) -> u32 {
    !o.iter().fold(!0u32, |h, &x| (0..8).fold(h ^ x as u32, |h, _| h >> 1 ^ (0xedb8_8320 & (h & 1).wrapping_neg())))
}

/// Sequence of increasing positions, in words, encoded by gaps.
fn positions(b: &[u8]) -> Vec<u32> {
    let (mut r, mut p, mut v, mut d) = (Vec::new(), 0u32, 0u32, 0);
    for &x in b {
        v |= ((x & 127) as u32) << d;
        if x & 128 != 0 { d += 7; } else { p += v; r.push(p); v = 0; d = 0; }
    }
    r
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut p = 8;
        fn take_value(p: &mut usize, n: usize) -> &'static [u8] { *p += n; &BYTES[*p - n..*p] }
        let u32_ = |p: &mut usize| { let b = take_value(p, 4); u32::from_le_bytes([b[0], b[1], b[2], b[3]]) };
        let u16_ = |p: &mut usize| { let b = take_value(p, 2); u16::from_le_bytes([b[0], b[1]]) as usize };
        let mut lists: Vec<Vec<u32>> = (0..4).map(|_| { let n = u32_(&mut p) as usize; positions(take_value(&mut p, n)) }).collect();
        let pointers = lists.pop().unwrap_or_default();
        lists.pop(); // immediates shifted by 0x40: none
        let immediate = lists.pop().unwrap_or_default();
        let jumps = lists.pop().unwrap_or_default();
        let blocks = (0..u32_(&mut p)).map(|_| { let n = u16_(&mut p); take_value(&mut p, n) }).collect();
        let modules = (0..u32_(&mut p)).map(|_| {
            let (size_value, before_value) = (u32_(&mut p), u32_(&mut p));
            let (jumps, pointers) = (u16_(&mut p), u16_(&mut p));
            (before_value, Module { size_value, jumps, pointers, after: u32_(&mut p) })
        }).collect();
        Table { jumps, immediate, pointers, blocks, modules }
    })
}

fn change(o: &mut [u8], words_value: &[u32], f: impl Fn(u32) -> u32) {
    for &i in words_value {
        let Some(m) = o.get_mut(4 * i as usize..4 * i as usize + 4) else { return };
        let v = f(u32::from_le_bytes([m[0], m[1], m[2], m[3]]));
        m.copy_from_slice(&v.to_le_bytes());
    }
}

/// Game Over is a translated effect (0x2C9) on these discs, besides the original (0x29F); both are freed by their module.
pub static TABLE: &[Rewritten] = &[Rewritten { address_value: 0x001c_ead8, name_value: "MsEffectForceFree", f: free_effect }];
fn free_effect(c: &mut Ctx) {
    if !c.tick_front(0x001c_ead8, 1) { c.jump = ps2_rt::OptAddr::Some(c.u32(31)); return; }
    if c.u32(4) == 0x29f || c.u32(4) == 0x2c9 && (SHIFT.load(Relaxed) || EXTRA_EFFECT.load(Relaxed)) {
        c.set32(4, c.lw(0x0066_2620));
        c.jump = ps2_rt::OptAddr::Some(c.lw(0x01b0_0020));
    } else {
        c.jump = ps2_rt::OptAddr::Some(0x0029_7ea0);
    }
}

/// Brings the German or Spanish program file back to the translated addresses. The caller checks the code fingerprint.
pub fn program_value(elf: &[u8]) -> Option<Vec<u8>> {
    let g = elf.get(START_VALUE..START_VALUE + SIZE)?;
    let mut o = Vec::with_capacity(elf.len());
    o.extend_from_slice(&elf[..START_VALUE]);
    o.extend_from_slice(&g[..ADDITION_1]);
    o.extend_from_slice(&g[ADDITION_1 + 8..ADDITION_2]);
    o.extend_from_slice(&g[ADDITION_2 + 56..CODE_END + 64]);
    o.extend_from_slice(&elf[START_VALUE + CODE_END..]);
    o[START_VALUE + CODE_END..START_VALUE + CODE_END + 64].fill(0);
    let t = table();
    let p = &mut o[START_VALUE..];
    change(p, &t.jumps, jump_value);
    change(p, &t.immediate, |m| m & 0xffff_0000 | (m.wrapping_sub(8) & 0xffff));
    change(p, &t.pointers, address_value);
    // two branches whose range changes; the first (reading focus information) skips the same thing
    change(p, &[(0xa_d168) / 4], |_| 0x1040_0027);
    change(p, &[(0xc_eae0) / 4], |_| 0x1082_0004);
    SHIFT.store(true, Relaxed);
    Some(o)
}

/// Battle module just decompressed: its calls to the program are brought back to the translated addresses.
pub fn module(c: &mut Ctx, start_data: u32, end_value: u32) {
    if !SHIFT.load(Relaxed) || start_data & 0x1fff_ffff != MODULES || end_value <= start_data { return; }
    let (a, n) = (MODULES as usize, (end_value - start_data) as usize);
    let Some(o) = c.ram.get_mut(a..a + n) else { return };
    let t = table();
    let Some(m) = t.modules.get(&fingerprint(o)).filter(|m| m.size_value as usize == n) else {
        // Other content (animation, picture) is left as it is; an unknown module is reported.
        if o.chunks_exact(4).take(8).filter(|m| m[3] == 1 && m[2] & 0xf0 == 0xb0).count() >= 3 { eprintln!("DISC unknown battle module of {n} bytes, not converted"); }
        return;
    };
    change(o, &positions(t.blocks[m.jumps]), jump_value);
    change(o, &positions(t.blocks[m.pointers]), address_value);
    if fingerprint(o) != m.after { eprintln!("DISC battle module of {n} bytes: conversion check failed"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_readable() {
        assert_eq!(fingerprint(b"123456789"), 0xcbf4_3926);
        let t = table();
        assert_eq!((t.jumps.len(), t.immediate.len(), t.pointers.len()), (19310, 373, 5230));
        assert!(t.modules.len() > 500 && t.modules.values().all(|m| m.jumps.max(m.pointers) < t.blocks.len()));
    }
}
