//! Weapon shop menu: stock and sell lists, buy and sell confirmations, comparison panel and the shop state machine.
use crate::prelude::*;

const SYS_TBL: u32 = 0x01D5_7300;

/// Offsets in struct Task (the window).
mod task {
    pub const UPDATE: u32 = 0x0c;
    pub const DRAW: u32 = 0x10;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CHECK: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const FIRST_ROW: u32 = 0x32;
    pub const TARGET_ROW: u32 = 0x34;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
}

/// MENU_SHOP(t) is t + 0x58: offsets in struct Task.
mod shop {
    pub const SOURCE: u32 = 0x58;
    pub const ITEM: u32 = 0x5c;
    pub const PRICE: u32 = 0x60;
    pub const OWNED: u32 = 0x64;
    pub const GIL: u32 = 0x68;
    pub const INVENTORY_INDEX: u32 = 0x6c;
}

/// Offsets in struct SaveEquipment.
mod save {
    pub const OCCUPIED: u32 = 0x2;
    pub const FLAGS: u32 = 0x3;
    pub const OWNER: u32 = 0x4;
    pub const KIND: u32 = 0x5;
    pub const EQUIPPED_BY: u32 = 0x6;
    pub const SLOTS: u32 = 0xb;
    pub const ABILITIES: u32 = 0xe;
}

/// Offsets in struct MenuListRow (4 bytes each, in SYS_TBL).
mod row {
    pub const ID: u32 = 0x0;
    pub const B3: u32 = 0x3;
}

/// Offsets in struct ShopStock.
mod stock {
    pub const IDS: u32 = 0x2;
}

/// Offsets in struct ShopPrice.
mod price {
    pub const GIL: u32 = 0x0;
}

/// Offsets in struct Pt16s.
mod point {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
}

/// Struct FlagRec: rect at the start, 0x18 bytes.
mod plate {
    pub const RECT: u32 = 0x0;
    pub const SIZE: u32 = 0x18;
}

/// Offsets in struct Sub1C.
mod sub1c {
    pub const F1C: u32 = 0x1c;
}

/// Offsets in struct V5Proc.
mod v5proc {
    pub const W1C: u32 = 0x1c;
}

// ---- small helpers -------------------------------------------------------

fn u8_at(c: &Ctx, a: u32) -> i32 {
    c.u8(a) as i32
}
fn i8_at(c: &Ctx, a: u32) -> i32 {
    c.i8(a) as i32
}
fn u16_at(c: &Ctx, a: u32) -> i32 {
    c.u16(a) as i32
}
fn i16_at(c: &Ctx, a: u32) -> i32 {
    c.i16(a) as i32
}

/// Field of the window that the pointer stored in the global `g` points to (signed byte).
fn via_i8(c: &Ctx, g: u32, off: u32) -> i32 {
    let t = c.word(g);
    c.i8(t + off) as i32
}
/// Field of the window that the pointer stored in the global `g` points to (signed halfword).
fn via_i16(c: &Ctx, g: u32, off: u32) -> i32 {
    let t = c.word(g);
    c.i16(t + off) as i32
}

/// SYS_TBL[index].
fn row_at(index: i32) -> u32 {
    SYS_TBL.wrapping_add((index as u32).wrapping_mul(4))
}

/// list->ids[index] of a ShopStock.
fn stock_id(c: &Ctx, list: u32, index: i32) -> i32 {
    c.u16(list.wrapping_add(stock::IDS).wrapping_add((index as u32).wrapping_mul(2))) as i32
}

/// Rounds v up to a multiple of 64 the way ((v + 0x3F) / 64) * 64 does in C.
fn round_up64(v: i32) -> u32 {
    v.wrapping_add(0x3F).wrapping_div(64).wrapping_mul(64) as u32
}

fn main_mes(c: &mut Ctx, id: u32) -> u32 {
    call::<u32>(c, F_TkMenuMainMes, &[id.into()])
}

fn main_help(c: &mut Ctx, id: u32) -> u32 {
    call::<u32>(c, F_TkMenuMainHelp, &[id.into()])
}

fn plate_copy(c: &mut Ctx, from: u32, to: u32) {
    for off in [0u32, 4, 8, 12, 16, 20] {
        let v = c.word(from + off);
        c.set_word(to + off, v);
    }
}

/// Reads a CD sector group asynchronously, as MENU_READ_AND_SET_STATE does.
fn read_nb(c: &mut Ctx, file: u32, index: u32, dest: u32) {
    call::<()>(c, F_TkCdReadNB, &[file.into(), index.into(), dest.into()]);
}

/// Common part of a close: the window is flagged, then forgotten by its global.
fn close_window(c: &mut Ctx, global: u32) {
    if c.word(global) != 0 {
        let p = c.word(global);
        c.set_u8(p + task::CLOSE_REQUESTED, 1);
        let t = c.word(global);
        c.set_word(global, 0);
        c.set_word(t + task::DRAW, 0);
    }
}

/// Common start of a window whose rows are checked by `check`.
fn init_checked_window(c: &mut Ctx, t: u32, update: u32, draw: u32, can_close: u32, check: u32, layer: i32) {
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, update);
    c.set_word(t + task::DRAW, draw);
    c.set_word(t + task::CAN_CLOSE, can_close);
    c.set_word(t + task::CHECK, check);
    c.set_u8(t + task::LAYER, layer as u8);
}

/// Opens the yes/no question that starts a purchase or a sale, and sets the state of `o` to 3.
fn open_confirm(c: &mut Ctx, o: u32, first: u32) {
    let a = main_mes(c, first);
    let b = main_mes(c, 0x1C);
    let third = main_mes(c, 0x1D);
    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[a.into(), b.into(), third.into()]);
    let t = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u8(t + task::LAYER, 5);
    let height = call::<i32>(c, F_TkMenuGetYesNoWindowHeight, &[t.into()]);
    let r = height.wrapping_neg().wrapping_div(2).wrapping_sub(0xD4);
    let pos_y = i16_at(c, g_TkMn2WShopPanelPosY);
    c.set_int(t + shop::PRICE, r.wrapping_add(pos_y));
    c.set_int(o + task::STATE, 3);
}

/// Reads the answer of the open yes/no window: the next state, or None while it is still open.
fn confirm_answer(c: &mut Ctx) -> Option<i32> {
    let cur = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    let step = i8_at(c, cur + task::SELECTION_STEP);
    if step < 0 {
        call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
        return Some(6);
    }
    if step == 0 {
        return None;
    }
    let shown = i16_at(c, cur + task::SELECTION);
    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
    if shown != 0 {
        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
        return Some(6);
    }
    Some(4)
}

/// Draws the background plate of a row at (x, y) and its item icon.
fn draw_row_frame(c: &mut Ctx, x: i32, y: i32) {
    with_stack(c, plate::SIZE, |c, rect| {
        plate_copy(c, g_TkMn2IShopRowPlate, rect);
        c.set_u16(rect + plate::RECT, x as u16);
        c.set_u16(rect + plate::RECT + 2, y as u16);
        call::<()>(c, F_TkMn2DrawCommonPlateL, &[rect.into()]);
    });
    let ix = x + i16_at(c, g_TkMn2IShopRowIconOfs) + 96;
    let iy = y + i16_at(c, g_TkMn2IShopRowIconOfs + 2);
    call::<()>(c, F_TkMn2DrawShapeXY, &[ix.into(), iy.into(), 0xD4i32.into()]);
}

/// Draws the price of a row.
fn draw_row_price(c: &mut Ctx, x: i32, y: i32, value: i32) {
    let px = x + i16_at(c, g_TkMn2IShopRowWidth) - i16_at(c, g_TkMn2IShopRowPriceOfs);
    let py = y + i16_at(c, g_TkMn2IShopRowPriceOfs + 2);
    call::<()>(c, F_TkMn2DrawValueSR, &[px.into(), py.into(), value.into(), 0x25i32.into()]);
}

fn seq_rect(c: &mut Ctx, name: u32, rect: u32) {
    call::<()>(c, F_TkMn2SeqGetRect, &[name.into(), rect.into()]);
}

fn seq_pos(c: &mut Ctx, name: u32, out: u32) {
    call::<()>(c, F_TkMn2SeqGetPos, &[name.into(), out.into()]);
}

fn seq_color(c: &mut Ctx, name: u32) -> i32 {
    call::<i32>(c, F_TkMn2SeqGetColor, &[name.into()])
}

/// Draws the scissor wipe of the list at height y.
fn scissor_wipe(c: &mut Ctx, y: i32, mode: i32, t: u32) {
    let tr = i16_at(c, t + task::TRANSITION);
    call::<()>(c, F_TkMn2DrawScissorWipeY, &[y.into(), 0x120i32.into(), mode.into(), tr.into()]);
}

