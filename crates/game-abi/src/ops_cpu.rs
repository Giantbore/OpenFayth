//! Registers, loads, FPU, integer multiply/divide, COP0 and VU0 register access (inlined in the game code).

use crate::float::*;
use crate::Ctx;

impl Ctx {
    #[inline]
    pub fn u32(&self, r: usize) -> u32 {
        self.gpr[r & 31] as u32
    }

    #[inline]
    pub fn i32(&self, r: usize) -> i32 {
        self.u32(r) as i32
    }

    #[inline]
    pub fn u64(&self, r: usize) -> u64 {
        self.gpr[r & 31] as u64
    }

    #[inline]
    pub fn i64(&self, r: usize) -> i64 {
        self.u64(r) as i64
    }

    #[inline]
    pub fn vec(&self, r: usize) -> u128 {
        self.gpr[r & 31]
    }

    /// Writes a 32-bit result, sign-extended to 128 bits.
    #[inline]
    pub fn set32(&mut self, r: usize, v: u32) {
        if r != 0 {
            // R5900: LW/ADDU/... write SD[0] (sign-extended to 64 bits), UD[1] unchanged (PCSX2 R5900OpcodeImpl.cpp).
            let top_value = self.gpr[r] & 0xffff_ffff_ffff_ffff_0000_0000_0000_0000;
            self.gpr[r] = top_value | (v as i32 as i64 as u64 as u128);
        }
    }

    /// Writes a 64-bit result, sign-extended to 128 bits.
    #[inline]
    pub fn set64(&mut self, r: usize, v: u64) {
        if r != 0 {
            // PCSX2 R5900OpcodeImpl.cpp:365 (DADDU): UD[0] only, UD[1] kept.
            let top_value = self.gpr[r] & 0xffff_ffff_ffff_ffff_0000_0000_0000_0000;
            self.gpr[r] = top_value | (v as u128);
        }
    }

    #[inline]
    pub fn set128(&mut self, r: usize, v: u128) {
        if r != 0 {
            self.gpr[r] = v;
        }
    }

    // Sign/zero-extended loads. `#[inline(always)]`: the recompiled code
    // calls `c.ld/c.lw/...` at each load (32 908 `c.ld` in the
    // fns_*); the body must disappear, not cost a call.
    #[inline(always)]
    pub fn lb(&self, a: u32) -> u32 {
        self.rb(a) as i8 as i32 as u32
    }
    #[inline(always)]
    pub fn lbu(&self, a: u32) -> u32 {
        self.rb(a) as u32
    }
    #[inline(always)]
    pub fn lh(&self, a: u32) -> u32 {
        self.rh(a) as i16 as i32 as u32
    }
    #[inline(always)]
    pub fn lhu(&self, a: u32) -> u32 {
        self.rh(a) as u32
    }
    #[inline(always)]
    pub fn lw(&self, a: u32) -> u32 {
        self.rw(a)
    }
    #[inline(always)]
    pub fn lwu(&self, a: u32) -> u64 {
        self.rw(a) as u64
    }
    #[inline(always)]
    pub fn ld(&self, a: u32) -> u64 {
        self.rd(a)
    }

    /// LDL (little-endian): loads the bytes of `aligned` up to `a` into
    /// the high-order bytes of `rt`; the low-order bytes of `rt`
    /// are kept.
    pub fn ldl(&self, a: u32, rt: u64) -> u64 {
        let off = (a & 7) as u32;
        let d = self.rd(a & !7);
        let shift = 8 * (7 - off);
        if shift == 0 {
            d
        } else {
            (d << shift) | (rt & ((1u64 << shift) - 1))
        }
    }

    /// LDR (little-endian): loads the bytes from `a` up to the end of the
    /// aligned doubleword into the low-order bytes of `rt`; the high-order bytes
    /// of `rt` are kept.
    pub fn ldr(&self, a: u32, rt: u64) -> u64 {
        let off = (a & 7) as u32;
        let d = self.rd(a & !7);
        let shift = 8 * off;
        if shift == 0 {
            d
        } else {
            (d >> shift) | (rt & !((1u64 << (64 - shift)) - 1))
        }
    }

