//! "Leaf" functions (they call no other function), integer arithmetic.
//! List of candidates: working notes.
//!
//! Model to follow: `FUN_00100178` below (doc: address, role, arguments,
//! return, what remains uncertain).
//!
//! Unbounded loops (count read from RAM, linked list): each start of a block
//! calls `c.tick(address)` at the same place as the recompiled version, so that
//! the stop by execution budget falls exactly at the same point.

use crate::regs::*;
use crate::{Ctx, Rewritten};

const S1: usize = 17;
const S4: usize = 20;
const S5: usize = 21;
const S6: usize = 22;
const S7: usize = 23;

pub static TABLE: &[Rewritten] = &[
    Rewritten { address_value: 0x0010_0178, name_value: "base_plus_index_times_step", f: base_plus_index_times_step },
    Rewritten { address_value: 0x0010_14c0, name_value: "code_to_category", f: code_to_category },
    Rewritten { address_value: 0x0010_1528, name_value: "code_to_letter_ascii", f: code_to_letter_ascii },
    Rewritten { address_value: 0x0010_16f0, name_value: "find_record_300_bytes", f: find_record_300_bytes },
    Rewritten { address_value: 0x0010_1cb0, name_value: "find_input_2112_active_per_id", f: find_input_2112_active_per_id },
    Rewritten { address_value: 0x0010_2220, name_value: "copy_input_2112_in_table_end", f: copy_input_2112_in_table_end },
    Rewritten { address_value: 0x0010_29f0, name_value: "count_inputs_actives", f: count_inputs_actives },
    Rewritten { address_value: 0x0010_2a60, name_value: "active_input_next", f: active_input_next },
    Rewritten { address_value: 0x0010_3198, name_value: "check_pointer_active_input", f: check_pointer_active_input },
    Rewritten { address_value: 0x0010_3358, name_value: "add_delta_aux_inputs_fields", f: add_delta_aux_inputs_fields },
    Rewritten { address_value: 0x0010_37e8, name_value: "clear_127_slots", f: clear_127_slots },
    Rewritten { address_value: 0x0010_3828, name_value: "find_free_slot", f: find_free_slot },
    Rewritten { address_value: 0x0010_3c28, name_value: "define_two_parameters_globals", f: define_two_parameters_globals },
    Rewritten { address_value: 0x0010_3c40, name_value: "relocalise_pointers_array", f: relocalise_pointers_array },
    Rewritten { address_value: 0x0010_41c8, name_value: "write_value_per_type", f: write_value_per_type },
    Rewritten { address_value: 0x0010_42c0, name_value: "input_field_address", f: input_field_address },
    Rewritten { address_value: 0x0010_42e8, name_value: "read_value_per_type", f: read_value_per_type },
    Rewritten { address_value: 0x0010_4528, name_value: "add_delta_aux_two_arrays", f: add_delta_aux_two_arrays },
    Rewritten { address_value: 0x0010_4948, name_value: "find_input_triplet", f: find_input_triplet },
    Rewritten { address_value: 0x0010_49a0, name_value: "clear_input_per_key", f: clear_input_per_key },
    Rewritten { address_value: 0x0010_5180, name_value: "read_word_16_bits_sign", f: read_word_16_bits_sign },
    Rewritten { address_value: 0x0010_5330, name_value: "put_back_a_zero_three_tables", f: put_back_a_zero_three_tables },
    Rewritten { address_value: 0x0010_53c0, name_value: "add_delta_at_words_array", f: add_delta_at_words_array },
    Rewritten { address_value: 0x0010_58f8, name_value: "epilogue_write_s1_return_it_less", f: epilogue_write_s1_return_it_less },
    Rewritten { address_value: 0x0010_5a5c, name_value: "epilogue_restore_s0_s5_return_it_less", f: epilogue_restore_s0_s5_return_it_less },
    Rewritten { address_value: 0x0010_6108, name_value: "add_delta_counters_and_list", f: add_delta_counters_and_list },
    Rewritten { address_value: 0x0010_6380, name_value: "copy_64_bytes_to_57e8b0", f: copy_64_bytes_to_57e8b0 },
    Rewritten { address_value: 0x0010_63d0, name_value: "copy_64_bytes_to_57e8f0", f: copy_64_bytes_to_57e8f0 },
    Rewritten { address_value: 0x0010_6480, name_value: "copy_16_bytes_from_3035c0", f: copy_16_bytes_from_3035c0 },
    Rewritten { address_value: 0x0010_65a8, name_value: "copy_input_per_code_012", f: copy_input_per_code_012 },
    Rewritten { address_value: 0x0010_6700, name_value: "copy_input_per_code_0123", f: copy_input_per_code_0123 },

    Rewritten { address_value: 0x0010_7408, name_value: "read_pointer_word_of_input_320", f: read_pointer_word_of_input_320 },
    Rewritten { address_value: 0x0010_74c0, name_value: "write_word_table_57e9b0", f: write_word_table_57e9b0 },
    Rewritten { address_value: 0x0010_7b98, name_value: "pose_bit3_si_bit0_null", f: pose_bit3_si_bit0_null },
    Rewritten { address_value: 0x0010_7bc0, name_value: "pose_bit4_si_bit0_null", f: pose_bit4_si_bit0_null },
    Rewritten { address_value: 0x0010_7be8, name_value: "write_bit0_old_return_it", f: write_bit0_old_return_it },
    Rewritten { address_value: 0x0010_7c20, name_value: "write_flags_bit2", f: write_flags_bit2 },
    Rewritten { address_value: 0x0010_8750, name_value: "find_word_sign_per_key_14_bits", f: find_word_sign_per_key_14_bits },
    Rewritten { address_value: 0x0010_8990, name_value: "copy_16_field_bytes_1728_to_a1", f: copy_16_field_bytes_1728_to_a1 },
    Rewritten { address_value: 0x0010_8a28, name_value: "copy_16_field_bytes_1696_to_a1", f: copy_16_field_bytes_1696_to_a1 },
    Rewritten { address_value: 0x0010_8a40, name_value: "copy_16_field_bytes_1712_to_a1", f: copy_16_field_bytes_1712_to_a1 },
    Rewritten { address_value: 0x0010_8da0, name_value: "write_word_208_input_320", f: write_word_208_input_320 },
    Rewritten { address_value: 0x0010_8ea8, name_value: "write_flags_bit18", f: write_flags_bit18 },
    Rewritten { address_value: 0x0010_91c8, name_value: "clear_bits_24_a_inputs_26_actives", f: clear_bits_24_a_inputs_26_actives },
    Rewritten { address_value: 0x0010_9b98, name_value: "clamp_0_200_and_write_word_303638", f: clamp_0_200_and_write_word_303638 },
    Rewritten { address_value: 0x0010_9bd0, name_value: "write_two_bytes_303636_303637", f: write_two_bytes_303636_303637 },
    Rewritten { address_value: 0x0010_aaf0, name_value: "find_input_2112_active_per_field_1804", f: find_input_2112_active_per_field_1804 },
    Rewritten { address_value: 0x0010_aeb0, name_value: "write_flag_303690_old_return_it", f: write_flag_303690_old_return_it },
    Rewritten { address_value: 0x0010_aec8, name_value: "toggle_flag_303690", f: toggle_flag_303690 },
    Rewritten { address_value: 0x0010_b6d0, name_value: "fill_records_fields_32_bytes", f: fill_records_fields_32_bytes },
    Rewritten { address_value: 0x0010_b788, name_value: "write_flags_bit13", f: write_flags_bit13 },
    Rewritten { address_value: 0x0010_b920, name_value: "read_word_6_if_word_4_reached_2097", f: read_word_6_if_word_4_reached_2097 },
    Rewritten { address_value: 0x0010_b9b8, name_value: "write_flags_bit40", f: write_flags_bit40 },
    Rewritten { address_value: 0x0010_ba08, name_value: "class_intervals_a0_a1_and_a2_a3", f: class_intervals_a0_a1_and_a2_a3 },
    Rewritten { address_value: 0x0010_c050, name_value: "write_flags_bit19", f: write_flags_bit19 },
    Rewritten { address_value: 0x0010_c140, name_value: "write_three_bytes_57eaec", f: write_three_bytes_57eaec },
    Rewritten { address_value: 0x0010_c160, name_value: "read_three_bytes_57eaec_to_pointers", f: read_three_bytes_57eaec_to_pointers },

    Rewritten { address_value: 0x0010_c1b0, name_value: "copy_two_words_globals_to_pointers", f: copy_two_words_globals_to_pointers },
    Rewritten { address_value: 0x0010_c768, name_value: "field_difference_two_1760_objects", f: field_difference_two_1760_objects },
    Rewritten { address_value: 0x0010_d2c0, name_value: "read_word_106_table_1784", f: read_word_106_table_1784 },
    Rewritten { address_value: 0x0010_d2f0, name_value: "read_word_106_table_1776", f: read_word_106_table_1776 },
    Rewritten { address_value: 0x0010_d320, name_value: "read_word_96_table_1784", f: read_word_96_table_1784 },
    Rewritten { address_value: 0x0010_d350, name_value: "read_word_96_table_1776", f: read_word_96_table_1776 },
    Rewritten { address_value: 0x0010_d6d0, name_value: "empty_table_inputs_48_bytes", f: empty_table_inputs_48_bytes },
    Rewritten { address_value: 0x0010_d988, name_value: "write_byte_40_input_48_bytes", f: write_byte_40_input_48_bytes },
    Rewritten { address_value: 0x0010_d9c0, name_value: "read_byte_40_input_48_bytes", f: read_byte_40_input_48_bytes },
    Rewritten { address_value: 0x0010_dae8, name_value: "write_byte_41_input_48_bytes", f: write_byte_41_input_48_bytes },
    Rewritten { address_value: 0x0010_db20, name_value: "read_byte_41_input_48_bytes", f: read_byte_41_input_48_bytes },
    Rewritten { address_value: 0x0010_dc48, name_value: "met_a_day_byte_404_with_mask", f: met_a_day_byte_404_with_mask },
    Rewritten { address_value: 0x0010_de98, name_value: "initialise_state_transfer", f: initialise_state_transfer },
    Rewritten { address_value: 0x0010_dec0, name_value: "base_zone_if_state_non_null", f: base_zone_if_state_non_null },
    Rewritten { address_value: 0x0010_dee0, name_value: "base_zone_if_state_null", f: base_zone_if_state_null },
    Rewritten { address_value: 0x0010_dff8, name_value: "index_in_zone_16_bytes", f: index_in_zone_16_bytes },
    Rewritten { address_value: 0x0010_e2b0, name_value: "charge_value_if_cursor_under_4", f: charge_value_if_cursor_under_4 },
    Rewritten { address_value: 0x0010_e308, name_value: "wait_that_bit_256_fall_back", f: wait_that_bit_256_fall_back },
    Rewritten { address_value: 0x0010_eaa0, name_value: "write_three_bytes_eb46", f: write_three_bytes_eb46 },
    Rewritten { address_value: 0x0010_eb10, name_value: "write_four_bytes_eb54", f: write_four_bytes_eb54 },
    // Library and service functions that are the most costly in the profiles of 24/12.
    Rewritten { address_value: 0x002e_ef1c, name_value: "memcpy", f: copy_memory },
    Rewritten { address_value: 0x002e_efcc, name_value: "memmove", f: move_memory },
    Rewritten { address_value: 0x002e_f0d0, name_value: "memset", f: fill_memory },
    Rewritten { address_value: 0x002e_d0e0, name_value: "bzero", f: clear_memory },
    Rewritten { address_value: 0x0016_3788, name_value: "cd_decode_data", f: decode_file_lu },
    Rewritten { address_value: 0x0025_5cf8, name_value: "sa_meth01dec_split", f: decompress_method_1 },
    Rewritten { address_value: 0x0025_5ec8, name_value: "sa_meth02dec_split", f: decompress_method_2 },
    Rewritten { address_value: 0x002b_2970, name_value: "op_ot_chain_init", f: initialise_chain_ot },
    Rewritten { address_value: 0x0013_ac10, name_value: "AtelGetBasicWork", f: atel_base_work },
    Rewritten { address_value: 0x0013_a698, name_value: "AtelGetPosWorkAdrs", f: atel_position_work },
    Rewritten { address_value: 0x0012_2380, name_value: "Sg_ChrSortByZ", f: trie_characters_per_z },
    Rewritten { address_value: 0x002e_ac30, name_value: "__muldi3", f: product_64 },
    Rewritten { address_value: 0x002e_bbb0, name_value: "dpadd", f: double_sum },
    Rewritten { address_value: 0x002e_bc08, name_value: "dpsub", f: double_difference },
    Rewritten { address_value: 0x002e_bc70, name_value: "dpmul", f: double_product },
    Rewritten { address_value: 0x002e_bf18, name_value: "dpdiv", f: double_quotient },
    Rewritten { address_value: 0x002e_c198, name_value: "dpcmp", f: double_compare },
    Rewritten { address_value: 0x002e_c1e8, name_value: "litodp", f: double_from_integer },
    Rewritten { address_value: 0x002e_c2a0, name_value: "dptoli", f: double_to_integer },
    Rewritten { address_value: 0x002e_c440, name_value: "dptofp", f: double_to_float },
    Rewritten { address_value: 0x002e_d038, name_value: "fptodp", f: double_from_float },
];

/// 32-bit value sign-extended to 64 bits (result of `lw`, `lb`, `addu`...).
#[inline]
fn extended(value: u32) -> u64 {
    value as i32 as i64 as u64
}

/// `FUN_00100178` — `base + index * step`, where the step depends on a threshold:
/// 24 if `2097 <= threshold < 4884`, 40 otherwise.
///
/// - a0 = index, a1 = base, a2 = threshold (signed). Return v0 = base + index*step
///   (32 bits, modular arithmetic like `madd`).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn base_plus_index_times_step(c: &mut Ctx) {
    let index = c.u32(A0);
    let base = c.u32(A1);
    let threshold = c.i32(A2);
    let step: u32 = if (2097..4884).contains(&threshold) { 24 } else { 40 };
    return_value_value(c, base.wrapping_add(index.wrapping_mul(step)));
}

/// `FUN_001014c0` — lookup table code -> category (0..6, -1 if unknown).
///
/// - a0 = code. Codes 99..119 go through the .rodata jump table
///   0x00569180; any other code returns -1.
/// - The targets of the table are read from memory (as the game does) then converted
///   into a return value: we remain exact even if the table had been modified.
pub fn code_to_category(c: &mut Ctx) {
    let code = c.u32(A0);
    let rank = code.wrapping_sub(99);
    let category: i32 = if rank < 21 {
        match c.rw(0x0056_9180 + rank * 4) {
            0x0010_14e8 => 6,
            0x0010_14f0 => 0,
            0x0010_14f8 => 1,
            0x0010_1500 => 2,
            0x0010_1508 => 3,
            0x0010_1510 => 4,
            0x0010_1518 => 5,
            _ => -1, // 0x00101520 (and any unexpected target)
        }
    } else {
        -1
    };
    return_value_value(c, category as u32);
}

