//! The engine's services for the game code (table of `game_abi::Ops`).
//!
//! Every callback gets the pointer handed to a translated function: the `abi` field, first of a `repr(C)` [`Ctx`].

use crate::Ctx;
use game_abi::Ctx as Abi;

/// # Safety: `p` points to the `abi` field of a live `Ctx`, borrowed by nobody else.
#[inline(always)]
unsafe fn full<'a>(p: *mut Abi) -> &'a mut Ctx {
    &mut *(p as *mut Ctx)
}
#[inline(always)]
unsafe fn shared<'a>(p: *const Abi) -> &'a Ctx {
    &*(p as *const Ctx)
}

macro_rules! callbacks {
    ($($name:ident($c:ident : $kind:ident $(, $a:ident : $t:ty)*) $(-> $r:ty)? $body:block)*) => {$(
        unsafe extern "C-unwind" fn $name($c: callbacks!(@ptr $kind) $(, $a: $t)*) $(-> $r)? {
            let $c = callbacks!(@get $kind $c);
            $body
        }
    )*};
    (@ptr shared) => { *const Abi };
    (@ptr full) => { *mut Abi };
    (@get shared $c:ident) => { shared($c) };
    (@get full $c:ident) => { full($c) };
}

callbacks! {
    rb_slow(c: shared, a: u32) -> u8 { c.rb_slow(a) }
    rh_slow(c: shared, a: u32) -> u16 { c.rh_slow(a) }
    rw_slow(c: shared, a: u32) -> u32 { c.rw_slow(a) }
    rd_slow(c: shared, a: u32) -> u64 { c.rd_slow(a) }
    rq_slow(c: shared, a: u32, v: *mut u128) { v.write(c.rq_slow(a)) }
    wb_slow(c: full, a: u32, v: u8) { c.wb_slow(a, v) }
    wh_slow(c: full, a: u32, v: u16) { c.wh_slow(a, v) }
    ww_slow(c: full, a: u32, v: u32) { c.ww_slow(a, v) }
    wd_slow(c: full, a: u32, v: u64) { c.wd_slow(a, v) }
    wq_slow(c: full, a: u32, v: *const u128) { c.wq_slow(a, v.read()) }
    tick_front_slow(c: full, pc: u32, n: u32) -> bool { c.tick_front_slow(pc, n) }
    syscall(c: full) { c.syscall() }
    breakpoint(c: full) { c.breakpoint() }
    unimplemented(c: full, word: u32) { c.unimplemented(word) }
    unimplemented_call(c: full, addr: u32) { c.unimplemented_call(addr) }
    unimplemented_jump(c: full, addr: u32) { c.unimplemented_jump(addr) }
    mmi(c: full, word: u32) { c.mmi(word) }
    vu_macro(c: full, word: u32) { c.vu_macro(word) }
    ffx_169(_c: shared) -> bool { *crate::FFX_169 }
    ffx_169_fix(_c: shared) -> bool { *crate::FFX_169_FIX }
    ffx_169_fx(_c: shared) -> f32 { *crate::FFX_169_FX }
    fx169_note_camera(_c: shared, f: f32) { crate::fx169_note_camera(f) }
    probe_read32(_c: shared, _a: u32, _v: u32) {
        #[cfg(feature = "probes")]
        if crate::guard::active_value() {
            crate::guard::note_read(_a, _v);
        }
    }
    probe_write32(_c: full, _a: u32, _v: u32) {
        #[cfg(feature = "probes")]
        if crate::angletrace::active_value() {
            crate::angletrace::note_write(_c, _a, _v);
        }
    }
    probe_fpr(_c: full, _i: usize, _v: u32) {
        #[cfg(feature = "probes")]
        crate::f21trace::note_write_value(_c, _i, _v);
    }
}

pub static OPS: game_abi::Ops = game_abi::Ops {
    version: game_abi::ABI_VERSION,
    size: std::mem::size_of::<game_abi::Ops>() as u32,
    rb_slow,
    rh_slow,
    rw_slow,
    rd_slow,
    rq_slow,
    wb_slow,
    wh_slow,
    ww_slow,
    wd_slow,
    wq_slow,
    tick_front_slow,
    syscall,
    breakpoint,
    unimplemented,
    unimplemented_call,
    unimplemented_jump,
    mmi,
    vu_macro,
    ffx_169,
    ffx_169_fix,
    ffx_169_fx,
    fx169_note_camera,
    probe_read32,
    probe_write32,
    probe_fpr,
};
