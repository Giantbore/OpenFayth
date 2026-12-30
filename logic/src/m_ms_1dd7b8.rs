//! Key items and weapon names: the kernel tables read from the disc, the key item flags of the save, and the name of each piece of equipment.
use crate::prelude::*;

mod save_equipment {
    pub const FLAGS: u32 = 0x3;
    pub const KIND: u32 = 0x5;
    pub const SLOTS: u32 = 0xb;
    pub const ABILITIES: u32 = 0xe;
}

mod key_item_data {
    pub const NAME_PARTS: u32 = 0x0;
}

mod weapon_name_entry {
    pub const PRIMARY: u32 = 0x0;
    pub const ALTERNATE: u32 = 0x1c;
    pub const NAME_ID: u32 = 0x38;
}

mod text_offset {
    pub const OFFSET: u32 = 0x0;
    pub const SIZE: u32 = 0x4;
}

mod save_data {
    pub const KEY_ITEMS: u32 = 0x448c;
}

mod sys_vt {
    pub const READ_FILE: u32 = 0x0;
}

pub fn ms_important_init(c: &mut Ctx) {
    c.set_int(g_KernelImportantSize, 0);
    c.set_word(g_KernelImportant, 0);
}

pub fn ms_important_read(c: &mut Ctx) -> i32 {
    let size = call::<i32>(c, F_MsGetFileSize, &[0xDi32.into(), 7i32.into(), 0x18i32.into()]);
    c.set_int(g_KernelImportantSize, size);
    if c.word(g_KernelImportant) == 0 {
        call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
        let size2 = c.int(g_KernelImportantSize);
        let p = call::<u32>(
            c,
            F_user_malloc,
            &[size2.into(), 5i32.into(), g_MsImportantTextMemLabel.into(), (-1i32).into()],
        );
        c.set_word(g_KernelImportant, p);
        let size3 = c.int(g_KernelImportantSize);
        call::<()>(c, F_MsMemCheckRegist, &[p.into(), size3.into()]);
    }
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read = c.word(cd + sys_vt::READ_FILE);
    let buf = c.word(g_KernelImportant);
    call::<()>(c, read, &[0x18i32.into(), buf.into(), 0u32.into(), 0u32.into()]);
    0
}

pub fn ms_important_ptr(c: &mut Ctx, a: i32, pos: u32) -> u32 {
    let table = c.word(g_KernelImportant);
    call::<u32>(c, F_MsGetExcelData, &[(a & 0xFFF).into(), table.into(), pos.into()])
}

pub fn ms_important_name(c: &mut Ctx, a: i32) -> u32 {
    with_stack(c, 4, |c, pos| {
        let table = c.word(g_KernelImportant);
        let t = call::<u32>(c, F_MsGetExcelData, &[(a & 0xFFF).into(), table.into(), pos.into()]);
        let k = call::<i32>(c, F_MsGetSaveConfigHiragana, &[]);
        let off = c.u16(t + key_item_data::NAME_PARTS + (k as u32).wrapping_mul(text_offset::SIZE) + text_offset::OFFSET);
        let base = c.word(pos);
        base.wrapping_add(off as u32)
    })
}

pub fn ms_important_get(c: &mut Ctx, i: i32) -> i32 {
    let i = i & 0xFFF;
    if i < 0x80 {
        let w = i / 16;
        let m = 1 << (i & 0xF);
        if (c.u16(g_SaveData + save_data::KEY_ITEMS + (w as u32) * 2) as i32 & m) != 0 {
            return 1;
        }
    }
    0
}

pub fn ms_important_set(c: &mut Ctx, i: i32) {
    let i = i & 0xFFF;
    if i < 0x80 {
        let a = g_SaveData + save_data::KEY_ITEMS + ((i / 16) as u32) * 2;
        let v = (c.u16(a) as i32) | (1 << (i & 0xF));
        c.set_u16(a, v as u16);
    }
}

pub fn ms_important_reset(c: &mut Ctx, i: i32) {
    let i = i & 0xFFF;
    if i < 0x80 {
        let a = g_SaveData + save_data::KEY_ITEMS + ((i / 16) as u32) * 2;
        let v = (c.u16(a) as i32) & !(1 << (i & 0xF));
        c.set_u16(a, v as u16);
    }
}

pub fn ms_important_free(c: &mut Ctx) -> i32 {
    let p = c.word(g_KernelImportant);
    if p != 0 {
        call::<()>(c, F_user_free, &[p.into(), 5i32.into()]);
        c.set_word(g_KernelImportant, 0);
    }
    0
}