/// `FUN_00101528` — code -> ASCII letter, through a jump table (.rodata 0x005691e0).
///
/// - a0 = code. Codes 0..6: the table gives one target per code; each target
///   returns a letter: 0 -> 'k', 1 -> 'c', 2 -> 'm', 3 -> 'n', 4 -> 's', 5 -> 'w',
///   6 -> 'f'. Any other code (including negative) returns '-'.
/// - An unexpected target (never observed) is followed as the game does: jump
///   to this target, with v0 = address of the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn code_to_letter_ascii(c: &mut Ctx) {
    const TABLE_JUMPS: u32 = 0x0056_91e0;
    let code = c.u64(A0);
    if code >= 7 {
        return_value_value(c, '-' as u32);
        return;
    }
    let target_value = c.rw(TABLE_JUMPS + 4 * code as u32);
    let letter = match target_value {
        0x0010_154c => 'k' as u32,
        0x0010_1554 => 'c' as u32,
        0x0010_155c => 'm' as u32,
        0x0010_1564 => 'n' as u32,
        0x0010_156c => 's' as u32,
        0x0010_1574 => 'w' as u32,
        0x0010_157c => 'f' as u32,
        _ => {
            c.set32(V0, TABLE_JUMPS);
            c.jump = ps2_rt::OptAddr::Some(target_value);
            return;
        }
    };
    return_value_value(c, letter);
}

/// `FUN_001016f0` — searches, in a zone of 40 records of 300 bytes
/// (from 0x00300670 to 0x00303550), the first whose start word equals a0.
///
/// - a0 = identifier (compared on 64 bits, as the game does).
/// - Return v0 = address of the record found, 0 otherwise.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_record_300_bytes(c: &mut Ctx) {
    const START_VALUE: u32 = 0x0030_0670;
    const END: u32 = START_VALUE + 12000;
    const STEP: u32 = 300;
    let identifier = c.u64(A0);
    let mut record = START_VALUE;
    loop {
        if extended(c.lw(record)) == identifier {
            return_value_value(c, record);
            return;
        }
        record += STEP;
        if (record as i32) >= (END as i32) {
            break;
        }
    }
    return_value_value(c, 0);
}

/// `FUN_00101cb0` — searches for an ACTIVE entry (flag at +2 non-zero) of the table
/// of 2112-byte entries whose 16-bit identifier (+0) equals a0.
///
/// - Table: start read at 0x00300664, number of entries at 0x00300668.
/// - Return v0 = address of the entry, 0 if absent.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_input_2112_active_per_id(c: &mut Ctx) {
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    let identifier = c.u64(A0);
    let start_data = c.lw(TABLE_START);
    let end_value = start_data.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    let mut input = start_data;
    while input != end_value {
        if c.lb(input + 2) != 0 && c.lhu(input) as u64 == identifier {
            return_value_value(c, input);
            return;
        }
        input = input.wrapping_add(SIZE);
    }
    return_value_value(c, 0);
}

/// `FUN_00102220` — copies the 2112-byte entry located at a0 into the slot that
/// follows the table (a0 + count * 2112). The copy is done in blocks of 32 bytes:
/// 4 double words read then 4 written, as the game does.
///
/// - a0 = source address. Return v0 = address of the copy (a0 + count * 2112),
///   with the count re-read after the copy.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_input_2112_in_table_end(c: &mut Ctx) {
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    let source = c.u32(A0);
    let destination = source.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    let mut offset = 0;
    while offset < SIZE {
        let mut words_value = [0u64; 4];
        for (k, word_value) in words_value.iter_mut().enumerate() {
            *word_value = c.rd(source + offset + 8 * k as u32);
        }
        for (k, word_value) in words_value.iter().enumerate() {
            c.wd(destination + offset + 8 * k as u32, *word_value);
        }
        offset += 32;
    }
    let count_after = c.lw(TABLE_COUNT);
    return_value_value(c, source.wrapping_add(count_after.wrapping_mul(SIZE)));
}

/// `FUN_001029f0` — counts the ACTIVE entries (flag at +2 non-zero) of the table
/// of 2112-byte entries (start 0x00300664, count 0x00300668).
///
/// - Return v0 = this count (0 if the table is empty).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn count_inputs_actives(c: &mut Ctx) {
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    let start_data = c.lw(TABLE_START);
    let end_value = start_data.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    let mut count_item = 0;
    let mut input = start_data;
    if input != end_value {
        loop {
            if c.lb(input + 2) != 0 {
                count_item += 1;
            }
            input = input.wrapping_add(SIZE);
            if input == end_value {
                break;
            }
        }
    }
    return_value_value(c, count_item);
}

/// `FUN_00102a60` — walking cursor: from the index stored at 0x0057ce84,
/// advances to the next ACTIVE entry of the 2112-byte table and
/// stores the next index.
///
/// - Return v0 = address of the entry found, 0 if the cursor reached the end.
/// - Effect: the cursor is written for each entry examined (index + 1).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn active_input_next(c: &mut Ctx) {
    const CURSOR: u32 = 0x0057_ce84;
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    let count_data = c.lw(TABLE_COUNT) as i32;
    let mut index = c.lw(CURSOR) as i32;
    if index >= count_data {
        return_value_value(c, 0);
        return;
    }
    let start_data = c.lw(TABLE_START);
    loop {
        let input = start_data.wrapping_add((index as u32).wrapping_mul(SIZE));
        index += 1;
        c.ww(CURSOR, index as u32);
        if c.lb(input + 2) != 0 {
            return_value_value(c, input);
            return;
        }
        if index >= count_data {
            break;
        }
    }
    return_value_value(c, 0);
}

/// `FUN_00103198` — checks that a pointer designates an ACTIVE entry of the
/// 2112-byte table.
///
/// - a0 = pointer. Return v0 = 0 if a0 is exactly the address of an active
///   entry of the table; -1 otherwise (including a0 = 0 or empty table).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn check_pointer_active_input(c: &mut Ctx) {
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    let pointer = c.u64(A0);
    if pointer == 0 {
        return_value_value(c, u32::MAX);
        return;
    }
    let start_data = c.lw(TABLE_START);
    let end_value = start_data.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    if start_data == end_value {
        return_value_value(c, u32::MAX);
        return;
    }
    let mut input = start_data;
    loop {
        if c.lb(input + 2) != 0 && extended(input) == pointer {
            return_value_value(c, 0);
            return;
        }
        input = input.wrapping_add(SIZE);
        if input == end_value {
            break;
        }
    }
    return_value_value(c, u32::MAX);
}

/// `FUN_00103358` — adds the delta a1 to the first word of each entry of a
/// 320-byte array, except the entries whose word equals the sentinel.
///
/// - a0 = structure S; S + 0x1cc points to a structure whose word +10 (16 bits)
///   gives the number N of elements. a0 + 0x320 points to the first word of a
///   pointer array `L`; each `[L + 320 k]` (k < N) receives `+= a1` unless
///   its value equals `a0 + 0x1e0` (sentinel, ignored).
/// - a1 = delta. Return v0 = 0.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn add_delta_aux_inputs_fields(c: &mut Ctx) {
    let structure = c.u32(A0);
    let delta = c.u32(A1);
    let under_structure = c.lw(structure + 0x1cc);
    if c.lhu(under_structure + 10) == 0 {
        return_value_value(c, 0);
        return;
    }
    let sentinel = structure + 0x1e0;
    let mut input = c.lw(structure + 0x320);
    let mut i: i32 = 0;
    loop {
        let value = c.lw(input);
        if value != sentinel {
            c.ww(input, value.wrapping_add(delta));
        }
        i += 1;
        if i >= c.lhu(under_structure + 10) as i32 {
            break;
        }
        input = input.wrapping_add(320);
    }
    return_value_value(c, 0);
}

/// `FUN_001037e8` — resets to zero 127 bytes spaced 16 bytes apart (addresses
/// 0x0057ce90 + 16 k, k = 0..126) and the word 0x0057ce8c.
///
/// - Return v0 = 0x0057ce80 (value left by the game's loop).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn clear_127_slots(c: &mut Ctx) {
    c.ww(0x0057_ce8c, 0);
    let mut address_value = 0x0057_d670u32;
    for _ in 0..127 {
        c.wb(address_value, 0);
        address_value = address_value.wrapping_sub(16);
    }
    return_value_value(c, address_value);
}

/// `FUN_00103828` — searches, going backwards from the counter 0x0057ce8c, for the
/// first slot (16 bytes, 128 positions modulo 128) whose head byte is 0.
/// At most 127 steps.
///
/// - Return v0 = address of the slot found; 0 if none among 127 steps.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_free_slot(c: &mut Ctx) {
    const BASE: u32 = 0x0057_ce90;
    let mut counter = c.lw(0x0057_ce8c);
    let mut step = 0u32;
    loop {
        counter = counter.wrapping_sub(1);
        let address_value = BASE + ((counter & 0x7f) << 4);
        step += 1;
        if c.lb(address_value) == 0 {
            return_value_value(c, address_value);
            return;
        }
        if step >= 127 {
            return_value_value(c, 0);
            return;
        }
    }
}

/// `FUN_00103c28` — stores two parameters in two global words:
/// a0 at 0x0057d680, a1 at 0x0057d684.
///
/// - Return v0 = 0x00580000 (value left by the game's `lui`).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn define_two_parameters_globals(c: &mut Ctx) {
    c.ww(0x0057_d680, c.u32(A0));
    c.ww(0x0057_d684, c.u32(A1));
    return_value_value(c, 0x0058_0000);
}

/// `FUN_00103c40` — table of relative pointers: the first word `n` of the
/// structure a0 gives the number of entries; each word `[a0 + 4k]`, k = 1..n,
/// receives `+= a0` (relocation). Unbounded loop (n read from RAM): `tick` budget.
///
/// - Return v0 = n (re-read at each turn), 0 if n = 0.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn relocalise_pointers_array(c: &mut Ctx) {
    let base = c.u32(A0);
    let mut v0 = c.u64(V0);
    if !c.tick(0x0010_3c40) {
        return_value(c);
        return;
    }
    let mut n = c.lw(base);
    let mut k: u64 = 1;
    if n != 0 {
        if !c.tick(0x0010_3c4c) {
            c.set64(V0, v0);
            return_value(c);
            return;
        }
        let mut p = base.wrapping_add(4);
        loop {
            if !c.tick(0x0010_3c50) {
                c.set64(V0, v0);
                return_value(c);
                return;
            }
            let new_data = c.lw(p).wrapping_add(base);
            c.ww(p, new_data);
            k += 1;
            n = c.lw(base);
            let lower_value = extended(n) < k;
            v0 = lower_value as u64;
            p = p.wrapping_add(4);
            if lower_value {
                break;
            }
        }
    }
    if !c.tick(0x0010_3c70) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    c.set64(V0, extended(n));
    return_value(c);
}

/// `FUN_001041c8` — writes the value a1 into the entry `a0` of a 4-byte table
/// (base 0x00303558): type at +1, 16-bit offset at +2 (relative to 0x0057d690).
/// Type 1: one byte; type 2: two little-endian bytes; other type: nothing.
/// In all cases, sets the flag 0x0057da90 = 1.
///
/// - Return v0 = 1.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_value_per_type(c: &mut Ctx) {
    const TABLE: u32 = 0x0030_3558;
    const BASE: u32 = 0x0057_d690;
    const FLAG: u32 = 0x0057_da90;
    let input = TABLE.wrapping_add(c.u32(A0).wrapping_shl(2));
    let value = c.u32(A1);
    let type_input = c.lb(input + 1) as i32;
    if type_input == 1 {
        let address_value = BASE.wrapping_add(c.lh(input + 2));
        c.wb(address_value, value as u8);
    } else if type_input == 2 {
        let address_value = BASE.wrapping_add(c.lh(input + 2));
        c.wb(address_value, value as u8);
        c.wb(address_value + 1, (value >> 8) as u8);
    }
    c.ww(FLAG, 1);
    return_value_value(c, 1);
}

/// `FUN_001042c0` — address of the field of the entry `a0` of the 4-byte table
/// (base 0x00303558): 0x0057d690 + signed 16-bit offset at +2.
///
/// - Return v0 = this address.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn input_field_address(c: &mut Ctx) {
    const TABLE: u32 = 0x0030_3558;
    const BASE: u32 = 0x0057_d690;
    let input = TABLE.wrapping_add(c.u32(A0).wrapping_shl(2));
    return_value_value(c, BASE.wrapping_add(c.lh(input + 2)));
}

/// `FUN_001042e8` — reads the value of the entry `a0` (4-byte table, base
/// 0x00303558) according to its type: type 1 -> one unsigned byte; type 2 -> two
/// little-endian bytes; other type -> returns a1.
///
/// - Return v0 = value read (or a1, on 64 bits, for another type).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_value_per_type(c: &mut Ctx) {
    const TABLE: u32 = 0x0030_3558;
    const BASE: u32 = 0x0057_d690;
    let input = TABLE.wrapping_add(c.u32(A0).wrapping_shl(2));
    let type_input = c.lb(input + 1) as i32;
    if type_input == 1 {
        let address_value = BASE.wrapping_add(c.lh(input + 2));
        return_value_value(c, c.lbu(address_value));
    } else if type_input == 2 {
        let address_value = BASE.wrapping_add(c.lh(input + 2));
        let value = (c.lbu(address_value + 1) << 8) | c.lbu(address_value);
        return_value_value(c, value);
    } else {
        c.set64(V0, c.u64(A1));
        return_value(c);
    }
}

/// `FUN_00104528` — adds the delta a1 to two arrays of a structure block a0:
/// - words +12 and +16: pointers, themselves increased by delta;
/// - 16-bit count N1 (+8): 16-byte entries of the array pointed to by +12,
///   whose words +8 and +12 receive `+= delta`;
/// - 16-bit count N2 (+10): same for the array pointed to by +16 (after N1).
///
/// - a0 = 0: nothing (v0 unchanged). Return v0 = the last value computed
///   (X + delta if no loop).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn add_delta_aux_two_arrays(c: &mut Ctx) {
    let structure = c.u32(A0);
    if c.u64(A0) == 0 {
        return_value(c);
        return;
    }
    let delta = c.u32(A1);
    let x = c.lw(structure + 12).wrapping_add(delta);
    let y = c.lw(structure + 16).wrapping_add(delta);
    let n1 = c.lhu(structure + 8) as u16 as i16;
    c.ww(structure + 12, x);
    c.ww(structure + 16, y);
    let n2 = c.lhu(structure + 10) as u16 as i16;
    let mut v0 = x;
    if n1 > 0 {
        for i in 0..n1 as u32 {
            let input = x.wrapping_add(16 * i);
            let f8 = c.lw(input + 8).wrapping_add(delta);
            let f12 = c.lw(input + 12).wrapping_add(delta);
            c.ww(input + 8, f8);
            c.ww(input + 12, f12);
            v0 = f12;
        }
    }
    if n2 > 0 {
        let base2 = c.lw(structure + 16);
        for i in 0..n2 as u32 {
            let input = base2.wrapping_add(16 * i);
            let f8 = c.lw(input + 8).wrapping_add(delta);
            let f12 = c.lw(input + 12).wrapping_add(delta);
            c.ww(input + 8, f8);
            c.ww(input + 12, f12);
            v0 = f12;
        }
    }
    return_value_value(c, v0);
}

