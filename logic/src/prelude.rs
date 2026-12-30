//! What every module of the logic uses: the game's memory, calls to functions not rewritten yet, PS2 float arithmetic,
//! and `game!`, which also makes each function callable by the translated code during the transition.
pub use ps2_rt::{ps2_fadd as fadd, ps2_fdiv as fdiv, ps2_fmul as fmul, ps2_fsqrt as fsqrt, ps2_fsub as fsub, Ctx};
pub use crate::addr::*;

pub struct Rewritten { pub address: u32, pub name: &'static str, /** Type of the result, empty for none. */ pub result: &'static str, pub f: fn(&mut Ctx) }

/// Float order as on the PS2 (no NaN, no infinity).
pub fn flt(a: f32, b: f32) -> bool { ps2_rt::ps2_to_double(a) < ps2_rt::ps2_to_double(b) }
pub fn fle(a: f32, b: f32) -> bool { ps2_rt::ps2_to_double(a) <= ps2_rt::ps2_to_double(b) }
pub fn feq(a: f32, b: f32) -> bool { ps2_rt::ps2_to_double(a) == ps2_rt::ps2_to_double(b) }
/// C cast `(int)f`: truncated, saturated by the sign bit.
pub fn ftoi(v: f32) -> i32 {
    let b = v.to_bits();
    if b & 0x7fff_ffff > 0x4e80_0000 { if b >> 31 != 0 { i32::MIN } else { i32::MAX } } else { v as i32 }
}

/// Typed reads and writes in the game's memory, at a 32-bit address.
pub trait Memory {
    fn u8(&self, a: u32) -> u8; fn i8(&self, a: u32) -> i8; fn u16(&self, a: u32) -> u16; fn i16(&self, a: u32) -> i16;
    fn long(&self, a: u32) -> u64; fn float(&self, a: u32) -> f32; fn word(&self, a: u32) -> u32; fn int(&self, a: u32) -> i32;
    fn set_u8(&mut self, a: u32, v: u8); fn set_u16(&mut self, a: u32, v: u16); fn set_word(&mut self, a: u32, v: u32);
    fn set_int(&mut self, a: u32, v: i32); fn set_long(&mut self, a: u32, v: u64); fn set_float(&mut self, a: u32, v: f32);
}
impl Memory for Ctx {
    fn u8(&self, a: u32) -> u8 { self.rb(a) }
    fn i8(&self, a: u32) -> i8 { self.rb(a) as i8 }
    fn u16(&self, a: u32) -> u16 { self.rh(a) }
    fn i16(&self, a: u32) -> i16 { self.rh(a) as i16 }
    fn word(&self, a: u32) -> u32 { self.rw(a) }
    fn int(&self, a: u32) -> i32 { self.rw(a) as i32 }
    fn long(&self, a: u32) -> u64 { self.rd(a) }
    fn float(&self, a: u32) -> f32 { f32::from_bits(self.rw(a)) }
    fn set_u8(&mut self, a: u32, v: u8) { self.wb(a, v) }
    fn set_u16(&mut self, a: u32, v: u16) { self.wh(a, v) }
    fn set_word(&mut self, a: u32, v: u32) { self.ww(a, v) }
    fn set_int(&mut self, a: u32, v: i32) { self.ww(a, v as u32) }
    fn set_long(&mut self, a: u32, v: u64) { self.wd(a, v) }
    fn set_float(&mut self, a: u32, v: f32) { self.ww(a, v.to_bits()) }
}

/// A type that travels in registers: integers in a0-a3, t0-t3; floats in f12-f19; results in v0 or f0.
pub trait Arg { fn take(c: &Ctx, ints: &mut usize, floats: &mut usize) -> Self; }
pub trait Ret { fn put(self, c: &mut Ctx); fn get(c: &Ctx) -> Self; }
/// The integer argument number `n` (from 1): a0-a3, t0-t3, then the stack, 8 bytes each.
fn integer(c: &Ctx, n: usize) -> u64 {
    if n <= 8 { return c.u64(3 + n); }
    let p = c.u32(29) + (n as u32 - 9) * 8;
    c.word(p) as u64 | (c.word(p + 4) as u64) << 32
}
macro_rules! ints { ($($t:ty)*) => { $(
    impl Arg for $t { fn take(c: &Ctx, i: &mut usize, _: &mut usize) -> Self { *i += 1; integer(c, *i) as $t } }
    impl Ret for $t { fn put(self, c: &mut Ctx) { c.set32(2, self as u32) } fn get(c: &Ctx) -> Self { c.u32(2) as $t } }
)* } }
ints!(u32 i32 u16 i16 u8 i8);
impl Arg for u64 { fn take(c: &Ctx, i: &mut usize, _: &mut usize) -> Self { *i += 1; integer(c, *i) } }
impl Ret for u64 { fn put(self, c: &mut Ctx) { c.set64(2, self) } fn get(c: &Ctx) -> Self { c.u64(2) } }
impl Arg for i64 { fn take(c: &Ctx, i: &mut usize, _: &mut usize) -> Self { *i += 1; integer(c, *i) as i64 } }
impl Ret for i64 { fn put(self, c: &mut Ctx) { c.set64(2, self as u64) } fn get(c: &Ctx) -> Self { c.u64(2) as i64 } }
impl Arg for f32 { fn take(c: &Ctx, _: &mut usize, f: &mut usize) -> Self { *f += 1; c.f(11 + *f) } }
impl Ret for f32 { fn put(self, c: &mut Ctx) { c.set_f(0, self) } fn get(c: &Ctx) -> Self { c.f(0) } }
impl Ret for () { fn put(self, _: &mut Ctx) {} fn get(_: &Ctx) -> Self {} }