pub fn ms_weapon_name_init(c: &mut Ctx) {
    c.set_int(g_WeaponNameTableSize, 0);
    c.set_word(g_WeaponNameTable, 0);
}

pub fn ms_weapon_name_read(c: &mut Ctx) {
    let size = call::<i32>(c, F_MsGetFileSize, &[0xDi32.into(), 7i32.into(), 0x1Bi32.into()]);
    c.set_int(g_WeaponNameTableSize, size);
    if c.word(g_WeaponNameTable) == 0 {
        call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
        let size2 = c.int(g_WeaponNameTableSize);
        let value0 = call::<u32>(
            c,
            F_user_malloc,
            &[size2.into(), 5i32.into(), g_MsWeaponNameMemLabel.into(), (-1i32).into()],
        );
        c.set_word(g_WeaponNameTable, value0);
        let size3 = c.int(g_WeaponNameTableSize);
        call::<()>(c, F_MsMemCheckRegist, &[value0.into(), size3.into()]);
    }
    let cd = call::<u32>(c, F_GetCD, &[]);
    let read = c.word(cd + sys_vt::READ_FILE);
    let buf = c.word(g_WeaponNameTable);
    call::<()>(c, read, &[0x1Bi32.into(), buf.into(), 0u32.into(), 0u32.into()]);
}

pub fn ms_weapon_name_free(c: &mut Ctx) {
    let p = c.word(g_WeaponNameTable);
    if p != 0 {
        call::<()>(c, F_user_free, &[p.into(), 5i32.into()]);
        c.set_word(g_WeaponNameTable, 0);
    }
}

pub fn ms_gear_has_ability(c: &mut Ctx, r: u32, key: u16) -> i32 {
    for i in 0..4u32 {
        if c.u16(r + save_equipment::ABILITIES + i * 2) == key {
            return 1;
        }
    }
    0
}

pub fn ms_weapon_name_num(c: &mut Ctx, r: u32) -> i32 {
    if c.u8(r + save_equipment::KIND) == 0 {
        return ms_weapon_name_num_weapon(c, r);
    }
    call::<i32>(c, F_MsWeaponNameNum_Armor, &[r.into()])
}

pub fn ms_weapon_name(c: &mut Ctx, index: i32, owner: i32, alt: i32, name_id: u32) -> u32 {
    let slot = owner as u8 as u32;
    with_stack(c, 4, |c, pos| {
        let table = c.word(g_WeaponNameTable);
        let entry = call::<u32>(c, F_MsGetExcelData, &[(index & 0xFFF).into(), table.into(), pos.into()]);
        if name_id != 0 {
            let id = c.u16(entry + weapon_name_entry::NAME_ID + slot * 2);
            c.set_u16(name_id, id);
        }
        let base = c.word(pos);
        if alt != 0 {
            let off = c.u16(entry + weapon_name_entry::ALTERNATE + slot * 4 + text_offset::OFFSET);
            base.wrapping_add(off as u32)
        } else {
            let off = c.u16(entry + weapon_name_entry::PRIMARY + slot * 4 + text_offset::OFFSET);
            base.wrapping_add(off as u32)
        }
    })
}