/// Vertical offset of the list rows that slide out: -(transition * 0x120) / 0x1000 - 0x20.
fn scroll_offset(c: &mut Ctx, t: u32) -> i32 {
    let tr = i16_at(c, t + task::TRANSITION);
    tr.wrapping_mul(0x120).wrapping_neg().wrapping_div(0x1000).wrapping_sub(0x20)
}

fn draw_scroll_bar(c: &mut Ctx, t: u32) {
    let x = i16_at(c, g_TkMn2WShopScrollBarRect);
    let y = i16_at(c, g_TkMn2WShopScrollBarRect + 2);
    let w = i16_at(c, g_TkMn2WShopScrollBarRect + 4);
    let h = i16_at(c, g_TkMn2WShopScrollBarRect + 6);
    let top = i16_at(c, t + task::FIRST_ROW);
    let visible = u16_at(c, t + task::EXTENT);
    let count = u16_at(c, t + task::ITEM_COUNT);
    call::<()>(
        c,
        F_TkMn2DrawVertBar,
        &[x.into(), y.into(), w.into(), h.into(), top.into(), visible.into(), count.into()],
    );
}

/// Draws the hand cursor on the selected row of a list.
fn draw_list_cursor(c: &mut Ctx, t: u32, x: i32, y: i32) {
    let x = x + 0xC;
    let y = y + 1;
    let row = (i16_at(c, t + task::SELECTION) - i16_at(c, t + task::FIRST_ROW)).wrapping_shl(5);
    let hx = x + i16_at(c, g_TkMn2WShopListOfs + point::X);
    let hy = y + i16_at(c, g_TkMn2WShopListOfs + point::Y) + row;
    call::<()>(c, F_TkMn2DrawHandCursor, &[hx.into(), hy.into(), 0i32.into()]);
}

/// Draws the comparison of the weapon `eq` (equipped) with `cur` (candidate).
fn draw_compare_panel(c: &mut Ctx, eq: u32, cur: u32) {
    call::<()>(c, F_TkMn2DrawCommonPlateL, &[g_TkMn2WShopComparePlate.into()]);
    let ix = i16_at(c, g_TkMn2WShopCompareIcon0Pos);
    let iy = i16_at(c, g_TkMn2WShopCompareIcon0Pos + 2);
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ix.into(), iy.into(), 0x12i32.into()]);
    if eq != 0 {
        let ax = i16_at(c, g_TkMn2WShopCompareAbilitiesPos0);
        let ay = i16_at(c, g_TkMn2WShopCompareAbilitiesPos0 + 2);
        menu_draw_weapon_abilities(c, ax, ay, eq);
        let wx = i16_at(c, g_TkMn2WShopCompareWeaponOfs) + i16_at(c, g_TkMn2WShopComparePlate + plate::RECT);
        let wy = i16_at(c, g_TkMn2WShopCompareWeaponOfs + 2)
            + i16_at(c, g_TkMn2WShopComparePlate + plate::RECT + 2);
        call::<()>(c, F_TkMn2DrawMenuWeapon2, &[eq.into(), wx.into(), wy.into(), 0i32.into()]);
    } else {
        let bx = i16_at(c, g_TkMn2WShopComparePlate + plate::RECT) + 0x1D;
        let by = i16_at(c, g_TkMn2WShopComparePlate + plate::RECT + 2) + 1;
        let x = i16_at(c, g_TkMn2WShopCompareWeaponOfs) + bx;
        let y = i16_at(c, g_TkMn2WShopCompareWeaponOfs + 2) + by;
        let msg = call::<u32>(c, F_TOMenuGetStatusMes, &[0x17i32.into()]);
        call::<()>(c, F_TkMn2DrawMesL, &[x.into(), y.into(), msg.into(), 0i32.into()]);
    }
    let ix1 = i16_at(c, g_TkMn2WShopCompareIcon1Pos);
    let iy1 = i16_at(c, g_TkMn2WShopCompareIcon1Pos + 2);
    call::<()>(c, F_TkMn2DrawSheetCellPlate, &[ix1.into(), iy1.into(), 0x13i32.into()]);
    let ax1 = i16_at(c, g_TkMn2WShopCompareAbilitiesPos1);
    let ay1 = i16_at(c, g_TkMn2WShopCompareAbilitiesPos1 + 2);
    menu_draw_weapon_abilities(c, ax1, ay1, cur);
}

// ---- port of the functions of the file ----------------------------------

pub fn menu_wshop_open_command_window(c: &mut Ctx) {
    with_stack(c, 32, |c, labels| {
        let help = labels + 16;
        for k in 0..3u32 {
            let m = main_mes(c, 0x16 + k);
            c.set_word(labels + k * 4, m);
        }
        for k in 0..3u32 {
            let h = main_help(c, 0x16 + k);
            c.set_word(help + k * 4, h);
        }
        c.set_word(g_MenuWShopListWindow, 0);
        c.set_word(g_MenuWShopSubWindow1, 0);
        let width = i16_at(c, g_TkMn2IShopChoPlateWidth);
        call::<u32>(
            c,
            F_TkMenuOpenSubCmdWindowRect,
            &[0u32.into(), labels.into(), help.into(), 3i32.into(), 2i32.into(), width.into()],
        );
        menu_wshop_open_sub_window4(c);
    });
}

pub fn tk_mn2_get_wshop_pos(c: &mut Ctx) {
    seq_rect(c, g_TkMn2WShopSeqRectWshplt, g_TkMn2WShopComparePlateRect);
    seq_rect(c, g_TkMn2WShopSeqRectWshscrol, g_TkMn2WShopScrollBarRect);
    seq_rect(c, g_TkMn2WShopSeqRectWgokei, g_TkMn2WShopPanelPos);
    seq_rect(c, g_TkMn2WShopSeqRectWgokeiw, g_TkMn2WShopBuySellItemPlateRect);
    seq_rect(c, g_TkMn2WShopSeqRectGomojiplt2, g_TkMn2WShopBuySellGilPlateRect);
    seq_rect(c, g_TkMn2WShopSeqRectWmojiplt1, g_TkMn2WShopCompareIcon0Pos);
    seq_rect(c, g_TkMn2WShopSeqRectWmojiplt2, g_TkMn2WShopCompareIcon1Pos);
    seq_pos(c, g_TkMn2WShopSeqPosWshnmplt, g_TkMn2WShopOwnerFacePos);
    seq_pos(c, g_TkMn2WShopSeqPosWshnm, g_TkMn2WShopCompareWeaponOfs);
    seq_pos(c, g_TkMn2WShopSeqPosWsobipplt, g_TkMn2WShopListOfs);
    seq_pos(c, g_TkMn2WShopSeqPosWabplt, g_TkMn2WShopCompareAbilitiesPos0);
    seq_pos(c, g_TkMn2WShopSeqPosWshabplt, g_TkMn2WShopCompareAbilitiesPos1);
    seq_pos(c, g_TkMn2WShopSeqPosWgokeiw, g_TkMn2WShopGokeiwPos);
    seq_pos(c, g_TkMn2WShopSeqPosWsobiplt, g_TkMn2WShopBuySellWeaponOfs);
    seq_pos(c, g_TkMn2WShopSeqPosGomojiplt2, g_TkMn2WShopBuySellGilPlatePos);
    seq_pos(c, g_TkMn2WShopSeqPosWgilshape1, g_TkMn2WShopBuySellGilShapeOfs1);
    seq_pos(c, g_TkMn2WShopSeqPosWgilshape2, g_TkMn2WShopBuySellGilShapeOfs2);
    seq_pos(c, g_TkMn2WShopSeqPosWgil1, g_TkMn2WShopBuySellPriceOfs);
    seq_pos(c, g_TkMn2WShopSeqPosWgil2, g_TkMn2WShopBuySellRemainGilOfs);
    let v = seq_color(c, g_TkMn2WShopSeqColWgokeiw);
    c.set_int(g_TkMn2WShopGokeiwColor, v);
    let v = seq_color(c, g_TkMn2WShopSeqColWgilshape1);
    c.set_int(g_TkMn2WShopGilShapeColor1, v);
    let v = seq_color(c, g_TkMn2WShopSeqColWgilshape2);
    c.set_int(g_TkMn2WShopGilShapeColor2, v);
    let v = seq_color(c, g_TkMn2WShopSeqColWshplt1);
    c.set_int(g_TkMn2WShopPlateColor0, v);
    let v = seq_color(c, g_TkMn2WShopSeqColWshplt2);
    c.set_int(g_TkMn2WShopPlateColor1, v);
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMn2WShopComparePlate.into(),
            g_TkMn2WShopSeqRectWshplt.into(),
            g_TkMn2WShopSeqColWshplt1.into(),
            g_TkMn2WShopSeqColWshplt2.into(),
            0xd8i32.into(),
            0xd9i32.into(),
        ],
    );
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMn2WShopBuySellPlate.into(),
            g_TkMn2WShopSeqRectWgokei.into(),
            g_TkMn2WShopSeqColMssgwind0.into(),
            g_TkMn2WShopSeqColMssgwind1.into(),
            0i32.into(),
            0i32.into(),
        ],
    );
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[
            g_TkMn2WShopBuySellItemPlate.into(),
            g_TkMn2WShopSeqRectWgokeiw.into(),
            g_TkMn2WShopSeqColWgokeiw.into(),
            g_TkMn2WShopSeqColWgokeiw.into(),
            0i32.into(),
            0i32.into(),
        ],
    );
    let y = i16_at(c, g_TkMn2WShopPanelPos + point::Y) + 0x30;
    c.set_u16(g_TkMn2WShopPanelPos + point::Y, y as u16);
}

