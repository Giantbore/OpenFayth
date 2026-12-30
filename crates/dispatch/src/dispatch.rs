//! Dispatch by address (indirect calls and entry point).
//!
//! The table of the functions comes from the game code library.

use game_abi::{Entry, ExecuteModule, GameCode};
use ps2_rt::{Body, Ctx, OptAddr};
use std::sync::OnceLock;

/// Function of the table: translated (library) or interpreted by the engine.
#[derive(Clone, Copy)]
struct Function {
    start: u32,
    end: u32,
    f: Body,
}

struct Tables {
    /// Sorted by address.
    functions: Vec<Function>,
    title: Vec<Function>,
    execute_module: ExecuteModule,
}

static TABLES: OnceLock<Tables> = OnceLock::new();

fn tables() -> &'static Tables {
    TABLES.get().expect("dispatch::install was not called")
}

/// Takes the functions of the game code library. Once, before the first `call`.
///
/// # Safety
/// `code` must have passed the version checks (`abi_version`, `ctx_size`): its tables are then read as they are.
pub unsafe fn install(code: &'static GameCode) {
    let read = |entries: *const Entry, count: usize| {
        std::slice::from_raw_parts(entries, count)
            .iter()
            .map(|e| Function { start: e.start, end: e.end, f: e.f.map_or(Body::Native(crate::interpreted::execute_elf), Body::Game) })
            .collect()
    };
    let _ = TABLES.set(Tables {
        functions: read(code.functions, code.function_count),
        title: read(code.title, code.title_count),
        execute_module: code.execute_module,
    });
}

/// Modules translated in advance (in the library).
pub(crate) fn execute_module() -> ExecuteModule {
    tables().execute_module
}

/// Function of the overlay module present in RAM at `pc`, if known.
/// Several game modules load at the same address: the header
/// (pointer table) is checked before running the translation.
fn overlay(c: &Ctx, pc: u32) -> Option<Body> {
    if !(0x01b0_0000..0x01b0_1508).contains(&pc) {
        return None;
    }
    let word_value = |a: usize| u32::from_le_bytes([c.ram[a], c.ram[a + 1], c.ram[a + 2], c.ram[a + 3]]);
    let header = [0x01b0_0a08u32, 0x01b0_0b28, 0x01b0_0b30, 0x01b0_0b38, 0x01b0_0bf0];
    if header.iter().enumerate().any(|(k, &v)| word_value(0x01b0_0000 + 4 * k) != v) {
        return None;
    }
    let title = &tables().title;
    let i = title.partition_point(|e| e.start <= pc);
    if i == 0 || pc >= title[i - 1].end {
        return None;
    }
    Some(title[i - 1].f)
}


/// Root execution loop.
///
/// Each recompiled function stops as soon as a control transfer
/// leaves its body (`jr ra`, jump, call) by setting `c.jump`: the
/// loop resolves the target, including in the middle of another function
/// (`c.entry_pc`), which models coroutine returns
/// without stacking Rust frames.
/// Range [start, end) of the table entry that covers `pc`.
pub fn span(pc: u32) -> (u32, u32) {
    let funcs = &tables().functions;
    let i = funcs.partition_point(|e| e.start <= pc);
    if i == 0 { (0, 0) } else { (funcs[i - 1].start, funcs[i - 1].end) }
}

