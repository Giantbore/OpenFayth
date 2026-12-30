//! Important functions of the frame loop (`FUN_0011b2b8`) and of its
//! callees (depth 1 and 2): update of the display zones, image
//! transition step, display objects. NOTES.md section 29.71.
//!
//! Same contract as `leaf_functions.rs` and `main_loop.rs`:
//! - arguments in a0..a3 / stack, result in v0;
//! - a call to a game function = `regs::call(c, address_value)` (`jal` equivalent);
//! - a function that ends with `j target` (terminal jump, without `jal`)
//!   lets the dispatch continue at `target`: `c.jump = Some(target)`, without
//!   restoring `ra` (the `jr ra` of the target returns directly to our caller).
//!   Any stack possibly left open is reproduced identically;
//! - residual `v0` reproduced path by path (the bench compares v0).

use crate::regs::*;
use crate::{Ctx, Rewritten};

const S1: usize = 17;
const S2: usize = 18;
const S3: usize = 19;
const S4: usize = 20;
const S5: usize = 21;
const S6: usize = 22;

// --- System state (base 0x00580000, loaded by `lui`) ------------------------

/// "Step already displayed" byte of the state rectangle (0x00580448).
const SHOWN_STEP_4548: u32 = 0x0058_0448;
/// "Current step" byte of the state rectangle (0x0058044d).
const CURRENT_STEP_454D: u32 = 0x0058_044d;
/// Transition counter (0x00580e48), read as a signed integer.
const COUNTER_TRANSITION_0E48: u32 = 0x0058_0e48;
/// "Transition in progress" flag (0x00580e44).
const FLAG_TRANSITION_0E44: u32 = 0x0058_0e44;
/// Flag reset to zero at each step (0x00580e40).
const FLAG_STEP_0E40: u32 = 0x0058_0e40;

/// Table of eight pointers to display objects, first entry 0x0068f0a8.
const TABLE_EIGHT_OBJECTS: u32 = 0x0068_f0a8;

/// Zone object 0x00764990: byte +0x10 "active", byte +0x14 "to refresh".
const ZONE_764990: u32 = 0x0076_4990;
/// State byte 0x02008252 (tested before refreshing the zone).
const BYTE_02008252: u32 = 0x0200_8252;
/// Object tested at the start of `skip_if_object_3136d0_active`.
const OBJECT_3136D0: u32 = 0x0031_36d0;

/// Script event queue: number of entries (0x0078b100), published word
/// (0x0078b120, 0x0078b130) and current entry (0x0078b134).
const FILE_COUNTER: u32 = 0x0078_b100;
const FILE_2D120: u32 = 0x0078_b120;
const FILE_2D130: u32 = 0x0078_b130;
const FILE_2D134: u32 = 0x0078_b134;

/// State word of the render mode (0x00307f2c), only bit 0 is tested.
const REGISTER_MODE_307F2C: u32 = 0x0030_7f2c;
/// Screen width and height (0x00307f40, 0x00307f44), width published in
/// 0x005803d0 and zone size in 0x00580454.
const width_307f40: u32 = 0x0030_7f40;
const height_307f44: u32 = 0x0030_7f44;
const WIDTH_PUBLISHED_03D0: u32 = 0x0058_03d0;
const SIZE_ZONE_0454: u32 = 0x0058_0454;
/// State bytes of the active zone (0x0058044e, 0x0058044f, 0x00580450).
const BYTE_ZONE_044E: u32 = 0x0058_044e;
const BYTE_ZONE_044F: u32 = 0x0058_044f;
const BYTE_ZONE_0450: u32 = 0x0058_0450;
/// "Drawing environment to restore" flag (0x00307eac).
const flag_307eac: u32 = 0x0030_7eac;
/// Base of the drawing zone (0x0057f7d0), passed to `FUN_0011d750`.
const BASE_ZONE_DRAWING: u32 = 0x0057_f7d0;

// --- Addresses of the called functions (equivalent of the `jal`s) --------------------

const FN_BASE_ZONE_ACTIVE: u32 = 0x0010_dec0;
const FN_READ_FOUR_INTEGERS: u32 = 0x001a_a970;
const FN_FILL_RECTANGLE: u32 = 0x0011_d750;
const FN_EMPTY_AND_TRANSFER: u32 = 0x0011_d800;
const FN_ANIME_STEP: u32 = 0x0011_8cd8;
const FN_DRAW_RECTANGLE: u32 = 0x0011_ddb0;
const FN_DRAW_RECTANGLE_EXTENDED: u32 = 0x0011_dc80;
const FN_DRAW_THREE_RECTANGLES: u32 = 0x0011_dfd8;
const FN_DRAW_SMALL_RECTANGLE: u32 = 0x0011_d968;
const FN_DRAW_TWO_RECTANGLES: u32 = 0x0011_e100;
const FN_DRAW_POINT: u32 = 0x0011_de30;
const FN_DRAW_LINES: u32 = 0x0011_dd18;
const FN_EMPTY_FILE: u32 = 0x0011_d810;
const FN_INDEX_ZONE_16: u32 = 0x0010_e028;

const FN_PREPARE_DISPLAY: u32 = 0x0020_5ad8;
const FN_INIT_OBJECT: u32 = 0x0020_95b0;
const FN_TEST_OBJECT: u32 = 0x0020_4460;
const FN_UNDER_OBJECT: u32 = 0x0020_4970;
const FN_END_OBJECT: u32 = 0x0020_5d30;

const FN_RELOAD_STEP: u32 = 0x0012_4828;
const FN_CHARGE_STEP_FROM_TABLE: u32 = 0x0012_4e00;
const FN_3_14E638: u32 = 0x0014_e638;
const FN_COUNT_STEP: u32 = 0x0012_4e70;
const FN_3_13ABD0: u32 = 0x0013_abd0;
const FN_STEP_END: u32 = 0x002d_6650;

const FN_REFRESH_ZONE: u32 = 0x002b_4340;
const FN_3_1946E0: u32 = 0x0019_46e0;

const FN_TEST_LOCK_A: u32 = 0x002d_9768;
const FN_TEST_LOCK_B: u32 = 0x002d_9758;
const FN_3_1947E0: u32 = 0x0019_47e0;
const FN_3_194830: u32 = 0x0019_4830;
const FN_3_198F10: u32 = 0x0019_8f10;
const FN_PROCESS_071912B8: u32 = 0x0019_12b8;

const FN_3_14D8C8: u32 = 0x0014_d8c8;
const FN_3_145858: u32 = 0x0014_5858;
const FN_3_1433D8: u32 = 0x0014_33d8;
const FN_3_14C3A8: u32 = 0x0014_c3a8;
const FN_3_14E1A8: u32 = 0x0014_e1a8;
const FN_3_14E5E0: u32 = 0x0014_e5e0;
const FN_3_14E1D8: u32 = 0x0014_e1d8;
const FN_3_14E4A8: u32 = 0x0014_e4a8;
const FN_3_2D3DF8: u32 = 0x002d_3df8;
const FN_3_136450: u32 = 0x0013_6450;
const FN_3_14A068: u32 = 0x0014_a068;
const FN_3_2D3DD8: u32 = 0x002d_3dd8;

const FN_2D2050: u32 = 0x002d_2050;
const FN_2F8420: u32 = 0x002f_8420;
const FN_2D41E0: u32 = 0x002d_41e0;
const FN_2D3F80: u32 = 0x002d_3f80;
const FN_2D3FB0: u32 = 0x002d_3fb0;
const FN_2D3D88: u32 = 0x002d_3d88;
const FN_2D3DB8: u32 = 0x002d_3db8;
const FN_2D3DE8: u32 = 0x002d_3de8;
const FN_2D5CE8: u32 = 0x002d_5ce8;

const FN_1D750: u32 = 0x0011_d750;
const FN_1D798: u32 = 0x0011_d798;
const FN_1D800: u32 = 0x0011_d800;
const FN_1D810: u32 = 0x0011_d810;
const FN_1DB20: u32 = 0x0011_db20;
const FN_1DA30: u32 = 0x0011_da30;
const FN_1DB88: u32 = 0x0011_db88;
const FN_1DAA8: u32 = 0x0011_daa8;
const FN_1D8A0: u32 = 0x0011_d8a0;
const FN_1D888: u32 = 0x0011_d888;
const FN_2DA610: u32 = 0x002d_a610;

const FN_1DBF0: u32 = 0x0011_dbf0;
const FN_1DC38: u32 = 0x0011_dc38;
const FN_1E350: u32 = 0x0011_e350;
const FN_1E3A8: u32 = 0x0011_e3a8;
const FN_1E3C8: u32 = 0x0011_e3c8;
const FN_1E0A8: u32 = 0x0011_e0a8;
const FN_1E2C8: u32 = 0x0011_e2c8;
const FN_1E308: u32 = 0x0011_e308;
const FN_1DF70: u32 = 0x0011_df70;
const FN_1_18A80: u32 = 0x0011_8a80;
const FN_APPLY_RECTANGLE: u32 = 0x0011_8cd8;

const FN_2D97D0: u32 = 0x002d_97d0;
const FN_1BD2D8: u32 = 0x001b_d2d8;
const FN_1BF2B8: u32 = 0x001b_f2b8;
const FN_1_121C18: u32 = 0x0012_1c18;
const FN_1ADEF0: u32 = 0x001a_def0;
const FN_1ADEA8: u32 = 0x001a_dea8;
const FN_1D80F0: u32 = 0x001d_80f0;
const FN_1B8BC8: u32 = 0x001b_8bc8;
const FN_1DA0C8: u32 = 0x001d_a0c8;
const FN_1DF758: u32 = 0x001d_f758;
const FN_1B0BA0: u32 = 0x001b_0ba0;
const FN_1CEE48: u32 = 0x001c_ee48;
const FN_1CB898: u32 = 0x001c_b898;
const FN_2_214C90: u32 = 0x0021_4c90;
const FN_1AEE98: u32 = 0x001a_ee98;
const FN_1B4488: u32 = 0x001b_4488;
const FN_1B1630: u32 = 0x001b_1630;
const FN_1B41A0: u32 = 0x001b_41a0;
const FN_1B4288: u32 = 0x001b_4288;
const FN_1D2958: u32 = 0x001d_2958;
const FN_1D26F8: u32 = 0x001d_26f8;
const FN_1_1072C0: u32 = 0x0010_72c0;
const FN_1_10A170: u32 = 0x0010_a170;
const FN_1_10A1E0: u32 = 0x0010_a1e0;
const FN_1B1100: u32 = 0x001b_1100;
const FN_1B4278: u32 = 0x001b_4278;
const FN_1D8D58: u32 = 0x001d_8d58;
const FN_1D9AE0: u32 = 0x001d_9ae0;
const FN_2D70A0: u32 = 0x002d_70a0;
const FN_2D7090: u32 = 0x002d_7090;
const FN_2_252830: u32 = 0x0025_2830;
const FN_2_2527F8: u32 = 0x0025_27f8;
const FN_1BFE0: u32 = 0x0011_bfe0;
const FN_1C358: u32 = 0x0011_c358;
const FN_1BB08: u32 = 0x0011_bb08;
const FN_2F0008: u32 = 0x002f_0008;
const FN_2D8640: u32 = 0x002d_8640;
const FN_2D85A8: u32 = 0x002d_85a8;
const FN_1C0AF0: u32 = 0x001c_0af0;
const FN_1C7220: u32 = 0x001c_7220;
const FN_1BB320: u32 = 0x001b_b320;
const FN_1E1F58: u32 = 0x001e_1f58;
const FN_2_2947A8: u32 = 0x0029_47a8;
const FN_2D7A28: u32 = 0x002d_7a28;
const FN_2D7A78: u32 = 0x002d_7a78;
const FN_2D7BE0: u32 = 0x002d_7be0;
const FN_2E2E00: u32 = 0x002e_2e00;
const FN_2E7E60: u32 = 0x002e_7e60;
const FN_2E7E98: u32 = 0x002e_7e98;
const FN_2EC198: u32 = 0x002e_c198;
const FN_2ED118: u32 = 0x002e_d118;
const FN_2EB7A0: u32 = 0x002e_b7a0;
const FN_1CFF60: u32 = 0x001c_ff60;
const FN_2D2730: u32 = 0x002d_2730;
const FN_3_194780: u32 = 0x0019_4780;
const FN_3_1947B0: u32 = 0x0019_47b0;
const FN_1_10E2B0: u32 = 0x0010_e2b0;
const FN_1_173AB8: u32 = 0x0017_3ab8;
const FN_2EF0D0: u32 = 0x002e_f0d0;

