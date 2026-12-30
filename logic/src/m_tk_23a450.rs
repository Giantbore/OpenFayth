//! Item shop menu: buy and sell windows, the item lists, the gil plate and the shop controller.
use crate::prelude::*;

/// Fields of a menu window (Task).
mod task {
    pub const DRAW: u32 = 0x10;
    pub const UPDATE: u32 = 0xc;
    pub const CAN_CLOSE: u32 = 0x14;
    pub const CONTROL: u32 = 0x1c;
    pub const STATE: u32 = 0x28;
    pub const ITEM_COUNT: u32 = 0x30;
    pub const FIRST_ROW: u32 = 0x32;
    pub const TARGET_ROW: u32 = 0x34;
    pub const GROUP: u32 = 0x36;
    pub const PLAY_SOUND: u32 = 0x37;
    pub const EXTENT: u32 = 0x3a;
    pub const LAYER: u32 = 0x3e;
    pub const CLOSE_REQUESTED: u32 = 0x41;
    pub const REQUIRED_SELECTIONS: u32 = 0x42;
    pub const SELECTION_STEP: u32 = 0x45;
    pub const TRANSITION: u32 = 0x46;
    pub const SELECTION: u32 = 0x48;
}

/// Shop data of a window (MENU_SHOP), relative to the window.
mod shop {
    pub const SOURCE: u32 = 0x58;
    pub const ITEM: u32 = 0x5c;
    pub const PRICE: u32 = 0x60;
    pub const OWNED: u32 = 0x64;
    pub const GIL: u32 = 0x68;
}

mod shop_stock {
    pub const IDS: u32 = 0x2;
}

mod menu_list_row {
    pub const ID: u32 = 0x0;
    pub const B3: u32 = 0x3;
    pub const SIZE: u32 = 0x4;
}

const SYS_TBL: u32 = 0x01d5_7300;
const FLAG_REC_SIZE: u32 = 0x18;

/// Item of the shop's stock table at index `i`.
fn stock_id(c: &Ctx, table: u32, i: i32) -> u16 {
    c.u16(table.wrapping_add(shop_stock::IDS).wrapping_add((i as u32).wrapping_mul(2)))
}

/// The stock table of the current shop.
fn stock_table(c: &mut Ctx) -> u32 {
    let shop_id = c.int(g_TkMenuIShopShopId);
    let table = c.word(g_TkMenuIShopStockTable);
    call::<u32>(c, F_TkMn2GetExcelData, &[shop_id.into(), table.into()])
}

fn play_se(c: &mut Ctx, h: u32) {
    call::<i32>(c, F_SndSepPlaySimple, &[h.into()]);
}

/// C integer division; a zero divisor gives 0.
fn int_div(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { a.wrapping_div(b) }
}

fn copy_bytes(c: &mut Ctx, dst: u32, src: u32, n: u32) {
    for k in 0..n {
        let v = c.u8(src.wrapping_add(k));
        c.set_u8(dst.wrapping_add(k), v);
    }
}

fn read_selection(c: &Ctx, o: u32) -> i32 {
    c.i16(o + task::SELECTION) as i32
}

/// Stores the selection as a s16 and returns the value read back.
fn store_selection(c: &mut Ctx, o: u32, v: i32) -> i32 {
    c.set_u16(o + task::SELECTION, v as u16);
    v as i16 as i32
}

fn seq_rect(c: &mut Ctx, name: u32, rect: u32) {
    call::<()>(c, F_TkMn2SeqGetRect, &[name.into(), rect.into()]);
}

fn seq_pos(c: &mut Ctx, name: u32, out: u32) {
    call::<()>(c, F_TkMn2SeqGetPos, &[name.into(), out.into()]);
}

fn seq_color_to(c: &mut Ctx, name: u32, dst: u32) {
    let v = call::<i32>(c, F_TkMn2SeqGetColor, &[name.into()]);
    c.set_int(dst, v);
}

fn common_plate(c: &mut Ctx, o: u32, rect: u32, col0: u32, col1: u32, t0: i32, t1: i32) {
    call::<()>(
        c,
        F_TkMn2GetCommonPlate,
        &[o.into(), rect.into(), col0.into(), col1.into(), t0.into(), t1.into()],
    );
}