/// `FUN_00104948` — table of 50 entries of 12 bytes (start 0x0057e2b0). Searches
/// the first entry whose word +0 is non-zero, half-word +4 equals a0,
/// half-word +6 equals a1 and word +8 equals a2.
///
/// - Return v0 = the word +0 of this entry, 0 if none.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_input_triplet(c: &mut Ctx) {
    const START_VALUE: u32 = 0x0057_e2b0;
    const END: u32 = START_VALUE + 600;
    let (key_a, key_b, key_c) = (c.u64(A0), c.u64(A1), c.u64(A2));
    let mut input = START_VALUE;
    loop {
        let active_value = c.lw(input);
        if active_value != 0
            && extended(c.lh(input + 4)) == key_a
            && extended(c.lh(input + 6)) == key_b
            && extended(c.lw(input + 8)) == key_c
        {
            return_value_value(c, active_value);
            return;
        }
        input += 12;
        if (input as i32) >= (END as i32) {
            break;
        }
    }
    return_value_value(c, 0);
}

/// `FUN_001049a0` — erases an entry of the 12-byte table (start 0x0057e2b0):
/// - a0 = 0: nothing (v0 unchanged);
/// - if the word of the first entry equals a0: it is reset to 0, return v0 = a0;
/// - otherwise, searches entries 1 to 49 whose word +0 equals a0: the first
///   one found is reset to 0, return v0 = its address;
/// - none found: return v0 = 12.
///
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn clear_input_per_key(c: &mut Ctx) {
    const START_VALUE: u32 = 0x0057_e2b0;
    let key_value = c.u64(A0);
    if key_value == 0 {
        return_value(c);
        return;
    }
    let first_value = c.lw(START_VALUE);
    if extended(first_value) == key_value {
        c.ww(START_VALUE, 0);
        return_value_value(c, first_value);
        return;
    }
    for i in 1..50u32 {
        let input = START_VALUE + 12 * i;
        if extended(c.lw(input)) == key_value {
            c.ww(input, 0);
            return_value_value(c, input);
            return;
        }
    }
    return_value_value(c, 12);
}

/// `FUN_00105180` — reads a 16-bit integer from two bytes b0 = [a0],
/// b1 = [a0 + 1]. Exact calculation of the game: `((b0 << 24) >>arith 8) | (b1 << 24)`,
/// then `>>arith 16`. The result is `b1 * 256 + b0` if b0 < 0x80; otherwise the
/// sign of b0 mixes into b1 (behaviour reproduced as is).
///
/// - Return v0 = this result (sign-extended).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_word_16_bits_sign(c: &mut Ctx) {
    let address_value = c.u32(A0);
    let byte0 = c.lbu(address_value);
    let byte1 = c.lbu(address_value + 1);
    let top_value = ((byte0 << 24) as i32) >> 8;
    let blend_value = (top_value as u32) | (byte1 << 24);
    return_value_value(c, ((blend_value as i32) >> 16) as u32);
}

/// `FUN_00105330` — resets three RAM tables to zero:
/// - 50 words spaced 12 bytes (start 0x0057e2b0);
/// - 100 words spaced 20 bytes (start 0x0057dad8);
/// - 50 pairs of words spaced 16 bytes (start 0x0057e508).
///
/// - Return v0 = 0x0057e828 (end of the third table).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn put_back_a_zero_three_tables(c: &mut Ctx) {
    for k in 0..50u32 {
        c.ww(0x0057_e2b0 + 12 * k, 0);
    }
    for k in 0..100u32 {
        c.ww(0x0057_dad8 + 20 * k, 0);
    }
    for k in 0..50u32 {
        c.ww(0x0057_e508 + 16 * k, 0);
        c.ww(0x0057_e508 + 16 * k + 4, 0);
    }
    return_value_value(c, 0x0057_e828);
}

/// `FUN_001053c0` — adds the delta a1 to each word of an array: a0 points to
/// [array pointer; count N] (N read at each turn). For k = 0.., N-1:
/// `[pointer + 4k] += a1`. Unbounded loop (N read from RAM): `tick` budget.
///
/// - Return v0 = 0.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn add_delta_at_words_array(c: &mut Ctx) {
    let structure = c.u32(A0);
    let delta = c.u32(A1);
    if !c.tick(0x0010_53c0) {
        return_value(c);
        return;
    }
    let mut v0 = extended(c.lw(structure + 4));
    let mut k: u64 = 0;
    let mut p = c.lw(structure);
    if v0 != 0 {
        loop {
            if !c.tick(0x0010_53d0) {
                c.set64(V0, v0);
                return_value(c);
                return;
            }
            let new_value = c.lw(p).wrapping_add(delta);
            c.ww(p, new_value);
            k += 1;
            let count_data = extended(c.lw(structure + 4));
            v0 = (k < count_data) as u64;
            p = p.wrapping_add(4);
            if v0 == 0 {
                break;
            }
        }
    }
    if !c.tick(0x0010_53f0) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    c.set64(V0, v0);
    return_value(c);
}

/// `default_` (FUN_001058f8, epilogue fragment, entry point in the middle of a
/// larger function): writes s1 into [s4 + 8], restores ra, fp, s0..s7 from the stack,
/// pops 160 bytes and returns. v0 = s6 = -1.
///
/// - Role in the game: end of a calling function (TODO: identify the function).
pub fn epilogue_write_s1_return_it_less(c: &mut Ctx) {
    if !c.tick(0x0010_58f8) {
        return_value(c);
        return;
    }
    c.set32(S6, 0xffff_ffff);
    if !c.tick(0x0010_58fc) {
        return_value(c);
        return;
    }
    c.ww(c.u32(S4).wrapping_add(8), c.u32(S1));
    c.set64(V0, c.u64(S6));
    let sp = c.u32(SP);
    c.set64(RA, c.ld(sp.wrapping_add(0x90)));
    c.set64(FP, c.ld(sp.wrapping_add(0x80)));
    c.set64(S7, c.ld(sp.wrapping_add(0x70)));
    c.set64(S6, c.ld(sp.wrapping_add(0x60)));
    c.set64(S5, c.ld(sp.wrapping_add(0x50)));
    c.set64(S4, c.ld(sp.wrapping_add(0x40)));
    c.set64(19, c.ld(sp.wrapping_add(0x30)));
    c.set64(18, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(16, c.ld(sp));
    c.set32(SP, sp.wrapping_add(160));
    return_value(c);
}

/// `default__` (FUN_00105a5c, epilogue fragment, entry point in the middle of a
/// larger function): restores ra, s0..s5 from the stack, pops 112 bytes and
/// returns. v0 = -1 (s6, s7 and fp are not touched).
///
/// - Role in the game: end of a calling function (TODO: identify the function).
pub fn epilogue_restore_s0_s5_return_it_less(c: &mut Ctx) {
    if !c.tick(0x0010_5a5c) {
        return_value(c);
        return;
    }
    c.set32(V0, 0xffff_ffff);
    if !c.tick(0x0010_5a60) {
        return_value(c);
        return;
    }
    let sp = c.u32(SP);
    c.set64(RA, c.ld(sp.wrapping_add(0x60)));
    c.set64(S5, c.ld(sp.wrapping_add(0x50)));
    c.set64(S4, c.ld(sp.wrapping_add(0x40)));
    c.set64(19, c.ld(sp.wrapping_add(0x30)));
    c.set64(18, c.ld(sp.wrapping_add(0x20)));
    c.set64(S1, c.ld(sp.wrapping_add(0x10)));
    c.set64(16, c.ld(sp));
    c.set32(SP, sp.wrapping_add(112));
    return_value(c);
}

/// `FUN_00106108` — updates a counter structure (offsets 2036, 1816,
/// 1820: `+= delta`; 1824 and 2048: `+= delta` if non-zero, with a test on
/// byte 1860), then walks the linked list whose head is at word 1880:
/// each node has its words +8 and +12 increased by delta, and the next one is word +0.
/// Unbounded list (cycles possible): the `tick` budget is reproduced.
///
/// - a0 = structure, a1 = delta. Return v0 = last calculation performed.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn add_delta_counters_and_list(c: &mut Ctx) {
    let s = c.u32(A0);
    let delta = c.u32(A1);
    if !c.tick(0x0010_6108) {
        return_value(c);
        return;
    }
    let mut v0 = extended(c.lw(s + 2036).wrapping_add(delta));
    let v1 = c.lw(s + 1816).wrapping_add(delta);
    let a0_new = c.lw(s + 1820).wrapping_add(delta);
    let a3 = c.lw(s + 1824);
    c.ww(s + 2036, v0 as u32);
    c.ww(s + 1816, v1);
    c.ww(s + 1820, a0_new);

    if a3 != 0 {
        if !c.tick(0x0010_6138) {
            c.set64(V0, v0);
            return_value(c);
            return;
        }
        let flag = c.lb(s + 1860);
        v0 = extended(flag);
        if flag == 0 {
            if !c.tick(0x0010_6144) {
                c.set64(V0, v0);
                return_value(c);
                return;
            }
            v0 = extended(a3.wrapping_add(delta));
            c.ww(s + 1824, a3.wrapping_add(delta));
            if !c.tick(0x0010_614c) {
                c.set64(V0, v0);
                return_value(c);
                return;
            }
        }
    } else if !c.tick(0x0010_614c) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }

    let t = c.lw(s + 2048);
    v0 = extended(t);
    if !c.tick(0x0010_6150) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    v0 = extended(t.wrapping_add(delta));
    if t != 0 {
        if !c.tick(0x0010_6158) {
            c.set64(V0, v0);
            return_value(c);
            return;
        }
        c.ww(s + 2048, t.wrapping_add(delta));
    }
    if !c.tick(0x0010_615c) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }

    let mut node_value = c.lw(s + 1880);
    if node_value == 0 {
        if !c.tick(0x0010_6190) {
            c.set64(V0, v0);
            return_value(c);
            return;
        }
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_6168) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    v0 = extended(c.lw(node_value + 8));
    loop {
        if !c.tick(0x0010_6170) {
            c.set64(V0, v0);
            return_value(c);
            return;
        }
        let field12 = c.lw(node_value + 12);
        let new8 = (v0 as u32).wrapping_add(delta);
        let new12 = field12.wrapping_add(delta);
        v0 = extended(new8);
        c.ww(node_value + 8, new8);
        c.ww(node_value + 12, new12);
        node_value = c.lw(node_value);
        if node_value == 0 {
            break;
        }
        v0 = extended(c.lw(node_value + 8));
    }
    if !c.tick(0x0010_6190) {
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    c.set64(V0, v0);
    return_value(c);
}

/// Copies 64 bytes (8 double words) from a0 to `destination`, in the game's order.
/// Return v0 = last double word read (a0 + 56).
fn copy_64_bytes(c: &mut Ctx, destination: u32) {
    let source = c.u32(A0);
    let mut last_data = 0u64;
    for k in 0..8u32 {
        last_data = c.rd(source + 8 * k);
        c.wd(destination + 8 * k, last_data);
    }
    c.set64(V0, last_data);
    return_value(c);
}

/// `FUN_00106380` — copies 64 bytes from a0 to the zone 0x0057e8b0.
/// Return v0 = the last double word read (a0 + 56).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_64_bytes_to_57e8b0(c: &mut Ctx) {
    copy_64_bytes(c, 0x0057_e8b0);
}

/// `FUN_001063d0` — copies 64 bytes from a0 to the zone 0x0057e8f0.
/// Return v0 = the last double word read (a0 + 56).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_64_bytes_to_57e8f0(c: &mut Ctx) {
    copy_64_bytes(c, 0x0057_e8f0);
}

/// `FUN_00106480` — if a1 is non-zero, copies 16 bytes from 0x003035c0 to a1.
/// Return v0 = 0x003035c0 in all cases.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_16_bytes_from_3035c0(c: &mut Ctx) {
    const SOURCE: u32 = 0x0030_35c0;
    if c.u64(A1) != 0 {
        let destination = c.u32(A1);
        let first_value = c.rd(SOURCE);
        c.wd(destination, first_value);
        let second = c.rd(SOURCE + 8);
        c.wd(destination + 8, second);
    }
    return_value_value(c, SOURCE);
}

/// `FUN_001065a8` — depending on the code a0 (0, 1 or 2), copies 16 bytes from the
/// slot 0x003035c0 / 0x003035d0 / 0x003035e0 to a1, and returns this address.
/// Other code: nothing is copied, return v0 = 0x00300000.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_input_per_code_012(c: &mut Ctx) {
    let source = match c.i64(A0) {
        0 => 0x0030_35c0,
        1 => 0x0030_35d0,
        2 => 0x0030_35e0,
        _ => {
            return_value_value(c, 0x0030_0000);
            return;
        }
    };
    let destination = c.u32(A1);
    let first_value = c.rd(source);
    c.wd(destination, first_value);
    let second = c.rd(source + 8);
    c.wd(destination + 8, second);
    return_value_value(c, source);
}

/// `FUN_00106700` — like `copy_input_per_code_012`, with the codes 0..3 going to
/// the slots 0x003035f0, 0x00303600, 0x00303610, 0x00303620. Other code: nothing,
/// return v0 = 0x00300000.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_input_per_code_0123(c: &mut Ctx) {
    let source = match c.i64(A0) {
        0 => 0x0030_35f0,
        1 => 0x0030_3600,
        2 => 0x0030_3610,
        3 => 0x0030_3620,
        _ => {
            return_value_value(c, 0x0030_0000);
            return;
        }
    };
    let destination = c.u32(A1);
    let first_value = c.rd(source);
    c.wd(destination, first_value);
    let second = c.rd(source + 8);
    c.wd(destination + 8, second);
    return_value_value(c, source);
}

// ---------------------------------------------------------------------------
// Batch 2: functions from 0x00107408 to 0x0010c160.
// ---------------------------------------------------------------------------

/// Offset, in a structure, of the 64-bit flag word (`ld/sd` at +416).
const FLAGS: u32 = 416;

/// Execution budget used up at the start of a block (`tick` false): the recompiled version
/// hands control back to `ra` at that instant, with v0 as it is then.
fn budget_exhausted(c: &mut Ctx, v0: u64) {
    c.set64(V0, v0);
    return_value(c);
}