pub static TABLE: &[Rewritten] = &[
    Rewritten { address_value: 0x0019_bb40, name_value: "skip_if_object_3136d0_active", f: skip_if_object_3136d0_active },
    Rewritten { address_value: 0x0029_3570, name_value: "refresh_zone_per_flags", f: refresh_zone_per_flags },
    Rewritten { address_value: 0x0012_4ea0, name_value: "advance_transition_counter", f: advance_transition_counter },
    Rewritten { address_value: 0x0020_a998, name_value: "met_a_day_eight_objects", f: met_a_day_eight_objects },
    Rewritten { address_value: 0x0011_9370, name_value: "met_a_day_state_rectangle", f: met_a_day_state_rectangle },
    Rewritten { address_value: 0x0014_e638, name_value: "setting_pass_a_images_day", f: setting_pass_a_images_day },
    Rewritten { address_value: 0x0011_9260, name_value: "clear_screen_and_restore_environment", f: clear_screen_and_restore_environment },
    Rewritten { address_value: 0x0011_8bc0, name_value: "restore_drawing_environment", f: restore_drawing_environment },
    Rewritten { address_value: 0x0011_8cd8, name_value: "apply_rectangle_per_step", f: apply_rectangle_per_step },
    Rewritten { address_value: 0x0011_8e70, name_value: "fill_rectangle_per_byte_450", f: fill_rectangle_per_byte_450 },
    Rewritten { address_value: 0x001b_d360, name_value: "test_full_display_screen", f: test_full_display_screen },
    // FAILED bench 17/11 :     Rewritten { adresse: 0x001a_dde0, nom: "finish_sequence", f: finish_sequence },
    // FAILED bench 17/11 :     Rewritten { adresse: 0x001d_25e0, nom: "met_a_day_31_objects", f: met_a_day_31_objects },
    Rewritten { address_value: 0x001c_90c0, name_value: "slot_3172f0_is_free", f: slot_3172f0_is_free },
    Rewritten { address_value: 0x001c_91e0, name_value: "mark_18_objects", f: mark_18_objects },
    Rewritten { address_value: 0x001c_9590, name_value: "insert_object_a_index", f: insert_object_a_index },
    Rewritten { address_value: 0x0029_4578, name_value: "two_state_transfers", f: two_state_transfers },
    Rewritten { address_value: 0x001c_0b38, name_value: "choose_display_mode", f: choose_display_mode },
    Rewritten { address_value: 0x001e_2188, name_value: "advance_objects_list", f: advance_objects_list },
    Rewritten { address_value: 0x002e_8c28, name_value: "formate_count_double", f: formate_count_double },
    Rewritten { address_value: 0x001e_5ff8, name_value: "advance_file_circular", f: advance_file_circular },
    Rewritten { address_value: 0x002d_28e8, name_value: "read_buttons_word", f: read_buttons_word },
    Rewritten { address_value: 0x002d_29b8, name_value: "read_byte_pad", f: read_byte_pad },
    Rewritten { address_value: 0x0019_bb60, name_value: "skip_if_object_3136d0_active_again", f: skip_if_object_3136d0_active_again },
    Rewritten { address_value: 0x0019_bb80, name_value: "skip_if_object_3136d0_active_ter", f: skip_if_object_3136d0_active_ter },
    // Fixed 17/11 (table 0x00668740 instead of 0x006678c0): bench OK.
    Rewritten { address_value: 0x0020_4970, name_value: "copy_value_e0_to_f4", f: copy_value_e0_to_f4 },
    Rewritten { address_value: 0x0010_e2d0, name_value: "program_transfer_and_maj", f: program_transfer_and_maj },
    // Fixed 17/11 (sign extension before the 64-bit OR): bench OK.
    Rewritten { address_value: 0x0011_fc58, name_value: "publish_double_buffer", f: publish_double_buffer },
    Rewritten { address_value: 0x0010_eb38, name_value: "bit_return_value_14", f: bit_return_value_14 },
    Rewritten { address_value: 0x0011_ac78, name_value: "put_back_a_zero_performance_totals", f: put_back_a_zero_performance_totals },
];

/// `FUN_0019bb40` — if the object 0x003136d0 exists, delegates the update of the
/// image to it; otherwise does nothing.
///
/// - Arguments: none. Return: that of `FUN_001946e0` if it is called, otherwise
///   v0/v1 unchanged.
/// - Role in the game: called at each logic step of the image; simple
///   switch (the object 0x003136d0 is null as long as the feature is not
///   installed).
/// - Uncertainty: role of `FUN_001946e0` unknown (TODO: name it after its
///   callers).
pub fn skip_if_object_3136d0_active(c: &mut Ctx) {
    // `lui v0, 0x0031`: the value stays in v0 on the path without a call.
    c.set32(V0, OBJECT_3136D0 & 0xffff_0000);
    if c.lw(OBJECT_3136D0) != 0 {
        // `j FUN_001946e0`: terminal jump, ra unchanged.
        c.jump = ps2_rt::OptAddr::Some(FN_3_1946E0);
        return;
    }
    return_value(c);
}

/// `FUN_00293570` — refreshes the zone 0x00764990 according to two state bytes,
/// then delegates to `FUN_002b4340` if a third state byte is set.
///
/// - Arguments: none. Return: none; v0 = address of the zone on the
///   paths without delegation.
/// - Calculation:
///   1. if the byte 0x007649a0 is non-zero AND the byte 0x02008252 non-zero:
///      `FUN_002b4340(zone)`;
///   2. if the byte 0x007649a4 is non-zero: restores s0 and sp then jumps into
///      `FUN_002b4340(zone)` (terminal jump `j`), otherwise simple return.
/// - Uncertainty: the bytes of the zone are assumed to be "to refresh" flags
///   (TODO: name them after the callers of `FUN_002b4340`).
pub fn refresh_zone_per_flags(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x20);
    c.set32(SP, sp);
    c.wd(sp, c.u64(S0));
    c.wd(sp.wrapping_add(0x10), c.u64(RA));
    c.set32(S0, 0x0076_0000);

    if c.lb(ZONE_764990.wrapping_add(0x10)) != 0 && c.lb(BYTE_02008252) != 0 {
        c.set32(A0, ZONE_764990);
        call(c, FN_REFRESH_ZONE);
    }

    // 0x002935a8: v0 = address of the zone before the test.
    c.set32(V0, ZONE_764990);
    if c.lb(ZONE_764990.wrapping_add(0x14)) != 0 {
        c.set64(S0, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x20));
        c.set32(A0, ZONE_764990);
        c.jump = ps2_rt::OptAddr::Some(FN_REFRESH_ZONE);
        return;
    }

    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x20));
    return_value(c);
}

/// `FUN_00124ea0` — one step of the image transition machine: consumes the
/// counter 0x00580e48, updates the current step, then ends in
/// `FUN_002d6650`.
///
/// - Arguments: none. Return: that of `FUN_002d6650`; a0 = return of
///   `FUN_00124e70` + 1 (passed to the terminal jump).
/// - Steps:
///   1. if the flag 0x00580e44 is zero: nothing;
///   2. otherwise if the counter 0x00580e48 (signed) is > 0: it is decremented;
///   3. otherwise: `FUN_00124828()` then `FUN_00124e00(lhu[return_value])` (reloads
///      the step from a table);
///   4. `FUN_0014e638()`, reset of the flag 0x00580e40,
///      `FUN_00124e70()`, then `FUN_0013abd0(return_value + 1)`;
///   5. terminal jump into `FUN_002d6650`: the open stack (16 bytes) is
///      not restored, as in the original.
/// - Uncertainty: role of the called functions (TODO: name them after their
///   callers).
pub fn advance_transition_counter(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));

    if c.lw(FLAG_TRANSITION_0E44) != 0 {
        let rest = c.lw(COUNTER_TRANSITION_0E48);
        if (rest as i32) > 0 {
            c.ww(COUNTER_TRANSITION_0E48, rest.wrapping_sub(1));
        } else {
            call(c, FN_RELOAD_STEP);
            let table = c.u32(V0);
            c.set32(A0, c.lhu(table));
            call(c, FN_CHARGE_STEP_FROM_TABLE);
        }
    }

    call(c, FN_3_14E638);
    c.ww(FLAG_STEP_0E40, 0);
    call(c, FN_COUNT_STEP);
    let step = c.u32(V0);
    c.set32(A0, step.wrapping_add(1));
    call(c, FN_3_13ABD0);

    // `j FUN_002d6650`: ra and sp are restored in the jump's delay slot.
    c.set64(RA, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x10));
    c.jump = ps2_rt::OptAddr::Some(FN_STEP_END);
}

/// `FUN_0020a998` — walks the eight pointers of the table 0x0068f0a8 and updates
/// each active object.
///
/// - Arguments: none. Return: none; v0 = result of the last call (or 0
///   at loop exit).
/// - Calculation, for i from 0 to 7: if `lh[object] != 0` (active object):
///   `FUN_002095b0(i)`, `FUN_00204460(i)`; if the latter returns a non-zero
///   value, `FUN_00204970(i, lh[obj->+0x10 -> +8])`; finally if
///   `lh[object + 6] == 1`, `FUN_00205d30(i)`.
/// - Uncertainty: field +0 null = free slot (deduced from the test); TODO:
///   name it after the callers of the four functions.
pub fn met_a_day_eight_objects(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x50);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp.wrapping_add(0x40), c.u64(RA));
    c.wd(sp, c.u64(S0));
    c.set32(S3, 1); // value compared with lh[object + 6]
    c.set32(S1, 0); // index i
    call(c, FN_PREPARE_DISPLAY);

    let mut input = TABLE_EIGHT_OBJECTS;
    loop {
        let object = c.lw(input);
        if c.lh(object) != 0 {
            c.set64(A0, c.u64(S1));
            call(c, FN_INIT_OBJECT);
            let mark = c.u32(V0);
            c.set64(A0, c.u64(S1));
            call(c, FN_TEST_OBJECT);
            if mark != 0 {
                let object = c.lw(input);
                let under_object = c.lw(object.wrapping_add(0x10));
                c.set64(A0, c.u64(S1));
                c.set32(A1, c.lh(under_object.wrapping_add(0x08)));
                call(c, FN_UNDER_OBJECT);
            }
            let object = c.lw(input);
            c.set32(V0, c.lh(object.wrapping_add(0x06)));
            if c.u64(V0) == c.u64(S3) {
                c.set64(A0, c.u64(S1));
                call(c, FN_END_OBJECT);
            }
        }

        let i = c.u32(S1).wrapping_add(1);
        c.set32(S1, i);
        input = input.wrapping_add(4);
        c.set32(S2, input);
        c.set64(V0, ((c.i64(S1) < 8) as u64));
        if c.u64(V0) == 0 {
            break;
        }
    }

    c.set64(RA, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x50));
    return_value(c);
}