pub fn ms_weapon_name_num_weapon(c: &mut Ctx, r: u32) -> i32 {
    let mut atk = ms_gear_has_ability(c, r, 0x8062);
    atk += ms_gear_has_ability(c, r, 0x8063);
    atk += ms_gear_has_ability(c, r, 0x8064);
    atk += ms_gear_has_ability(c, r, 0x8065);
    let mut mag = ms_gear_has_ability(c, r, 0x8066);
    mag += ms_gear_has_ability(c, r, 0x8067);
    mag += ms_gear_has_ability(c, r, 0x8068);
    mag += ms_gear_has_ability(c, r, 0x8069);
    let mut elem = ms_gear_has_ability(c, r, 0x801E);
    elem += ms_gear_has_ability(c, r, 0x8022);
    elem += ms_gear_has_ability(c, r, 0x8026);
    elem += ms_gear_has_ability(c, r, 0x802A);
    let mut stat = ms_gear_has_ability(c, r, 0x802E);
    stat += ms_gear_has_ability(c, r, 0x8036);
    stat += ms_gear_has_ability(c, r, 0x803A);
    stat += ms_gear_has_ability(c, r, 0x803E);
    stat += ms_gear_has_ability(c, r, 0x8042);
    stat += ms_gear_has_ability(c, r, 0x8046);
    stat += ms_gear_has_ability(c, r, 0x804A);

    let flags = c.u8(r + save_equipment::FLAGS);
    if ((flags >> 2) & 1) != 0 {
        return 0x5000;
    }
    if ((flags >> 3) & 1) != 0 {
        return 0x5001;
    }
    if ms_gear_has_ability(c, r, 0x807A) != 0 {
        return 0x5002;
    }
    if elem >= 4 {
        return 0x5003;
    }
    if ms_gear_has_ability(c, r, 0x8019) != 0 {
        return 0x5004;
    }
    if ms_gear_has_ability(c, r, 0x800F) != 0 && ms_gear_has_ability(c, r, 0x8013) != 0 && ms_gear_has_ability(c, r, 0x8011) != 0 {
        return 0x5005;
    }
    if ms_gear_has_ability(c, r, 0x800F) != 0 && ms_gear_has_ability(c, r, 0x8011) != 0 {
        return 0x5006;
    }
    if ms_gear_has_ability(c, r, 0x800E) != 0 && ms_gear_has_ability(c, r, 0x8012) != 0 {
        return 0x5007;
    }
    if ms_gear_has_ability(c, r, 0x800F) != 0 {
        return 0x5008;
    }
    if ms_gear_has_ability(c, r, 0x800E) != 0 {
        return 0x5009;
    }
    if ms_gear_has_ability(c, r, 0x8013) != 0 {
        return 0x500A;
    }
    if ms_gear_has_ability(c, r, 0x8012) != 0 {
        return 0x500B;
    }
    if ms_gear_has_ability(c, r, 0x8011) != 0 {
        return 0x500C;
    }
    if ms_gear_has_ability(c, r, 0x8010) != 0 {
        return 0x500D;
    }
    if ms_gear_has_ability(c, r, 0x800D) != 0 {
        return 0x500F;
    }
    if stat >= 4 {
        return 0x5010;
    }
    if atk >= 4 {
        return 0x5013;
    }
    if mag >= 4 {
        return 0x5014;
    }
    if mag >= 3 && ms_gear_has_ability(c, r, 0x8006) != 0 {
        return 0x5015;
    }
    if ms_gear_has_ability(c, r, 0x800C) != 0 {
        return 0x5016;
    }
    if ms_gear_has_ability(c, r, 0x801A) != 0 {
        return 0x5017;
    }
    if elem >= 3 {
        return 0x5018;
    }
    if stat >= 3 {
        return 0x5019;
    }
    if (ms_gear_has_ability(c, r, 0x8003) != 0 || ms_gear_has_ability(c, r, 0x8004) != 0) && ms_gear_has_ability(c, r, 0x8005) != 0 {
        return 0x501A;
    }
    if ms_gear_has_ability(c, r, 0x8003) != 0 || ms_gear_has_ability(c, r, 0x8004) != 0 {
        return 0x501B;
    }
    if ms_gear_has_ability(c, r, 0x8005) != 0 {
        return 0x5020;
    }
    if ms_gear_has_ability(c, r, 0x8006) != 0 {
        return 0x5021;
    }
    if ms_gear_has_ability(c, r, 0x8007) != 0 {
        return 0x5022;
    }
    if ms_gear_has_ability(c, r, 0x8001) != 0 {
        return 0x5023;
    }
    if ms_gear_has_ability(c, r, 0x8002) != 0 {
        return 0x5024;
    }
    if ms_gear_has_ability(c, r, 0x802E) != 0 {
        return 0x5025;
    }
    if ms_gear_has_ability(c, r, 0x804A) != 0 {
        return 0x5026;
    }
    if ms_gear_has_ability(c, r, 0x8036) != 0 {
        return 0x5027;
    }
    if ms_gear_has_ability(c, r, 0x803A) != 0 {
        return 0x5028;
    }
    if ms_gear_has_ability(c, r, 0x803E) != 0 {
        return 0x5029;
    }
    if ms_gear_has_ability(c, r, 0x8042) != 0 {
        return 0x502A;
    }
    if ms_gear_has_ability(c, r, 0x8046) != 0 {
        return 0x502B;
    }
    if atk >= 3 {
        return 0x502C;
    }
    if mag >= 3 {
        return 0x502D;
    }
    if elem >= 2 {
        return 0x502E;
    }
    stat = 0;
    if ms_gear_has_ability(c, r, 0x802E) != 0 || ms_gear_has_ability(c, r, 0x802F) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x8036) != 0 || ms_gear_has_ability(c, r, 0x8037) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x803A) != 0 || ms_gear_has_ability(c, r, 0x803B) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x803E) != 0 || ms_gear_has_ability(c, r, 0x803F) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x8042) != 0 || ms_gear_has_ability(c, r, 0x8043) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x8046) != 0 || ms_gear_has_ability(c, r, 0x8047) != 0 {
        stat += 1;
    }
    if ms_gear_has_ability(c, r, 0x804A) != 0 || ms_gear_has_ability(c, r, 0x804B) != 0 {
        stat += 1;
    }
    if stat >= 2 {
        return 0x502F;
    }
    if ms_gear_has_ability(c, r, 0x802F) != 0 {
        return 0x5030;
    }
    if ms_gear_has_ability(c, r, 0x804B) != 0 {
        return 0x5031;
    }
    if ms_gear_has_ability(c, r, 0x8037) != 0 {
        return 0x5032;
    }
    if ms_gear_has_ability(c, r, 0x803B) != 0 {
        return 0x5033;
    }
    if ms_gear_has_ability(c, r, 0x803F) != 0 {
        return 0x5034;
    }
    if ms_gear_has_ability(c, r, 0x8043) != 0 {
        return 0x5035;
    }
    if ms_gear_has_ability(c, r, 0x8047) != 0 {
        return 0x5036;
    }
    if ms_gear_has_ability(c, r, 0x8000) != 0 {
        return 0x5037;
    }
    if ms_gear_has_ability(c, r, 0x801E) != 0 {
        return 0x5038;
    }
    if ms_gear_has_ability(c, r, 0x8022) != 0 {
        return 0x5039;
    }
    if ms_gear_has_ability(c, r, 0x8026) != 0 {
        return 0x503A;
    }
    if ms_gear_has_ability(c, r, 0x802A) != 0 {
        return 0x503B;
    }
    if ms_gear_has_ability(c, r, 0x807C) != 0 {
        return 0x501C;
    }
    if ms_gear_has_ability(c, r, 0x807D) != 0 {
        return 0x501D;
    }
    if ms_gear_has_ability(c, r, 0x807E) != 0 {
        return 0x501E;
    }
    if ms_gear_has_ability(c, r, 0x807F) != 0 {
        return 0x501F;
    }
    let slots = c.u8(r + save_equipment::SLOTS);
    if slots >= 4 {
        return 0x503C;
    }
    if mag > 0 && atk > 0 {
        return 0x503D;
    }
    if slots >= 2 {
        return 0x503E;
    }
    if ms_gear_has_ability(c, r, 0x8068) != 0 || ms_gear_has_ability(c, r, 0x8069) != 0 {
        return 0x503F;
    }
    if ms_gear_has_ability(c, r, 0x8064) != 0 || ms_gear_has_ability(c, r, 0x8065) != 0 {
        return 0x5040;
    }
    if ms_gear_has_ability(c, r, 0x8067) != 0 {
        return 0x5041;
    }
    if ms_gear_has_ability(c, r, 0x8066) != 0 {
        return 0x5042;
    }
    if ms_gear_has_ability(c, r, 0x8063) != 0 {
        return 0x5043;
    }
    if ms_gear_has_ability(c, r, 0x8062) != 0 {
        return 0x5044;
    }
    if ms_gear_has_ability(c, r, 0x800B) != 0 {
        return 0x5045;
    }
    0x5046
}

game! {
    F_MsImportantInit => ms_important_init();
    F_MsImportantRead => ms_important_read() -> i32;
    F_MsImportantPtr => ms_important_ptr(i32, u32) -> u32;
    F_MsImportantName => ms_important_name(i32) -> u32;
    F_MsImportantGet => ms_important_get(i32) -> i32;
    F_MsImportantSet => ms_important_set(i32);
    F_MsImportantReset => ms_important_reset(i32);
    F_MsImportantFree => ms_important_free() -> i32;
    F_MsWeaponNameInit => ms_weapon_name_init();
    F_MsWeaponNameRead => ms_weapon_name_read();
    F_MsWeaponNameFree => ms_weapon_name_free();
    F_MsGearHasAbility => ms_gear_has_ability(u32, u16) -> i32;
    F_MsWeaponNameNum => ms_weapon_name_num(u32) -> i32;
    F_MsWeaponName => ms_weapon_name(i32, i32, i32, u32) -> u32;
    F_MsWeaponNameNum_Weapon => ms_weapon_name_num_weapon(u32) -> i32;
}
