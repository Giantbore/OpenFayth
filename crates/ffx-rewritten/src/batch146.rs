//! Functions of the frame loop, the camera and game control (batch 146).
//!
//! Each function is the readable translation of the `ps2-emit` code (original address
//! and end given at the head of its documentation). The conventions are those of
//! `main_loop.rs` / `leaf_functions.rs`: `regs::call` for a `jal`, `c.jump = Some(...)`
//! for a `j` (tail call, `ra` unchanged), `regs::return_value` for `jr ra`.
//! The unobservable temporary registers (v1, a0..a3, t0..t9) are reproduced
//! only when they serve as arguments to a call.

use crate::regs::*;
use crate::{Ctx, Rewritten};

// --- Memory addresses ---------------------------------------------------------

/// Counter/index read by FUN_0011d888 (word 0x00307f50).
const STATE_IMAGE_CURRENT: u32 = 0x0030_7f50;
/// Base of the camera table read by FUN_00173ab8.
const BASE_TABLE_CAMERA: u32 = 0x0060_7620;
/// Transition byte flag (FUN_001632b0): 0x00310000 - 0x21ac.
const FLAG_TRANSITION_BYTE: u32 = 0x0030_de24;
/// Two script bytes (FUN_00160978): 0x00590000 + 0x1f48 / 0x1f49.
const FLAG_SCRIPT_ACTIVE: u32 = 0x0059_1f48;
const SCRIPT_STATE: u32 = 0x0059_1f49;
/// Word set to zero by FUN_001acfd8 (0x00660000 - 0xc0).
const WORD_STATE_65FF40: u32 = 0x0065_ff40;
/// Fixed address passed in a0 by FUN_001acfd8 (0x00310000 + 0x72f0).
const CONTEXT_3172F0: u32 = 0x0031_72f0;
/// Counter and reset delay (FUN_001044d8).
const COUNTER_DELAY_57DA90: u32 = 0x0057_da90;
const REMAINING_DELAY_57DA94: u32 = 0x0057_da94;
/// State table indexed by a byte (FUN_00160828): 0x00790000 - 0x2760.
const BASE_STATES_78D8C8: u32 = 0x0078_d8c8;

// --- Addresses of the called functions (jal / j) --------------------------------

const FN_PROCESS_IMAGE: u32 = 0x002d_bf78;
const FN_SCRIPT_124C68: u32 = 0x0012_4c68;
const FN_SCRIPT_143330: u32 = 0x0014_3330;
const FN_SCRIPT_14C550: u32 = 0x0014_c550;
const FN_SCRIPT_298438: u32 = 0x0029_8438;
const FN_TRANSITION_20D540: u32 = 0x0020_d540;
const FN_OUTPUT_160698: u32 = 0x0016_0698;
const FN_OUTPUT_198F38: u32 = 0x0019_8f38;
const FN_OUTPUT_198F60: u32 = 0x0019_8f60;
const FN_SCRIPT_1CCB80: u32 = 0x001c_cb80;
const FN_OUTPUT_1CEC98: u32 = 0x001c_ec98;
const FN_STATE_2D62E8: u32 = 0x002d_62e8;
const FN_STATE_2D8518: u32 = 0x002d_8518;
const FN_STATE_2D8560: u32 = 0x002d_8560;
const FN_OUTPUT_104358: u32 = 0x0010_4358;
const FN_OUTPUT_161DA0: u32 = 0x0016_1da0;
const FN_OUTPUT_161040: u32 = 0x0016_1040;
const FN_LOOPING_1C7090: u32 = 0x001c_7090;