/// `FUN_00119370` — advances by one step the state rectangle shown during a
/// loading (counter 0x0058044d) and redraws when the step changes.
///
/// - Arguments: none. Return: v0 = result of the last call
///   (`FUN_0010e028`, the index in the 16-byte zone).
/// - Steps:
///   1. `FUN_0010dec0()` provides the base of the active zone (s0);
///      `FUN_001aa970(&x, &y, &dx, &dy)` fills four stack words;
///   2. the two deltas are incremented, the step returned by `FUN_001aa970`
///      is written to 0x0058044d, then `FUN_0011d750(zone, y+1)`;
///   3. `FUN_0011d800()` then `FUN_00118cd8()` (animation);
///   4. if the current step differs from the displayed step (0x00580448): series of
///      drawings (`FUN_0011ddb0`, `FUN_0011dc80`, `FUN_0011dfd8`,
///      `FUN_0011d968`, twice `FUN_0011e100`) then memorization;
///   5. tracking drawings (`FUN_0011ddb0`, `FUN_0011dc80`, `FUN_0011de30`,
///      `FUN_0011dd18`), `FUN_0011d810()` and `FUN_0010e028(flow)`.
/// - Uncertainty: the four stack words are assumed (x, y, delta x,
///   delta y); the role of the drawing functions is deduced from their arguments
///   (0, 0x200, 0x1a1...). TODO: name them after the callers.
pub fn met_a_day_state_rectangle(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x60);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x40), c.u64(S2));
    c.wd(sp.wrapping_add(0x30), c.u64(S1));
    c.wd(sp.wrapping_add(0x20), c.u64(S0));
    c.wd(sp.wrapping_add(0x50), c.u64(RA));

    c.set32(S2, 0x0058_0000); // base of the system state (0x00580448)
    c.set32(S1, 0x0058_0000); // delay slot of the `jal`
    call(c, FN_BASE_ZONE_ACTIVE);
    let zone = c.u64(V0); // s0

    c.set32(A0, sp.wrapping_add(0x10));
    c.set32(A1, sp.wrapping_add(0x14));
    c.set32(A2, sp.wrapping_add(0x18));
    c.set32(A3, sp.wrapping_add(0x1c));
    call(c, FN_READ_FOUR_INTEGERS);
    let step_value = c.u32(V0);

    let dx = c.lw(sp.wrapping_add(0x18)).wrapping_add(1);
    let dy = c.lw(sp.wrapping_add(0x1c)).wrapping_add(1);
    c.wb(CURRENT_STEP_454D, step_value as u8);
    c.ww(sp.wrapping_add(0x18), dx);
    c.ww(sp.wrapping_add(0x1c), dy);

    c.set64(A0, zone);
    c.set32(A1, dx);
    c.set32(V1, dy);
    call(c, FN_FILL_RECTANGLE);

    call(c, FN_EMPTY_AND_TRANSFER);
    let current_step = c.lb(CURRENT_STEP_454D);
    call(c, FN_ANIME_STEP);

    if current_step != c.lb(SHOWN_STEP_4548) {
        // `beql`: the `lw a0, 16(sp)` of the delay slot only happens if the step changes.
        let x = c.lw(sp.wrapping_add(0x10));

        c.set64(A0, 0);
        c.set64(A1, 0);
        call(c, FN_DRAW_RECTANGLE);

        c.set64(A0, 0);
        c.set32(A1, 0x200);
        c.set64(A2, 0);
        c.set32(A3, 0x1a1);
        call(c, FN_DRAW_RECTANGLE_EXTENDED);

        c.set64(T1, 0);
        c.set32(T2, 1);
        c.set32(T3, 1);
        c.set32(A0, 1);
        c.set64(A1, 0);
        c.set64(A2, 0);
        c.set32(A3, 2);
        c.set64(T0, 0);
        call(c, FN_DRAW_THREE_RECTANGLES);

        c.set32(A0, 0x206);
        call(c, FN_DRAW_SMALL_RECTANGLE);

        c.set32(A0, x);
        c.set32(A1, c.lw(sp.wrapping_add(0x14)));
        call(c, FN_DRAW_TWO_RECTANGLES);

        let x2 = c.lw(sp.wrapping_add(0x10)).wrapping_add(c.lw(sp.wrapping_add(0x18)));
        let y2 = c.lw(sp.wrapping_add(0x14)).wrapping_add(c.lw(sp.wrapping_add(0x1c)));
        c.set32(A0, x2);
        c.set32(A1, y2);
        call(c, FN_DRAW_TWO_RECTANGLES);
    }

    // 0x00119468: memorization of the displayed step then base rectangle.
    let x0 = c.lw(sp.wrapping_add(0x10));
    let y0 = c.lw(sp.wrapping_add(0x14));
    c.set32(A0, x0);
    c.set32(A1, y0);
    c.wb(SHOWN_STEP_4548, current_step as u8);
    call(c, FN_DRAW_RECTANGLE);

    let corner_x = c.lw(sp.wrapping_add(0x10));
    let corner_y = c.lw(sp.wrapping_add(0x14));
    c.set32(A0, corner_x);
    c.set32(A2, corner_y);
    c.set32(A1, corner_x.wrapping_add(c.lw(sp.wrapping_add(0x18))));
    c.set32(A3, corner_y.wrapping_add(c.lw(sp.wrapping_add(0x1c))));
    call(c, FN_DRAW_RECTANGLE_EXTENDED);

    c.set32(A0, c.lw(sp.wrapping_add(0x10)));
    c.set32(A1, c.lw(sp.wrapping_add(0x14)));
    call(c, FN_DRAW_POINT);

    let px = c.lw(sp.wrapping_add(0x10));
    let py = c.lw(sp.wrapping_add(0x14));
    c.set32(A0, px);
    c.set32(A2, py);
    c.set32(A1, px.wrapping_add(c.lw(sp.wrapping_add(0x18))));
    c.set32(A3, py.wrapping_add(c.lw(sp.wrapping_add(0x1c))));
    call(c, FN_DRAW_LINES);

    call(c, FN_EMPTY_FILE);
    c.set64(A0, c.u64(V0));
    call(c, FN_INDEX_ZONE_16);

    c.set64(RA, c.ld(sp.wrapping_add(0x50)));
    c.set64(S2, c.ld(sp.wrapping_add(0x40)));
    c.set64(S1, c.ld(sp.wrapping_add(0x30)));
    c.set64(S0, c.ld(sp.wrapping_add(0x20)));
    c.set32(SP, sp.wrapping_add(0x60));
    return_value(c);
}


/// `FUN_0014e638` — one image/animation update pass: chains
/// ten processing functions then a test that decides what follows.
///
/// - Arguments: none. Return: none if the last test is false; otherwise terminal
///   jump into `FUN_002d3dd8` (v0 = its return).
/// - Steps (disassembly order): `FUN_0014d8c8`, `FUN_00145858`,
///   `FUN_001433d8`, `FUN_0014c3a8` twice, `FUN_0014e1a8`,
///   `FUN_0014e5e0(1)`, `FUN_0014e1d8`, `FUN_0014e4a8`, `FUN_002d3df8`; if the
///   latter returns non-zero: `FUN_00136450`, `FUN_0014a068`, then jump into
///   `FUN_002d3dd8`.
/// - Uncertainty: role of each sub-process (TODO: name them after the
///   callers).
pub fn setting_pass_a_images_day(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));

    call(c, FN_3_14D8C8);
    call(c, FN_3_145858);
    call(c, FN_3_1433D8);
    call(c, FN_3_14C3A8);
    call(c, FN_3_14C3A8);
    call(c, FN_3_14E1A8);
    c.set32(A0, 1);
    call(c, FN_3_14E5E0);
    call(c, FN_3_14E1D8);
    call(c, FN_3_14E4A8);
    call(c, FN_3_2D3DF8);

    if c.u32(V0) != 0 {
        call(c, FN_3_136450);
        call(c, FN_3_14A068);
        c.set64(RA, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x10));
        c.jump = ps2_rt::OptAddr::Some(FN_3_2D3DD8);
        return;
    }

    c.set64(RA, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x10));
    return_value(c);
}

/// `FUN_00119260` — clears the screen with the current background colour when the
/// "special rendering" mode is not active, then restores the drawing
/// environment.
///
/// - Arguments: none. Return: v0/v1 = value left by `FUN_0011d888` or
///   by `FUN_002da610` (the last two calls).
/// - Steps:
///   1. if bit 0 of the word 0x00307f2c is zero, the value published at 0x005803d0
///      is the screen width 0x00307f40; otherwise it is 0;
///   2. `FUN_0011d750(0x0057f7d0)`, `FUN_0011d798()`;
///   3. `FUN_0011db20(0x005803d0 >> 11, 0)`, `FUN_0011de30(0, 0)`,
///      `FUN_0011dd18(0, width, 0, height)`, `FUN_0011da30(1)`;
///   4. same mirrored: `FUN_0011db88`, `FUN_0011ddb0`, `FUN_0011dc80`,
///      `FUN_0011daa8(1)`;
///   5. `FUN_0011d8a0()`, `FUN_0011d888()`, `FUN_002da610(0, 0)`.
/// - Calculation: the value published at 0x005803d0 is the product width x height
///   (`mult` + `mflo`) when bit 0 of 0x00307f2c is zero, 0 otherwise.
pub fn clear_screen_and_restore_environment(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x50);
    c.set32(SP, sp);
    c.set32(V1, 0x0030_0000); // lui v1, 0x0030
    c.wd(sp.wrapping_add(0x10), c.u64(S0));
    c.set32(V0, c.lw(REGISTER_MODE_307F2C));
    c.set32(S0, 0x0058_0000);
    c.wd(sp.wrapping_add(0x40), c.u64(RA));
    c.set32(A1, 0x0058_03d0);
    c.wd(sp.wrapping_add(0x30), c.u64(S2));
    c.set32(S2, 0x0058_0000);
    c.set32(V0, c.u32(V0) & 1);
    c.wd(sp.wrapping_add(0x20), c.u64(S1));
    c.set32(S1, 0x0030_0000);
    c.set32(S2, 0x0030_0000);
    // `mult v1, v0` then `mflo v1`: the value published at 0x005803d0 is the
    // PRODUCT width x height (low 32 bits), not the width alone.
    let (width_value, height_value) = (c.lw(width_307f40), c.lw(height_307f44));
    let value = if c.u64(V0) != 0 {
        0
    } else {
        (width_value as i32).wrapping_mul(height_value as i32) as u32
    };
    c.ww(0x0058_03d0, value);

    c.set32(A0, 0x0057_f7d0);
    call(c, FN_1D750);
    call(c, FN_1D798);

    let width_value = c.lw(0x0058_03d0);
    c.set32(A0, width_value >> 11);
    c.set64(A1, 0);
    call(c, FN_1DB20);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, FN_DRAW_POINT);
    c.set32(A1, c.lw(width_307f40));
    c.set64(A0, 0);
    c.set32(A3, c.lw(height_307f44));
    c.set64(A2, 0);
    call(c, FN_DRAW_LINES);
    c.set32(A0, 1);
    call(c, FN_1DA30);

    let width2 = c.lw(0x0058_03d0);
    c.set32(A0, width2 >> 11);
    c.set64(A1, 0);
    call(c, FN_1DB88);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, FN_DRAW_RECTANGLE);
    c.set32(A1, c.lw(width_307f40));
    c.set64(A0, 0);
    c.set32(A3, c.lw(height_307f44));
    c.set64(A2, 0);
    call(c, FN_DRAW_RECTANGLE_EXTENDED);
    c.set32(A0, 1);
    call(c, FN_1DAA8);
    call(c, FN_1D8A0);
    call(c, FN_1D888);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, FN_2DA610);

    c.set64(RA, c.ld(sp.wrapping_add(0x40)));
    c.set64(S2, c.ld(sp.wrapping_add(0x30)));
    c.set64(S1, c.ld(sp.wrapping_add(0x20)));
    c.set64(S0, c.ld(sp.wrapping_add(0x10)));
    c.set32(SP, sp.wrapping_add(0x50));
    return_value(c);
}

