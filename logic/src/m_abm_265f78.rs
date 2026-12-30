//! Nkz limit-break tables and Aeon gains, and the abmap special-panel checks (abm_265F78.c).
use crate::prelude::*;

mod abm_node_param {
    pub const FLAGS: u32 = 0x10;
    pub const ICON: u32 = 0x16;
}

pub fn nkz_get_tidus_limit_cursor_speed(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_NkzTidusLimitCursorSpeedTable.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn nkz_get_tidus_limit_target_width(c: &mut Ctx, i: i32) -> i32 {
    c.int(g_NkzTidusLimitTargetWidthTable.wrapping_add((i as u32).wrapping_mul(4)))
}

pub fn nkz_get_lulu_limit_time(c: &mut Ctx, _i: i32) -> f32 {
    4.0
}

pub fn nkz_get_lulu_limit_midare_count(c: &mut Ctx, a: i32) -> i32 {
    call::<u8>(c, F_MsGetRamChrMag, &[5.into()]);
    match a {
        0..=16 => 2,
        17 => 4,
        18 => 5,
        _ => 3,
    }
}

pub fn nkz_set_lulu_limit_tbl(c: &mut Ctx, kind: i32) {
    let lv = call::<u8>(c, F_MsGetRamChrMag, &[5.into()]) as i32;

    match kind {
        0..=3 => {
            let table = if lv < 35 {
                g_NkzLuluLimitSteps1122333344444444
            } else if lv < 60 {
                g_NkzLuluLimitSteps1111222222233333
            } else if lv < 100 {
                g_NkzLuluLimitSteps1111122222222222
            } else if lv < 200 {
                g_NkzLuluLimitSteps1111111122222222
            } else if lv < 255 {
                g_NkzLuluLimitSteps1111111111111222
            } else {
                g_NkzLuluLimitSteps1111111111111111
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        4..=7 => {
            let table = if lv < 25 {
                g_NkzLuluLimitSteps1123444444445555
            } else if lv < 45 {
                g_NkzLuluLimitSteps1122333344444444
            } else if lv < 90 {
                g_NkzLuluLimitSteps1111222222233333
            } else if lv < 200 {
                g_NkzLuluLimitSteps1111122222222222
            } else if lv < 255 {
                g_NkzLuluLimitSteps1111111122222222
            } else {
                g_NkzLuluLimitSteps1111111111111111
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        8..=14 => {
            let table = if lv < 40 {
                g_NkzLuluLimitSteps1123444444445555
            } else if lv < 75 {
                g_NkzLuluLimitSteps1122333344444444
            } else if lv < 100 {
                g_NkzLuluLimitSteps1111222222233333
            } else if lv < 200 {
                g_NkzLuluLimitSteps1111122222222222
            } else if lv < 255 {
                g_NkzLuluLimitSteps1111111122222222
            } else {
                g_NkzLuluLimitSteps1111111122222222
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        15..=16 => {
            let table = if lv < 30 {
                g_NkzLuluLimitSteps1123334444445555
            } else if lv < 50 {
                g_NkzLuluLimitSteps1122333344444444
            } else if lv < 100 {
                g_NkzLuluLimitSteps1111222222233333
            } else if lv < 200 {
                g_NkzLuluLimitSteps1111122222222222
            } else if lv < 255 {
                g_NkzLuluLimitSteps1111111122222222
            } else {
                g_NkzLuluLimitSteps1111111111111111
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        17 => {
            let table = if lv < 50 {
                g_NkzLuluLimitSteps1346666666666666
            } else if lv < 75 {
                g_NkzLuluLimitSteps1245555555555555
            } else if lv < 100 {
                g_NkzLuluLimitSteps1244445555555555
            } else if lv < 255 {
                g_NkzLuluLimitSteps1233334444555555
            } else {
                g_NkzLuluLimitSteps1122333344445555
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        18 => {
            let table = if lv < 40 {
                g_NkzLuluLimitSteps1357777777777777
            } else if lv < 75 {
                g_NkzLuluLimitSteps1356666666666666
            } else if lv < 150 {
                g_NkzLuluLimitSteps1346666666666666
            } else if lv < 255 {
                g_NkzLuluLimitSteps1345566666666666
            } else {
                g_NkzLuluLimitSteps1344555666666666
            };
            call::<()>(c, F_TOBtlSetLuluLimitTbl, &[table.into()]);
        }
        _ => {}
    }
}

pub fn abmap_scaled_level_value(c: &mut Ctx, a0: i32, a1: i32, a2: i32) -> i32 {
    let x = a0.wrapping_add(50);
    if a2 == 4 {
        return 100000;
    }
    let t1 = c.float(g_AbmapLevelScale.wrapping_add((a1 as u32).wrapping_mul(4)));
    let t2 = c.float(g_AbmapLevelScale.wrapping_add((a2 as u32).wrapping_mul(4)));
    ftoi(fmul(fmul(x as f32, t1), t2))
}

pub fn abmap_special_sphere_select_check(c: &mut Ctx, a: i32, b: i32, o: u32, ch: i32) -> i32 {
    let hit = match a {
        1 => c.u8(o + abm_node_param::ICON) == 0x12,
        2 => c.u8(o + abm_node_param::ICON) == 0x11,
        3 => c.u8(o + abm_node_param::ICON) == 0,
        4 => c.u8(o + abm_node_param::ICON) == 0x10,
        8 => {
            call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) == 0
                && c.u8(o + abm_node_param::ICON) == 0xF
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        9 => {
            call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) == 0
                && c.u8(o + abm_node_param::ICON) == 0xE
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        10 => {
            call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) == 0
                && c.u8(o + abm_node_param::ICON) == 0xC
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        11 => {
            call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) == 0
                && c.u8(o + abm_node_param::ICON) == 0xD
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        12 => {
            call::<i32>(c, F_abmap_chr_node, &[ch.into()]) != b
                && call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) != 0
        }
        13 => {
            call::<i32>(c, F_abmap_chr_node, &[ch.into()]) != b
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        14 => {
            let mut found = false;
            if call::<i32>(c, F_abmap_chr_node, &[ch.into()]) != b {
                for i in 0..7 {
                    if ch != i
                        && call::<i32>(c, F_MsGetSavePlyJoined, &[i.into()]) != 0
                        && call::<i32>(c, F_abmap_chr_node, &[i.into()]) == b
                    {
                        found = true;
                        break;
                    }
                }
            }
            found
        }
        15 => {
            call::<i32>(c, F_abmap_chr_node, &[ch.into()]) != b
                && (c.u16(o + abm_node_param::FLAGS) & 0x8000) == 0
        }
        5 | 6 | 7 | 16..=22 => c.u8(o + abm_node_param::ICON) == 1,
        23 => c.u8(o + abm_node_param::ICON).wrapping_sub(2) < 10,
        24 => {
            call::<i32>(c, F_abmap_check_getpanel, &[ch.into(), b.into()]) == 0
                && c.u8(o + abm_node_param::ICON).wrapping_sub(2) < 10
                && call::<i32>(c, F_abmap_check_getpanel_other, &[ch.into(), b.into()]) != 0
        }
        _ => false,
    };
    if hit {
        1
    } else {
        0
    }
}

pub fn abmap_para_get_special(c: &mut Ctx, action: i32, node_index: i32, player: i32) -> i32 {
    match action {
        1..=4 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[1.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel1, &[]);
            1
        }
        5 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x19.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        6 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x23.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        7 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x24.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        12..=15 => {
            call::<()>(c, F_abmap_set_chr_pos, &[player.into(), node_index.into()]);
            1
        }
        16 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[5.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        17 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[9.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        18 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0xD.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        19 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x11.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        20 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x15.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        21 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x1D.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        22 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[0x21.into(), node_index.into()]);
            call::<()>(c, F_abmap_snd_chg_panel0, &[]);
            1
        }
        23 => {
            call::<()>(c, F_abmap_cheng_panel_thunk, &[1.into(), node_index.into()]);
            for i in 0..7 {
                call::<()>(c, F_abmap_lost_panel, &[i.into(), node_index.into()]);
            }
            call::<()>(c, F_abmap_snd_chg_panel1, &[]);
            1
        }
        8..=11 | 24 => {
            call::<()>(c, F_abmap_get_panel, &[player.into(), node_index.into()]);
            1
        }
        _ => 0,
    }
}

pub fn nkz_aeon_gain_hp(c: &mut Ctx, _a: i32, n: i32) -> i32 {
    let r = ((n as f64).sqrt() * 0.25 + 16.0) as i32;
    if r == 0 {
        1
    } else {
        r
    }
}

pub fn nkz_aeon_gain_mp(c: &mut Ctx, _a: i32, n: i32) -> i32 {
    let r = ((n as f64).sqrt() * 2.0 / 3.0 + 10.0) as i32;
    if r == 0 {
        1
    } else {
        r
    }
}

game! {
    F_NkzGetTidusLimitCursorSpeed => nkz_get_tidus_limit_cursor_speed(i32) -> i32;
    F_NkzGetTidusLimitTargetWidth => nkz_get_tidus_limit_target_width(i32) -> i32;
    F_NkzGetLuluLimitTime => nkz_get_lulu_limit_time(i32) -> f32;
    F_NkzGetLuluLimitMidareCount => nkz_get_lulu_limit_midare_count(i32) -> i32;
    F_NkzSetLuluLimitTbl => nkz_set_lulu_limit_tbl(i32);
    F_AbmapScaledLevelValue => abmap_scaled_level_value(i32, i32, i32) -> i32;
    F_abmap_special_sphere_select_check => abmap_special_sphere_select_check(i32, i32, u32, i32) -> i32;
    F_abmap_para_get_special => abmap_para_get_special(i32, i32, i32) -> i32;
    F_NkzAeonGainHp => nkz_aeon_gain_hp(i32, i32) -> i32;
    F_NkzAeonGainMp => nkz_aeon_gain_mp(i32, i32) -> i32;
}