/// A value given to `call`.
#[derive(Clone, Copy)]
pub enum Value { I(u64), F(f32) }
macro_rules! values { ($($t:ty)*) => { $( impl From<$t> for Value { fn from(v: $t) -> Self { Value::I(v as i32 as i64 as u64) } } )* } }
values!(u32 i32 u16 i16 u8 i8);
impl From<u64> for Value { fn from(v: u64) -> Self { Value::I(v) } }
impl From<i64> for Value { fn from(v: i64) -> Self { Value::I(v as u64) } }
impl From<f32> for Value { fn from(v: f32) -> Self { Value::F(v) } }

/// Calls a game function by address: one that is in another file, or a pointer read in memory.
/// `let n: i32 = call(c, F_MsGetRandom, &[3.into(), x.into()]);`
pub fn call<R: Ret>(c: &mut Ctx, address: u32, args: &[Value]) -> R {
    let (mut i, mut f) = (4, 12);
    // Beyond eight integers, the others go on the stack, 8 bytes each.
    let (sp, extra) = (c.u32(29), args.iter().filter(|a| matches!(a, Value::I(_))).count().saturating_sub(8) as u32);
    if extra > 0 { c.set32(29, sp - ((extra * 8 + 15) & !15)); }
    for &a in args { match a {
        Value::I(v) => { if i < 12 { c.set64(i, v); } else { let p = c.u32(29) + (i as u32 - 12) * 8; c.set_word(p, v as u32); c.set_word(p + 4, (v >> 32) as u32); } i += 1; }
        Value::F(v) => { c.set_f(f, v); f += 1; }
    } }
    let (ra, entry, jump) = (c.u32(31), c.entry_pc.take(), c.jump.take());
    c.set32(31, 0);
    let run = c.call_fn.expect("call: no dispatch");
    c.native_calls += 1;
    run(c, address);
    c.native_calls -= 1;
    (c.entry_pc, c.jump) = (entry, jump);
    c.set32(31, ra);
    c.set32(29, sp);
    R::get(c)
}

/// Room for local arrays or structures whose address is given to other functions: `with_stack(c, 32, |c, p| ...)`.
pub fn with_stack<R>(c: &mut Ctx, bytes: u32, f: impl FnOnce(&mut Ctx, u32) -> R) -> R {
    let sp = c.u32(29);
    let low = sp - (bytes + 15 & !15) - 16;
    c.set32(29, low);
    let r = f(c, low);
    c.set32(29, sp);
    r
}

/// `game! { TABLE; F_Name => name(u32, i32) -> i32; ... }`: list of the functions of the module, for the translated code.
#[macro_export]
macro_rules! game {
    ($($a:ident => $f:ident($($t:ty),*) $(-> $r:ty)?;)*) => {
        pub static TABLE: &[$crate::prelude::Rewritten] = &[$({
            #[allow(unused_variables, unused_mut)]
            fn enter(c: &mut $crate::prelude::Ctx) {
                let (mut i, mut f) = (0, 0);
                let r $(: $r)? = $crate::game!(@run c i f $f [] $($t),*);
                $crate::prelude::Ret::put(r, c);
                c.jump = Some(c.u32(31)).into();
            }
            $crate::prelude::Rewritten { address: $a, name: stringify!($f), result: stringify!($($r)?), f: enter }
        }),*];
    };
    (@run $c:ident $i:ident $f:ident $g:ident [$($v:ident)*]) => { $g($c) };
    (@run $c:ident $i:ident $f:ident $g:ident [] $($t:ty),+) => {{ let args = ($(<$t as $crate::prelude::Arg>::take($c, &mut $i, &mut $f),)+); $crate::spread!($g $c args $($t),+) }};
}
#[macro_export]
macro_rules! spread {
    ($g:ident $c:ident $x:ident $a:ty) => { $g($c, $x.0) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty) => { $g($c, $x.0, $x.1) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty) => { $g($c, $x.0, $x.1, $x.2) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty, $i:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4, $x.5) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty, $i:ty, $j:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4, $x.5, $x.6) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty, $i:ty, $j:ty, $k:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4, $x.5, $x.6, $x.7) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty, $i:ty, $j:ty, $k:ty, $l:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4, $x.5, $x.6, $x.7, $x.8) };
    ($g:ident $c:ident $x:ident $a:ty, $b:ty, $d:ty, $e:ty, $h:ty, $i:ty, $j:ty, $k:ty, $l:ty, $m:ty) => { $g($c, $x.0, $x.1, $x.2, $x.3, $x.4, $x.5, $x.6, $x.7, $x.8, $x.9) };
}