pub static TABLE: &[Rewritten] = &[
    Rewritten { address_value: 0x0011_d888, name_value: "process_image_current", f: process_image_current },
    Rewritten { address_value: 0x0017_3ab8, name_value: "read_value_camera", f: read_value_camera },
    Rewritten { address_value: 0x0013_a278, name_value: "script_124c68", f: script_124c68 },
    Rewritten { address_value: 0x0014_e700, name_value: "chain_scripts_14e700", f: chain_scripts_14e700 },
    Rewritten { address_value: 0x0029_84f8, name_value: "script_298438_with", f: script_298438_with },
    Rewritten { address_value: 0x0016_32b0, name_value: "trigger_transition_if_flag", f: trigger_transition_if_flag },
    Rewritten { address_value: 0x0016_0978, name_value: "active_output_160698", f: active_output_160698 },
    Rewritten { address_value: 0x0019_4780, name_value: "active_output_198f38", f: active_output_198f38 },
    Rewritten { address_value: 0x0019_47b0, name_value: "active_output_198f60", f: active_output_198f60 },
    Rewritten { address_value: 0x001a_cfd8, name_value: "prepare_script_1ccb80", f: prepare_script_1ccb80 },
    Rewritten { address_value: 0x001d_fce8, name_value: "chain_states_2d62e8_2d8518", f: chain_states_2d62e8_2d8518 },
    Rewritten { address_value: 0x0010_44d8, name_value: "count_a_countdown_and_output", f: count_a_countdown_and_output },
    Rewritten { address_value: 0x0016_0828, name_value: "chosen_output_per_state_script", f: chosen_output_per_state_script },
    Rewritten { address_value: 0x001c_a998, name_value: "loop_31_calls_1c7090", f: loop_31_calls_1c7090 },
    Rewritten { address_value: 0x001c_ee68, name_value: "finish_session_cee68", f: finish_session_cee68 },
    Rewritten { address_value: 0x0011_8008, name_value: "repair_five_arguments", f: prepare_five_arguments },
    Rewritten { address_value: 0x0014_7e68, name_value: "read_pad_six_times", f: read_pad_six_times },
    Rewritten { address_value: 0x001d_c888, name_value: "fill_dix_eight_inputs", f: fill_dix_eight_inputs },
    Rewritten { address_value: 0x0010_b978, name_value: "initialise_zone_then_call", f: initialise_zone_then_call },
    Rewritten { address_value: 0x0010_d648, name_value: "process_zone_10d648", f: process_zone_10d648 },
    Rewritten { address_value: 0x002e_c440, name_value: "prepare_call_2ed008", f: prepare_call_2ed008 },
    Rewritten { address_value: 0x001d_2258, name_value: "traversal_31_inputs_1d2258", f: traversal_31_inputs_1d2258 },
    Rewritten { address_value: 0x001d_af28, name_value: "count_inputs_actives_1daf28", f: count_inputs_actives_1daf28 },
    Rewritten { address_value: 0x001b_4940, name_value: "mark_inputs_1b4940", f: mark_inputs_1b4940 },
    Rewritten { address_value: 0x002e_f240, name_value: "record_block_2ef240", f: record_block_2ef240 },
    Rewritten { address_value: 0x001a_e9b8, name_value: "met_a_day_state_camera", f: met_a_day_state_camera },
    Rewritten { address_value: 0x002f_0008, name_value: "record_block_2f0008", f: record_block_2f0008 },
    Rewritten { address_value: 0x002d_d0c0, name_value: "copy_four_blocks_16_bytes", f: copy_four_blocks_16_bytes },
    Rewritten { address_value: 0x0010_f060, name_value: "copy_block_and_calls", f: copy_block_and_calls },
    Rewritten { address_value: 0x001d_8430, name_value: "traversal_list_states_1d8430", f: traversal_list_states_1d8430 },
];

/// `FUN_0011d888` @ 0x0011d888..0x0011d89c — processes the current image.
///
/// - Inputs: none (the MIPS arguments are overwritten).
/// - Output: tail call to 0x002dbf78 with a0 = word 0x00307f50,
///   a1 = a2 = 0; `ra` is left as is (`j` jump, not `jal`).
/// - Origin: frame loop library (d1).
pub fn process_image_current(c: &mut Ctx) {
    let image = c.lw(STATE_IMAGE_CURRENT);
    c.set32(A0, image);
    c.set32(A1, 0);
    c.set32(A2, 0);
    c.jump = ps2_rt::OptAddr::Some(FN_PROCESS_IMAGE);
}

/// `FUN_00173ab8` @ 0x00173ab8..0x00173ad0 — reads a word of the camera table.
///
/// - Inputs: none.
/// - Output: v0 = `lw(0x00607620)` (address built by `lui`/`addu`).
/// - Origin: camera/projection (d1). The `lw` is in the delay slot
///   of the `jr ra`: it is executed in all cases.
pub fn read_value_camera(c: &mut Ctx) {
    return_value_value(c, c.lw(BASE_TABLE_CAMERA));
}

/// `FUN_0013a278` @ 0x0013a278..0x0013a294 — runs script 0x00124c68.
///
/// - Inputs: none; no argument is modified.
/// - Output: return to the caller after the script; v0 = residual value of the script.
/// - Origin: script dispatcher (d2). The saving of `ra` on the stack is
///   reproduced by `regs::call` (dead stack not compared by the bench).
pub fn script_124c68(c: &mut Ctx) {
    call(c, FN_SCRIPT_124C68);
    return_value(c);
}

/// `FUN_0014e700` @ 0x0014e700..0x0014e71c — two scripts in a chain.
///
/// - Inputs: none.
/// - Output: `jal 00143330`, then tail call `j 0014c550` with the restored `ra`
///   (hence the `ra` of this function's caller).
/// - Origin: script event handling (d2).
pub fn chain_scripts_14e700(c: &mut Ctx) {
    call(c, FN_SCRIPT_143330);
    c.jump = ps2_rt::OptAddr::Some(FN_SCRIPT_14C550);
}

/// `FUN_002984f8` @ 0x002984f8..0x00298514 — script 0x00298438 with a1 = 1.
///
/// - Inputs: a0 passed as is.
/// - Output: v0 = result of the script; `ra` and `sp` restored.
/// - Origin: IOP/SIF (d2). `addiu a1,zero,1` is in the delay slot of the `jal`.
pub fn script_298438_with(c: &mut Ctx) {
    c.set32(A1, 1);
    call(c, FN_SCRIPT_298438);
    return_value(c);
}

