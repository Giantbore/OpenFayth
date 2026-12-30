//! The fast paths, against the behaviour they had in ps2-rt, and the split between fast and slow paths.

use crate::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static SLOW: AtomicU32 = AtomicU32::new(0);

macro_rules! stubs {
    ($($name:ident($($t:ty),*) $(-> $r:ty)?;)*) => {$(
        unsafe extern "C-unwind" fn $name($(_: $t),*) $(-> $r)? { SLOW.fetch_add(1, Relaxed); $(<$r>::default())? }
    )*};
}
stubs! {
    r8(*const Ctx, u32) -> u8; r16(*const Ctx, u32) -> u16; r32(*const Ctx, u32) -> u32; r64(*const Ctx, u32) -> u64;
    r128(*const Ctx, u32, *mut u128); w8(*mut Ctx, u32, u8); w16(*mut Ctx, u32, u16); w32(*mut Ctx, u32, u32);
    w64(*mut Ctx, u32, u64); w128(*mut Ctx, u32, *const u128); tick(*mut Ctx, u32, u32) -> bool; none(*mut Ctx);
    word(*mut Ctx, u32); flag(*const Ctx) -> bool; factor(*const Ctx) -> f32; note(*const Ctx, f32);
    seen(*const Ctx, u32, u32); fpr(*mut Ctx, usize, u32);
}

static OPS: Ops = Ops {
    version: ABI_VERSION, size: std::mem::size_of::<Ops>() as u32,
    rb_slow: r8, rh_slow: r16, rw_slow: r32, rd_slow: r64, rq_slow: r128,
    wb_slow: w8, wh_slow: w16, ww_slow: w32, wd_slow: w64, wq_slow: w128,
    tick_front_slow: tick, syscall: none, breakpoint: none, unimplemented: word, unimplemented_call: word,
    unimplemented_jump: word, mmi: word, vu_macro: word, ffx_169: flag, ffx_169_fix: flag, ffx_169_fx: factor,
    fx169_note_camera: note, probe_read32: seen, probe_write32: w32, probe_fpr: fpr,
};

fn ctx() -> Ctx {
    let mut c = Ctx::new(&OPS, vec![0; 0x1000]);
    c.mem_fast_lim = 0x1000 - 15;
    c
}

#[test]
fn registers_keep_the_upper_half() {
    let mut c = ctx();
    c.gpr[3] = 0xAAAA_BBBB_CCCC_DDDD_1111_2222_3333_4444;
    c.set32(3, 0x8000_0001);
    assert_eq!(c.gpr[3], 0xAAAA_BBBB_CCCC_DDDD_FFFF_FFFF_8000_0001);
    c.set64(3, 5);
    assert_eq!(c.gpr[3], 0xAAAA_BBBB_CCCC_DDDD_0000_0000_0000_0005);
    c.set32(0, 7);
    c.set64(0, 7);
    c.set128(0, 7);
    assert_eq!(c.gpr[0], 0);
}

#[test]
fn memory_fast_and_slow() {
    let mut c = ctx();
    c.ww(16, 0x8182_8384);
    assert_eq!((c.lb(16), c.lbu(16), c.lh(18), c.lw(16)), (0xffff_ff84, 0x84, 0xffff_8182, 0x8182_8384));
    c.wq(0x37, 0x1234);
    assert_eq!(c.rq(0x30), 0x1234);
    c.set_vf_bits(1, c.rq(16));
    c.sqc2(1, 64);
    c.lqc2(2, 64);
    assert_eq!(c.vf_bits(2), c.rq(16));
    let before = SLOW.load(Relaxed);
    c.ww(0x7000_0000, 1);
    let _ = c.rq(0x7000_0000);
    let _ = c.lw(0x1000_0000);
    assert!(SLOW.load(Relaxed) >= before + 3);
}

#[test]
fn unaligned_words() {
    let mut c = ctx();
    for (i, b) in c.ram[0..16].iter_mut().enumerate() { *b = i as u8 + 1; }
    assert_eq!(c.ldr(3, 0) | c.ldl(10, 0), 0x0b0a_0908_0706_0504);
    c.sdr(19, 0x0102_0304_0506_0708);
    c.sdl(26, 0x0102_0304_0506_0708);
    assert_eq!(c.rd(16) >> 24, 0x04_0506_0708);
}

#[test]
fn ticks() {
    let mut c = ctx();
    c.tick_fast = true;
    c.steps_left = 10;
    assert!(c.tick_front(0x100, 4));
    assert_eq!((c.steps_left, c.pc), (6, 0x100));
    c.vbl_guard = 100;
    assert!(c.tick_front(0x104, 2));
    assert_eq!((c.steps_left, c.vbl_guard_blocks), (4, 2));
    // Slow: the stub returns false and nothing is consumed here.
    assert!(!c.tick_front(0x002d_f8f0, 1));
    assert!(!c.tick_front(0x108, 5));
    c.cd_read_done = true;
    assert!(!c.tick_front(0x0016_3710, 1));
    assert_eq!(c.steps_left, 4);
}

#[test]
fn arithmetic() {
    let mut c = ctx();
    c.mult(2, -3i32 as u32, 4);
    assert_eq!((c.u64(2), c.hi as u64), (-12i64 as u64, u64::MAX));
    c.div(7, 0);
    assert_eq!((c.lo as u64, c.hi as u64), (u64::MAX, 7));
    c.fpr[1] = 1.5f32.to_bits();
    c.fpr[2] = 0x7fff_ffff;
    c.fadd_s(3, 1, 1);
    assert_eq!(c.fbits(3), 3.0f32.to_bits());
    c.fmul_s(3, 2, 2);
    assert_eq!(c.fbits(3), PS2_FLOAT_MAX);
    assert!(c.fcmp_s(0x34, 1, 2));
    assert_eq!(c.fcr31 & (1 << 23), 1 << 23);
}

#[test]
fn optional_address() {
    let mut a = OptAddr::Some(4);
    assert_eq!(a.take().unwrap_or(9), 4);
    assert_eq!(a.take().unwrap_or(9), 9);
    assert_eq!(std::mem::size_of::<OptAddr>(), 8);
}

#[test]
fn memory_is_copied_with_the_context() {
    let mut a = ctx();
    a.ram[0] = 1;
    let mut b = a.clone();
    b.ram[0] = 2;
    assert_eq!((a.ram[0], b.ram[0]), (1, 2));
}

/// The Android application checks an update against the same number.
#[test]
fn the_application_knows_the_interface() {
    let java = include_str!("../../../android/java/org/openfayth/game/Engine.java");
    assert!(java.contains(&format!("static final int INTERFACE = {ABI_VERSION};")));
}