pub fn tk_mn2_get_ishop_pos(c: &mut Ctx) {
    seq_rect(c, g_TkMn2IShopSeqRectAshchoplt, g_TkMn2IShopChoPlateRect);
    seq_rect(c, g_TkMn2IShopSeqRectAshmojiplt1, g_TkMn2IShopMojiPlate1Rect);
    seq_rect(c, g_TkMn2IShopSeqRectAshnoplt, g_TkMn2IShopBuyListPlateRect);
    seq_rect(c, g_TkMn2IShopSeqRect2shohiplt, g_TkMn2IShop2ShohiPltRect);
    seq_rect(c, g_TkMn2IShopSeqRectGomojiplt, g_TkMn2IShopBuySellGilPlateRect);
    seq_rect(c, g_TkMn2IShopSeqRectAshscrol, g_TkMn2IShopScrollBarRect);
    seq_rect(c, g_TkMn2IShopSeqRectAprplt, g_TkMn2IShopRowRect);
    seq_rect(c, g_TkMn2IShopSeqRectGokei, g_TkMn2IShopBuySellPlateRect);
    seq_rect(c, g_TkMn2IShopSeqRectGokeiw, g_TkMn2IShopGokeiwRect);
    seq_pos(c, g_TkMn2IShopSeqPosAshgil, g_TkMn2IShopGilPlatePos);
    seq_pos(c, g_TkMn2IShopSeqPosAshnoplt, g_TkMn2IShopBuyListPlatePos);
    seq_pos(c, g_TkMn2IShopSeqPosGomojiplt, g_TkMn2IShopBuySellGilPlatePos);
    seq_pos(c, g_TkMn2IShopSeqPosAprline, g_TkMn2IShopRowIconOfs);
    seq_pos(c, g_TkMn2IShopSeqPosAprice, g_TkMn2IShopRowPriceOfs);
    seq_pos(c, g_TkMn2IShopSeqPosAshmaru, g_TkMn2IShopBuyListRowOfs);
    seq_pos(c, g_TkMn2IShopSeqPosAshno, g_TkMenuIShopBuyCountPos);
    seq_pos(c, g_TkMn2IShopSeqPosCgilshape1, g_TkMn2IShopBuySellGilShapeOfs1);
    seq_pos(c, g_TkMn2IShopSeqPosCgilshape2, g_TkMn2IShopBuySellGilShapeOfs2);
    seq_pos(c, g_TkMn2IShopSeqPosCgil1, g_TkMn2IShopBuySellPriceOfs);
    seq_pos(c, g_TkMn2IShopSeqPosCgil2, g_TkMn2IShopBuySellRemainGilOfs);
    seq_pos(c, g_TkMn2IShopSeqPosGokeiw, g_TkMn2IShopGokeiwPos);
    seq_pos(c, g_TkMn2IShopSeqPos2shohiplt, g_TkMn2IShop2ShohiPltPos);
    seq_pos(c, g_TkMn2IShopSeqPos2shiplt, g_TkMn2IShopBuySellItemOfs);
    seq_pos(c, g_TkMn2IShopSeqPos2shshape, g_TkMn2IShopBuySellCountIconOfs);
    seq_pos(c, g_TkMn2IShopSeqPos2lshohi, g_TkMn2IShopBuySellCountOfs);
    seq_pos(c, g_TkMn2IShopSeqPos2rshohi, g_TkMn2IShopBuySellMaxCountOfs);
    seq_color_to(c, g_TkMn2IShopSeqColAshnoplt0, g_TkMn2IShopBuyListPlateColor0);
    seq_color_to(c, g_TkMn2IShopSeqColAshnoplt1, g_TkMn2IShopBuyListPlateColor1);
    seq_color_to(c, g_TkMn2IShopSeqColAprplt0, g_TkMn2IShopRowPlateColor0);
    seq_color_to(c, g_TkMn2IShopSeqColAprplt1, g_TkMn2IShopRowPlateColor1);
    seq_color_to(c, g_TkMn2IShopSeqCol2shohiplt0, g_TkMn2IShop2ShohiPltColor0);
    seq_color_to(c, g_TkMn2IShopSeqCol2shohiplt1, g_TkMn2IShop2ShohiPltColor1);
    seq_color_to(c, g_TkMn2IShopSeqColGokeiw, g_TkMn2IShopGokeiwColor);
    seq_color_to(c, g_TkMn2IShopSeqColCgilshape1, g_TkMn2IShopGilShapeColor1);
    seq_color_to(c, g_TkMn2IShopSeqColCgilshape2, g_TkMn2IShopGilShapeColor2);
    seq_pos(c, g_TkMn2IShopSeqPosItmlplt, g_TkMenuIShopRowPairPos);
    seq_pos(c, g_TkMn2IShopSeqPosItmrplt, g_TkMenuIShopRowPairRightX);
    seq_rect(c, g_TkMn2IShopSeqRectIscroll, g_TkMenuIShopSellScrollBarRect);
    seq_color_to(c, g_TkMn2IShopSeqColMssgwind0, g_TkMn2IShopBuySellPlateColor0);
    seq_color_to(c, g_TkMn2IShopSeqColMssgwind1, g_TkMn2IShopBuySellPlateColor1);
    seq_pos(c, g_TkMn2IShopSeqPosGilstr, g_TkMn2GillPlateValueOfs);
    seq_pos(c, g_TkMn2IShopSeqPosGilshape, g_TkMn2GillPlateBaseOfs);
    common_plate(
        c,
        g_TkMn2IShopBuyListPlate,
        g_TkMn2IShopSeqRectAshnoplt,
        g_TkMn2IShopSeqColAshnoplt0,
        g_TkMn2IShopSeqColAshnoplt1,
        0,
        0,
    );
    common_plate(
        c,
        g_TkMn2IShopRowPlate,
        g_TkMn2IShopSeqRectAprplt,
        g_TkMn2IShopSeqColAprplt0,
        g_TkMn2IShopSeqColAprplt1,
        0xda,
        0xdb,
    );
    common_plate(
        c,
        g_TkMn2IShopBuySellPlate,
        g_TkMn2IShopSeqRectGokei,
        g_TkMn2IShopSeqColMssgwind0,
        g_TkMn2IShopSeqColMssgwind1,
        0,
        0,
    );
    common_plate(
        c,
        g_TkMn2IShopBuySellGokeiwPlate,
        g_TkMn2IShopSeqRectGokeiw,
        g_TkMn2IShopSeqColGokeiw,
        g_TkMn2IShopSeqColGokeiw,
        0,
        0,
    );
    common_plate(
        c,
        g_TkMn2IShopBuySellItemPlate,
        g_TkMn2IShopSeqRect2shohiplt,
        g_TkMn2IShopSeqCol2shohiplt0,
        g_TkMn2IShopSeqCol2shohiplt1,
        0xda,
        0xdb,
    );
}

pub fn menu_ishop_start(c: &mut Ctx) {
    menu_ishop_open_window3(c);
    with_stack(c, 16, |c, labels| {
        with_stack(c, 16, |c, help| {
            let l0 = call::<u32>(c, F_TkMenuMainMes, &[0x16i32.into()]);
            c.set_word(labels, l0);
            let l1 = call::<u32>(c, F_TkMenuMainMes, &[0x17i32.into()]);
            c.set_word(labels + 4, l1);
            let l2 = call::<u32>(c, F_TkMenuMainMes, &[0x18i32.into()]);
            c.set_word(labels + 8, l2);
            let h0 = call::<u32>(c, F_TkMenuMainHelp, &[0x16i32.into()]);
            c.set_word(help, h0);
            let h1 = call::<u32>(c, F_TkMenuMainHelp, &[0x17i32.into()]);
            c.set_word(help + 4, h1);
            let h2 = call::<u32>(c, F_TkMenuMainHelp, &[0x18i32.into()]);
            c.set_word(help + 8, h2);
            let width = c.i16(g_TkMn2IShopChoPlateWidth) as i32;
            call::<u32>(
                c,
                F_TkMenuOpenSubCmdWindowRect,
                &[
                    0u32.into(),
                    labels.into(),
                    help.into(),
                    3i32.into(),
                    2i32.into(),
                    width.into(),
                ],
            );
        })
    });
    c.set_word(g_TkMenuIShopSelWindow, 0);
    c.set_word(g_TkMenuIShopSellListWindow, 0);
}

pub fn menu_shop_price(c: &mut Ctx, id: i32) -> i32 {
    let table = c.word(g_TkMenuIShopPriceTable);
    let price = call::<u32>(c, F_TkMn2GetExcelData, &[(id & 0xfff).into(), table.into()]);
    let gil = c.word(price);
    let ratio = call::<i32>(c, F_Get_g_AtelShopRatio, &[]);
    let mut r = (gil as i64).wrapping_mul(ratio as i64) / 100;
    if r == 0 {
        r = 1;
    }
    r as i32
}

pub fn menu_shop_sell_price(c: &mut Ctx, a0: i32) -> i32 {
    let table = c.word(g_TkMenuIShopPriceTable);
    let price = call::<u32>(c, F_TkMn2GetExcelData, &[(a0 & 0xfff).into(), table.into()]);
    let shop_id = c.int(g_TkMenuIShopShopId);
    let gil = c.int(price);
    call::<i32>(c, F_NkzGetItemSellPrice, &[shop_id.into(), gil.into()])
}

pub fn menu_ishop_count_slots(c: &mut Ctx) {
    let p = stock_table(c);
    let mut n = 0i32;
    for i in 0..16 {
        let id = stock_id(c, p, i);
        if id != 0xff && id != 0 {
            n += 1;
        } else {
            break;
        }
    }
    c.set_int(g_TkMenuIShopCount, n);
}

