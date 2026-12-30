//! VU0 macro instructions (COP2).
//!
//! In macro mode, VU0 is used as a vector extension of the CPU:
//! `vf` holds 32 registers of 4 floats, `vi` 16 integer registers,
//! plus the accumulator, Q and the I register.
//!
//! Conventions (aligned with `vu_translator.cpp` / `vu_translation_helpers.cpp`
//! and with the VU1 interpreter `ps2_vu1_upper.cpp` / `ps2_vu1_lower.cpp`):
//! - destination mask = bits 21..24 of the word: bit 24 (0x8) = x, 23 = y,
//!   22 = z, 21 (0x1) = w;
//! - VF0 is wired to (0,0,0,1): constant reads, writes ignored;
//! - VI0 is wired to 0: writes ignored;
//! - VMOVE, VMR32, VABS, VITOF/VFTOI, VMFIR, VMTIR, VRGET, VRNEXT write
//!   into `ft`; binary operations write into `fd` (bits 6..10);
//! - the `...a` forms and VOPMULA write the accumulator, with the same
//!   mask; VMADD/VMSUB (and their Q/I variants) do not touch it.
//!
//! The computations go through the runtime's `ps2_f*` primitives: the PS2
//! float format is not IEEE-754 (no infinity nor denormals).

pub use game_abi::vu::*;
#[cfg(test)]
use game_abi::vu::simd::V;
use crate::Ctx;
use r5900::decode_at;

/// VF0: fixed components (0, 0, 0, 1).
const VF0: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Bases accepting a component suffix (`vaddx`, `vmaddaw`, ...).
const COMPONENT_BASES: [&str; 12] = [
    "vadd", "vsub", "vmul", "vmax", "vmini", "vmadd", "vmsub", "vadda", "vsuba", "vmula",
    "vmadda", "vmsuba",
];

#[inline]
fn dest_mask(word: u32) -> u8 {
    ((word >> 21) & 0xf) as u8
}

/// Component `i` (0 = x) written if the mask selects it:
/// x = bit 3, y = bit 2, z = bit 1, w = bit 0.
#[inline]
fn m(mask: u8, i: usize) -> bool {
    mask & (8 >> i) != 0
}




#[inline]
fn vmax(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        if a[0] > b[0] { a[0] } else { b[0] },
        if a[1] > b[1] { a[1] } else { b[1] },
        if a[2] > b[2] { a[2] } else { b[2] },
        if a[3] > b[3] { a[3] } else { b[3] },
    ]
}

#[inline]
fn vmin(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        if a[0] < b[0] { a[0] } else { b[0] },
        if a[1] < b[1] { a[1] } else { b[1] },
        if a[2] < b[2] { a[2] } else { b[2] },
        if a[3] < b[3] { a[3] } else { b[3] },
    ]
}




/// Writes `v` into `vf[reg]` according to the mask; VF0 ignores writes.
fn put(ctx: &mut Ctx, reg: usize, v: [f32; 4], mask: u8) {
    if reg & 31 == 0 {
        return;
    }
    for i in 0..4 {
        if m(mask, i) {
            ctx.vf[reg & 31][i] = v[i];
        }
    }
}

/// Writes `v` into the accumulator according to the destination mask.
fn put_acc(ctx: &mut Ctx, v: [f32; 4], mask: u8) {
    for i in 0..4 {
        if m(mask, i) {
            ctx.acc[i] = v[i];
        }
    }
}


/// Suffix component (`vaddx` -> 0, ..., `vaddw` -> 3).
#[inline]
fn component_suffix(mnemonic: &str) -> Option<usize> {
    match mnemonic.as_bytes().last()? {
        b'x' => Some(0),
        b'y' => Some(1),
        b'z' => Some(2),
        b'w' => Some(3),
        _ => None,
    }
}

/// Scale factor of the conversions: `vitof4` -> 16, `vftoi12` -> 4096...
fn fixed_scale(mnemonic: &str) -> f64 {
    match &mnemonic[5..] {
        "4" => 16.0,
        "12" => 4096.0,
        "15" => 32768.0,
        _ => 1.0,
    }
}

/// Reduces an instruction to a base and its second operand:
/// broadcast component (`vaddx` -> `vadd`, `ft.x`), Q operand (`vaddq`) or I
/// (`vaddi`). The other mnemonics are returned as they are.
fn resolve(mnemonic: &'static str, b: [f32; 4], q: f32, i: f32) -> (&'static str, [f32; 4]) {
    if let Some(c) = component_suffix(mnemonic) {
        let base = &mnemonic[..mnemonic.len() - 1];
        if COMPONENT_BASES.contains(&base) {
            return (base, [b[c]; 4]);
        }
    }
    match mnemonic {
        "vaddq" => ("vadd", [q; 4]),
        "vsubq" => ("vsub", [q; 4]),
        "vmulq" => ("vmul", [q; 4]),
        "vmaddq" => ("vmadd", [q; 4]),
        "vmsubq" => ("vmsub", [q; 4]),
        "vaddaq" => ("vadda", [q; 4]),
        "vsubaq" => ("vsuba", [q; 4]),
        "vmulaq" => ("vmula", [q; 4]),
        "vmaddaq" => ("vmadda", [q; 4]),
        "vmsubaq" => ("vmsuba", [q; 4]),
        "vaddi" => ("vadd", [i; 4]),
        "vsubi" => ("vsub", [i; 4]),
        "vmuli" => ("vmul", [i; 4]),
        "vmaddi" => ("vmadd", [i; 4]),
        "vmsubi" => ("vmsub", [i; 4]),
        "vaddai" => ("vadda", [i; 4]),
        "vsubai" => ("vsuba", [i; 4]),
        "vmulai" => ("vmula", [i; 4]),
        "vmaddai" => ("vmadda", [i; 4]),
        "vmsubai" => ("vmsuba", [i; 4]),
        "vmaxi" => ("vmax", [i; 4]),
        "vminii" => ("vmini", [i; 4]),
        _ => (mnemonic, b),
    }
}


