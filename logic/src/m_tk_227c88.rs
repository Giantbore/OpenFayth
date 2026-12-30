//! Menu helpers of the TK screens: gill plates, save-parameter clamping, summon/kaizou upgrade counts,
//! legendary weapons and abilities, excel data, and the buy/sell windows of shops.
use crate::prelude::*;

mod flag_rec {
    pub const RECT_X: u32 = 0x0;
    pub const RECT_Y: u32 = 0x2;
}

mod save_equipment {
    pub const FLAGS: u32 = 0x3;
    pub const OWNER: u32 = 0x4;
    pub const ABILITIES: u32 = 0xe;
}

mod battle_upgrade {
    pub const IS_STAT: u32 = 0x7;
    pub const SIZE: u32 = 0x8;
}

/// A signed 16-bit value of memory, as the int it becomes in C.
fn s16(c: &Ctx, a: u32) -> i32 {
    c.i16(a) as i32
}

/// Struct copy of a FlagRec (0x18 bytes).
fn copy_flag_rec(c: &mut Ctx, dst: u32, src: u32) {
    for i in 0..6 {
        let v = c.word(src + i * 4);
        c.set_word(dst + i * 4, v);
    }
}

/// `plate = src; plate.rect[i] = src.rect[i] + x (or y) - reference.rect[i];`
fn place_plate(c: &mut Ctx, plate: u32, src: u32, reference: u32, x: i32, y: i32) {
    copy_flag_rec(c, plate, src);
    let rx = s16(c, src + flag_rec::RECT_X)
        .wrapping_add(x)
        .wrapping_sub(s16(c, reference + flag_rec::RECT_X));
    let ry = s16(c, src + flag_rec::RECT_Y)
        .wrapping_add(y)
        .wrapping_sub(s16(c, reference + flag_rec::RECT_Y));
    c.set_u16(plate + flag_rec::RECT_X, rx as u16);
    c.set_u16(plate + flag_rec::RECT_Y, ry as u16);
}

pub fn tk_mn2_draw_gill_plate(c: &mut Ctx, p: i32, x: i32, y: i32) {
    with_stack(c, 8, |c, v| {
        call::<()>(
            c,
            F_TOSeqGetPoint,
            &[1i32.into(), g_TkMn2GillSeqPosGilshape2.into(), v.into(), (v + 4).into()],
        );
        let a = p.wrapping_add(0x60);
        call::<()>(c, F_TkMn2DrawShapeXY, &[a.into(), x.into(), 0xD5i32.into()]);
        let v0 = c.int(v);
        let b = p.wrapping_add(0x60).wrapping_add(v0);
        call::<()>(c, F_TkMn2DrawShapeXY, &[b.into(), x.into(), 0xD6i32.into()]);
        let vx = s16(c, g_TkMn2GillPlateValueOfs)
            .wrapping_sub(s16(c, g_TkMn2GillPlateBaseOfs))
            .wrapping_add(p)
            .wrapping_add(0x60);
        let vy = x
            .wrapping_add(s16(c, g_TkMn2GillPlateValueOfs + 2))
            .wrapping_sub(s16(c, g_TkMn2GillPlateBaseOfs + 2));
        call::<()>(c, F_TkMn2DrawValueSR, &[vx.into(), vy.into(), y.into(), 0x25i32.into()]);
    });
}

pub fn tk_ms_set_save_param(c: &mut Ctx, idx: i32) {
    call::<()>(c, F_MsSetSaveParam, &[idx.into()]);
    let cur = call::<i32>(c, F_TkMenuGetHP, &[idx.into()]);
    let max = call::<i32>(c, F_TkMenuGetMaxHP, &[idx.into()]);
    if max < cur {
        let m = call::<i32>(c, F_TkMenuGetMaxHP, &[idx.into()]);
        call::<()>(c, F_TkMenuSetHP, &[idx.into(), m.into()]);
    }
    let cur2 = call::<i32>(c, F_TkMenuGetMP, &[idx.into()]);
    let max2 = call::<i32>(c, F_TkMenuGetMaxMP, &[idx.into()]);
    if max2 < cur2 {
        let m = call::<i32>(c, F_TkMenuGetMaxMP, &[idx.into()]);
        call::<()>(c, F_TkMenuSetMP, &[idx.into(), m.into()]);
    }
}

