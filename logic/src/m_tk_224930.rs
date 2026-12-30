//! Menu list building, font shade state, cursor easing and the menu draw packets (GS command tags) of the Tk menu.
use crate::prelude::*;

/// The menu list rows (MenuListRow, 4 bytes each: id u16, b2, b3).
const SYS_TBL: u32 = 0x01D5_7300;
/// Second table of u16 entries, cleared with the rows by TkMn2BuildItemList.
const SYS_TBL_U16: u32 = 0x01D5_6F00;

fn pack(x: i32, y: i32) -> u64 {
    (x as i64 as u64) | ((y as i64 as u64) << 16)
}

fn u16_at(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(2))
}

fn shade_addr(base: u32, i: i32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(4))
}

fn shades(c: &Ctx) -> (i32, i32, i32, i32) {
    (c.int(g_TkMn2FontShade0), c.int(g_TkMn2FontShade1), c.int(g_TkMn2FontShade2), c.int(g_TkMn2FontShade3))
}

/// Closes the command tag at `p` for the packets up to `end`.
fn close_tag(c: &mut Ctx, p: u32, end: u32) {
    let n = end.wrapping_sub(p).wrapping_add(15) >> 4;
    c.set_u8(p + 3, 0x10);
    c.set_u8(p + 2, 0);
    c.set_u16(p, n.wrapping_sub(1) as u16);
    c.set_int(p + 4, 0);
    c.set_int(p + 8, 0);
    c.set_word(p + 12, 0x5000_0000 | n.wrapping_sub(1));
}

/// Closes the tag at `p` with the packet count `n` already computed.
fn tag_raw(c: &mut Ctx, p: u32, n: u32) {
    c.set_u8(p + 3, 0x10);
    c.set_u8(p + 2, 0);
    c.set_u16(p, n as u16);
    c.set_int(p + 4, 0);
    c.set_int(p + 8, 0);
    c.set_word(p + 12, n | 0x5000_0000);
}

/// Packet count from `p` to `q`, minus one, as the rectangle and line writers compute it.
fn count_minus_one(p: u32, q: u32) -> u32 {
    q.wrapping_sub(p).wrapping_add(15) / 16 - 1
}

/// Writes one weapon row: hidden weapons show `hidden_id`, the others their id and state.
fn weapon_row(c: &mut Ctx, p: u32, id: u16, w: u32, hidden_id: u16) {
    if c.u8(w + 2) == 0 || (c.u8(w + 3) >> 1) & 1 != 0 {
        c.set_u16(p, hidden_id);
        c.set_u8(p + 3, 0);
        c.set_u8(p + 2, 0);
    } else {
        c.set_u16(p, id);
        if (c.u8(w + 3) >> 2) & 1 != 0 || (c.u8(w + 3) >> 3) & 1 != 0 || c.u8(w + 3) & 1 != 0 {
            c.set_u8(p + 3, 0);
        } else if c.u8(w + 6) != 0xFF {
            c.set_u8(p + 3, 0);
        } else {
            c.set_u8(p + 3, 1);
        }
        c.set_u8(p + 2, 1);
    }
}

pub fn tk_mn2_get_draw_end_max(c: &mut Ctx) -> u32 {
    c.word(g_TkMn2DrawEndMax)
}

pub fn tk_mn2_get_draw_used_max(c: &mut Ctx) -> u32 {
    c.word(g_TkMn2DrawUsedMax)
}

pub fn menu_row_slide_offset(_c: &mut Ctx, a0: i32, a1: i32) -> i32 {
    (a0.wrapping_shl(1).wrapping_mul(a1.wrapping_add(2))) / 4
}

pub fn menu_scale32(_c: &mut Ctx, a0: i32, a1: i32) -> i32 {
    a0.wrapping_add(a0.wrapping_mul(a1) / 32)
}

pub fn tk_mn2_get_list_max(c: &mut Ctx) -> i32 {
    c.int(g_TkMn2ListMax)
}

pub fn tk_mn2_get_list_count(c: &mut Ctx) -> i32 {
    c.int(g_TkMn2ListCount)
}

pub fn tk_mn2_is_last_ability_slot_free(c: &mut Ctx, equipment: u32) -> i32 {
    let slot = c.u8(equipment + 0x0b) as i32;
    let value = c.u16(equipment.wrapping_add(0x0e).wrapping_add(((slot - 1) * 2) as u32));
    let mut result = 0;
    if value == 0 {
        result |= 1;
    }
    if value == 0xFF {
        result = 1;
    }
    result
}

