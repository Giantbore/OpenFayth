//! Draws character status/name/HP-MP plates for the menu.

use crate::prelude::*;

pub fn to_menu_draw_chr_status_plate(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32) -> u32 {
    with_stack(c, 0x20, |c, buf| {
        let w: i32 = c.i16(g_TOChrPlateWidth) as i32;
        c.set_word(g_TOPktCursor, list);

        if a >= 0 && a < 8 {
            let color0: u32 = c.word(g_TOChrPlateColor0);
            let color1: u32 = c.word(g_TOChrPlateColor1);
            call::<i32>(
                c,
                F_TODrawMenuPlateXYWC2_Rfix,
                &[4i32.into(), 5i32.into(), b.into(), y.into(), w.into(), color0.into(), color1.into()],
            );

            let name: u32 = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
            let dmg_class: i32 = call::<i32>(c, F_MenuPlayer_DamageClass, &[a.into()]);
            let name_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateNameX) as i32);
            let name_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateNameY) as i32);
            call::<()>(
                c,
                F_TOMkpBaseMesFont,
                &[name.into(), name_x.into(), name_y.into(), dmg_class.into()],
            );

            let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
            let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0x21i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

            let hp: i32 = call::<i32>(c, F_TkMenuGetHP, &[a.into()]);
            let max_hp: i32 = call::<i32>(c, F_TkMenuGetMaxHP, &[a.into()]);
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuHpFmt.into(), hp.into(), max_hp.into()]);
            let hp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpX) as i32);
            let hp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpY) as i32);
            call::<()>(
                c,
                F_TOMkpFont3d80StringColour,
                &[buf.into(), hp_x.into(), hp_y.into(), 0x25i32.into()],
            );

            let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
            let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0x22i32.into(), mp_icon_x.into(), mp_icon_y.into()]);

            let mp: i32 = call::<i32>(c, F_TkMenuGetMP, &[a.into()]);
            let max_mp: i32 = call::<i32>(c, F_TkMenuGetMaxMP, &[a.into()]);
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuMpFmt.into(), mp.into(), max_mp.into()]);
            let mp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpX) as i32);
            let mp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpY) as i32);
            call::<()>(
                c,
                F_TOMkpFont3d80StringColour,
                &[buf.into(), mp_x.into(), mp_y.into(), 0x25i32.into()],
            );

            call::<()>(
                c,
                F_TOMkpShapeXYWHC2,
                &[
                    0xE7i32.into(),
                    0i32.into(),
                    y.into(),
                    0x200i32.into(),
                    0i32.into(),
                    0x80808080u32.into(),
                    0x80808080u32.into(),
                ],
            );

            let ap_base_x: i32 = c.i16(g_TOChrPlateApBaseX) as i32;
            let ap_base_y: i32 = c.i16(g_TOChrPlateApBaseY) as i32;
            let ap_icon_x: i32 = b.wrapping_add(ap_base_x).wrapping_add(0x68);
            let ap_icon_y: i32 = y.wrapping_add(ap_base_y);
            call::<()>(c, F_TOMkpShapeXY, &[0x107i32.into(), ap_icon_x.into(), ap_icon_y.into()]);

            let sp: i32 = call::<i32>(c, F_TkMenuGetSP, &[a.into()]);
            let slv_x: i32 = b
                .wrapping_add(ap_base_x)
                .wrapping_add(c.i16(g_TOChrPlateSLvValueDX) as i32);
            let slv_y: i32 = y
                .wrapping_add(ap_base_y)
                .wrapping_add(c.i16(g_TOChrPlateSLvValueDY) as i32);
            call::<i32>(
                c,
                F_TOMkpValueFontMClutRight,
                &[sp.into(), slv_x.into(), slv_y.into(), 0i32.into()],
            );

            let next_ap: i32 = call::<i32>(c, F_MsGetNextAP, &[a.into()]);
            let save_next_ap: i32 = call::<i32>(c, F_MsGetSaveNextAP, &[a.into()]);
            let ap_val: i32 = next_ap.wrapping_sub(save_next_ap);
            let ap_x: i32 = b.wrapping_add(ap_base_x).wrapping_add(0x8B);
            let ap_y: i32 = y.wrapping_add(ap_base_y).wrapping_sub(0xD);
            call::<()>(
                c,
                F_TOMkpValueFont3d80,
                &[ap_val.into(), ap_x.into(), ap_y.into(), 0x25i32.into()],
            );
        } else {
            /* DEBT(TYPE): this call was compiled with a void prototype */
            let color0: u32 = c.word(g_TOChrPlateColor0);
            let color1: u32 = c.word(g_TOChrPlateColor1);
            call::<i32>(
                c,
                F_TODrawMenuPlateXYWC2_Rfix,
                &[
                    0xCCi32.into(),
                    0xCDi32.into(),
                    b.into(),
                    y.into(),
                    w.into(),
                    color0.into(),
                    color1.into(),
                ],
            );

            let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
            let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0xE9i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

            let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
            let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0xEAi32.into(), mp_icon_x.into(), mp_icon_y.into()]);

            call::<()>(
                c,
                F_TOMkpShapeXYWHC2,
                &[
                    0xE7i32.into(),
                    0i32.into(),
                    y.into(),
                    0x200i32.into(),
                    0i32.into(),
                    0x80808080u32.into(),
                    0x80808080u32.into(),
                ],
            );

            let ap_base_x: i32 = c.i16(g_TOChrPlateApBaseX) as i32;
            let ap_base_y: i32 = c.i16(g_TOChrPlateApBaseY) as i32;
            let ap_icon_x: i32 = b.wrapping_add(ap_base_x).wrapping_add(0x68);
            let ap_icon_y: i32 = y.wrapping_add(ap_base_y);
            call::<()>(c, F_TOMkpShapeXY, &[0x107i32.into(), ap_icon_x.into(), ap_icon_y.into()]);
        }

        c.word(g_TOPktCursor)
    })
}