pub fn tk_ms_set_save_param_all(c: &mut Ctx) {
    call::<()>(c, F_MsSetSaveParamAll, &[]);
}

pub fn set_summon_grow_max(c: &mut Ctx) {
    if c.int(g_TkMn2SummonGrowMax) != 0 {
        return;
    }
    let mut p = tk_mn2_get_summon_grow(c);
    with_stack(c, 4, |c, n| {
        call::<u32>(c, F_MsGetRomSummonGrow, &[n.into()]);
        let mut left = c.int(n);
        if left == 0 {
            return;
        }
        if c.u8(p + battle_upgrade::IS_STAT) != 0 {
            return;
        }
        // DEBT(ORDER): the first increment precedes the loop that decrements the count.
        let g = c.int(g_TkMn2SummonGrowMax).wrapping_add(1);
        c.set_int(g_TkMn2SummonGrowMax, g);
        p += battle_upgrade::SIZE;
        loop {
            left = left.wrapping_sub(1);
            if left == 0 {
                return;
            }
            if c.u8(p + battle_upgrade::IS_STAT) != 0 {
                return;
            }
            let g = c.int(g_TkMn2SummonGrowMax).wrapping_add(1);
            c.set_int(g_TkMn2SummonGrowMax, g);
            p += battle_upgrade::SIZE;
        }
    });
}

pub fn tk_mn2_get_summon_grow(c: &mut Ctx) -> u32 {
    with_stack(c, 4, |c, buf| call::<u32>(c, F_MsGetRomSummonGrow, &[buf.into()]))
}

pub fn tk_mn2_get_summon_grow_max(c: &mut Ctx) -> i32 {
    set_summon_grow_max(c);
    c.int(g_TkMn2SummonGrowMax)
}

pub fn tk_mn2_get_kaizou(c: &mut Ctx) -> u32 {
    with_stack(c, 4, |c, buf| call::<u32>(c, F_MsGetRomKaizou, &[buf.into()]))
}

pub fn tk_mn2_get_kaizou_max(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, v| {
        call::<u32>(c, F_MsGetRomKaizou, &[v.into()]);
        c.int(v)
    })
}

pub fn tk_find_legend_weapon(c: &mut Ctx, id: i32) -> u32 {
    with_stack(c, 8, |c, buf| {
        let count_addr = buf;
        let idx = buf + 4;
        let mut list = call::<u32>(
            c,
            F_MsGetSaveWeaponList,
            &[id.into(), (-1i32).into(), 0i32.into(), count_addr.into()],
        );
        let mut count = c.int(count_addr);
        while count > 0 {
            let item = c.u16(list);
            let w = call::<u32>(c, F_MsGetSaveWeapon, &[item.into(), idx.into()]);
            let flags = c.u8(w + save_equipment::FLAGS);
            let owner = c.u8(w + save_equipment::OWNER) as i32;
            if ((flags >> 2) & 1) != 0 && owner == id {
                call::<i32>(c, F_printf, &[g_TkLegendWeaponFoundFmt.into(), id.into()]);
                return w;
            }
            count = count.wrapping_sub(1);
            list = list.wrapping_add(2);
        }
        call::<i32>(c, F_printf, &[g_TkLegendWeaponNotFoundFmt.into(), id.into()]);
        0
    })
}

pub fn tk_set_legend_ability(c: &mut Ctx, id: i32, sel: i32) -> i32 {
    let sel = sel.wrapping_sub(1);
    let base = match id {
        0 => g_TkLegendAbilitySetsChr0,
        1 => g_TkLegendAbilitySetsChr1,
        2 => g_TkLegendAbilitySetsChr2,
        3 => g_TkLegendAbilitySetsChr3,
        4 => g_TkLegendAbilitySetsChr4,
        5 => g_TkLegendAbilitySetsChr5,
        6 => g_TkLegendAbilitySetsChr6,
        7 => g_TkLegendAbilitySetsChr7,
        8 => g_TkLegendAbilitySetsChr8,
        9 => g_TkLegendAbilitySetsChr9,
        10 => g_TkLegendAbilitySetsChr10,
        11 => g_TkLegendAbilitySetsChr11,
        12 => g_TkLegendAbilitySetsChr12,
        13 => g_TkLegendAbilitySetsChr13,
        14 => g_TkLegendAbilitySetsChr14,
        15 => g_TkLegendAbilitySetsChr15,
        16 => g_TkLegendAbilitySetsChr16,
        17 => g_TkLegendAbilitySetsChr17,
        _ => 0,
    };
    // Each row is four u16 (8 bytes).
    let src = if base == 0 { 0 } else { base.wrapping_add((sel as u32).wrapping_mul(8)) };
    let mut ok = 0;
    let rec = tk_find_legend_weapon(c, id);
    if rec != 0 {
        if src != 0 {
            let dst = rec + save_equipment::ABILITIES;
            for i in 0..4u32 {
                let v = c.u16(src + i * 2);
                c.set_u16(dst + i * 2, v);
            }
            tk_ms_set_save_param_all(c);
            ok = 1;
        }
    }
    ok
}