pub fn tk_mn2_build_item_list(c: &mut Ctx, mode: i32, arg1: i32) {
    // Out parameters of the save queries: +0 buf30, +4 n34, +8 buf38, +12 n3C, +16 buf40, +20 n44,
    // +24 buf48, +28 n4C, +32 buf50, +36 buf54, +40 buf58.
    with_stack(c, 48, |c, st| {
        let mut groups = [0i32; 4];
        let mut ranks = [0u32; 4];
        let mut variants = [0i32; 4];
        let mut p: u32 = SYS_TBL;
        let mut p2: u32 = SYS_TBL_U16;
        let status_tbl = call::<u32>(c, F_MsMenuStatusNum, &[0i32.into(), st.into()]);
        let mut chr = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
        for _ in 0..512 {
            c.set_u16(p, 0);
            c.set_u8(p + 2, 0);
            c.set_u8(p + 3, 0);
            c.set_u16(p2, 0);
            p = p.wrapping_add(4);
            p2 = p2.wrapping_add(2);
        }
        p = SYS_TBL;
        c.set_int(g_TkMn2ListMax, 0);
        let mut flag: i32 = 0;
        let mut end: u32 = SYS_TBL;
        let mut i: i32 = 0;

        match mode {
            21 => {
                let list = call::<u32>(c, F_MsGetSaveWeaponList, &[(-1i32).into(), (-1i32).into(), 0i32.into(), (st + 4).into()]);
                i = 0;
                while i < c.int(st + 4) {
                    let id = c.u16(u16_at(list, i));
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[(id as i32).into(), (st + 8).into()]);
                    if id != 0 {
                        weapon_row(c, p, id, w, id);
                    }
                    i += 1;
                    p = p.wrapping_add(4);
                }
                i = c.int(st + 4) - 1;
                while i >= 0 {
                    let id = c.u16(u16_at(list, i));
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[(id as i32).into(), (st + 8).into()]);
                    if c.u8(w + 2) != 0 {
                        i += 1;
                        break;
                    }
                    i -= 1;
                }
                if i <= 0 {
                    i = 1;
                    c.set_u16(SYS_TBL, 0);
                    c.set_u8(SYS_TBL + 3, 0);
                    c.set_u8(SYS_TBL + 2, 0);
                }
                end = SYS_TBL.wrapping_add((i as u32).wrapping_mul(4));
            }
            19 => {
                let list = call::<u32>(c, F_MsGetSaveWeaponList, &[(-1i32).into(), (-1i32).into(), 0i32.into(), (st + 12).into()]);
                i = 0;
                while i < c.int(st + 12) {
                    let id = c.u16(u16_at(list, i));
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[(id as i32).into(), (st + 16).into()]);
                    if id != 0 {
                        weapon_row(c, p, id, w, 0);
                    }
                    i += 1;
                    p = p.wrapping_add(4);
                }
                i = c.int(st + 12) - 1;
                while i >= 0 {
                    let id = c.u16(u16_at(list, i));
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[(id as i32).into(), (st + 16).into()]);
                    if c.u8(w + 2) != 0 {
                        i += 1;
                        break;
                    }
                    i -= 1;
                }
                if i <= 0 {
                    i = 1;
                    c.set_u16(SYS_TBL, 0);
                    c.set_u8(SYS_TBL + 3, 0);
                    c.set_u8(SYS_TBL + 2, 0);
                }
                end = SYS_TBL.wrapping_add((i as u32).wrapping_mul(4));
            }
            6 | 7 => {
                let mut types = call::<u32>(c, F_MsSaveItemTypeBuffer, &[(st + 20).into()]);
                let mut nums = call::<u32>(c, F_MsSaveItemNumBuffer, &[(st + 20).into()]);
                i = 0;
                while i < c.int(st + 20) {
                    let id = c.u16(types);
                    types = types.wrapping_add(2);
                    let num = c.u8(nums);
                    nums = nums.wrapping_add(1);
                    let item = call::<u32>(c, F_TkMsGetRomItem, &[(id as i32).into(), (st + 24).into()]);

                    if num != 0 {
                        let mut ok: i32;
                        if c.word(item + 0x1c) & 1 != 0 {
                            let mt = c.u8(item + 0x22) as i32;
                            if (mt >> 7) == 0 || (mt >> 6) & 1 != 0 || call::<i32>(c, F_TkMenuSummonEnableMask, &[]) != 0 {
                                ok = 1;
                            } else {
                                ok = 0;
                            }
                        } else {
                            ok = 0;
                        }
                        if mode == 7 {
                            ok = 1;
                        }
                        if num == 0 {
                            ok = 0;
                        }
                        c.set_u16(p, id);
                        c.set_u8(p + 2, 0x12);
                        c.set_u8(p + 3, ok as u8);
                    }
                    i += 1;
                    p = p.wrapping_add(4);
                }
                end = p;
            }
            2 | 0 => {
                if mode == 2 {
                    flag = 1;
                    chr = call::<i32>(c, F_TkMenuGetCurrentSummon, &[]);
                }
                if chr == 1 {
                    let mask = call::<i32>(c, F_TkMenuSummonEnableMask, &[]);
                    for k in 8..16 {
                        if mask.wrapping_shr(k as u32) & 1 != 0 {
                            c.set_u16(p, k as u16);
                            c.set_u8(p + 2, 2);
                            c.set_u8(p + 3, 1);
                            p = p.wrapping_add(4);
                        }
                    }
                } else {
                    if chr == 0 || chr == 2 || chr == 4 {
                        flag = 1;
                    }
                    call::<u32>(c, F_TOGetSaveGilAddress, &[]);
                    let max = call::<i32>(c, F_TkMenuGetCommandMax, &[status_tbl.into(), 5i32.into(), chr.into(), 0i32.into()]);
                    let ofs = call::<i32>(c, F_TkMenuGetCommandOffset, &[status_tbl.into(), 5i32.into(), chr.into(), 0i32.into()]);
                    i = 0;
                    while i < max {
                        let cmd = c.u16(status_tbl.wrapping_add((ofs.wrapping_add(i) as u32).wrapping_mul(4)).wrapping_add(2));
                        if call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), (cmd as i32).into()]) != 0 {
                            c.set_u16(p, cmd);
                            c.set_u8(p + 2, 1);
                            c.set_u8(p + 3, 1);
                        } else if flag != 0 {
                            p = p.wrapping_sub(4);
                        } else if call::<i32>(c, F_MsGetSaveCommandMenuPanel, &[(cmd as i32).into()]) == 0 {
                            p = p.wrapping_sub(4);
                        }
                        i += 1;
                        p = p.wrapping_add(4);
                    }
                }
                end = p;
            }
            3 => {
                let imp = call::<i32>(c, F_MsImportantGet, &[0xA022i32.into()]);
                chr = call::<i32>(c, F_TkMenuGetCurrentSummon, &[]);
                let max = call::<i32>(c, F_TkMn2GetSummonGrowMax, &[]);
                let mut g = call::<u32>(c, F_TkMn2GetSummonGrow, &[]);
                i = 0;
                while i < max {
                    let cmd = c.u16(g + 2);
                    c.set_u8(p + 3, 0xFF);
                    if call::<i32>(c, F_MsGetSaveCommand, &[chr.into(), (cmd as i32).into()]) != 0 {
                        c.set_u16(p, cmd);
                        c.set_u8(p + 2, 5);
                        c.set_u8(p + 3, i as u8);
                    } else {
                        let mat = c.u16(g + 4) as i32;
                        let have = call::<i32>(c, F_MsGetSaveItemNum, &[mat.into()]);
                        if have != 0 {
                            c.set_u16(p, cmd);
                            if have >= c.u8(g + 6) as i32 {
                                let tm = c.u8(g) as i32;
                                if (tm.wrapping_shr((chr.wrapping_sub(8)) as u32) & 1) == 0 && imp == 0 {
                                    c.set_u8(p + 3, i as u8);
                                    c.set_u8(p + 2, 6);
                                } else {
                                    c.set_u8(p + 3, i as u8);
                                    c.set_u8(p + 2, 4);
                                }
                            } else {
                                c.set_u8(p + 2, 7);
                                c.set_u8(p + 3, i as u8);
                            }
                        } else {
                            p = p.wrapping_sub(4);
                        }
                    }
                    i += 1;
                    g = g.wrapping_add(8);
                    p = p.wrapping_add(4);
                }
                end = p;
            }
            1 => {
                let mask = tk_mn2_get_over_drive_type(c, chr);
                for k in 0..20 {
                    chr = c.u8(g_TkMn2OverDriveTypeOrder + k as u32) as i32;
                    if mask.wrapping_shr(chr as u32) & 1 != 0 {
                        c.set_u16(p, chr as u16);
                        c.set_u8(p + 2, 3);
                        c.set_u8(p + 3, 1);
                        p = p.wrapping_add(4);
                    }
                }
                end = p;
            }
            20 => {
                let cur = call::<i32>(c, F_TkMenuGetCurrentPlayer, &[]);
                let list = call::<u32>(c, F_MsGetSaveWeaponList, &[cur.into(), arg1.into(), 0i32.into(), (st + 28).into()]);
                let mut k = 0;
                while k < c.int(st + 28) {
                    let id = c.u16(u16_at(list, k));
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[(id as i32).into(), (st + 32).into()]);
                    if c.u8(w + 2) != 0 {
                        c.set_u16(p, id);
                        c.set_u8(p + 3, 1);
                        c.set_u8(p + 2, 1);
                        p = p.wrapping_add(4);
                    }
                    k += 1;
                }
                if arg1 == 1 {
                    c.set_u8(p + 3, 1);
                    c.set_u16(p, 0);
                    c.set_u8(p + 2, 0);
                    p = p.wrapping_add(4);
                }
                end = p;
            }
            5 => {
                let mut g = call::<u32>(c, F_TkMn2GetKaizou, &[]);
                let max = call::<i32>(c, F_TkMn2GetKaizouMax, &[]);
                let mut nslot: usize = 0;
                let mut mask: i32 = 1;
                let mut has_variant_ff = 0;
                let eq = arg1 as u32;
                if c.u8(eq + 0x05) != 0 {
                    mask = 2;
                }
                for k in 0..4 {
                    groups[k] = 0;
                    ranks[k] = 0xFFFF_FFFF;
                }
                for k in 0..4u32 {
                    let ab = c.u16(eq + 0x0e + 2 * k);
                    if ab != 0 && ab != 0xFF {
                        let rom = call::<u32>(c, F_MsGetRomAbility, &[(ab as i32).into(), (st + 36).into()]);
                        groups[nslot] = c.u8(rom + 0x68) as i32;
                        ranks[nslot] = c.u8(rom + 0x6a) as u32;
                        variants[nslot] = c.u8(rom + 0x6b) as i32;
                        nslot += 1;
                        if c.u8(rom + 0x6b) == 0xFF {
                            has_variant_ff = 1;
                        }
                    }
                }
                let mut hidden: i32 = 0;
                i = 0;
                while i < max {
                    if (c.u8(g) as i32) & mask != 0 {
                        let ab = c.u16(g + 2);
                        let rom = call::<u32>(c, F_MsGetRomAbility, &[(ab as i32).into(), (st + 40).into()]);
                        let mat = c.u16(g + 4) as i32;
                        let have = call::<i32>(c, F_MsGetSaveItemNum, &[mat.into()]);
                        if have != 0 {
                            let mut state: i32 = 0xB;
                            for j in 0..nslot {
                                if groups[j] == c.u8(rom + 0x68) as i32 {
                                    if (c.u8(rom + 0x6a) as u32) < ranks[j] {
                                        state = 0xF;
                                    }
                                    if ranks[j] == c.u8(rom + 0x6a) as u32 {
                                        state = if variants[j] == c.u8(rom + 0x6b) as i32 { 0xC } else { 0xF };
                                    }
                                }
                                if has_variant_ff != 0 && c.u8(rom + 0x6b) == 0xFE {
                                    state = 0xF;
                                }
                            }
                            if state == 0xB && have < c.u8(g + 6) as i32 {
                                state = 0xE;
                            }
                            if tk_mn2_is_last_ability_slot_free(c, eq) == 0 {
                                state = 0x10;
                            }
                            c.set_u16(p, ab);
                            c.set_u8(p + 3, i as u8);
                            c.set_u8(p + 2, state as u8);
                            p = p.wrapping_add(4);
                        } else {
                            hidden += 1;
                        }
                    }
                    i += 1;
                    g = g.wrapping_add(8);
                }
                end = p;
                while hidden > 0 {
                    c.set_u16(p, 0);
                    c.set_u8(p + 3, 0xFF);
                    c.set_u8(p + 2, 0x11);
                    p = p.wrapping_add(4);
                    hidden -= 1;
                }
            }
            _ => {}
        }
        let list_max = p.wrapping_sub(SYS_TBL) >> 2;
        c.set_int(g_TkMn2ListMax, list_max as i32);
        let list_count = end.wrapping_sub(SYS_TBL) >> 2;
        c.set_int(g_TkMn2ListCount, list_count as i32);
        if c.int(g_TkMn2ListCount) == 0 {
            c.set_int(g_TkMn2ListCount, 1);
        }
    });
}

