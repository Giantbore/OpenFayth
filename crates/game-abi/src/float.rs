//! EE / VU0 floating-point primitives.

/// Largest float representable on the EE (exponent 255 = 2^128, not
/// the IEEE infinity).
pub const PS2_FLOAT_MAX: u32 = 0x7fff_ffff;
pub const PS2_FLOAT_EXP: u32 = 0x7f80_0000;
pub const PS2_FLOAT_SIGN: u32 = 0x8000_0000;

/// True if the value cannot be handled by a host `f32`: exponent
/// 255, or exponent 0 with a non-zero mantissa.
#[inline(always)]
pub fn fspecial(x: f32) -> bool {
    let t = x.to_bits() & 0x7fff_ffff;
    t != 0 && t.wrapping_sub(0x0080_0000) >= 0x7f00_0000
}

/// True if the exponent is between 1 and 254. Simpler than `!fspecial`: +1 on the exponent brings 0 and 255 to 1 and 0,
/// a single mask rejects them. Also refuses zero, which `ps2_f*_reste` handles.
#[inline(always)]
pub fn ordinary(x: f32) -> bool {
    x.to_bits().wrapping_add(0x0080_0000) & 0x7f00_0000 != 0
}

/// Converts a PS2 pattern to `f64` by interpreting exponent 255 as
/// exponent 128 (the PS2 has neither infinity nor NaN).
pub fn ps2_to_double(x: f32) -> f64 {
    let b = x.to_bits();
    let exp = b & PS2_FLOAT_EXP;
    if exp == 0 {
        // PS2 zero, including the pseudo-denormals.
        f64::from_bits((b & PS2_FLOAT_SIGN) as u64)
    } else if exp == PS2_FLOAT_EXP {
        f64::from(f32::from_bits(b.wrapping_sub(0x0080_0000))) * 2.0
    } else {
        x as f64
    }
}

/// Converts a host `f64` to the PS2 format, with saturation.
pub fn ps2_from_double(d: f64) -> f32 {
    let magnitude = d.abs();
    let sign = if d.is_sign_negative() { PS2_FLOAT_SIGN } else { 0 };
    if magnitude >= f64::from_bits(0x4800_0000_0000_0000) {
        // 2^129
        f32::from_bits(sign | PS2_FLOAT_MAX)
    } else if magnitude < f64::from_bits(0x3810_0000_0000_0000) {
        // 2^-126: anything smaller becomes zero on the EE.
        f32::from_bits(sign)
    } else if magnitude >= f64::from_bits(0x47f0_0000_0000_0000) {
        // 2^128: go through a lower exponent then set it back to 255.
        let b = (d * 0.5) as f32;
        if b.to_bits() & PS2_FLOAT_EXP == PS2_FLOAT_EXP {
            f32::from_bits(sign | PS2_FLOAT_MAX)
        } else {
            f32::from_bits(b.to_bits().wrapping_add(0x0080_0000))
        }
    } else {
        d as f32
    }
}

// ---------------------------------------------------------------------------
// EE / VU0 floating-point operations.
//
// Scale format: the top is then INLINE, with the single `special` test
// on the hot path; the `f64` computation (exponent 255, denormals) goes into a
// `#[cold]` function. The operations are called millions of times per
// frame from the recompiled code (one function call per `add.s`, measured:
// 6.5 % + 4.6 % of the main thread in non-inlined `ps2_fmul`/`ps2_fadd`).
// ---------------------------------------------------------------------------

#[inline]
pub fn ps2_fadd(a: f32, b: f32) -> f32 {
    let r = a + b;
    if ordinary(a) && ordinary(b) && ordinary(r) {
        return r;
    }
    ps2_fadd_rest(a, b)
}

/// A zero, a denormal or exponent 255: exact test (a zero stays with the host computation).
#[inline(never)]
fn ps2_fadd_rest(a: f32, b: f32) -> f32 {
    let r = a + b;
    if !(fspecial(a) | fspecial(b) | fspecial(r)) {
        return r;
    }
    ps2_fadd_slow(a, b)
}

#[cold]
#[inline(never)]
fn ps2_fadd_slow(a: f32, b: f32) -> f32 {
    ps2_from_double(ps2_to_double(a) + ps2_to_double(b))
}

#[inline]
pub fn ps2_fsub(a: f32, b: f32) -> f32 {
    let r = a - b;
    if ordinary(a) && ordinary(b) && ordinary(r) {
        return r;
    }
    ps2_fsub_rest(a, b)
}

/// A zero, a denormal or exponent 255: exact test (a zero stays with the host computation).
#[inline(never)]
fn ps2_fsub_rest(a: f32, b: f32) -> f32 {
    let r = a - b;
    if !(fspecial(a) | fspecial(b) | fspecial(r)) {
        return r;
    }
    ps2_fsub_slow(a, b)
}

#[cold]
#[inline(never)]
fn ps2_fsub_slow(a: f32, b: f32) -> f32 {
    ps2_from_double(ps2_to_double(a) - ps2_to_double(b))
}

#[inline]
pub fn ps2_fmul(a: f32, b: f32) -> f32 {
    let r = a * b;
    if ordinary(a) && ordinary(b) && ordinary(r) {
        return r;
    }
    ps2_fmul_rest(a, b)
}

/// A zero, a denormal or exponent 255: exact test (a zero stays with the host computation).
#[inline(never)]
fn ps2_fmul_rest(a: f32, b: f32) -> f32 {
    let r = a * b;
    if !(fspecial(a) | fspecial(b) | fspecial(r)) {
        return r;
    }
    ps2_fmul_slow(a, b)
}

#[cold]
#[inline(never)]
fn ps2_fmul_slow(a: f32, b: f32) -> f32 {
    ps2_from_double(ps2_to_double(a) * ps2_to_double(b))
}

pub fn ps2_fdiv(a: f32, b: f32) -> f32 {
    let ua = a.to_bits();
    let ub = b.to_bits();
    if ub & PS2_FLOAT_EXP == 0 {
        return f32::from_bits(((ua ^ ub) & PS2_FLOAT_SIGN) | PS2_FLOAT_MAX);
    }
    let r = a / b;
    if !(fspecial(a) | fspecial(b) | fspecial(r)) {
        return r;
    }
    ps2_fdiv_slow(a, b)
}

#[cold]
#[inline(never)]
fn ps2_fdiv_slow(a: f32, b: f32) -> f32 {
    ps2_from_double(ps2_to_double(a) / ps2_to_double(b))
}

pub fn ps2_fsqrt(a: f32) -> f32 {
    if a.to_bits() & PS2_FLOAT_EXP == 0 {
        return 0.0;
    }
    ps2_from_double(ps2_to_double(a).abs().sqrt())
}

pub fn ps2_frsqrt(a: f32, b: f32) -> f32 {
    if b.to_bits() & PS2_FLOAT_EXP == 0 {
        return f32::from_bits((a.to_bits() & PS2_FLOAT_SIGN) | PS2_FLOAT_MAX);
    }
    let root = ps2_from_double(ps2_to_double(b).abs().sqrt());
    ps2_from_double(ps2_to_double(a) / ps2_to_double(root))
}