/// `FUN_001632b0` @ 0x001632b0..0x001632d8 — transition if a flag is set.
///
/// - Inputs: none. Signed byte 0x0030de24.
/// - Output: if the byte is non-zero, `jal 0020d540` then return; otherwise direct
///   return. v0 = residual value of the optional call.
/// - Reproduced trap: `sd ra,0(sp)` is in the delay slot of the `beq`:
///   it is executed ONLY when the branch is NOT taken. When the flag
///   is 0, the following `ld ra,0(sp)` therefore reads the previous contents of the stack.
/// - Origin: image transitions (d2).
pub fn trigger_transition_if_flag(c: &mut Ctx) {
    // `lui v0,0x0031` initialises v0 before any test.
    c.set32(V0, 0x0031_0000);
    let flag = c.lb(FLAG_TRANSITION_BYTE);
    let sp = c.u32(SP).wrapping_sub(16);
    c.set32(SP, sp);
    if flag != 0 {
        c.wd(sp, c.u64(RA));
        call(c, FN_TRANSITION_20D540);
    }
    // `ld ra,0(sp)`: in the "flag = 0" case, reads the dead stack.
    let ra_save = c.ld(sp);
    c.set32(RA, ra_save as u32);
    c.set32(SP, sp.wrapping_add(16));
    return_value(c);
}

/// `FUN_00160978` @ 0x00160978..0x001609a4 — activates the exit 0x00160698.
///
/// - Inputs: two bytes 0x00591f48 and 0x00591f49 (the latter read signed).
/// - Output: jump `j 00160698` if the first byte is non-zero AND the second
///   is >= 0; otherwise return. `ra` unchanged (jump, not call).
/// - Origin: script/dialogue state (d2).
pub fn active_output_160698(c: &mut Ctx) {
    // `lui v0,0x0059` is executed even when the return is direct.
    c.set32(V0, 0x0059_0000);
    if c.lb(FLAG_SCRIPT_ACTIVE) != 0 && c.lb(SCRIPT_STATE) as i32 >= 0 {
        c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_160698);
    } else {
        return_value(c);
    }
}

/// `FUN_00194780` @ 0x00194780..0x001947ac — activates the exit 0x00198f38.
///
/// - Inputs: none; pointer 0x003136d0 then the word it points to.
/// - Output: jump `j 00198f38` if the pointer and the word it points to are non-zero.
/// - Origin: interface/menus (d2).
pub fn active_output_198f38(c: &mut Ctx) {
    let pointer = c.lw(0x0031_36d0);
    c.set32(V0, pointer);
    if pointer != 0 {
        let word_value = c.lw(pointer);
        c.set32(V0, word_value);
        if word_value != 0 {
            c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_198F38);
            return;
        }
    }
    return_value(c);
}

/// `FUN_001947b0` @ 0x001947b0..0x001947dc — activates the exit 0x00198f60.
///
/// - Same logic as `active_output_198f38`, with a different target.
/// - Origin: interface/menus (d2).
pub fn active_output_198f60(c: &mut Ctx) {
    let pointer = c.lw(0x0031_36d0);
    c.set32(V0, pointer);
    if pointer != 0 {
        let word_value = c.lw(pointer);
        c.set32(V0, word_value);
        if word_value != 0 {
            c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_198F60);
            return;
        }
    }
    return_value(c);
}

/// `FUN_001acfd8` @ 0x001acfd8..0x001ad004 — prepares a script then chains.
///
/// - Inputs: none; a0/a1 are rewritten for the call.
/// - Effect: word 0x0065ff40 = 0.
/// - Output: `jal 001ccb80(a0 = 0x003172f0, a1 = 0x2148)`, then tail
///   call `j 001cec98` with the caller's `ra` restored.
/// - Origin: text/transition script (d2).
pub fn prepare_script_1ccb80(c: &mut Ctx) {
    c.ww(WORD_STATE_65FF40, 0);
    c.set32(A0, CONTEXT_3172F0);
    c.set32(A1, 0x2148);
    call(c, FN_SCRIPT_1CCB80);
    c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_1CEC98);
}

/// `FUN_001dfce8` @ 0x001dfce8..0x001dfd1c — chains three state routines.
///
/// - Inputs: none.
/// - Outputs/steps: `s0 = v0` after `jal 002d62e8`; `jal 002d8518(a0 = s0)`;
///   tail call `j 002d8560(a0 = s0)` with `ra`/`s0` restored.
/// - Origin: game state machine (d2).
pub fn chain_states_2d62e8_2d8518(c: &mut Ctx) {
    call(c, FN_STATE_2D62E8);
    // `s0` serves as a temporary in the original, but it is restored before the
    // return: a local Rust variable is used, observably identical.
    let state_value = c.u64(V0);
    c.set64(A0, state_value);
    call(c, FN_STATE_2D8518);
    c.set64(A0, state_value);
    c.jump = ps2_rt::OptAddr::Some(FN_STATE_2D8560);
}

