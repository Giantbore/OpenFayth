//! Kernel menu: names of the items and abilities of each slot record, and its bytes (KernelSlotRecord, 0x1d8 bytes each).
use crate::prelude::*;

mod slot {
    pub const SIZE: u32 = 0x1d8;
    pub const ITEM_IDS_8C: u32 = 0x8c;
    pub const ITEM_IDS_98: u32 = 0x98;
    pub const ITEM_IDS_A4: u32 = 0xa4;
    pub const BYTE_A8: u32 = 0xa8;
    pub const BYTE_A9: u32 = 0xa9;
    pub const ABILITY_ID_AA: u32 = 0xaa;
    pub const BYTE_AD: u32 = 0xad;
    pub const BYTE_B1: u32 = 0xb1;
    pub const ABILITY_IDS: u32 = 0xb2;
}

mod battle_item {
    /// Offset of `action.name.parts[0].offset` in BattleItemData (u16).
    pub const NAME_OFFSET: u32 = 0x00;
}

/// Address of g_KernelSlotRecords[i].
fn slot_record(c: &Ctx, i: i32) -> u32 {
    c.word(g_KernelSlotRecords).wrapping_add((i as u32).wrapping_mul(slot::SIZE))
}

pub fn kernel_get_item_name(c: &mut Ctx, text_id: i32) -> u32 {
    if text_id == 0 {
        return g_KernelEmptyText;
    }
    let (table, base) = with_stack(c, 4, |c, p| {
        let table: u32 = call(c, F_MsGetRomItem, &[text_id.into(), p.into()]);
        (table, c.word(p))
    });
    base.wrapping_add(c.u16(table.wrapping_add(battle_item::NAME_OFFSET)) as u32)
}

pub fn kernel_get_ability_name(c: &mut Ctx, id: i32) -> u32 {
    if id == 0 {
        return g_KernelEmptyText;
    }
    call::<u32>(c, F_TkMn2GetAbilityMes, &[id.into()])
}

pub fn kernel_get_slot_byte168(c: &mut Ctx, i: i32) -> u8 {
    c.u8(slot_record(c, i) + slot::BYTE_A8)
}

pub fn kernel_get_slot_byte169(c: &mut Ctx, i: i32) -> u8 {
    c.u8(slot_record(c, i) + slot::BYTE_A9)
}

pub fn kernel_get_slot_byte173(c: &mut Ctx, i: i32) -> u8 {
    c.u8(slot_record(c, i) + slot::BYTE_AD)
}

pub fn kernel_get_slot_byte177(c: &mut Ctx, i: i32) -> u8 {
    c.u8(slot_record(c, i) + slot::BYTE_B1)
}

pub fn kernel_slot_ability_name_aa(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_ID_AA) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_item_name_8c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_8C + 2 * 0) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_8e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_8C + 2 * 1) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_90(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_8C + 2 * 2) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_92(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_8C + 2 * 3) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_98(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_98 + 2 * 0) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_9a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_98 + 2 * 1) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_9c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_98 + 2 * 2) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_9e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_98 + 2 * 3) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_a4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_A4 + 2 * 0) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_item_name_a6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ITEM_IDS_A4 + 2 * 1) as i32;
    kernel_get_item_name(c, id)
}

