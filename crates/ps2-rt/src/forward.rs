//! The `&mut self` methods of the shared state, repeated on [`Ctx`]: reached through `DerefMut`, a call such as
//! `c.set32(2, c.u32(3))` would not borrow-check (no two-phase borrow through a deref).

use crate::Ctx;

macro_rules! forward {
    ($($name:ident($($a:ident : $t:ty),*) $(-> $r:ty)?;)*) => {
        impl Ctx {$(
            #[inline(always)]
            pub fn $name(&mut self, $($a: $t),*) $(-> $r)? {
                self.abi.$name($($a),*)
            }
        )*}
    };
}

forward! {
    set32(r: usize, v: u32);
    set64(r: usize, v: u64);
    set128(r: usize, v: u128);
    wb(a: u32, v: u8);
    wh(a: u32, v: u16);
    ww(a: u32, v: u32);
    wd(a: u32, v: u64);
    wq(a: u32, v: u128);
    sdl(a: u32, v: u64);
    sdr(a: u32, v: u64);
    swl(a: u32, v: u64);
    swr(a: u32, v: u64);
    tick_front(pc: u32, n: u32) -> bool;
    set_f(i: usize, v: f32);
    set_fbits(i: usize, v: u32);
    fadd_s(d: usize, s: usize, t: usize);
    fsub_s(d: usize, s: usize, t: usize);
    fmul_s(d: usize, s: usize, t: usize);
    fdiv_s(d: usize, s: usize, t: usize);
    fsqrt_s(d: usize, t: usize);
    frsqrt_s(d: usize, s: usize, t: usize);
    fabs_s(d: usize, s: usize);
    fmov_s(d: usize, s: usize);
    fneg_s(d: usize, s: usize);
    fmax_s(d: usize, s: usize, t: usize);
    fmin_s(d: usize, s: usize, t: usize);
    fcmp_s(op: u8, s: usize, t: usize) -> bool;
    fcvt_w_s(d: usize, s: usize, mode: u8);
    fcvt_s_w(d: usize, s: usize);
    mult(d: usize, a: u32, b: u32);
    multu(d: usize, a: u32, b: u32);
    div(a: i32, b: i32);
    divu(a: u32, b: u32);
    madd(d: usize, a: u32, b: u32);
    maddu(d: usize, a: u32, b: u32);
    msub(d: usize, a: u32, b: u32);
    msubu(d: usize, a: u32, b: u32);
    mfc0(rt: usize, rd: usize);
    mtc0(rt: usize, rd: usize);
    eret() -> u32;
    vi_write(i: usize, v: u32);
    set_vf_bits(i: usize, v: u128);
    lqc2(i: usize, addr: u32);
    sqc2(i: usize, addr: u32);
    lwc2(i: usize, addr: u32);
    swc2(i: usize, addr: u32);
    lwc1(i: usize, addr: u32);
    swc1(i: usize, addr: u32);
    ldc1(i: usize, addr: u32);
    sdc1(i: usize, addr: u32);
}

impl Ctx {
    /// Associated function, not found through `Deref`.
    #[inline]
    pub fn ps2_fcmp_bits(op: u8, a_bits: u32, b_bits: u32) -> bool {
        game_abi::Ctx::ps2_fcmp_bits(op, a_bits, b_bits)
    }
}