/// `FUN_001044d8` @ 0x001044d8..0x00104518 — countdown and exit.
///
/// - Inputs: a0 = value to write into 0x0057da94 when 0x0057da90 is non-zero.
/// - Effects: 0x0057da90 = 0; 0x0057da94 = a0 + 30 then decremented.
/// - Output: jump `j 00104358` when the count reaches zero, return otherwise.
/// - Origin: frame timer (d2).
pub fn count_a_countdown_and_output(c: &mut Ctx) {
    if c.lw(COUNTER_DELAY_57DA90) != 0 {
        c.ww(REMAINING_DELAY_57DA94, 30);
    }
    let remaining = c.lw(REMAINING_DELAY_57DA94);
    c.ww(COUNTER_DELAY_57DA90, 0);
    if remaining != 0 {
        let new_value = remaining.wrapping_sub(1);
        c.ww(REMAINING_DELAY_57DA94, new_value);
        c.set32(V0, new_value); // `addiu v0,v0,-1` (delay slot of the `beq`)
        if new_value == 0 {
            c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_104358);
            return;
        }
    } else {
        c.set32(V0, 0); // the `lw` had loaded 0
    }
    return_value(c);
}

/// `FUN_00160828` @ 0x00160828..0x00160868 — `chr_texanim_main`: moves the painted eyes and expressions of a character.
///
/// - Inputs: a0 = entry of the table, 48 bytes each (the three-operand `mult` also writes its product to a register).
/// - Output: `j 00161da0` if the version of the entry (byte 13) is 0, `j 00161040` if it is 1,
///   return otherwise. The jumps are tail calls (`ra` unchanged).
pub fn chosen_output_per_state_script(c: &mut Ctx) {
    // `addiu v0,zero,1` is in the delay slot of the `beq`: v0 = 1.
    c.set32(V0, 1);
    let state_value = c.lb(BASE_STATES_78D8C8.wrapping_add(c.u32(A0).wrapping_mul(48)).wrapping_add(13));
    if state_value == 0 {
        c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_161DA0);
    } else if state_value == 1 {
        c.jump = ps2_rt::OptAddr::Some(FN_OUTPUT_161040);
    } else {
        return_value(c);
    }
}

/// `FUN_001ca998` @ 0x001ca998..0x001ca9d8 — 31 calls to 0x001c7090.
///
/// - Inputs: none; a0 = index 0..30, a1 = 1 on each call.
/// - Effects: none (the saved registers s0 and ra are restored).
/// - Output: v0 = 0 (loaded by the original just before the last `bne`).
/// - Origin: table initialisation (d2).
pub fn loop_31_calls_1c7090(c: &mut Ctx) {
    for index in 0..31u32 {
        c.set32(A0, index);
        c.set32(A1, 1);
        call(c, FN_LOOPING_1C7090);
    }
    // `slti v0,s0,31` is 0 at loop exit: this is the observable v0.
    c.set32(V0, 0);
    return_value(c);
}

/// `FUN_001cee68` @ 0x001cee68..0x001ceeb4 — ends an active session.
///
/// - Inputs: none. Step 0x00662624 (word).
/// - Output: if this word is non-zero: `jal 00297d30`, then
///   `jal 0011d590(a0 = word, a1 = 5)`, clearing of the words 0x00662624 and
///   0x0031737c; otherwise no call. v0 = result of the second call (or residual).
/// - Origin: session management (d2).
pub fn finish_session_cee68(c: &mut Ctx) {
    let session = c.lw(0x0066_2624);
    if session != 0 {
        call(c, 0x0029_7d30);
        // The original re-reads the word AFTER the first call (possible delay/effect).
        c.set32(A0, c.lw(0x0066_2624));
        c.set32(A1, 5);
        call(c, 0x0011_d590);
        c.ww(0x0066_2624, 0);
        c.ww(0x0031_737c, 0);
        c.set32(V0, 0x0031_0000);
    } else {
        c.set32(V0, 0);
    }
    return_value(c);
}

/// `FUN_00118008` @ 0x00118008..0x00118058 — prepares five arguments and chains.
///
/// - Inputs: a0 = block of three bytes, a1 = fourth argument.
/// - Steps: `jal 0011d998(a0=byte[1], a1=byte[2], a2=byte[3], a3=a1)`;
///   `jal 0011d968(a0=70)`; `jal 0011e100(a0=0, a1=0)`; then tail call
///   `j 0011e100(a0 = word 0x00307f40, a1 = word 0x00307f44)`.
/// - Origin: frame loop / gamepad (d2).
pub fn prepare_five_arguments(c: &mut Ctx) {
    let block_value = c.u64(A0);
    let fourth = c.u64(A1);
    c.set32(A2, c.lbu(block_value as u32 + 3));
    c.set32(A0, c.lbu(block_value as u32 + 1));
    c.set32(A1, c.lbu(block_value as u32 + 2));
    c.set64(A3, fourth);
    call(c, 0x0011_d998);
    c.set32(A0, 70);
    call(c, 0x0011_d968);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, 0x0011_e100);
    c.set32(A0, c.lw(0x0030_7f40));
    c.set32(A1, c.lw(0x0030_7f44));
    c.jump = ps2_rt::OptAddr::Some(0x0011_e100);
}