pub fn menu_wshop_init_cursor(c: &mut Ctx, t: u32) {
    let mut i: i32 = 0;
    while i < u16_at(c, t + task::ITEM_COUNT) {
        if u8_at(c, row_at(i) + row::B3) != 0 {
            break;
        }
        i += 1;
    }
    if i == u16_at(c, t + task::ITEM_COUNT) {
        i = 0;
    }
    c.set_u16(t + task::SELECTION, i as u16);
    let first = i - u16_at(c, t + task::EXTENT) / 2;
    c.set_u16(t + task::FIRST_ROW, first as u16);
    if i16_at(c, t + task::FIRST_ROW) >= u16_at(c, t + task::ITEM_COUNT) - u16_at(c, t + task::EXTENT) {
        let v = u16_at(c, t + task::ITEM_COUNT) - u16_at(c, t + task::EXTENT);
        c.set_u16(t + task::FIRST_ROW, v as u16);
    }
    if i16_at(c, t + task::FIRST_ROW) < 0 {
        c.set_u16(t + task::FIRST_ROW, 0);
    }
    let fr = i16_at(c, t + task::FIRST_ROW);
    c.set_u16(t + task::TARGET_ROW, fr as u16);
}

pub fn menu_wshop_equip_loss(c: &mut Ctx, a0: i32) -> i32 {
    with_stack(c, 4, |c, buf| {
        let p = call::<u32>(c, F_MsGetSaveWeapon, &[a0.into(), buf.into()]);
        let b4 = u8_at(c, p + save::OWNER);
        let b5 = u8_at(c, p + save::KIND);
        let old_hp = call::<i32>(c, F_TkMenuGetHP, &[b4.into()]);
        let old_mp = call::<i32>(c, F_TkMenuGetMP, &[b4.into()]);
        let b2d2e = if b5 != 0 {
            call::<i32>(c, F_TkMenuGetArmor, &[b4.into()])
        } else {
            call::<i32>(c, F_TkMenuGetWeapon, &[b4.into()])
        };
        call::<()>(c, F_MsEquipSaveWeapon, &[b4.into(), b5.into(), a0.into()]);
        call::<()>(c, F_TkMsSetSaveParam, &[b4.into()]);
        let mut r = 0;
        let hp = call::<i32>(c, F_TkMenuGetHP, &[b4.into()]);
        if hp < old_hp {
            r |= 1;
        }
        let mp = call::<i32>(c, F_TkMenuGetMP, &[b4.into()]);
        if mp < old_mp {
            r |= 2;
        }
        call::<()>(c, F_MsEquipSaveWeapon, &[b4.into(), b5.into(), b2d2e.into()]);
        call::<()>(c, F_TkMsSetSaveParam, &[b4.into()]);
        call::<()>(c, F_TkMenuSetHP, &[b4.into(), old_hp.into()]);
        call::<()>(c, F_TkMenuSetMP, &[b4.into(), old_mp.into()]);
        r
    })
}

pub fn menu_wshop_equip_bought(c: &mut Ctx, a0: i32) {
    with_stack(c, 4, |c, buf| {
        let p = call::<u32>(c, F_MsGetSaveWeapon, &[a0.into(), buf.into()]);
        let b5 = u8_at(c, p + save::KIND);
        let b4 = u8_at(c, p + save::OWNER);
        if b5 != 0 {
            call::<i32>(c, F_TkMenuGetArmor, &[b4.into()]);
        } else {
            call::<i32>(c, F_TkMenuGetWeapon, &[b4.into()]);
        }
        call::<()>(c, F_MsEquipSaveWeapon, &[b4.into(), b5.into(), a0.into()]);
        call::<()>(c, F_TkMsSetSaveParam, &[b4.into()]);
    });
}

pub fn menu_wshop_get_record(c: &mut Ctx, a: i32) -> u32 {
    let table = c.word(g_MenuWShopWeaponTable);
    call::<u32>(c, F_TkMn2GetExcelData, &[(a & 0xFFF).into(), table.into()])
}

pub fn menu_draw_weapon_abilities(c: &mut Ctx, x: i32, y: i32, w: u32) {
    let mut i: i32 = 0;
    let mut cy = y;
    while i < u8_at(c, w + save::SLOTS) {
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), cy.into(), 0x10i32.into()]);
        let sx = x + i16_at(c, g_TkMenuWeaponAbilityIconOfs) + 0x58;
        let sy = cy + i16_at(c, g_TkMenuWeaponAbilityIconOfs + 2);
        call::<()>(c, F_TkMn2DrawShapeXY, &[sx.into(), sy.into(), 0xD7i32.into()]);
        cy += 0x20;
        i += 1;
    }
    cy = y;
    i = 0;
    while i < 4 {
        let abil = u16_at(c, w + save::ABILITIES + (i as u32) * 2);
        if abil != 0 && abil != 0xFF {
            call::<()>(c, F_TkMenuDrawMenuAbility, &[abil.into(), x.into(), cy.into(), 0i32.into()]);
        }
        cy += 0x20;
        i += 1;
    }
}

pub fn menu_wshop_draw_compare(c: &mut Ctx, t: u32, is_buy: i32) {
    if (c.int(g_MenuWShopStockOwner) as u32) >= 7 {
        return;
    }
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    let list = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    with_stack(c, 8, |c, bufs| {
        let cur = if is_buy != 0 {
            let id = stock_id(c, list, i16_at(c, t + task::SELECTION));
            menu_wshop_get_record(c, id)
        } else {
            let id = u16_at(c, row_at(i16_at(c, t + task::SELECTION)));
            call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), bufs.into()])
        };
        let owner = c.int(g_MenuWShopStockOwner);
        let eq_idx = if u8_at(c, cur + save::KIND) != 0 {
            call::<i32>(c, F_TkMenuGetArmor, &[owner.into()])
        } else {
            call::<i32>(c, F_TkMenuGetWeapon, &[owner.into()])
        };
        let eq = if eq_idx != 0xFF {
            call::<u32>(c, F_MsGetSaveWeapon, &[eq_idx.into(), bufs.wrapping_add(4).into()])
        } else {
            0
        };
        draw_compare_panel(c, eq, cur);
    });
}

pub fn menu_shop_weapon_price(c: &mut Ctx, w: u32) -> i32 {
    let slots = u8_at(c, w + save::SLOTS);
    let mut empty = slots;
    let mut sum: i32 = 0;
    for i in 0..slots {
        let abil = u16_at(c, w + save::ABILITIES + (i as u32) * 2);
        if abil != 0xFF && abil != 0 {
            let table = c.word(g_MenuWShopAbilityPriceTable);
            let e = call::<u32>(c, F_TkMn2GetExcelData, &[(abil & 0xFFF).into(), table.into()]);
            empty -= 1;
            let gil = c.int(e + price::GIL);
            sum = sum.wrapping_add(gil);
        }
    }
    if empty < 0 {
        empty = 0;
    }
    let base = call::<i32>(c, F_AbmapScaledLevelValue, &[sum.into(), slots.into(), empty.into()]);
    let ratio = call::<i32>(c, F_Get_g_AtelShopRatio, &[]);
    let mut value = base.wrapping_mul(ratio).wrapping_div(100);
    if value == 0 {
        value = 1;
    }
    value
}