pub fn tk_mn2_refresh_list(c: &mut Ctx, a0: i32) {
    tk_mn2_build_item_list(c, a0, 0);
}

pub fn tk_mn2_build_item_list_thunk(c: &mut Ctx, a0: i32, a1: i32) {
    tk_mn2_build_item_list(c, a0, a1);
}

pub fn tk_mn2_set_font_shade(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    c.set_int(g_TkMn2FontShade0, a);
    c.set_int(g_TkMn2FontShade1, b);
    c.set_int(g_TkMn2FontShade2, cc);
    c.set_int(g_TkMn2FontShade3, d);
}

pub fn tk_mn2_save_font_shade(c: &mut Ctx) {
    let mut i: i32 = 1;
    while i > 0 {
        let v0 = c.int(shade_addr(g_TkMn2FontShade0, i - 1));
        c.set_int(shade_addr(g_TkMn2FontShade0, i), v0);
        let v1 = c.int(shade_addr(g_TkMn2FontShade1, i - 1));
        c.set_int(shade_addr(g_TkMn2FontShade1, i), v1);
        let v2 = c.int(shade_addr(g_TkMn2FontShade2, i - 1));
        c.set_int(shade_addr(g_TkMn2FontShade2, i), v2);
        let v3 = c.int(shade_addr(g_TkMn2FontShade3, i - 1));
        c.set_int(shade_addr(g_TkMn2FontShade3, i), v3);
        i -= 1;
    }
}

