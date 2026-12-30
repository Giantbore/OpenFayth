//! VU0 macro instructions decoded at generation time, inlined in the game code (the interpreter is in ps2-rt).

use crate::Ctx;

const VF0: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// True if a component goes out of range where the host arithmetic differs from the PS2's (same test as
/// `crate::fspecial`, branch-free: the compiler does it once on the four components, SSE or NEON).
#[inline(always)]
pub fn special(v: &[f32; 4]) -> bool {
    let mut s = [0u32; 4];
    for i in 0..4 {
        let t = v[i].to_bits() & 0x7fff_ffff;
        s[i] = ((t != 0) & (t.wrapping_sub(0x0080_0000) >= 0x7f00_0000)) as u32;
    }
    (s[0] | s[1] | s[2] | s[3]) != 0
}

/// 4-float SIMD register (SSE2, the x86-64 baseline). Written by hand: from arrays, the compiler
/// mixed components and vectors (about fifty instructions per `vmul` just for the range test).
#[cfg(target_arch = "x86_64")]
pub mod simd {
    use core::arch::x86_64::*;

    // SAFETY (whole module): SSE2 is always present on x86-64; the pointers come from 16-byte references.
    #[derive(Clone, Copy)]
    pub struct V(__m128);

    /// DEST components (x = bit 3 .. w = bit 0) in the order of `movmskps` (x = bit 0 .. w = bit 3).
    const fn lanes(dest: u8) -> i32 {
        let d = dest as i32;
        ((d >> 3) & 1) | ((d >> 1) & 2) | ((d << 1) & 4) | ((d << 3) & 8)
    }

    impl V {
        #[inline(always)]
        pub fn de(t: [f32; 4]) -> V { V(unsafe { _mm_loadu_ps(t.as_ptr()) }) }
        #[inline(always)]
        pub fn tab(self) -> [f32; 4] {
            let mut t = [0f32; 4];
            unsafe { _mm_storeu_ps(t.as_mut_ptr(), self.0) };
            t
        }
        #[inline(always)]
        pub fn range(self, t: &mut [f32; 4]) { unsafe { _mm_storeu_ps(t.as_mut_ptr(), self.0) } }
        #[inline(always)]
        pub fn de_bytes(o: &[u8; 16]) -> V { V(unsafe { _mm_loadu_ps(o.as_ptr() as *const f32) }) }
        #[inline(always)]
        pub fn range_bytes(self, o: &mut [u8; 16]) { unsafe { _mm_storeu_ps(o.as_mut_ptr() as *mut f32, self.0) } }
        #[inline(always)]
        pub fn all_value(x: f32) -> V { V(unsafe { _mm_set1_ps(x) }) }
        #[inline(always)]
        pub fn plus(self, b: V) -> V { V(unsafe { _mm_add_ps(self.0, b.0) }) }
        #[inline(always)]
        pub fn less(self, b: V) -> V { V(unsafe { _mm_sub_ps(self.0, b.0) }) }
        #[inline(always)]
        pub fn times(self, b: V) -> V { V(unsafe { _mm_mul_ps(self.0, b.0) }) }
        /// `a > b ? a : b` (exact definition of `maxps`, NaN and signed zeros included).
        #[inline(always)]
        pub fn max(self, b: V) -> V { V(unsafe { _mm_max_ps(self.0, b.0) }) }
        /// `a < b ? a : b`.
        #[inline(always)]
        pub fn min(self, b: V) -> V { V(unsafe { _mm_min_ps(self.0, b.0) }) }