/// Shared step of the buy and sell windows. `sign` is 1 to buy, -1 to sell; `n` is the largest selectable count.
fn shop_window_step(c: &mut Ctx, o: u32, held: u16, trig: u16, n: i32, sign: i32) {
    let state = o + task::STATE;
    let mut st = c.int(state);
    loop {
        match st {
            0 => {
                c.set_int(state, 1);
                return;
            }
            1 => {
                st = 2;
                continue;
            }
            2 | 3 => {
                if st == 2 {
                    c.set_int(state, 3);
                }
                if (trig & 0x20) != 0 {
                    st = 4;
                    continue;
                }
                if (trig & 0x40) != 0 {
                    st = 6;
                    continue;
                }
                if (held & 0x4000) != 0 {
                    if read_selection(c, o) < 2 {
                        return;
                    }
                    play_se(c, 0x8000_0001);
                    let v = read_selection(c, o).wrapping_sub(10);
                    let sel = store_selection(c, o, v);
                    if sel > 0 {
                        return;
                    }
                    store_selection(c, o, 1);
                    return;
                }
                if (held & 0x1000) != 0 {
                    if read_selection(c, o) >= n {
                        return;
                    }
                    play_se(c, 0x8000_0001);
                    let v = read_selection(c, o).wrapping_add(10);
                    let sel = store_selection(c, o, v);
                    if n < sel {
                        store_selection(c, o, n);
                    }
                    return;
                }
                if (held & 0x8000) != 0 {
                    if read_selection(c, o) < 2 {
                        return;
                    }
                    play_se(c, 0x8000_0001);
                    let v = read_selection(c, o).wrapping_sub(1);
                    store_selection(c, o, v);
                    return;
                }
                if (held & 0x2000) != 0 {
                    if read_selection(c, o) >= n {
                        return;
                    }
                    play_se(c, 0x8000_0001);
                    let v = read_selection(c, o).wrapping_add(1);
                    store_selection(c, o, v);
                }
                return;
            }
            4 => {
                c.set_u8(o + task::SELECTION_STEP, 1);
                play_se(c, 0x8000_000e);
                let item = c.int(o + shop::ITEM);
                let sel = read_selection(c, o);
                call::<i32>(c, F_MsSaveItemUse, &[item.into(), sel.wrapping_mul(sign).into()]);
                let price = c.int(o + shop::PRICE);
                let sel = read_selection(c, o);
                let cost = sel.wrapping_mul(price.wrapping_mul(sign));
                call::<i32>(c, F_MsPayGIL, &[cost.into()]);
                st = 5;
            }
            6 => {
                c.set_u8(o + task::SELECTION_STEP, 0xff);
                play_se(c, 0x8000_0004);
                st = 7;
            }
            _ => return,
        }
        c.set_int(state, st);
        return;
    }
}

pub fn menu_shop_buy_window_ctrl(c: &mut Ctx, o: u32) {
    let d = c.int(o + shop::PRICE);
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let held = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trig = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    let mut n = int_div(gil, d);
    let owned = c.int(o + shop::OWNED);
    if n.wrapping_add(owned) >= 100 {
        n = 99i32.wrapping_sub(owned);
    }
    shop_window_step(c, o, held, trig, n, 1);
}

pub fn menu_shop_sell_window_ctrl(c: &mut Ctx, o: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    let held = call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    let trig = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let n = c.int(o + shop::OWNED);
    shop_window_step(c, o, held, trig, n, -1);
}

/// Start of every shop drawing: two kicks, the VU1 path and the packet.
fn draw_begin(c: &mut Ctx) {
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkMenuDrawKick, &[]);
    call::<()>(c, F_TkVU1SyncPath_thunk, &[]);
    call::<()>(c, F_TkMn2DrawInitPacket, &[]);
}