pub fn tk_mn2_restore_font_shade(c: &mut Ctx) {
    for i in 0..1 {
        let v0 = c.int(shade_addr(g_TkMn2FontShade0, i + 1));
        c.set_int(shade_addr(g_TkMn2FontShade0, i), v0);
        let v1 = c.int(shade_addr(g_TkMn2FontShade1, i + 1));
        c.set_int(shade_addr(g_TkMn2FontShade1, i), v1);
        let v2 = c.int(shade_addr(g_TkMn2FontShade2, i + 1));
        c.set_int(shade_addr(g_TkMn2FontShade2, i), v2);
        let v3 = c.int(shade_addr(g_TkMn2FontShade3, i + 1));
        c.set_int(shade_addr(g_TkMn2FontShade3, i), v3);
    }
}

pub fn menu_cursor_ease(c: &mut Ctx, a: i32, b: u32, cc: u32, d: u32, e: u32) {
    let pos = if a == 1 {
        call::<i32>(c, F_TkMenuGetCurrentSummonPos, &[])
    } else {
        call::<i32>(c, F_TkMenuGetCurrentPlayerPos, &[])
    };
    let old = c.int(e);
    if c.int(b) > 0 {
        let v = c.int(b).wrapping_sub(0x199);
        c.set_int(b, v);
        if c.int(b) <= 0 {
            c.set_int(b, 0);
            c.set_int(cc, pos);
            c.set_int(d, pos);
        }
    } else if c.int(b) != 0 {
        let v = c.int(b).wrapping_add(0x199);
        c.set_int(b, v);
        if c.int(b) >= 0 {
            c.set_int(b, 0);
            c.set_int(cc, pos);
            c.set_int(d, pos);
        }
    }
    if old != pos {
        let v = if a == 1 {
            (call::<i32>(c, F_TkMenuGetSummonStep, &[]) as i8 as i32).wrapping_shl(12)
        } else {
            (call::<i32>(c, F_TkMenuGetPlayerStep, &[]) as i8 as i32).wrapping_shl(12)
        };
        c.set_int(b, v);
        c.set_int(cc, old);
        c.set_int(d, pos);
        c.set_int(e, pos);
    }
}

pub fn tk_mn2_get_over_drive_id(c: &mut Ctx, idx: i32) -> u8 {
    let p = call::<u32>(c, F_MsGetSavePlayerPtr, &[idx.into()]);
    c.u8(p + 0x38)
}

pub fn tk_mn2_set_over_drive_id(c: &mut Ctx, idx: i32, v: i32) {
    let p = call::<u32>(c, F_MsGetSavePlayerPtr, &[idx.into()]);
    c.set_u8(p + 0x38, v as u8);
}

pub fn tk_mn2_get_over_drive_type(c: &mut Ctx, idx: i32) -> i32 {
    let p = call::<u32>(c, F_MsGetSavePlayerPtr, &[idx.into()]);
    c.int(p + 0x88)
}