        /// Mask of the out-of-range components: `crate::fspecial`. SSE2 only compares on sign: everything is shifted by 2^31.
        #[inline(always)]
        fn outside_value(self) -> __m128i {
            unsafe {
                let t = _mm_and_si128(_mm_castps_si128(self.0), _mm_set1_epi32(0x7fff_ffff));
                let far = _mm_cmpgt_epi32(_mm_add_epi32(t, _mm_set1_epi32(0x7f80_0000)), _mm_set1_epi32(0xfeff_ffff_u32 as i32));
                _mm_andnot_si128(_mm_cmpeq_epi32(t, _mm_setzero_si128()), far)
            }
        }
        /// True if a WRITTEN component (DEST) of `a`, `b` or `r` is out of range.
        #[inline(always)]
        pub fn special_value<const DEST: u8>(a: V, b: V, r: V) -> bool {
            unsafe {
                let m = _mm_or_si128(_mm_or_si128(a.outside_value(), b.outside_value()), r.outside_value());
                _mm_movemask_ps(_mm_castsi128_ps(m)) & lanes(DEST) != 0
            }
        }
        /// DEST components taken from `new_value` (new), the others from `old_data` (old).
        #[inline(always)]
        pub fn blend_value<const DEST: u8>(old_data: V, new_value: V) -> V {
            unsafe {
                let d = DEST as i32;
                let m = _mm_castsi128_ps(_mm_set_epi32(-(d & 1), -((d >> 1) & 1), -((d >> 2) & 1), -((d >> 3) & 1)));
                V(_mm_or_ps(_mm_and_ps(m, new_value.0), _mm_andnot_ps(m, old_data.0)))
            }
        }
        /// Integer -> float, times `inverse` (power of 2: exact product, one rounding as with the f64 route).
        #[inline(always)]
        pub fn itof(self, inverse: f32) -> V {
            V(unsafe { _mm_mul_ps(_mm_cvtepi32_ps(_mm_castps_si128(self.0)), _mm_set1_ps(inverse)) })
        }
        /// Float times `scale_value` (scale) -> integer truncated and saturated. `cvttps` returns 0x80000000 out of range: fine only for
        /// negatives, to invert for positives (exponent 255 included, recognised by « not below 2^31 »).
        #[inline(always)]
        pub fn ftoi(self, scale_value: f32) -> V {
            unsafe {
                let f = _mm_mul_ps(self.0, _mm_set1_ps(scale_value));
                let negative_value = _mm_srai_epi32::<31>(_mm_castps_si128(self.0));
                let grand = _mm_castps_si128(_mm_cmpnlt_ps(f, _mm_set1_ps(2_147_483_648.0)));
                V(_mm_castsi128_ps(_mm_xor_si128(_mm_cvttps_epi32(f), _mm_andnot_si128(negative_value, grand))))
            }
        }
    }
}

/// 4-float SIMD register (NEON, the AArch64 baseline): same operations as the SSE2 version.
#[cfg(target_arch = "aarch64")]
pub mod simd {
    use core::arch::aarch64::*;

    // SAFETY (whole module): NEON is always present on AArch64; the pointers come from 16-byte references.
    #[derive(Clone, Copy)]
    pub struct V(float32x4_t);

    #[inline(always)]
    fn mask_value<const DEST: u8>() -> uint32x4_t {
        let v = |bit: u8| if DEST & bit != 0 { u32::MAX } else { 0 };
        let t = [v(8), v(4), v(2), v(1)];
        unsafe { vld1q_u32(t.as_ptr()) }
    }

    impl V {
        #[inline(always)]
        pub fn de(t: [f32; 4]) -> V { V(unsafe { vld1q_f32(t.as_ptr()) }) }
        #[inline(always)]
        pub fn tab(self) -> [f32; 4] {
            let mut t = [0f32; 4];
            unsafe { vst1q_f32(t.as_mut_ptr(), self.0) };
            t
        }
        #[inline(always)]
        pub fn range(self, t: &mut [f32; 4]) { unsafe { vst1q_f32(t.as_mut_ptr(), self.0) } }
        #[inline(always)]
        pub fn de_bytes(o: &[u8; 16]) -> V { V(unsafe { vreinterpretq_f32_u8(vld1q_u8(o.as_ptr())) }) }
        #[inline(always)]
        pub fn range_bytes(self, o: &mut [u8; 16]) { unsafe { vst1q_u8(o.as_mut_ptr(), vreinterpretq_u8_f32(self.0)) } }
        #[inline(always)]
        pub fn all_value(x: f32) -> V { V(unsafe { vdupq_n_f32(x) }) }
        #[inline(always)]
        pub fn plus(self, b: V) -> V { V(unsafe { vaddq_f32(self.0, b.0) }) }
        #[inline(always)]
        pub fn less(self, b: V) -> V { V(unsafe { vsubq_f32(self.0, b.0) }) }
        #[inline(always)]
        pub fn times(self, b: V) -> V { V(unsafe { vmulq_f32(self.0, b.0) }) }
        /// `a > b ? a : b` (and not `fmax`, which treats NaN and signed zeros differently).
        #[inline(always)]
        pub fn max(self, b: V) -> V { V(unsafe { vbslq_f32(vcgtq_f32(self.0, b.0), self.0, b.0) }) }
        /// `a < b ? a : b`.
        #[inline(always)]
        pub fn min(self, b: V) -> V { V(unsafe { vbslq_f32(vcltq_f32(self.0, b.0), self.0, b.0) }) }