pub fn menu_shop_weapon_sell_price(c: &mut Ctx, w: u32) -> i32 {
    let slots = u8_at(c, w + save::SLOTS);
    let mut empty = slots;
    let mut sum: i32 = 0;
    for i in 0..slots {
        let abil = u16_at(c, w + save::ABILITIES + (i as u32) * 2);
        if abil != 0xFF && abil != 0 {
            let table = c.word(g_MenuWShopAbilityPriceTable);
            let e = call::<u32>(c, F_TkMn2GetExcelData, &[(abil & 0xFFF).into(), table.into()]);
            empty -= 1;
            let gil = c.int(e + price::GIL);
            sum = sum.wrapping_add(gil);
        }
    }
    let rest = if empty < 0 { 0 } else { empty };
    let level = call::<i32>(c, F_AbmapScaledLevelValue, &[sum.into(), slots.into(), rest.into()]);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let mut value = call::<i32>(c, F_NkzGetWeaponSellPrice, &[shop_id.into(), level.into()]);
    let flags = u8_at(c, w + save::FLAGS);
    if (flags >> 2) & 1 != 0 || (flags >> 3) & 1 != 0 || flags & 1 != 0 {
        value = 0;
    }
    value
}

pub fn menu_wshop_can_afford(c: &mut Ctx, weapon: u32) -> i32 {
    if c.int(g_MenuWShopHasEmptyWeapon) == 0 {
        return 0;
    }
    let value = menu_shop_weapon_price(c, weapon);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    (gil >= value) as i32
}

pub fn menu_wshop_stock_window_ctrl(c: &mut Ctx, t: u32) {
    c.set_int(g_MenuWShopStockOwner, -1);
    if via_i8(c, g_TkMenuSubCmdWindow0, task::SELECTION_STEP) > 0
        && via_i16(c, g_TkMenuSubCmdWindow0, task::SELECTION) != 2
    {
        call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
        if i16_at(c, t + task::SELECTION) >= 0 {
            let table = c.word(g_MenuWShopStockTable);
            let shop_id = c.int(g_TkMenuWShopShopId);
            let list = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
            let id = stock_id(c, list, i16_at(c, t + task::SELECTION));
            let rec = menu_wshop_get_record(c, id);
            let owner = u8_at(c, rec + save::OWNER);
            c.set_int(g_MenuWShopStockOwner, owner);
        }
    }
}

pub fn menu_wshop_draw_buy_row(c: &mut Ctx, list: u32, x: i32, y: i32, index: i32, fixed: i32, stock: u32) {
    let mut y = y;
    if fixed == 0 {
        y -= i16_at(c, list + task::TRANSITION) / 128;
    }
    if index >= 0 && index < u16_at(c, list + task::ITEM_COUNT) {
        let weapon = menu_wshop_get_record(c, stock_id(c, stock, index));
        let value = menu_shop_weapon_price(c, weapon);
        draw_row_frame(c, x, y);
        draw_row_price(c, x, y, value);
        let afford = menu_wshop_can_afford(c, weapon);
        let not_afford = (afford == 0) as i32;
        call::<()>(c, F_TkMn2DrawMenuWeapon2, &[weapon.into(), x.into(), y.into(), not_afford.into()]);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
    }
}

pub fn menu_wshop_draw_buy_rows(c: &mut Ctx, a: u32, b: i32, first: i32, x: i32, y: i32, d: u32) {
    let x = x + i16_at(c, g_TkMn2WShopListOfs + point::X);
    let mut y = y + i16_at(c, g_TkMn2WShopListOfs + point::Y);
    for i in -1..10 {
        menu_wshop_draw_buy_row(c, a, x, y, i + first, b, d);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y += 32;
    }
}

pub fn menu_wshop_draw_buy_list_cursor(c: &mut Ctx, t: u32, x: i32, y: i32) {
    draw_list_cursor(c, t, x, y);
}

pub fn menu_wshop_draw_buy_list(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    let ids = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    let y = i16_at(c, g_TkMn2WShopListOfs + point::Y);
    if i16_at(c, t + task::FIRST_ROW) == i16_at(c, t + task::TARGET_ROW) {
        scissor_wipe(c, y, 0, t);
        let first = i16_at(c, t + task::FIRST_ROW);
        menu_wshop_draw_buy_rows(c, t, 0, first, 0, -0x20, ids);
    } else {
        scissor_wipe(c, y, 1, t);
        let first = i16_at(c, t + task::FIRST_ROW);
        menu_wshop_draw_buy_rows(c, t, 1, first, 0, -0x20, ids);
        scissor_wipe(c, y, 2, t);
        let target = i16_at(c, t + task::TARGET_ROW);
        let off = scroll_offset(c, t);
        menu_wshop_draw_buy_rows(c, t, 2, target, 0, off, ids);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    if via_i8(c, g_TkMenuSubCmdWindow0, task::SELECTION_STEP) > 0 {
        draw_list_cursor(c, t, 0, 0);
    }
    draw_scroll_bar(c, t);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_wshop_list_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_wshop_open_list_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_u8(t + task::LAYER, 3);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let count = c.u16(g_TkMenuWShopCount);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, F_MenuWShop_StockWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuWShop_DrawBuyList);
    c.set_word(t + task::CAN_CLOSE, F_MenuWShop_ListWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, count);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u8(t + task::SELECTION_STEP, 0xFF);
    c.set_int(t + task::STATE, 0);
    c.set_u16(t + task::EXTENT, 9);
    c.set_word(g_MenuWShopListWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_wshop_close_sub_window0(c: &mut Ctx) {
    close_window(c, g_MenuWShopListWindow);
}

pub fn menu_wshop_sub_window1_ctrl(c: &mut Ctx, t: u32) {
    c.set_int(g_MenuWShopStockOwner, -1);
    if via_i8(c, g_TkMenuSubCmdWindow0, task::SELECTION_STEP) > 0
        && via_i16(c, g_TkMenuSubCmdWindow0, task::SELECTION) != 2
    {
        call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
        let sel = i16_at(c, t + task::SELECTION);
        if sel >= 0 {
            let id = u16_at(c, row_at(sel));
            if id != 0 {
                let (occupied, owner) = with_stack(c, 16, |c, buf| {
                    let r = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), buf.into()]);
                    (u8_at(c, r + save::OCCUPIED), u8_at(c, r + save::OWNER))
                });
                if occupied != 0 {
                    c.set_int(g_MenuWShopStockOwner, owner);
                }
            }
        }
    }
}

pub fn menu_wshop_draw_sell_row(c: &mut Ctx, list: u32, x: i32, y: i32, index: i32, fixed: i32, _unused: u32) {
    let mut y = y;
    if fixed == 0 {
        y -= i16_at(c, list + task::TRANSITION) / 128;
    }
    if index >= 0 && index < u16_at(c, list + task::ITEM_COUNT) {
        let entry = row_at(index);
        draw_row_frame(c, x, y);
        let id = u16_at(c, entry + row::ID);
        if id != 0 {
            with_stack(c, 4, |c, count| {
                let weapon = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), count.into()]);
                let value = menu_shop_weapon_sell_price(c, weapon);
                draw_row_price(c, x, y, value);
                let not_b3 = (u8_at(c, entry + row::B3) == 0) as i32;
                call::<()>(c, F_TkMn2DrawMenuWeapon2, &[weapon.into(), x.into(), y.into(), not_b3.into()]);
            });
        }
    }
}

pub fn menu_wshop_draw_sell_rows(c: &mut Ctx, a: u32, b: i32, first: i32, x: i32, y: i32, d: u32) {
    let x = x + i16_at(c, g_TkMn2WShopListOfs + point::X);
    let mut y = y + i16_at(c, g_TkMn2WShopListOfs + point::Y);
    for i in -1..10 {
        menu_wshop_draw_sell_row(c, a, x, y, i + first, b, d);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y += 32;
    }
}

pub fn menu_wshop_draw_sell_list_cursor(c: &mut Ctx, t: u32, x: i32, y: i32) {
    draw_list_cursor(c, t, x, y);
}