pub fn menu_shop_draw_buy_sell_panel(c: &mut Ctx, t: u32) {
    draw_begin(c);
    let x = c.i16(g_TkMn2IShopBuySellPlate) as i32;
    let y = c.i16(g_TkMn2IShopBuySellPlate + 2) as i32;
    let item = c.int(t + shop::ITEM);
    let count = read_selection(c, t);
    let owned = c.int(t + shop::OWNED);
    let price = c.int(t + shop::PRICE);
    let gil = c.int(t + shop::GIL);
    call::<()>(
        c,
        F_TkMn2BuySellWindow,
        &[
            x.into(),
            y.into(),
            item.into(),
            count.into(),
            count.wrapping_add(owned).into(),
            price.into(),
            gil.into(),
        ],
    );
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_shop_buy_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

/// Closes the window kept in `global`: it asks to close, is forgotten and stops drawing.
fn close_global_window(c: &mut Ctx, global: u32) {
    if c.word(global) != 0 {
        let w = c.word(global);
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        let t = c.word(global);
        c.set_word(global, 0);
        c.set_word(t + task::DRAW, 0);
    }
}

pub fn menu_shop_open_buy_window(c: &mut Ctx, src: u32) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    let table = stock_table(c);
    c.set_u8(t + task::LAYER, 4);
    c.set_u8(t + task::GROUP, 3);
    c.set_word(t + shop::SOURCE, src);
    c.set_word(t + task::UPDATE, F_MenuShop_BuyWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuShop_DrawBuySellPanel);
    c.set_word(t + task::CAN_CLOSE, F_MenuShop_BuyWindowCanClose);
    let sel = read_selection(c, src);
    let item = stock_id(c, table, sel) as i32;
    c.set_int(t + shop::ITEM, item);
    let price = menu_shop_price(c, item);
    c.set_int(t + shop::PRICE, price);
    let owned = call::<i32>(c, F_MsGetSaveItemNum, &[item.into()]);
    c.set_int(t + shop::OWNED, owned);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    c.set_int(t + shop::GIL, gil);
    c.set_u16(t + task::SELECTION, 1);
    c.set_word(g_TkMenuIShopBuyWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn tk_menu_ishop_close_window(c: &mut Ctx) {
    close_global_window(c, g_TkMenuIShopBuyWindow);
}

pub fn menu_shop_draw_sell_panel(c: &mut Ctx, t: u32) {
    draw_begin(c);
    let x = c.i16(g_TkMn2IShopBuySellPlate) as i32;
    let y = c.i16(g_TkMn2IShopBuySellPlate + 2) as i32;
    let item = c.int(t + shop::ITEM);
    let count = read_selection(c, t);
    let owned = c.int(t + shop::OWNED);
    let gain = c.int(t + shop::PRICE).wrapping_neg();
    let gil = c.int(t + shop::GIL);
    call::<()>(
        c,
        F_TkMn2BuySellWindow,
        &[
            x.into(),
            y.into(),
            item.into(),
            count.into(),
            owned.wrapping_sub(count).into(),
            gain.into(),
            gil.into(),
        ],
    );
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_shop_sell_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_shop_open_sell_window(c: &mut Ctx, src: u32) -> u32 {
    let sel = read_selection(c, src);
    let e = SYS_TBL.wrapping_add((sel as u32).wrapping_mul(menu_list_row::SIZE));
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    stock_table(c);
    c.set_u8(t + task::LAYER, 4);
    c.set_u8(t + task::GROUP, 3);
    c.set_word(t + shop::SOURCE, src);
    c.set_word(t + task::UPDATE, F_MenuShop_SellWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuShop_DrawSellPanel);
    c.set_word(t + task::CAN_CLOSE, F_MenuShop_SellWindowCanClose);
    let item = c.u16(e + menu_list_row::ID) as i32;
    c.set_int(t + shop::ITEM, item);
    let price_id = c.u16(e + menu_list_row::ID) as i32;
    let price = menu_shop_sell_price(c, price_id);
    c.set_int(t + shop::PRICE, price);
    let owned_id = c.u16(e + menu_list_row::ID) as i32;
    let owned = call::<i32>(c, F_MsGetSaveItemNum, &[owned_id.into()]);
    c.set_int(t + shop::OWNED, owned);
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    c.set_int(t + shop::GIL, gil);
    c.set_u16(t + task::SELECTION, 1);
    c.set_word(g_TkMenuIShopSellWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn tk_menu_ishop_close_window2(c: &mut Ctx) {
    close_global_window(c, g_TkMenuIShopSellWindow);
}

pub fn menu_ishop_buy_window_ctrl(c: &mut Ctx, t: u32) {
    let sw = c.word(g_TkMenuSubCmdWindow0);
    if c.i8(sw + task::SELECTION_STEP) > 0 {
        call::<()>(c, F_TkMenuCtrlSelFileWindow, &[t.into()]);
        let p = stock_table(c);
        let sel = read_selection(c, t);
        let id = stock_id(c, p, sel);
        let help = call::<u32>(c, F_TkMn2GetItemHelp, &[(id as i32).into()]);
        call::<()>(c, F_TkMenuSetHelpMessage, &[help.into()]);
    }
}

pub fn menu_shop_can_buy(c: &mut Ctx, id: i32) -> i32 {
    let price = menu_shop_price(c, id);
    let num = call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]);
    if num >= 99 {
        return 0;
    }
    let gil = call::<i32>(c, F_MsGetGIL, &[]);
    if gil < price {
        return 0;
    }
    1
}

pub fn menu_shop_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, i: i32, b: i32, tbl: u32) {
    let mut y = y;
    if b == 0 {
        y = y.wrapping_sub(c.i16(t + task::TRANSITION) as i32 / 0x80);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if i < 0 || i >= count {
        return;
    }
    let id = stock_id(c, tbl, i);
    let price = menu_shop_price(c, id as i32);
    with_stack(c, FLAG_REC_SIZE, |c, rec| {
        copy_bytes(c, rec, g_TkMn2IShopRowPlate, FLAG_REC_SIZE);
        c.set_u16(rec, x as u16);
        c.set_u16(rec + 2, y as u16);
        call::<()>(c, F_TkMn2DrawCommonPlateL, &[rec.into()]);
    });
    let icon_x = x
        .wrapping_add(c.i16(g_TkMn2IShopRowIconOfs) as i32)
        .wrapping_add(0x60);
    let icon_y = y.wrapping_add(c.i16(g_TkMn2IShopRowIconOfs + 2) as i32);
    call::<()>(c, F_TkMn2DrawShapeXY, &[icon_x.into(), icon_y.into(), 0xd4i32.into()]);
    let value_x = x
        .wrapping_add(c.i16(g_TkMn2IShopRowWidth) as i32)
        .wrapping_sub(c.i16(g_TkMn2IShopRowPriceOfs) as i32);
    let value_y = y.wrapping_add(c.i16(g_TkMn2IShopRowPriceOfs + 2) as i32);
    call::<()>(
        c,
        F_TkMn2DrawValueSR,
        &[value_x.into(), value_y.into(), price.into(), 0x25i32.into()],
    );
    let can = menu_shop_can_buy(c, id as i32);
    let unavailable = (can == 0) as i32;
    call::<()>(
        c,
        F_TkMn2DrawMenuItem,
        &[(id as i32).into(), x.into(), y.into(), unavailable.into()],
    );
}

pub fn menu_shop_draw_rows(c: &mut Ctx, task: u32, mode: i32, first_row: i32, dx: i32, dy: i32, items: u32) {
    let rx = c.i16(g_TkMn2IShopRowRect) as i32;
    let ry = c.i16(g_TkMn2IShopRowRect + 2) as i32;
    let x = dx.wrapping_add(rx);
    let mut y = dy.wrapping_add(ry);
    let mut i = -1i32;
    loop {
        menu_shop_draw_row(c, task, x, y, i.wrapping_add(first_row), mode, items);
        i = i.wrapping_add(1);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y = y.wrapping_add(0x20);
        if i >= 0xb {
            break;
        }
    }
}

pub fn menu_ishop_buy_list_cursor(c: &mut Ctx, t: u32, x: i32, y: i32) {
    let x = x.wrapping_add(0xc);
    let y = y.wrapping_add(1);
    let sel = read_selection(c, t);
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let a = x.wrapping_add(c.i16(g_TkMn2IShopRowRect) as i32);
    let row = sel.wrapping_sub(first).wrapping_shl(5);
    let b = y
        .wrapping_add(c.i16(g_TkMn2IShopRowRect + 2) as i32)
        .wrapping_add(row);
    call::<()>(c, F_TkMn2DrawHandCursor, &[a.into(), b.into(), 0i32.into()]);
}

fn scissor_wipe(c: &mut Ctx, y: i32, h: i32, mode: i32, ratio: i32) {
    call::<()>(
        c,
        F_TkMn2DrawScissorWipeY,
        &[y.into(), h.into(), mode.into(), ratio.into()],
    );
}

pub fn menu_ishop_buy_list_draw(c: &mut Ctx, t: u32) {
    draw_begin(c);
    let list = stock_table(c);
    call::<()>(c, F_TkMn2DrawCommonWindow, &[g_TkMn2IShopBuyListPlate.into()]);
    let mx = c.i16(g_TkMn2IShopMojiPlate1Rect) as i32;
    let my = c.i16(g_TkMn2IShopMojiPlate1Rect + 2) as i32;
    call::<i32>(c, F_TkMn2DrawSheetCellPlateShade, &[mx.into(), my.into(), 9i32.into()]);
    let px = (c.i16(g_TkMn2IShopBuyListPlate) as i32).wrapping_add(c.i16(g_TkMn2IShopBuyListRowOfs) as i32);
    let py = (c.i16(g_TkMn2IShopBuyListPlate + 2) as i32).wrapping_add(c.i16(g_TkMn2IShopBuyListRowOfs + 2) as i32);
    call::<()>(c, F_TkMn2DrawShapeXY, &[px.into(), py.into(), 0xfdi32.into()]);
    if (c.i8(t + task::SELECTION_STEP) as i32) >= 0 {
        let sel = read_selection(c, t);
        let id = stock_id(c, list, sel);
        let cnt = call::<i32>(c, F_MsGetSaveItemNum, &[(id as i32).into()]);
        let vx = px.wrapping_add(c.i16(g_TkMenuIShopBuyCountPos) as i32);
        let vy = py.wrapping_add(c.i16(g_TkMenuIShopBuyCountPos + 2) as i32);
        call::<()>(c, F_TkMn2DrawValueMR, &[vx.into(), vy.into(), cnt.into(), 0i32.into()]);
    }
    let y0 = c.i16(g_TkMn2IShopRowRect + 2) as i32;
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let target = c.i16(t + task::TARGET_ROW) as i32;
    let tr = c.i16(t + task::TRANSITION) as i32;
    if first == target {
        scissor_wipe(c, y0, 0x140, 0, tr);
        menu_shop_draw_rows(c, t, 0, first, 0, -0x20, list);
    } else {
        scissor_wipe(c, y0, 0x140, 1, tr);
        menu_shop_draw_rows(c, t, 1, first, 0, -0x20, list);
        scissor_wipe(c, y0, 0x140, 2, tr);
        let dy = tr.wrapping_mul(0x140).wrapping_neg() / 0x1000 - 0x20;
        menu_shop_draw_rows(c, t, 2, target, 0, dy, list);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let sw = c.word(g_TkMenuSubCmdWindow0);
    if c.i8(sw + task::SELECTION_STEP) > 0 && c.i16(sw + task::SELECTION) != 2 {
        menu_ishop_buy_list_cursor(c, t, 0, 0);
    }
    let bar_x = c.i16(g_TkMn2IShopScrollBarRect) as i32;
    let bar_y = c.i16(g_TkMn2IShopScrollBarRect + 2) as i32;
    let bar_w = c.i16(g_TkMn2IShopScrollBarRect + 4) as i32;
    let bar_h = c.i16(g_TkMn2IShopScrollBarRect + 6) as i32;
    let top = c.i16(t + task::FIRST_ROW) as i32;
    let visible = c.u16(t + task::EXTENT) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    call::<()>(
        c,
        F_TkMn2DrawVertBar,
        &[
            bar_x.into(),
            bar_y.into(),
            bar_w.into(),
            bar_h.into(),
            top.into(),
            visible.into(),
            count.into(),
        ],
    );
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_ishop_sel_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_ishop_open_sel_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_u8(t + task::GROUP, 3);
    c.set_u8(t + task::LAYER, 3);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let count = c.u16(g_TkMenuIShopCount);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, F_MenuIShop_BuyWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuIShop_BuyListDraw);
    c.set_word(t + task::CAN_CLOSE, F_MenuIShop_SelWindowCanClose);
    c.set_u16(t + task::ITEM_COUNT, count);
    c.set_u8(t + task::SELECTION_STEP, 0xff);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u16(t + task::EXTENT, 10);
    c.set_word(g_TkMenuIShopSelWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMn2IShopSeqScene18.into()]);
    t
}

pub fn menu_ishop_close_sel_window(c: &mut Ctx) {
    if c.word(g_TkMenuIShopSelWindow) != 0 {
        let w = c.word(g_TkMenuIShopSelWindow);
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        let t = c.word(g_TkMenuIShopSelWindow);
        c.set_u8(t + task::LAYER, 2);
        c.set_word(g_TkMenuIShopSelWindow, 0);
        c.set_word(t + task::DRAW, 0);
    }
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2IShopSeqScene18.into()]);
}