pub fn tk_mn2_draw_h_line(c: &mut Ctx, x: i32, y: i32, w: i32, c0: u32, c1: u32) {
    let p = c.word(g_TkMn2DrawCursor);
    let q = p + 16;
    let x0 = x.wrapping_shl(4).wrapping_add(0x7000);
    let y0 = y.wrapping_shl(4).wrapping_add(0x7300);
    let x1 = x0.wrapping_add(w.wrapping_shl(4));
    c.set_long(q, 0x6400_0000_0000_8001);
    c.set_long(q + 8, 0xF5_1510);
    c.set_long(q + 16, 0x1C9);
    c.set_long(q + 24, c0 as u64);
    c.set_long(q + 32, pack(x0, y0));
    c.set_long(q + 40, c1 as u64);
    c.set_long(q + 48, pack(x1, y0));
    c.set_long(q + 56, 0);
    let q = q + 64;
    let n = count_minus_one(p, q);
    tag_raw(c, p, n);
    c.set_word(g_TkMn2DrawCursor, q);
}

pub fn tk_mn2_draw_rect(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, c0: i32, c1: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    let q = p + 16;
    let x0 = x.wrapping_add(0x700).wrapping_shl(4);
    let y0 = y.wrapping_add(0x730).wrapping_shl(4);
    let x1 = x.wrapping_add(w).wrapping_add(0x700).wrapping_shl(4);
    let y1 = y.wrapping_add(h).wrapping_add(0x730).wrapping_shl(4);
    c.set_long(q, 0xA400_0000_0000_8001);
    c.set_long(q + 8, 0xF5_1515_1510);
    c.set_long(q + 16, 0x14C);
    c.set_long(q + 24, c0 as u32 as u64);
    c.set_long(q + 32, pack(x0, y0));
    c.set_long(q + 40, c1 as u32 as u64);
    c.set_long(q + 48, pack(x1, y0));
    c.set_long(q + 56, c0 as u32 as u64);
    c.set_long(q + 64, pack(x0, y1));
    c.set_long(q + 72, c1 as u32 as u64);
    c.set_long(q + 80, pack(x1, y1));
    c.set_long(q + 88, 0);
    let q = q + 96;
    let n = count_minus_one(p, q);
    tag_raw(c, p, n);
    c.set_word(g_TkMn2DrawCursor, q);
}

pub fn tk_mn2_draw_scissor_rect(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32) {
    let dx = w.wrapping_add(x);
    let dy = h.wrapping_add(y);
    let x0 = if x >= 0 { if x < 0x200 { x } else { 0x1FF } } else { 0 };
    let x1 = if dx >= 0 { if dx < 0x200 { dx } else { 0x1FF } } else { 0 };
    let y0 = if y >= 0 { if y < 0x1A0 { y } else { 0x19F } } else { 0 };
    let y1 = if dy >= 0 {
        if dy >= 0x1A0 { 0x19F } else { dy }
    } else {
        0
    };
    let p = c.word(g_TkMn2DrawCursor);
    let q = p + 16;
    c.set_long(q, 0x2000_0000_0000_8001);
    c.set_long(q + 8, 0xEE);
    c.set_long(q + 16, (x0 as u64) | ((x1 as u64) << 16) | ((y0 as u64) << 32) | ((y1 as u64) << 48));
    c.set_long(q + 24, 0x40);
    c.set_long(q + 32, 0x3_000C);
    c.set_long(q + 40, 0x47);
    let q = q + 48;
    let n = count_minus_one(p, q);
    tag_raw(c, p, n);
    c.set_word(g_TkMn2DrawCursor, q);
}

pub fn tk_mn2_draw_scissor_clear(c: &mut Ctx) {
    tk_mn2_draw_scissor_rect(c, 0, 0, 0x1FF, 0x19F);
}

pub fn tk_mn2_draw_init_packet(c: &mut Ctx) {
    let base = call::<u32>(c, F_TOMenuGetPacketBuffAdrs, &[]);
    let size = call::<u32>(c, F_TOMenuGetPacketBuffSize, &[]) as i32;
    let half = (size / 128).wrapping_shl(6);
    if c.word(g_TkMn2DrawBase) == base {
        c.set_word(g_TkMn2DrawCursor, base.wrapping_add(half as u32));
    } else {
        c.set_word(g_TkMn2DrawCursor, base);
    }
    c.set_int(g_TkMn2FontShade0, 0x80);
    c.set_int(g_TkMn2FontShade1, 0x80);
    c.set_int(g_TkMn2FontShade2, 0x80);
    c.set_int(g_TkMn2FontShade3, 0x80);
    let cursor = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawBase, cursor);
}

pub fn tk_mn2_draw_end_tag(c: &mut Ctx) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_u8(p + 3, 0x70);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    c.set_int(p + 4, 0);
    c.set_int(p + 8, 0);
    c.set_int(p + 12, 0);
    c.set_u16(p, 0);
}

pub fn tk_vu1_sync_path_thunk(c: &mut Ctx) {
    call::<()>(c, F_TkVU1SyncPath, &[]);
}

pub fn tk_mn2_draw_kick_packet_body(c: &mut Ctx, a: i32) {
    let used = c.word(g_TkMn2DrawCursor).wrapping_sub(c.word(g_TkMn2DrawBase));
    if c.word(g_TkMn2DrawUsedMax) < used {
        c.set_word(g_TkMn2DrawUsedMax, used);
    }
    if c.word(g_TkMn2DrawEndMax) < c.word(g_TkMn2DrawCursor) {
        let cur = c.word(g_TkMn2DrawCursor);
        c.set_word(g_TkMn2DrawEndMax, cur);
    }
    if a != 0 {
        tk_mn2_draw_scissor_clear(c);
    }
    tk_mn2_draw_end_tag(c);
    tk_vu1_sync_path_thunk(c);
    if c.word(g_TkMn2DrawCursor) < 0x200_0000 {
        let base = c.word(g_TkMn2DrawBase);
        call::<()>(c, F_TkMn2SendDmaVif1, &[base.into()]);
    } else {
        call::<i32>(c, F_printf, &[g_TkMn2PacketOverMsg.into()]);
    }
    tk_mn2_draw_init_packet(c);
}