pub fn menu_wshop_draw_sell_list(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    let ids = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    let y = i16_at(c, g_TkMn2WShopListOfs + point::Y);
    if i16_at(c, t + task::FIRST_ROW) == i16_at(c, t + task::TARGET_ROW) {
        scissor_wipe(c, y, 0, t);
        let first = i16_at(c, t + task::FIRST_ROW);
        menu_wshop_draw_sell_rows(c, t, 0, first, 0, -0x20, ids);
    } else {
        scissor_wipe(c, y, 1, t);
        let first = i16_at(c, t + task::FIRST_ROW);
        menu_wshop_draw_sell_rows(c, t, 1, first, 0, -0x20, ids);
        scissor_wipe(c, y, 2, t);
        let target = i16_at(c, t + task::TARGET_ROW);
        let off = scroll_offset(c, t);
        menu_wshop_draw_sell_rows(c, t, 2, target, 0, off, ids);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    if via_i8(c, g_TkMenuSubCmdWindow0, task::SELECTION_STEP) > 0 {
        draw_list_cursor(c, t, 0, 0);
    }
    draw_scroll_bar(c, t);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_wshop_sub_window1_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_wshop_sub_window1_selection_check(c: &mut Ctx, _window: u32, idx: i32, _action: i32) -> i32 {
    (u16_at(c, row_at(idx) + row::ID) != 0) as i32
}

pub fn menu_wshop_open_sub_window1(c: &mut Ctx) {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    init_checked_window(
        c,
        t,
        F_MenuWShop_SubWindow1Ctrl,
        F_MenuWShop_DrawSellList,
        F_MenuWShop_SubWindow1CanClose,
        F_MenuWShop_SubWindow1SelectionCheck,
        3,
    );
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let count = call::<i32>(c, F_TkMn2GetListCount, &[]);
    c.set_u16(t + task::ITEM_COUNT, count as u16);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u8(t + task::SELECTION_STEP, 0xFF);
    c.set_int(t + task::STATE, 0);
    c.set_u16(t + task::EXTENT, 9);
    c.set_word(g_MenuWShopSubWindow1, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    menu_wshop_init_cursor(c, t);
}

pub fn menu_wshop_close_sub_window1(c: &mut Ctx) {
    close_window(c, g_MenuWShopSubWindow1);
}

pub fn menu_wshop_buy_confirm_ctrl(c: &mut Ctx, o: u32) {
    let price = c.int(o + shop::PRICE);
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    // The quotient is computed as in C but never used; a zero divisor is not evaluated.
    let _quotient = if price != 0 { gil.wrapping_div(price) } else { 0 };
    let mut st = c.int(o + task::STATE);
    loop {
        match st {
            0 | 1 => {
                if st == 0 {
                    c.set_int(o + task::STATE, 1);
                }
                st = 2;
            }
            2 => {
                open_confirm(c, o, 0x1B);
                st = 3;
            }
            3 => match confirm_answer(c) {
                Some(next) => st = next,
                None => return,
            },
            4 => {
                call::<()>(c, F_SndSepPlaySimple, &[0x8000_000Eu32.into()]);
                let item = c.word(o + shop::ITEM);
                let slot = call::<i32>(c, F_MsAddEquipment, &[item.into()]);
                c.set_int(g_TkMenuWShopBoughtSlot, slot);
                let cost = c.int(o + shop::PRICE);
                call::<i32>(c, F_MsPayGIL, &[cost.into()]);
                c.set_u8(o + task::SELECTION_STEP, 1);
                c.set_int(o + task::STATE, 5);
                return;
            }
            6 => {
                c.set_u8(o + task::SELECTION_STEP, 0xFF);
                c.set_int(o + task::STATE, 7);
                return;
            }
            _ => return,
        }
    }
}

pub fn menu_wshop_draw_buy_panel(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let x = i16_at(c, g_TkMn2WShopPanelPos + point::X);
    let y = i16_at(c, g_TkMn2WShopPanelPos + point::Y);
    let item = c.word(t + shop::ITEM);
    let cost = c.int(t + shop::PRICE);
    let gil = c.int(t + shop::GIL);
    call::<()>(
        c,
        F_TkMn2WeaponBuySellWindow,
        &[x.into(), y.into(), item.into(), cost.into(), gil.into()],
    );
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_wshop_sub_window2_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_wshop_open_sub_window2(c: &mut Ctx, src: u32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    let tbl = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    c.set_word(t + task::UPDATE, F_MenuWShop_BuyConfirmCtrl);
    c.set_word(t + task::DRAW, F_MenuWShop_DrawBuyPanel);
    c.set_u8(t + task::LAYER, 4);
    c.set_word(t + shop::SOURCE, src);
    c.set_word(t + task::CAN_CLOSE, F_MenuWShop_SubWindow2CanClose);
    let sel = i16_at(c, src + task::SELECTION);
    let rec = menu_wshop_get_record(c, stock_id(c, tbl, sel));
    c.set_word(t + shop::ITEM, rec);
    let item = c.word(t + shop::ITEM);
    let value = menu_shop_weapon_price(c, item);
    c.set_int(t + shop::PRICE, value);
    c.set_int(t + shop::OWNED, 1);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    c.set_int(t + shop::GIL, gil);
    c.set_u16(t + task::SELECTION, 1);
    c.set_word(g_MenuWShopBuyWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_wshop_close_sub_window2(c: &mut Ctx) {
    close_window(c, g_MenuWShopBuyWindow);
}

pub fn menu_wshop_sell_confirm_ctrl(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let mut st = c.int(o + task::STATE);
    loop {
        match st {
            0 => {
                c.set_int(o + task::STATE, 1);
                return;
            }
            1 => {
                st = 2;
            }
            2 => {
                let inv = c.int(o + shop::INVENTORY_INDEX);
                let name = with_stack(c, 4, |c, buf| {
                    call::<u32>(c, F_MsGetSaveWeapon, &[inv.into(), buf.into()]);
                    c.word(buf)
                });
                call::<u32>(c, F_strcpy, &[g_TkMenuWShopSellNameBuf.into(), name.into()]);
                call::<()>(
                    c,
                    F_TkMn2SetMacroParam,
                    &[0i32.into(), 0i32.into(), g_TkMenuWShopSellNameBuf.into()],
                );
                open_confirm(c, o, 0x29);
                st = 3;
            }
            3 => match confirm_answer(c) {
                Some(next) => st = next,
                None => return,
            },
            4 => {
                c.set_u8(o + task::SELECTION_STEP, 1);
                c.set_int(o + task::STATE, 5);
                return;
            }
            6 => {
                c.set_u8(o + task::SELECTION_STEP, 0xFF);
                c.set_int(o + task::STATE, 7);
                return;
            }
            _ => return,
        }
    }
}

pub fn menu_wshop_draw_sell_panel(c: &mut Ctx, t: u32) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let x = i16_at(c, g_TkMn2WShopPanelPos + point::X);
    let y = i16_at(c, g_TkMn2WShopPanelPos + point::Y);
    let item = c.word(t + shop::ITEM);
    let cost = c.int(t + shop::PRICE).wrapping_neg();
    let gil = c.int(t + shop::GIL);
    call::<()>(
        c,
        F_TkMn2WeaponBuySellWindow,
        &[x.into(), y.into(), item.into(), cost.into(), gil.into()],
    );
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_wshop_sub_window3_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_wshop_open_sub_window3(c: &mut Ctx, src: u32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    let id = u16_at(c, row_at(i16_at(c, src + task::SELECTION)));
    c.set_word(t + shop::SOURCE, src);
    c.set_word(t + task::UPDATE, F_MenuWShop_SellConfirmCtrl);
    c.set_word(t + task::DRAW, F_MenuWShop_DrawSellPanel);
    c.set_word(t + task::CAN_CLOSE, F_MenuWShop_SubWindow3CanClose);
    c.set_u8(t + task::LAYER, 4);
    let item = with_stack(c, 4, |c, pos| call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), pos.into()]));
    c.set_word(t + shop::ITEM, item);
    let value = menu_shop_weapon_sell_price(c, item);
    c.set_int(t + shop::PRICE, value);
    c.set_int(t + shop::OWNED, 1);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    c.set_int(t + shop::GIL, gil);
    c.set_int(t + shop::INVENTORY_INDEX, id);
    c.set_u16(t + task::SELECTION, 1);
    c.set_word(g_MenuWShopSellWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn menu_wshop_close_sub_window3(c: &mut Ctx) {
    close_window(c, g_MenuWShopSellWindow);
}

pub fn tk_mn2_refresh_weapon_shop_sell(c: &mut Ctx) {
    call::<()>(c, F_TkMn2RefreshList, &[0x13i32.into()]);
}

pub fn tk_mn2_refresh_weapon_shop_sell2(c: &mut Ctx) {
    call::<()>(c, F_TkMn2RefreshList, &[0x15i32.into()]);
}

pub fn menu_wshop_init_list(c: &mut Ctx) {
    let shop_id = c.int(g_TkMenuWShopShopId);
    let table = c.word(g_MenuWShopStockTable);
    let list = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    with_stack(c, 8, |c, slots| {
        let count_at = slots;
        let buf_at = slots + 4;
        let mut ids = call::<u32>(
            c,
            F_MsGetSaveWeaponList,
            &[(-1i32).into(), (-1i32).into(), 0i32.into(), count_at.into()],
        );
        c.set_int(g_MenuWShopHasEmptyWeapon, 0);
        let mut i: i32 = 0;
        while i < c.int(count_at) {
            let id = u16_at(c, ids);
            let rec = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), buf_at.into()]);
            if u8_at(c, rec + save::OCCUPIED) == 0 {
                c.set_int(g_MenuWShopHasEmptyWeapon, 1);
                break;
            }
            i += 1;
            ids = ids.wrapping_add(2);
        }
    });
    let mut i: i32 = 0;
    while i < 16 {
        let id = stock_id(c, list, i);
        if id == 0 {
            break;
        }
        let w = menu_wshop_get_record(c, id);
        c.set_u8(w + save::EQUIPPED_BY, 0xFF);
        call::<()>(c, F_MsSetWeaponName, &[w.into()]);
        i += 1;
    }
    c.set_int(g_TkMenuWShopCount, i);
}

pub fn menu_wshop_restart_list_window(c: &mut Ctx) {
    if c.word(g_MenuWShopListWindow) != 0 {
        let w = c.word(g_MenuWShopListWindow);
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
        let t = c.word(g_MenuWShopListWindow);
        c.set_int(t + task::STATE, 0);
        c.set_u8(t + task::SELECTION_STEP, 0);
    }
}

pub fn menu_wshop_clamp_sub_window1(c: &mut Ctx) {
    let g = g_MenuWShopSubWindow1;
    if c.word(g) == 0 {
        return;
    }
    let t = c.word(g);
    if i16_at(c, t + task::SELECTION) >= u16_at(c, t + task::ITEM_COUNT) {
        let v = u16_at(c, t + task::ITEM_COUNT) - 1;
        c.set_u16(t + task::SELECTION, v as u16);
    }
    if i16_at(c, t + task::SELECTION) < i16_at(c, t + task::FIRST_ROW) {
        let v = i16_at(c, t + task::SELECTION);
        c.set_u16(t + task::FIRST_ROW, v as u16);
    }
    if i16_at(c, t + task::SELECTION) >= i16_at(c, t + task::FIRST_ROW) + u16_at(c, t + task::EXTENT) {
        let v = i16_at(c, t + task::SELECTION) - u16_at(c, t + task::EXTENT) - 1;
        c.set_u16(t + task::FIRST_ROW, v as u16);
        if i16_at(c, t + task::FIRST_ROW) < 0 {
            c.set_u16(t + task::FIRST_ROW, 0);
        }
    }
    let target = i16_at(c, t + task::FIRST_ROW);
    c.set_u16(t + task::TARGET_ROW, target as u16);
    let w = c.word(g);
    call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    let t2 = c.word(g);
    c.set_int(t2 + task::STATE, 0);
    c.set_u8(t2 + task::SELECTION_STEP, 0);
}

pub fn menu_wshop_sub_window4_ctrl_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_wshop_sub_window4_draw(c: &mut Ctx, _window: u32) {
    let n = call::<i32>(c, F_MsGetGIL, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    let x = i16_at(c, g_TkMn2WShopOwnerFacePos + point::X);
    let y = i16_at(c, g_TkMn2WShopOwnerFacePos + point::Y);
    let owner = c.int(g_MenuWShopStockOwner);
    call::<i32>(c, F_TkMn2DrawChrSmallPlate, &[x.into(), y.into(), owner.into()]);
    if c.word(g_MenuWShopListWindow) != 0 {
        let t = c.word(g_MenuWShopListWindow);
        menu_wshop_draw_compare(c, t, 1);
    } else if c.word(g_MenuWShopSubWindow1) != 0 {
        let t = c.word(g_MenuWShopSubWindow1);
        menu_wshop_draw_compare(c, t, 0);
    }
    let gx = i16_at(c, g_TkMn2IShopGilPlatePos);
    let gy = i16_at(c, g_TkMn2IShopGilPlatePos + 2);
    call::<()>(c, F_TkMn2DrawGillPlate, &[gx.into(), gy.into(), n.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_wshop_sub_window4_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_wshop_close_sub_window4(c: &mut Ctx) {
    close_window(c, g_TkMenuWShopSubWindow4);
}

pub fn menu_wshop_open_sub_window4(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_u8(t + task::LAYER, 1);
    c.set_word(t + task::UPDATE, F_MenuWShop_SubWindow4CtrlNop);
    c.set_word(t + task::DRAW, F_MenuWShop_SubWindow4Draw);
    c.set_word(t + task::CAN_CLOSE, F_MenuWShop_SubWindow4CanClose);
    c.set_word(g_TkMenuWShopSubWindow4, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

/// Checks whether the selected weapon can be bought, with sound. Returns the next state of TkMenuCtrlWShop.
fn menu_wshop_buy_selected(c: &mut Ctx) -> i32 {
    let table = c.word(g_MenuWShopStockTable);
    let shop_id = c.int(g_TkMenuWShopShopId);
    let p = call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()]);
    let sel = via_i16(c, g_MenuWShopListWindow, task::SELECTION);
    let weapon = menu_wshop_get_record(c, stock_id(c, p, sel));
    if menu_wshop_can_afford(c, weapon) != 0 {
        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
        return 0xD;
    }
    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
    0xF
}

pub fn tk_menu_ctrl_wshop(c: &mut Ctx, t: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let st_p = t + sub1c::F1C;
    let mut st = c.int(st_p);
    loop {
        match st {
            0 => {
                let size0 = call::<i32>(c, F_TkCdSize, &[0x2Fi32.into(), 0i32.into()]);
                c.set_int(g_TkMenuWShopPart0Size, size0);
                let size2 = call::<i32>(c, F_TkCdSize, &[0x2Fi32.into(), 2i32.into()]);
                c.set_int(g_TkMenuWShopPart2Size, size2);
                let size4 = call::<i32>(c, F_TkCdSize, &[0x2Fi32.into(), 4i32.into()]);
                c.set_int(g_TkMenuWShopPart4Size, size4);
                let abil = call::<u32>(c, F_TOMenuGetAbilitymapWorkAdrs_thunk, &[]);
                c.set_word(g_MenuWShopAbilityPriceTable, abil);
                let part0 = c.int(g_TkMenuWShopPart0Size);
                let stock_table = abil.wrapping_add(round_up64(part0));
                c.set_word(g_MenuWShopStockTable, stock_table);
                let part2 = c.int(g_TkMenuWShopPart2Size);
                let weapon_table = stock_table.wrapping_add(round_up64(part2));
                c.set_word(g_MenuWShopWeaponTable, weapon_table);
                c.set_int(st_p, 1);
                return;
            }
            1 => {
                if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
                    return;
                }
                let table = c.word(g_MenuWShopAbilityPriceTable);
                read_nb(c, 0x2F, 0, table);
                c.set_int(st_p, 2);
                return;
            }
            2 => {
                if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
                    return;
                }
                c.set_int(st_p, 3);
                st = 3;
            }
            3 => {
                let table = c.word(g_MenuWShopStockTable);
                read_nb(c, 0x2F, 2, table);
                c.set_int(st_p, 4);
                return;
            }
            4 => {
                if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
                    return;
                }
                c.set_int(st_p, 5);
                st = 5;
            }
            5 => {
                let table = c.word(g_MenuWShopWeaponTable);
                read_nb(c, 0x2F, 4, table);
                c.set_int(st_p, 6);
                return;
            }
            6 => {
                if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
                    return;
                }
                menu_wshop_init_list(c);
                tk_mn2_refresh_weapon_shop_sell(c);
                call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[(-0x10i32).into()]);
                menu_wshop_open_command_window(c);
                c.set_int(st_p, 7);
                st = 7;
            }
            7 => {
                if call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) > 0 {
                    return;
                }
                c.set_int(st_p, 9);
                st = 9;
            }
            8 => {
                call::<()>(c, F_TkMenuRestartSubCmdWindow2, &[]);
                c.set_int(st_p, 9);
                st = 9;
            }
            9 => {
                match via_i16(c, g_TkMenuSubCmdWindow0, task::SELECTION) {
                    0 => {
                        if c.word(g_MenuWShopListWindow) == 0 {
                            menu_wshop_open_list_window(c);
                        }
                        menu_wshop_close_sub_window1(c);
                    }
                    1 => {
                        if c.word(g_MenuWShopSubWindow1) == 0 {
                            menu_wshop_open_sub_window1(c);
                        }
                        menu_wshop_close_sub_window0(c);
                    }
                    _ => {}
                }
                let step = via_i8(c, g_TkMenuSubCmdWindow0, task::SELECTION_STEP);
                if step < 0 {
                    c.set_int(st_p, 0x22);
                    st = 0x22;
                    continue;
                }
                if step == 0 {
                    return;
                }
                match via_i16(c, g_TkMenuSubCmdWindow0, task::SELECTION) {
                    0 => c.set_int(st_p, 0xA),
                    1 => c.set_int(st_p, 0x17),
                    2 => {
                        c.set_int(st_p, 0x22);
                        st = 0x22;
                        continue;
                    }
                    _ => c.set_int(st_p, 8),
                }
                return;
            }
            0xA | 0xB => {
                menu_wshop_restart_list_window(c);
                c.set_int(st_p, 0xC);
                return;
            }
            0xC => {
                let step = via_i8(c, g_MenuWShopListWindow, task::SELECTION_STEP);
                if step < 0 {
                    c.set_int(st_p, 0xE);
                    return;
                }
                if step != 0 {
                    st = menu_wshop_buy_selected(c);
                    continue;
                }
                return;
            }
            0xD => {
                c.set_int(st_p, 0x11);
                return;
            }
            0xF => {
                let msg = if c.int(g_MenuWShopHasEmptyWeapon) != 0 {
                    main_mes(c, 0x1A)
                } else {
                    main_mes(c, 0x19)
                };
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[msg.into(), 0u32.into(), 0u32.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 4);
                c.set_int(st_p, 0x10);
                return;
            }
            0x10 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && i8_at(c, yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st_p, 0xB);
                }
                return;
            }
            0x11 => {
                let list = c.word(g_MenuWShopListWindow);
                menu_wshop_open_sub_window2(c, list);
                c.set_int(st_p, 0x12);
                return;
            }
            0x12 => {
                let step = via_i8(c, g_MenuWShopBuyWindow, task::SELECTION_STEP);
                if step < 0 {
                    st = 0x14;
                    continue;
                }
                if step != 0 {
                    st = 0x13;
                    continue;
                }
                return;
            }
            0x13 => {
                menu_wshop_close_sub_window2(c);
                menu_wshop_init_list(c);
                tk_mn2_refresh_weapon_shop_sell(c);
                c.set_int(st_p, 0x15);
                return;
            }
            0x14 => {
                menu_wshop_close_sub_window2(c);
                c.set_int(st_p, 0xB);
                return;
            }
            0x15 => {
                let slot = c.int(g_TkMenuWShopBoughtSlot);
                let r = menu_wshop_equip_loss(c, slot);
                let m1 = main_mes(c, 0x1C);
                let m2 = main_mes(c, 0x1D);
                let msg_id = match r {
                    1 => 0x31,
                    2 => 0x32,
                    3 => 0x33,
                    _ => 0x28,
                };
                let msg = main_mes(c, msg_id);
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[msg.into(), m1.into(), m2.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 5);
                c.set_u8(yn + task::PLAY_SOUND, 0);
                c.set_int(st_p, 0x16);
                return;
            }
            0x16 => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if i8_at(c, yn + task::SELECTION_STEP) < 0 {
                    menu_wshop_init_list(c);
                    tk_mn2_refresh_weapon_shop_sell(c);
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st_p, 0xB);
                    return;
                }
                if i8_at(c, yn + task::SELECTION_STEP) != 0 {
                    let sel = i16_at(c, yn + task::SELECTION);
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    if sel == 0 {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0038u32.into()]);
                        let slot = c.int(g_TkMenuWShopBoughtSlot);
                        menu_wshop_equip_bought(c, slot);
                    } else {
                        call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    }
                    menu_wshop_init_list(c);
                    tk_mn2_refresh_weapon_shop_sell(c);
                    c.set_int(st_p, 0xB);
                }
                return;
            }
            0x18 => {
                menu_wshop_init_list(c);
                tk_mn2_refresh_weapon_shop_sell(c);
                st = 0x17;
            }
            0x17 => {
                menu_wshop_clamp_sub_window1(c);
                c.set_int(st_p, 0x19);
                return;
            }
            0x19 => {
                let step = via_i8(c, g_MenuWShopSubWindow1, task::SELECTION_STEP);
                if step < 0 {
                    c.set_int(st_p, 0x1B);
                    return;
                }
                if step != 0 {
                    st = 0x1A;
                    continue;
                }
                return;
            }
            0x1A => {
                let sel = via_i16(c, g_MenuWShopSubWindow1, task::SELECTION);
                let b = u8_at(c, row_at(sel) + row::B3);
                if b == 0 {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0003u32.into()]);
                    c.set_int(st_p, 0x1C);
                } else {
                    call::<()>(c, F_SndSepPlaySimple, &[0x8000_0001u32.into()]);
                    c.set_int(st_p, 0x1E);
                }
                return;
            }
            0xE | 0x1B => {
                c.set_int(st_p, 8);
                return;
            }
            0x1C => {
                let sel = via_i16(c, g_MenuWShopSubWindow1, task::SELECTION);
                let id = u16_at(c, row_at(sel));
                let msg = if id != 0 {
                    let w = with_stack(c, 4, |c, buf| call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), buf.into()]));
                    let flags = u8_at(c, w + save::FLAGS);
                    if ((flags >> 2) & 1) != 0 || ((flags >> 3) & 1) != 0 || (flags & 1) != 0 {
                        main_mes(c, 0x36)
                    } else if u8_at(c, w + save::KIND) != 0 {
                        main_mes(c, 0x35)
                    } else {
                        main_mes(c, 0x34)
                    }
                } else {
                    main_mes(c, 0x36)
                };
                call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[msg.into(), 0u32.into(), 0u32.into()]);
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                c.set_u8(yn + task::LAYER, 4);
                c.set_int(st_p, 0x1D);
                return;
            }
            0x1D => {
                let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
                if yn != 0 && i8_at(c, yn + task::SELECTION_STEP) != 0 {
                    call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                    c.set_int(st_p, 0x18);
                }
                return;
            }
            0x1E => {
                let list = c.word(g_MenuWShopSubWindow1);
                menu_wshop_open_sub_window3(c, list);
                c.set_int(st_p, 0x1F);
                return;
            }
            0x1F => {
                let step = via_i8(c, g_MenuWShopSellWindow, task::SELECTION_STEP);
                if step < 0 {
                    st = 0x21;
                    continue;
                }
                if step != 0 {
                    st = 0x20;
                    continue;
                }
                return;
            }
            0x20 => {
                call::<()>(c, F_SndSepPlaySimple, &[0x8000_000Eu32.into()]);
                let sel = via_i16(c, g_MenuWShopSubWindow1, task::SELECTION);
                let id = u16_at(c, row_at(sel));
                let value = with_stack(c, 4, |c, buf| {
                    let w = call::<u32>(c, F_MsGetSaveWeapon, &[id.into(), buf.into()]);
                    menu_shop_weapon_sell_price(c, w)
                });
                call::<i32>(c, F_MsRemoveSaveWeapon, &[id.into()]);
                call::<i32>(c, F_MsPayGIL, &[value.wrapping_neg().into()]);
                st = 0x21;
            }
            0x21 => {
                menu_wshop_close_sub_window3(c);
                c.set_int(st_p, 0x18);
                return;
            }
            0x22 => {
                call::<()>(
                    c,
                    F_AtelRegistCallbackQue2,
                    &[0i32.into(), F_TkMn2ArmsRefreshArms.into(), g_TkMn2WShopModelQueueName.into()],
                );
                menu_wshop_close_sub_window1(c);
                menu_wshop_close_sub_window0(c);
                call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[0x10i32.into()]);
                c.set_int(st_p, 0x23);
                return;
            }
            0x23 => {
                if call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) >= 0x80 {
                    c.set_int(st_p, 0x24);
                }
                return;
            }
            0x24 => {
                call::<()>(c, F_TkMenuCloseSubCmdWindow, &[]);
                call::<()>(c, F_TkMenuMainSleepMenu, &[0xCi32.into()]);
                return;
            }
            _ => return,
        }
    }
}

