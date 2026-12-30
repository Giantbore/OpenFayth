//! Numbers of the MIPS registers (o32 calling convention of the PS2 SDK).

pub const ZERO: usize = 0;
pub const AT: usize = 1;
/// Return values.
pub const V0: usize = 2;
pub const V1: usize = 3;
/// Arguments.
pub const A0: usize = 4;
pub const A1: usize = 5;
pub const A2: usize = 6;
pub const A3: usize = 7;
/// Arguments 5 to 8 (the PS2 SDK uses t0..t3 = 8..11 as a4..a7).
pub const T0: usize = 8;
pub const T1: usize = 9;
pub const T2: usize = 10;
pub const T3: usize = 11;
/// Saved by the callee.
pub const S0: usize = 16;
pub const GP: usize = 28;
pub const SP: usize = 29;
pub const FP: usize = 30;
pub const RA: usize = 31;

use ps2_rt::Ctx;

/// Return to the caller (`jr ra`).
#[inline]
pub fn return_value(c: &mut Ctx) {
    c.jump = ps2_rt::OptAddr::Some(c.u32(RA));
}

/// Return with a 32-bit value in v0 (sign-extended like `addu`/`lw`).
#[inline]
pub fn return_value_value(c: &mut Ctx, v0: u32) {
    c.set32(V0, v0);
    return_value(c);
}

/// Calls a game function (recompiled or readable version) like `jal`:
/// arguments already placed in a0..a3 (t0..t3), result in v0 on return.
/// The callee respects the convention (s0..s7, sp, gp, fp preserved).
///
/// The return is detected by `ra = 0` (the dispatch stops on a null target):
/// `ra` is restored afterwards. Consequence: the dead stack (below `sp`) does not
/// contain the same return addresses as the original game; the bench does not compare it.
pub fn call(c: &mut Ctx, address_value: u32) {
    let ra = c.u32(RA);
    let input = c.entry_pc.take();
    let jump_value = c.jump.take();
    c.set32(RA, 0);
    let trampoline = c.call_fn.expect("call: dispatch not initialized (c.call_fn)");
    c.native_calls += 1;
    trampoline(c, address_value);
    c.native_calls -= 1;
    c.entry_pc = input;
    c.jump = jump_value;
    c.set32(RA, ra);
}