pub fn tk_mn2_draw_kick_packet(c: &mut Ctx) {
    tk_mn2_draw_kick_packet_body(c, 1);
}

pub fn tk_mn2_draw_kick_sync_packet(c: &mut Ctx) {
    tk_mn2_draw_kick_packet_body(c, 1);
    tk_vu1_sync_path_thunk(c);
}

pub fn tk_mn2_draw_kick_sync_packet2(c: &mut Ctx) -> i32 {
    tk_mn2_draw_kick_packet_body(c, 0);
    tk_vu1_sync_path_thunk(c);
    0
}

pub fn tk_mn2_draw_char_face(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAdpFacePlySmnSprite, &[(p + 16).into(), cc.into(), a.into(), b.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_entry_bar(c: &mut Ctx, a: i32, x: i32, y: i32, v: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    call::<()>(c, F_TOMoveEntry, &[a.into(), x.into(), y.into(), v.into()]);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktWindowEntryBar, &[a.into(), (p + 16).into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_window_entry_bar(c: &mut Ctx, a: i32, x: i32, y: i32, v: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    call::<()>(c, F_TOMoveWindowEntry, &[a.into(), x.into(), y.into(), v.into()]);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktWindowEntryBar, &[a.into(), (p + 16).into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

fn tk_put_tex_alpha(c: &mut Ctx, cur: u32, tex: u64, col: u32) -> u32 {
    c.set_long(cur, 0x1000_0000_0000_0001);
    c.set_long(cur + 8, 0xE);
    c.set_long(cur + 16, 1);
    c.set_long(cur + 24, 0x14);
    let cur = cur + 32;
    c.set_long(cur, 0x2400_0000_0000_8001);
    c.set_long(cur + 8, 0x16);
    c.set_long(cur + 16, tex);
    c.set_long(cur + 24, col as u64);
    cur + 32
}

pub fn tk_mn2_add_pkt_screen_strip(c: &mut Ctx, cur: u32, x: i32, y: i32, alpha: i32, gray: i32) -> u32 {
    let gray = gray | (gray.wrapping_shl(16) | gray.wrapping_shl(8));
    let col = (gray | alpha.wrapping_shl(24)) as u32;
    let x = x.wrapping_add(0x7000);
    let y = y.wrapping_add(0x7300);
    let cur = tk_put_tex_alpha(c, cur, 0x1_E490_1A00, col);
    c.set_long(cur, 0x6400_0000_0000_8001);
    c.set_long(cur + 8, 0xF5_3530);
    c.set_long(cur + 16, 0x156);
    c.set_long(cur + 24, 0);
    c.set_long(cur + 32, pack(x, y));
    c.set_long(cur + 40, 0x200_2000);
    c.set_long(cur + 48, pack(x.wrapping_add(0x2000), y.wrapping_add(0x200)));
    cur + 64
}

pub fn tk_mn2_draw_screen_strip(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = tk_mn2_add_pkt_screen_strip(c, p + 16, a, b, cc, d);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_trans_face_tex(c: &mut Ctx, a0: i32) -> i32 {
    if a0 != 0 {
        call::<()>(c, F_TOMenuTransFaceSmnTex, &[]);
    } else {
        call::<()>(c, F_TOMenuTransFacePlyTex, &[]);
    }
    0
}

pub fn tk_mn2_draw_vert_bar(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, top: i32, visible: i32, count: i32) {
    if visible < count {
        let tag = c.word(g_TkMn2DrawCursor);
        c.set_word(g_TkMn2DrawCursor, tag + 16);
        let end = call::<u32>(c, F_TOAdpScrollBar, &[(tag + 16).into(), x.into(), y.into(), w.into(), h.into(), top.into(), visible.into(), count.into()]);
        c.set_word(g_TkMn2DrawCursor, end);
        let n = (end.wrapping_sub(tag).wrapping_add(15) >> 4).wrapping_sub(1);
        c.set_u8(tag + 2, 0);
        c.set_u16(tag, n as u16);
        c.set_word(tag + 12, n | 0x5000_0000);
        c.set_int(tag + 4, 0);
        c.set_int(tag + 8, 0);
        c.set_u8(tag + 3, 0x10);
    }
}

pub fn tk_mn2_draw_chr_status_plate(c: &mut Ctx, x: i32, y: i32, k: i32) {
    if (call::<i32>(c, F_TkMenuGetPartyBits, &[]).wrapping_shr(k as u32)) & 1 != 0 {
        let px = c.i16(g_TkMn2MainPlatePos) as i32;
        let py = c.i16(g_TkMn2MainPlatePos + 2) as i32;
        let h = c.i16(g_TkMn2MainPlateHeight) as i32;
        let col0 = c.int(g_TkMn2MainPlateColor0);
        let col1 = c.int(g_TkMn2MainPlateColor1);
        tk_mn2_draw_rect(c, x.wrapping_add(px), y.wrapping_add(py), 0x200, h, col0, col1);
    }
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOMenuDrawChrStatusPlate, &[(p + 16).into(), k.into(), x.into(), y.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_chr_small_plate(c: &mut Ctx, x: i32, y: i32, k: i32) -> i32 {
    if (call::<i32>(c, F_TkMenuGetPartyBits, &[]).wrapping_shr(k as u32)) & 1 != 0 {
        let px = c.i16(g_TkMn2MainPlatePos) as i32;
        let py = c.i16(g_TkMn2MainPlatePos + 2) as i32;
        let h = c.i16(g_TkMn2MainPlateHeight) as i32;
        let col0 = c.int(g_TkMn2MainPlateColor0);
        let col1 = c.int(g_TkMn2MainPlateColor1);
        tk_mn2_draw_rect(c, x.wrapping_add(px), y.wrapping_add(py), 0x200, h, col0, col1);
    }
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOMenuDrawChrSmallPlate, &[(p + 16).into(), k.into(), x.into(), y.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
    0
}

pub fn tk_mn2_draw_chr_hp_mp_plate(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOMenuDrawChrHpMpPlate, &[(p + 16).into(), cc.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_chr_name_plate(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOMenuDrawChrNamePlate, &[(p + 16).into(), cc.into(), a.into(), b.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_sheet_cell_plate(c: &mut Ctx, a: i32, b: i32, cc: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktSheetCellPlate, &[(p + 16).into(), cc.into(), a.into(), b.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_sheet_cell_plate_shade(c: &mut Ctx, a: i32, b: i32, cc: i32) -> i32 {
    let (s0, s1, s2, s3) = shades(c);
    let col = (s0 as u32) | (s1 as u32).wrapping_shl(8) | (s2 as u32).wrapping_shl(16) | (s3 as u32).wrapping_shl(24);
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktSheetCellPlateRGBA, &[(p + 16).into(), cc.into(), a.into(), b.into(), col.into(), col.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
    0
}

pub fn tk_mn2_draw_mes_l(c: &mut Ctx, a: i32, b: i32, text: u32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontRGBA, &[(p + 16).into(), text.into(), a.into(), b.into(), d.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_mes_ext_l(c: &mut Ctx, a: i32, b: i32, text: u32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontLClutRGBA, &[(p + 16).into(), 0i32.into(), text.into(), a.into(), b.into(), d.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_set_macro_param(c: &mut Ctx, a0: i32, a1: i32, a2: i32) {
    call::<()>(c, F_TOMenuSetMacroCommandType, &[0i32.into(), a0.into(), a1.into()]);
    call::<()>(c, F_TOMenuSetMacroCommandValue, &[0i32.into(), a0.into(), a2.into()]);
}

pub fn tk_mn2_draw_mes_m(c: &mut Ctx, a: i32, b: i32, text: u32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAdpStrFontMCode, &[(p + 16).into(), text.into(), a.into(), b.into(), d.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_mes_mr(c: &mut Ctx, x: i32, y: i32, text: u32, d: i32) {
    let w = call::<i32>(c, F_TOTextWidth12, &[text.into()]);
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAdpStrFontMCode, &[(p + 16).into(), text.into(), x.wrapping_sub(w).into(), y.into(), d.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn menu_draw_chr_name_or_command(c: &mut Ctx, id: i32, x: i32, y: i32, z: i32) {
    if id == 100 {
        let text = call::<u32>(c, F_TkMn2GetCommandName, &[0x30FFi32.into()]);
        tk_mn2_draw_mes_l(c, x, y, text, z);
        return;
    }
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktChrNameIcon, &[(p + 16).into(), id.into(), x.into(), y.into(), z.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_menu_draw_menu_command(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAddPktCommandIconName, &[(p + 16).into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_menu_draw_menu_ability(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAdpMenuIconAbilityName, &[(p + 16).into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_menu_item(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAdpMenuIconItemAbmap, &[(p + 16).into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_menu_important(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAdpMenuIconImportantName, &[(p + 16).into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_menu_weapon(c: &mut Ctx, a: i32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAdpMenuIconWeaponName, &[(p + 16).into(), a.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_draw_menu_weapon2(c: &mut Ctx, equipment: u32, b: i32, cc: i32, d: i32) {
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let end = call::<u32>(c, F_TOAdpMenuIconWeaponName2, &[(p + 16).into(), equipment.into(), b.into(), cc.into(), d.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

pub fn tk_mn2_string_width(c: &mut Ctx, text: u32) -> u16 {
    call::<i32>(c, F_TOGetMessageSizePacked, &[text.into()]) as u16
}

pub fn tk_mn2_string_width_height(c: &mut Ctx, text: u32) -> i32 {
    call::<i32>(c, F_TOGetMessageSizePacked, &[text.into()])
}

pub fn tk_mn2_draw_mes_lr(c: &mut Ctx, x: i32, y: i32, text: u32, d: i32) {
    let w = tk_mn2_string_width(c, text) as i32;
    let p = c.word(g_TkMn2DrawCursor);
    c.set_word(g_TkMn2DrawCursor, p + 16);
    let (s0, s1, s2, s3) = shades(c);
    let end = call::<u32>(c, F_TOAddPktBaseMesFontRGBA, &[(p + 16).into(), text.into(), x.wrapping_sub(w).into(), y.into(), d.into(), s0.into(), s1.into(), s2.into(), s3.into()]);
    c.set_word(g_TkMn2DrawCursor, end);
    close_tag(c, p, end);
}

game! {
    F_TkMn2GetDrawEndMax => tk_mn2_get_draw_end_max() -> u32;
    F_TkMn2GetDrawUsedMax => tk_mn2_get_draw_used_max() -> u32;
    F_Menu_RowSlideOffset => menu_row_slide_offset(i32, i32) -> i32;
    F_Menu_Scale32 => menu_scale32(i32, i32) -> i32;
    F_TkMn2GetListMax => tk_mn2_get_list_max() -> i32;
    F_TkMn2GetListCount => tk_mn2_get_list_count() -> i32;
    F_TkMn2IsLastAbilitySlotFree => tk_mn2_is_last_ability_slot_free(u32) -> i32;
    F_TkMn2BuildItemList => tk_mn2_build_item_list(i32, i32);
    F_TkMn2RefreshList => tk_mn2_refresh_list(i32);
    F_TkMn2BuildItemList_thunk => tk_mn2_build_item_list_thunk(i32, i32);
    F_TkMn2SetFontShade => tk_mn2_set_font_shade(i32, i32, i32, i32);
    F_TkMn2SaveFontShade => tk_mn2_save_font_shade();
    F_TkMn2RestoreFontShade => tk_mn2_restore_font_shade();
    F_Menu_CursorEase => menu_cursor_ease(i32, u32, u32, u32, u32);
    F_TkMn2GetOverDriveId => tk_mn2_get_over_drive_id(i32) -> u8;
    F_TkMn2SetOverDriveId => tk_mn2_set_over_drive_id(i32, i32);
    F_TkMn2GetOverDriveType => tk_mn2_get_over_drive_type(i32) -> i32;
    F_TkMn2DrawHLine => tk_mn2_draw_h_line(i32, i32, i32, u32, u32);
    F_TkMn2DrawRect => tk_mn2_draw_rect(i32, i32, i32, i32, i32, i32);
    F_TkMn2DrawScissorRect => tk_mn2_draw_scissor_rect(i32, i32, i32, i32);
    F_TkMn2DrawScissorClear => tk_mn2_draw_scissor_clear();
    F_TkMn2DrawInitPacket => tk_mn2_draw_init_packet();
    F_TkMn2DrawEndTag => tk_mn2_draw_end_tag();
    F_TkVU1SyncPath_thunk => tk_vu1_sync_path_thunk();
    F_TkMn2DrawKickPacketBody => tk_mn2_draw_kick_packet_body(i32);
    F_TkMn2DrawKickPacket => tk_mn2_draw_kick_packet();
    F_TkMn2DrawKickSyncPacket => tk_mn2_draw_kick_sync_packet();
    F_TkMn2DrawKickSyncPacket2 => tk_mn2_draw_kick_sync_packet2() -> i32;
    F_TkMn2DrawCharFace => tk_mn2_draw_char_face(i32, i32, i32);
    F_TkMn2DrawEntryBar => tk_mn2_draw_entry_bar(i32, i32, i32, i32);
    F_TkMn2DrawWindowEntryBar => tk_mn2_draw_window_entry_bar(i32, i32, i32, i32);
    F_TkMn2AddPktScreenStrip => tk_mn2_add_pkt_screen_strip(u32, i32, i32, i32, i32) -> u32;
    F_TkMn2DrawScreenStrip => tk_mn2_draw_screen_strip(i32, i32, i32, i32);
    F_TkMn2TransFaceTex => tk_mn2_trans_face_tex(i32) -> i32;
    F_TkMn2DrawVertBar => tk_mn2_draw_vert_bar(i32, i32, i32, i32, i32, i32, i32);
    F_TkMn2DrawChrStatusPlate => tk_mn2_draw_chr_status_plate(i32, i32, i32);
    F_TkMn2DrawChrSmallPlate => tk_mn2_draw_chr_small_plate(i32, i32, i32) -> i32;
    F_TkMn2DrawChrHpMpPlate => tk_mn2_draw_chr_hp_mp_plate(i32, i32, i32, i32);
    F_TkMn2DrawChrNamePlate => tk_mn2_draw_chr_name_plate(i32, i32, i32, i32);
    F_TkMn2DrawSheetCellPlate => tk_mn2_draw_sheet_cell_plate(i32, i32, i32);
    F_TkMn2DrawSheetCellPlateShade => tk_mn2_draw_sheet_cell_plate_shade(i32, i32, i32) -> i32;
    F_TkMn2DrawMesL => tk_mn2_draw_mes_l(i32, i32, u32, i32);
    F_TkMn2DrawMesExtL => tk_mn2_draw_mes_ext_l(i32, i32, u32, i32);
    F_TkMn2SetMacroParam => tk_mn2_set_macro_param(i32, i32, i32);
    F_TkMn2DrawMesM => tk_mn2_draw_mes_m(i32, i32, u32, i32);
    F_TkMn2DrawMesMR => tk_mn2_draw_mes_mr(i32, i32, u32, i32);
    F_MenuDrawChrNameOrCommand => menu_draw_chr_name_or_command(i32, i32, i32, i32);
    F_TkMenuDrawMenuCommand => tk_menu_draw_menu_command(i32, i32, i32, i32);
    F_TkMenuDrawMenuAbility => tk_menu_draw_menu_ability(i32, i32, i32, i32);
    F_TkMn2DrawMenuItem => tk_mn2_draw_menu_item(i32, i32, i32, i32);
    F_TkMn2DrawMenuImportant => tk_mn2_draw_menu_important(i32, i32, i32, i32);
    F_TkMn2DrawMenuWeapon => tk_mn2_draw_menu_weapon(i32, i32, i32, i32);
    F_TkMn2DrawMenuWeapon2 => tk_mn2_draw_menu_weapon2(u32, i32, i32, i32);
    F_TkMn2StringWidth => tk_mn2_string_width(u32) -> u16;
    F_TkMn2StringWidthHeight => tk_mn2_string_width_height(u32) -> i32;
    F_TkMn2DrawMesLR => tk_mn2_draw_mes_lr(i32, i32, u32, i32);
}