pub fn tomenu_get_abilitymap_work_adrs_thunk(c: &mut Ctx) -> u32 {
    call::<u32>(c, F_TOMenuGetAbilitymapWorkAdrs, &[])
}

pub fn tomenu_get_abilitymap_work_size_thunk(c: &mut Ctx) -> i32 {
    call::<u32>(c, F_TOMenuGetAbilitymapWorkSize, &[]) as i32
}

pub fn tk_mn2_get_excel_data(c: &mut Ctx, id: i32, table: u32) -> u32 {
    with_stack(c, 4, |c, text| call::<u32>(c, F_MsGetExcelData, &[id.into(), table.into(), text.into()]))
}

pub fn tk_mn2_buy_sell_window(
    c: &mut Ctx,
    x: i32,
    y: i32,
    item: i32,
    count: i32,
    max_count: i32,
    unit_price: i32,
    gil: i32,
) {
    let unit_price = unit_price.wrapping_mul(count);
    with_stack(c, 0x20, |c, buf| {
        let plate = buf;
        let pt = buf + 0x18;
        let p = g_TkMn2IShopBuySellPlate;
        let ip = g_TkMn2IShopBuySellItemPlate;
        let gk = g_TkMn2IShopBuySellGokeiwPlate;

        copy_flag_rec(c, plate, p);
        c.set_u16(plate + flag_rec::RECT_X, x as u16);
        c.set_u16(plate + flag_rec::RECT_Y, y as u16);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[plate.into()]);

        place_plate(c, plate, gk, p, x, y);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[plate.into()]);

        place_plate(c, plate, ip, p, x, y);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[plate.into()]);

        let px = x
            .wrapping_add(s16(c, ip + flag_rec::RECT_X))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellItemOfs));
        let py = y
            .wrapping_add(s16(c, ip + flag_rec::RECT_Y))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellItemOfs + 2));
        call::<()>(c, F_TkMn2DrawShapeByKind, &[px.into(), py.into(), 8i32.into()]);
        let ix = px.wrapping_add(s16(c, g_TkMenuWeaponAbilityIconOfs)).wrapping_add(0x58);
        let iy = py.wrapping_add(s16(c, g_TkMenuWeaponAbilityIconOfs + 2));
        call::<()>(c, F_TkMn2DrawShapeXY, &[ix.into(), iy.into(), 0xD7i32.into()]);
        call::<()>(c, F_TkMn2DrawMenuItem, &[item.into(), px.into(), py.into(), 0i32.into()]);

        let px = x
            .wrapping_add(s16(c, ip + flag_rec::RECT_X))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellCountIconOfs));
        let py = y
            .wrapping_add(s16(c, ip + flag_rec::RECT_Y))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellCountIconOfs + 2));
        call::<()>(c, F_TkMn2DrawShapeXY, &[px.wrapping_add(0x10).into(), py.into(), 0xFFi32.into()]);
        let cx = px.wrapping_add(s16(c, g_TkMn2IShopBuySellCountOfs));
        let cy = py.wrapping_add(s16(c, g_TkMn2IShopBuySellCountOfs + 2));
        call::<()>(c, F_TkMn2DrawValueMR, &[cx.into(), cy.into(), count.into(), 0i32.into()]);
        let mx = px.wrapping_add(s16(c, g_TkMn2IShopBuySellMaxCountOfs));
        let my = py.wrapping_add(s16(c, g_TkMn2IShopBuySellMaxCountOfs + 2));
        call::<()>(c, F_TkMn2DrawValueMR, &[mx.into(), my.into(), max_count.into(), 0i32.into()]);

        let gr = g_TkMn2IShopBuySellGilPlateRect;
        let px = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X));
        let py = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y));
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[px.into(), py.into(), 0x14i32.into()]);
        call::<()>(
            c,
            F_TOSeqGetPoint,
            &[1i32.into(), g_TkMn2GillSeqPosGilshape2.into(), pt.into(), (pt + 4).into()],
        );
        let pt0 = c.int(pt);
        let s1 = g_TkMn2IShopBuySellGilShapeOfs1;
        let s2 = g_TkMn2IShopBuySellGilShapeOfs2;
        let (ax, ay) = (px.wrapping_add(s16(c, s1)).wrapping_add(0x60), py.wrapping_add(s16(c, s1 + 2)));
        call::<()>(c, F_TkMn2DrawShapeXY, &[ax.into(), ay.into(), 0xD5i32.into()]);
        call::<()>(c, F_TkMn2DrawShapeXY, &[ax.wrapping_add(pt0).into(), ay.into(), 0xD6i32.into()]);
        let (bx, by) = (px.wrapping_add(s16(c, s2)).wrapping_add(0x60), py.wrapping_add(s16(c, s2 + 2)));
        call::<()>(c, F_TkMn2DrawShapeXY, &[bx.into(), by.into(), 0xD5i32.into()]);
        call::<()>(c, F_TkMn2DrawShapeXY, &[bx.wrapping_add(pt0).into(), by.into(), 0xD6i32.into()]);

        let vx = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, s1))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellPriceOfs));
        let vy = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, s1 + 2))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellPriceOfs + 2));
        let pv = if unit_price < 0 { unit_price.wrapping_neg() } else { unit_price };
        call::<()>(c, F_TkMn2DrawValueSR, &[vx.into(), vy.into(), pv.into(), 0x25i32.into()]);

        let rem = gil.wrapping_sub(unit_price);
        let rx = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, s2))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellRemainGilOfs));
        let ry = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, s2 + 2))
            .wrapping_add(s16(c, g_TkMn2IShopBuySellRemainGilOfs + 2));
        let rv = if rem > 999999999 { 999999999 } else { rem };
        call::<()>(c, F_TkMn2DrawValueSR, &[rx.into(), ry.into(), rv.into(), 0x25i32.into()]);
    });
}