pub fn menu_ishop_restart_sel_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuIShopSelWindow);
    if w != 0 {
        call::<i32>(c, F_TkMenuRestartSelFileWindow, &[w.into()]);
    }
}

pub fn menu_ishop_sell_window_ctrl(c: &mut Ctx, a: u32) {
    let sw = c.word(g_TkMenuSubCmdWindow0);
    if c.i8(sw + task::SELECTION_STEP) > 0 {
        call::<()>(c, F_TkMn2CtrlSelItemsWindow, &[a.into()]);
    }
}

pub fn menu_item_draw_row(c: &mut Ctx, t: u32, x: i32, y: i32, n: i32, b: i32) {
    let mut y = y;
    if b == 0 {
        y = y.wrapping_sub(c.i16(t + task::TRANSITION) as i32 / 128);
    }
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    if n >= 0 && n < count {
        let e = SYS_TBL.wrapping_add((n as u32).wrapping_mul(menu_list_row::SIZE));
        call::<()>(c, F_TkMn2DrawShapeByKind, &[x.into(), y.into(), 10i32.into()]);
        let icon_x = x
            .wrapping_add(c.i16(g_TkMenuWeaponAbilityIconOfs) as i32)
            .wrapping_add(0x58);
        let icon_y = y.wrapping_add(c.i16(g_TkMenuWeaponAbilityIconOfs + 2) as i32);
        call::<()>(c, F_TkMn2DrawShapeXY, &[icon_x.into(), icon_y.into(), 0xd7i32.into()]);
        if c.u8(e + menu_list_row::B3) != 0 {
            let id = c.u16(e + menu_list_row::ID) as i32;
            let num = call::<i32>(c, F_MsGetSaveItemNum, &[id.into()]);
            call::<()>(
                c,
                F_TkMn2DrawValueMR,
                &[
                    x.wrapping_add(0xd3).into(),
                    y.wrapping_add(6).into(),
                    num.into(),
                    0i32.into(),
                ],
            );
            let id2 = c.u16(e + menu_list_row::ID) as i32;
            call::<()>(
                c,
                F_TkMn2DrawMenuItem,
                &[id2.into(), x.into(), y.into(), 0i32.into()],
            );
        }
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
    }
}

pub fn menu_item_draw_row_pairs(c: &mut Ctx, t: u32, b: i32, page: i32, x: i32, y: i32) {
    let mut r = page.wrapping_mul(2).wrapping_sub(1);
    let mut l = page.wrapping_mul(2).wrapping_sub(2);
    let mut y = y.wrapping_add(c.i16(g_TkMenuIShopRowPairPos + 2) as i32);
    for _ in 0..12 {
        let left_x = x.wrapping_add(c.i16(g_TkMenuIShopRowPairPos) as i32);
        menu_item_draw_row(c, t, left_x, y, l, b);
        l = l.wrapping_add(2);
        let right_x = x.wrapping_add(c.i16(g_TkMenuIShopRowPairRightX) as i32);
        menu_item_draw_row(c, t, right_x, y, r, b);
        call::<i32>(c, F_TkMn2DrawKickSyncPacket2, &[]);
        y = y.wrapping_add(0x20);
        r = r.wrapping_add(2);
    }
}

pub fn menu_ishop_sell_window_cursor(c: &mut Ctx, t: u32, x: i32, y: i32) {
    let sel = read_selection(c, t);
    let x = if (sel & 1) != 0 {
        let x0 = x.wrapping_add(0xc);
        x0.wrapping_add(c.i16(g_TkMenuIShopRowPairRightX) as i32)
    } else {
        let x1 = x.wrapping_add(0xc);
        x1.wrapping_add(c.i16(g_TkMenuIShopRowPairPos) as i32)
    };
    let y0 = y.wrapping_add(1);
    let y = y0.wrapping_add(c.i16(g_TkMenuIShopRowPairPos + 2) as i32);
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let row = (sel / 2).wrapping_sub(first).wrapping_shl(5);
    call::<()>(c, F_TkMn2DrawHandCursor, &[x.into(), y.wrapping_add(row).into(), 0i32.into()]);
}