/// `FUN_00147e68` @ 0x00147e68..0x00147edc — reads the gamepad six times.
///
/// - Inputs: none.
/// - Output: v0 = 1 if `jal 001244c0` returned non-zero (or if the result
///   of each read stays zero), 0 otherwise (register s2 of the original).
/// - Steps: `jal 001244c0`; if its result is zero, six reads
///   `jal 002d28e8(a0=0, a1=0, a2=-1-i, a3=0)`, with XOR 0x090f on v0 at
///   each read (behaviour of the recompiled code, including the `movz`).
/// - Origin: gamepad (d2).
pub fn read_pad_six_times(c: &mut Ctx) {
    call(c, 0x0012_44c0);
    if c.u64(V0) != 0 {
        return_value(c);
        return;
    }
    let mut result = 1u64;
    let mut counter = 0i64;
    let mut value = u64::MAX; // `addiu s1,zero,-1` sign-extended.
    for _ in 0..6 {
        counter += 1;
        c.set64(A2, value);
        c.set64(A0, 0);
        c.set64(A1, 0);
        call(c, 0x002d_28e8);
        let lu = c.u64(V0) ^ 0x090f;
        c.set64(V0, lu);
        // `movz s2,zero,v0` decoded by ps2-emit as an inverted test.
        if lu != 0 {
            result = 0;
        }
        value = value.wrapping_sub(1);
    }
    let _ = counter; // `slti s0,6`: final v0 = s2, the counter is not observable.
    c.set64(V0, result);
    return_value(c);
}

/// `FUN_001dc888` @ 0x001dc888..0x001dc968 — fills 18 entries of a table.
///
/// - Inputs: none. Start table 0x0031fbf0, destination table
///   starts at 0x0031fc70 (step of 4 bytes).
/// - Steps: for i = 0..17: `jal 001b4288(a4 = i)`, choice of a value
///   according to the bytes/words of the entry, write into the destination table,
///   then `jal 001bf6c0` if the entry's byte 0 is non-zero.
/// - Output: v0 = 0; `s0..s7` and `ra` restored.
/// - Origin: initialisation of a game table (d2).
pub fn fill_dix_eight_inputs(c: &mut Ctx) {
    const TABLE_INPUTS: u32 = 0x0031_fbf0;
    const TABLE_OUTPUTS: u32 = 0x0031_fc70;
    for i in 0..18u64 {
        c.set64(A0, i);
        call(c, 0x001b_4288);
        let input_pointer = c.u64(V0);
        let output_address = TABLE_OUTPUTS.wrapping_add((i as u32) << 2);
        let value = if c.lb(TABLE_INPUTS.wrapping_add(i as u32).wrapping_add(0x24)) == 0 {
            c.lw(output_address.wrapping_sub(0x48))
        } else {
            let mask_value = c.lw(input_pointer as u32 + 0x0a8c) & 0x00ff_ffff;
            if mask_value == 0 {
                c.lb(TABLE_INPUTS.wrapping_add(i as u32)) as u32
            } else {
                c.lw(output_address.wrapping_sub(0x48))
            }
        };
        c.ww(output_address, value);
        let flag = c.lb(TABLE_INPUTS.wrapping_add(i as u32));
        if flag != 0 {
            c.set64(A0, i);
            c.set64(A1, 0);
            call(c, 0x001b_f6c0);
        }
    }
    // Original delay loop (eight turns), then `v0 = 0x31fbf0`
    // (base address of the table), loaded just before the return.
    c.set32(V0, 0x0031_fbf0);
    return_value(c);
}

/// `FUN_0010b978` @ 0x0010b978..0x0010b9b4 — initialises a zone then calls.
///
/// - Inputs: a1 = zone pointer (s0 in the original).
/// - Effects: `ww(zone+0, 0x30000008)` (write in the delay slot
///   of the `jal`), then `ww(zone+4, v0)` and `wd(zone+8, 0)` after the return.
/// - Output: v0 = result of `jal 0010ebb0`; registers restored.
/// - Origin: state initialisation (d2).
pub fn initialise_zone_then_call(c: &mut Ctx) {
    let zone = c.u64(A1) as u32;
    c.ww(zone, 0x3000_0008);
    call(c, 0x0010_ebb0);
    let result = c.u32(V0);
    c.ww(zone.wrapping_add(4), result);
    // `addiu v0,s0,16` precedes the return: observable v0 = zone + 16.
    c.set32(V0, zone.wrapping_add(16));
    c.wd(zone.wrapping_add(8), 0);
    return_value(c);
}