/// Sets bit `bit` of the 64-bit flag word of the object `object` to bit 0 of
/// `value`, and returns the new flag word.
fn write_flags_bit(c: &mut Ctx, object: u32, bit: u32, value: u64) -> u64 {
    let old_data = c.rd(object + FLAGS);
    let new_value = (old_data & !(1u64 << bit)) | ((value & 1) << bit);
    c.wd(object + FLAGS, new_value);
    new_value
}

/// Copies two 64-bit words of the field `field` of the object a0 to the destination a1.
/// Return v0 = first word copied (64 bits).
fn copy_16_field_bytes(c: &mut Ctx, field: u32) {
    let object = c.u32(A0);
    let destination = c.u32(A1);
    let first_value = c.rd(object + field);
    c.wd(destination, first_value);
    let second = c.rd(object + field + 8);
    c.wd(destination + 8, second);
    c.set64(V0, first_value);
    return_value(c);
}

/// `FUN_00107408` — reads the pointer of the entry a1 of a table of structures of
/// 320 bytes (table: pointer at a0+800), then returns the word at +4 of this pointer.
///
/// - a0 = object, a1 = index. Return v0 = 32-bit word (sign-extended).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_pointer_word_of_input_320(c: &mut Ctx) {
    const TABLE_EN_OFFSET: u32 = 800;
    const SIZE: u32 = 320;
    let table = c.lw(c.u32(A0).wrapping_add(TABLE_EN_OFFSET));
    let input = c.u32(A1).wrapping_mul(SIZE).wrapping_add(table);
    let pointer = c.lw(input);
    return_value_value(c, c.lw(pointer.wrapping_add(4)));
}

/// `FUN_001074c0` — writes the word a1 into the table 0x0057e9b0 (4 bytes per slot),
/// at the slot of index a0.
///
/// - Return v0 = 0x0057e9b0 (address of the table, left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_word_table_57e9b0(c: &mut Ctx) {
    const TABLE: u32 = 0x0057_e9b0;
    let address_value = TABLE.wrapping_add(c.u32(A0).wrapping_mul(4));
    let value = c.u32(A1);
    c.ww(address_value, value);
    return_value_value(c, TABLE);
}

/// `FUN_00107b98` — if bit 0 of the flags (+416) is zero, sets bit 3 (value 8).
///
/// - a0 = object. If bit 0 is already 1: nothing is written, v0 = 1.
///   Otherwise v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn pose_bit3_si_bit0_null(c: &mut Ctx) {
    let object = c.u32(A0);
    let flags_value = c.rd(object + FLAGS);
    if flags_value & 1 != 0 {
        return_value_value(c, 1);
        return;
    }
    let new_value = flags_value | 8;
    c.wd(object + FLAGS, new_value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_00107bc0` — like `pose_bit3_si_bit0_null`, with bit 4 (value 16).
///
/// - Return v0: 1 if bit 0 is 1 (nothing written), otherwise the new flag word.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn pose_bit4_si_bit0_null(c: &mut Ctx) {
    let object = c.u32(A0);
    let flags_value = c.rd(object + FLAGS);
    if flags_value & 1 != 0 {
        return_value_value(c, 1);
        return;
    }
    let new_value = flags_value | 16;
    c.wd(object + FLAGS, new_value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_00107be8` — writes bit 0 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = old bit 0 of the flags (0 or 1).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_bit0_old_return_it(c: &mut Ctx) {
    let object = c.u32(A0);
    let old_data = c.rd(object + FLAGS) & 1;
    let value = c.u64(A1);
    write_flags_bit(c, object, 0, value);
    return_value_value(c, old_data as u32);
}

/// `FUN_00107c20` — writes bit 2 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flags_bit2(c: &mut Ctx) {
    let object = c.u32(A0);
    let value = c.u64(A1);
    let new_value = write_flags_bit(c, object, 2, value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_00108750` — searches, in a table of 16-byte entries, the first one whose
/// 16-bit word (+0, mask 0x3fff) equals a1. Path: object +464 -> sub-object;
/// sub-object +36 = number of entries, +32 = address of the table.
///
/// - Return v0 = signed 16-bit word located at +2 of the entry found, 0 if absent.
/// - Unbounded loop (count read from RAM): `tick` budget, at the same points as the
///   recompiled version.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_word_sign_per_key_14_bits(c: &mut Ctx) {
    const POINTER: u32 = 464;
    const COUNT: u32 = 36;
    const TABLE: u32 = 32;
    const SIZE: u32 = 16;
    const MASK: u64 = 0x3fff;
    let mut v0 = c.u64(V0);
    if !c.tick(0x0010_8750) {
        budget_exhausted(c, v0);
        return;
    }
    let object = c.u32(A0);
    let pointer = c.lw(object.wrapping_add(POINTER));
    v0 = extended(pointer);
    let under_object = c.lw(pointer.wrapping_add(108));
    let mut remaining = (c.lw(under_object.wrapping_add(COUNT)) as i32).wrapping_sub(1);
    let mut input = c.lw(under_object.wrapping_add(TABLE));
    if remaining == -1 {
        if !c.tick(0x0010_8790) {
            budget_exhausted(c, v0);
            return;
        }
        c.set64(V0, 0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_876c) {
        budget_exhausted(c, v0);
        return;
    }
    loop {
        if !c.tick(0x0010_8770) {
            budget_exhausted(c, v0);
            return;
        }
        v0 = c.lhu(input) as u64 & MASK;
        remaining = remaining.wrapping_sub(1);
        if v0 == c.u64(A1) {
            if !c.tick(0x0010_8780) {
                budget_exhausted(c, v0);
                return;
            }
            c.set64(V0, extended(c.lh(input.wrapping_add(2))));
            return_value(c);
            return;
        }
        if !c.tick(0x0010_8788) {
            budget_exhausted(c, v0);
            return;
        }
        if remaining == -1 {
            if !c.tick(0x0010_8790) {
                budget_exhausted(c, v0);
                return;
            }
            c.set64(V0, 0);
            return_value(c);
            return;
        }
        input = input.wrapping_add(SIZE);
    }
}

/// `FUN_00108990` — copies 16 bytes from the field +1728 of the object a0 to a1.
///
/// - Return v0 = first word copied (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_16_field_bytes_1728_to_a1(c: &mut Ctx) {
    copy_16_field_bytes(c, 1728);
}

/// `FUN_00108a28` — copies 16 bytes from the field +1696 of the object a0 to a1.
///
/// - Return v0 = first word copied (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_16_field_bytes_1696_to_a1(c: &mut Ctx) {
    copy_16_field_bytes(c, 1696);
}

/// `FUN_00108a40` — copies 16 bytes from the field +1712 of the object a0 to a1.
///
/// - Return v0 = first word copied (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_16_field_bytes_1712_to_a1(c: &mut Ctx) {
    copy_16_field_bytes(c, 1712);
}

/// `FUN_00108da0` — writes the word a2 at offset +208 of the entry a1 of a table of
/// 320-byte structures (table: pointer at a0+800).
///
/// - Return v0 = 320 (constant left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_word_208_input_320(c: &mut Ctx) {
    const TABLE_EN_OFFSET: u32 = 800;
    const SIZE: u32 = 320;
    const FIELD: u32 = 208;
    let table = c.lw(c.u32(A0).wrapping_add(TABLE_EN_OFFSET));
    let input = c.u32(A1).wrapping_mul(SIZE).wrapping_add(table);
    let value = c.u32(A2);
    c.ww(input.wrapping_add(FIELD), value);
    return_value_value(c, SIZE);
}

/// `FUN_00108ea8` — writes bit 18 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flags_bit18(c: &mut Ctx) {
    let object = c.u32(A0);
    let value = c.u64(A1);
    let new_value = write_flags_bit(c, object, 18, value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_001091c8` — for each entry (2112 bytes) of the table (start at 0x00300664,
/// count at 0x00300668) whose byte +2 is non-zero, clears bits 24, 25 and 26 of the
/// 64-bit flag word (+416).
///
/// - Return v0 = end address of the table if the table is empty; otherwise the last
///   value handled by the loop (byte +2 or new flag word), as the game does.
/// - Unbounded loop (count read from RAM): `tick` budget, at the same points as the
///   recompiled version.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn clear_bits_24_a_inputs_26_actives(c: &mut Ctx) {
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    const MASK: u64 = !((1u64 << 24) | (1u64 << 25) | (1u64 << 26));
    let mut v0 = c.u64(V0);
    if !c.tick(0x0010_91c8) {
        budget_exhausted(c, v0);
        return;
    }
    let start_data = c.lw(TABLE_START);
    let end_value = start_data.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    v0 = extended(end_value);
    if start_data == end_value {
        if !c.tick(0x0010_9230) {
            budget_exhausted(c, v0);
            return;
        }
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_91ec) {
        budget_exhausted(c, v0);
        return;
    }
    let mut input = start_data;
    v0 = extended(c.lb(input.wrapping_add(2)));
    loop {
        if !c.tick(0x0010_9208) {
            budget_exhausted(c, v0);
            return;
        }
        if v0 != 0 {
            if !c.tick(0x0010_9210) {
                budget_exhausted(c, v0);
                return;
            }
            v0 = c.rd(input.wrapping_add(FLAGS)) & MASK;
            c.wd(input.wrapping_add(FLAGS), v0);
        }
        input = input.wrapping_add(SIZE);
        if !c.tick(0x0010_9228) {
            budget_exhausted(c, v0);
            return;
        }
        if input == end_value {
            break;
        }
        v0 = extended(c.lb(input.wrapping_add(2)));
    }
    if !c.tick(0x0010_9230) {
        budget_exhausted(c, v0);
        return;
    }
    c.set64(V0, v0);
    return_value(c);
}

/// `FUN_00109b98` — bounds a0 to [0, 200] and writes the result (16 bits) to 0x00303638.
///
/// - Return v0 = 1 if a0 >= 0 (64-bit signed), otherwise 0.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn clamp_0_200_and_write_word_303638(c: &mut Ctx) {
    const ADDRESS: u32 = 0x0030_3638;
    let value = c.i64(A0);
    let clamp_value = if value < 0 {
        0
    } else if value > 200 {
        200
    } else {
        value
    };
    c.wh(ADDRESS, clamp_value as u16);
    return_value_value(c, (value >= 0) as u32);
}

/// `FUN_00109bd0` — writes the low byte of a0 to 0x00303636 and that of a1 to 0x00303637.
///
/// - Return v0 = 0x00300000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_two_bytes_303636_303637(c: &mut Ctx) {
    let first_value = c.u64(A0) as u8;
    let second = c.u64(A1) as u8;
    c.wb(0x0030_3636, first_value);
    c.wb(0x0030_3637, second);
    return_value_value(c, 0x0030_0000);
}

/// `FUN_0010aaf0` — searches for the first ACTIVE entry (byte +2 non-zero) of the table
/// of 2112-byte entries (start at 0x00300664, count at 0x00300668) whose 32-bit word +1804
/// equals a0 (64-bit comparison).
///
/// - Return v0 = address of the entry, 0 if absent.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn find_input_2112_active_per_field_1804(c: &mut Ctx) {
    const TABLE_START: u32 = 0x0030_0664;
    const TABLE_COUNT: u32 = 0x0030_0668;
    const SIZE: u32 = 2112;
    const FIELD: u32 = 1804;
    let mut v0 = c.u64(V0);
    if !c.tick(0x0010_aaf0) {
        budget_exhausted(c, v0);
        return;
    }
    let start_data = c.lw(TABLE_START);
    let end_value = start_data.wrapping_add(c.lw(TABLE_COUNT).wrapping_mul(SIZE));
    v0 = extended(end_value);
    if start_data == end_value {
        if !c.tick(0x0010_ab3c) {
            budget_exhausted(c, v0);
            return;
        }
        c.set64(V0, 0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_ab14) {
        budget_exhausted(c, v0);
        return;
    }
    let mut input = start_data;
    v0 = extended(c.lb(input.wrapping_add(2)));
    loop {
        if !c.tick(0x0010_ab18) {
            budget_exhausted(c, v0);
            return;
        }
        if v0 != 0 {
            if !c.tick(0x0010_ab20) {
                budget_exhausted(c, v0);
                return;
            }
            v0 = extended(c.lw(input.wrapping_add(FIELD)));
            if v0 == c.u64(A0) {
                if !c.tick(0x0010_ab2c) {
                    budget_exhausted(c, v0);
                    return;
                }
                c.set64(V0, extended(input));
                return_value(c);
                return;
            }
        }
        input = input.wrapping_add(SIZE);
        if !c.tick(0x0010_ab34) {
            budget_exhausted(c, v0);
            return;
        }
        if input == end_value {
            if !c.tick(0x0010_ab3c) {
                budget_exhausted(c, v0);
                return;
            }
            c.set64(V0, 0);
            return_value(c);
            return;
        }
        v0 = extended(c.lb(input.wrapping_add(2)));
    }
}

/// `FUN_0010aeb0` — writes bit 0 of a0 into the byte 0x00303690 and returns the old
/// byte (signed).
///
/// - Return v0 = old byte (sign-extended).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flag_303690_old_return_it(c: &mut Ctx) {
    const FLAG: u32 = 0x0030_3690;
    let old_data = c.lb(FLAG);
    let value = (c.u64(A0) & 1) as u8;
    c.wb(FLAG, value);
    return_value_value(c, old_data);
}

/// `FUN_0010aec8` — inverts the byte 0x00303690 (0 <-> 1) and returns the new byte.
///
/// - Return v0 = new value (0 or 1).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn toggle_flag_303690(c: &mut Ctx) {
    const FLAG: u32 = 0x0030_3690;
    let new_value = (c.lbu(FLAG) + 1) & 1;
    c.wb(FLAG, new_value as u8);
    return_value_value(c, new_value);
}