    /// SDL (little-endian): writes the high-order bytes of `v` from
    /// `aligned` up to `a` (inverse of LDL).
    pub fn sdl(&mut self, a: u32, v: u64) {
        let off = (a & 7) as u32;
        let aligned = a & !7;
        for i in 0..=off {
            self.wb(aligned + i, (v >> (8 * (7 - off + i))) as u8);
        }
    }

    /// SDR (little-endian): writes the low-order bytes of `v` from `a`
    /// up to the end of the aligned doubleword (inverse of LDR).
    pub fn sdr(&mut self, a: u32, v: u64) {
        let off = (a & 7) as u32;
        for i in 0..(8 - off) {
            self.wb(a + i, (v >> (8 * i)) as u8);
        }
    }

    /// LWL: completes the high-order bytes of `rt` with the word containing
    /// `a` (little-endian image). The result is sign-extended to 32 bits.
    pub fn lwl(&self, a: u32, rt: u32) -> u32 {
        let aligned = a & !3;
        let off = a & 3;
        let mem = self.rw(aligned);
        let shift = (3 - off) << 3;
        let keep = if shift == 0 { 0 } else { (1u32 << shift) - 1 };
        (rt & keep) | (mem << shift)
    }

    /// LWR: completes the low-order bytes of `rt`.
    pub fn lwr(&self, a: u32, rt: u64) -> u64 {
        let aligned = a & !3;
        let off = a & 3;
        let mem = self.rw(aligned);
        let shift = off << 3;
        let keep = if off == 0 {
            0
        } else {
            u32::MAX << ((4 - off) << 3)
        };
        let merged = (rt as u32 & keep) | (mem >> shift);
        if off == 0 {
            merged as i32 as i64 as u64
        } else {
            (rt & 0xffff_ffff_0000_0000) | merged as u64
        }
    }

    /// SWL: writes the left part of `v` into the word containing `a`.
    pub fn swl(&mut self, a: u32, v: u64) {
        let aligned = a & !3;
        let off = a & 3;
        let shift = (3 - off) << 3;
        let mask = u32::MAX >> shift;
        let old = self.rw(aligned);
        let val = v as u32;
        self.ww(aligned, (old & !mask) | ((val >> shift) & mask));
    }

    /// SWR: writes the right part of `v` into the word containing `a`.
    pub fn swr(&mut self, a: u32, v: u64) {
        let aligned = a & !3;
        let off = a & 3;
        let shift = off << 3;
        let mask = u32::MAX << shift;
        let old = self.rw(aligned);
        let val = v as u32;
        self.ww(aligned, (old & !mask) | ((val << shift) & mask));
    }

    // -------------------------------------------------------------------- FPU

    #[inline]
    pub fn f(&self, i: usize) -> f32 {
        f32::from_bits(self.fpr[i & 31])
    }

    #[inline]
    pub fn set_f(&mut self, i: usize, v: f32) {
        self.fpr[i & 31] = v.to_bits();
        // Probe read only by `tick` under `probes`: without it, a call per FPU write for nothing.
        #[cfg(feature = "probes")]
        unsafe { (self.ops.probe_fpr)(self, i, v.to_bits()) };
    }

    #[inline]
    pub fn fbits(&self, i: usize) -> u32 {
        self.fpr[i & 31]
    }

    #[inline]
    pub fn set_fbits(&mut self, i: usize, v: u32) {
        self.fpr[i & 31] = v;
        #[cfg(feature = "probes")]
        unsafe { (self.ops.probe_fpr)(self, i, v) };
    }