/// `FUN_0010d648` @ 0x0010d648..0x0010d6bc — processes a zone (two calls).
///
/// - Inputs: a0 = pointer kept in s1.
/// - Steps: `s1 = a0` (delay slot of `jal 00124828`); `s0 = v0`;
///   `ww(0x00303704, s0+210)` and `ww(0x00100000, s0+210)`; `jal 001aeb80`.
/// - Output: v0 = 0 if the second call returns 0, or if
///   `lb(s1+402)` is 2 or 3; otherwise `lbu(s0+210)`.
/// - Origin: state management (d2).
pub fn process_zone_10d648(c: &mut Ctx) {
    let a0_pointer = c.u64(A0);
    call(c, 0x0012_4828);
    let result = c.u64(V0);
    let value = (result as u32).wrapping_add(210);
    c.ww(0x0030_3704, value);
    c.ww(0x0010_0000, value);
    call(c, 0x001a_eb80);
    if c.u64(V0) == 0 {
        c.set32(V0, 0);
    } else {
        let byte = c.lb(a0_pointer as u32 + 402);
        if byte == 2 || byte == 3 {
            c.set32(V0, 0);
        } else {
            c.set32(V0, c.lbu((result as u32).wrapping_add(210)));
        }
    }
    return_value(c);
}

/// `FUN_002ec440` @ 0x002ec440..0x002ec494 — prepares an indirect call.
///
/// - Inputs: a0 is copied into a local frame; the frame serves as output
///   of `jal 002eb8d0`.
/// - Steps: `jal 002eb8d0(&frame)`; reading of the first three words of the
///   frame into a0..a2; `a3 = (qword << 2 >> 32) | 1` (or without bit 1 when
///   the 64-bit word read is zero); `jal 002ed008(a0,a1,a2,a3)`.
/// - Output: v0 = result of the second call; `sp`/`ra` restored.
/// - Origin: preparation of a class call (d2).
pub fn prepare_call_2ed008(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(64);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x20), c.u64(A0));
    c.set64(A1, sp as u64);
    c.set32(A0, sp.wrapping_add(0x20));
    call(c, 0x002e_b8d0);
    let word0_value = c.lw(sp);
    let word1 = c.lw(sp.wrapping_add(4));
    let word2 = c.lw(sp.wrapping_add(8));
    let qualifier = c.ld(sp.wrapping_add(0x10));
    let shift_value = (qualifier.wrapping_shl(2) as i64 >> 32) as u64;
    let mut third = (shift_value | 1) as u32;
    if qualifier & 0x3fff_ffff_ffff == 0 {
        third = shift_value as u32;
    }
    c.set32(A0, word0_value);
    c.set32(A1, word1);
    c.set32(A2, word2);
    c.set32(A3, third);
    call(c, 0x002e_d008);
    c.set32(SP, sp.wrapping_add(64));
    return_value(c);
}

/// `FUN_001d2258` @ 0x001d2258..0x001d2298 — loops over 31 entries.
///
/// - Inputs: none; a4 = index 0..30, a5 = result of `jal 001b4288`.
/// - Output: v0 = result of the last `jal 001d2298`; s0/ra/sp restored.
/// - Origin: table initialization (d2).
pub fn traversal_31_inputs_1d2258(c: &mut Ctx) {
    for index in 0..31u64 {
        c.set64(A0, index);
        call(c, 0x001b_4288);
        c.set64(A0, index);
        c.set64(A1, c.u64(V0));
        call(c, 0x001d_2298);
    }
    // `slti v0,s0,31` is 0 at loop exit.
    c.set32(V0, 0);
    return_value(c);
}

/// `FUN_001daf28` @ 0x001daf28..0x001daf88 — counts the active entries.
///
/// - Inputs: none. For each entry (0..30) provided by `jal 001b4288`,
///   tests `lb(pointer+0xa88)`, `lb(pointer+0xf3)` and `lbu(pointer+0x2d2)`.
/// - Output: v0 = 0; s0/ra/sp restored.
/// - Origin: entry counting (d2).
pub fn count_inputs_actives_1daf28(c: &mut Ctx) {
    for index in 0..31u64 {
        c.set64(A0, index);
        call(c, 0x001b_4288);
        let pointer = c.u64(V0) as u32;
        let active_value = c.lb(pointer.wrapping_add(0x0a88)) == 0
            || c.lb(pointer.wrapping_add(0xf3)) == 0
            || c.lbu(pointer.wrapping_add(0x2d2)) == 0;
        if !active_value {
            break;
        }
    }
    c.set32(V0, 0);
    return_value(c);
}

/// `FUN_001b4940` @ 0x001b4940..0x001b49a0 — marks the non-null entries.
///
/// - Inputs: none. For i = 0..30: `jal 001b4288(a4 = i)`, then if
///   `lb(pointer+0x3d)` is non-zero: `wb(pointer+0x3d, 0)` and `jal 001b4900`.
/// - Output: v0 = number of marked entries (s1); s0/s1/ra/sp restored.
/// - Origin: entry counting/marking (d2).
pub fn mark_inputs_1b4940(c: &mut Ctx) {
    let mut marked = 0u64;
    for index in 0..31u64 {
        c.set64(A0, index);
        call(c, 0x001b_4288);
        let pointer = c.u64(V0) as u32;
        if c.lb(pointer.wrapping_add(0x3d)) != 0 {
            marked += 1;
            c.wb(pointer.wrapping_add(0x3d), 0);
            call(c, 0x001b_4900);
        }
    }
    c.set64(V0, marked);
    return_value(c);
}