pub fn kernel_slot_ability_name_b2(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 0) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_b4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 1) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_b6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 2) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_b8(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 3) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ba(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 4) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_bc(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 5) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_be(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 6) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_c0(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 7) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_c2(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 8) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_c4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 9) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_c6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 10) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_c8(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 11) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ca(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 12) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_cc(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 13) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ce(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 14) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_d0(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 15) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_d2(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 16) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_d4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 17) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_d6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 18) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_d8(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 19) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_da(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 20) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_dc(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 21) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_de(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 22) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_e0(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 23) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_e2(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 24) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_e4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 25) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_e6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 26) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_e8(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 27) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ea(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 28) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ec(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 29) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_ee(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 30) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_f0(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 31) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_f2(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 32) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_f4(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 33) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_f6(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 34) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_f8(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 35) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_fa(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 36) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_fc(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 37) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_fe(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 38) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_100(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 39) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_102(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 40) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_104(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 41) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_106(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 42) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_108(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 43) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_10a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 44) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_10c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 45) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_10e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 46) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_110(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 47) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_112(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 48) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_114(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 49) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_116(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 50) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_118(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 51) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_11a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 52) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_11c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 53) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_11e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 54) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_120(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 55) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_122(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 56) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_124(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 57) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_126(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 58) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_128(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 59) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_12a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 60) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_12c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 61) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_12e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 62) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_130(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 63) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_132(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 64) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_134(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 65) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_136(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 66) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_138(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 67) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_13a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 68) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_13c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 69) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_13e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 70) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_140(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 71) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_142(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 72) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_144(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 73) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_146(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 74) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_148(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 75) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_14a(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 76) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_14c(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 77) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_14e(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 78) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_150(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 79) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_152(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 80) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_154(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 81) as i32;
    kernel_get_ability_name(c, id)
}

pub fn kernel_slot_ability_name_156(c: &mut Ctx, i: i32) -> u32 {
    let id = c.u16(slot_record(c, i) + slot::ABILITY_IDS + 2 * 82) as i32;
    kernel_get_ability_name(c, id)
}