        /// Mask of the out-of-range components: `crate::fspecial`.
        #[inline(always)]
        fn outside_value(self) -> uint32x4_t {
            unsafe {
                let t = vandq_u32(vreinterpretq_u32_f32(self.0), vdupq_n_u32(0x7fff_ffff));
                let far = vcgeq_u32(vsubq_u32(t, vdupq_n_u32(0x0080_0000)), vdupq_n_u32(0x7f00_0000));
                vandq_u32(far, vtstq_u32(t, t))
            }
        }
        /// True if a WRITTEN component (DEST) of `a`, `b` or `r` is out of range.
        #[inline(always)]
        pub fn special_value<const DEST: u8>(a: V, b: V, r: V) -> bool {
            unsafe {
                let m = vorrq_u32(vorrq_u32(a.outside_value(), b.outside_value()), r.outside_value());
                vmaxvq_u32(vandq_u32(m, mask_value::<DEST>())) != 0
            }
        }
        /// DEST components taken from `new_value` (new), the others from `old_data` (old).
        #[inline(always)]
        pub fn blend_value<const DEST: u8>(old_data: V, new_value: V) -> V {
            V(unsafe { vbslq_f32(mask_value::<DEST>(), new_value.0, old_data.0) })
        }
        /// Integer -> float, times `inverse` (power of 2: exact product, one rounding).
        #[inline(always)]
        pub fn itof(self, inverse: f32) -> V {
            V(unsafe { vmulq_f32(vcvtq_f32_s32(vreinterpretq_s32_f32(self.0)), vdupq_n_f32(inverse)) })
        }
        /// Float times `scale_value` -> integer truncated and saturated (`fcvtzs`). The host's NaN patterns (exponent 255, very
        /// large on PS2) first become infinities, which `fcvtzs` saturates; a NaN would give 0.
        #[inline(always)]
        pub fn ftoi(self, scale_value: f32) -> V {
            unsafe {
                let x = vreinterpretq_u32_f32(self.0);
                let max = vcgtq_u32(vandq_u32(x, vdupq_n_u32(0x7fff_ffff)), vdupq_n_u32(0x7f80_0000));
                let x = vbicq_u32(x, vandq_u32(max, vdupq_n_u32(0x007f_ffff)));
                let f = vmulq_f32(vreinterpretq_f32_u32(x), vdupq_n_f32(scale_value));
                V(vreinterpretq_f32_s32(vcvtq_s32_f32(f)))
            }
        }
    }
}

use simd::V;

/// `$name_value`: operation on arrays; `$native`: the same on SIMD registers, where only the written components (DEST)
/// can take the slow path (the others are discarded: any `w` now costs nothing).
macro_rules! operation_vector {
    ($name_value:ident, $native:ident, $slow:ident, $simd:ident, $scalar:path) => {
        #[inline(always)]
        pub fn $name_value(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
            $native::<0xf>(V::de(a), V::de(b)).tab()
        }
        #[inline(always)]
        pub fn $native<const DEST: u8>(a: V, b: V) -> V {
            let r = a.$simd(b);
            if V::special_value::<DEST>(a, b, r) {
                return $slow(a, b);
            }
            r
        }
        #[cold]
        #[inline(never)]
        fn $slow(a: V, b: V) -> V {
            let (a, b) = (a.tab(), b.tab());
            V::de([$scalar(a[0], b[0]), $scalar(a[1], b[1]), $scalar(a[2], b[2]), $scalar(a[3], b[3])])
        }
    };
}
operation_vector!(add, add_native, add_slow, plus, crate::float::ps2_fadd);
operation_vector!(sub, sub_native, sub_slow, less, crate::float::ps2_fsub);
operation_vector!(mul, mul_native, mul_slow, times, crate::float::ps2_fmul);