pub fn to_menu_draw_chr_small_plate(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32) -> u32 {
    with_stack(c, 0x20, |c, buf| {
        let w: i32 = c.i16(g_TOChrPlateWidth) as i32;
        c.set_word(g_TOPktCursor, list);

        if a >= 0 && a < 8 {
            let color0: u32 = c.word(g_TOChrPlateColor0);
            let color1: u32 = c.word(g_TOChrPlateColor1);
            call::<i32>(
                c,
                F_TODrawMenuPlateXYWC2_Rfix,
                &[4i32.into(), 5i32.into(), b.into(), y.into(), w.into(), color0.into(), color1.into()],
            );

            let name: u32 = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
            let dmg_class: i32 = call::<i32>(c, F_MenuPlayer_DamageClass, &[a.into()]);
            let name_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateNameX) as i32);
            let name_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateNameY) as i32);
            call::<()>(
                c,
                F_TOMkpBaseMesFont,
                &[name.into(), name_x.into(), name_y.into(), dmg_class.into()],
            );

            let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
            let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0x21i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

            let hp: i32 = call::<i32>(c, F_TkMenuGetHP, &[a.into()]);
            let max_hp: i32 = call::<i32>(c, F_TkMenuGetMaxHP, &[a.into()]);
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuHpFmt.into(), hp.into(), max_hp.into()]);
            let hp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpX) as i32);
            let hp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpY) as i32);
            call::<()>(
                c,
                F_TOMkpFont3d80StringColour,
                &[buf.into(), hp_x.into(), hp_y.into(), 0x25i32.into()],
            );

            let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
            let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0x22i32.into(), mp_icon_x.into(), mp_icon_y.into()]);

            let mp: i32 = call::<i32>(c, F_TkMenuGetMP, &[a.into()]);
            let max_mp: i32 = call::<i32>(c, F_TkMenuGetMaxMP, &[a.into()]);
            call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuMpFmt.into(), mp.into(), max_mp.into()]);
            let mp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpX) as i32);
            let mp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpY) as i32);
            call::<()>(
                c,
                F_TOMkpFont3d80StringColour,
                &[buf.into(), mp_x.into(), mp_y.into(), 0x25i32.into()],
            );

            call::<()>(
                c,
                F_TOMkpShapeXYWHC2,
                &[
                    0xE7i32.into(),
                    0i32.into(),
                    y.into(),
                    0x200i32.into(),
                    0i32.into(),
                    0x80808080u32.into(),
                    0x80808080u32.into(),
                ],
            );
        } else {
            /* DEBT(TYPE): this call was compiled with a void prototype */
            let color0: u32 = c.word(g_TOChrPlateColor0);
            let color1: u32 = c.word(g_TOChrPlateColor1);
            call::<i32>(
                c,
                F_TODrawMenuPlateXYWC2_Rfix,
                &[
                    0xCCi32.into(),
                    0xCDi32.into(),
                    b.into(),
                    y.into(),
                    w.into(),
                    color0.into(),
                    color1.into(),
                ],
            );

            let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
            let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0xE9i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

            let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
            let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
            call::<()>(c, F_TOMkpShapeXY, &[0xEAi32.into(), mp_icon_x.into(), mp_icon_y.into()]);

            call::<()>(
                c,
                F_TOMkpShapeXYWHC2,
                &[
                    0xE7i32.into(),
                    0i32.into(),
                    y.into(),
                    0x200i32.into(),
                    0i32.into(),
                    0x80808080u32.into(),
                    0x80808080u32.into(),
                ],
            );
        }

        c.word(g_TOPktCursor)
    })
}

