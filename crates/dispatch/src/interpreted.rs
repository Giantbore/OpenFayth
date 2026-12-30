//! Runs the logic of the modules loaded from disk at 0x01B00000 (584 combat spells and effects).
//!
//! Role: these modules are not in the game executable, so they are not translated in advance;
//! without them the combat waits forever.
//! Inputs: registers and RAM (`Ctx`), start address. Outputs: game state; `c.jump` = continuation outside the module.
//! Origin: same rules as `ps2-emit` (generated table `interpreted_ops.rs`). Each instruction is decoded once;
//! a word changed in RAM (another module loaded) is decoded again.
use crate::interpreted_ops::{operation, Op};
use game_abi::Block;
use ps2_rt::{Ctx, OptAddr};
use r5900::{decode_at, Flow, Insn};
use std::cell::RefCell;

pub const START_VALUE: u32 = 0x01b0_0000;
pub const END: u32 = 0x01c0_0000;

/// Direct cache of decoded instructions (power of 2): covers 128 KiB of code.
const CASES: usize = 1 << 15;

#[derive(Clone, Copy)]
struct Step { insn: Insn, op: Op }

thread_local! { static STEP: RefCell<Vec<Option<Step>>> = const { RefCell::new(Vec::new()) }; }

#[inline]
fn read_data(c: &Ctx, cache: &mut [Option<Step>], pc: u32) -> Step {
    let a = pc as usize;
    let word_value = u32::from_le_bytes([c.ram[a], c.ram[a + 1], c.ram[a + 2], c.ram[a + 3]]);
    let k = (pc >> 2) as usize & (CASES - 1);
    if let Some(p) = cache[k] { if p.insn.word == word_value && p.insn.addr == pc { return p; } }
    let insn = decode_at(word_value, pc);
    let p = Step { op: operation(&insn), insn };
    cache[k] = Some(p);
    p
}

fn condition(c: &mut Ctx, i: &Insn) -> bool {
    let (rs, rt) = (i.rs as usize, i.rt as usize);
    match i.mnemonic.trim_end_matches('l') {
        "beq" => c.u64(rs) == c.u64(rt),
        "bne" => c.u64(rs) != c.u64(rt),
        "blez" => c.i64(rs) <= 0,
        "bgtz" => c.i64(rs) > 0,
        "bltz" | "bltza" => c.i64(rs) < 0,
        "bgez" | "bgeza" => c.i64(rs) >= 0,
        "bc1f" => c.fcr31 & (1 << 23) == 0,
        "bc1t" => c.fcr31 & (1 << 23) != 0,
        "bc2f" => !c.vu_cond(),
        "bc2t" => c.vu_cond(),
        _ => false,
    }
}

/// Instructions from `pc` up to the first control transfer, delay slot included.
#[inline]
fn transfer(c: &mut Ctx, cache: &mut [Option<Step>], mut pc: u32, contains_value: &impl Fn(u32) -> bool) -> (u32, bool) {
    loop {
        let p = read_data(c, cache, pc);
        let i = &p.insn;
        if !i.is_control_flow() {
            (p.op)(c, i);
            pc += 4;
            if !contains_value(pc) { return (pc, false); }
            continue;
        }
        // The condition and the target are read before the next instruction ("delay slot").
        let next_here = pc + 8;
        let mut done_value = true;
        let target_value = match i.flow {
            Flow::Branch { likely, link } => {
                let taken = condition(c, i);
                if link { c.set32(31, next_here); }
                done_value = taken || !likely;
                if taken { i.target } else { next_here }
            }
            Flow::Jump { link } => { if link { c.set32(31, next_here); } i.target }
            Flow::Indirect { link } => { let t = c.u32(i.rs as usize); if link { c.set32(i.rd as usize, next_here); } t }
            // `jr $ra`: return, same transfer as the translated code (the game switches task through this register).
            Flow::Return => c.u32(31),
            Flow::Trap => {
                return (match i.mnemonic {
                    "eret" => c.eret(),
                    "syscall" => { c.pc = pc; c.syscall(); pc + 4 }
                    "break" => { c.breakpoint(); pc + 4 }
                    _ => { c.trap(i.word); pc + 4 }
                }, false);
            }
            Flow::Next => unreachable!(),
        };
        if done_value { let q = read_data(c, cache, pc + 4); (q.op)(c, &q.insn); }
        return (target_value, matches!(i.flow, Flow::Jump { .. } | Flow::Indirect { .. }));
    }
}