/// `FUN_0010b6d0` — stores the list pointer (object +1772) in 0x003036a8, then, if the
/// list is non-zero and the count (object +1792) is positive, walks the list of
/// `count` records of 32 bytes. For each, `u16 +2` indexes table 1
/// (object base +1784, stride 112) and `u16 +0` indexes table 2 (object base +1776, stride 112):
/// the 64-bit word +24 receives `table1[+2].u16(+106) & 0x3fff` in bits 0..13 and
/// `table2[+0].u16(+106) & 0x3fff` in bits 37..50.
///
/// - Return v0: 0x00300000 if the list is null; the count if count <= 0; 0 after the loop.
/// - Unbounded loop (count read from RAM): `tick` budget, at the same points as the
///   recompiled version.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn fill_records_fields_32_bytes(c: &mut Ctx) {
    const LIST: u32 = 1772;
    const COUNT: u32 = 1792;
    const TABLE_1: u32 = 1784;
    const TABLE_2: u32 = 1776;
    const INPUT_SIZE: u32 = 112;
    const RECORD_SIZE: u32 = 32;
    const FIELD_WORD: u32 = 24;
    const MEMO: u32 = 0x0030_36a8;
    const MASK_14: u64 = 0x3fff;
    const OFFSET_2: u32 = 37;
    let mut v0 = c.u64(V0);
    let object = c.u32(A0);
    if !c.tick(0x0010_b6d0) {
        budget_exhausted(c, v0);
        return;
    }
    let list_value = c.lw(object.wrapping_add(LIST));
    c.ww(MEMO, list_value);
    v0 = 0x0030_0000;
    if list_value == 0 {
        if !c.tick(0x0010_b77c) {
            budget_exhausted(c, v0);
            return;
        }
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_b6e4) {
        budget_exhausted(c, v0);
        return;
    }
    let count_data = c.lw(object.wrapping_add(COUNT));
    v0 = extended(count_data);
    if (count_data as i32) <= 0 {
        if !c.tick(0x0010_b77c) {
            budget_exhausted(c, v0);
            return;
        }
        c.set64(V0, v0);
        return_value(c);
        return;
    }
    if !c.tick(0x0010_b6f0) {
        budget_exhausted(c, v0);
        return;
    }
    let mut record = list_value;
    let mut i: i64 = 0;
    loop {
        if !c.tick(0x0010_b718) {
            budget_exhausted(c, v0);
            return;
        }
        i += 1;
        let index_2 = c.lhu(record.wrapping_add(2));
        let index_1 = c.lhu(record);
        let base_1 = c.lw(object.wrapping_add(TABLE_1));
        let input_1 = base_1.wrapping_add(index_2.wrapping_mul(INPUT_SIZE));
        let mut word_value = c.rd(record.wrapping_add(FIELD_WORD)) & !MASK_14;
        word_value |= (c.lhu(input_1.wrapping_add(106)) as u64) & MASK_14;
        c.wd(record.wrapping_add(FIELD_WORD), word_value);
        word_value &= !(MASK_14 << OFFSET_2);
        let base_2 = c.lw(object.wrapping_add(TABLE_2));
        let input_2 = base_2.wrapping_add(index_1.wrapping_mul(INPUT_SIZE));
        word_value |= ((c.lhu(input_2.wrapping_add(106)) as u64) & MASK_14) << OFFSET_2;
        c.wd(record.wrapping_add(FIELD_WORD), word_value);
        v0 = (i < extended(c.lw(object.wrapping_add(COUNT))) as i64) as u64;
        if v0 == 0 {
            break;
        }
        record = record.wrapping_add(RECORD_SIZE);
    }
    if !c.tick(0x0010_b77c) {
        budget_exhausted(c, v0);
        return;
    }
    c.set64(V0, v0);
    return_value(c);
}