pub fn to_menu_draw_chr_hp_mp_plate_std(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32) -> u32 {
    to_menu_draw_chr_hp_mp_plate(c, list, a, b, y, 0)
}

pub fn to_menu_draw_chr_name_plate_std(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32) -> u32 {
    to_menu_draw_chr_name_plate(c, list, a, b, y, 1)
}

pub fn to_menu_draw_chr_hp_mp_plate(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32, d: i32) -> u32 {
    with_stack(c, 0x20, |c, buf| {
        c.set_word(g_TOPktCursor, list);

        let w: i32 = c.i16(g_TOChrPlateWidth) as i32;
        let color0: u32 = c.word(g_TOChrPlateAltColor0);
        let color1: u32 = c.word(g_TOChrPlateAltColor1);
        call::<i32>(
            c,
            F_TODrawMenuPlateXYWC2_Rfix,
            &[
                0xCCi32.into(),
                0xCDi32.into(),
                b.into(),
                y.into(),
                w.into(),
                color0.into(),
                color1.into(),
            ],
        );

        let name: u32 = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
        let name_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateNameX) as i32);
        let name_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateNameY) as i32);
        call::<()>(c, F_TOMkpBaseMesFont, &[name.into(), name_x.into(), name_y.into(), d.into()]);

        let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
        let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
        call::<()>(c, F_TOMkpShapeXY, &[0xE9i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

        let hp: i32 = call::<i32>(c, F_TkMenuGetHP, &[a.into()]);
        let max_hp: i32 = call::<i32>(c, F_TkMenuGetMaxHP, &[a.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuHpFmt.into(), hp.into(), max_hp.into()]);
        let hp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpX) as i32);
        let hp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpY) as i32);
        call::<()>(
            c,
            F_TOMkpFont3d80StringColour,
            &[buf.into(), hp_x.into(), hp_y.into(), 0x25i32.into()],
        );

        let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
        let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
        call::<()>(c, F_TOMkpShapeXY, &[0xEAi32.into(), mp_icon_x.into(), mp_icon_y.into()]);

        let mp: i32 = call::<i32>(c, F_TkMenuGetMP, &[a.into()]);
        let max_mp: i32 = call::<i32>(c, F_TkMenuGetMaxMP, &[a.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuMpFmt.into(), mp.into(), max_mp.into()]);
        let mp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpX) as i32);
        let mp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpY) as i32);
        call::<()>(
            c,
            F_TOMkpFont3d80StringColour,
            &[buf.into(), mp_x.into(), mp_y.into(), 0x25i32.into()],
        );

        call::<()>(
            c,
            F_TOMkpShapeXYWHC2,
            &[
                0xE7i32.into(),
                b.into(),
                y.into(),
                0x200i32.into(),
                0i32.into(),
                0x80808080u32.into(),
                0x80808080u32.into(),
            ],
        );

        c.word(g_TOPktCursor)
    })
}