/// `FUN_00118cd8` — applies the screen rectangle matching the current step
/// of the state rectangle (byte 0x0058044d: 0, 1 or 2).
///
/// - Arguments: none. Return: none (residual v0/v1).
/// - Steps:
///   - step 1: `FUN_0011dbf0(0xd0)` then terminal jump into
///     `FUN_0011dc38(0xd0)`;
///   - step 0: `FUN_0011db20(width >> 11)` then terminal jump into
///     `FUN_0011db88(width >> 11)`, with width = 0x005803d0;
///   - step 2: `FUN_0011dbf0((size + 0x7ff) >> 11)` then terminal jump
///     into `FUN_0011dc38` with the same rounding, size = 0x00580454. Both
///     roundings are signed (`sra`), and the comparison `slt -1, size` of
///     the original chooses `size` alone when it is >= 0;
///   - any other value: simple return.
pub fn apply_rectangle_per_step(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x30);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x20), c.u64(RA));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp, c.u64(S0));
    // `lui v0, 0x0058` and `addiu v1, zero, 1`: residual values returned as
    // they are on the paths that do not overwrite them.
    c.set32(V0, 0x0058_0000);
    c.set32(V1, 1);
    let step_value = c.lb(0x0058_044d);

    if step_value == 1 {
        c.set32(A0, 0xd0);
        c.set64(A1, 0);
        call(c, FN_1DBF0);
        c.set64(RA, c.ld(sp.wrapping_add(0x20)));
        c.set32(A0, 0xd0);
        c.set64(S1, c.ld(sp.wrapping_add(0x10)));
        c.set64(A1, 0);
        c.set64(S0, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x30));
        c.jump = ps2_rt::OptAddr::Some(FN_1DC38);
        return;
    }

    // `slt v0, a0, 2`: a0 is the byte extended as SIGNED (-91 for 0xa5), so the
    // comparison must be signed on an i8. The result (0 or 1) is the value
    // returned by all the paths that call nothing else.
    let two_less = (step_value as i8 as i64) < 2;

    if two_less && step_value == 0 {
        c.set32(V0, 1); // value of `slt` before any other write
        c.set32(S0, 0x0058_0000);
        c.set64(A1, 0);
        let width_value = c.lw(0x0058_03d0);
        c.set32(A0, width_value >> 11);
        call(c, FN_1DB20);
        let width_value = c.lw(0x0058_03d0);
        c.set64(A1, 0);
        c.set64(RA, c.ld(sp.wrapping_add(0x20)));
        c.set64(S1, c.ld(sp.wrapping_add(0x10)));
        c.set32(A0, width_value >> 11);
        c.set64(S0, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x30));
        c.jump = ps2_rt::OptAddr::Some(FN_1DB88);
        return;
    }

    // `addiu v0, zero, 2`: set before the test `step == 2`, so v0 = 2 for
    // all the steps that are not < 2.
    if !two_less {
        c.set32(V0, 2);
    } else {
        c.set32(V0, 1);
    }

    if step_value == 2 && !two_less {
        c.set32(S1, 0x0058_0000);
        c.set32(S0, 0xffff_ffff);
        let size_value = c.lw(0x0058_0454);
        c.set64(A1, 0);
        // slt v1, s0(-1), size: true unless size is negative.
        let plus_grand = ((0xffff_ffffu32 as i32) < (size_value as i32)) as u32;
        c.set32(V1, plus_grand);
        c.set32(A0, size_value.wrapping_add(0x7ff));
        if plus_grand != 0 {
            c.set32(A0, size_value);
        }
        c.set32(A0, ((c.u32(A0) as i32) >> 11) as u32);
        call(c, FN_1DBF0);

        let size_value = c.lw(0x0058_0454);
        c.set64(A1, 0);
        c.set64(RA, c.ld(sp.wrapping_add(0x20)));
        let plus_grand = ((0xffff_ffffu32 as i32) < (size_value as i32)) as u32;
        c.set32(S0, plus_grand);
        c.set32(A0, size_value.wrapping_add(0x7ff));
        if plus_grand != 0 {
            c.set32(A0, size_value);
        }
        c.set64(S1, c.ld(sp.wrapping_add(0x10)));
        c.set64(S0, c.ld(sp));
        c.set32(A0, ((c.u32(A0) as i32) >> 11) as u32);
        c.set32(SP, sp.wrapping_add(0x30));
        c.jump = ps2_rt::OptAddr::Some(FN_1DC38);
        return;
    }

    c.set64(RA, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x30));
    return_value(c);
}

/// `FUN_00118e70` — variant of `FUN_00118de0` driven by the state byte
/// 0x00580450.
///
/// - Arguments: none. Return: that of `FUN_0010e028`.
/// - Steps: `FUN_0010dec0()`, `FUN_0011d750(zone)`, `FUN_0011d800()`, then if
///   the byte 0x00580450 is non-zero `FUN_0011dbf0(0xd0)` and
///   `FUN_0011dc38(0xd0)`, otherwise `FUN_00118cd8()`; `FUN_0011d810()` then terminal
///   jump into `FUN_0010e028(flow)`.
pub fn fill_rectangle_per_byte_450(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));
    call(c, FN_BASE_ZONE_ACTIVE);
    c.set64(A0, c.u64(V0));
    call(c, FN_1D750);
    call(c, FN_1D800);

    c.set32(A0, 0xd0);
    if c.lb(0x0058_0450) != 0 {
        c.set64(A1, 0);
        call(c, FN_1DBF0);
        c.set32(A0, 0xd0);
        c.set64(A1, 0);
        call(c, FN_1DC38);
    } else {
        call(c, FN_APPLY_RECTANGLE);
    }

    call(c, FN_1D810);
    let stream_value = c.u64(V0);
    c.set64(A0, stream_value);
    c.set64(RA, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x10));
    c.jump = ps2_rt::OptAddr::Some(FN_INDEX_ZONE_16);
}


/// `FUN_001bd360` — "screen occupancy": combines two tests to know
/// whether the special full-screen mode applies.
///
/// - Arguments: none. Return v0 = 0 or 1:
///   1 if `FUN_001bd2d8()` returns non-zero AND the object 0x002d97d0 is not
///   6 AND bit 0 of the 16-bit word 0x0031d1de is set.
/// - Role in the game: called 75 times (shared display test).
/// - Uncertainty: TODO: name it after the callers.
pub fn test_full_display_screen(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x20);
    c.set32(SP, sp);
    c.wd(sp, c.u64(S0));
    c.wd(sp.wrapping_add(0x10), c.u64(RA));
    call(c, FN_2D97D0);
    c.set32(S0, c.u32(V0));
    call(c, FN_1BD2D8);
    let active_value = c.u32(V0);
    let value = if active_value != 0 && c.u32(S0) != 6 {
        c.lh(0x0031_d1de) & 1
    } else {
        0
    };
    c.set32(V0, value);
    c.set64(RA, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x20));
    return_value(c);
}

/// `FUN_001adde0` — termination of a game sequence: chains the closing of the
/// subsystems then resets the flags of the object 0x003172f0.
///
/// - Arguments: none. Return: none (v0 = value left by the last
///   call).
/// - Steps: if the byte 0x00317300 is zero, simple return. Otherwise, in order:
///   `FUN_001bf2b8`, `FUN_00121c18(0)`, `FUN_001adef0`, `FUN_001d80f0`,
///   `FUN_001b8bc8`, `FUN_001da0c8`, `FUN_001df758`, `FUN_001b0ba0`,
///   `FUN_001cee48`, `FUN_001cb898`, `FUN_00214c90`, `FUN_001aee98`,
///   `FUN_001adea8(1)`, `FUN_001b4488`, `FUN_001b1630`, `FUN_001ccc40`,
///   `FUN_001b41a0`; then reset of the word 0x00319368, of the bytes
///   0x00318a42 and 0x00317300.
/// - Uncertainty: role of each subsystem (TODO: name them after the
///   callers).
pub fn finish_sequence(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x20);
    c.set32(SP, sp);
    c.wd(sp, c.u64(S0));
    c.wd(sp.wrapping_add(0x10), c.u64(RA));
    c.set32(S0, 0x0031_72f0);
    c.set32(V0, 0x0031_0000); // `lui v0, 0x0031`: value returned if the byte is zero
    if c.lb(0x0031_7300) == 0 {
        c.set64(S0, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x20));
        return_value(c);
        return;
    }

    call(c, FN_1BF2B8);
    c.set64(A0, 0);
    call(c, FN_1_121C18);
    call(c, FN_1ADEF0);
    call(c, FN_1D80F0);
    call(c, FN_1B8BC8);
    call(c, FN_1DA0C8);
    call(c, FN_1DF758);
    call(c, FN_1B0BA0);
    call(c, FN_1CEE48);
    call(c, FN_1CB898);
    call(c, FN_2_214C90);
    call(c, FN_1AEE98);
    c.set32(A0, 1);
    call(c, FN_1ADEA8);
    call(c, FN_1B4488);
    call(c, FN_1B1630);
    call(c, FN_1B41A0);

    c.wh(0x0031_9368, 0);
    c.wb(0x0031_8a42, 0);
    c.wb(0x0031_7300, 0);
    c.set64(RA, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x20));
    return_value(c);
}