pub fn tk_menu_wshop_draw_debug(c: &mut Ctx) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
    tk_menu_wshop_debug_draw(c);
}

pub fn tk_menu_wshop_load_layout(c: &mut Ctx) {
    call::<()>(c, F_TkMn2GetIShopPos, &[]);
    tk_mn2_get_wshop_pos(c);
    call::<()>(c, F_TkMn2GetStatusPos, &[]);
}

pub fn tk_menu_wshop_activate(c: &mut Ctx, _a: i32, b: i32) {
    c.set_int(g_TkMenuWShopShopId, b);
    c.set_int(g_MenuWShopStockOwner, -1);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMn2WShopSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMn2WShopSeqScene19.into()]);
}

pub fn tk_menu_wshop_close_all(c: &mut Ctx) {
    menu_wshop_close_sub_window4(c);
    call::<()>(c, F_TkMsSetSaveParamAll, &[]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2WShopSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2WShopSeqScene19.into()]);
}

pub fn tk_menu_wshop_remove_nop(_c: &mut Ctx) {}

pub fn tk_menu_debug_print_task_state(c: &mut Ctx, label: u32, t: u32) {
    with_stack(c, 32, |c, buf| {
        let s = if t != 0 {
            let state = c.int(t + task::STATE);
            call::<i32>(c, F_sprintf, &[buf.into(), g_TkMenuDebugStateFmt.into(), state.into()]);
            buf
        } else {
            g_TkMenuDebugNoTaskStr
        };
        call::<()>(
            c,
            F_TODapsPrintf,
            &[g_TkMenuDebugLabelStateFmt.into(), label.into(), s.into()],
        );
    });
}