/// Partial cross product of VOPMULA/VOPMSUB:
/// `[fs.y*ft.z, fs.z*ft.x, fs.x*ft.y, fs.w*ft.w]`.
#[inline]
pub fn cross_terms(fs: [f32; 4], ft: [f32; 4]) -> [f32; 4] {
    [
        crate::float::ps2_fmul(fs[1], ft[2]),
        crate::float::ps2_fmul(fs[2], ft[0]),
        crate::float::ps2_fmul(fs[0], ft[1]),
        crate::float::ps2_fmul(fs[3], ft[3]),
    ]
}

/// Operands of VOPMULA/VOPMSUB arranged for a single product: `(fs.yzxw, ft.zxyw)`, components of `cross_terms`.
#[inline(always)]
pub fn cross(fs: V, ft: V) -> (V, V) {
    let (a, b) = (fs.tab(), ft.tab());
    (V::de([a[1], a[2], a[0], a[3]]), V::de([b[2], b[0], b[1], b[3]]))
}

/// Reads VF, VF0 included.
#[inline]
pub fn read(ctx: &Ctx, i: usize) -> [f32; 4] {
    if i & 31 == 0 {
        VF0
    } else {
        ctx.vf[i & 31]
    }
}

/// Writes an integer register; VI0 is wired to 0.
pub fn set_vi(ctx: &mut Ctx, idx: usize, v: u16) {
    if idx & 15 != 0 {
        ctx.vi[idx & 15] = v;
    }
}

/// Clipping test of one plane (`+v` if `negative` is false, `-v` otherwise),
/// compared in integers as the VU1 interpreter does: the limit is |w|.
#[inline]
pub fn clip_exceeds(v: f32, negative: bool, limit: i32) -> bool {
    let mut bits = v.to_bits();
    if negative {
        bits ^= 0x8000_0000;
    }
    (bits as i32) > limit
}

pub const S_X: u8 = 0; // composante b[x] diffusee
pub const S_Y: u8 = 1;
pub const S_Z: u8 = 2;
pub const S_W: u8 = 3;
pub const S_Q: u8 = 4; // Q diffusee
pub const S_I: u8 = 5; // I diffusee
pub const S_VEC: u8 = 6; // full ft vector

pub const O_NONE: u16 = 0; // not covered -> text path
pub const O_ADD: u16 = 1;
pub const O_SUB: u16 = 2;
pub const O_MADD: u16 = 3;
pub const O_MSUB: u16 = 4;
pub const O_MAX: u16 = 5;
pub const O_MINI: u16 = 6;
pub const O_MUL: u16 = 7;
pub const O_ADDA: u16 = 8;
pub const O_SUBA: u16 = 9;
pub const O_MADDA: u16 = 10;
pub const O_MSUBA: u16 = 11;
pub const O_MULA: u16 = 12;
pub const O_VOPMULA: u16 = 13;
pub const O_VOPMSUB: u16 = 14;
pub const O_NOP: u16 = 15;
pub const O_MOVE: u16 = 16;
pub const O_MR32: u16 = 17;
pub const O_ABS: u16 = 18;
pub const O_ITOF: u16 = 19; // sel = 0/1/2/3 -> /1, /16, /4096, /32768
pub const O_FTOI: u16 = 20;
pub const O_VMTIR: u16 = 21;
pub const O_VMFIR: u16 = 22;
pub const O_VDIV: u16 = 23;
pub const O_VSQRT: u16 = 24;
pub const O_VRSQRT: u16 = 25;
pub const O_VCLIPW: u16 = 26;
pub const O_VIADD: u16 = 27;
pub const O_VISUB: u16 = 28;
pub const O_VIADDI: u16 = 29;
pub const O_VIAND: u16 = 30;
pub const O_VIOR: u16 = 31;
pub const O_VRINIT: u16 = 32;
pub const O_VRXOR: u16 = 33;
pub const O_VRNEXT: u16 = 34;
pub const O_VRGET: u16 = 35;