/// `FUN_001d25e0` — walks the 31 display objects and updates those that
/// carry a mark, then applies the opacity transitions.
///
/// - Arguments: none. Return: none (residual v0).
/// - Calculation, for i from 0 to 30, object = `FUN_001b4288(i)`:
///   1. if `(object->+0x10 & 0x00ff00ff) != 0` and `object->0 != 0` and
///      `byte[object+0xff] != 0xff`: `FUN_001072c0(object->0, lw[FUN_001b4288(byte[object+0xff])],
///      byte[object+0x101])`; then `FUN_001d2958(i)`;
///   2. if `byte[object+0xf9]` is non-zero: decrement it, and when it falls
///      to zero apply `FUN_0010a170(object->0, 0)` if `byte[object+0xf8] == 0xff`,
///      otherwise `FUN_001d26f8(object)` then `FUN_0010a1e0(object->0, lw[FUN_001b4288(byte[object+0xf8])])`.
/// - Uncertainty: the fields +0xf8/+0xf9/+0xff/+0x101 are assumed to be
///   (previous link, counter, texture link, channel); TODO: name
///   them after the callers.
pub fn met_a_day_31_objects(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x70);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x40), c.u64(S4));
    c.wd(sp.wrapping_add(0x50), c.u64(S5));
    c.set32(S4, 0x00ff_00ff); // mask of the mark fields
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.set32(S5, 0xff);
    c.wd(sp.wrapping_add(0x60), c.u64(RA));
    c.set32(S3, 0);
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp, c.u64(S0));

    let mut i: u32 = 0;
    loop {
        c.set64(A0, i as u64);
        call(c, FN_1B4288);
        let object = c.u32(V0);
        c.set32(S0, object);
        let mark = c.lw(object.wrapping_add(0x10)) & c.u32(S4);
        c.set32(S2, c.lw(object));
        if mark != 0 {
            let link_value = c.u32(S2);
            if link_value == 0 {
                c.set64(A0, i as u64);
                call(c, FN_1D2958);
            } else {
                let byte = c.lbu(object.wrapping_add(0xff));
                if byte == c.u32(S5) {
                    c.set64(A0, i as u64);
                    call(c, FN_1D2958);
                } else {
                    c.set64(A0, byte as u64);
                    call(c, FN_1B4288);
                    c.set32(A1, c.lw(c.u32(V0)));
                    c.set64(A0, link_value as u64);
                    c.set32(A2, c.lbu(object.wrapping_add(0x101)));
                    call(c, FN_1_1072C0);
                    c.set64(A0, i as u64);
                    call(c, FN_1D2958);
                }
            }
        }

        let counter = c.lbu(object.wrapping_add(0xf9));
        if counter != 0 {
            let rest = counter.wrapping_sub(1);
            c.set32(V0, rest);
            c.wb(object.wrapping_add(0xf9), rest as u8);
            if rest & 0xff == 0 {
                let link_value = c.lbu(object.wrapping_add(0xf8));
                c.set32(A0, link_value);
                if link_value != c.u32(S5) {
                    // 0x001d2698
                    call(c, FN_1B4288);
                    c.set32(S1, c.lw(c.u32(V0)));
                    if c.u32(S2) != 0 && c.u32(S1) != 0 {
                        c.set64(A0, object as u64);
                        call(c, FN_1D26F8);
                        if c.u32(V0) != 0 {
                            c.set64(A0, c.u64(S2));
                            c.set64(A1, c.u64(S1));
                            call(c, FN_1_10A1E0);
                        }
                    }
                } else {
                    c.set64(A0, c.u64(S2));
                    c.set64(A1, 0);
                    call(c, FN_1_10A170);
                }
            }
        }

        i = i.wrapping_add(1);
        c.set32(S3, i);
        c.set64(V0, (((i as i32 as i64) < 31) as u64));
        if c.u64(V0) == 0 {
            break;
        }
    }

    c.set64(RA, c.ld(sp.wrapping_add(0x60)));
    c.set64(S5, c.ld(sp.wrapping_add(0x50)));
    c.set64(S4, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x70));
    return_value(c);
}

/// `FUN_001c90c0` — predicate: is the slot 0x003172f0 inactive?
///
/// - Arguments: none. Return v0 = 0 if the slot is occupied, -1 (0xffffffff)
///   if all the flags are off and the mask 0xff00ff0000000000 of the
///   64-bit word 0x00319328 is zero.
pub fn slot_3172f0_is_free(c: &mut Ctx) {
    let base: u32 = 0x0031_72f0;
    let free_data = c.lb(base.wrapping_add(0x2100)) == 0
        && c.lb(base.wrapping_add(0x211a)) == 0
        && (c.lb(base.wrapping_add(0x2114)) as i32) < 0
        && c.lbu(base.wrapping_add(0x2074)) == 0;
    if !free_data {
        return_value_value(c, 0);
        return;
    }
    let byte = c.lbu(base.wrapping_add(0x175b));
    if c.lb(base.wrapping_add(0x14)) != 0 {
        return_value_value(c, 0);
        return;
    }
    c.set32(V0, 0xffff_ffff);
    if byte != 0 {
        return_value_value(c, 0);
        return;
    }
    let word_value = c.ld(base.wrapping_add(0x2138));
    if word_value & 0xff00_ff00_0000_0000 != 0 {
        c.set32(V0, 0);
    }
    return_value(c);
}

/// `FUN_001c91e0` — stops or marks the 18 display objects: if
/// `FUN_001b1100()` signals an end, marks with one bit each object whose byte
/// +0x1c8 is non-zero.
///
/// - Arguments: none. Return v0 = 1 if an object was marked (or if
///   `FUN_001b1100()` returns non-zero), 0 otherwise.
/// - Calculation: for i from 0 to 17, object = `FUN_001b4288(i)`; if `lb[object+0x1c8]`
///   is non-zero, sets bit i of the word 0x003192f4 and stops there.
pub fn mark_18_objects(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x50);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.wd(sp.wrapping_add(0x40), c.u64(RA));
    c.set32(S2, 1);
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp, c.u64(S0));
    call(c, FN_1B1100);

    if c.u32(V0) != 0 {
        c.set32(V0, c.u32(S2)); // v0 = 1
    } else {
        c.set32(S2, 0);
        c.set32(S1, 0x0031_72f0);
        c.set32(S0, 0);
        c.set32(S3, 1);
        loop {
            if (c.u32(S0) as i32 as i64) >= 18 {
                c.set32(V0, c.u32(S2));
                break;
            }
            c.set64(A0, c.u64(S0));
            call(c, FN_1B4288);
            let byte = c.lb(c.u32(V0).wrapping_add(0x1c8));
            // delay slot: v1 = 1 << i, value used as mask
            c.set32(V1, c.u32(S3) << (c.u32(S0) & 31));
            if byte != 0 {
                let word_value = c.lw(c.u32(S1).wrapping_add(0x2004));
                c.set32(S2, 1);
                let word_value = word_value | c.u32(V1);
                c.ww(c.u32(S1).wrapping_add(0x2004), word_value);
                c.set32(V0, 1);
                break;
            }
            c.set32(S0, c.u32(S0).wrapping_add(1));
        }
    }

    c.set64(RA, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x50));
    return_value(c);
}

/// `FUN_001c9590` — inserts a display object at the index `byte[a0]`.
///
/// - Arguments: a0 = pointer to the index (1 byte), a1 = data pointer,
///   a2 = type (must be < 2). Return v0 = 0 on success,
///   -1 if the index is invalid or the type out of range.
/// - Steps: `FUN_001b4288(index)` (object), `FUN_001b4278(index)` (availability
///   test), 0x003188e0 = type, then `FUN_001d8d58(index, data, 0,
///   0, type)`; if that returns 0, `FUN_001d9ae0(index, byte[object+0xaa4],
///   0, 0)` and return -1.
pub fn insert_object_a_index(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x70);
    c.set32(SP, sp);
    c.set32(V0, 0x0031_0000);
    c.wd(sp.wrapping_add(0x40), c.u64(S4));
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.set32(S4, 0x0031_72f0);
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.set64(S3, c.u64(A2));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.set64(S2, c.u64(A1));
    c.wd(sp.wrapping_add(0x60), c.u64(RA));
    c.set64(S1, c.u64(A0));
    c.wd(sp.wrapping_add(0x50), c.u64(S5));
    c.wd(sp, c.u64(S0));
    c.wb(0x0031_9417, 0);
    if c.u64(S1) == 0 {
        c.set32(V0, 0xffff_ffff);
        epilogue(c, sp);
        return;
    }

    let index_value = c.lbu(c.u32(S1));
    c.set32(S0, index_value);
    c.set64(A0, c.u64(S0));
    call(c, FN_1B4288);
    c.set64(S5, c.u64(V0));
    c.ww(0x0031_88b0, c.u32(S2));
    c.set64(A0, c.u64(S0));
    call(c, FN_1B4278);
    if c.u64(V0) == 0 || c.u64(S3) >= 2 {
        c.set32(V0, 0xffff_ffff);
        epilogue(c, sp);
        return;
    }

    c.set64(T0, c.u64(S3));
    c.set64(A0, c.u64(S0));
    c.set64(A2, 0);
    c.set64(A3, 0);
    c.set64(A1, c.u64(S1));
    call(c, FN_1D8D58);
    if c.u64(V0) != 0 {
        c.set32(V0, 0);
    } else {
        c.set32(A1, c.lbu(c.u32(S5).wrapping_add(0x0aa4)));
        c.set64(A0, c.u64(S0));
        c.set64(A2, 0);
        c.set64(A3, 0);
        call(c, FN_1D9AE0);
        c.set32(V0, 0xffff_ffff);
    }
    epilogue(c, sp);
}

/// Common end of the functions with a 0x70-byte frame (S0..S5, ra).
fn epilogue(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x60)));
    c.set64(S5, c.ld(sp.wrapping_add(0x50)));
    c.set64(S4, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x70));
    return_value(c);
}

/// `FUN_00294578` — state of the two transfer slots of the object
/// 0x006ea790: returns a code depending on whether they are free, busy or being
/// freed.
///
/// - Arguments: none. Return v0:
///   - 0 if nothing to report, otherwise the value of the 16-bit word 0x006ea892;
///   - 0x2000 / 0x2001 if slot 0 (0x006ea898) / 1 (0x006ea89c) is
///     busy (word != 0 and != -1);
///   - 0x1000 / 0x1001 if `FUN_002d85a8(0)` still reports activity on the
///     matching slot; the freed slots are reset to 0.
pub fn two_state_transfers(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x30);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp, c.u64(S0));
    c.wd(sp.wrapping_add(0x20), c.u64(RA));
    let base = 0x006e_a790;
    c.set32(S0, base);
    c.set64(S1, 0);

    let first_value = c.lw(base.wrapping_add(0x108));
    if first_value != 0 {
        if first_value != 0xffff_ffff {
            c.set32(V0, 0x2000);
            epilogue_30(c, sp);
            return;
        }
        c.set64(A0, 0);
        call(c, FN_2D85A8);
        if c.u64(V0) != 0 {
            c.set32(V0, 0x1000);
            epilogue_30(c, sp);
            return;
        }
        c.ww(base.wrapping_add(0x108), 0);
    }

    let second = c.lw(base.wrapping_add(0x10c));
    if second != 0 {
        if second != 0xffff_ffff {
            c.set32(V0, 0x2001);
            epilogue_30(c, sp);
            return;
        }
        c.set64(A0, 0);
        call(c, FN_2D85A8);
        if c.u64(V0) != 0 {
            c.set32(V0, 0x1001);
            epilogue_30(c, sp);
            return;
        }
        c.ww(base.wrapping_add(0x10c), 0);
    }
    c.set32(V0, c.lhu(base.wrapping_add(0x102)));

    if c.u64(V0) != 0 {
        c.set64(S1, c.u64(V0));
    }
    c.set64(V0, c.u64(S1));
    epilogue_30(c, sp);
}