pub fn call(c: &mut Ctx, addr: u32) {
    c.call_fn = Some(call);
    let saved_entry = c.entry_pc.take();
    let saved_jump = c.jump.take();
    let mut pc = addr;
    loop {
        // Budget used up: stop dead (avoids the endless
        // `tick -> ra` loop).
        if c.steps_left == 0 { break; }
        c.calls += 1;
        // Short path: function already resolved (see `keep`).
        if !ps2_rt::ee_stats::active_value() {
            let e = c.dispatch_cache[case_cache(pc)];
            if e.address_value == pc && (!e.native || ffx_rewritten::active_value()) {
                c.entry_pc = if e.native { OptAddr::None } else { OptAddr::Some(pc) };
                e.f.run(c);
                match c.jump.take().get() {
                    Some(next) if next != 0 => { pc = next; continue; }
                    _ => break,
                }
            }
        }
        // `FFX_EE_STATS` partition perf14: the resolution below (tables,
        // index cache, readable/recompiled choice) is tagged CAT_DISPATCH;
        // each function body is re-tagged CAT_RECOMP before execution.
        // Without the variable: each setting only does a boolean test in
        // ps2-rt (`ee_stats_pose_category`), with no functional effect.
        //
        // perf17 (jal/turns counter): one more turn is counted here, and each
        // body exit is classified at the bottom of the turn (jal/tail/re-entry/
        // retour_ra/other/end, `ee_stats::class_output_turn`). Without the
        // variable: a single boolean test per turn, like the settings
        // above; the range of the executed function (FUNCS) is only read
        // if the counters are armed.
        let stats_actives = ps2_rt::ee_stats::active_value();
        if stats_actives {
            ps2_rt::ee_stats::note_turn_dispatch();
        }
        // Range [start, end) of the recompiled function executed this turn
        // (0,0 = unknown: readable/overlay, class AutreTransition/RetourRa).
        let mut start_function_exec = 0u32;
        let mut end_function_exec = 0u32;
        c.ee_stats_pose_category(ps2_rt::ee_stats::CAT_DISPATCH);
        // Readable version (crate ffx-rewritten) takes priority, at the exact entry.
        if let Some(f) = ffx_rewritten::replacement(pc) {
            c.entry_pc = OptAddr::None;
            c.ee_stats_pose_category(ps2_rt::ee_stats::CAT_RECOMP);
            keep(c, pc, Body::Native(f));
            f(c);
            if stats_actives {
                ps2_rt::ee_stats::note_output_turn(ps2_rt::ee_stats::class_output_turn(
                    start_function_exec, end_function_exec, c.u32(31), c.jump.get()));
            }
            match c.jump.take().get() {
                Some(next) if next != 0 => { pc = next; continue; }
                _ => break,
            }
        }
        c.entry_pc = OptAddr::Some(pc);
        let funcs = &tables().functions;
        let i = funcs.partition_point(|e| e.start <= pc);
        if i == 0 || pc >= funcs[i - 1].end {
            // Module loaded from disk at 0x01B00000 (title card).
            let module = overlay(c, pc)
                .or_else(|| crate::interpreted::contains_value(pc).then_some(Body::Native(crate::interpreted::execute_module)));
            if let Some(f) = module {
                c.ee_stats_pose_category(ps2_rt::ee_stats::CAT_RECOMP);
                f.run(c);
                if stats_actives {
                    ps2_rt::ee_stats::note_output_turn(ps2_rt::ee_stats::class_output_turn(
                        start_function_exec, end_function_exec, c.u32(31), c.jump.get()));
                }
                match c.jump.take().get() {
                    Some(next) if next != 0 => { pc = next; continue; }
                    _ => break,
                }
            }
            c.entry_pc = OptAddr::None;
            c.unimplemented_call(pc);
            let ra = c.u32(31);
            if stats_actives {
                // Resolution impossible: the dispatch sets pc=ra itself,
                // neither jal nor function return — class forced to Other.
                ps2_rt::ee_stats::note_output_turn(
                    ps2_rt::ee_stats::ClassOutputTurn::OtherTransition);
            }
            if ra == 0 || ra == pc { break; }
            pc = ra;
            continue;
        }
        if stats_actives {
            start_function_exec = funcs[i - 1].start;
            end_function_exec = funcs[i - 1].end;
        }
        c.ee_stats_pose_category(ps2_rt::ee_stats::CAT_RECOMP);
        let f = funcs[i - 1].f;
        keep(c, pc, f);
        f.run(c);
        if stats_actives {
            ps2_rt::ee_stats::note_output_turn(ps2_rt::ee_stats::class_output_turn(
                start_function_exec, end_function_exec, c.u32(31), c.jump.get()));
        }
        match c.jump.take().get() {
            Some(next) if next != 0 => pc = next,
            _ => break,
        }
    }
    c.entry_pc = saved_entry;
    c.jump = saved_jump;
}

#[inline(always)]
fn case_cache(pc: u32) -> usize {
    ((pc >> 2) as usize) & (ps2_rt::CACHE_CALLS - 1)
}

/// Stores in `Ctx::dispatch_cache` the function that answers `pc`, when this answer holds for the whole game:
/// neither a module loaded from disk (never came here), nor a conditional native function. Following calls avoid
/// the search in the table and the questions put to `ffx_rewritten`.
#[inline(never)]
fn keep(c: &mut Ctx, pc: u32, f: Body) {
    let native = match ffx_rewritten::fixed_replacement(pc) {
        ffx_rewritten::Replacement::Never => false,
        ffx_rewritten::Replacement::Fixed(_) if ffx_rewritten::active_value() => true,
        _ => return,
    };
    c.dispatch_cache[case_cache(pc)] = ps2_rt::CallResolved { address_value: pc, native, f };
}