pub fn menu_ishop_draw_sell_window(c: &mut Ctx, t: u32) {
    draw_begin(c);
    stock_table(c);
    let y = c.i16(g_TkMenuIShopRowPairPos + 2) as i32;
    let first = c.i16(t + task::FIRST_ROW) as i32;
    let target = c.i16(t + task::TARGET_ROW) as i32;
    let tr = c.i16(t + task::TRANSITION) as i32;
    if first == target {
        scissor_wipe(c, y.wrapping_sub(4), 0x144, 0, tr);
        menu_item_draw_row_pairs(c, t, 0, first, 0, -0x20);
    } else {
        scissor_wipe(c, y.wrapping_sub(4), 0x144, 1, tr);
        menu_item_draw_row_pairs(c, t, 1, first, 0, -0x20);
        scissor_wipe(c, y.wrapping_sub(4), 0x144, 2, tr);
        let dy = tr.wrapping_mul(0x140).wrapping_neg() / 0x1000 - 0x20;
        menu_item_draw_row_pairs(c, t, 2, target, 0, dy);
    }
    call::<()>(c, F_TkMn2DrawScissorClear, &[]);
    let bar_x = c.i16(g_TkMenuIShopSellScrollBarRect) as i32;
    let bar_y = c.i16(g_TkMenuIShopSellScrollBarRect + 2) as i32;
    let bar_w = c.i16(g_TkMenuIShopSellScrollBarRect + 4) as i32;
    let bar_h = c.i16(g_TkMenuIShopSellScrollBarRect + 6) as i32;
    let visible = c.u16(t + task::EXTENT) as i32;
    let count = c.u16(t + task::ITEM_COUNT) as i32;
    let rows = (count + 1) >> 1;
    call::<()>(
        c,
        F_TkMn2DrawVertBar,
        &[
            bar_x.into(),
            bar_y.into(),
            bar_w.into(),
            bar_h.into(),
            first.into(),
            visible.into(),
            rows.into(),
        ],
    );
    let sw = c.word(g_TkMenuSubCmdWindow0);
    if c.i8(sw + task::SELECTION_STEP) > 0 && c.i16(sw + task::SELECTION) != 2 {
        menu_ishop_sell_window_cursor(c, t, 0, 0);
    }
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_ishop_sell_window_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_ishop_usable_byte(c: &mut Ctx, _window: u32, idx: i32, _action: i32) -> i32 {
    let e = SYS_TBL.wrapping_add((idx as u32).wrapping_mul(menu_list_row::SIZE));
    c.u8(e + menu_list_row::B3) as i32
}

pub fn menu_ishop_open_sell_window(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    call::<()>(c, F_TkMn2RefreshList, &[7i32.into()]);
    c.set_u16(t + task::SELECTION, 0);
    c.set_u16(t + task::FIRST_ROW, 0);
    c.set_u16(t + task::TARGET_ROW, 0);
    c.set_word(t + task::UPDATE, F_MenuIShop_SellWindowCtrl);
    c.set_word(t + task::DRAW, F_MenuIShop_DrawSellWindow);
    c.set_word(t + task::CAN_CLOSE, F_MenuIShop_SellWindowCanClose);
    c.set_word(t + task::CONTROL, F_MenuIShop_UsableByte);
    c.set_u8(t + task::LAYER, 3);
    c.set_u8(t + task::GROUP, 3);
    c.set_u8(t + task::REQUIRED_SELECTIONS, 1);
    let max = call::<i32>(c, F_TkMn2GetListMax, &[]);
    c.set_u16(t + task::ITEM_COUNT, max as u16);
    c.set_u8(t + task::SELECTION_STEP, 0);
    c.set_u8(t + task::PLAY_SOUND, 0);
    c.set_u16(t + task::EXTENT, 10);
    c.set_word(g_TkMenuIShopSellListWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMn2IShopSeqScene9.into()]);
    t
}

pub fn menu_ishop_close_sell_window(c: &mut Ctx) {
    if c.word(g_TkMenuIShopSellListWindow) != 0 {
        let w = c.word(g_TkMenuIShopSellListWindow);
        c.set_u8(w + task::CLOSE_REQUESTED, 1);
        let t = c.word(g_TkMenuIShopSellListWindow);
        c.set_u8(t + task::LAYER, 2);
        c.set_word(g_TkMenuIShopSellListWindow, 0);
        c.set_word(t + task::DRAW, 0);
        call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2IShopSeqScene9.into()]);
    }
}

pub fn menu_ishop_restart_sell_window(c: &mut Ctx) {
    let w = c.word(g_TkMenuIShopSellListWindow);
    if w != 0 {
        call::<()>(c, F_TkMenuRestartWindow, &[w.into()]);
    }
}

pub fn menu_ishop_window3_ctrl_nop(_c: &mut Ctx, _window: u32) {}

pub fn menu_ishop_draw_gil(c: &mut Ctx, _window: u32) {
    let n = call::<i32>(c, F_MsGetGIL, &[]);
    draw_begin(c);
    let x = c.i16(g_TkMn2IShopGilPlatePos) as i32;
    let y = c.i16(g_TkMn2IShopGilPlatePos + 2) as i32;
    call::<()>(c, F_TkMn2DrawGillPlate, &[x.into(), y.into(), n.into()]);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
}

pub fn menu_ishop_window3_can_close(_c: &mut Ctx, _window: u32) -> i32 {
    1
}

pub fn menu_ishop_open_window3(c: &mut Ctx) -> u32 {
    let t = call::<u32>(c, F_TkMenuMainAllocWindow, &[]);
    c.set_word(t + task::UPDATE, F_MenuIShop_Window3CtrlNop);
    c.set_word(t + task::DRAW, F_MenuIShop_DrawGil);
    c.set_word(t + task::CAN_CLOSE, F_MenuIShop_Window3CanClose);
    c.set_u8(t + task::LAYER, 2);
    c.set_u8(t + task::GROUP, 3);
    c.set_word(g_TkMenuIShopGilWindow, t);
    call::<()>(c, F_TkMenuMainRegistWindow, &[t.into()]);
    t
}

pub fn tk_menu_ishop_close_window3(c: &mut Ctx) {
    close_global_window(c, g_TkMenuIShopGilWindow);
}

/// Checks whether the selected item can be bought, with sound. Returns the next state of the controller.
fn buy_selected(c: &mut Ctx) -> i32 {
    let p = stock_table(c);
    let w = c.word(g_TkMenuIShopSelWindow);
    let sel = read_selection(c, w);
    let id = stock_id(c, p, sel);
    if menu_shop_can_buy(c, id as i32) != 0 {
        play_se(c, 0x8000_0001);
        return 0xb;
    }
    play_se(c, 0x8000_0003);
    0xd
}

fn ishop_init_tables(c: &mut Ctx) {
    let stock_size = call::<i32>(c, F_TkCdSize, &[0x2fi32.into(), 1i32.into()]);
    c.set_int(g_TkMenuIShopStockSize, stock_size);
    let part3_size = call::<i32>(c, F_TkCdSize, &[0x2fi32.into(), 3i32.into()]);
    c.set_int(g_TkMenuIShopPart3Size, part3_size);
    let price = call::<u32>(c, F_TOMenuGetAbilitymapWorkAdrs_thunk, &[]);
    c.set_word(g_TkMenuIShopPriceTable, price);
    let work = call::<u32>(c, F_TOMenuGetAbilitymapWorkAdrs_thunk, &[]);
    let size = c.int(g_TkMenuIShopStockSize);
    let off = (size.wrapping_add(0x3f) / 64).wrapping_mul(64);
    c.set_word(g_TkMenuIShopStockTable, work.wrapping_add(off as u32));
}

/// Reads the price table in the menu's work area; then the controller waits for the read to end.
fn ishop_load_price(c: &mut Ctx, state: u32) {
    if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
        return;
    }
    let table = c.word(g_TkMenuIShopPriceTable);
    call::<()>(c, F_TkCdReadNB, &[0x2fi32.into(), 1i32.into(), table.into()]);
    c.set_int(state, 2);
}

fn ishop_case4(c: &mut Ctx, state: u32) -> Option<i32> {
    if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) != 0 {
        return None;
    }
    menu_ishop_count_slots(c);
    call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[(-0x10i32).into()]);
    menu_ishop_start(c);
    c.set_int(state, 5);
    Some(5)
}

fn ishop_case7(c: &mut Ctx, state: u32) -> Option<i32> {
    let sub = c.word(g_TkMenuSubCmdWindow0);
    match c.i16(sub + task::SELECTION) as i32 {
        0 => {
            if c.word(g_TkMenuIShopSelWindow) == 0 {
                menu_ishop_open_sel_window(c);
            }
            menu_ishop_close_sell_window(c);
        }
        1 => {
            if c.word(g_TkMenuIShopSellListWindow) == 0 {
                menu_ishop_open_sell_window(c);
            }
            menu_ishop_close_sel_window(c);
        }
        _ => {}
    }
    let sub = c.word(g_TkMenuSubCmdWindow0);
    let step = c.i8(sub + task::SELECTION_STEP);
    if step < 0 {
        c.set_int(state, 0x1e);
        return Some(0x1e);
    }
    if step != 0 {
        let sub = c.word(g_TkMenuSubCmdWindow0);
        match c.i16(sub + task::SELECTION) as i32 {
            0 => c.set_int(state, 8),
            1 => c.set_int(state, 0x13),
            2 => {
                c.set_int(state, 0x1e);
                return Some(0x1e);
            }
            _ => c.set_int(state, 6),
        }
    }
    None
}