/// Common end of the functions with a 0x30-byte frame (S0, S1, ra).
fn epilogue_30(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x30));
    return_value(c);
}

/// `FUN_001c0b38` — chooses the display mode of an object (state machine on
/// the state bytes 0x00317300 / 0x003193ee).
///
/// - Arguments: a0 = object identifier, a1 = fallback state value.
///   Return v0 = state kept (0, 1, 2, 3 or a1), also written to the bytes
///   +0x2fd / +0x2fe of the object.
/// - Steps: object = `FUN_001b4288(a0)`; state = `FUN_001c0af0(object->+0x290,
///   object->+0x254)`; depending on `lbu[object+0x110]`, `lw[object+0x2c8]`,
///   `FUN_001c7220(a0, object)`, `lb[object+0xa8c]` and `FUN_001bb320(a0, 1, ..)`
///   the state is recalculated.
/// - Uncertainty: exact role of the fields (TODO: name them after the callers).
pub fn choose_display_mode(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x60);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.wd(sp, c.u64(S0));
    c.set64(S2, c.u64(A0));
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.set64(S0, c.u64(A1));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp.wrapping_add(0x50), c.u64(RA));
    c.wd(sp.wrapping_add(0x40), c.u64(S4));
    call(c, FN_1B4288);

    c.set64(S1, c.u64(V0));
    c.set32(A0, c.lw(c.u32(S1).wrapping_add(0x290)));
    c.set32(A1, c.lw(c.u32(S1).wrapping_add(0x254)));
    call(c, FN_1C0AF0);
    c.set64(S3, c.u64(V0));

    // Byte +0x110: fast path, the state kept is 0.
    if c.lbu(c.u32(S1).wrapping_add(0x110)) != 0 {
        c.set64(S0, 0);
        c.wb(c.u32(S1).wrapping_add(0x2fe), c.u32(S3) as u8);
        c.set64(V0, c.u64(S0));
        c.wb(c.u32(S1).wrapping_add(0x2fd), 0);
        epilogue_60(c, sp);
        return;
    }

    // 0x001c0b88
    c.set32(V0, 0xffff_ffff);
    if c.u64(S0) != c.u64(V0) {
        c.wb(c.u32(S1).wrapping_add(0x2fe), c.u32(S3) as u8);
        let result = c.u32(S0);
        c.set64(V0, c.u64(S0));
        c.wb(c.u32(S1).wrapping_add(0x2fd), result as u8);
        epilogue_60(c, sp);
        return;
    }

    // 0x001c0b90: state = state computed by FUN_001c0af0
    c.set64(S0, c.u64(S3));
    c.set64(S4, 0);
    if c.u64(S0) == 0 {
        let word_value = c.lw(c.u32(S1).wrapping_add(0x2c8)) & 0x00ff_ffff;
        c.set64(S0, ((0u64 < word_value as u64) as u64));
    }

    c.set32(V0, 3);
    if c.u64(S0) == 3 {
        c.set64(A0, c.u64(S2));
        c.set64(A1, c.u64(S1));
        call(c, FN_1C7220);
        let byte = c.lb(c.u32(S1).wrapping_add(0xa8c));
        if c.u64(V0) == 0 {
            c.set32(S4, 1);
            c.set32(S0, 2);
        }
        c.set32(V0, 2);
        if byte == 0 {
            c.set32(S0, 2);
        }
    }

    // 0x001c0be4
    if c.u64(S0) != 2 {
        c.wb(c.u32(S1).wrapping_add(0x2fe), c.u32(S3) as u8);
        let result = c.u32(S0);
        c.set64(V0, c.u64(S0));
        c.wb(c.u32(S1).wrapping_add(0x2fd), result as u8);
        epilogue_60(c, sp);
        return;
    }

    c.set32(V1, c.lb(0x0031_93ee));
    c.set32(A1, 1);
    c.set64(A0, c.u64(S2));
    if c.u64(V1) != 0 {
        c.set64(S0, c.u64(A1));
    }
    call(c, FN_1BB320);
    if c.u64(V0) != 0 {
        c.set64(S0, c.u64(S4) ^ 1);
    }
    c.wb(c.u32(S1).wrapping_add(0x2fe), c.u32(S3) as u8);
    let result = c.u32(S0);
    c.set64(V0, c.u64(S0));
    c.wb(c.u32(S1).wrapping_add(0x2fd), result as u8);
    epilogue_60(c, sp);
}

/// Common end of the functions with a 0x60-byte frame (S0..S4, ra).
fn epilogue_60(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x50)));
    c.set64(S4, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x60));
    return_value(c);
}

/// `FUN_001e2188` — advances the linked list of objects 0x00662ff0: purges
/// the entries whose counter +3 falls to zero, frees those whose object is
/// inactive, then updates the others.
///
/// - Arguments: none. Return v0 = number of entries walked through.
/// - Steps per entry: if `byte[+3] != 0`: decrement it and move to the next;
///   otherwise `FUN_002d8640(word[+8])`; if its return is zero, detach
///   the entry and move to the next. Otherwise: duration = `half[+4]`; if non-zero,
///   `quantum = (half16[+6] - 1) << 8 / duration` (0 if the remainder is <= 0, with
///   `FUN_002d7be0`), then `FUN_001e1f58(byte[+1], byte[+2], entry+0x10)`,
///   `FUN_002947a8(entry+0x10, quantum, &local)`, `FUN_002d7a28(word[+8], ...)`
///   and `FUN_002d7a78(word[+8], result)`.
/// - Uncertainty: the object chain is assumed to be the queue of text
///   animations; TODO: name it after the callers.
pub fn advance_objects_list(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x80);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x20), c.u64(S1));
    c.wd(sp.wrapping_add(0x60), c.u64(S5));
    c.wd(sp.wrapping_add(0x50), c.u64(S4));
    c.set64(S5, 0);
    c.set32(S1, c.lw(0x0066_2ff0));
    c.set32(S4, 0x0066_2ff0);
    c.wd(sp.wrapping_add(0x70), c.u64(RA));
    c.wd(sp.wrapping_add(0x40), c.u64(S3));
    c.wd(sp.wrapping_add(0x30), c.u64(S2));
    c.wd(sp.wrapping_add(0x10), c.u64(S0));

    let mut input = c.u32(S1);
    let mut previous = c.u32(S4);
    let mut traversed: u32 = 0;
    if input == 0 {
        c.set64(V0, c.u64(S5));
        epilogue_80(c, sp);
        return;
    }

    let mut next_value;
    loop {
        let count_item = c.lbu(input.wrapping_add(0x03));
        if count_item != 0 {
            next_value = c.lw(input.wrapping_add(0x0c));
            c.wb(input.wrapping_add(0x03), count_item.wrapping_sub(1) as u8);
            previous = input.wrapping_add(0x0c);
        } else {
            let object = c.lw(input.wrapping_add(0x08));
            c.set32(S2, object);
            c.set64(A0, c.u64(S2));
            call(c, FN_2D8640);
            if c.u64(V0) == 0 {
                next_value = c.lw(input.wrapping_add(0x0c));
                c.wb(input, 0);
                c.ww(previous, next_value);
            } else {
                let duration = c.lh(input.wrapping_add(0x04)) as i32;
                let quantum;
                if duration == 0 {
                    quantum = 0u32;
                } else {
                    let rest = c.lhu(input.wrapping_add(0x06)).wrapping_sub(1);
                    c.set32(V0, rest);
                    let top_value = rest << 16;
                    c.wh(input.wrapping_add(0x06), rest as u16);
                    let value = ((top_value as i32) >> 16) as u32;
                    c.set32(V0, value);
                    let divide = value << 8;
                    if (value as i32) > 0 {
                        if duration == 0 {
                            c.breakpoint();
                        }
                        c.div(divide as i32, duration);
                        quantum = c.lo as u32;
                        c.set32(S3, quantum);
                    } else {
                        c.set64(S3, 0);
                        c.set64(A0, c.u64(S2));
                        call(c, FN_2D7BE0);
                        quantum = 0u32;
                    }
                }
                let base = input.wrapping_add(0x10);
                c.set32(S0, base);
                c.set32(A0, c.lbu(input.wrapping_add(0x01)));
                c.set32(A1, c.lbu(input.wrapping_add(0x02)));
                c.set64(A2, c.u64(S0));
                c.set32(S4, input.wrapping_add(0x0c));
                call(c, FN_1E1F58);
                c.set64(A0, c.u64(S0));
                c.set64(A1, quantum as u64);
                c.set64(A2, sp as u64);
                call(c, FN_2_2947A8);
                c.set32(A1, c.lw(sp));
                c.set64(S0, c.u64(V0));
                c.set64(A0, c.u64(S2));
                call(c, FN_2D7A28);
                c.set64(A0, c.u64(S2));
                c.set64(A1, c.u64(S0));
                call(c, FN_2D7A78);
                next_value = c.lw(input.wrapping_add(0x0c));
            }
        }
        input = next_value;
        c.set32(S1, input);
        traversed = traversed.wrapping_add(1);
        c.set32(S5, traversed);
        if input == 0 {
            break;
        }
    }
    c.set64(V0, c.u64(S5));
    epilogue_80(c, sp);
}

/// Common end of the functions with a 0x80-byte frame (S0..S5, ra).
fn epilogue_80(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x70)));
    c.set64(S5, c.ld(sp.wrapping_add(0x60)));
    c.set64(S4, c.ld(sp.wrapping_add(0x50)));
    c.set64(S3, c.ld(sp.wrapping_add(0x40)));
    c.set64(S2, c.ld(sp.wrapping_add(0x30)));
    c.set64(S1, c.ld(sp.wrapping_add(0x20)));
    c.set64(S0, c.ld(sp.wrapping_add(0x10)));
    c.set32(SP, sp.wrapping_add(0x80));
    return_value(c);
}