/// `FUN_0010b788` — writes bit 13 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flags_bit13(c: &mut Ctx) {
    let object = c.u32(A0);
    let value = c.u64(A1);
    let new_value = write_flags_bit(c, object, 13, value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_0010b920` — if the 16-bit word +4 of the sub-structure (object +460) is below
/// 2097, returns 0; otherwise returns the 16-bit word +6 of this sub-structure.
///
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_word_6_if_word_4_reached_2097(c: &mut Ctx) {
    const UNDER_STRUCTURE: u32 = 460;
    const THRESHOLD: u32 = 2097;
    let object = c.u32(A0);
    let under_value = c.lw(object.wrapping_add(UNDER_STRUCTURE));
    if c.lhu(under_value.wrapping_add(4)) < THRESHOLD {
        return_value_value(c, 0);
        return;
    }
    return_value_value(c, c.lhu(under_value.wrapping_add(6)));
}

/// `FUN_0010b9b8` — writes bit 40 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flags_bit40(c: &mut Ctx) {
    let object = c.u32(A0);
    let value = c.u64(A1);
    let new_value = write_flags_bit(c, object, 40, value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_0010ba08` — classifies a0..a1 (interval [a0, a1[ if a0 < a1, [a1, a0[ otherwise)
/// against a2 and a3 (64-bit signed comparisons).
///
/// - a0 == a1: 1.
/// - a0 < a1: 2 if a2 is in [a0, a1[; otherwise 4 if a3 is in it; otherwise 0.
/// - a0 > a1: 3 if a2 is outside [a1, a0[; otherwise 5 if a3 is outside [a1, a0[; otherwise 0.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn class_intervals_a0_a1_and_a2_a3(c: &mut Ctx) {
    let a0 = c.i64(A0);
    let a1 = c.i64(A1);
    let a2 = c.i64(A2);
    let a3 = c.i64(A3);
    let class: u32 = if a0 == a1 {
        1
    } else if a0 < a1 {
        if a0 <= a2 && a2 < a1 {
            2
        } else if a0 <= a3 && a3 < a1 {
            4
        } else {
            0
        }
    } else if a2 >= a0 || a2 < a1 {
        3
    } else if a3 >= a0 || a3 < a1 {
        5
    } else {
        0
    };
    return_value_value(c, class);
}

/// `FUN_0010c050` — writes bit 19 of the flags (+416) to the value a1 (bit 0).
///
/// - Return v0 = new flag word (64 bits).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_flags_bit19(c: &mut Ctx) {
    let object = c.u32(A0);
    let value = c.u64(A1);
    let new_value = write_flags_bit(c, object, 19, value);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_0010c140` — writes the low bytes of a0, a1 and a2 to the addresses 0x0057eaec,
/// 0x0057eaed and 0x0057eaee.
///
/// - Return v0 = 0x00580000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_three_bytes_57eaec(c: &mut Ctx) {
    const BASE: u32 = 0x0057_eaec;
    let first_value = c.u64(A0) as u8;
    let second = c.u64(A1) as u8;
    let third = c.u64(A2) as u8;
    c.wb(BASE, first_value);
    c.wb(BASE + 1, second);
    c.wb(BASE + 2, third);
    return_value_value(c, 0x0058_0000);
}

/// `FUN_0010c160` — for each non-null pointer among a0, a1, a2 (in this order), writes
/// into the pointed 32-bit word the value of the byte 0x0057eaec, 0x0057eaed, 0x0057eaee
/// respectively.
///
/// - Return v0 = 0x00580000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_three_bytes_57eaec_to_pointers(c: &mut Ctx) {
    const BASE: u32 = 0x0057_eaec;
    let pointers = [A0, A1, A2];
    for (offset, register_value) in pointers.into_iter().enumerate() {
        if c.u64(register_value) != 0 {
            let destination = c.u32(register_value);
            let byte = c.lbu(BASE + offset as u32);
            c.ww(destination, byte);
        }
    }
    return_value_value(c, 0x0058_0000);
}

// ---------------------------------------------------------------------------
// Batch 4: functions from 0x0010c1b0 to 0x0010eb10.
// ---------------------------------------------------------------------------

/// Pointer (32-bit word) of the table of 48-byte entries, and its number
/// of entries. Emptied by `empty_table_inputs_48_bytes`.
const TABLE_48_POINTER: u32 = 0x0057_eafc;
const TABLE_48_COUNT: u32 = 0x0057_eb00;
const SIZE_INPUT_48: u32 = 48;

/// Two parallel tables carried by an object (112-byte entries each):
/// table "A" (pointer +1784, signed 16-bit count +1788) and table "B"
/// (pointer +1776, signed 16-bit count +1780). Same offsets as
/// `fill_records_fields_32_bytes`.
const TABLE_A_POINTER: u32 = 1784;
const TABLE_A_COUNT: u32 = 1788;
const TABLE_B_POINTER: u32 = 1776;
const TABLE_B_COUNT: u32 = 1780;
const SIZE_INPUT_112: u32 = 112;

/// State of a plane/transfer kept in RAM (0x0057eb30..0x0057eb3f) and the two
/// bases of the zone it designates (0x70000000 or 0x70002000, 16 KiB apart).
const PLAN_STATE: u32 = 0x0057_eb30;
const PLAN_ADDRESS: u32 = 0x0057_eb34;
const PLAN_CURSOR: u32 = 0x0057_eb38;
const PLAN_VALUE: u32 = 0x0057_eb3c;
const ZONE_BASE_0: u32 = 0x7000_0000;
const ZONE_BASE_1: u32 = 0x7000_2000;

/// Address of the entry `index` of the 48-byte table, or None if the index is out of
/// the table. The game's test is `count < index` as a signed 64-bit comparison (`slt`
/// compares the count, sign-extended from `lw`, with the full argument): a negative
/// index or one greater than or equal to the count is therefore refused.
fn input_48_bytes(c: &Ctx, index: u64) -> Option<u32> {
    let count_data = c.lw(TABLE_48_COUNT) as i32 as i64;
    if count_data < index as i64 {
        return None;
    }
    let table = c.lw(TABLE_48_POINTER);
    Some(table.wrapping_add((index as u32).wrapping_mul(SIZE_INPUT_48)))
}

/// Address of the entry `index` of one of the two 112-byte tables of an object,
/// or None if the index is out of the table (same signed test as above, on the
/// 16-bit signed count).
fn input_112_bytes(c: &Ctx, object: u32, count_offset: u32, pointer_offset: u32, index: u64) -> Option<u32> {
    let count_data = c.lh(object.wrapping_add(count_offset)) as i32 as i64;
    if count_data < index as i64 {
        return None;
    }
    let table = c.lw(object.wrapping_add(pointer_offset));
    Some(table.wrapping_add((index as u32).wrapping_mul(SIZE_INPUT_112)))
}

/// `FUN_0010c1b0` — copies two global words to the supplied pointers:
/// `[a0] = [0x0057eaf0]` if a0 is non-zero, `[a1] = [0x0057eaf4]` if a1 is
/// non-zero. The two words are those that precede the 48-byte table.
///
/// - a0, a1 = destinations (tested on 64 bits). Return v0 = 0x00580000
///   (value left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn copy_two_words_globals_to_pointers(c: &mut Ctx) {
    const FIRST: u32 = 0x0057_eaf0;
    const SECOND: u32 = 0x0057_eaf4;
    if c.u64(A0) != 0 {
        let destination = c.u32(A0);
        c.ww(destination, c.lw(FIRST));
    }
    if c.u64(A1) != 0 {
        let destination = c.u32(A1);
        c.ww(destination, c.lw(SECOND));
    }
    return_value_value(c, 0x0058_0000);
}

/// `FUN_0010c768` — difference of the words +1760 of two objects:
/// `v0 = [ [a0] + 1760 ] - [ [a1] + 1760 ]` (32-bit modular subtraction).
///
/// - a0, a1 = addresses of object pointers. Return v0 = the difference.
/// - Role in the game: unknown, probably a sort order on this field
///   (TODO: name it after its callers).
pub fn field_difference_two_1760_objects(c: &mut Ctx) {
    const FIELD: u32 = 1760;
    let first_object = c.lw(c.u32(A0));
    let second_object = c.lw(c.u32(A1));
    return_value_value(c, c.lw(first_object.wrapping_add(FIELD)).wrapping_sub(c.lw(second_object.wrapping_add(FIELD))));
}

/// `FUN_0010d2c0` — 16-bit word (+106) of the entry a1 of table A of the object
/// a0 (112-byte entries).
///
/// - a0 = object, a1 = index. Return v0 = the unsigned 16-bit word, 0 if the index
///   is out of the table.
/// - Role in the game: unknown, same field as `fill_records_fields_32_bytes`
///   (TODO: name it after its callers).
pub fn read_word_106_table_1784(c: &mut Ctx) {
    let object = c.u32(A0);
    let index = c.u64(A1);
    match input_112_bytes(c, object, TABLE_A_COUNT, TABLE_A_POINTER, index) {
        Some(input) => return_value_value(c, c.lhu(input.wrapping_add(106))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010d2f0` — like `read_word_106_table_1784`, on table B.
///
/// - a0 = object, a1 = index. Return v0 = 16-bit word (+106), 0 outside the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_word_106_table_1776(c: &mut Ctx) {
    let object = c.u32(A0);
    let index = c.u64(A1);
    match input_112_bytes(c, object, TABLE_B_COUNT, TABLE_B_POINTER, index) {
        Some(input) => return_value_value(c, c.lhu(input.wrapping_add(106))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010d320` — 32-bit word (+96) of the entry a1 of table A of the object a0.
///
/// - a0 = object, a1 = index. Return v0 = the word (sign-extended), 0 outside the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_word_96_table_1784(c: &mut Ctx) {
    let object = c.u32(A0);
    let index = c.u64(A1);
    match input_112_bytes(c, object, TABLE_A_COUNT, TABLE_A_POINTER, index) {
        Some(input) => return_value_value(c, c.lw(input.wrapping_add(96))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010d350` — like `read_word_96_table_1784`, on table B.
///
/// - a0 = object, a1 = index. Return v0 = 32-bit word (+96), 0 outside the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_word_96_table_1776(c: &mut Ctx) {
    let object = c.u32(A0);
    let index = c.u64(A1);
    match input_112_bytes(c, object, TABLE_B_COUNT, TABLE_B_POINTER, index) {
        Some(input) => return_value_value(c, c.lw(input.wrapping_add(96))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010d6d0` — empties the 48-byte entry table: pointer and count
/// reset to 0.
///
/// - Return v0 = 0x00580000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn empty_table_inputs_48_bytes(c: &mut Ctx) {
    c.ww(TABLE_48_POINTER, 0);
    c.ww(TABLE_48_COUNT, 0);
    return_value_value(c, 0x0058_0000);
}

/// `FUN_0010d988` — writes the low byte of a1 at offset +40 of the entry a0 of the
/// 48-byte table.
///
/// - a0 = index, a1 = value. Return v0 = address of the entry written; if the index
///   is out of the table, nothing is written and v0 = 48 (the size of an entry,
///   value left by the game in v0).
/// - Role in the game: unknown, one byte among other fields of the same entry
///   (the functions out of scope write floats there) (TODO: name it after
///   its callers).
pub fn write_byte_40_input_48_bytes(c: &mut Ctx) {
    const FIELD: u32 = 40;
    let index = c.u64(A0);
    let value = c.u32(A1);
    match input_48_bytes(c, index) {
        Some(input) => {
            c.wb(input.wrapping_add(FIELD), value as u8);
            return_value_value(c, input);
        }
        None => return_value_value(c, SIZE_INPUT_48),
    }
}

/// `FUN_0010d9c0` — reads the byte +40 of the entry a0 of the 48-byte table.
///
/// - a0 = index. Return v0 = byte sign-extended, 0 if the index is out of the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_byte_40_input_48_bytes(c: &mut Ctx) {
    const FIELD: u32 = 40;
    let index = c.u64(A0);
    match input_48_bytes(c, index) {
        Some(input) => return_value_value(c, c.lb(input.wrapping_add(FIELD))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010dae8` — writes the low byte of a1 at offset +41 of the entry a0 of the
/// 48-byte table (immediate neighbour of the field written by
/// `write_byte_40_input_48_bytes`).
///
/// - a0 = index, a1 = value. Return v0 = address of the entry written; 48 if
///   the index is out of the table (nothing is then written).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_byte_41_input_48_bytes(c: &mut Ctx) {
    const FIELD: u32 = 41;
    let index = c.u64(A0);
    let value = c.u32(A1);
    match input_48_bytes(c, index) {
        Some(input) => {
            c.wb(input.wrapping_add(FIELD), value as u8);
            return_value_value(c, input);
        }
        None => return_value_value(c, SIZE_INPUT_48),
    }
}

/// `FUN_0010db20` — reads the byte +41 of the entry a0 of the 48-byte table.
///
/// - a0 = index. Return v0 = byte sign-extended, 0 if the index is out of the table.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn read_byte_41_input_48_bytes(c: &mut Ctx) {
    const FIELD: u32 = 41;
    let index = c.u64(A0);
    match input_48_bytes(c, index) {
        Some(input) => return_value_value(c, c.lb(input.wrapping_add(FIELD))),
        None => return_value_value(c, 0),
    }
}

/// `FUN_0010dc48` — updates the byte +404 of the object a0:
/// `byte = (byte & ~a2) | a1` (a2 and a1 are taken on 64 bits; only the low byte
/// of the result is written).
///
/// - a0 = object, a1 = bits to set, a2 = mask of the bits to clear first.
///   Return v0 = the full result (64 bits, before truncation on the write).
/// - Role in the game: unknown, read-modify-write of a flag byte
///   (TODO: name it after its callers).
pub fn met_a_day_byte_404_with_mask(c: &mut Ctx) {
    const FIELD: u32 = 404;
    let address_value = c.u32(A0).wrapping_add(FIELD);
    let old_data = c.lbu(address_value) as u64;
    let new_value = (old_data & !c.u64(A2)) | c.u64(A1);
    c.wb(address_value, new_value as u8);
    c.set64(V0, new_value);
    return_value(c);
}

/// `FUN_0010de98` — (re)initializes the transfer state: state = 0, address = a0,
/// cursor = 0, value = 0.
///
/// - a0 = stored address. Return v0 = 0x70000000 (the zone base of state 0,
///   left by the game in v0).
/// - Role in the game: unknown; 0x70000000 is a 16 KiB zone base
///   (TODO: name it after its callers).
pub fn initialise_state_transfer(c: &mut Ctx) {
    let address_value = c.u32(A0);
    c.ww(PLAN_STATE, 0);
    c.ww(PLAN_ADDRESS, address_value);
    c.ww(PLAN_CURSOR, 0);
    c.ww(PLAN_VALUE, 0);
    return_value_value(c, ZONE_BASE_0);
}

/// `FUN_0010dec0` — base of the zone according to the state: 0x70002000 if the state is
/// non-zero, 0x70000000 otherwise.
///
/// - Return v0 = this base.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn base_zone_if_state_non_null(c: &mut Ctx) {
    let state_value = c.lw(PLAN_STATE);
    return_value_value(c, if state_value != 0 { ZONE_BASE_1 } else { ZONE_BASE_0 });
}

/// `FUN_0010dee0` — base of the zone according to the state, reverse choice of
/// `base_zone_if_state_non_null`: 0x70000000 if the state is non-zero, 0x70002000 otherwise.
///
/// - Return v0 = this base.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn base_zone_if_state_null(c: &mut Ctx) {
    let state_value = c.lw(PLAN_STATE);
    return_value_value(c, if state_value != 0 { ZONE_BASE_0 } else { ZONE_BASE_1 });
}

/// `FUN_0010dff8` — index of a0 in the current zone: `(a0 - base) >> 4`
/// arithmetic, where the base is 0x70000000 if the state is zero, 0x70002000 otherwise
/// (the negative integers of the subtraction are written directly as constants:
/// 0x90000000 = -0x70000000, 0x8fffe000 = -0x70002000).
///
/// - a0 = address in the zone. Return v0 = its 16-byte entry index
///   (division by 16 rounded down, like `sra`).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn index_in_zone_16_bytes(c: &mut Ctx) {
    const LESS_ZONE_0: u32 = 0x9000_0000; // -0x70000000
    const LESS_ZONE_1: u32 = 0x8fff_e000; // -0x70002000
    let address_value = c.u32(A0);
    let state_value = c.lw(PLAN_STATE);
    let offset = if state_value == 0 { LESS_ZONE_0 } else { LESS_ZONE_1 };
    let sum_value = address_value.wrapping_add(offset);
    return_value_value(c, ((sum_value as i32) >> 4) as u32);
}

/// `FUN_0010e2b0` — loads the stored value if the cursor is still below 4.
///
/// Trap: the game does `slti v0, cursor, 4` then overwrites v0 with `lui v0,0x0058`
/// in the delay slot; the value read therefore goes into v1, which is not a return
/// register. The observable result is always 0x00580000.
///
/// - Return v0 = 0x00580000 in all cases; v1 = `[0x0057eb3c]` if
///   `[0x0057eb38] < 4` (signed comparison), unchanged otherwise.
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn charge_value_if_cursor_under_4(c: &mut Ctx) {
    const THRESHOLD: i64 = 4;
    let cursor = c.lw(PLAN_CURSOR);
    if (cursor as i32 as i64) < THRESHOLD {
        let value = c.lw(PLAN_VALUE);
        c.set32(V1, value);
    }
    return_value_value(c, 0x0058_0000);
}

/// `FUN_0010e308` — waits until bit 0x100 of the register 0x1000d000 falls back to 0
/// (active wait on a hardware register, without delay).
///
/// - Return v0 = the last value of the tested bit (0 on normal exit).
/// - Unbounded loop (hardware register): `tick` budget, at the same points as
///   the recompiled version.
/// - Role in the game: unknown (TODO: identify the register 0x1000d000).
pub fn wait_that_bit_256_fall_back(c: &mut Ctx) {
    const REGISTER: u32 = 0x1000_d000;
    const BIT: u64 = 0x0100;
    let mut v0 = c.u64(V0);
    if !c.tick(0x0010_e308) {
        budget_exhausted(c, v0);
        return;
    }
    loop {
        if !c.tick(0x0010_e310) {
            budget_exhausted(c, v0);
            return;
        }
        v0 = c.lw(REGISTER) as u64 & BIT;
        if v0 == 0 {
            break;
        }
    }
    if !c.tick(0x0010_e32c) {
        budget_exhausted(c, v0);
        return;
    }
    c.set64(V0, v0);
    return_value(c);
}

/// `FUN_0010eaa0` — writes the low bytes of a0, a1 and a2 to 0x0057eb46, 0x0057eb47
/// and 0x0057eb48.
///
/// - Return v0 = 0x00580000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_three_bytes_eb46(c: &mut Ctx) {
    const BASE: u32 = 0x0057_eb46;
    let first_value = c.u32(A0) as u8;
    let second = c.u32(A1) as u8;
    let third = c.u32(A2) as u8;
    c.wb(BASE, first_value);
    c.wb(BASE + 1, second);
    c.wb(BASE + 2, third);
    return_value_value(c, 0x0058_0000);
}

/// `FUN_0010eb10` — writes the low bytes of a0, a1, a2 and a3 to 0x0057eb54,
/// 0x0057eb55, 0x0057eb56 and 0x0057eb57.
///
/// - Return v0 = 0x00580000 (left by the game in v0).
/// - Role in the game: unknown (TODO: name it after its callers).
pub fn write_four_bytes_eb54(c: &mut Ctx) {
    const BASE: u32 = 0x0057_eb54;
    let bytes_value = [c.u32(A0) as u8, c.u32(A1) as u8, c.u32(A2) as u8, c.u32(A3) as u8];
    for (offset, byte) in bytes_value.into_iter().enumerate() {
        c.wb(BASE + offset as u32, byte);
    }
    return_value_value(c, 0x0058_0000);
}

// ------------------------------------------------------------------ memory copies

/// True if the `n` bytes starting at `a` are ordinary RAM without an active probe: direct access to `c.ram`.
#[inline(always)]
fn ram_direct(c: &Ctx, a: u32, n: u32) -> bool {
    a as u64 + n as u64 <= c.mem_fast_lim as u64
}

/// Forward copy of `memcpy`: blocks of 32 bytes if everything is aligned on 16 (`blocks`), then words of 8, then bytes.
/// The high half of v0 keeps that of the last quadword read, as the original does.
fn copy_before(c: &mut Ctx, dst: u32, src: u32, n: u32, blocks: bool) {
    if ram_direct(c, src, n) && ram_direct(c, dst, n) && (dst <= src || dst - src >= n) {
        c.ram.copy_within(src as usize..(src + n) as usize, dst as usize);
        if blocks {
            let q = c.rq(dst + (n & !31) - 16);
            c.set128(V0, q);
        }
        return;
    }
    let (mut s, mut d, mut n) = (src, dst, n);
    if blocks {
        let mut q = 0;
        loop {
            for _ in 0..2 {
                q = c.rq(s);
                c.wq(d, q);
                s = s.wrapping_add(16);
                d = d.wrapping_add(16);
            }
            n = n.wrapping_sub(32);
            if extended(n) < 32 {
                break;
            }
        }
        c.set128(V0, q);
        while extended(n) >= 8 {
            let v = c.rd(s);
            c.wd(d, v);
            s = s.wrapping_add(8);
            d = d.wrapping_add(8);
            n -= 8;
        }
    }
    for k in 0..n {
        let v = c.rb(s.wrapping_add(k));
        c.wb(d.wrapping_add(k), v);
    }
}

/// `memcpy(a0 = destination, a1 = source, a2 = size)`. Return v0 = destination.
pub fn copy_memory(c: &mut Ctx) {
    let destination = c.u64(A0);
    let (dst, src, n) = (c.u32(A0), c.u32(A1), c.u32(A2));
    let blocks = c.u64(A2) >= 32 && (dst | src) & 15 == 0;
    copy_before(c, dst, src, n, blocks);
    c.set64(V0, destination);
    return_value(c)
}

/// `memmove(a0 = destination, a1 = source, a2 = size)`. Return v0 = destination.
pub fn move_memory(c: &mut Ctx) {
    let destination = c.u64(A0);
    let (dst, src, n) = (c.u32(A0), c.u32(A1), c.u32(A2));
    if c.u64(A1) < destination && destination < extended(src.wrapping_add(n)) {
        if ram_direct(c, src, n) && ram_direct(c, dst, n) {
            c.ram.copy_within(src as usize..(src + n) as usize, dst as usize);
        } else {
            for k in (0..n).rev() {
                let v = c.rb(src.wrapping_add(k));
                c.wb(dst.wrapping_add(k), v);
            }
        }
    } else {
        let blocks = c.u64(A2) >= 32 && (dst | src) & 15 == 0;
        copy_before(c, dst, src, n, blocks);
    }
    c.set64(V0, destination);
    return_value(c)
}

/// Writes `n` times the byte `v` starting at `dst`.
fn fill_value(c: &mut Ctx, dst: u32, v: u8, n: u32) {
    if ram_direct(c, dst, n) {
        c.ram[dst as usize..(dst + n) as usize].fill(v);
        return;
    }
    let mut k = 0;
    if dst & 15 == 0 {
        while n - k >= 16 {
            c.wq(dst.wrapping_add(k), u128::from_le_bytes([v; 16]));
            k += 16;
        }
    }
    while k < n {
        c.wb(dst.wrapping_add(k), v);
        k += 1;
    }
}

/// `memset(a0 = destination, a1 = byte, a2 = size)`. Return v0 = destination.
pub fn fill_memory(c: &mut Ctx) {
    let destination = c.u64(A0);
    let (dst, v, n) = (c.u32(A0), c.u32(A1) as u8, c.u32(A2));
    fill_value(c, dst, v, n);
    c.set64(V0, destination);
    return_value(c)
}

/// `bzero(a0 = destination, a1 = size)`. The counter that went down to -1 stays in v0.
pub fn clear_memory(c: &mut Ctx) {
    let (dst, n) = (c.u32(A0), c.u32(A1));
    fill_value(c, dst, 0, n);
    return_value_value(c, u32::MAX)
}

// ------------------------------------------------------------------ file decompression

/// State of the decompressor: source, destination, end of the first source chunk, second chunk.
#[derive(Clone, Copy)]
struct Lz {
    source: u32,
    output: u32,
    start_data: u32,
    end_value: u32,
    next_here: u32,
    change: bool,
}

impl Lz {
    /// Advances one source byte; at the end of the first chunk, switches (only once) to the second.
    #[inline(always)]
    fn advance_value(&mut self) {
        self.source = self.source.wrapping_add(1);
        if !self.change && self.source.wrapping_sub(self.end_value) as i32 >= 0 {
            self.change = true;
            self.source = self.next_here;
        }
    }

    #[inline(always)]
    fn byte(&mut self, ram: &[u8]) -> u8 {
        let v = ram[self.source as usize];
        self.advance_value();
        v
    }

    fn slow_byte(&mut self, c: &Ctx) -> u8 {
        let v = c.rb(self.source);
        self.advance_value();
        v
    }

    fn pose_slow(&mut self, c: &mut Ctx, v: u8) {
        c.wb(self.output, v);
        self.output = self.output.wrapping_add(1);
    }

    /// Decompresses directly into RAM. False: an access would leave ordinary RAM (or the count is zero); the state is
    /// then that of the start of the current code, nothing is written for it, and `slow` takes over.
    fn fast(&mut self, ram: &mut [u8], bits: u32) -> bool {
        let limit_value = ram.len() as u64;
        if self.next_here as u64 + 130 > limit_value {
            return false;
        }
        loop {
            // The longest code reads 126 bytes and writes 65535.
            if self.source as u64 + 130 > limit_value || self.output as u64 + 0x1_0000 > limit_value {
                return false;
            }
            let resume_value = *self;
            let code = self.byte(ram) as u32;
            let s = self.output as usize;
            if code & 0x80 != 0 {
                let n = ((code & 0x7f) >> bits) as usize + 3;
                let top_value = (code & ((1 << bits) - 1)) << 8;
                let distance = (top_value | self.byte(ram) as u32) as usize + 1;
                // Before the start of the output, the game reads zeros.
                let zeros = distance.saturating_sub(s - self.start_data as usize).min(n);
                ram[s..s + zeros].fill(0);
                let (s, n) = (s + zeros, n - zeros);
                if n != 0 {
                    if distance >= n {
                        let (before_value, after) = ram.split_at_mut(s);
                        after[..n].copy_from_slice(&before_value[s - distance..s - distance + n]);
                    } else {
                        for k in s..s + n {
                            ram[k] = ram[k - distance];
                        }
                    }
                }
                self.output = (s + n) as u32;
            } else if code >= 0x7e {
                let mut n = self.byte(ram) as usize;
                if code == 0x7e {
                    n += 4;
                } else {
                    n |= (self.byte(ram) as usize) << 8;
                }
                if n == 0 {
                    *self = resume_value;
                    return false;
                }
                let v = self.byte(ram);
                ram[s..s + n].fill(v);
                self.output += n as u32;
            } else if code != 0 {
                let (n, p) = (code as usize, self.source as usize);
                let integer = self.change || self.end_value.wrapping_sub(self.source + code) as i32 > 0;
                if integer && (s <= p || s >= p + n) {
                    ram.copy_within(p..p + n, s);
                    self.source += code;
                } else {
                    for k in s..s + n {
                        ram[k] = self.byte(ram);
                    }
                }
                self.output += code;
            } else {
                return true;
            }
        }
    }

    /// Same decompression, byte by byte, through the game's accesses. False: execution budget used up.
    #[cold]
    fn slow(&mut self, c: &mut Ctx, bits: u32, address_value: u32) -> bool {
        loop {
            if !c.tick_front(address_value, 1) {
                return false;
            }
            let code = self.slow_byte(c) as u32;
            if code & 0x80 != 0 {
                let n = ((code & 0x7f) >> bits) + 3;
                let top_value = (code & ((1 << bits) - 1)) << 8;
                let distance = (top_value | self.slow_byte(c) as u32) + 1;
                for _ in 0..n {
                    let written_value = self.output.wrapping_sub(self.start_data);
                    let v = if written_value < distance { 0 } else { c.rb(self.output.wrapping_sub(distance)) };
                    self.pose_slow(c, v);
                }
            } else if code >= 0x7e {
                let mut n = self.slow_byte(c) as u32;
                if code == 0x7e {
                    n += 4;
                } else {
                    n |= (self.slow_byte(c) as u32) << 8;
                }
                let v = self.slow_byte(c);
                // A zero count makes 2^32 turns, as the original does.
                loop {
                    self.pose_slow(c, v);
                    n = n.wrapping_sub(1);
                    if n == 0 {
                        break;
                    }
                }
            } else if code != 0 {
                for _ in 0..code {
                    let v = self.slow_byte(c);
                    self.pose_slow(c, v);
                }
            } else {
                return true;
            }
        }
    }
}

/// a0 = source (5-byte header), a1 = output, a2 = size of the first chunk, a3 = second chunk.
/// `bits`: distance bits carried by the code of a copy (3 or 4).
fn decompress(c: &mut Ctx, bits: u32, address_value: u32) {
    let (source, output) = (c.u32(A0), c.u32(A1));
    let mut e = Lz {
        source: source.wrapping_add(5),
        output,
        start_data: output,
        end_value: source.wrapping_add(c.u32(A2)),
        next_here: c.u32(A3),
        change: false,
    };
    let limit_value = c.mem_fast_lim as usize;
    if !e.fast(&mut c.ram[..limit_value], bits) {
        e.slow(c, bits, address_value);
    }
    // German and Spanish discs: battle modules point into the program.
    crate::eu_discs::module(c, e.start_data, e.output);
    c.set32(A0, e.source);
    c.set32(A1, e.output);
    return_value(c)
}

/// `sa_meth01dec_split`: lengths on 4 bits, distances on 11.
pub fn decompress_method_1(c: &mut Ctx) {
    decompress(c, 3, 0x0025_5cf8)
}

/// `sa_meth02dec_split`: lengths on 3 bits, distances on 12.
pub fn decompress_method_2(c: &mut Ctx) {
    decompress(c, 4, 0x0025_5ec8)
}

/// `cd_decode_data(a0 = read request)`: decompresses in place the file that has just been read. The last 0x1800
/// bytes go through the read buffer, the rest is pushed to the end of the zone, then decompressed to its start.
pub fn decode_file_lu(c: &mut Ctx) {
    const BUFFER: u32 = 0x0059_5f50; // g_CdReadBuffer
    const TIP: u32 = 0x1800;
    let request_value = c.u32(A0);
    let zone = c.lw(request_value.wrapping_add(4));
    let size_value = c.lw(request_value.wrapping_add(0x2c));
    let unfolded = (1..5).fold(0u32, |t, k| t | c.lbu(zone.wrapping_add(k)) << (8 * (k - 1)));
    let buffer_value = c.lw(BUFFER);
    if size_value <= TIP {
        c.set32(A0, buffer_value);
        c.set32(A1, zone);
        c.set32(A2, size_value);
        copy_memory(c);
        c.set32(A0, zone);
        c.set32(A1, c.lw(BUFFER));
        c.jump = ps2_rt::OptAddr::Some(0x0025_4980); // sa_decode
        return;
    }
    let rest = size_value.wrapping_sub(TIP);
    let tip = zone.wrapping_add(rest);
    if ram_direct(c, tip, TIP) && ram_direct(c, buffer_value, TIP) && tip.abs_diff(buffer_value) >= TIP {
        c.ram.copy_within(tip as usize..(tip + TIP) as usize, buffer_value as usize);
    } else {
        for k in (0..TIP).step_by(32) {
            let words_value: [u64; 4] = std::array::from_fn(|i| c.rd(tip.wrapping_add(k + 8 * i as u32)));
            for (i, v) in words_value.into_iter().enumerate() {
                c.wd(buffer_value.wrapping_add(k + 8 * i as u32), v);
            }
        }
    }
    let end_value = zone.wrapping_add(unfolded);
    let mut moved = end_value;
    if rest as i32 > 0 {
        moved = end_value.wrapping_sub(rest);
        if ram_direct(c, zone, rest) && ram_direct(c, moved, rest) && (moved >= zone || zone - moved >= rest) {
            c.ram.copy_within(zone as usize..(zone + rest) as usize, moved as usize);
        } else {
            for k in (0..rest).rev() {
                let v = c.rb(zone.wrapping_add(k));
                c.wb(moved.wrapping_add(k), v);
            }
        }
    }
    let method = c.lbu(moved);
    c.set32(V0, 2);
    if method != 1 && method != 2 {
        return return_value(c);
    }
    c.set32(A0, moved);
    c.set32(A1, zone);
    c.set32(A2, rest);
    c.set32(A3, c.lw(BUFFER));
    if method == 1 { decompress_method_1(c) } else { decompress_method_2(c) }
}

// ------------------------------------------------------------------ game services

/// `op_ot_chain_init`: effect order table, 4155 "next" DMA tags chained, and three end tags.
pub fn initialise_chain_ot(c: &mut Ctx) {
    const TABLE_OT: u32 = 0x006f_3960;
    const COUNT: u32 = 0x103b;
    let label_value = |a: u32| 0x2000_0000u128 | ((a + 16) as u128) << 32 | (a as u128) << 64;
    if ram_direct(c, TABLE_OT, 16 * COUNT) {
        let zone = &mut c.ram[TABLE_OT as usize..(TABLE_OT + 16 * COUNT) as usize];
        for (q, a) in zone.chunks_exact_mut(16).zip((TABLE_OT..).step_by(16)) {
            q.copy_from_slice(&label_value(a).to_le_bytes());
        }
    } else {
        for k in 0..COUNT {
            let a = TABLE_OT + 16 * k;
            c.wq(a, label_value(a));
        }
    }
    for a in [0x0070_3b20, 0x0070_3c50, 0x0070_3d10] {
        c.wq(a, 0x7000_0000);
    }
    return_value_value(c, 0x0070_3c50)
}

/// `AtelGetBasicWork(a0 = number)`: address of the structure of an actor of the current event. The structures
/// follow each other by kind, each kind with its own size; the last reply is kept.
pub fn atel_base_work(c: &mut Ctx) {
    const CONTROL: u32 = 0x0058_e3d8; // g_AtelCurCtrlWork
    const ERROR: u32 = 0x0058_e994;
    const KEPT_CONTROL: u32 = 0x0058_e998;
    const KEPT_NUMBER: u32 = 0x0058_e99a;
    const KEPT_ADDRESS: u32 = 0x0058_e99c;
    let number_value = c.i64(A0);
    let control = c.lw(CONTROL);
    let kept = c.lw(KEPT_ADDRESS);
    if kept != 0 && c.lhu(control.wrapping_add(0x1a)) == c.lh(KEPT_CONTROL) && number_value == c.lh(KEPT_NUMBER) as i32 as i64 {
        return return_value_value(c, kept);
    }
    let identifier = c.lhu(control.wrapping_add(0x1a));
    let base = c.lw(control.wrapping_add(0x1c));
    c.wh(KEPT_NUMBER, number_value as u16);
    c.wh(KEPT_CONTROL, identifier as u16);
    // AtelReportError(0, 9) clears the error count, AtelReportError(0, 10) increases it.
    let mut number_value = number_value;
    if number_value < 0 {
        c.ww(ERROR, 0);
        number_value = 0;
    }
    if number_value >= c.lhu(control.wrapping_add(0x10)) as i64 {
        let errors_value = c.lw(ERROR).wrapping_add(1) & 0xff;
        c.ww(ERROR, errors_value);
        number_value = 0;
    }
    let lines_value = c.lhu(control.wrapping_add(0x14));
    let lines_event = c.lhu(control.wrapping_add(0x18));
    let backgrounds = c.lhu(control.wrapping_add(0x16));
    let complete = c.lhu(control.wrapping_add(0x0c)).wrapping_sub(lines_value + lines_event + backgrounds);
    let mut number_value = number_value as i32;
    let mut address_value = base;
    let mut size_value = 0x30;
    for (count_data, bytes_value) in [(complete, 0xb58), (backgrounds, 0x558), (lines_value, 0x5b8), (lines_event, 0x2e8)] {
        if number_value < count_data as i32 {
            size_value = bytes_value;
            break;
        }
        number_value = number_value.wrapping_sub(count_data as i32);
        address_value = address_value.wrapping_add(count_data.wrapping_mul(bytes_value));
    }
    address_value = address_value.wrapping_add((number_value as u32).wrapping_mul(size_value));
    c.ww(KEPT_ADDRESS, address_value);
    return_value_value(c, address_value)
}

/// `AtelGetPosWorkAdrs(a0 = actor)`: position block of the actor, according to its kind (0: none).
pub fn atel_position_work(c: &mut Ctx) {
    let actor = c.u32(A0);
    let kind_value = c.lbu(c.lw(actor));
    return_value_value(c, match kind_value {
        4 => 0,
        5 | 6 => actor.wrapping_add(0x284),
        _ => actor.wrapping_add(0x558),
    })
}

/// `Sg_ChrSortByZ(a0 = count)`: selection sort, by increasing +0x18, of the character pointers of 0x00580ba8.
/// On a tie, the last one found wins.
pub fn trie_characters_per_z(c: &mut Ctx) {
    const POINTERS: u32 = 0x0058_0ba8;
    let count_data = c.i64(A0);
    if count_data <= 0 {
        return return_value(c);
    }
    let key_value = |c: &Ctx, case: u32| c.lw(c.lw(case).wrapping_add(0x18));
    let mut case = POINTERS;
    for i in 0..count_data {
        case = POINTERS.wrapping_add(4 * i as u32);
        let mut least = case;
        for j in i..count_data {
            let trial = POINTERS.wrapping_add(4 * j as u32);
            let (a, b) = (key_value(c, trial), key_value(c, least));
            c.set_fbits(0, a);
            c.set_fbits(1, b);
            if c.fcmp_s(0x36, 0, 1) {
                least = trial;
            }
        }
        let (a, b) = (c.lw(least), c.lw(case));
        c.ww(case, a);
        c.ww(least, b);
    }
    return_value_value(c, case)
}

/// `__muldi3`: 64-bit product.
pub fn product_64(c: &mut Ctx) {
    let r = c.u64(A0).wrapping_mul(c.u64(A1));
    c.set64(V0, r);
    return_value(c)
}

// ------------------------------------------------------------------ 64-bit software floats (gcc's fp-bit.c)
//
// The EE has no double: the library computes them in integers. Between ordinary numbers, rounding to nearest even
// like the host processor. Elsewhere it differs from IEEE (denormalized input = 0, denormalized result truncated, own
// NaN): these cases go through the integer translation below.

const MANTISSA: u64 = (1 << 52) - 1;
/// Integer part of an unpacked fraction (52 bits + 8 guard bits).
const UN: u64 = 1 << 60;
/// `__thenan_df`, the structure returned by the operations without result.
const GAME_NAN: u32 = 0x0079_1608;
const ZERO_DP: u32 = 2;
const DP_COUNT: u32 = 3;
const INFINITE_DP: u32 = 4;

/// `fp_number_type`: class (0 and 1 = NaN), sign, exponent, fraction.
#[derive(Clone, Copy)]
struct Real {
    class: u32,
    sign: u32,
    exponent: i32,
    fraction: u64,
}

/// `__unpack_d`
fn unpack_value(bits: u64) -> Real {
    let sign = (bits >> 63) as u32;
    let mantissa = bits & MANTISSA;
    match (bits >> 52) as i32 & 0x7ff {
        0 => Real { class: ZERO_DP, sign, exponent: 0, fraction: 0 },
        0x7ff if mantissa == 0 => Real { class: INFINITE_DP, sign, exponent: 0, fraction: 0 },
        0x7ff => Real { class: (mantissa >> 51) as u32, sign, exponent: 0, fraction: mantissa },
        e => Real { class: DP_COUNT, sign, exponent: e - 1023, fraction: mantissa << 8 | UN },
    }
}

/// `__pack_d`
fn pack_value(r: Real) -> u64 {
    let (exponent, fraction) = match r.class {
        0 | 1 => (0x7ff, r.fraction | 1 << 51),
        INFINITE_DP => (0x7ff, 0),
        ZERO_DP => (0, 0),
        _ if r.fraction == 0 => (0, 0),
        _ if r.exponent < -1022 => {
            let d = (-1022i32).wrapping_sub(r.exponent);
            (0, if d < 57 { r.fraction >> (d & 63) >> 8 } else { 0 })
        }
        _ if r.exponent < 1024 => {
            let f = rounded(r.fraction, false, 0x7f);
            let e = (r.exponent + 1023) as u64;
            if f > u64::MAX >> 3 { (e + 1, f >> 9) } else { (e, f >> 8) }
        }
        _ => (0x7ff, 0),
    };
    (r.sign as u64) << 63 | (exponent & 0x7ff) << 52 | fraction & MANTISSA
}

/// Rounding to nearest even on the 8 guard bits; `rest`: non-zero bits were lost lower down.
/// `otherwise`: what the original adds when the guard bits are not exactly the half.
fn rounded(f: u64, rest: bool, else_value: u64) -> u64 {
    if f & 0xff != 0x80 {
        f.wrapping_add(else_value)
    } else if f & 0x100 != 0 || rest {
        f.wrapping_add(0x80)
    } else {
        f
    }
}

/// `_fpadd_parts_d` (None = `__thenan_df`).
fn sum_value(a: Real, b: Real) -> Option<Real> {
    if a.class < 2 {
        return Some(a);
    }
    if b.class < 2 {
        return Some(b);
    }
    if a.class == INFINITE_DP {
        return if b.class == INFINITE_DP && a.sign != b.sign { None } else { Some(a) };
    }
    if b.class == INFINITE_DP {
        return Some(b);
    }
    if b.class == ZERO_DP {
        return Some(if a.class == ZERO_DP { Real { sign: a.sign & b.sign, ..a } } else { a });
    }
    if a.class == ZERO_DP {
        return Some(b);
    }
    // Aligns the smaller fraction; the lost bits stay stuck to the last one.
    let shift_value = |f: u64, d: u32| if d == 0 { f } else if d < 64 { f >> d | (f << (64 - d) != 0) as u64 } else { 0 };
    let gap = a.exponent.abs_diff(b.exponent);
    let mut r = Real { exponent: a.exponent.max(b.exponent), ..a };
    let (fa, fb) = if a.exponent < b.exponent { (shift_value(a.fraction, gap), b.fraction) } else { (a.fraction, shift_value(b.fraction, gap)) };
    if a.sign == b.sign {
        r.fraction = fa + fb;
    } else {
        let d = if a.sign != 0 { fb.wrapping_sub(fa) } else { fa.wrapping_sub(fb) } as i64;
        r.sign = (d < 0) as u32;
        r.fraction = d.unsigned_abs();
        while r.fraction != 0 && r.fraction < UN {
            r.exponent -= 1;
            r.fraction <<= 1;
        }
    }
    if r.fraction > u64::MAX >> 3 {
        r.fraction = r.fraction >> 1 | r.fraction & 1;
        r.exponent += 1;
    }
    Some(r)
}

/// `dpmul` between unpacked numbers.
fn product(a: Real, b: Real) -> Option<Real> {
    let sign = (a.sign != b.sign) as u32;
    if a.class < 2 {
        return Some(Real { sign, ..a });
    }
    if b.class < 2 {
        return Some(Real { sign, ..b });
    }
    if a.class == INFINITE_DP || b.class == INFINITE_DP {
        if a.class == ZERO_DP || b.class == ZERO_DP {
            return None;
        }
        return Some(Real { sign, ..if a.class == INFINITE_DP { a } else { b } });
    }
    if a.class == ZERO_DP || b.class == ZERO_DP {
        return Some(Real { sign, ..if a.class == ZERO_DP { a } else { b } });
    }
    // Product between 2^120 and 2^122: the high part goes up by 2 to 4 places to recover its leading 1.
    let p = a.fraction as u128 * b.fraction as u128;
    let ranks_value = ((p >> 64) as u64).leading_zeros() - 3;
    let p = p << ranks_value;
    let fraction = rounded((p >> 64) as u64, p as u64 != 0, 0);
    Some(Real { class: DP_COUNT, sign, exponent: a.exponent + b.exponent + 4 - ranks_value as i32, fraction })
}

/// `dpdiv` between unpacked numbers.
fn quotient(a: Real, b: Real) -> Option<Real> {
    if a.class < 2 {
        return Some(a);
    }
    if b.class < 2 {
        return Some(b);
    }
    let sign = a.sign ^ b.sign;
    if a.class == INFINITE_DP || a.class == ZERO_DP {
        return if a.class == b.class { None } else { Some(Real { sign, ..a }) };
    }
    if b.class == INFINITE_DP {
        return Some(Real { class: ZERO_DP, sign, exponent: 0, fraction: 0 });
    }
    if b.class == ZERO_DP {
        return Some(Real { class: INFINITE_DP, sign, ..a });
    }
    let mut exponent = a.exponent - b.exponent;
    let mut n = a.fraction;
    if n < b.fraction {
        exponent -= 1;
        n <<= 1;
    }
    // 61 bits of quotient; the remainder only counts as zero or non-zero.
    let n = (n as u128) << 60;
    let (q, rest) = ((n / b.fraction as u128) as u64, n % b.fraction as u128);
    Some(Real { class: DP_COUNT, sign, exponent, fraction: rounded(q, rest != 0, 0) })
}

/// The host result when it is the library's own: operands and result normalized (the smallest
/// normalized value is excluded; the host may reach it by rounding a result that the library truncates).
#[inline(always)]
fn ordinary(a: u64, b: u64, r: f64) -> Option<u64> {
    let normal = |x: u64| (x >> 52 & 0x7ff).wrapping_sub(1) < 0x7fe;
    let r = r.to_bits();
    (normal(a) && normal(b) && normal(r) && r << 1 != 1 << 53).then_some(r)
}

#[inline(always)]
fn operation(c: &mut Ctx, a: u64, b: u64, host_value: f64, exact: fn(Real, Real) -> Option<Real>) {
    let r = ordinary(a, b, host_value).unwrap_or_else(|| {
        pack_value(exact(unpack_value(a), unpack_value(b)).unwrap_or_else(|| Real {
            class: c.lw(GAME_NAN),
            sign: c.lw(GAME_NAN + 4),
            exponent: c.lw(GAME_NAN + 8) as i32,
            fraction: c.rd(GAME_NAN + 16),
        }))
    });
    c.set64(V0, r);
    return_value(c)
}

/// `dpadd` : v0 = a0 + a1.
pub fn double_sum(c: &mut Ctx) {
    let (a, b) = (c.u64(A0), c.u64(A1));
    operation(c, a, b, f64::from_bits(a) + f64::from_bits(b), sum_value)
}

/// `dpsub`: v0 = a0 - a1 (sum with the sign of a1 flipped, even for a NaN).
pub fn double_difference(c: &mut Ctx) {
    let (a, b) = (c.u64(A0), c.u64(A1) ^ 1 << 63);
    operation(c, a, b, f64::from_bits(a) + f64::from_bits(b), sum_value)
}

/// `dpmul` : v0 = a0 * a1.
pub fn double_product(c: &mut Ctx) {
    let (a, b) = (c.u64(A0), c.u64(A1));
    operation(c, a, b, f64::from_bits(a) * f64::from_bits(b), product)
}

/// `dpdiv` : v0 = a0 / a1.
pub fn double_quotient(c: &mut Ctx) {
    let (a, b) = (c.u64(A0), c.u64(A1));
    operation(c, a, b, f64::from_bits(a) / f64::from_bits(b), quotient)
}

/// Result of `dpcmp`: -1, 0 or 1 (1 also as soon as a NaN is involved); a denormalized value counts as zero.
fn compare_doubles(a: u64, b: u64) -> i32 {
    let value = |x: u64| if x >> 52 & 0x7ff == 0 { 0.0 } else { f64::from_bits(x) };
    value(a).partial_cmp(&value(b)).map_or(1, |o| o as i32)
}

/// `dpcmp(a0, a1)`.
pub fn double_compare(c: &mut Ctx) {
    let r = compare_doubles(c.u64(A0), c.u64(A1));
    return_value_value(c, r as u32)
}

/// `litodp`: 32-bit integer to double (always exact).
pub fn double_from_integer(c: &mut Ctx) {
    let r = (c.i32(A0) as f64).to_bits();
    c.set64(V0, r);
    return_value(c)
}

/// `dptoli`: double to 32-bit integer, truncated and bounded; NaN gives 0, as `as` does in Rust.
pub fn double_to_integer(c: &mut Ctx) {
    let r = f64::from_bits(c.u64(A0)) as i32;
    return_value_value(c, r as u32)
}

/// Body of `dptofp`: double to the bits of a 32-bit float.
fn reduce(bits: u64) -> u32 {
    let r = unpack_value(bits);
    let f = (r.fraction >> 30) as u32 | (r.fraction & 0x3fff_ffff != 0) as u32;
    let (exponent, fraction) = match r.class {
        0 | 1 => (255, f | 0x0010_0000),
        ZERO_DP => (0, 0),
        DP_COUNT if r.exponent < -126 => {
            let d = -126 - r.exponent;
            (0, if d < 26 { f >> d >> 7 } else { 0 })
        }
        DP_COUNT if r.exponent < 128 => {
            let f = match f & 0xff {
                0x40 => f,
                0xc0 => f + 0x40,
                _ => f + 0x3f,
            };
            let e = (r.exponent + 127) as u32;
            if f >> 31 != 0 { (e + 1, f >> 8) } else { (e, f >> 7) }
        }
        _ => (255, 0),
    };
    r.sign << 31 | (exponent & 0xff) << 23 | fraction & 0x007f_ffff
}

/// `dptofp`: f0 = a0 in 32 bits. The original leaves its last mask in v0.
pub fn double_to_float(c: &mut Ctx) {
    let r = reduce(c.u64(A0));
    c.set_fbits(0, r);
    return_value_value(c, 0x7fff_ffff)
}

/// Body of `fptodp`: 32-bit float to double, exact. Exponent 255: infinity or NaN for the library.
fn widen(bits: u32) -> u64 {
    let sign = (bits as u64 >> 31) << 63;
    let mantissa = (bits & 0x007f_ffff) as u64;
    match bits >> 23 & 0xff {
        0 => sign,
        255 if mantissa == 0 => sign | 0x7ff << 52,
        255 => sign | 0x7ff << 52 | 1 << 51 | mantissa << 30 & MANTISSA,
        e => sign | (e as u64 + 896) << 52 | mantissa << 29,
    }
}

/// `fptodp`: v0 = f12 as a double.
pub fn double_from_float(c: &mut Ctx) {
    let r = widen(c.fbits(12));
    c.set64(V0, r);
    return_value(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn random(g: &mut u64) -> u64 {
        *g ^= *g << 13;
        *g ^= *g >> 7;
        *g ^= *g << 17;
        *g
    }

    /// On ordinary numbers, the library's integer translation and the host's calculation give the same bits.
    #[test]
    fn doubles_software_as_host() {
        let mut g = 0x9e37_79b9_7f4a_7c15;
        let (mut compares, mut near) = (0, 0);
        for k in 0..400_000u64 {
            let mut x = [random(&mut g), random(&mut g)];
            if k % 2 == 0 {
                // Close exponents and short mantissas: rounding ties, cancellations.
                for v in &mut x {
                    let e = 1000 + (*v >> 20 & 63);
                    *v = *v & (1 << 63 | MANTISSA & !0u64 << (*v & 31)) | e << 52;
                }
            }
            let [a, b] = x;
            let (fa, fb) = (f64::from_bits(a), f64::from_bits(b));
            let f: [(f64, fn(Real, Real) -> Option<Real>); 3] = [(fa + fb, sum_value), (fa * fb, product), (fa / fb, quotient)];
            for (host_value, exact) in f {
                if let Some(r) = ordinary(a, b, host_value) {
                    let e = pack_value(exact(unpack_value(a), unpack_value(b)).unwrap());
                    assert_eq!(e, r, "{a:016x} {b:016x}");
                    compares += 1;
                }
            }
            let r = reduce(a);
            let host_value = (fa as f32).to_bits();
            if (host_value >> 23 & 0xff).wrapping_sub(1) < 0xfe && host_value << 1 != 1 << 24 {
                assert_eq!(r, host_value, "{a:016x}");
                near += 1;
            }
            let s = a as u32;
            if (s >> 23 & 0xff).wrapping_sub(1) < 0xfe {
                assert_eq!(widen(s), (f32::from_bits(s) as f64).to_bits());
            }
        }
        assert!(compares > 500_000 && near > 150_000, "{compares} {near}");
    }

    /// Cases where the library departs from IEEE, according to `__pack_d` / `__unpack_d`.
    #[test]
    fn doubles_software_cas_limits() {
        let un = 1f64.to_bits();
        let small = f64::MIN_POSITIVE.to_bits();
        let compute = |f: fn(Real, Real) -> Option<Real>, a: u64, b: u64| f(unpack_value(a), unpack_value(b)).map(pack_value);
        // A denormalized input is a zero.
        assert_eq!(compute(sum_value, small >> 1, 0), Some(0));
        // A denormalized result is truncated: (1 + 2^-52) * 2^-1023 loses its last bit.
        assert_eq!(compute(product, un + 3, 0.5f64.to_bits()).map(|r| r > 0), Some(true));
        assert_eq!(compute(quotient, small | 1, 2f64.to_bits()), Some(small >> 1));
        // x - x = +0, -0 + -0 = -0, 0 / 0 and inf - inf = the game's NaN.
        assert_eq!(compute(sum_value, un, un | 1 << 63), Some(0));
        assert_eq!(compute(sum_value, 1 << 63, 1 << 63), Some(1 << 63));
        assert_eq!(compute(quotient, 0, 0), None);
        assert_eq!(compute(sum_value, 0x7ff << 52, 0xfff << 52), None);
        assert_eq!(compare_doubles(un, 2f64.to_bits()), -1);
        assert_eq!(compare_doubles(small >> 1, 0), 0);
        assert_eq!(compare_doubles(f64::NAN.to_bits(), un), 1);
    }

    /// Direct version and byte-by-byte version of the decompressor, source in two chunks and overlapping output.
    #[test]
    fn decompression_direct_as_byte_per_byte() {
        let mut g = 0x1234_5678_9abc_def1;
        for trial in 0..200u32 {
            let bits = 3 + trial % 2;
            // Valid codes picked at random, then the end code.
            let mut stream_value = vec![bits as u8 - 2, 0, 0, 0, 0];
            for _ in 0..60 {
                let v = random(&mut g);
                match v % 4 {
                    0 => stream_value.extend([0x7e, (v >> 8) as u8, (v >> 16) as u8]),
                    1 => stream_value.extend([0x7f, (v >> 8) as u8 | 1, (v >> 16) as u8 & 1, (v >> 24) as u8]),
                    2 => stream_value.extend([0x80 | (v >> 8) as u8, (v >> 16) as u8]),
                    _ => {
                        let n = 1 + (v >> 8) as u8 % 125;
                        stream_value.push(n);
                        stream_value.extend((0..n).map(|_| random(&mut g) as u8));
                    }
                }
            }
            stream_value.push(0);
            let cut = 6 + random(&mut g) as usize % (stream_value.len() - 6);
            let mut c = Ctx::new();
            let (source, next_here, output) = (0x10_0000usize, 0x20_0000usize, 0x30_0000u32);
            c.ram[source..source + cut].copy_from_slice(&stream_value[..cut]);
            c.ram[next_here..next_here + stream_value.len() - cut].copy_from_slice(&stream_value[cut..]);
            c.steps_left = 1_000_000;
            let depart = Lz {
                source: source as u32 + 5,
                output,
                start_data: output,
                end_value: (source + cut) as u32,
                next_here: next_here as u32,
                change: false,
            };
            let (mut a, mut b) = (depart, depart);
            let mut ram = c.ram[..0x40_0000].to_vec();
            assert!(a.fast(&mut ram, bits));
            assert!(b.slow(&mut c, bits, 0x0025_5cf8));
            assert_eq!((a.source, a.output, a.change), (b.source, b.output, b.change));
            assert!(ram == c.ram[..0x40_0000], "trial {trial}");
        }
    }
}