    // `#[inline]`: the recompiled code calls `c.fadd_s/...` at each EE
    // operation (105 `fmul_s`, 77 `fsub_s`, 73 `fadd_s` per fNN.rs file). Without the
    // hint, the call stays inter-crate and the body of `ps2_fadd` (`fspecial` test
    // + cold call) is not inlined. Measured (pvbench fpu): 4.4 -> 2.5 ns/op
    // (x1.76) once the `f64` computation is moved into `*_lent`.
    #[inline]
    pub fn fadd_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let v = ps2_fadd(self.f(fs), self.f(ft));
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fsub_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let v = ps2_fsub(self.f(fs), self.f(ft));
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fmul_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let v = ps2_fmul(self.f(fs), self.f(ft));
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fdiv_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let v = ps2_fdiv(self.f(fs), self.f(ft));
        self.set_f(fd, v);
    }
    pub fn fsqrt_s(&mut self, fd: usize, ft: usize) {
        let v = ps2_fsqrt(self.f(ft));
        self.set_f(fd, v);
    }
    pub fn frsqrt_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let v = ps2_frsqrt(self.f(fs), self.f(ft));
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fabs_s(&mut self, fd: usize, fs: usize) {
        let v = self.f(fs).abs();
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fmov_s(&mut self, fd: usize, fs: usize) {
        let v = self.f(fs);
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fneg_s(&mut self, fd: usize, fs: usize) {
        let v = -self.f(fs);
        self.set_f(fd, v);
    }
    #[inline]
    pub fn fmax_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let (a, b) = (self.f(fs), self.f(ft));
        self.set_f(fd, if a > b { a } else { b });
    }
    #[inline]
    pub fn fmin_s(&mut self, fd: usize, fs: usize, ft: usize) {
        let (a, b) = (self.f(fs), self.f(ft));
        self.set_f(fd, if a < b { a } else { b });
    }

    /// Pure R5900 comparison (without host NaN/Infinity), on the bit patterns.
    /// Inputs: `op` funct 0x30..0x3F, `a_bits`/`b_bits` PS2 patterns.
    /// Output: result of the condition. Origin: PCSX2 FPU.cpp C_cond_S,
    /// with `fpuDouble` which treats exponent 255 as an ordinary exponent.
    pub fn ps2_fcmp_bits(op: u8, a_bits: u32, b_bits: u32) -> bool {
        let a = ps2_to_double(f32::from_bits(a_bits));
        let b = ps2_to_double(f32::from_bits(b_bits));
        let lt = a < b;
        let eq = a == b;
        let le = a <= b;
        match op & 0x3f {
            0x30 | 0x38 => false,
            0x31 | 0x39 => false, // no "unordered" ordering on the R5900
            0x32 | 0x3a => eq,
            0x33 | 0x3b => eq,
            0x34 => lt,
            0x35 => lt,
            0x36 => le,
            0x37 => le,
            0x3c => lt,
            0x3d => !lt,
            0x3e => le,
            0x3f => !le,
            _ => false,
        }
    }

    /// FPU comparison (funct 0x30..0x3F), updates the condition bit CC
    /// (bit 23) of FCR31 and returns the result.
    #[inline]
    pub fn fcmp_s(&mut self, op: u8, fs: usize, ft: usize) -> bool {
        // Ordinary values: the host comparison is exact (no NaN, -0 == 0).
        let (a, b) = (self.f(fs), self.f(ft));
        if !(fspecial(a) | fspecial(b)) {
            let r = match op & 0x3f {
                0x32 | 0x33 | 0x3a | 0x3b => a == b,
                0x34 | 0x35 | 0x3c => a < b,
                0x36 | 0x37 | 0x3e => a <= b,
                0x3d => !(a < b),
                0x3f => !(a <= b),
                _ => false,
            };
            self.fcr31 = self.fcr31 & !(1 << 23) | (r as u32) << 23;
            return r;
        }
        self.fcmp_s_slow(op, fs, ft)
    }

    #[cold]
    #[inline(never)]
    fn fcmp_s_slow(&mut self, op: u8, fs: usize, ft: usize) -> bool {
        // The R5900 has neither NaN nor Infinity: a pattern 0x7fffffff (exponent 255)
        // is a FINITE value. Seen as a host f32 it is a NaN, and an ordered
        // comparison with 8.0 becomes false: the game then skips the
        // bounding of f21. FFX_PS2_CMP=1 compares the real PS2 values.
        static PS2_CMP: std::sync::LazyLock<bool> =
            std::sync::LazyLock::new(|| std::env::var("FFX_PS2_CMP").map(|v| v != "0").unwrap_or(true));
        let (lt, eq, le, unordered) = if *PS2_CMP {
            let bits_a = self.fbits(fs);
            let bits_b = self.fbits(ft);
            (
                Self::ps2_fcmp_bits(0x34, bits_a, bits_b),
                Self::ps2_fcmp_bits(0x32, bits_a, bits_b),
                Self::ps2_fcmp_bits(0x36, bits_a, bits_b),
                false,
            )
        } else {
            let a = self.f(fs);
            let b = self.f(ft);
            (
                a < b,
                a == b,
                a <= b,
                a.is_nan() || b.is_nan(),
            )
        };
        let r = match op & 0x3f {
            0x30 | 0x38 => false,              // F, SF
            0x31 | 0x39 => unordered,          // ONE, NGLE
            0x32 | 0x3a => eq,                 // EQ, SEQ
            0x33 | 0x3b => unordered || eq,     // UEQ, NGL
            0x34 => !unordered && lt,          // OLT
            0x35 => unordered || lt,           // ULT
            0x36 => !unordered && le,          // OLE
            0x37 => unordered || le,           // ULE
            0x3c => lt,                        // LT
            0x3d => unordered || !lt,          // NGE
            0x3e => le,                        // LE
            0x3f => unordered || !le,          // NGT
            _ => false,
        };
        if r {
            self.fcr31 |= 1 << 23;
        } else {
            self.fcr31 &= !(1 << 23);
        }
        r
    }

    /// `CVT.W.S`: the integer result is stored in the bits of the FP register.
    pub fn fcvt_w_s(&mut self, fd: usize, fs: usize, mode: u8) {
        // Common case (truncation, |v| <= 2^30): direct conversion, without environment variable nor call to `truncf`.
        if mode == 0x0d && self.fbits(fs) & 0x7fff_ffff <= 0x4e80_0000 {
            self.set_fbits(fd, self.f(fs) as i32 as u32);
            return;
        }
        // PCSX2 FPU.cpp CVT_W: the saturation depends on the SIGN BIT of the PS2
        // pattern, not on the host's `is_nan()` (0xffffffff must give INT_MIN).
        static PS2_CMP: std::sync::LazyLock<bool> =
            std::sync::LazyLock::new(|| std::env::var("FFX_PS2_CMP").map(|v| v != "0").unwrap_or(true));
        if *PS2_CMP && self.fbits(fs) & 0x7fff_ffff > 0x4e80_0000 {
            let negative_value = self.fbits(fs) & 0x8000_0000 != 0;
            self.set_fbits(fd, if negative_value { 0x8000_0000 } else { 0x7fff_ffff });
            return;
        }
        let v = self.f(fs);
        let r = match mode {
            0x0c => v.round_ties_even(),
            0x0d => v.trunc(),
            0x0e => v.ceil(),
            0x0f => v.floor(),
            _ => v.trunc(),
        };
        let i = if r.is_nan() || r >= i32::MAX as f32 {
            i32::MAX
        } else if r <= i32::MIN as f32 {
            i32::MIN
        } else {
            r as i32
        };
        self.set_fbits(fd, i as u32);
    }

    /// `CVT.S.W`: 32-bit integer (raw pattern) to float.
    #[inline]
    pub fn fcvt_s_w(&mut self, fd: usize, fs: usize) {
        let i = self.fbits(fs) as i32;
        self.set_f(fd, i as f32);
    }

    // ------------------------------------------------------------- scalar

    // R5900 semantics (see PCSX2 R5900OpcodeImpl): MULT/MULTU/DIV/DIVU and
    // MADD/MADDU operate on 32 bits; LO and HI each receive a 32-bit half of the
    // result, sign-extended to 64 bits. MULT/MULTU/MADD/MADDU additionally write
    // LO into rd (three-operand form specific to the R5900,
    // e.g. `mult v1, s6, v0` in FUN_00171ad0).

    #[inline]
    fn set_hilo(&mut self, v: u64) {
        let (hi, lo) = hilo32(v);
        self.hi = hi;
        self.lo = lo;
    }

    #[inline]
    fn acc32(&self) -> u64 {
        ((self.hi as u32 as u64) << 32) | (self.lo as u32 as u64)
    }

    #[inline]
    pub fn mult(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as i32 as i64).wrapping_mul(b as i32 as i64) as u64;
        self.set_hilo(p);
        self.set64(rd, self.lo as u64);
    }

    pub fn multu(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as u64) * (b as u64);
        self.set_hilo(p);
        self.set64(rd, self.lo as u64);
    }

    pub fn div(&mut self, a: i32, b: i32) {
        if b == 0 {
            self.lo = if a >= 0 { u64::MAX as u128 } else { 1 };
            self.hi = a as i64 as u64 as u128;
        } else {
            self.lo = a.wrapping_div(b) as i64 as u64 as u128;
            self.hi = a.wrapping_rem(b) as i64 as u64 as u128;
        }
    }

    pub fn divu(&mut self, a: u32, b: u32) {
        if b == 0 {
            self.lo = u64::MAX as u128;
            self.hi = a as i32 as i64 as u64 as u128;
        } else {
            self.lo = (a / b) as i32 as i64 as u64 as u128;
            self.hi = (a % b) as i32 as i64 as u64 as u128;
        }
    }

    pub fn madd(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as i32 as i64).wrapping_mul(b as i32 as i64) as u64;
        let v = self.acc32().wrapping_add(p);
        self.set_hilo(v);
        self.set64(rd, self.lo as u64);
    }

    pub fn maddu(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as u64) * (b as u64);
        let v = self.acc32().wrapping_add(p);
        self.set_hilo(v);
        self.set64(rd, self.lo as u64);
    }

    pub fn msub(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as i32 as i64).wrapping_mul(b as i32 as i64) as u64;
        let v = self.acc32().wrapping_sub(p);
        self.set_hilo(v);
        self.set64(rd, self.lo as u64);
    }

    pub fn msubu(&mut self, rd: usize, a: u32, b: u32) {
        let p = (a as u64) * (b as u64);
        let v = self.acc32().wrapping_sub(p);
        self.set_hilo(v);
        self.set64(rd, self.lo as u64);
    }

    // ------------------------------------------------------------------ COP0

    pub fn mfc0(&mut self, rt: usize, rd: usize) {
        let v = self.cop0[rd & 31];
        self.set32(rt, v);
    }

    pub fn mtc0(&mut self, rt: usize, rd: usize) {
        self.cop0[rd & 31] = self.u32(rt);
    }

    pub fn eret(&mut self) -> u32 {
        // EPC is the COP0 register 14.
        self.cop0[14]
    }

    // ------------------------------------------------------------------- VU0

    pub fn vi_read(&self, i: usize) -> u32 {
        if i < 16 {
            self.vi[i] as u32
        } else {
            match i {
                16 => self.vu_status,
                17 => self.vu_mac,
                18 => self.vu_clip,
                20 => 0, // R
                21 => self.vu_i.to_bits(),
                22 => self.q.to_bits(),
                _ => 0,
            }
        }
    }

    pub fn vi_write(&mut self, i: usize, v: u32) {
        if i < 16 {
            if i != 0 {
                self.vi[i] = v as u16;
            }
        } else if i == 16 {
            self.vu_status = v;
        } else if i == 17 {
            self.vu_mac = v;
        } else if i == 18 {
            self.vu_clip = v;
        } else if i == 21 {
            self.vu_i = f32::from_bits(v);
        } else if i == 22 {
            self.q = f32::from_bits(v);
        }
    }

    pub fn set_vf_bits(&mut self, i: usize, v: u128) {
        if i == 0 {
            return; // VF0 is read-only
        }
        let b = v.to_le_bytes();
        for k in 0..4 {
            self.vf[i][k] = f32::from_bits(u32::from_le_bytes([
                b[4 * k],
                b[4 * k + 1],
                b[4 * k + 2],
                b[4 * k + 3],
            ]));
        }
    }

    /// Reads a VF as 128 bits (QMFC2, SQC2). VF0 returns the constant (0,0,0,1).
    pub fn vf_bits(&self, i: usize) -> u128 {
        if (i & 31) == 0 {
            return 0x3f80_0000_0000_0000_0000_0000_0000_0000;
        }
        let mut b = [0u8; 16];
        for k in 0..4 {
            let x = self.vf[i][k].to_bits().to_le_bytes();
            b[4 * k..4 * k + 4].copy_from_slice(&x);
        }
        u128::from_le_bytes(b)
    }

    /// A single 16-byte copy: written in two halves, the VF would block the vector read that follows.
    pub fn lqc2(&mut self, i: usize, addr: u32) {
        let a = addr & !0xF;
        if a < self.mem_fast_lim && i != 0 {
            let d = a as usize;
            let o = <&[u8; 16]>::try_from(&self.ram[d..d + 16]).unwrap();
            crate::vu::simd::V::de_bytes(o).range(&mut self.vf[i]);
            return;
        }
        self.set_vf_bits(i, self.rq(addr));
    }

    pub fn sqc2(&mut self, i: usize, addr: u32) {
        // The writer probe (feature `probes`) is in `wq`.
        #[cfg(not(feature = "probes"))]
        {
            let a = addr & !0xF;
            if a < self.mem_fast_lim && i != 0 {
                let d = a as usize;
                let o = <&mut [u8; 16]>::try_from(&mut self.ram[d..d + 16]).unwrap();
                crate::vu::simd::V::de(self.vf[i]).range_bytes(o);
                return;
            }
        }
        self.wq(addr, self.vf_bits(i));
    }

    pub fn lwc2(&mut self, i: usize, addr: u32) {
        let v = self.rw(addr);
        if i != 0 {
            self.vf[i][0] = f32::from_bits(v);
        }
    }

    pub fn swc2(&mut self, i: usize, addr: u32) {
        self.ww(addr, self.vf[i][0].to_bits());
    }

    pub fn lwc1(&mut self, i: usize, addr: u32) {
        self.fpr[i] = self.rw(addr);
    }

    pub fn swc1(&mut self, i: usize, addr: u32) {
        self.ww(addr, self.fpr[i]);
    }

    pub fn ldc1(&mut self, i: usize, addr: u32) {
        self.fpr[i] = self.rw(addr);
        self.fpr[(i + 1) & 31] = self.rw(addr.wrapping_add(4));
    }

    pub fn sdc1(&mut self, i: usize, addr: u32) {
        self.ww(addr, self.fpr[i]);
        self.ww(addr.wrapping_add(4), self.fpr[(i + 1) & 31]);
    }


    pub fn vu_cond(&self) -> bool {
        self.vu_status & 1 != 0
    }
}

/// Splits a 64-bit result into (HI, LO) like the R5900: each 32-bit half
/// is sign-extended to 64 bits.
#[inline]
pub fn hilo32(v: u64) -> (u128, u128) {
    let lo = v as u32 as i32 as i64 as u64 as u128;
    let hi = (v >> 32) as u32 as i32 as i64 as u64 as u128;
    (hi, lo)
}