/// `FUN_002e8c28` — formats a number (double + integer) into a buffer via the
/// original string library.
///
/// - Arguments: a0 = pointer to the integer value, a1 = pointer to the
///   floating value. Return v0 = result of `FUN_002e2e00` (state identifier)
///   if a check fails, otherwise 0.
/// - Steps: checks `FUN_002e7e60` / `FUN_002ec198` on the two
///   arguments, building of a small descriptor on the stack
///   (1, 0x00577c48, a0, a1, 0), then `FUN_002e7e98` or `FUN_002ed118` +
///   marker 0x21, finally `FUN_002eb7a0(descriptor)`.
/// - Uncertainty: exact roles of 0x00577c48 (format string) and of the class
///   codes 2/3; TODO: name them after the callers.
pub fn formate_count_double(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x90);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x40), c.u64(S1));
    c.wd(sp.wrapping_add(0x30), c.u64(S0));
    c.set64(S1, c.u64(A1));
    c.set64(S0, c.u64(A0));
    c.wd(sp.wrapping_add(0x70), c.u64(S4));
    c.wd(sp.wrapping_add(0x60), c.u64(S3));
    c.wd(sp.wrapping_add(0x80), c.u64(RA));
    c.wd(sp.wrapping_add(0x50), c.u64(S2));
    call(c, FN_2E2E00);
    c.set64(S3, c.u64(V0));

    c.set32(V1, 0xffff_ffff);
    c.set32(V0, 0x0057_0000);
    c.set32(S4, c.lw(0x0057_7b88));
    if c.u64(S4) == c.u64(V1) {
        c.set64(V0, c.u64(S3));
        epilogue_90(c, sp);
        return;
    }

    c.set64(A0, c.u64(S1));
    call(c, FN_2E7E60);
    if c.u64(V0) == 0 {
        c.set64(A0, c.u64(S0));
        call(c, FN_2E7E60);
        if c.u64(V0) == 0 {
            c.set64(S2, 0);
            c.set64(A0, c.u64(S1));
            c.set64(A1, c.u64(S2));
            call(c, FN_2EC198);
            if c.u64(V0) == 0 {
                c.set64(A0, c.u64(S0));
                c.set64(A1, c.u64(S2));
                call(c, FN_2EC198);
                if c.u64(V0) == 0 {
                    c.set32(V0, 0x0057_7c48);
                    c.set32(V1, 1);
                    c.wd(sp.wrapping_add(0x08), c.u64(S0));
                    c.wd(sp.wrapping_add(0x10), c.u64(S1));
                    c.set32(A0, 2);
                    c.ww(sp, 1);
                    c.ww(sp.wrapping_add(0x04), 0x0057_7c48);
                    c.wd(sp.wrapping_add(0x18), c.u64(S2));
                    c.ww(sp.wrapping_add(0x20), 0);

                    let mut marker = 0u32;
                    let mut go_at_common = false;
                    if c.u64(S4) != 2 {
                        c.set64(A0, sp as u64);
                        call(c, FN_2E7E98);
                        if c.u64(V0) != 0 {
                            marker = c.lw(sp.wrapping_add(0x20));
                            go_at_common = true;
                        }
                    }
                    if !go_at_common {
                        call(c, FN_2ED118);
                        c.ww(c.u32(V0), 0x21);
                        marker = c.lw(sp.wrapping_add(0x20));
                    }
                    if marker != 0 {
                        call(c, FN_2ED118);
                        c.ww(c.u32(V0), marker);
                    }
                    c.set64(V0, c.u64(S2));
                    epilogue_90(c, sp);
                    return;
                }
            }
        }
    }
    c.set64(V0, c.u64(S3));
    epilogue_90(c, sp);
}

/// Common end of the functions with a 0x90-byte frame (S0..S4, ra).
fn epilogue_90(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x80)));
    c.set64(S4, c.ld(sp.wrapping_add(0x70)));
    c.set64(S3, c.ld(sp.wrapping_add(0x60)));
    c.set64(S2, c.ld(sp.wrapping_add(0x50)));
    c.set64(S1, c.ld(sp.wrapping_add(0x40)));
    c.set64(S0, c.ld(sp.wrapping_add(0x30)));
    c.set32(SP, sp.wrapping_add(0x90));
    return_value(c);
}


/// `FUN_001e5ff8` — advances the circular queue of 0x003172f0: inserts a
/// bit in the first entry, shifts the following words, then calls the
/// processing `FUN_001cff60`.
///
/// - Arguments: none. Return v0 = 1 if the operation was started (or if the
///   queue is full: byte 0x00319426 >= 3), 0 otherwise.
/// - Steps:
///   1. guards: `lb[0x0031942b] > 0`, `lb[0x0031942a] != 0`;
///   2. `word[0x003172f0+0x203c] |= 1 << lw[0x003172f0+0x2080]`, then
///      `lb[0x0031942b] -= 1`; if the byte stays positive, shifts the
///      words of the queue by one step (`word[i] = word[i+1]` for i < byte);
///   3. `FUN_001cff60(entry, 7)`; if its return is non-zero, increments
///      `lb[0x00319426]`;
///   4. repeats while `lb[0x0031942b] > 0` and `lb[0x00319426] < 3`.
/// - Uncertainty: the queue is assumed to be a rotation of frames; TODO:
///   name it after the callers.
pub fn advance_file_circular(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x50);
    c.set32(SP, sp);
    c.set32(A0, 0x0031_0000);
    c.wd(sp.wrapping_add(0x30), c.u64(S3));
    c.set32(V1, 0x0031_72f0);
    c.wd(sp.wrapping_add(0x40), c.u64(RA));
    c.wd(sp.wrapping_add(0x20), c.u64(S2));
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.wd(sp, c.u64(S0));
    let base: u32 = 0x0031_72f0;
    c.set64(S3, 0);
    let byte = c.lb(base.wrapping_add(0x213b));
    if (byte as i32 as i64) <= 0 {
        c.set64(V0, c.u64(S3));
        epilogue_50(c, sp);
        return;
    }
    let active_value = c.lb(base.wrapping_add(0x213a));
    c.set64(V0, c.u64(S3));
    if active_value == 0 {
        epilogue_50(c, sp);
        return;
    }
    let level_value = c.lb(base.wrapping_add(0x213c));
    c.set32(S3, 1);
    c.set64(V0, ((level_value as i32 as i64) < 3) as u64);
    if c.u64(V0) == 0 {
        c.set64(V0, c.u64(S3));
        epilogue_50(c, sp);
        return;
    }

    c.set64(S0, base as u64);
    c.set64(S2, 0x0031_0000);
    c.set32(S1, 1);
    c.set32(A2, c.lw(base.wrapping_add(0x2080)));

    loop {
        // 0x001e6050: insertion of the bit
        c.set64(A1, 0);
        c.set32(A0, c.lw(base.wrapping_add(0x203c)));
        c.set32(V1, c.lbu(base.wrapping_add(0x213b)));
        c.set32(V0, c.u32(S1) << (c.u32(A2) & 31));
        let word_value = c.u32(A0) | c.u32(V0);
        let rest = c.u32(V1).wrapping_sub(1);
        c.ww(base.wrapping_add(0x203c), word_value);
        c.set32(V0, rest << 24);
        c.wb(base.wrapping_add(0x213b), rest as u8);

        if (c.u32(V0) as i32) > 0 {
            // 0x001e6078: shift of the queue
            let file = c.u32(S2).wrapping_add(0x72f0);
            let mut cursor = file.wrapping_add(0x2080);
            loop {
                let next_value = c.lw(cursor.wrapping_add(4));
                c.set32(A1, c.u32(A1).wrapping_add(1));
                c.ww(cursor, next_value);
                cursor = cursor.wrapping_add(4);
                c.set32(V0, c.lb(file.wrapping_add(0x213b)));
                c.set64(V0, (((c.u64(A1) as i64) < (c.u64(V0) as i64)) as u64));
                if c.u64(V0) == 0 {
                    break;
                }
            }
        }

        // 0x001e60a0
        c.set64(A0, c.u64(A2));
        c.set32(A1, 7);
        call(c, FN_1CFF60);
        if c.u64(V0) != 0 {
            let next_value = c.lbu(base.wrapping_add(0x213c)).wrapping_add(1);
            c.wb(base.wrapping_add(0x213c), next_value as u8);
        }

        let byte = c.lb(base.wrapping_add(0x213b));
        c.set64(V0, c.u64(S3));
        if (byte as i32 as i64) <= 0 {
            break;
        }
        let level_value = c.lb(base.wrapping_add(0x213c));
        c.set64(V0, ((level_value as i32 as i64) < 3) as u64);
        if c.u64(V0) == 0 {
            break;
        }
        c.set32(A2, c.lw(base.wrapping_add(0x2080)));
    }

    c.set64(V0, c.u64(S3));
    epilogue_50(c, sp);
}

/// Common end of the functions with a 0x50-byte frame (S0..S3, ra).
fn epilogue_50(c: &mut Ctx, sp: u32) {
    c.set64(RA, c.ld(sp.wrapping_add(0x40)));
    c.set64(S3, c.ld(sp.wrapping_add(0x30)));
    c.set64(S2, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x50));
    return_value(c);
}

/// `FUN_002d28e8` — reads the button word of the current controller.
///
/// - Arguments: none (a0..a2 are passed as zero by the caller, the function does not
///   read them). Return v0 = `lhu[*(0x002d2730()) + 4]`, that is to say the 16-bit
///   button word of the current controller entry.
/// - Role in the game: called every frame by `read_pad_and_setting_speed`.
pub fn read_buttons_word(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));
    call(c, FN_2D2730);
    let input = c.u32(V0).wrapping_add(0x04);
    c.set32(V0, c.lhu(input));
    c.set64(RA, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x10));
    return_value(c);
}

/// `FUN_002d29b8` — reads a byte of the controller in the current entry.
///
/// - Arguments: a0..a3 (only a3 is used: index added to the entry pointer;
///   the caller passes 0..3 for the four axes). Return v0 = `lbu[entry + 0xc]`.
/// - Role in the game: called four times per frame by
///   `read_pad_and_setting_speed` (bytes 0x003038fc..0x3038ff).
pub fn read_byte_pad(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x20);
    c.set32(SP, sp);
    c.wd(sp, c.u64(S0));
    c.set64(S0, c.u64(A2));
    c.wd(sp.wrapping_add(0x10), c.u64(RA));
    c.set64(A2, c.u64(A3));
    call(c, FN_2D2730);
    let address_value = c.u32(V0).wrapping_add(c.u32(S0));
    c.set64(RA, c.ld(sp.wrapping_add(0x10)));
    c.set32(V0, c.lbu(address_value.wrapping_add(0x0c)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x20));
    return_value(c);
}

/// `FUN_0019bb60` — like `skip_if_object_3136d0_active`, but delegates to
/// `FUN_00194780` (processing variant).
///
/// - Arguments: none. Return: that of `FUN_00194780` if it is called, otherwise
///   v0/v1 unchanged. Residual value: v0 = 0x00310000 (`lui`), v1 = object.
pub fn skip_if_object_3136d0_active_again(c: &mut Ctx) {
    c.set32(V0, 0x0031_0000);
    let object = c.lw(0x0031_36d0);
    c.set32(V1, object);
    if object != 0 {
        c.jump = ps2_rt::OptAddr::Some(FN_3_194780);
        return;
    }
    return_value(c);
}

/// `FUN_0019bb80` — variant of `FUN_0019bb60` that delegates to `FUN_001947b0`.
///
/// - Arguments: none. Return: that of `FUN_001947b0` if it is called, otherwise
///   v0/v1 unchanged (v0 = 0x00310000, v1 = object 0x003136d0).
pub fn skip_if_object_3136d0_active_ter(c: &mut Ctx) {
    c.set32(V0, 0x0031_0000);
    let object = c.lw(0x0031_36d0);
    c.set32(V1, object);
    if object != 0 {
        c.jump = ps2_rt::OptAddr::Some(FN_3_1947B0);
        return;
    }
    return_value(c);
}