pub fn tk_mn2_weapon_buy_sell_window(c: &mut Ctx, x: i32, y: i32, item: i32, price: i32, gil: i32) {
    with_stack(c, 0x20, |c, buf| {
        let plate = buf;
        let pt = buf + 0x18;
        let p = g_TkMn2WShopBuySellPlate;
        let wip = g_TkMn2WShopBuySellItemPlate;
        let gr = g_TkMn2WShopBuySellGilPlateRect;
        let s1 = g_TkMn2WShopBuySellGilShapeOfs1;
        let s2 = g_TkMn2WShopBuySellGilShapeOfs2;

        copy_flag_rec(c, plate, p);
        c.set_u16(plate + flag_rec::RECT_X, x as u16);
        c.set_u16(plate + flag_rec::RECT_Y, y as u16);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[plate.into()]);

        place_plate(c, plate, wip, p, x, y);
        call::<()>(c, F_TkMn2DrawCommonWindow, &[plate.into()]);

        let px = x
            .wrapping_add(s16(c, wip + flag_rec::RECT_X))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellWeaponOfs));
        let py = y
            .wrapping_add(s16(c, wip + flag_rec::RECT_Y))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellWeaponOfs + 2));
        call::<()>(c, F_TkMn2DrawShapeByKind, &[px.into(), py.into(), 8i32.into()]);
        let ix = px.wrapping_add(s16(c, g_TkMenuWeaponAbilityIconOfs)).wrapping_add(0x58);
        let iy = py.wrapping_add(s16(c, g_TkMenuWeaponAbilityIconOfs + 2));
        call::<()>(c, F_TkMn2DrawShapeXY, &[ix.into(), iy.into(), 0xD7i32.into()]);
        call::<()>(c, F_TkMn2DrawMenuWeapon2, &[(item as u32).into(), px.into(), py.into(), 0i32.into()]);

        let px = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X));
        let py = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y));
        call::<()>(c, F_TkMn2DrawSheetCellPlate, &[px.into(), py.into(), 0x14i32.into()]);
        call::<()>(
            c,
            F_TOSeqGetPoint,
            &[1i32.into(), g_TkMn2GillSeqPosGilshape2.into(), pt.into(), (pt + 4).into()],
        );
        let pt0 = c.int(pt);
        let (ax, ay) = (px.wrapping_add(s16(c, s1)).wrapping_add(0x60), py.wrapping_add(s16(c, s1 + 2)));
        call::<()>(c, F_TkMn2DrawShapeXY, &[ax.into(), ay.into(), 0xD5i32.into()]);
        call::<()>(c, F_TkMn2DrawShapeXY, &[ax.wrapping_add(pt0).into(), ay.into(), 0xD6i32.into()]);
        let (bx, by) = (px.wrapping_add(s16(c, s2)).wrapping_add(0x60), py.wrapping_add(s16(c, s2 + 2)));
        call::<()>(c, F_TkMn2DrawShapeXY, &[bx.into(), by.into(), 0xD5i32.into()]);
        call::<()>(c, F_TkMn2DrawShapeXY, &[bx.wrapping_add(pt0).into(), by.into(), 0xD6i32.into()]);

        let is1 = g_TkMn2IShopBuySellGilShapeOfs1;
        let is2 = g_TkMn2IShopBuySellGilShapeOfs2;
        let vx = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, is1))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellPriceOfs));
        let vy = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, is1 + 2))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellPriceOfs + 2));
        let pv = if price < 0 { price.wrapping_neg() } else { price };
        call::<()>(c, F_TkMn2DrawValueSR, &[vx.into(), vy.into(), pv.into(), 0x25i32.into()]);

        let rem = gil.wrapping_sub(price);
        let rx = x
            .wrapping_add(s16(c, gr))
            .wrapping_sub(s16(c, p + flag_rec::RECT_X))
            .wrapping_add(s16(c, is2))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellRemainGilOfs));
        let ry = y
            .wrapping_add(s16(c, gr + 2))
            .wrapping_sub(s16(c, p + flag_rec::RECT_Y))
            .wrapping_add(s16(c, is2 + 2))
            .wrapping_add(s16(c, g_TkMn2WShopBuySellRemainGilOfs + 2));
        let rv = if rem > 999999999 { 999999999 } else { rem };
        call::<()>(c, F_TkMn2DrawValueSR, &[rx.into(), ry.into(), rv.into(), 0x25i32.into()]);
    });
}