pub fn tk_menu_debug_print_proc_state(c: &mut Ctx, label: u32, p: u32) {
    with_stack(c, 0x20, |c, buf| {
        let w = c.int(p + v5proc::W1C);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TkMenuDebugStateFmt.into(), w.into()]);
        call::<()>(
            c,
            F_TODapsPrintf,
            &[g_TkMenuDebugLabelStateFmt.into(), label.into(), buf.into()],
        );
    });
}

pub fn tk_menu_wshop_debug_draw(c: &mut Ctx) {
    let pad = call::<u16>(c, F_TOMenuGetControlPad, &[]) as i32;
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as i32;
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as i32;
    if call::<i32>(c, F_TODebugGetPadPrintFlag, &[]) != 0 {
        call::<()>(c, F_TODapsSetPos, &[0x138i32.into(), 0xB0i32.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugNewlineStr.into()]);
        let max = call::<u32>(c, F_TkMn2GetDrawEndMax, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugMaxFmt.into(), max.into()]);
        let free = call::<i32>(c, F_TkMenuMainCountFreeWindows, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugFreeFmt.into(), free.into()]);
        let timer = call::<i32>(c, F_TkMenuGetFrameCount, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugTimerFmt.into(), timer.into()]);
        let shop_id = c.int(g_TkMenuWShopShopId);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugShopIdFmt.into(), shop_id.into()]);
        let ratio = call::<i32>(c, F_Get_g_AtelShopRatio, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugRatioFmt.into(), ratio.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugPadFmt.into(), pad.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugPadRepeatFmt.into(), rep.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuWShopDebugPadTriggerFmt.into(), trg.into()]);
        let w_sub = c.word(g_TkMenuSubCmdWindow0);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugSubLabel, w_sub);
        let w_buy = c.word(g_MenuWShopListWindow);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugBuyLabel, w_buy);
        let w_sell = c.word(g_MenuWShopSubWindow1);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugSellLabel, w_sell);
        let w_buy_num = c.word(g_MenuWShopBuyWindow);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugBuyNumLabel, w_buy_num);
        let w_sell_num = c.word(g_MenuWShopSellWindow);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugSellNumLabel, w_sell_num);
        let w_shop = c.word(g_TkMenuWShopSubWindow4);
        tk_menu_debug_print_task_state(c, g_TkMenuWShopDebugShopLabel, w_shop);
        tk_menu_debug_print_proc_state(c, g_TkMenuWShopDebugCtrlLabel, g_TkMenuWShopProcs);
    }
}