/// `FUN_00204970` — copies the value `+0xe0` of a second table into the field
/// +0xf4 of the object `i`, if it is non-zero.
///
/// - Arguments: a0 = object index, a1 = index in the second table.
///   Return: none (residual v0).
/// - Calculation: `object = lw[0x0066_78c0 + 4*a0]` (table of pointers); if
///   `lh[object] != 0`, then `v = lw[object + 4*a1 + 0xe0]` and, if `v != 0`,
///   `ww[object + 0xf4] = v`.
pub fn copy_value_e0_to_f4(c: &mut Ctx) {
    // Base of the table: `lui v0,0x6700` then `addiu v0,v0,0xffff8740`
    // (0x00670000 - 0x78c0 = 0x00668740). The old value 0x006678c0 was
    // wrong: pointer, branch and v0 differed (bench failure "v0 wrong").
    let table = 0x0066_8740u32;
    let index = c.u32(A0) << 2;
    let object = c.lw(index.wrapping_add(table));
    c.set32(A0, object);
    let empty_value = c.lh(object) == 0; // value read before v0 is overwritten
    c.set32(V0, c.u32(A1) << 2);
    if empty_value {
        return_value(c);
        return;
    }
    let value = c.lw(object.wrapping_add(c.u32(V0)).wrapping_add(0xe0));
    c.set32(V0, value);
    if value != 0 {
        c.ww(object.wrapping_add(0xf4), value);
    }
    return_value(c);
}

/// `FUN_0010e2d0` — programs a DMA transfer (descriptor at 0x0057f7d0, word 0
/// = 0xf0000000, word 8 = 0, size at +0x10) then updates the zone.
///
/// - Arguments: none. Return: that of `FUN_0010e2b0` (terminal jump).
pub fn program_transfer_and_maj(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));
    call(c, FN_BASE_ZONE_ACTIVE);
    let zone = c.u32(V0);
    c.wd(zone, 0xf000u64 << 16);
    c.set32(A0, zone.wrapping_add(0x10));
    c.wd(zone.wrapping_add(0x08), 0);
    call(c, FN_INDEX_ZONE_16);
    c.set64(RA, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x10));
    c.jump = ps2_rt::OptAddr::Some(FN_1_10E2B0);
}

/// `FUN_0011fc58` — publishes to the GS registers 0x12000080/0x70/0x90/0xa0 the
/// current values (alternating double buffer).
///
/// - Argument: a0 = address of a 0x20-byte structure (fields +0, +0x10,
///   +0x18). Return: v0 = 0x00580000 if the byte 0x00580b24 is zero, otherwise the
///   computed delta (result of the last `or`).
/// - Calculation: if `lb[0x00580b24] != 0`, writes `((lw[0x00580b20] << 8) | 0x21) |
///   ld[structure+0]` to 0x12000000, `ld[structure+0x10]` to 0x12000070 and
///   0x12000090, `ld[structure+0x18]` to 0x120000a0, then
///   `ld[structure+0x18] - ((lw[0x00580b1c] << 12) | lw[0x00580b18])` to
///   0x12000080. Nothing else: the rest of the function (0x0011fce4) is unreachable
///   (the caller never jumps into it).
/// - Uncertainty: 0x12000080 and following are assumed to be GS display
///   registers (TODO: name them after the callers).
pub fn publish_double_buffer(c: &mut Ctx) {
    c.set32(V0, 0x0058_0000); // `lui v0, 0x0058`: value returned on both paths
    let structure = c.u32(A0);
    let field_0 = c.ld(structure);
    let field_18 = c.ld(structure.wrapping_add(0x18));
    // `beq v1, zero`: the writes only take place if the byte 0x00580b24 is
    // NON zero (the opposite had been coded here: invisible to the bench, the
    // targets being GS registers and not RAM).
    if c.lb(0x0058_0b24) == 0 {
        return_value(c);
        return;
    }
    // `sll` (32 bits) then 64-bit `or` with 0x21: v0 is SIGN-extended
    // before the `or`, so the high 32 bits are 0xffffffff as soon as bit 31
    // is set. The old version zero-extended: GS write 0x12000000 at 64 bits
    // differed (bench failure "64 bits vs signed 32 bits").
    let v0 = ((((c.lw(0x0058_0b20) << 8) as i32) as i64) as u64) | 0x21;
    // 1st record: address 0x12000000 (the `ori 0x80` only happens afterwards).
    c.wd(0x1200_0000, v0 | field_0);
    let middle = c.ld(structure.wrapping_add(0x10));
    c.wd(0x1200_0070, middle);
    c.wd(0x1200_0090, middle);
    c.wd(0x1200_00a0, field_18);
    // `sll v0, 12` then `or v0, v0, v1` in 64 bits: both operands are
    // sign-extended before the `or`, the final calculation is a `dsubu`.
    let top_value = (((c.lw(0x0058_0b1c) << 12) as i32) as i64) as u64;
    let bottom = (c.lw(0x0058_0b18) as i32 as i64) as u64;
    c.set64(V0, top_value | bottom); // game's v0 = result of the `or` (value returned)
    c.wd(0x1200_0080, field_18.wrapping_sub(top_value | bottom));
    return_value(c);
}

/// `FUN_00118bc0` — restores the drawing environment and redraws the frame
/// when the flag 0x00307eac is set.
///
/// - Arguments: none. Return: that of `FUN_0011d8a0` (last call).
/// - Steps: `FUN_0011d750(0x0057f7d0)`, `FUN_0011d798()`,
///   `FUN_0011dbf0(0xd0)`, `FUN_0011e350()`, `FUN_0011e3a8()`; then writing
///   of a descriptor of two 64-bit words at the address returned by
///   `FUN_0011e3a8` (word 0 = GS configuration built from the screen width
///   0x005803d0, word 1 = 6); then the series of drawings
///   (`FUN_0011e3c8`, `FUN_0011e0a8`, `FUN_0011d968(0x116)`,
///   `FUN_0011e2c8`, `FUN_0011e100`, `FUN_0011e308(0x200, 0x1a0)`,
///   `FUN_0011e100(0x200, 0x1a0)`, `FUN_0011db20(width >> 11)`), reset of the
///   flag and terminal jump into `FUN_0011d8a0`.
/// - Uncertainty: the descriptor pointer is the return of `FUN_0011e3a8`
///   (the original reads 0x00307eac into v0, then v0 is overwritten by the
///   intermediate calls): behaviour reproduced as is.
pub fn restore_drawing_environment(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x30);
    c.set32(SP, sp);
    c.wd(sp.wrapping_add(0x10), c.u64(S1));
    c.set32(S1, 0x0030_0000);
    c.wd(sp.wrapping_add(0x20), c.u64(RA));
    c.set32(V0, c.lw(flag_307eac));
    c.wd(sp, c.u64(S0));
    if c.u64(V0) == 0 {
        c.set64(RA, c.ld(sp.wrapping_add(0x20)));
        c.set64(S1, c.ld(sp.wrapping_add(0x10)));
        c.set64(S0, c.ld(sp));
        c.set32(SP, sp.wrapping_add(0x30));
        return_value(c);
        return;
    }

    c.set32(S0, 0x0058_0000);
    c.set32(A0, BASE_ZONE_DRAWING);
    call(c, FN_FILL_RECTANGLE);
    call(c, FN_1D798);
    c.set32(A0, 0xd0);
    c.set64(A1, 0);
    call(c, FN_1DBF0);
    call(c, FN_1E350);
    call(c, FN_1E3A8);

    // GS descriptor: word 0 = configuration, word 1 = 6.
    let descriptor = c.u32(V0);
    let width_value = c.lw(WIDTH_PUBLISHED_03D0) >> 6;
    // 64-bit word: the constants are composed in 64 bits by the game
    // (`ori t0, zero, 0x9000` then `dsll t0, 18` = 0x2_4000_0000), so bit
    // 33 of the descriptor must be kept (an `as u32` lost it).
    let mut word_value: u64 = (width_value & 0x3fff) as u64;
    word_value |= 0x0002_0000;
    word_value |= 0x0010_0000;
    c.wd(descriptor.wrapping_add(0x08), 6);
    word_value |= 0x2400_0000;
    word_value |= 0x9000u64 << 18;
    word_value |= 0x8000u64 << 20;
    c.wd(descriptor, word_value);

    call(c, FN_1E3C8);
    c.set64(A0, 0);
    call(c, FN_1E0A8);
    c.set32(A0, 0x116);
    call(c, FN_DRAW_SMALL_RECTANGLE);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, FN_1E2C8);
    c.set64(A0, 0);
    c.set64(A1, 0);
    call(c, FN_DRAW_TWO_RECTANGLES);
    c.set32(A0, 0x200);
    c.set32(A1, 0x1a0);
    call(c, FN_1E308);
    c.set32(A0, 0x200);
    c.set32(A1, 0x1a0);
    call(c, FN_DRAW_TWO_RECTANGLES);
    let width_value = c.lw(WIDTH_PUBLISHED_03D0);
    c.set32(A0, width_value >> 11);
    c.set64(A1, 0);
    call(c, FN_1DB20);

    c.ww(flag_307eac, 0);
    c.set64(RA, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(S0, c.ld(sp));
    c.set32(SP, sp.wrapping_add(0x30));
    c.jump = ps2_rt::OptAddr::Some(FN_1D8A0);
}

/// `FUN_0010eb38` — predicate: bit 14 of the return of `FUN_00173ab8`.
///
/// - Arguments: none. Return v0 = `(FUN_00173ab8() >> 14) & 1` (arithmetic
///   shift then mask).
/// - Uncertainty: role of `FUN_00173ab8` unknown (TODO: name it after its
///   callers).
pub fn bit_return_value_14(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.wd(sp, c.u64(RA));
    call(c, FN_1_173AB8);
    c.set32(V0, ((c.u32(V0) as i32) >> 14) as u32);
    c.set64(RA, c.ld(sp));
    c.set64(V0, c.u64(V0) & 1);
    c.set32(SP, sp.wrapping_add(0x10));
    return_value(c);
}

/// `FUN_0011ac78` — resets the 0x38-byte block 0x00580838 (performance totals)
/// then resets the EE cycle counter T0 to zero.
///
/// - Arguments: none. Return: none (residual v0/v1).
pub fn put_back_a_zero_performance_totals(c: &mut Ctx) {
    let sp = c.u32(SP).wrapping_sub(0x10);
    c.set32(SP, sp);
    c.set32(A0, 0x0058_0838);
    c.wd(sp, c.u64(RA));
    c.set64(A1, 0);
    c.set32(A0, 0x0058_0838);
    c.set32(A2, 0x38);
    call(c, FN_2EF0D0);
    c.set32(V1, 0x1000_0800);
    c.set64(RA, c.ld(sp));
    c.set32(V1, 0x1000_0800);
    c.ww(0x1000_0800, 0);
    c.set32(SP, sp.wrapping_add(0x10));
    return_value(c);
}
