//! Menu helpers: movie message image, message boxes, and scroll bars.
use crate::prelude::*;

mod gs_ad_packet {
    pub const DATA: u32 = 0x0;
    pub const REG: u32 = 0x8;
    pub const SIZE: u32 = 0x10;
}

pub fn to_mkp_movie_message_image(c: &mut Ctx, a: i32, b: i32, cv: i32, d: i32, e: i32) {
    let cur = c.word(g_TOPktCursor);
    let r = to_adp_movie_image(c, cur, a, b, cv, d, e);
    c.set_word(g_TOPktCursor, r);
}

pub fn to_adp_movie_image(c: &mut Ctx, list: u32, tex: i32, x: i32, y: i32, w: i32, h: i32) -> u32 {
    let p = list;
    c.set_long(
        p + gs_ad_packet::SIZE * 0 + gs_ad_packet::DATA,
        0xF08E_4000_0000_8001u64,
    );
    c.set_long(
        p + gs_ad_packet::SIZE * 0 + gs_ad_packet::REG,
        0x0431_4314_3143_1EEEu64,
    );
    c.set_long(
        p + gs_ad_packet::SIZE * 1 + gs_ad_packet::DATA,
        0x8000_0000_44u64,
    );
    c.set_long(p + gs_ad_packet::SIZE * 1 + gs_ad_packet::REG, 0x42u64);
    c.set_long(p + gs_ad_packet::SIZE * 2 + gs_ad_packet::DATA, 0xFu64);
    c.set_long(p + gs_ad_packet::SIZE * 2 + gs_ad_packet::REG, 0x47u64);

    let mut cur: u32 = call(
        c,
        F_TOAdpTEX0,
        &[
            p.wrapping_add(gs_ad_packet::SIZE * 3).into(),
            tex.into(),
            8i32.into(),
            0i32.into(),
            9i32.into(),
            7i32.into(),
            1i32.into(),
            0i32.into(),
            0i32.into(),
            0i32.into(),
            0i32.into(),
            0i32.into(),
            2i32.into(),
        ],
    );

    cur = call(
        c,
        F_TOAdpWords4,
        &[cur.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into()],
    );
    cur = call(c, F_TOAdpXY2, &[cur.into(), 0i32.into(), 0i32.into()]);
    cur = call(c, F_TOAdpXYZ2Offset, &[cur.into(), x.into(), y.into()]);
    cur = call(
        c,
        F_TOAdpWords4,
        &[cur.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into()],
    );
    cur = call(c, F_TOAdpXY2, &[cur.into(), 0x200i32.into(), 0i32.into()]);
    cur = call(
        c,
        F_TOAdpXYZ2Offset,
        &[cur.into(), x.wrapping_add(w).into(), y.into()],
    );
    cur = call(
        c,
        F_TOAdpWords4,
        &[cur.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into()],
    );
    cur = call(c, F_TOAdpXY2, &[cur.into(), 0i32.into(), 0x80i32.into()]);
    cur = call(
        c,
        F_TOAdpXYZ2Offset,
        &[cur.into(), x.into(), y.wrapping_add(h).into()],
    );
    cur = call(
        c,
        F_TOAdpWords4,
        &[cur.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into(), 0x80i32.into()],
    );
    cur = call(c, F_TOAdpXY2, &[cur.into(), 0x200i32.into(), 0x80i32.into()]);
    cur = call(
        c,
        F_TOAdpXYZ2Offset,
        &[cur.into(), x.wrapping_add(w).into(), y.wrapping_add(h).into()],
    );
    cur
}

pub fn to_draw_mes_box(c: &mut Ctx, id: u32, x: i32, y: i32, z: i32) {
    let w = c.i16(g_TOMesBoxW) as i32;
    let h = c.i16(g_TOMesBoxH) as i32;
    let color0 = c.int(g_TOMesBoxColor0);
    let color1 = c.int(g_TOMesBoxColor1);
    call::<()>(
        c,
        F_TOMakePktBoxXYWHRGBA,
        &[
            x.wrapping_add(4).into(),
            y.wrapping_add(4).into(),
            w.into(),
            h.into(),
            0i32.into(),
            0i32.into(),
            0i32.into(),
            0x80i32.into(),
        ],
    );
    call::<()>(
        c,
        F_TOMkpSheetABoxXYWHC2,
        &[x.into(), y.into(), w.into(), h.into(), color0.into(), color1.into()],
    );
    call::<()>(
        c,
        F_TOMkpBaseMesFont,
        &[id.into(), x.wrapping_add(15).into(), y.wrapping_add(2).into(), z.into()],
    );
}