game! {
    F_MenuWShop_OpenCommandWindow => menu_wshop_open_command_window();
    F_TkMn2GetWShopPos => tk_mn2_get_wshop_pos();
    F_MenuWShop_InitCursor => menu_wshop_init_cursor(u32);
    F_MenuWShop_EquipLoss => menu_wshop_equip_loss(i32) -> i32;
    F_MenuWShop_EquipBought => menu_wshop_equip_bought(i32);
    F_MenuWShop_GetRecord => menu_wshop_get_record(i32) -> u32;
    F_Menu_DrawWeaponAbilities => menu_draw_weapon_abilities(i32, i32, u32);
    F_MenuWShop_DrawCompare => menu_wshop_draw_compare(u32, i32);
    F_MenuShop_WeaponPrice => menu_shop_weapon_price(u32) -> i32;
    F_MenuShop_WeaponSellPrice => menu_shop_weapon_sell_price(u32) -> i32;
    F_MenuWShop_CanAfford => menu_wshop_can_afford(u32) -> i32;
    F_MenuWShop_StockWindowCtrl => menu_wshop_stock_window_ctrl(u32);
    F_MenuWShop_DrawBuyRow => menu_wshop_draw_buy_row(u32, i32, i32, i32, i32, u32);
    F_MenuWShop_DrawBuyRows => menu_wshop_draw_buy_rows(u32, i32, i32, i32, i32, u32);
    F_MenuWShop_DrawBuyListCursor => menu_wshop_draw_buy_list_cursor(u32, i32, i32);
    F_MenuWShop_DrawBuyList => menu_wshop_draw_buy_list(u32);
    F_MenuWShop_ListWindowCanClose => menu_wshop_list_window_can_close(u32) -> i32;
    F_MenuWShop_OpenListWindow => menu_wshop_open_list_window() -> u32;
    F_MenuWShop_CloseSubWindow0 => menu_wshop_close_sub_window0();
    F_MenuWShop_SubWindow1Ctrl => menu_wshop_sub_window1_ctrl(u32);
    F_MenuWShop_DrawSellRow => menu_wshop_draw_sell_row(u32, i32, i32, i32, i32, u32);
    F_MenuWShop_DrawSellRows => menu_wshop_draw_sell_rows(u32, i32, i32, i32, i32, u32);
    F_MenuWShop_DrawSellListCursor => menu_wshop_draw_sell_list_cursor(u32, i32, i32);
    F_MenuWShop_DrawSellList => menu_wshop_draw_sell_list(u32);
    F_MenuWShop_SubWindow1CanClose => menu_wshop_sub_window1_can_close(u32) -> i32;
    F_MenuWShop_SubWindow1SelectionCheck => menu_wshop_sub_window1_selection_check(u32, i32, i32) -> i32;
    F_MenuWShop_OpenSubWindow1 => menu_wshop_open_sub_window1();
    F_MenuWShop_CloseSubWindow1 => menu_wshop_close_sub_window1();
    F_MenuWShop_BuyConfirmCtrl => menu_wshop_buy_confirm_ctrl(u32);
    F_MenuWShop_DrawBuyPanel => menu_wshop_draw_buy_panel(u32);
    F_MenuWShop_SubWindow2CanClose => menu_wshop_sub_window2_can_close(u32) -> i32;
    F_MenuWShop_OpenSubWindow2 => menu_wshop_open_sub_window2(u32) -> u32;
    F_MenuWShop_CloseSubWindow2 => menu_wshop_close_sub_window2();
    F_MenuWShop_SellConfirmCtrl => menu_wshop_sell_confirm_ctrl(u32);
    F_MenuWShop_DrawSellPanel => menu_wshop_draw_sell_panel(u32);
    F_MenuWShop_SubWindow3CanClose => menu_wshop_sub_window3_can_close(u32) -> i32;
    F_MenuWShop_OpenSubWindow3 => menu_wshop_open_sub_window3(u32) -> u32;
    F_MenuWShop_CloseSubWindow3 => menu_wshop_close_sub_window3();
    F_TkMn2RefreshWeaponShopSell => tk_mn2_refresh_weapon_shop_sell();
    F_TkMn2RefreshWeaponShopSell2 => tk_mn2_refresh_weapon_shop_sell2();
    F_MenuWShop_InitList => menu_wshop_init_list();
    F_MenuWShop_RestartListWindow => menu_wshop_restart_list_window();
    F_MenuWShop_ClampSubWindow1 => menu_wshop_clamp_sub_window1();
    F_MenuWShop_SubWindow4CtrlNop => menu_wshop_sub_window4_ctrl_nop(u32);
    F_MenuWShop_SubWindow4Draw => menu_wshop_sub_window4_draw(u32);
    F_MenuWShop_SubWindow4CanClose => menu_wshop_sub_window4_can_close(u32) -> i32;
    F_MenuWShop_CloseSubWindow4 => menu_wshop_close_sub_window4();
    F_MenuWShop_OpenSubWindow4 => menu_wshop_open_sub_window4() -> u32;
    F_TkMenuCtrlWShop => tk_menu_ctrl_wshop(u32);
    F_TkMenuWShopDrawDebug => tk_menu_wshop_draw_debug();
    F_TkMenuWShopLoadLayout => tk_menu_wshop_load_layout();
    F_TkMenuWShopActivate => tk_menu_wshop_activate(i32, i32);
    F_TkMenuWShopCloseAll => tk_menu_wshop_close_all();
    F_TkMenuWShopRemoveNop => tk_menu_wshop_remove_nop();
    F_TkMenuDebugPrintTaskState => tk_menu_debug_print_task_state(u32, u32);
    F_TkMenuDebugPrintProcState => tk_menu_debug_print_proc_state(u32, u32);
    F_TkMenuWShopDebugDraw => tk_menu_wshop_debug_draw();
}
