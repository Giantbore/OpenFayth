//! Switch for the 0x01B00000 modules translated in advance.
//!
//! Safety rule: a translation is only run at address `b` if the words in RAM are those of its template
//! (the internal address fields, ignored by the comparison, are read again in RAM by the translated code). The identity of the
//! module only serves to propose candidates; an identification error therefore cannot run another code.
//! With no conforming candidate: one interpreted block, then start again.
use maot_base::{STOP, DRAWING, UNKNOWN, WITHOUT_TICK};
use game_abi::{Ctx, Drawn, Interpret, OptAddr};
use std::cell::RefCell;

pub const START_VALUE: u32 = 0x01b0_0000;
pub const END: u32 = 0x01c0_0000;

pub struct Stencil {
    /// Position and length (in words) in `WORDS`.
    pub d: u32,
    pub n: u32,
    /// Positions read again in RAM, in `REREAD` (index << 1 | 1 if a jump target).
    pub r: u32,
    pub nr: u32,
    pub f: extern "C-unwind" fn(&mut Ctx, u32, u32) -> u64,
}

pub struct Module {
    /// Entry of the disk file table.
    pub cid: u16,
    /// Words 0x00, 0x04 and 0x1C of the header (never rewritten by the module).
    pub key_value: [u32; 3],
    /// Range in `INPUTS` (offset in words << 14 | template), sorted.
    pub d: u32,
    pub n: u32,
}

mod tables {
    use super::{Stencil, Module};
    include!("tables.rs");
}
use tables::{INPUTS, STENCILS, MODULES, WORDS, REREAD};

const CASES: usize = 1 << 12;

#[derive(Clone, Copy, Default)]
struct Function { b: u32, n: u32, g: u32 }

#[derive(Default)]
struct State {
    cache: Vec<Function>,
    current: usize,
    key_value: [u32; 3],
    candidates: Vec<u16>,
}

thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

/// Counters (diagnostic): translated blocks (function entries) and interpreted blocks.
pub static TRANSLATED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static INTERPRETERS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn count_item(c: &std::sync::atomic::AtomicU64) {
    use std::sync::atomic::Ordering::Relaxed;
    c.store(c.load(Relaxed) + 1, Relaxed);
}

fn word_value(t: &[u8], o: usize) -> u32 { u32::from_le_bytes([t[o], t[o + 1], t[o + 2], t[o + 3]]) }

/// Do the words in RAM at `b` match the template?
fn compliant(ram: &[u8], b: u32, g: &Stencil) -> bool {
    let (a, n, d) = (b as usize, 4 * g.n as usize, 4 * g.d as usize);
    let (Some(mem), Some(t)) = (ram.get(a..a + n), WORDS.get(d..d + n)) else { return false };
    let mut p = 0;
    for &r in &REREAD[g.r as usize..(g.r + g.nr) as usize] {
        let j = (r >> 1) as usize * 4;
        let mask_value = if r & 1 != 0 { 0xfc00_0000 } else { 0xffff_0000 };
        if mem[p..j] != t[p..j] || word_value(mem, j) & mask_value != word_value(t, j) { return false; }
        p = j + 4;
    }
    mem[p..] == t[p..]
}

/// Function of module `m` that covers `pc`, if RAM confirms it.
fn attempt(ram: &[u8], m: &Module, pc: u32) -> Option<Function> {
    let t = &INPUTS[m.d as usize..(m.d + m.n) as usize];
    let w = (pc - START_VALUE) >> 2;
    let i = t.partition_point(|&e| e >> 14 <= w);
    if i == 0 { return None; }
    let e = t[i - 1];
    let f = Function { b: START_VALUE + (e >> 14) * 4, n: STENCILS[(e & 0x3fff) as usize].n, g: e & 0x3fff };
    (w - (e >> 14) < f.n && compliant(ram, f.b, &STENCILS[f.g as usize])).then_some(f)
}

fn find_value(ram: &[u8], state_value: &mut State, pc: u32) -> Option<Function> {
    if state_value.cache.is_empty() { state_value.cache = vec![Function::default(); CASES]; }
    let k = (pc >> 2) as usize & (CASES - 1);
    let f = state_value.cache[k];
    if pc.wrapping_sub(f.b) < 4 * f.n && f.b <= pc && compliant(ram, f.b, &STENCILS[f.g as usize]) {
        // a shorter function may start between f.b and pc: the code is the same, the translation stays correct
        return Some(f);
    }
    let mut find = attempt(ram, &MODULES[state_value.current], pc);
    if find.is_none() {
        let base = START_VALUE as usize;
        let key_value = [word_value(ram, base), word_value(ram, base + 4), word_value(ram, base + 28)];
        if key_value != state_value.key_value {
            state_value.key_value = key_value;
            state_value.candidates = (0..MODULES.len()).filter(|&i| MODULES[i].key_value == key_value).map(|i| i as u16).collect();
        }
        for &i in &state_value.candidates {
            find = attempt(ram, &MODULES[i as usize], pc);
            if find.is_some() { state_value.current = i as usize; break; }
        }
    }
    if let Some(f) = find { state_value.cache[k] = f; }
    find
}

/// Disk numbers of the modules whose header matches the RAM (diagnostic).
pub fn module_current() -> u16 { STATE.with(|e| MODULES[e.borrow().current].cid) }

/// Runs from `c.entry_pc` up to the first address outside the modules (same rules as `interpreted.rs`).
/// `drawn`: drawing function taken by the native engine; `block_value`: interprets one block and returns (continuation, jump).
pub extern "C-unwind" fn execute(c: &mut Ctx, drawn: Drawn, block_value: Interpret) {
    let in_value = |pc: u32| (START_VALUE..END).contains(&pc) && pc & 3 == 0;
    let mut pc = c.entry_pc.take().unwrap_or(START_VALUE);
    if in_value(pc) && drawn(c, pc) { pc = c.u32(31); }
    let mut tick = true;
    // Last function checked: reused as long as we have not left it (no other code has run).
    let mut here_value = Function::default();
    while in_value(pc) {
        if tick && !c.tick_front(pc, 1) { pc = c.u32(31); break; }
        tick = true;
        if !(pc >= here_value.b && pc - here_value.b < 4 * here_value.n) {
            here_value = STATE.with(|e| find_value(&c.ram, &mut e.borrow_mut(), pc)).unwrap_or_default();
        }
        let mut r = if here_value.n != 0 {
            count_item(&TRANSLATED);
            (STENCILS[here_value.g as usize].f)(c, here_value.b, (pc - here_value.b) >> 2)
        } else {
            UNKNOWN | pc as u64
        };
        if r & UNKNOWN != 0 {
            count_item(&INTERPRETERS);
            here_value = Function::default();
            let game_abi::Block { next: next_here, jump: jump_value } = block_value(c, r as u32);
            // fall-through outside the module or jump: the flag alone distinguishes the two
            r = next_here as u64 | if jump_value { DRAWING } else { 0 };
        }
        pc = r as u32;
        if r & (DRAWING | WITHOUT_TICK | STOP) != 0 {
            if r & STOP != 0 { break; }
            if r & WITHOUT_TICK != 0 { tick = false; here_value = Function::default(); }
            if r & DRAWING != 0 {
                // another code may have run: re-check after a call taken by the native engine
                if in_value(pc) && drawn(c, pc) { pc = c.u32(31); here_value = Function::default(); }
                else if pc.wrapping_sub(here_value.b) >= 4 * here_value.n { here_value = Function::default(); }
            }
        }
    }
    c.jump = OptAddr::Some(pc);
}