pub fn to_draw_mes_box_fit(c: &mut Ctx, text: u32, x: i32, y: i32, z: i32) {
    with_stack(c, 4, |c, size| {
        call::<u32>(
            c,
            F__TOGetMessageWH,
            &[
                0i32.into(),
                text.into(),
                size.into(),
                size.wrapping_add(2).into(),
                0i32.into(),
                0i32.into(),
            ],
        );
        let size0 = c.i16(size) as i32;
        let h = c.i16(g_TOMesBoxH) as i32;
        let color0 = c.int(g_TOMesBoxColor0);
        let color1 = c.int(g_TOMesBoxColor1);
        call::<()>(
            c,
            F_TOMakePktBoxXYWHRGBA,
            &[
                x.wrapping_add(4).into(),
                y.wrapping_add(4).into(),
                0x1DEi32.wrapping_sub(size0).into(),
                h.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
                0x80i32.into(),
            ],
        );
        call::<()>(
            c,
            F_TOMkpSheetABoxXYWHC2,
            &[
                x.into(),
                y.into(),
                0x1E2i32.wrapping_sub(size0).into(),
                h.into(),
                color0.into(),
                color1.into(),
            ],
        );
        call::<()>(
            c,
            F_TOMkpBaseMesFont,
            &[text.into(), x.wrapping_add(0xF).into(), y.wrapping_add(2).into(), z.into()],
        );
    });
}

pub fn to_adp_scroll_bar(
    c: &mut Ctx,
    pkt: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    pos: i32,
    page: i32,
    total: i32,
) -> u32 {
    let x2 = x.wrapping_add(w);
    let y2 = y.wrapping_add(h);
    let ix2 = x2.wrapping_sub(1);
    let mut dx1 = x.wrapping_add(1) as f64;
    let mut dy1 = y as f64;
    let dx2 = ix2 as f64;
    let mut dy2 = y2 as f64;
    if page >= total {
        return pkt;
    }
    let step = (dy2 - dy1) / total as f64;
    dy1 = dy1 + step * pos as f64;
    dy2 = dy1 + step * page as f64;
    if pos == 0 {
        dy1 = y as f64;
    }
    if pos.wrapping_add(page) >= total {
        dy2 = y2 as f64;
    }
    let pkt = call::<u32>(
        c,
        F_TOAdpBoxXY2RGBA,
        &[
            pkt.into(),
            x.into(),
            y.into(),
            x2.into(),
            y2.into(),
            0x11i32.into(),
            0x11i32.into(),
            0x11i32.into(),
            0x80i32.into(),
        ],
    );
    call::<u32>(
        c,
        F_TOAdpBoxXY2RGBA,
        &[
            pkt.into(),
            (dx1 as i32).into(),
            (dy1 as i32).into(),
            (dx2 as i32).into(),
            (dy2 as i32).into(),
            0xF0i32.into(),
            0xF0i32.into(),
            0xF0i32.into(),
            0x80i32.into(),
        ],
    )
}

pub fn to_draw_scroll_bar(c: &mut Ctx, x: i32, y: i32, w: i32, h: i32, pos: i32, page: i32, total: i32) {
    let x2 = x.wrapping_add(w);
    let y2 = y.wrapping_add(h);
    let ix2 = x2.wrapping_sub(1);
    let mut dx1 = x.wrapping_add(1) as f64;
    let mut dy1 = y as f64;
    let dx2 = ix2 as f64;
    let mut dy2 = y2 as f64;
    if page >= total {
        return;
    }
    let step = (dy2 - dy1) / total as f64;
    dy1 = dy1 + step * pos as f64;
    dy2 = dy1 + step * page as f64;
    if pos == 0 {
        dy1 = y as f64;
    }
    if pos.wrapping_add(page) >= total {
        dy2 = y2 as f64;
    }
    call::<()>(
        c,
        F_TOMakePktBoxXY2RGBA,
        &[
            x.into(),
            y.into(),
            x2.into(),
            y2.into(),
            0x11i32.into(),
            0x11i32.into(),
            0x11i32.into(),
            0x80i32.into(),
        ],
    );
    call::<()>(
        c,
        F_TOMakePktBoxXY2RGBA,
        &[
            (dx1 as i32).into(),
            (dy1 as i32).into(),
            (dx2 as i32).into(),
            (dy2 as i32).into(),
            0xF0i32.into(),
            0xF0i32.into(),
            0xF0i32.into(),
            0x80i32.into(),
        ],
    );
    call::<()>(c, F_TOCtrlPkt, &[]);
}

game! {
    F_TOMkpMovieMessageImage => to_mkp_movie_message_image(i32, i32, i32, i32, i32);
    F_TOAdpMovieImage => to_adp_movie_image(u32, i32, i32, i32, i32, i32) -> u32;
    F_TODrawMesBox => to_draw_mes_box(u32, i32, i32, i32);
    F_TODrawMesBoxFit => to_draw_mes_box_fit(u32, i32, i32, i32);
    F_TOAdpScrollBar => to_adp_scroll_bar(u32, i32, i32, i32, i32, i32, i32, i32) -> u32;
    F_TODrawScrollBar => to_draw_scroll_bar(i32, i32, i32, i32, i32, i32, i32);
}