/// Instruction names followed by FFX_VOPROBE (None = instruction not traced).
pub fn trace_name(word: u32) -> Option<&'static str> {
    let m = decode_at(word, 0).mnemonic;
    match m {
        "vclipw" | "vitof0" | "vitof4" | "vdiv" | "vmulax" | "vmulx" | "qmtc2" | "vmadday"
        | "vmaddaz" | "vmaddw" => Some(m),
        _ => {
            // QMTC2/QMFC2: the decoder does not always give them a name -> detection by the rs field.
            if (word >> 26) == 0x12 {
                let rs = (word >> 21) & 0x1f;
                if rs == 0x04 {
                    return Some("qmtc2");
                }
                if rs == 0x03 {
                    return Some("qmfc2");
                }
            }
            None
        }
    }
}


// ---------------------------------------------------------------------------
// Hot path: integer decoding.
//
// Measurement (working notes § 1.c): `vu::exec` = 20% of the main thread.
// The old code built a complete `Insn` (`r5900::decode_at`) then
// compared mnemonic strings, for each
// VU0 macro instruction. Here we read the fields of the machine word directly:
// `funct` (special1) or `(sa << 2) | (funct & 3)` (special2) give a compact
// integer code `(operation << 3) | operand selection`, and execution is a
// `match` on these codes. Same table as `vu_special1`/`vu_special2` of
// r5900; the equivalence is checked by the test `decode_fast_equivalent`,
// which runs both implementations on all the encodings and compares the
// Ctx state (vf, vi, acc, q, flags, unimplemented counter).
// ---------------------------------------------------------------------------

/// Selection of the secondary operand `t` (cf. `resolve` of the text path).

#[inline(always)]
const fn enc(op: u16, sel: u8) -> u16 {
    (op << 3) | sel as u16
}

/// SPECIAL1 (`funct`), table identical to `r5900::vu_special1`.
#[inline(always)]
fn decode_special1(funct: u32) -> u16 {
    match funct {
        // 0x00..0x1b : vadd/vsub/vmadd/vmsub/vmax/vmini/vmul + composante x..w
        0x00..=0x1b => enc(O_ADD + (funct >> 2) as u16, (funct & 3) as u8),
        0x1c => enc(O_MUL, S_Q),
        0x1d => enc(O_MAX, S_I),
        0x1e => enc(O_MUL, S_I),
        0x1f => enc(O_MINI, S_I),
        0x20 => enc(O_ADD, S_Q),
        0x21 => enc(O_MADD, S_Q),
        0x22 => enc(O_ADD, S_I),
        0x23 => enc(O_MADD, S_I),
        0x24 => enc(O_SUB, S_Q),
        0x25 => enc(O_MSUB, S_Q),
        0x26 => enc(O_SUB, S_I),
        0x27 => enc(O_MSUB, S_I),
        0x28 => enc(O_ADD, S_VEC),
        0x29 => enc(O_MADD, S_VEC),
        0x2a => enc(O_MUL, S_VEC),
        0x2b => enc(O_MAX, S_VEC),
        0x2c => enc(O_SUB, S_VEC),
        0x2d => enc(O_MSUB, S_VEC),
        0x2e => enc(O_VOPMSUB, S_VEC),
        0x2f => enc(O_MINI, S_VEC),
        0x30 => enc(O_VIADD, 0),
        0x31 => enc(O_VISUB, 0),
        0x32 => enc(O_VIADDI, 0),
        0x34 => enc(O_VIAND, 0),
        0x35 => enc(O_VIOR, 0),
        // 0x33, 0x36..0x3b (dont vcallms/vcallmsr) : non couvertes.
        _ => O_NONE,
    }
}

/// SPECIAL2 (`(sa << 2) | (funct & 3)`), table identical to `r5900::vu_special2`.
#[inline(always)]
fn decode_special2(idx: u32) -> u16 {
    match idx {
        0x00..=0x0f => enc(O_ADDA + (idx >> 2) as u16, (idx & 3) as u8),
        0x10..=0x13 => enc(O_ITOF, (idx & 3) as u8),
        0x14..=0x17 => enc(O_FTOI, (idx & 3) as u8),
        0x18..=0x1b => enc(O_MULA, (idx & 3) as u8),
        0x1c => enc(O_MULA, S_Q),
        0x1d => enc(O_ABS, 0),
        0x1e => enc(O_MULA, S_I),
        0x1f => enc(O_VCLIPW, S_VEC),
        0x20 => enc(O_ADDA, S_Q),
        0x21 => enc(O_MADDA, S_Q),
        0x22 => enc(O_ADDA, S_I),
        0x23 => enc(O_MADDA, S_I),
        0x24 => enc(O_SUBA, S_Q),
        0x25 => enc(O_MSUBA, S_Q),
        0x26 => enc(O_SUBA, S_I),
        0x27 => enc(O_MSUBA, S_I),
        0x28 => enc(O_ADDA, S_VEC),
        0x29 => enc(O_MADDA, S_VEC),
        0x2a => enc(O_MULA, S_VEC),
        0x2c => enc(O_SUBA, S_VEC),
        0x2d => enc(O_MSUBA, S_VEC),
        0x2e => enc(O_VOPMULA, S_VEC),
        0x2f => enc(O_NOP, 0),
        0x30 => enc(O_MOVE, 0),
        0x31 => enc(O_MR32, 0),
        0x38 => enc(O_VDIV, S_VEC),
        0x39 => enc(O_VSQRT, S_VEC),
        0x3a => enc(O_VRSQRT, S_VEC),
        0x3b => enc(O_NOP, 0), // vwaitq
        0x3c => enc(O_VMTIR, 0),
        0x3d => enc(O_VMFIR, 0),
        0x40 => enc(O_VRNEXT, 0),
        0x41 => enc(O_VRGET, 0),
        0x42 => enc(O_VRINIT, 0),
        0x43 => enc(O_VRXOR, 0),
        // 0x32, 0x33, 0x34..0x37 (VU0 memory), 0x3e/0x3f, > 0x43.
        _ => O_NONE,
    }
}