/// `FUN_002ef240` @ 0x002ef240..0x002ef290 — registers a game block.
///
/// - Inputs: a0 kept in a1; the local frame receives a1..a3, a4..a7, s5..s11.
/// - Steps: `v0 = lw(0x005681a4)`, `v1 = lw(v0+8)`, `ww(v1+0x54, v0)`,
///   `jal 002f2250(a0 = v1, a1 = input a0, a2 = &frame)`.
/// - Output: v0 = result of the call; ra/sp restored.
/// - Origin: state registration (d2).
pub fn record_block_2ef240(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(144);
    c.set32(SP, sp);
    for (offset, register_value) in [(0x58, 5usize), (0x60, 6), (0x68, 7), (0x70, 8), (0x78, 9), (0x80, 10), (0x88, 11)] {
        c.wd(sp.wrapping_add(offset), c.u64(register_value));
    }
    let argument = c.u64(A0);
    c.set64(A1, argument);
    c.set32(A2, sp.wrapping_add(0x58));
    let v0 = c.lw(0x0056_81a4);
    let v1 = c.lw(v0.wrapping_add(8));
    c.ww(v1.wrapping_add(0x54), v0);
    c.set32(A0, v1);
    call(c, 0x002f_2250);
    c.set32(SP, sp.wrapping_add(144));
    return_value(c);
}

/// `FUN_001ae9b8` @ 0x001ae9b8..0x001aea48 — updates the camera state.
///
/// - Inputs: a0 = input pointer, a1/a2 = two values (s2/s1).
/// - Steps: `jal 001ae510`; if the result is zero, `jal 001adb00` with
///   a4 = pointer, a5/a6/a7 = local frame, then writes six fields
///   into the structure 0x003172f0 (0x3172f4, 0x3173f4, 0x3173f5, 0x317302,
///   0x318b86, 0x318b88, 0x318b89).
/// - Output: v0 = -1 (explicit final value of the original).
/// - Origin: camera/projection (d2).
pub fn met_a_day_state_camera(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(80);
    c.set32(SP, sp);
    let pointer = c.u64(A0);
    let value_a5 = c.u64(A1);
    let value_a6 = c.u64(A2);
    call(c, 0x001a_e510);
    if c.u64(V0) == 0 {
        c.set64(A0, pointer);
        // The original uses bitwise ORs (`daddiu`-free): `sp | 4`, `sp | 8`.
        c.set64(A1, sp as u64);
        c.set64(A2, (sp as u64) | 4);
        c.set64(A3, (sp as u64) | 8);
        call(c, 0x001a_db00);
        if c.u64(V0) != 0 {
            let half_word = c.lhu(sp);
            let byte4 = c.lbu(sp.wrapping_add(4));
            let byte8 = c.lbu(sp.wrapping_add(8));
            const BASE_CAMERA: u32 = 0x0031_72f0;
            c.wb(BASE_CAMERA + 0x105, value_a5 as u8);
            c.wb(BASE_CAMERA + 0x12, 2);
            c.wh(BASE_CAMERA + 0x1986, half_word as u16);
            c.wb(BASE_CAMERA + 0x1988, byte4 as u8);
            c.wb(BASE_CAMERA + 0x1989, byte8 as u8);
            c.wb(BASE_CAMERA + 0x104, value_a6 as u8);
        }
    }
    c.set32(V0, u32::MAX);
    c.set32(SP, sp.wrapping_add(80));
    return_value(c);
}

/// `FUN_002f0008` @ 0x002f0008..0x002f0078 — registers a block (variant).
///
/// - Inputs: a0 = identifier, kept in the frame.
/// - Effects: keeps 0x005681a4 in the frame, prepares the words 0x3172f0+8/0xc
///   and calls `jal 002f2250(a0 = &frame, a2 = 0x208)`.
/// - Output: v0 = result of the call; ra/sp restored.
/// - Origin: state registration (d2).
pub fn record_block_2f0008(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(224);
    c.set32(SP, sp);
    let identifier = c.u64(A0);
    let data_value = c.lw(0x0056_81a4);
    let mask_value = 0x7fff_ffffu32;
    for (register_value, offset) in [(10usize, 0xb0u32), (11, 0xb8), (12, 0xc0), (13, 0xc8), (14, 0xd0), (15, 0xd8)] {
        c.wd(sp.wrapping_add(offset), c.u64(register_value));
    }
    c.wh(sp.wrapping_add(0xc), 0x0208);
    c.ww(sp.wrapping_add(0x10), identifier as u32);
    c.ww(sp.wrapping_add(0x14), mask_value);
    c.ww(sp.wrapping_add(0x54), data_value);
    c.ww(sp, identifier as u32);
    c.ww(sp.wrapping_add(8), mask_value);
    c.set32(A2, sp.wrapping_add(0xb0));
    c.set32(A0, sp);
    call(c, 0x002f_2250);
    let first_value = c.lw(sp);
    c.wb(first_value, 0);
    c.set32(SP, sp.wrapping_add(224));
    return_value(c);
}