pub fn to_menu_draw_chr_name_plate(c: &mut Ctx, list: u32, a: i32, b: i32, y: i32, d: i32) -> u32 {
    c.set_word(g_TOPktCursor, list);

    let w: i32 = c.i16(g_TOChrPlateWidth) as i32;
    let color0: u32 = c.word(g_TOChrPlateAltColor0);
    let color1: u32 = c.word(g_TOChrPlateAltColor1);
    call::<i32>(
        c,
        F_TODrawMenuPlateXYWC2_Rfix,
        &[
            0xCCi32.into(),
            0xCDi32.into(),
            b.into(),
            y.into(),
            w.into(),
            color0.into(),
            color1.into(),
        ],
    );

    let name: u32 = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
    let name_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateNameX) as i32);
    let name_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateNameY) as i32);
    call::<()>(c, F_TOMkpBaseMesFont, &[name.into(), name_x.into(), name_y.into(), d.into()]);

    call::<()>(
        c,
        F_TOMkpShapeXYWHC2,
        &[
            0xE7i32.into(),
            b.into(),
            y.into(),
            0x200i32.into(),
            0i32.into(),
            0x80808080u32.into(),
            0x80808080u32.into(),
        ],
    );

    c.word(g_TOPktCursor)
}

pub fn to_menu_draw_status_player_plate(c: &mut Ctx, a: i32, b: i32, y: i32) {
    with_stack(c, 0x20, |c, buf| {
        let w: i32 = c.i16(g_TOChrPlateWidth) as i32;

        call::<()>(c, F_TOMenuOpenPktBuffTmp, &[]);

        let color0: u32 = c.word(g_TOChrPlateColor0);
        let color1: u32 = c.word(g_TOChrPlateColor1);
        call::<i32>(
            c,
            F_TODrawMenuPlateXYWC2_Rfix,
            &[4i32.into(), 5i32.into(), b.into(), y.into(), w.into(), color0.into(), color1.into()],
        );

        let name: u32 = call::<u32>(c, F_TOGetSaveChrName, &[a.into()]);
        let dmg_class: i32 = call::<i32>(c, F_MenuPlayer_DamageClass, &[a.into()]);
        let name_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateNameX) as i32);
        let name_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateNameY) as i32);
        call::<()>(
            c,
            F_TOMkpBaseMesFont,
            &[name.into(), name_x.into(), name_y.into(), dmg_class.into()],
        );

        let hp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpIconX) as i32);
        let hp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpIconY) as i32);
        call::<()>(c, F_TOMkpShapeXY, &[0x21i32.into(), hp_icon_x.into(), hp_icon_y.into()]);

        let hp: i32 = call::<i32>(c, F_TkMenuGetHP, &[a.into()]);
        let max_hp: i32 = call::<i32>(c, F_TkMenuGetMaxHP, &[a.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuHpFmt.into(), hp.into(), max_hp.into()]);
        let hp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateHpX) as i32);
        let hp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateHpY) as i32);
        call::<()>(
            c,
            F_TOMkpFont3d80StringColour,
            &[buf.into(), hp_x.into(), hp_y.into(), 0x25i32.into()],
        );

        let mp_icon_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpIconX) as i32);
        let mp_icon_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpIconY) as i32);
        call::<()>(c, F_TOMkpShapeXY, &[0x22i32.into(), mp_icon_x.into(), mp_icon_y.into()]);

        let mp: i32 = call::<i32>(c, F_TkMenuGetMP, &[a.into()]);
        let max_mp: i32 = call::<i32>(c, F_TkMenuGetMaxMP, &[a.into()]);
        call::<i32>(c, F_sprintf, &[buf.into(), g_TOMenuMpFmt.into(), mp.into(), max_mp.into()]);
        let mp_x: i32 = b.wrapping_add(c.i16(g_TOChrPlateMpX) as i32);
        let mp_y: i32 = y.wrapping_add(c.i16(g_TOChrPlateMpY) as i32);
        call::<()>(
            c,
            F_TOMkpFont3d80StringColour,
            &[buf.into(), mp_x.into(), mp_y.into(), 0x25i32.into()],
        );

        let box_y: i32 = y.wrapping_add(0x21);
        call::<()>(
            c,
            F_TOMakePktBoxXYWHRGBA,
            &[
                0i32.into(),
                box_y.into(),
                0x200i32.into(),
                3i32.into(),
                0i32.into(),
                0i32.into(),
                0i32.into(),
                0x80i32.into(),
            ],
        );

        let ap_base_x: i32 = c.i16(g_TOChrPlateApBaseX) as i32;
        let ap_base_y: i32 = c.i16(g_TOChrPlateApBaseY) as i32;
        let ap_icon_x: i32 = b.wrapping_add(ap_base_x).wrapping_add(0x68);
        let ap_icon_y: i32 = y.wrapping_add(ap_base_y);
        call::<()>(c, F_TOMkpShapeXY, &[0x107i32.into(), ap_icon_x.into(), ap_icon_y.into()]);

        let sp: i32 = call::<i32>(c, F_TkMenuGetSP, &[a.into()]);
        let slv_x: i32 = b
            .wrapping_add(ap_base_x)
            .wrapping_add(c.i16(g_TOChrPlateSLvValueDX) as i32);
        let slv_y: i32 = y
            .wrapping_add(ap_base_y)
            .wrapping_add(c.i16(g_TOChrPlateSLvValueDY) as i32);
        call::<i32>(
            c,
            F_TOMkpValueFontMClutRight,
            &[sp.into(), slv_x.into(), slv_y.into(), 0i32.into()],
        );

        let next_ap: i32 = call::<i32>(c, F_MsGetNextAP, &[a.into()]);
        let save_next_ap: i32 = call::<i32>(c, F_MsGetSaveNextAP, &[a.into()]);
        let ap_val: i32 = next_ap.wrapping_sub(save_next_ap);
        let ap_x: i32 = b.wrapping_add(ap_base_x).wrapping_add(0x8B);
        let ap_y: i32 = y.wrapping_add(ap_base_y).wrapping_sub(0xD);
        call::<()>(
            c,
            F_TOMkpValueFont3d80,
            &[ap_val.into(), ap_x.into(), ap_y.into(), 0x25i32.into()],
        );

        call::<()>(c, F_TOMenuDrawKickTmp, &[]);
    });
}

game! {
    F_TOMenuDrawChrStatusPlate => to_menu_draw_chr_status_plate(u32, i32, i32, i32) -> u32;
    F_TOMenuDrawChrSmallPlate => to_menu_draw_chr_small_plate(u32, i32, i32, i32) -> u32;
    F_TOMenuDrawChrHpMpPlateStd => to_menu_draw_chr_hp_mp_plate_std(u32, i32, i32, i32) -> u32;
    F_TOMenuDrawChrNamePlateStd => to_menu_draw_chr_name_plate_std(u32, i32, i32, i32) -> u32;
    F_TOMenuDrawChrHpMpPlate => to_menu_draw_chr_hp_mp_plate(u32, i32, i32, i32, i32) -> u32;
    F_TOMenuDrawChrNamePlate => to_menu_draw_chr_name_plate(u32, i32, i32, i32, i32) -> u32;
    F_TOMenuDrawStatusPlayerPlate => to_menu_draw_status_player_plate(i32, i32, i32);
}