pub const SCALES_F32: [f32; 4] = [1.0, 16.0, 4096.0, 32768.0];
pub const INVERSES_F32: [f32; 4] = [1.0, 1.0 / 16.0, 1.0 / 4096.0, 1.0 / 32768.0];

/// Writes a vector into `vf[reg]` with a CONSTANT mask. Always a 16-byte write: per-component writes
/// would force the next vector read to wait for them to reach memory.
#[inline(always)]
fn put_native<const DEST: u8>(ctx: &mut Ctx, reg: usize, v: V) {
    if reg & 31 == 0 {
        return; // VF0: writes ignored.
    }
    let dest = &mut ctx.vf[reg & 31];
    V::blend_value::<DEST>(V::de(*dest), v).range(dest);
}

/// Writes a vector into ACC with a CONSTANT mask.
#[inline(always)]
fn put_acc_native<const DEST: u8>(ctx: &mut Ctx, v: V) {
    V::blend_value::<DEST>(V::de(ctx.acc), v).range(&mut ctx.acc);
}

/// Single body of the native path: `apply` with `op`, `sel` and `DEST` constant.
/// The fields extracted from the word at run time (`l`, `r`, `c`, `imm`) are recomputed
/// from `DEST` (which IS the rs field of the word) and from `fd` (which IS the sa field).
#[inline(always)]
fn apply_native<const DEST: u8, const OP: u16, const SEL: u8>(
    ctx: &mut Ctx,
    fd: usize,
    fs: usize,
    ft: usize,
) {
    let a = read(ctx, fs);
    let b = read(ctx, ft);
    let (va, acc) = (V::de(a), V::de(ctx.acc));
    let t = match SEL {
        S_Q => V::all_value(ctx.q),
        S_I => V::all_value(ctx.vu_i),
        S_VEC => V::de(b),
        c => V::all_value(b[c as usize]),
    };

    match OP {
        O_ADD => put_native::<DEST>(ctx, fd, add_native::<DEST>(va, t)),
        O_SUB => put_native::<DEST>(ctx, fd, sub_native::<DEST>(va, t)),
        O_MUL => put_native::<DEST>(ctx, fd, mul_native::<DEST>(va, t)),
        O_MAX => put_native::<DEST>(ctx, fd, va.max(t)),
        O_MINI => put_native::<DEST>(ctx, fd, va.min(t)),
        O_MADD => put_native::<DEST>(ctx, fd, add_native::<DEST>(acc, mul_native::<DEST>(va, t))),
        O_MSUB => put_native::<DEST>(ctx, fd, sub_native::<DEST>(acc, mul_native::<DEST>(va, t))),

        O_ADDA => put_acc_native::<DEST>(ctx, add_native::<DEST>(va, t)),
        O_SUBA => put_acc_native::<DEST>(ctx, sub_native::<DEST>(va, t)),
        O_MULA => put_acc_native::<DEST>(ctx, mul_native::<DEST>(va, t)),
        O_MADDA => put_acc_native::<DEST>(ctx, add_native::<DEST>(acc, mul_native::<DEST>(va, t))),
        O_MSUBA => put_acc_native::<DEST>(ctx, sub_native::<DEST>(acc, mul_native::<DEST>(va, t))),

        // VOPMULA: ACC.w is kept; only x, y, z are written.
        O_VOPMULA => {
            let (x, y) = cross(va, V::de(b));
            let p = V::blend_value::<DEST>(acc, mul_native::<DEST>(x, y));
            put_acc_native::<0xe>(ctx, p);
        }
        O_VOPMSUB => {
            let (x, y) = cross(va, V::de(b));
            put_native::<DEST>(ctx, fd, sub_native::<DEST>(acc, mul_native::<DEST>(x, y)));
        }

        O_MOVE => put_native::<DEST>(ctx, ft, va),
        O_MR32 => put_native::<DEST>(ctx, ft, V::de([a[1], a[2], a[3], a[0]])),
        O_ABS => put_native::<DEST>(ctx, ft, V::de([a[0].abs(), a[1].abs(), a[2].abs(), a[3].abs()])),

        // SEL = 0..3 is the scale index (vitof4 -> 16, vftoi12 -> 4096...).
        O_ITOF => put_native::<DEST>(ctx, ft, va.itof(INVERSES_F32[SEL as usize & 3])),
        O_FTOI => put_native::<DEST>(ctx, ft, va.ftoi(SCALES_F32[SEL as usize & 3])),

        O_VMTIR => {
            let c = (DEST & 3) as usize;
            set_vi(ctx, ft, (a[c].to_bits() & 0xffff) as u16);
        }
        O_VMFIR => {
            let bits = ctx.vi[fs & 15] as i16 as i32 as u32;
            put_native::<DEST>(ctx, ft, V::all_value(f32::from_bits(bits)));
        }

        // DIV/SQRT: l = bits 21-22 of rs, r = bits 23-24 of rs = DEST.
        O_VDIV => {
            let l = (DEST & 3) as usize;
            let r = ((DEST >> 2) & 3) as usize;
            ctx.q = crate::float::ps2_fdiv(a[l], b[r]);
        }
        O_VSQRT => {
            let r = ((DEST >> 2) & 3) as usize;
            ctx.q = crate::float::ps2_fsqrt(b[r]);
        }
        O_VRSQRT => {
            let l = (DEST & 3) as usize;
            let r = ((DEST >> 2) & 3) as usize;
            ctx.q = crate::float::ps2_frsqrt(a[l], b[r]);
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
                if clip_exceeds(a[i], false, limit) { flags |= 1 << (2 * i); }
                if clip_exceeds(a[i], true, limit) { flags |= 2 << (2 * i); }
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
            let imm = fd as u16; // fd = sa field = 5-bit signed immediate.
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
            let c = (DEST & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | (a[c].to_bits() & 0x007f_ffff);
        }
        O_VRXOR => {
            let c = (DEST & 3) as usize;
            ctx.vu_r = 0x3f80_0000 | ((ctx.vu_r ^ a[c].to_bits()) & 0x007f_ffff);
        }
        O_VRNEXT => {
            let r = ctx.vu_r;
            let x = (r >> 4) & 1;
            let y = (r >> 22) & 1;
            ctx.vu_r = (((r << 1) ^ x ^ y) & 0x007f_ffff) | 0x3f80_0000;
            put_native::<DEST>(ctx, ft, V::all_value(f32::from_bits(ctx.vu_r)));
        }
        O_VRGET => put_native::<DEST>(ctx, ft, V::all_value(f32::from_bits(ctx.vu_r))),

        O_NOP => {}
        _ => unreachable!("VU0 operation not covered by the native path"),
    }
}

/// Generates, for each VU0 mnemonic covered, a specialised method `Ctx::vu_<mnemonic>`,
/// plus the test dispatch that allows comparing each method
/// with the interpreter for any `DEST` (0..15).
///
/// The generator `ps2-emit` emits exactly `c.vu_<mnemonic>::<DEST>(fd, fs, ft)`,
/// so the table below is the single source of truth for both sides.
macro_rules! seen_native_methods {
    ($( $mn:literal => $meth:ident : ($op:expr, $sel:expr) ; )*) => {
        impl Ctx {
            $(
                #[doc = concat!("VU0 native `", $mn, "` : ", stringify!($op), "/", stringify!($sel), ".")]
                #[doc = "Role: COP2 macro instruction decoded at generation time."]
                #[doc = "Inputs: DEST = mask bits 21..24; fd/fs/ft = sa/rd/rt fields."]
                #[doc = "Outputs: VU0 state identical to the bit at `vu_macro`."]
                #[doc = "Origin: r5900::vu_special1/vu_special2, vu::apply."]
                #[inline(always)]
                pub fn $meth<const DEST: u8>(&mut self, fd: usize, fs: usize, ft: usize) {
                    apply_native::<DEST, $op, $sel>(self, fd, fs, ft)
                }
            )*
        }

        /// Test dispatch: applies the native method matching the mnemonic.
        #[doc(hidden)]
        pub fn native_per_mnemonic<const DEST: u8>(
            ctx: &mut Ctx,
            mnemonic: &str,
            fd: usize,
            fs: usize,
            ft: usize,
        ) {
            match mnemonic {
                $( $mn => ctx.$meth::<DEST>(fd, fs, ft), )*
                _ => panic!("VU0 mnemonic without a native method: {mnemonic}"),
            }
        }
    };
}

seen_native_methods! {
    // ---- SPECIAL1 (funct < 0x3c): components x/y/z/w then Q/I/vector ----
    "vaddx" => vu_vaddx : (O_ADD, S_X);   "vaddy" => vu_vaddy : (O_ADD, S_Y);
    "vaddz" => vu_vaddz : (O_ADD, S_Z);   "vaddw" => vu_vaddw : (O_ADD, S_W);
    "vsubx" => vu_vsubx : (O_SUB, S_X);   "vsuby" => vu_vsuby : (O_SUB, S_Y);
    "vsubz" => vu_vsubz : (O_SUB, S_Z);   "vsubw" => vu_vsubw : (O_SUB, S_W);
    "vmaddx" => vu_vmaddx : (O_MADD, S_X); "vmaddy" => vu_vmaddy : (O_MADD, S_Y);
    "vmaddz" => vu_vmaddz : (O_MADD, S_Z); "vmaddw" => vu_vmaddw : (O_MADD, S_W);
    "vmsubx" => vu_vmsubx : (O_MSUB, S_X); "vmsuby" => vu_vmsuby : (O_MSUB, S_Y);
    "vmsubz" => vu_vmsubz : (O_MSUB, S_Z); "vmsubw" => vu_vmsubw : (O_MSUB, S_W);
    "vmaxx" => vu_vmaxx : (O_MAX, S_X);   "vmaxy" => vu_vmaxy : (O_MAX, S_Y);
    "vmaxz" => vu_vmaxz : (O_MAX, S_Z);   "vmaxw" => vu_vmaxw : (O_MAX, S_W);
    "vminix" => vu_vminix : (O_MINI, S_X); "vminiy" => vu_vminiy : (O_MINI, S_Y);
    "vminiz" => vu_vminiz : (O_MINI, S_Z); "vminiw" => vu_vminiw : (O_MINI, S_W);
    "vmulx" => vu_vmulx : (O_MUL, S_X);   "vmuly" => vu_vmuly : (O_MUL, S_Y);
    "vmulz" => vu_vmulz : (O_MUL, S_Z);   "vmulw" => vu_vmulw : (O_MUL, S_W);
    "vmulq" => vu_vmulq : (O_MUL, S_Q);   "vmaxi" => vu_vmaxi : (O_MAX, S_I);
    "vmuli" => vu_vmuli : (O_MUL, S_I);   "vminii" => vu_vminii : (O_MINI, S_I);
    "vaddq" => vu_vaddq : (O_ADD, S_Q);   "vmaddq" => vu_vmaddq : (O_MADD, S_Q);
    "vaddi" => vu_vaddi : (O_ADD, S_I);   "vmaddi" => vu_vmaddi : (O_MADD, S_I);
    "vsubq" => vu_vsubq : (O_SUB, S_Q);   "vmsubq" => vu_vmsubq : (O_MSUB, S_Q);
    "vsubi" => vu_vsubi : (O_SUB, S_I);   "vmsubi" => vu_vmsubi : (O_MSUB, S_I);
    "vadd" => vu_vadd : (O_ADD, S_VEC);   "vmadd" => vu_vmadd : (O_MADD, S_VEC);
    "vmul" => vu_vmul : (O_MUL, S_VEC);   "vmax" => vu_vmax : (O_MAX, S_VEC);
    "vsub" => vu_vsub : (O_SUB, S_VEC);   "vmsub" => vu_vmsub : (O_MSUB, S_VEC);
    "vopmsub" => vu_vopmsub : (O_VOPMSUB, S_VEC);
    "vmini" => vu_vmini : (O_MINI, S_VEC);
    "viadd" => vu_viadd : (O_VIADD, 0);   "visub" => vu_visub : (O_VISUB, 0);
    "viaddi" => vu_viaddi : (O_VIADDI, 0);
    "viand" => vu_viand : (O_VIAND, 0);   "vior" => vu_vior : (O_VIOR, 0);

    // ---- SPECIAL2 (funct >= 0x3c): accumulator forms, conversions, misc ----
    "vaddax" => vu_vaddax : (O_ADDA, S_X); "vadday" => vu_vadday : (O_ADDA, S_Y);
    "vaddaz" => vu_vaddaz : (O_ADDA, S_Z); "vaddaw" => vu_vaddaw : (O_ADDA, S_W);
    "vsubax" => vu_vsubax : (O_SUBA, S_X); "vsubay" => vu_vsubay : (O_SUBA, S_Y);
    "vsubaz" => vu_vsubaz : (O_SUBA, S_Z); "vsubaw" => vu_vsubaw : (O_SUBA, S_W);
    "vmaddax" => vu_vmaddax : (O_MADDA, S_X); "vmadday" => vu_vmadday : (O_MADDA, S_Y);
    "vmaddaz" => vu_vmaddaz : (O_MADDA, S_Z); "vmaddaw" => vu_vmaddaw : (O_MADDA, S_W);
    "vmsubax" => vu_vmsubax : (O_MSUBA, S_X); "vmsubay" => vu_vmsubay : (O_MSUBA, S_Y);
    "vmsubaz" => vu_vmsubaz : (O_MSUBA, S_Z); "vmsubaw" => vu_vmsubaw : (O_MSUBA, S_W);
    "vitof0" => vu_vitof0 : (O_ITOF, 0);   "vitof4" => vu_vitof4 : (O_ITOF, 1);
    "vitof12" => vu_vitof12 : (O_ITOF, 2); "vitof15" => vu_vitof15 : (O_ITOF, 3);
    "vftoi0" => vu_vftoi0 : (O_FTOI, 0);   "vftoi4" => vu_vftoi4 : (O_FTOI, 1);
    "vftoi12" => vu_vftoi12 : (O_FTOI, 2); "vftoi15" => vu_vftoi15 : (O_FTOI, 3);
    "vmulax" => vu_vmulax : (O_MULA, S_X); "vmulay" => vu_vmulay : (O_MULA, S_Y);
    "vmulaz" => vu_vmulaz : (O_MULA, S_Z); "vmulaw" => vu_vmulaw : (O_MULA, S_W);
    "vmulaq" => vu_vmulaq : (O_MULA, S_Q); "vabs" => vu_vabs : (O_ABS, 0);
    "vmulai" => vu_vmulai : (O_MULA, S_I); "vclipw" => vu_vclipw : (O_VCLIPW, S_VEC);
    "vaddaq" => vu_vaddaq : (O_ADDA, S_Q); "vmaddaq" => vu_vmaddaq : (O_MADDA, S_Q);
    "vaddai" => vu_vaddai : (O_ADDA, S_I); "vmaddai" => vu_vmaddai : (O_MADDA, S_I);
    "vsubaq" => vu_vsubaq : (O_SUBA, S_Q); "vmsubaq" => vu_vmsubaq : (O_MSUBA, S_Q);
    "vsubai" => vu_vsubai : (O_SUBA, S_I); "vmsubai" => vu_vmsubai : (O_MSUBA, S_I);
    "vadda" => vu_vadda : (O_ADDA, S_VEC); "vmadda" => vu_vmadda : (O_MADDA, S_VEC);
    "vmula" => vu_vmula : (O_MULA, S_VEC); "vsuba" => vu_vsuba : (O_SUBA, S_VEC);
    "vmsuba" => vu_vmsuba : (O_MSUBA, S_VEC);
    "vopmula" => vu_vopmula : (O_VOPMULA, S_VEC);
    "vnop" => vu_vnop : (O_NOP, 0);       "vwaitq" => vu_vwaitq : (O_NOP, 0);
    "vmove" => vu_vmove : (O_MOVE, 0);    "vmr32" => vu_vmr32 : (O_MR32, 0);
    "vdiv" => vu_vdiv : (O_VDIV, S_VEC);  "vsqrt" => vu_vsqrt : (O_VSQRT, S_VEC);
    "vrsqrt" => vu_vrsqrt : (O_VRSQRT, S_VEC);
    "vmtir" => vu_vmtir : (O_VMTIR, 0);   "vmfir" => vu_vmfir : (O_VMFIR, 0);
    "vrnext" => vu_vrnext : (O_VRNEXT, 0); "vrget" => vu_vrget : (O_VRGET, 0);
    "vrinit" => vu_vrinit : (O_VRINIT, 0); "vrxor" => vu_vrxor : (O_VRXOR, 0);
}