pub fn contains_value(pc: u32) -> bool { (START_VALUE..END).contains(&pc) && pc & 3 == 0 }

/// Runs from `c.entry_pc` up to the first address outside the module.
pub fn execute(c: &mut Ctx) { execute_span(c, START_VALUE, END); }

fn execute_span(c: &mut Ctx, start_data: u32, end_value: u32) {
    let contains_value = |pc: u32| (start_data..end_value).contains(&pc) && pc & 3 == 0;
    let mut pc = c.entry_pc.take().unwrap_or(start_data);
    // A nested call (C callback) resumes its own cache: it is set aside for the duration of the run.
    let mut cache = STEP.with(|p| std::mem::take(&mut *p.borrow_mut()));
    if cache.is_empty() { cache = vec![None; CASES]; }
    // Drawing function called by the game itself (callback, task): drawn by the native engine.
    let drawn = |c: &mut Ctx, target_value: u32| contains_value(target_value) && drawn(c, target_value);
    if drawn(c, pc) { pc = c.u32(31); }
    'block_value: while contains_value(pc) {
        if !c.tick_front(pc, 1) { pc = c.u32(31); break; }
        let (next_here, jump_value) = transfer(c, &mut cache, pc, &contains_value);
        // Calls and terminal jumps: `$ra` already carries the return address.
        pc = if jump_value && drawn(c, next_here) { c.u32(31) } else { next_here };
    }
    STEP.with(|p| *p.borrow_mut() = cache);
    c.jump = OptAddr::Some(pc);
}

/// Modules translated in advance (crate `modules_aot`); the interpreter only handles the blocks without translation.
/// `FFX_MODULES_AOT=0`: interpret everything (comparison).
pub fn execute_module(c: &mut Ctx) {
    static AOT: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("FFX_MODULES_AOT").map_or(true, |v| v != "0"));
    if *AOT {
        // The pointer keeps the provenance of the whole context: the callbacks rely on it.
        let abi = unsafe { &mut *(c as *mut Ctx as *mut game_abi::Ctx) };
        crate::dispatch::execute_module()(abi, drawn_call, block_call)
    } else {
        execute(c)
    }
}

fn drawn(c: &mut Ctx, target_value: u32) -> bool {
    ps2_rt::active_engine() && ffx_rewritten::engine_hooks::function_module(c, target_value)
}

/// `drawn` and `one_block` as the library calls them.
extern "C-unwind" fn drawn_call(c: &mut game_abi::Ctx, target_value: u32) -> bool {
    // SAFETY: the library hands back the context `execute_module` gave it, first field of `Ctx`.
    drawn(unsafe { &mut *(c as *mut game_abi::Ctx as *mut Ctx) }, target_value)
}

extern "C-unwind" fn block_call(c: &mut game_abi::Ctx, pc: u32) -> Block {
    // SAFETY: as above.
    let (next, jump) = one_block(unsafe { &mut *(c as *mut game_abi::Ctx as *mut Ctx) }, pc);
    Block { next, jump }
}

/// Interprets from `pc` up to the first transfer included (or the end of the range), without tick.
/// Output: the next address, and true if it is a `j`/`jal`/`jr`/`jalr` (target to propose to the native engine).
pub fn one_block(c: &mut Ctx, pc: u32) -> (u32, bool) {
    let mut cache = STEP.with(|p| std::mem::take(&mut *p.borrow_mut()));
    if cache.is_empty() { cache = vec![None; CASES]; }
    let r = transfer(c, &mut cache, pc, &contains_value);
    STEP.with(|p| *p.borrow_mut() = cache);
    r
}

/// Entry points located in the middle of a translated function, with no translation at their address (48 cases, `outils/gen_entrees.py`).
pub fn execute_elf(c: &mut Ctx) {
    let pc = c.entry_pc.unwrap_or(0);
    let (a, b) = crate::dispatch::span(pc);
    execute_span(c, a, b);
}