game! {
    F_Kernel_GetItemName => kernel_get_item_name(i32) -> u32;
    F_KernelSlotItemName_8c => kernel_slot_item_name_8c(i32) -> u32;
    F_KernelSlotItemName_8e => kernel_slot_item_name_8e(i32) -> u32;
    F_KernelSlotItemName_90 => kernel_slot_item_name_90(i32) -> u32;
    F_KernelSlotItemName_92 => kernel_slot_item_name_92(i32) -> u32;
    F_KernelSlotItemName_98 => kernel_slot_item_name_98(i32) -> u32;
    F_KernelSlotItemName_9a => kernel_slot_item_name_9a(i32) -> u32;
    F_KernelSlotItemName_9c => kernel_slot_item_name_9c(i32) -> u32;
    F_KernelSlotItemName_9e => kernel_slot_item_name_9e(i32) -> u32;
    F_KernelSlotItemName_a4 => kernel_slot_item_name_a4(i32) -> u32;
    F_KernelSlotItemName_a6 => kernel_slot_item_name_a6(i32) -> u32;
    F_KernelGetSlotByte168 => kernel_get_slot_byte168(i32) -> u8;
    F_KernelGetSlotByte169 => kernel_get_slot_byte169(i32) -> u8;
    F_Kernel_GetAbilityName => kernel_get_ability_name(i32) -> u32;
    F_KernelGetSlotByte173 => kernel_get_slot_byte173(i32) -> u8;
    F_KernelGetSlotByte177 => kernel_get_slot_byte177(i32) -> u8;
    F_KernelSlotAbilityName_aa => kernel_slot_ability_name_aa(i32) -> u32;
    F_KernelSlotAbilityName_b2 => kernel_slot_ability_name_b2(i32) -> u32;
    F_KernelSlotAbilityName_b4 => kernel_slot_ability_name_b4(i32) -> u32;
    F_KernelSlotAbilityName_b6 => kernel_slot_ability_name_b6(i32) -> u32;
    F_KernelSlotAbilityName_b8 => kernel_slot_ability_name_b8(i32) -> u32;
    F_KernelSlotAbilityName_ba => kernel_slot_ability_name_ba(i32) -> u32;
    F_KernelSlotAbilityName_bc => kernel_slot_ability_name_bc(i32) -> u32;
    F_KernelSlotAbilityName_be => kernel_slot_ability_name_be(i32) -> u32;
    F_KernelSlotAbilityName_c0 => kernel_slot_ability_name_c0(i32) -> u32;
    F_KernelSlotAbilityName_c2 => kernel_slot_ability_name_c2(i32) -> u32;
    F_KernelSlotAbilityName_c4 => kernel_slot_ability_name_c4(i32) -> u32;
    F_KernelSlotAbilityName_c6 => kernel_slot_ability_name_c6(i32) -> u32;
    F_KernelSlotAbilityName_c8 => kernel_slot_ability_name_c8(i32) -> u32;
    F_KernelSlotAbilityName_ca => kernel_slot_ability_name_ca(i32) -> u32;
    F_KernelSlotAbilityName_cc => kernel_slot_ability_name_cc(i32) -> u32;
    F_KernelSlotAbilityName_ce => kernel_slot_ability_name_ce(i32) -> u32;
    F_KernelSlotAbilityName_d0 => kernel_slot_ability_name_d0(i32) -> u32;
    F_KernelSlotAbilityName_d2 => kernel_slot_ability_name_d2(i32) -> u32;
    F_KernelSlotAbilityName_d4 => kernel_slot_ability_name_d4(i32) -> u32;
    F_KernelSlotAbilityName_d6 => kernel_slot_ability_name_d6(i32) -> u32;
    F_KernelSlotAbilityName_d8 => kernel_slot_ability_name_d8(i32) -> u32;
    F_KernelSlotAbilityName_da => kernel_slot_ability_name_da(i32) -> u32;
    F_KernelSlotAbilityName_dc => kernel_slot_ability_name_dc(i32) -> u32;
    F_KernelSlotAbilityName_de => kernel_slot_ability_name_de(i32) -> u32;
    F_KernelSlotAbilityName_e0 => kernel_slot_ability_name_e0(i32) -> u32;
    F_KernelSlotAbilityName_e2 => kernel_slot_ability_name_e2(i32) -> u32;
    F_KernelSlotAbilityName_e4 => kernel_slot_ability_name_e4(i32) -> u32;
    F_KernelSlotAbilityName_e6 => kernel_slot_ability_name_e6(i32) -> u32;
    F_KernelSlotAbilityName_e8 => kernel_slot_ability_name_e8(i32) -> u32;
    F_KernelSlotAbilityName_ea => kernel_slot_ability_name_ea(i32) -> u32;
    F_KernelSlotAbilityName_ec => kernel_slot_ability_name_ec(i32) -> u32;
    F_KernelSlotAbilityName_ee => kernel_slot_ability_name_ee(i32) -> u32;
    F_KernelSlotAbilityName_f0 => kernel_slot_ability_name_f0(i32) -> u32;
    F_KernelSlotAbilityName_f2 => kernel_slot_ability_name_f2(i32) -> u32;
    F_KernelSlotAbilityName_f4 => kernel_slot_ability_name_f4(i32) -> u32;
    F_KernelSlotAbilityName_f6 => kernel_slot_ability_name_f6(i32) -> u32;
    F_KernelSlotAbilityName_f8 => kernel_slot_ability_name_f8(i32) -> u32;
    F_KernelSlotAbilityName_fa => kernel_slot_ability_name_fa(i32) -> u32;
    F_KernelSlotAbilityName_fc => kernel_slot_ability_name_fc(i32) -> u32;
    F_KernelSlotAbilityName_fe => kernel_slot_ability_name_fe(i32) -> u32;
    F_KernelSlotAbilityName_100 => kernel_slot_ability_name_100(i32) -> u32;
    F_KernelSlotAbilityName_102 => kernel_slot_ability_name_102(i32) -> u32;
    F_KernelSlotAbilityName_104 => kernel_slot_ability_name_104(i32) -> u32;
    F_KernelSlotAbilityName_106 => kernel_slot_ability_name_106(i32) -> u32;
    F_KernelSlotAbilityName_108 => kernel_slot_ability_name_108(i32) -> u32;
    F_KernelSlotAbilityName_10a => kernel_slot_ability_name_10a(i32) -> u32;
    F_KernelSlotAbilityName_10c => kernel_slot_ability_name_10c(i32) -> u32;
    F_KernelSlotAbilityName_10e => kernel_slot_ability_name_10e(i32) -> u32;
    F_KernelSlotAbilityName_110 => kernel_slot_ability_name_110(i32) -> u32;
    F_KernelSlotAbilityName_112 => kernel_slot_ability_name_112(i32) -> u32;
    F_KernelSlotAbilityName_114 => kernel_slot_ability_name_114(i32) -> u32;
    F_KernelSlotAbilityName_116 => kernel_slot_ability_name_116(i32) -> u32;
    F_KernelSlotAbilityName_118 => kernel_slot_ability_name_118(i32) -> u32;
    F_KernelSlotAbilityName_11a => kernel_slot_ability_name_11a(i32) -> u32;
    F_KernelSlotAbilityName_11c => kernel_slot_ability_name_11c(i32) -> u32;
    F_KernelSlotAbilityName_11e => kernel_slot_ability_name_11e(i32) -> u32;
    F_KernelSlotAbilityName_120 => kernel_slot_ability_name_120(i32) -> u32;
    F_KernelSlotAbilityName_122 => kernel_slot_ability_name_122(i32) -> u32;
    F_KernelSlotAbilityName_124 => kernel_slot_ability_name_124(i32) -> u32;
    F_KernelSlotAbilityName_126 => kernel_slot_ability_name_126(i32) -> u32;
    F_KernelSlotAbilityName_128 => kernel_slot_ability_name_128(i32) -> u32;
    F_KernelSlotAbilityName_12a => kernel_slot_ability_name_12a(i32) -> u32;
    F_KernelSlotAbilityName_12c => kernel_slot_ability_name_12c(i32) -> u32;
    F_KernelSlotAbilityName_12e => kernel_slot_ability_name_12e(i32) -> u32;
    F_KernelSlotAbilityName_130 => kernel_slot_ability_name_130(i32) -> u32;
    F_KernelSlotAbilityName_132 => kernel_slot_ability_name_132(i32) -> u32;
    F_KernelSlotAbilityName_134 => kernel_slot_ability_name_134(i32) -> u32;
    F_KernelSlotAbilityName_136 => kernel_slot_ability_name_136(i32) -> u32;
    F_KernelSlotAbilityName_138 => kernel_slot_ability_name_138(i32) -> u32;
    F_KernelSlotAbilityName_13a => kernel_slot_ability_name_13a(i32) -> u32;
    F_KernelSlotAbilityName_13c => kernel_slot_ability_name_13c(i32) -> u32;
    F_KernelSlotAbilityName_13e => kernel_slot_ability_name_13e(i32) -> u32;
    F_KernelSlotAbilityName_140 => kernel_slot_ability_name_140(i32) -> u32;
    F_KernelSlotAbilityName_142 => kernel_slot_ability_name_142(i32) -> u32;
    F_KernelSlotAbilityName_144 => kernel_slot_ability_name_144(i32) -> u32;
    F_KernelSlotAbilityName_146 => kernel_slot_ability_name_146(i32) -> u32;
    F_KernelSlotAbilityName_148 => kernel_slot_ability_name_148(i32) -> u32;
    F_KernelSlotAbilityName_14a => kernel_slot_ability_name_14a(i32) -> u32;
    F_KernelSlotAbilityName_14c => kernel_slot_ability_name_14c(i32) -> u32;
    F_KernelSlotAbilityName_14e => kernel_slot_ability_name_14e(i32) -> u32;
    F_KernelSlotAbilityName_150 => kernel_slot_ability_name_150(i32) -> u32;
    F_KernelSlotAbilityName_152 => kernel_slot_ability_name_152(i32) -> u32;
    F_KernelSlotAbilityName_154 => kernel_slot_ability_name_154(i32) -> u32;
    F_KernelSlotAbilityName_156 => kernel_slot_ability_name_156(i32) -> u32;
}