fn ishop_case_a(c: &mut Ctx, state: u32) -> Option<i32> {
    let w = c.word(g_TkMenuIShopSelWindow);
    if c.i8(w + task::SELECTION_STEP) < 0 {
        c.set_int(state, 0xc);
        return None;
    }
    if c.i8(w + task::SELECTION_STEP) != 0 {
        return Some(buy_selected(c));
    }
    None
}

fn ishop_case_d(c: &mut Ctx, state: u32) -> Option<i32> {
    let p = stock_table(c);
    let w = c.word(g_TkMenuIShopSelWindow);
    let sel = read_selection(c, w);
    let id = stock_id(c, p, sel);
    let count = call::<i32>(c, F_MsGetSaveItemNum, &[(id as i32).into()]);
    let msg = if count >= 99 {
        call::<u32>(c, F_TkMenuMainMes, &[0x19i32.into()])
    } else {
        call::<u32>(c, F_TkMenuMainMes, &[0x1ai32.into()])
    };
    call::<u32>(c, F_TkMenuOpenSubCmdWindow, &[msg.into(), 0u32.into(), 0u32.into()]);
    let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
    c.set_u8(yn + task::LAYER, 4);
    c.set_int(state, 0xe);
    None
}

/// One pass of the controller's switch. `None` leaves the switch; `Some(next)` goes back to it with `next`.
fn ishop_step(c: &mut Ctx, state: u32, st: i32) -> Option<i32> {
    match st {
        0 => {
            ishop_init_tables(c);
            c.set_int(state, 1);
            ishop_load_price(c, state);
            None
        }
        1 => {
            ishop_load_price(c, state);
            None
        }
        2 => {
            if call::<i32>(c, F_TkCdReadSync, &[1i32.into()]) == 0 {
                c.set_int(state, 3);
            }
            None
        }
        3 => {
            let table = c.word(g_TkMenuIShopStockTable);
            call::<()>(c, F_TkCdReadNB, &[0x2fi32.into(), 3i32.into(), table.into()]);
            c.set_int(state, 4);
            ishop_case4(c, state)
        }
        4 => ishop_case4(c, state),
        5 => {
            if call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) > 0 {
                None
            } else {
                c.set_int(state, 7);
                Some(7)
            }
        }
        6 => {
            call::<()>(c, F_TkMenuRestartSubCmdWindow2, &[]);
            c.set_int(state, 7);
            Some(7)
        }
        7 => ishop_case7(c, state),
        8 | 9 => {
            menu_ishop_restart_sel_window(c);
            c.set_int(state, 0xa);
            None
        }
        0xa => ishop_case_a(c, state),
        0xb => {
            c.set_int(state, 0xf);
            None
        }
        0xd => ishop_case_d(c, state),
        0xe => {
            let yn = call::<u32>(c, F_TOMenuGetYesNoWindow, &[]);
            if yn != 0 && c.i8(yn + task::SELECTION_STEP) != 0 {
                call::<()>(c, F_TOMenuCloseYesNoWindow, &[]);
                c.set_int(state, 9);
            }
            None
        }
        0xf => {
            let src = c.word(g_TkMenuIShopSelWindow);
            menu_shop_open_buy_window(c, src);
            c.set_int(state, 0x10);
            None
        }
        0x10 => {
            let w = c.word(g_TkMenuIShopBuyWindow);
            if c.i8(w + task::SELECTION_STEP) < 0 {
                return Some(0x12);
            }
            if c.i8(w + task::SELECTION_STEP) != 0 {
                return Some(0x11);
            }
            None
        }
        0x11 | 0x12 => {
            tk_menu_ishop_close_window(c);
            c.set_int(state, 9);
            None
        }
        0x13 | 0x14 => {
            menu_ishop_restart_sell_window(c);
            c.set_int(state, 0x15);
            None
        }
        0x15 => {
            let w = c.word(g_TkMenuIShopSellListWindow);
            if c.i8(w + task::SELECTION_STEP) < 0 {
                c.set_int(state, 0x17);
                return None;
            }
            if c.i8(w + task::SELECTION_STEP) != 0 {
                play_se(c, 0x8000_0001);
                return Some(0x16);
            }
            None
        }
        0x16 => {
            c.set_int(state, 0x1a);
            None
        }
        0xc | 0x17 => {
            c.set_int(state, 6);
            None
        }
        0x1a => {
            let src = c.word(g_TkMenuIShopSellListWindow);
            menu_shop_open_sell_window(c, src);
            c.set_int(state, 0x1b);
            None
        }
        0x1b => {
            let w = c.word(g_TkMenuIShopSellWindow);
            if c.i8(w + task::SELECTION_STEP) < 0 {
                return Some(0x1d);
            }
            if c.i8(w + task::SELECTION_STEP) != 0 {
                return Some(0x1c);
            }
            None
        }
        0x1c => {
            tk_menu_ishop_close_window2(c);
            call::<()>(c, F_TkMn2RefreshList, &[7i32.into()]);
            c.set_int(state, 0x14);
            None
        }
        0x1d => {
            tk_menu_ishop_close_window2(c);
            c.set_int(state, 0x14);
            None
        }
        0x1e => {
            menu_ishop_close_sell_window(c);
            menu_ishop_close_sel_window(c);
            call::<i32>(c, F_TkMn2SetMainFrameRatioDiff, &[0x10i32.into()]);
            c.set_int(state, 0x1f);
            None
        }
        0x1f => {
            if call::<i32>(c, F_TkMn2GetMainFrameRatio, &[]) >= 0x80 {
                c.set_int(state, 0x20);
            }
            None
        }
        0x20 => {
            call::<()>(c, F_TkMenuCloseSubCmdWindow, &[]);
            call::<()>(c, F_TkMenuMainSleepMenu, &[0xdi32.into()]);
            None
        }
        _ => None,
    }
}

pub fn tk_menu_ctrl_ishop(c: &mut Ctx, o: u32) {
    let state = o + task::CONTROL;
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let mut st = c.int(state);
    while let Some(next) = ishop_step(c, state, st) {
        st = next;
    }
}

pub fn tk_menu_ishop_draw_debug(c: &mut Ctx) {
    draw_begin(c);
    call::<()>(c, F_TkMn2DrawKickSyncPacket, &[]);
    tk_menu_ishop_debug_draw(c);
}

pub fn tk_menu_ishop_load_layout(c: &mut Ctx) {
    tk_mn2_get_ishop_pos(c);
    call::<()>(c, F_TkMn2GetWShopPos, &[]);
    call::<()>(c, F_TkMn2GetStatusPos, &[]);
}

pub fn tk_menu_ishop_activate(c: &mut Ctx, _a: i32, b: i32) {
    c.set_int(g_TkMenuIShopShopId, b);
    call::<()>(c, F_TkMn2SeqStartScene, &[g_TkMn2IShopSeqScene0.into()]);
}

pub fn tk_menu_ishop_close_all(c: &mut Ctx) {
    tk_menu_ishop_close_window3(c);
    call::<()>(c, F_TkMenuCloseSubCmdWindow, &[]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2IShopSeqScene0.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2IShopSeqScene9.into()]);
    call::<()>(c, F_TkMn2SeqStopScene, &[g_TkMn2IShopSeqScene18.into()]);
}