/// Executes a VU0 macro instruction.
#[inline]
pub fn exec(ctx: &mut Ctx, word: u32) {
    // Switch (isolation rule): FFX_OPT_VU=0 returns to the old
    // text decoder, identically, for a back-to-back run in game.
    if !ctx.opt_vu {
        return exec_text(ctx, word);
    }
    if (word >> 26) != 0x12 {
        return exec_text(ctx, word);
    }
    let funct = word & 0x3f;
    // The text decoder only recognises a macro instruction for rs >= 0x10.
    if ((word >> 21) & 0x1f) < 0x10 {
        return exec_text(ctx, word);
    }
    let code = if funct >= 0x3c {
        decode_special2(((word >> 6) & 0x1f) * 4 + (funct & 3))
    } else {
        decode_special1(funct)
    };
    if code == 0 {
        return exec_text(ctx, word);
    }
    apply(ctx, word, code)
}

/// Common body of the decoded operations: same semantics as the `match` of the
/// text path, arm by arm.
#[inline]
fn apply(ctx: &mut Ctx, word: u32, code: u16) {
    let op = code >> 3;
    let sel = (code & 7) as u8;
    let fd = ((word >> 6) & 0x1f) as usize;
    let fs = ((word >> 11) & 0x1f) as usize;
    let ft = ((word >> 16) & 0x1f) as usize;
    let mask = dest_mask(word);

    if op == O_NOP {
        return;
    }
    let a = read(ctx, fs);
    let b = read(ctx, ft);
    let acc = ctx.acc;
    let t = match sel {
        S_Q => [ctx.q; 4],
        S_I => [ctx.vu_i; 4],
        S_VEC => b,
        c => [b[c as usize]; 4],
    };

    match op {
        O_ADD => put(ctx, fd, add(a, t), mask),
        O_SUB => put(ctx, fd, sub(a, t), mask),
        O_MUL => put(ctx, fd, mul(a, t), mask),
        O_MAX => put(ctx, fd, vmax(a, t), mask),
        O_MINI => put(ctx, fd, vmin(a, t), mask),
        O_MADD => put(ctx, fd, add(acc, mul(a, t)), mask),
        O_MSUB => put(ctx, fd, sub(acc, mul(a, t)), mask),

        O_ADDA => put_acc(ctx, add(a, t), mask),
        O_SUBA => put_acc(ctx, sub(a, t), mask),
        O_MULA => put_acc(ctx, mul(a, t), mask),
        O_MADDA => put_acc(ctx, add(acc, mul(a, t)), mask),
        O_MSUBA => put_acc(ctx, sub(acc, mul(a, t)), mask),

        O_VOPMULA => {
            let p = cross_terms(a, b);
            for i in 0..3 {
                if m(mask, i) {
                    ctx.acc[i] = p[i];
                }
            }
        }
        O_VOPMSUB => put(ctx, fd, sub(acc, cross_terms(a, b)), mask),

        O_MOVE => put(ctx, ft, a, mask),
        O_MR32 => put(ctx, ft, [a[1], a[2], a[3], a[0]], mask),
        O_ABS => put(ctx, ft, [a[0].abs(), a[1].abs(), a[2].abs(), a[3].abs()], mask),

        O_ITOF => {
            let div = SCALES[sel as usize];
            let r = a.map(|x| crate::ps2_from_double(x.to_bits() as i32 as f64 / div));
            put(ctx, ft, r, mask);
        }
        O_FTOI => {
            let scale = SCALES[sel as usize];
            let r = a.map(|x| {
                let v = (crate::ps2_to_double(x) * scale).clamp(i32::MIN as f64, i32::MAX as f64);
                f32::from_bits(v as i32 as u32)
            });
            put(ctx, ft, r, mask);
        }

        O_VMTIR => {
            let c = ((word >> 21) & 3) as usize;
            set_vi(ctx, ft, (a[c].to_bits() & 0xffff) as u16);
        }
        O_VMFIR => {
            let bits = ctx.vi[fs & 15] as i16 as i32 as u32;
            put(ctx, ft, [f32::from_bits(bits); 4], mask);
        }

        O_VDIV => {
            let l = ((word >> 21) & 3) as usize;
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_fdiv(a[l], b[r]);
        }
        O_VSQRT => {
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_fsqrt(b[r]);
        }
        O_VRSQRT => {
            let l = ((word >> 21) & 3) as usize;
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_frsqrt(a[l], b[r]);
        }

        O_VCLIPW => {
            let wb = b[3].to_bits();
            let limit: i32 = if wb & 0x7f80_0000 != 0 {
                (wb & 0x7fff_ffff) as i32
            } else {
                0x007f_ffff
            };
            let mut flags = 0u32;
            for i in 0..3 {
                if clip_exceeds(a[i], false, limit) {
                    flags |= 1 << (2 * i);
                }
                if clip_exceeds(a[i], true, limit) {
                    flags |= 2 << (2 * i);
                }
            }
            ctx.vu_clip = ((ctx.vu_clip << 6) | flags) & 0x00ff_ffff;
        }

        O_VIADD => {
            let v = ctx.vi[fs & 15].wrapping_add(ctx.vi[ft & 15]);
            set_vi(ctx, fd, v);
        }
        O_VISUB => {
            let v = ctx.vi[fs & 15].wrapping_sub(ctx.vi[ft & 15]);
            set_vi(ctx, fd, v);
        }
        O_VIADDI => {
            let imm = ((word >> 6) & 0x1f) as u16;
            let imm = if imm & 0x10 != 0 { imm | 0xffe0 } else { imm };
            let v = ctx.vi[fs & 15].wrapping_add(imm);
            set_vi(ctx, ft, v);
        }
        O_VIAND => {
            let v = ctx.vi[fs & 15] & ctx.vi[ft & 15];
            set_vi(ctx, fd, v);
        }
        O_VIOR => {
            let v = ctx.vi[fs & 15] | ctx.vi[ft & 15];
            set_vi(ctx, fd, v);
        }

        O_VRINIT => {
            let c = ((word >> 21) & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | (a[c].to_bits() & 0x007f_ffff);
        }
        O_VRXOR => {
            let c = ((word >> 21) & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | ((ctx.vu_r ^ a[c].to_bits()) & 0x007f_ffff);
        }
        O_VRNEXT => {
            let r = ctx.vu_r;
            let x = (r >> 4) & 1;
            let y = (r >> 22) & 1;
            ctx.vu_r = (((r << 1) ^ x ^ y) & 0x007f_ffff) | 0x3f80_0000;
            put(ctx, ft, [f32::from_bits(ctx.vu_r); 4], mask);
        }
        O_VRGET => put(ctx, ft, [f32::from_bits(ctx.vu_r); 4], mask),

        // O_NONE never arrives here (executed by exec_text).
        _ => exec_text(ctx, word),
    }
}

/// Scale factors of the VITOF/VFTOI conversions (`fixed_scale` of the text path).
static SCALES: [f64; 4] = [1.0, 16.0, 4096.0, 32768.0];
/// The same and their inverses in f32 (powers of 2, hence exact) for the SIMD path.

// ---------------------------------------------------------------------------
// SPECIALISED NATIVE path, emitted inline by ps2-emit.
//
// Role: execute a VU0 macro instruction (COP2) WITHOUT decoding at run time.
// Inputs: the destination mask (bits 21..24 of the COP2 word) is a const generic
//   parameter `DEST`; the registers fd/fs/ft are immediate arguments
//   (respectively the sa/rd/rt fields of the word). The operation and the second-operand selector
//   are also const generics, fixed by the emitted method
//   (`vu_vadd`, `vu_vmulq`, ...).
// Outputs: VU0 state (`vf`, `vi`, `acc`, `q`, `vu_i`, `vu_r`, `vu_clip`) identical
//   bit for bit to that of `vu_macro` / `exec` / `exec_text`.
// Origin: same tables as `decode_special1`/`decode_special2` above
//   and as `r5900::vu_special1`/`vu_special2` (COP2 opcodes `0x12xxxxxx`); same
//   `ps2_f*` primitives as the interpreter (`vu_translation_helpers.cpp`).
//
// Switch: `ps2-emit` reads `FFX_VU0_NATIVE` (default 1); at 0 it re-emits
//   the generic call `ctx.vu_macro(word)`. The body of the methods below does not
//   depend on any environment variable: once emitted, they always run.
//   The identity is proven by the test `native_equivalent_interpreter`.
// ---------------------------------------------------------------------------

/// Old path: full decoding (`r5900::decode_at`) then string comparison on the
/// mnemonic. Kept as a fallback (uncovered instructions)
/// and as the reference of the differential test of `exec`.
#[inline(never)]
pub fn exec_text(ctx: &mut Ctx, word: u32) {
    let insn = decode_at(word, 0);
    // `fd`: vector destination (special1) or vid (integer). The
    // special2 instructions have no fd: their sa field serves as an index.
    let fd = insn.sa as usize;
    let fs = insn.rd as usize;
    let ft = insn.rt as usize;
    let mask = dest_mask(word);
    let mnemonic = insn.mnemonic;

    let a = read(ctx, fs);
    let b = read(ctx, ft);
    let acc = ctx.acc;
    let (op, t) = resolve(mnemonic, b, ctx.q, ctx.vu_i);

    match op {
        // Operations vectorielles vers fd.
        "vadd" => put(ctx, fd, add(a, t), mask),
        "vsub" => put(ctx, fd, sub(a, t), mask),
        "vmul" => put(ctx, fd, mul(a, t), mask),
        "vmax" => put(ctx, fd, vmax(a, t), mask),
        "vmini" => put(ctx, fd, vmin(a, t), mask),
        // fd = ACC +/- fs*ft; the accumulator is NOT modified.
        "vmadd" => put(ctx, fd, add(acc, mul(a, t)), mask),
        "vmsub" => put(ctx, fd, sub(acc, mul(a, t)), mask),

        // Accumulator forms: ACC is the destination (masked).
        "vadda" => put_acc(ctx, add(a, t), mask),
        "vsuba" => put_acc(ctx, sub(a, t), mask),
        "vmula" => put_acc(ctx, mul(a, t), mask),
        "vmadda" => put_acc(ctx, add(acc, mul(a, t)), mask),
        "vmsuba" => put_acc(ctx, sub(acc, mul(a, t)), mask),

        // Vector product: only x, y, z are computed; ACC.w is
        // kept (VOPMULA does not produce a w component).
        "vopmula" => {
            let p = cross_terms(a, b);
            for i in 0..3 {
                if m(mask, i) {
                    ctx.acc[i] = p[i];
                }
            }
        }
        "vopmsub" => {
            let p = cross_terms(a, b);
            put(ctx, fd, sub(acc, p), mask);
        }

        "vnop" | "vwaitq" => {}

        // Move and rotations: destination ft.
        "vmove" => put(ctx, ft, a, mask),
        "vmr32" => put(ctx, ft, [a[1], a[2], a[3], a[0]], mask),
        "vabs" => put(ctx, ft, [a[0].abs(), a[1].abs(), a[2].abs(), a[3].abs()], mask),

        // Conversions: 32-bit integer <-> float, divided (ITOF) or
        // multiplied (FTOI) by 2^k. Destination ft.
        "vitof0" | "vitof4" | "vitof12" | "vitof15" => {
            let div = fixed_scale(mnemonic);
            let r = a.map(|x| crate::ps2_from_double(x.to_bits() as i32 as f64 / div));
            put(ctx, ft, r, mask);
        }
        "vftoi0" | "vftoi4" | "vftoi12" | "vftoi15" => {
            let scale = fixed_scale(mnemonic);
            let r = a.map(|x| {
                let v = (crate::ps2_to_double(x) * scale).clamp(i32::MIN as f64, i32::MAX as f64);
                f32::from_bits(v as i32 as u32)
            });
            put(ctx, ft, r, mask);
        }

        // CPU/VU transfers. VMTIR: fsf (bits 21-22) = source component,
        // destination VI[ft]; VMFIR: VI[fs] sign-extended, 32-bit binary
        // pattern in ft.
        "vmtir" => {
            let c = ((word >> 21) & 3) as usize;
            set_vi(ctx, ft, (a[c].to_bits() & 0xffff) as u16);
        }
        "vmfir" => {
            let bits = ctx.vi[fs & 15] as i16 as i32 as u32;
            put(ctx, ft, [f32::from_bits(bits); 4], mask);
        }

        // Division / root: the result goes into Q.
        "vdiv" => {
            let l = ((word >> 21) & 3) as usize;
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_fdiv(a[l], b[r]);
        }
        "vsqrt" => {
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_fsqrt(b[r]);
        }
        "vrsqrt" => {
            let l = ((word >> 21) & 3) as usize;
            let r = ((word >> 23) & 3) as usize;
            ctx.q = crate::ps2_frsqrt(a[l], b[r]);
        }

        // Clipping: compares x, y, z with +/-w (w = w component of ft). The
        // flags are stacked on 6 bits per instruction (x+ bit 0, x- bit
        // 1, y+ bit 2, ...), as the `queueClip` of the VU1 interpreter.
        "vclipw" => {
            let wb = b[3].to_bits();
            let limit: i32 = if wb & 0x7f80_0000 != 0 {
                (wb & 0x7fff_ffff) as i32
            } else {
                0x007f_ffff
            };
            let mut flags = 0u32;
            for i in 0..3 {
                if clip_exceeds(a[i], false, limit) {
                    flags |= 1 << (2 * i);
                }
                if clip_exceeds(a[i], true, limit) {
                    flags |= 2 << (2 * i);
                }
            }
            if *crate::envflag::CLIPPROBE {
                eprintln!(
                    "CLIPPROBE before=0x{:08x} a=[{},{},{}] wbits=0x{:08x} limit=0x{:08x} flags=0x{:02x} after=0x{:08x}",
                    ctx.vu_clip, a[0], a[1], a[2], b[3].to_bits(), limit,
                    flags, ((ctx.vu_clip << 6) | flags) & 0x00ff_ffff
                );
            }
            ctx.vu_clip = ((ctx.vu_clip << 6) | flags) & 0x00ff_ffff;
        }

        // Integer operations (VI0 ignores writes).
        "viadd" => {
            let v = ctx.vi[fs & 15].wrapping_add(ctx.vi[ft & 15]);
            set_vi(ctx, fd, v);
        }
        "visub" => {
            let v = ctx.vi[fs & 15].wrapping_sub(ctx.vi[ft & 15]);
            set_vi(ctx, fd, v);
        }
        "viaddi" => {
            // 5-bit signed immediate in the sa field (bits 6..10).
            let imm = ((word >> 6) & 0x1f) as u16;
            let imm = if imm & 0x10 != 0 { imm | 0xffe0 } else { imm };
            let v = ctx.vi[fs & 15].wrapping_add(imm);
            set_vi(ctx, ft, v);
        }
        "viand" => {
            let v = ctx.vi[fs & 15] & ctx.vi[ft & 15];
            set_vi(ctx, fd, v);
        }
        "vior" => {
            let v = ctx.vi[fs & 15] | ctx.vi[ft & 15];
            set_vi(ctx, fd, v);
        }

        // Pseudo-random generator R (23 mantissa bits below 1.0),
        // same model as the VU1 interpreter (RINIT/RXOR/RNEXT/RGET).
        "vrinit" => {
            let c = ((word >> 21) & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | (a[c].to_bits() & 0x007f_ffff);
        }
        "vrxor" => {
            let c = ((word >> 21) & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | ((ctx.vu_r ^ a[c].to_bits()) & 0x007f_ffff);
        }
        "vrnext" => {
            // VU LFSR: bits 4 and 22.
            let r = ctx.vu_r;
            let x = (r >> 4) & 1;
            let y = (r >> 22) & 1;
            ctx.vu_r = (((r << 1) ^ x ^ y) & 0x007f_ffff) | 0x3f80_0000;
            put(ctx, ft, [f32::from_bits(ctx.vu_r); 4], mask);
        }
        "vrget" => put(ctx, ft, [f32::from_bits(ctx.vu_r); 4], mask),

        // VU0 microprograms are not recompiled: the call
        // is counted so that the harness can report it.
        "vcallms" | "vcallmsr" => ctx.unimplemented(word),

        // Not implemented: VLQI/VSQI/VLQD/VSQD and VILWR/VISWR (VU0 data
        // memory, absent from Ctx). Counted as not implemented.
        _ => ctx.unimplemented(word),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Varied patterns: the « special » values (exponent 255, zero,
    /// pseudo-denormals) are where the two implementations could
    /// diverge.
    const PATTERNS: [u32; 8] = [
        0x0000_0000,
        0x8000_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x7f80_0001,
        0x7fff_ffff,
        0x0000_0001,
        0x40a0_0000,
    ];

    /// Resets the VU0 state modified by an instruction (the 32 MB `ram` is
    /// never touched: no Ctx clone in the loop).
    fn put_back(c: &mut Ctx) {
        for (i, r) in c.vf.iter_mut().enumerate() {
            for k in 0..4 {
                r[k] = f32::from_bits(PATTERNS[(i + 3 * k) % PATTERNS.len()]);
            }
        }
        for (i, v) in c.vi.iter_mut().enumerate() {
            *v = (i as u16).wrapping_mul(0x1234).wrapping_add(0x0100);
        }
        c.acc = [1.5, -2.25, f32::from_bits(0x7f80_0005), 0.5];
        c.q = 0.75;
        c.vu_i = -0.5;
        c.vu_r = 0x3f84_5678;
        c.vu_clip = 0x0012_3456;
        c.vu_status = 0;
        c.vu_mac = 0;
        c.unimplemented = 0;
        c.last_unimplemented = 0;
    }

    /// Compares byte by byte (the `f32` are compared by `to_bits`: two NaNs
    /// with the same pattern are equal, which is the goal: we test the bit-for-bit
    /// semantics of the VU, not IEEE equality).
    fn same_state(a: &Ctx, b: &Ctx) -> Result<(), String> {
        let bits = |v: [f32; 4]| v.map(f32::to_bits);
        if a.vf.map(bits) != b.vf.map(bits) {
            return Err(format!("vf: {:?} != {:?}", a.vf, b.vf));
        }
        if a.vi != b.vi {
            return Err(format!("vi: {:?} != {:?}", a.vi, b.vi));
        }
        if bits(a.acc) != bits(b.acc) {
            return Err(format!("acc: {:?} != {:?}", a.acc, b.acc));
        }
        if a.q.to_bits() != b.q.to_bits() {
            return Err(format!("q: {} != {}", a.q, b.q));
        }
        if a.vu_i.to_bits() != b.vu_i.to_bits() {
            return Err(format!("vu_i: {}", a.vu_i));
        }
        if a.vu_r != b.vu_r {
            return Err(format!("vu_r: {:08x} != {:08x}", a.vu_r, b.vu_r));
        }
        if a.vu_clip != b.vu_clip {
            return Err(format!("vu_clip: {:08x} != {:08x}", a.vu_clip, b.vu_clip));
        }
        if a.vu_mac != b.vu_mac || a.vu_status != b.vu_status {
            return Err("flags".to_string());
        }
        if a.unimplemented != b.unimplemented {
            return Err(format!(
                "unimplemented: {} != {}",
                a.unimplemented, b.unimplemented
            ));
        }
        Ok(())
    }

    /// `exec` (integer decoding) <-> `exec_text` (strings) equivalence on
    /// all producible encodings, identical initial state.
    #[test]
    fn decode_fast_equivalent() {
        let mut fast = Ctx::new();
        let mut text_value = Ctx::new();
        let opcodes = [0x12u32, 0x00, 0x4a];
        let mut rss: Vec<u32> = vec![0x00, 0x01, 0x02, 0x05, 0x06, 0x08, 0x0c, 0x0f];
        rss.extend(0x10..=0x1f);
        let mut n = 0u64;
        for &opcode in &opcodes {
            for &rs in &rss {
                for funct in 0..0x40u32 {
                    for &sa in &[0u32, 1, 3, 7, 15, 16, 31] {
                        for &fs in &[0u32, 1, 2, 17, 31] {
                            for &ft in &[0u32, 1, 3, 5, 31] {
                                let word = (opcode << 26)
                                    | (rs << 21)
                                    | (ft << 16)
                                    | (fs << 11)
                                    | (sa << 6)
                                    | funct;
                                put_back(&mut fast);
                                put_back(&mut text_value);
                                exec(&mut fast, word);
                                exec_text(&mut text_value, word);
                                if let Err(e) = same_state(&fast, &text_value) {
                                    panic!("divergence word=0x{word:08x} : {e}");
                                }
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(n > 500_000, "coverage too low: {n}");
    }

    /// The most frequent words of the recompiled code are indeed covered by the
    /// integer path (no text fallback).
    #[test]
    fn game_words_covered() {
        for w in [
            0x4a00_02ffu32,
            0x4bff_e8be,
            0x4bff_e0bd,
            0x4bff_d9bc,
            0x4bff_f68b,
            0x4b02_113c,
            0x4a00_143f,
        ] {
            let code = if (w & 0x3f) >= 0x3c {
                decode_special2(((w >> 6) & 0x1f) * 4 + (w & 3))
            } else {
                decode_special1(w & 0x3f)
            };
            assert_ne!(code, O_NONE, "word 0x{w:08x} not covered");
        }
    }

    /// SIMD operations against their scalar definition, component by component: exponent edges and arbitrary bits.
    #[test]
    fn simd_equal_scalar() {
        let mut s = 0x9e37_79b9_7f4a_7c15u64;
        let mut pull = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let r = (s >> 16) as u32;
            match s & 7 {
                0 => PATTERNS[(r & 7) as usize],
                1 => r & 0x807f_ffff,                                          // zeros and denormals
                2 => r | 0x7f80_0000,                                          // exponent 255
                3 => (r & 0x807f_ffff) | ((0x8c + ((r >> 23) & 0x1f)) << 23),  // around 2^31 depending on the scale
                4 => (r & 0x807f_ffff) | ((1 + ((r >> 23) & 1) * 0xfd) << 23), // exponents 1 and 254
                _ => r,
            }
        };
        let bits = |v: [f32; 4]| v.map(f32::to_bits);
        for _ in 0..300_000 {
            let a: [f32; 4] = std::array::from_fn(|_| f32::from_bits(pull()));
            let b: [f32; 4] = std::array::from_fn(|_| f32::from_bits(pull()));
            let (x, y) = (V::de(a), V::de(b));
            let per = |f: fn(f32, f32) -> f32| -> [f32; 4] { std::array::from_fn(|i| f(a[i], b[i])) };
            assert_eq!(V::special_value::<0xf>(x, y, x), special(&a) | special(&b), "{:x?} {:x?}", bits(a), bits(b));
            assert_eq!(V::special_value::<0x8>(x, x, x), special(&[a[0]; 4]));
            assert_eq!(V::special_value::<0x4>(x, x, x), special(&[a[1]; 4]));
            assert_eq!(V::special_value::<0x2>(x, x, x), special(&[a[2]; 4]));
            assert_eq!(V::special_value::<0x1>(x, x, x), special(&[a[3]; 4]));
            assert_eq!(bits(add(a, b)), bits(per(crate::ps2_fadd)));
            assert_eq!(bits(sub(a, b)), bits(per(crate::ps2_fsub)));
            assert_eq!(bits(mul(a, b)), bits(per(crate::ps2_fmul)));
            assert_eq!(bits(x.max(y).tab()), bits(vmax(a, b)));
            assert_eq!(bits(x.min(y).tab()), bits(vmin(a, b)));
            for k in 0..4 {
                let integer = a.map(|v| crate::ps2_from_double(v.to_bits() as i32 as f64 / SCALES[k]));
                assert_eq!(bits(x.itof(INVERSES_F32[k]).tab()), bits(integer), "itof {k} {:x?}", bits(a));
                let fixed = a.map(|v| {
                    let v = (crate::ps2_to_double(v) * SCALES[k]).clamp(i32::MIN as f64, i32::MAX as f64);
                    f32::from_bits(v as i32 as u32)
                });
                assert_eq!(bits(x.ftoi(SCALES_F32[k]).tab()), bits(fixed), "ftoi {k} {:x?}", bits(a));
            }
        }
    }

    /// RELATIVE micro-bench (dev profile, not representative of release speed).
    /// Compares the cost of `vu_macro` (decoding at each call) with that of the
    /// specialised native method, on the most frequent `vadd` word.
    /// Run with: `cargo test -p ps2-rt --lib microbench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn microbench_native_vs_interpreter() {
        use std::hint::black_box;
        use std::time::Instant;
        let mut c = Ctx::new();
        let word_value = (0x12u32 << 26) | (0x1fu32 << 21) | (2u32 << 16) | (1u32 << 11)
            | (3u32 << 6) | 0x28;
        let n = 2_000_000u32;
        for _ in 0..10_000 {
            Ctx::vu_macro(&mut c, word_value);
        }
        let t0 = Instant::now();
        for _ in 0..n {
            Ctx::vu_macro(&mut c, word_value);
        }
        let interp = t0.elapsed();
        for _ in 0..10_000 {
            c.vu_vadd::<0xf>(3, 1, 2);
        }
        let t1 = Instant::now();
        for _ in 0..n {
            c.vu_vadd::<0xf>(3, 1, 2);
        }
        let native = t1.elapsed();
        black_box(c.vf[3][0]);
        eprintln!(
            "VU0-NATIVE-MICROBENCH n={n} interpreter={:.1}ns/op native={:.1}ns/op ratio={:.2}",
            interp.as_secs_f64() * 1e9 / n as f64,
            native.as_secs_f64() * 1e9 / n as f64,
            interp.as_secs_f64() / native.as_secs_f64().max(1e-9),
        );
    }

    /// Pseudo-random but reproducible VU0 state: mix of extreme patterns
    /// (pseudo-denormals, `0x7fff_ffff`, signed zeros) and arbitrary bits.
    /// The two compared Ctx receive exactly the same bits.
    fn random_state(c: &mut Ctx, seed_value: u64) {
        let mut s = seed_value ^ 0x9e37_79b9_7f4a_7c15;
        let mut pull = || {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (s >> 32) as u32
        };
        for (i, r) in c.vf.iter_mut().enumerate() {
            for k in 0..4 {
                let bits = if (i + 2 * k + seed_value as usize) % 3 == 0 {
                    PATTERNS[(i * 4 + k + seed_value as usize) % PATTERNS.len()]
                } else {
                    pull()
                };
                r[k] = f32::from_bits(bits);
            }
        }
        for v in c.vi.iter_mut() {
            *v = pull() as u16;
        }
        for x in c.acc.iter_mut() {
            *x = f32::from_bits(pull());
        }
        c.q = f32::from_bits(pull());
        c.vu_i = f32::from_bits(pull());
        c.vu_r = 0x3f80_0000 | (pull() & 0x007f_ffff);
        c.vu_clip = pull() & 0x00ff_ffff;
        c.vu_status = pull();
        c.vu_mac = pull();
        c.unimplemented = 0;
        c.last_unimplemented = 0;
    }

    /// Applies the native method with a `dest` mask known only at
    /// run time: we spell out the 16 values to satisfy the const generic.
    fn native_dest(
        ctx: &mut Ctx,
        mnemonic: &str,
        dest: u32,
        fd: usize,
        fs: usize,
        ft: usize,
    ) {
        match dest {
            0x0 => native_per_mnemonic::<0>(ctx, mnemonic, fd, fs, ft),
            0x1 => native_per_mnemonic::<1>(ctx, mnemonic, fd, fs, ft),
            0x2 => native_per_mnemonic::<2>(ctx, mnemonic, fd, fs, ft),
            0x3 => native_per_mnemonic::<3>(ctx, mnemonic, fd, fs, ft),
            0x4 => native_per_mnemonic::<4>(ctx, mnemonic, fd, fs, ft),
            0x5 => native_per_mnemonic::<5>(ctx, mnemonic, fd, fs, ft),
            0x6 => native_per_mnemonic::<6>(ctx, mnemonic, fd, fs, ft),
            0x7 => native_per_mnemonic::<7>(ctx, mnemonic, fd, fs, ft),
            0x8 => native_per_mnemonic::<8>(ctx, mnemonic, fd, fs, ft),
            0x9 => native_per_mnemonic::<9>(ctx, mnemonic, fd, fs, ft),
            0xa => native_per_mnemonic::<10>(ctx, mnemonic, fd, fs, ft),
            0xb => native_per_mnemonic::<11>(ctx, mnemonic, fd, fs, ft),
            0xc => native_per_mnemonic::<12>(ctx, mnemonic, fd, fs, ft),
            0xd => native_per_mnemonic::<13>(ctx, mnemonic, fd, fs, ft),
            0xe => native_per_mnemonic::<14>(ctx, mnemonic, fd, fs, ft),
            0xf => native_per_mnemonic::<15>(ctx, mnemonic, fd, fs, ft),
            _ => unreachable!("VU0 mask on 4 bits"),
        }
    }

    /// BIT-FOR-BIT identity: `Ctx::vu_macro` (interpreter, decoding at each
    /// call) against each specialised native method, for ALL the covered
    /// opcodes, ALL the destination masks (16) and varied registers.
    /// The test runs in dev profile (tests are never run in release).
    #[test]
    fn native_equivalent_interpreter() {
        let mut interp = Ctx::new();
        let mut native = Ctx::new();
        let registers: [u32; 6] = [0, 1, 3, 17, 20, 31];
        let masks: [u32; 16] = [
            0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7,
            0x8, 0x9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf,
        ];
        let mut n = 0u64;
        let mut covered = 0u64;

        for funct in 0..0x40u32 {
            for sa in registers {
                // SPECIAL2: the extended index is (sa << 2) | (funct & 3).
                let idx = (sa << 2) | (funct & 3);
                let code = if funct >= 0x3c {
                    decode_special2(idx)
                } else {
                    decode_special1(funct)
                };
                if code == O_NONE {
                    continue; // vu_macro fallback: outside the scope of this test.
                }
                covered += 1;
                let mnemonic = decode_at(
                    (0x12u32 << 26) | (0x10u32 << 21) | (sa << 6) | funct,
                    0,
                )
                .mnemonic;
                assert!(
                    !mnemonic.is_empty(),
                    "funct=0x{funct:02x} sa={sa}: no mnemonic"
                );

                for &dest in &masks {
                    for &fs in &registers {
                        for &ft in &registers {
                            // rs = 0x10 | dest: bit 0x10 forces the COP2 macro format.
                            let word = (0x12u32 << 26)
                                | ((0x10 | dest) << 21)
                                | (ft << 16)
                                | (fs << 11)
                                | (sa << 6)
                                | funct;
                            let seed_value = 0x1234_5678u64
                                .wrapping_add(n.wrapping_mul(0x9e37_79b9))
                                .wrapping_add((dest as u64) << 17);
                            random_state(&mut interp, seed_value);
                            random_state(&mut native, seed_value);

                            Ctx::vu_macro(&mut interp, word);
                            native_dest(
                                &mut native,
                                mnemonic,
                                dest,
                                sa as usize,
                                fs as usize,
                                ft as usize,
                            );
                            if let Err(e) = same_state(&interp, &native) {
                                panic!(
                                    "divergence word=0x{word:08x} {mnemonic} dest=0x{dest:x} : {e}"
                                );
                            }
                            n += 1;
                        }
                    }
                }
            }
        }
        eprintln!(
            "VU0-NATIVE-COVERAGE covered={covered} comparisons={n} (masks=16, random states)"
        );
        assert!(covered > 100, "too few opcodes covered: {covered}");
        assert!(n > 100_000, "coverage too low: {n}");
    }
}