pub fn tk_mn2_init_work(c: &mut Ctx) {
    c.set_word(g_TkMn2DrawEndMax, 0);
    c.set_word(g_TkMn2DrawUsedMax, 0);
    c.set_int(g_TkMn2SummonGrowMax, 0);
    c.set_int(g_TkMn2ListMax, 0);
    c.set_int(g_TkMn2ListCount, 1);
}

game! {
    F_TkMn2DrawGillPlate => tk_mn2_draw_gill_plate(i32, i32, i32);
    F_TkMsSetSaveParam => tk_ms_set_save_param(i32);
    F_TkMsSetSaveParamAll => tk_ms_set_save_param_all();
    F_SetSummonGrowMax => set_summon_grow_max();
    F_TkMn2GetSummonGrow => tk_mn2_get_summon_grow() -> u32;
    F_TkMn2GetSummonGrowMax => tk_mn2_get_summon_grow_max() -> i32;
    F_TkMn2GetKaizou => tk_mn2_get_kaizou() -> u32;
    F_TkMn2GetKaizouMax => tk_mn2_get_kaizou_max() -> i32;
    F_TkFindLegendWeapon => tk_find_legend_weapon(i32) -> u32;
    F_TkSetLegendAbility => tk_set_legend_ability(i32, i32) -> i32;
    F_TOMenuGetAbilitymapWorkAdrs_thunk => tomenu_get_abilitymap_work_adrs_thunk() -> u32;
    F_TOMenuGetAbilitymapWorkSize_thunk => tomenu_get_abilitymap_work_size_thunk() -> i32;
    F_TkMn2GetExcelData => tk_mn2_get_excel_data(i32, u32) -> u32;
    F_TkMn2BuySellWindow => tk_mn2_buy_sell_window(i32, i32, i32, i32, i32, i32, i32);
    F_TkMn2WeaponBuySellWindow => tk_mn2_weapon_buy_sell_window(i32, i32, i32, i32, i32);
    F_TkMn2InitWork => tk_mn2_init_work();
}