/// `FUN_002dd0c0` @ 0x002dd0c0..0x002dd0e4 — copies 64 bytes (4 × 16).
///
/// - Inputs: a5 = source, a4 = destination.
/// - Output: four 16-byte blocks copied (`lq`/`sq`, no arithmetic MMI).
/// - Origin: memory utility (d2).
pub fn copy_four_blocks_16_bytes(c: &mut Ctx) {
    let source = c.u32(A1);
    let destination = c.u32(A0);
    for i in 0..4u32 {
        let offset = i << 4;
        let block_value = c.rq(source.wrapping_add(offset));
        c.wq(destination.wrapping_add(offset), block_value);
    }
    return_value(c);
}

/// `FUN_0010f060` @ 0x0010f060..0x0010f0a4 — copies a block then makes two calls.
///
/// - Inputs: a0 = destination pointer (s0).
/// - Steps: `jal 0010ef98(a4 = 0x0057eb60)`; `lq(0x00577100)` then
///   `sq` at `a4+0x10`; `jal 0010ebd8(a4 = a4+0x10)`.
/// - Output: v0 = result of the second call; s0/ra/sp restored.
/// - Origin: state utility (d2).
pub fn copy_block_and_calls(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(32);
    c.set32(SP, sp);
    let destination = c.u64(A0);
    c.set32(A0, 0x0057_eba0);
    call(c, 0x0010_ef98);
    c.set32(A0, destination.wrapping_add(0x10) as u32);
    let block_value = c.rq(0x0057_8e00);
    c.wq(destination as u32, block_value);
    call(c, 0x0010_ebd8);
    c.set32(SP, sp.wrapping_add(32));
    return_value(c);
}


/// `FUN_001d8430` @ 0x001d8430..0x001d8504 — walks a linked list of states.
///
/// - Inputs: none. List head: word 0x00662d20.
/// - Steps: for each non-null node, decrements byte +5 (floor 0),
///   increments byte +6 (signed 8-bit), compares with byte +7, then
///   selects the next node (word +0x10) according to byte +0.
/// - Final effects: 0x00662d24 = 0x00662d20; three bytes in 0x003193f3..5.
/// - Output: v0 = 0x003172f0. No call to another game function; no
///   effect on the GS/IO, unlike FUN_00188e40 (removed from the bench
///   because its random states start MTGS and corrupt the bench heap).
/// - Origin: state list management (d2).
pub fn traversal_list_states_1d8430(c: &mut Ctx) {
    const HEAD_LIST: u32 = 0x0066_2d20;
    const NEXT_FIELD: u32 = 0x10;
    const BASE_STATS: u32 = 0x0031_72f0;

    let mut link_value = c.lw(HEAD_LIST);
    let mut t1_count = 0u32; // t1 (reg9)
    let mut t0_count = 0u32; // t0 (reg8)
    let mut a2_count = 0u32; // a2 (reg6)

    while link_value != 0 {
        // Byte +5: signed counter, decremented only if > 0.
        let counter = c.lb(link_value.wrapping_add(5));
        if counter as i32 > 0 {
            let new_value = (c.lbu(link_value.wrapping_add(5)) as u32).wrapping_sub(1);
            c.wb(link_value.wrapping_add(5), new_value as u8);
        }
        // Byte +6: incremented, then sign-extended on 8 bits.
        let raw_value = (c.lbu(link_value.wrapping_add(6)) as u32).wrapping_add(1);
        let clamp_value = ((raw_value << 24) as i32 >> 24) as u32;
        let threshold = c.lb(link_value.wrapping_add(7));
        let exceeds = (threshold as i64) < (clamp_value as i64);
        c.wb(link_value.wrapping_add(6), raw_value as u8);

        if exceeds {
            // Node reset: word +0x10 becomes the new head.
            let next_value = c.lw(link_value.wrapping_add(NEXT_FIELD));
            c.wb(link_value, 0);
            c.ww(HEAD_LIST, next_value);
            link_value = next_value;
        } else {
            let category = c.lbu(link_value) & 0x7f;
            if category == 1 {
                t1_count = t1_count.wrapping_add(1);
                t0_count = t0_count.wrapping_add(1);
            } else if category == 2 {
                t0_count = t0_count.wrapping_add(1);
            }
            a2_count = a2_count.wrapping_add(1);
            link_value = c.lw(link_value.wrapping_add(NEXT_FIELD));
        }
    }

    c.ww(HEAD_LIST.wrapping_add(4), HEAD_LIST);
    c.wb(BASE_STATS + 0x2105, a2_count as u8);
    c.wb(BASE_STATS + 0x2103, t1_count as u8);
    c.wb(BASE_STATS + 0x2104, t0_count as u8);
    // `addiu v0,t2,0x72f0` with t2 = 0x00310000.
    c.set32(V0, 0x0031_72f0);
    return_value(c);
}