pub fn tk_menu_ishop_remove_nop(_c: &mut Ctx) {}

pub fn tk_menu_ishop_debug_draw(c: &mut Ctx) {
    let pad = call::<u16>(c, F_TOMenuGetControlPad, &[]) as i32;
    let rep = call::<u16>(c, F_TOMenuGetControlPadRep, &[]) as i32;
    let trg = call::<u16>(c, F_TOMenuGetControlPadTrg, &[]) as i32;
    if call::<i32>(c, F_TODebugGetPadPrintFlag, &[]) != 0 {
        call::<()>(c, F_TODapsSetPos, &[0x138i32.into(), 0xb0i32.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugNewlineStr.into()]);
        let max = call::<u32>(c, F_TkMn2GetDrawEndMax, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugMaxFmt.into(), max.into()]);
        let free = call::<i32>(c, F_TkMenuMainCountFreeWindows, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugFreeFmt.into(), free.into()]);
        let frame = call::<i32>(c, F_TkMenuGetFrameCount, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugTimerFmt.into(), frame.into()]);
        let shop_id = c.int(g_TkMenuIShopShopId);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugShopIdFmt.into(), shop_id.into()]);
        let ratio = call::<i32>(c, F_Get_g_AtelShopRatio, &[]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugRatioFmt.into(), ratio.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugPadFmt.into(), pad.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugPadRepeatFmt.into(), rep.into()]);
        call::<()>(c, F_TODapsPrintf, &[g_TkMenuIShopDebugPadTriggerFmt.into(), trg.into()]);
        let sub = c.word(g_TkMenuSubCmdWindow0);
        call::<()>(c, F_TkMenuDebugPrintTaskState, &[g_TkMenuIShopDebugSubLabel.into(), sub.into()]);
        let buy = c.word(g_TkMenuIShopSelWindow);
        call::<()>(c, F_TkMenuDebugPrintTaskState, &[g_TkMenuIShopDebugBuyLabel.into(), buy.into()]);
        let sell = c.word(g_TkMenuIShopSellListWindow);
        call::<()>(c, F_TkMenuDebugPrintTaskState, &[g_TkMenuIShopDebugSellLabel.into(), sell.into()]);
        let buy_num = c.word(g_TkMenuIShopBuyWindow);
        call::<()>(c, F_TkMenuDebugPrintTaskState, &[g_TkMenuIShopDebugBuyNumLabel.into(), buy_num.into()]);
        let sell_num = c.word(g_TkMenuIShopSellWindow);
        call::<()>(c, F_TkMenuDebugPrintTaskState, &[g_TkMenuIShopDebugSellNumLabel.into(), sell_num.into()]);
        call::<()>(
            c,
            F_TkMenuDebugPrintProcState,
            &[g_TkMenuIShopDebugCtrlLabel.into(), g_TkMenuIShopProcs.into()],
        );
    }
}

game! {
    F_TkMn2GetIShopPos => tk_mn2_get_ishop_pos();
    F_MenuIShop_Start => menu_ishop_start();
    F_MenuShop_Price => menu_shop_price(i32) -> i32;
    F_MenuShop_SellPrice => menu_shop_sell_price(i32) -> i32;
    F_MenuIShop_CountSlots => menu_ishop_count_slots();
    F_MenuShop_BuyWindowCtrl => menu_shop_buy_window_ctrl(u32);
    F_MenuShop_DrawBuySellPanel => menu_shop_draw_buy_sell_panel(u32);
    F_MenuShop_BuyWindowCanClose => menu_shop_buy_window_can_close(u32) -> i32;
    F_MenuShop_OpenBuyWindow => menu_shop_open_buy_window(u32) -> u32;
    F_TkMenuIShopCloseWindow => tk_menu_ishop_close_window();
    F_MenuShop_SellWindowCtrl => menu_shop_sell_window_ctrl(u32);
    F_MenuShop_DrawSellPanel => menu_shop_draw_sell_panel(u32);
    F_MenuShop_SellWindowCanClose => menu_shop_sell_window_can_close(u32) -> i32;
    F_MenuShop_OpenSellWindow => menu_shop_open_sell_window(u32) -> u32;
    F_TkMenuIShopCloseWindow2 => tk_menu_ishop_close_window2();
    F_MenuIShop_BuyWindowCtrl => menu_ishop_buy_window_ctrl(u32);
    F_MenuShop_CanBuy => menu_shop_can_buy(i32) -> i32;
    F_MenuShop_DrawRow => menu_shop_draw_row(u32, i32, i32, i32, i32, u32);
    F_MenuShop_DrawRows => menu_shop_draw_rows(u32, i32, i32, i32, i32, u32);
    F_MenuIShop_BuyListCursor => menu_ishop_buy_list_cursor(u32, i32, i32);
    F_MenuIShop_BuyListDraw => menu_ishop_buy_list_draw(u32);
    F_MenuIShop_SelWindowCanClose => menu_ishop_sel_window_can_close(u32) -> i32;
    F_MenuIShop_OpenSelWindow => menu_ishop_open_sel_window() -> u32;
    F_MenuIShop_CloseSelWindow => menu_ishop_close_sel_window();
    F_MenuIShop_RestartSelWindow => menu_ishop_restart_sel_window();
    F_MenuIShop_SellWindowCtrl => menu_ishop_sell_window_ctrl(u32);
    F_MenuItem_DrawRow => menu_item_draw_row(u32, i32, i32, i32, i32);
    F_MenuItem_DrawRowPairs => menu_item_draw_row_pairs(u32, i32, i32, i32, i32);
    F_MenuIShop_SellWindowCursor => menu_ishop_sell_window_cursor(u32, i32, i32);
    F_MenuIShop_DrawSellWindow => menu_ishop_draw_sell_window(u32);
    F_MenuIShop_SellWindowCanClose => menu_ishop_sell_window_can_close(u32) -> i32;
    F_MenuIShop_UsableByte => menu_ishop_usable_byte(u32, i32, i32) -> i32;
    F_MenuIShop_OpenSellWindow => menu_ishop_open_sell_window() -> u32;
    F_MenuIShop_CloseSellWindow => menu_ishop_close_sell_window();
    F_MenuIShop_RestartSellWindow => menu_ishop_restart_sell_window();
    F_MenuIShop_Window3CtrlNop => menu_ishop_window3_ctrl_nop(u32);
    F_MenuIShop_DrawGil => menu_ishop_draw_gil(u32);
    F_MenuIShop_Window3CanClose => menu_ishop_window3_can_close(u32) -> i32;
    F_MenuIShop_OpenWindow3 => menu_ishop_open_window3() -> u32;
    F_TkMenuIShopCloseWindow3 => tk_menu_ishop_close_window3();
    F_TkMenuCtrlIShop => tk_menu_ctrl_ishop(u32);
    F_TkMenuIShopDrawDebug => tk_menu_ishop_draw_debug();
    F_TkMenuIShopLoadLayout => tk_menu_ishop_load_layout();
    F_TkMenuIShopActivate => tk_menu_ishop_activate(i32, i32);
    F_TkMenuIShopCloseAll => tk_menu_ishop_close_all();
    F_TkMenuIShopRemoveNop => tk_menu_ishop_remove_nop();
    F_TkMenuIShopDebugDraw => tk_menu_ishop_debug_draw();
}
