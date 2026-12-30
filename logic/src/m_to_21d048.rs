//! Battle target selection and cursor memory, enemy limit gauges, status buff list and the parameter plate (tu_244, 0x21d048).
use crate::prelude::*;

/// `toTarget` (BattleTargetSelection).
mod tgt {
    pub const OWNER: u32 = 0x0;
    pub const COMMAND_ID: u32 = 0x2;
    pub const ALLY_MASK: u32 = 0x4;
    pub const ENEMY_MASK: u32 = 0x8;
    pub const PARTICIPANT_MASK: u32 = 0xc;
    pub const GROUP_MODE: u32 = 0x10;
    pub const GROUPS: u32 = 0x14;
    pub const CURSOR_MASK: u32 = 0x84;
    pub const EVENT1_MASK: u32 = 0x88;
    pub const EVENT0_MASK: u32 = 0x8c;
    pub const PREFERRED_SIDE_MASK: u32 = 0x90;
    pub const SWITCH_SIDE_MASK: u32 = 0x94;
    pub const ALIVE_MASK: u32 = 0x98;
    pub const RANGE_MASK: u32 = 0x9c;
    pub const EVENT_MASK: u32 = 0xa0;
    pub const ELIGIBLE_MASK: u32 = 0xa4;
    pub const SELECTED_MASK: u32 = 0xa8;
    pub const ALLY_COUNT: u32 = 0xac;
    pub const ALLY_GROUPS: u32 = 0xb0;
    pub const ENEMY_COUNT: u32 = 0x100;
    pub const ENEMY_GROUPS: u32 = 0x104;
    pub const SELECTED_ID: u32 = 0x124;
    pub const GROUP_COUNT: u32 = 0x126;
    pub const ACTIVE_GROUPS: u32 = 0x128;
    pub const CURSOR: u32 = 0x12c;
    pub const CAN_SWITCH_SIDE: u32 = 0x12e;
    pub const SIDE: u32 = 0x130;
    pub const PREVIOUS_CURSOR: u32 = 0x132;
}

/// BattleMenuWindow, stride 0xcc in g_TOBtlMenuWindowStack.
mod win {
    pub const OWNER: u32 = 0x8;
    pub const IS_TARGET: u32 = 0x2;
    pub const SELECTION_COUNT: u32 = 0xa;
    pub const SELECTION_INDEX: u32 = 0xb;
    pub const COMMAND_ID: u32 = 0xc;
    pub const SELECTED_ROWS: u32 = 0xe;
    pub const SELECTED_ITEMS: u32 = 0x16;
    pub const ITEMS: u32 = 0x20;
    pub const COUNT: u32 = 0x24;
    pub const COLS: u32 = 0x38;
    pub const ROWS: u32 = 0x3a;
    pub const TOP: u32 = 0x40;
    pub const CURSOR: u32 = 0x42;
    pub const TARGET_SIDE: u32 = 0xc4;
    pub const TARGET_MODE: u32 = 0xc6;
    pub const TARGET_MASK: u32 = 0xc8;
    pub const SIZE: u32 = 0xcc;
}

/// BattleCursorSave, [18][10] in g_TOBtlCursorSaveTable.
mod save {
    pub const IS_TARGET: u32 = 0x0;
    pub const SELECTION_COUNT: u32 = 0x2;
    pub const SELECTED_ROWS: u32 = 0x4;
    pub const SELECTED_ITEMS: u32 = 0xc;
    pub const COMMAND_ID: u32 = 0x14;
    pub const TOP: u32 = 0x16;
    pub const TARGET_SIDE: u32 = 0x18;
    pub const TARGET_MODE: u32 = 0x1a;
    pub const TARGET_MASK: u32 = 0x1c;
    pub const CURSOR: u32 = 0x20;
    pub const SIZE: u32 = 0x24;
}

/// PadBlock (toPad).
mod pad {
    pub const TRIGGER: u32 = 0x14;
    pub const REPEAT: u32 = 0x16;
}

/// TOBtlCursor, entries of g_TOBtlCursorQueue.
mod cursor_q {
    pub const KIND: u32 = 0x0;
    pub const X: u32 = 0x4;
    pub const Y: u32 = 0x6;
    pub const SIZE: u32 = 0x8;
}

/// BattleDamageGlyph, entries of g_TOBtlDamageGlyphs.
mod glyph {
    pub const X: u32 = 0x0;
    pub const Y: u32 = 0x2;
    pub const CODE: u32 = 0x8;
    pub const COLOR: u32 = 0xc;
    pub const SIZE: u32 = 0x10;
}

/// BtlLimitBar, entries of g_TOBtlEnemyLimitBars.
mod bar {
    pub const TARGET_WIDTH: u32 = 0x0;
    pub const WIDTH: u32 = 0x4;
    pub const SIZE: u32 = 0x10;
}

/// BattleActionData (command data returned by MsGetComData).
mod act {
    pub const TARGETING: u32 = 0x1a;
}

pub fn to_btl_make_status_buff(c: &mut Ctx, id: i32, out: u32) -> i32 {
    let mut count: i32 = 0;
    let mut bits = call::<i32>(c, F_MsMenuBitStatus, &[id.into()]);
    for i in 0i32..12 {
        if i == 11 {
            if call::<i32>(c, F_MsGetStatusThreat, &[id.into()]) == 1 {
                c.set_u16(out + count as u32 * 2, 0x1011);
                count += 1;
            }
        } else if ((bits >> i) & 1) != 0 {
            c.set_u16(out + count as u32 * 2, (i + 0x1006) as u16);
            count += 1;
        }
    }
    let cnts = call::<u32>(c, F_MsMenuCountStatus, &[id.into()]);
    for i in 0u32..13 {
        if c.u8(cnts + i) != 0 {
            c.set_u16(out + count as u32 * 2, (i + 0x1012) as u16);
            count += 1;
        }
    }
    bits = call::<i32>(c, F_MsMenuBitStatus2, &[id.into()]);
    for i in 0i32..15 {
        if ((bits >> i) & 1) != 0 {
            c.set_u16(out + count as u32 * 2, (i + 0x1020) as u16);
            count += 1;
        }
    }
    count
}

pub fn to_btl_draw_status_limit_gauge(c: &mut Ctx, val: i32, x: i32, y: i32) {
    let r1 = [x as i16, y as i16, c.i16(g_TOBtlGaugeFrameW), c.i16(g_TOBtlGaugeFrameH)];
    let r2 = [
        x.wrapping_add(c.i16(g_TOBtlGaugeFillOfsX) as i32).wrapping_sub(1) as i16,
        y.wrapping_add(c.i16(g_TOBtlGaugeFillOfsY) as i32) as i16,
        c.i16(g_TOBtlGaugeFillW),
        c.i16(g_TOBtlGaugeFillH),
    ];
    call::<()>(
        c,
        F_TOMakePktBoxXYWHRGBA,
        &[r1[0].into(), r1[1].into(), r1[2].into(), r1[3].into(), 0i32.into(), 0i32.into(), 0i32.into(), 0x80i32.into()],
    );
    if c.i16(g_TOBtlGaugeFillW) != 0 && val != 0 {
        if val >= c.i16(g_TOBtlGaugeFillW) as i32 {
            call::<()>(
                c,
                F_TOMakePktBoxXYWHRGBA,
                &[r2[0].into(), r2[1].into(), r2[2].into(), r2[3].into(), 0xF7i32.into(), 0x79i32.into(), 0x2Ei32.into(), 0x80i32.into()],
            );
        } else {
            call::<()>(
                c,
                F_TODrawBoxXYWHC2FW,
                &[r2[0].into(), r2[1].into(), val.into(), r2[3].into(), 0x808A_F8FFu32.into(), 0x8017_77E3u32.into(), r2[2].into()],
            );
        }
    }
}

pub fn to_btl_init_enemy_limit(c: &mut Ctx) {
    call::<()>(c, F_memset, &[g_TOBtlEnemyLimitBars.into(), 0i32.into(), 0x80i32.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlEnemyCount) {
        let id = c.u16(g_TOBtlEnemyIds + i as u32 * 2);
        if id != 0xFF && call::<i32>(c, F_MsGetChrLimitBarFlag, &[id.into()]) == 1 {
            let cur = call::<i32>(c, F_MsGetChrLimitGauge, &[id.into()]);
            let max = call::<i32>(c, F_MsGetChrLimitGaugeMax, &[id.into()]);
            // Division by zero gives 0.
            let val = if max == 0 {
                0
            } else {
                cur.wrapping_mul(c.i16(g_TOBtlGaugeFillW) as i32).wrapping_div(max)
            };
            let b = g_TOBtlEnemyLimitBars + i as u32 * bar::SIZE;
            c.set_int(b + bar::TARGET_WIDTH, val);
            c.set_int(b + bar::WIDTH, val);
        }
        i += 1;
    }
}

pub fn to_btl_ctrl_enemy_limit(c: &mut Ctx) {
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlEnemyCount) {
        let id = c.u16(g_TOBtlEnemyIds + i as u32 * 2);
        if id != 0xFF && call::<i32>(c, F_MsGetChrLimitBarFlag, &[id.into()]) == 1 {
            let b = g_TOBtlEnemyLimitBars + i as u32 * bar::SIZE;
            if call::<i32>(c, F_MsGetChrLimitGaugeMax, &[id.into()]) > 0 {
                let cur = call::<i32>(c, F_MsGetChrLimitGauge, &[id.into()]);
                let max = call::<i32>(c, F_MsGetChrLimitGaugeMax, &[id.into()]);
                let v = cur.wrapping_mul(c.i16(g_TOBtlGaugeFillW) as i32).wrapping_div(max);
                c.set_int(b + bar::TARGET_WIDTH, v);
            } else {
                c.set_int(b + bar::TARGET_WIDTH, 0);
            }
            if c.int(b + bar::WIDTH) < c.int(b + bar::TARGET_WIDTH) {
                let w = c.int(b + bar::WIDTH).wrapping_add(6);
                c.set_int(b + bar::WIDTH, w);
            }
            if c.int(b + bar::WIDTH) > c.int(b + bar::TARGET_WIDTH) {
                let t = c.int(b + bar::TARGET_WIDTH);
                c.set_int(b + bar::WIDTH, t);
            }
        }
        i += 1;
    }
}

pub fn to_btl_draw_enemy_limit(c: &mut Ctx) {
    call::<()>(c, F_TOMakePktScissor, &[0i32.into(), 0i32.into(), 0x1FFi32.into(), 0x19Fi32.into()]);
    with_stack(c, 8, |c, p| {
        let mut i: i32 = 0;
        while i < c.int(g_TOBtlEnemyCount) {
            let id = c.u16(g_TOBtlEnemyIds + i as u32 * 2);
            if id != 0xFF && call::<i32>(c, F_MsGetChrLimitBarFlag, &[id.into()]) == 1 {
                call::<()>(c, F_MsGetChrGroundPos, &[id.into(), p.into(), (p + 4).into()]);
                let x = c.int(p);
                let y = c.int(p + 4);
                let width = c.int(g_TOBtlEnemyLimitBars + i as u32 * bar::SIZE + bar::WIDTH);
                let half = c.i16(g_TOBtlGaugeFillW) as i32 / 2;
                to_btl_draw_status_limit_gauge(c, width, x.wrapping_sub(half), y);
            }
            i += 1;
        }
    });
}

pub fn to_btl_init_chr_num(c: &mut Ctx) {
    let ids = call::<u32>(c, F_TOGetSaveWindow, &[0i32.into(), 9i32.into(), g_TOBtlAllyCount.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlAllyCount) {
        let v = c.u16(ids + i as u32 * 2);
        c.set_u16(g_TOBtlAllyIds + i as u32 * 2, v);
        i += 1;
    }
    let ids = call::<u32>(c, F_TOGetSaveWindow, &[0i32.into(), 0xBi32.into(), g_TOBtlEnemyCount.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlEnemyCount) {
        let v = c.u16(ids + i as u32 * 2);
        c.set_u16(g_TOBtlEnemyIds + i as u32 * 2, v);
        i += 1;
    }
}

pub fn to_btl_load_target_lists(c: &mut Ctx) {
    let ids = call::<u32>(c, F_TOGetSaveWindow, &[0i32.into(), 9i32.into(), g_TOBtlAllyCount.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlAllyCount) {
        let v = c.u16(ids + i as u32 * 2);
        c.set_u16(g_TOBtlAllyIds + i as u32 * 2, v);
        i += 1;
    }
    let ids = call::<u32>(c, F_TOGetSaveWindow, &[0i32.into(), 0xBi32.into(), g_TOBtlEnemyCount.into()]);
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlEnemyCount) {
        let v = c.u16(ids + i as u32 * 2);
        c.set_u16(g_TOBtlEnemyIds + i as u32 * 2, v);
        i += 1;
    }
}

pub fn to_btl_init_target_work(c: &mut Ctx, a: i32, b: i32) {
    call::<()>(c, F_memset, &[toTarget.into(), 0i32.into(), 0x134i32.into()]);
    c.set_u16(toTarget + tgt::OWNER, a as u16);
    c.set_u16(toTarget + tgt::COMMAND_ID, b as u16);
    let depth = c.i8(g_BtlActionDepth) as i32;
    let w = g_TOBtlMenuWindowStack.wrapping_add((depth as u32).wrapping_mul(win::SIZE));
    c.set_u16(w + win::CURSOR, 0);
    c.set_word(w + win::TARGET_MASK, 0);
}

pub fn to_btl_make_target_list_bit(c: &mut Ctx) -> i32 {
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlAllyCount) {
        let id = c.u16(g_TOBtlAllyIds + i as u32 * 2);
        let m = c.int(toTarget + tgt::ALLY_MASK) | 1i32.wrapping_shl(id as u32);
        c.set_int(toTarget + tgt::ALLY_MASK, m);
        i += 1;
    }
    let mut i: i32 = 0;
    while i < c.int(g_TOBtlEnemyCount) {
        let id = c.u16(g_TOBtlEnemyIds + i as u32 * 2);
        let m = c.int(toTarget + tgt::ENEMY_MASK) | 1i32.wrapping_shl(id as u32);
        c.set_int(toTarget + tgt::ENEMY_MASK, m);
        i += 1;
    }
    let pm = c.int(toTarget + tgt::ALLY_MASK) | c.int(toTarget + tgt::ENEMY_MASK);
    c.set_int(toTarget + tgt::PARTICIPANT_MASK, pm);
    c.int(g_TOBtlAllyCount).wrapping_add(c.int(g_TOBtlEnemyCount))
}

pub fn to_btl_make_target_group_bit(c: &mut Ctx) {
    with_stack(c, 4, |c, buf| {
        let cid = c.u16(toTarget + tgt::COMMAND_ID);
        let com = call::<u32>(c, F_MsGetComData, &[cid.into(), buf.into()]);
        let grp_arr = toTarget + tgt::GROUPS;
        call::<()>(c, F_memset, &[grp_arr.into(), 0i32.into(), 0x70i32.into()]);
        let targeting = c.u16(com + act::TARGETING);
        let grp = ((targeting as i32) >> 2) & 3;
        c.set_int(toTarget + tgt::GROUP_MODE, grp);
        match grp {
            0 => {
                let pm = c.int(toTarget + tgt::PARTICIPANT_MASK);
                for i in 0i32..0x1C {
                    if ((pm >> i) & 1) != 0 {
                        c.set_int(grp_arr + i as u32 * 4, 1i32 << i);
                    }
                }
            }
            2 => {
                let am = c.int(toTarget + tgt::ALLY_MASK);
                c.set_int(grp_arr, am);
                let em = c.int(toTarget + tgt::ENEMY_MASK);
                c.set_int(grp_arr + 20 * 4, em);
            }
            1 => {
                for i in 0i32..0x14 {
                    if ((c.int(toTarget + tgt::ALLY_MASK) >> i) & 1) != 0 {
                        let g = call::<u8>(c, F_MsGetChrGroup, &[i.into()]);
                        let a = grp_arr + g as u32 * 4;
                        let v = c.int(a) | (1i32 << i);
                        c.set_int(a, v);
                    }
                }
                for i in 0x14i32..0x1C {
                    if ((c.int(toTarget + tgt::ENEMY_MASK) >> i) & 1) != 0 {
                        let g = call::<u8>(c, F_MsGetChrGroup, &[i.into()]) as i32 + 0x14;
                        let a = grp_arr + (g as u32).wrapping_mul(4);
                        let v = c.int(a) | (1i32 << i);
                        c.set_int(a, v);
                    }
                }
            }
            3 => {
                let ow = c.u16(toTarget + tgt::OWNER);
                c.set_int(grp_arr + ow as u32 * 4, 1i32.wrapping_shl(ow as u32));
            }
            _ => {}
        }
    });
}

pub fn to_btl_make_target_chr_status_bit(c: &mut Ctx) {
    c.set_word(toTarget + tgt::CURSOR_MASK, 0);
    c.set_word(toTarget + tgt::EVENT1_MASK, 0);
    c.set_word(toTarget + tgt::EVENT0_MASK, 0);
    c.set_word(toTarget + tgt::RANGE_MASK, 0);
    c.set_word(toTarget + tgt::ALIVE_MASK, 0);
    for i in 0i32..0x1C {
        let pm = c.int(toTarget + tgt::PARTICIPANT_MASK);
        if ((pm >> i) & 1) != 0 {
            if call::<i32>(c, F_MsGetChrCursorFlag, &[i.into()]) == 1 {
                let v = c.word(toTarget + tgt::CURSOR_MASK) | (1u32 << i);
                c.set_word(toTarget + tgt::CURSOR_MASK, v);
            }
            let cid = c.u16(toTarget + tgt::COMMAND_ID);
            match call::<i32>(c, F_MsGetChrEventFlag, &[i.into(), cid.into()]) {
                0 => {
                    let v = c.word(toTarget + tgt::EVENT0_MASK) | (1u32 << i);
                    c.set_word(toTarget + tgt::EVENT0_MASK, v);
                }
                1 => {
                    let v = c.word(toTarget + tgt::EVENT1_MASK) | (1u32 << i);
                    c.set_word(toTarget + tgt::EVENT1_MASK, v);
                }
                _ => {}
            }
            if call::<i32>(c, F_MsGetChrDist, &[i.into()]) == 0 {
                let v = c.word(toTarget + tgt::RANGE_MASK) | (1u32 << i);
                c.set_word(toTarget + tgt::RANGE_MASK, v);
            }
            if call::<i32>(c, F_MsGetChrStatDeath, &[i.into()]) == 0 {
                let v = c.word(toTarget + tgt::ALIVE_MASK) | (1u32 << i);
                c.set_word(toTarget + tgt::ALIVE_MASK, v);
            }
        }
    }
}

pub fn to_btl_make_target_command_bit(c: &mut Ctx) {
    with_stack(c, 4, |c, buf| {
        let cid = c.u16(toTarget + tgt::COMMAND_ID);
        let com = call::<u32>(c, F_MsGetComData, &[cid.into(), buf.into()]);
        let f = c.u16(com + act::TARGETING);
        if ((f >> 6) & 1) != 0 {
            c.set_word(toTarget + tgt::ALIVE_MASK, 0xFFFF_FFFF);
        }
        c.set_word(toTarget + tgt::RANGE_MASK, 0xFFFF_FFFF);
        if ((f >> 11) & 1) != 0 {
            let v = c.word(toTarget + tgt::EVENT_MASK) | c.word(toTarget + tgt::EVENT1_MASK);
            c.set_word(toTarget + tgt::EVENT_MASK, v);
        }
        if ((f >> 10) & 1) != 0 {
            let v = c.word(toTarget + tgt::EVENT_MASK) | c.word(toTarget + tgt::EVENT0_MASK);
            c.set_word(toTarget + tgt::EVENT_MASK, v);
        }
        if ((f >> 1) & 1) != 0 {
            c.set_word(toTarget + tgt::PREFERRED_SIDE_MASK, 0xFFF0_0000);
        } else {
            c.set_word(toTarget + tgt::PREFERRED_SIDE_MASK, 0xFFFFF);
        }
        if ((f >> 5) & 1) == 1 {
            c.set_word(toTarget + tgt::SWITCH_SIDE_MASK, 0xFFFF_FFFF);
        } else {
            c.set_word(toTarget + tgt::SWITCH_SIDE_MASK, 0);
        }
    });
}

pub fn to_btl_make_target_target_bit(c: &mut Ctx) -> i32 {
    with_stack(c, 4, |c, buf| {
        call::<()>(c, F_memset, &[(toTarget + tgt::ALLY_GROUPS).into(), 0i32.into(), 0x50i32.into()]);
        call::<()>(c, F_memset, &[(toTarget + tgt::ENEMY_GROUPS).into(), 0i32.into(), 0x20i32.into()]);
        let cid = c.u16(toTarget + tgt::COMMAND_ID);
        let com = call::<u32>(c, F_MsGetComData, &[cid.into(), buf.into()]);
        let elig = c.word(toTarget + tgt::CURSOR_MASK)
            & c.word(toTarget + tgt::EVENT_MASK)
            & c.word(toTarget + tgt::ALIVE_MASK)
            & c.word(toTarget + tgt::RANGE_MASK);
        c.set_word(toTarget + tgt::ELIGIBLE_MASK, elig);
        c.set_u16(toTarget + tgt::ALLY_COUNT, 0);
        c.set_u16(toTarget + tgt::ENEMY_COUNT, 0);
        let mode = c.int(toTarget + tgt::GROUP_MODE);
        match mode {
            0 => {
                let mut i: i32 = 0;
                while i < c.int(g_TOBtlAllyCount) {
                    let id = c.u16(g_TOBtlAllyIds + i as u32 * 2);
                    let bit = c.int(toTarget + tgt::ELIGIBLE_MASK) & c.int(toTarget + tgt::GROUPS + id as u32 * 4);
                    if bit != 0 {
                        let n = c.i16(toTarget + tgt::ALLY_COUNT);
                        c.set_int(toTarget + tgt::ALLY_GROUPS + (n as u32).wrapping_mul(4), bit);
                        c.set_u16(toTarget + tgt::ALLY_COUNT, n.wrapping_add(1) as u16);
                    }
                    i += 1;
                }
                let mut i: i32 = 0;
                while i < c.int(g_TOBtlEnemyCount) {
                    let id = c.u16(g_TOBtlEnemyIds + i as u32 * 2);
                    let bit = c.int(toTarget + tgt::ELIGIBLE_MASK) & c.int(toTarget + tgt::GROUPS + id as u32 * 4);
                    if bit != 0 {
                        let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                        c.set_int(toTarget + tgt::ENEMY_GROUPS + (n as u32).wrapping_mul(4), bit);
                        c.set_u16(toTarget + tgt::ENEMY_COUNT, n.wrapping_add(1) as u16);
                    }
                    i += 1;
                }
            }
            2 => {
                let elig = c.int(toTarget + tgt::ELIGIBLE_MASK);
                let g0 = c.int(toTarget + tgt::GROUPS);
                if (elig & g0) != 0 {
                    let v = elig & c.int(toTarget + tgt::GROUPS);
                    c.set_int(toTarget + tgt::ALLY_GROUPS, v);
                    c.set_u16(toTarget + tgt::ALLY_COUNT, 1);
                }
                let g14 = c.int(toTarget + tgt::GROUPS + 0x14 * 4);
                if (elig & g14) != 0 {
                    let v = elig & c.int(toTarget + tgt::GROUPS + 0x14 * 4);
                    c.set_int(toTarget + tgt::ENEMY_GROUPS, v);
                    c.set_u16(toTarget + tgt::ENEMY_COUNT, 1);
                }
            }
            1 => {
                for i in 0u32..8 {
                    let elig = c.int(toTarget + tgt::ELIGIBLE_MASK);
                    if (elig & c.int(toTarget + tgt::GROUPS + i * 4)) != 0 {
                        let v = elig & c.int(toTarget + tgt::GROUPS + i * 4);
                        let n = c.i16(toTarget + tgt::ALLY_COUNT);
                        c.set_int(toTarget + tgt::ALLY_GROUPS + (n as u32).wrapping_mul(4), v);
                        c.set_u16(toTarget + tgt::ALLY_COUNT, n.wrapping_add(1) as u16);
                    }
                }
                for i in 0u32..8 {
                    let elig = c.int(toTarget + tgt::ELIGIBLE_MASK);
                    if (elig & c.int(toTarget + tgt::GROUPS + (i + 0x14) * 4)) != 0 {
                        let v = elig & c.int(toTarget + tgt::GROUPS + (i + 0x14) * 4);
                        let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                        c.set_int(toTarget + tgt::ENEMY_GROUPS + (n as u32).wrapping_mul(4), v);
                        c.set_u16(toTarget + tgt::ENEMY_COUNT, n.wrapping_add(1) as u16);
                    }
                }
            }
            3 => {
                let ow = c.u16(toTarget + tgt::OWNER);
                if ow < 0x14 {
                    c.set_int(toTarget + tgt::ALLY_GROUPS, 1i32.wrapping_shl(ow as u32));
                    c.set_u16(toTarget + tgt::ALLY_COUNT, 1);
                }
                if ow >= 0x14 && ow < 0x1C {
                    c.set_int(toTarget + tgt::ENEMY_GROUPS, 1i32.wrapping_shl(ow as u32));
                    c.set_u16(toTarget + tgt::ENEMY_COUNT, 1);
                }
            }
            _ => {}
        }

        c.set_u16(toTarget + tgt::CURSOR, 0);
        let targeting = c.u16(com + act::TARGETING);
        if ((targeting >> 1) & 1) != 0 {
            c.set_u16(toTarget + tgt::SIDE, 1);
            c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ENEMY_GROUPS);
            let ec = c.i16(toTarget + tgt::ENEMY_COUNT);
            c.set_u16(toTarget + tgt::GROUP_COUNT, ec as u16);
        } else {
            c.set_u16(toTarget + tgt::SIDE, 0);
            let ac = c.i16(toTarget + tgt::ALLY_COUNT);
            c.set_u16(toTarget + tgt::GROUP_COUNT, ac as u16);
            c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
            if mode == 0 {
                let mut i: i32 = 0;
                while i < c.i16(toTarget + tgt::GROUP_COUNT) as i32 {
                    let ap = c.word(toTarget + tgt::ACTIVE_GROUPS);
                    let grp = c.int(ap + (i as u32).wrapping_mul(4));
                    let ow = c.u16(toTarget + tgt::OWNER);
                    if grp == 1i32.wrapping_shl(ow as u32) {
                        c.set_u16(toTarget + tgt::CURSOR, i as u16);
                        break;
                    }
                    i += 1;
                }
            }
        }

        if ((targeting >> 5) & 1) != 0 {
            c.set_u16(toTarget + tgt::CAN_SWITCH_SIDE, 1);
        } else {
            c.set_u16(toTarget + tgt::CAN_SWITCH_SIDE, 0);
        }

        let ap = c.word(toTarget + tgt::ACTIVE_GROUPS);
        let cur = c.i16(toTarget + tgt::CURSOR) as i32;
        let sel = c.int(ap.wrapping_add((cur as u32).wrapping_mul(4)));
        c.set_int(toTarget + tgt::SELECTED_MASK, sel);
        if mode == 0 || mode == 3 {
            for i in 0i32..0x1C {
                if ((sel >> i) & 1) != 0 {
                    c.set_u16(toTarget + tgt::SELECTED_ID, i as u16);
                }
            }
        } else {
            c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
        }

        let depth = c.i8(g_BtlActionDepth) as i32;
        let w = g_TOBtlMenuWindowStack.wrapping_add((depth as u32).wrapping_mul(win::SIZE));
        let side = c.i16(toTarget + tgt::SIDE);
        c.set_int(w + win::TARGET_MASK, sel);
        c.set_u16(w + win::TARGET_SIDE, side as u16);
        c.set_u16(w + win::TARGET_MODE, mode as u16);
        let cursor = c.i16(toTarget + tgt::CURSOR);
        c.set_u16(w + win::CURSOR, cursor as u16);
        // The C body has no return value here (NO_RESULT); 0 is returned.
        0
    })
}

pub fn to_btl_get_target_pad(c: &mut Ctx, arg: u32) {
    let ty = (call::<i8>(c, F_MsBattleCursorType, &[]) as i32) & 0xFF;
    let t = g_TOBtlTargetPadMasks + (ty as u32) * 8;
    let prev_idx = c.i16(toTarget + tgt::CURSOR);
    let prev_side = c.i16(toTarget + tgt::SIDE);
    if (c.u16(toPad + pad::REPEAT) & c.u16(t)) != 0 {
        let v = c.i16(toTarget + tgt::CURSOR).wrapping_sub(1);
        c.set_u16(toTarget + tgt::CURSOR, v as u16);
    }
    if (c.u16(toPad + pad::REPEAT) & c.u16(t + 2)) != 0 {
        let v = c.i16(toTarget + tgt::CURSOR).wrapping_add(1);
        c.set_u16(toTarget + tgt::CURSOR, v as u16);
    }
    if c.i16(toTarget + tgt::CURSOR) < 0 {
        let v = c.i16(toTarget + tgt::GROUP_COUNT).wrapping_sub(1);
        c.set_u16(toTarget + tgt::CURSOR, v as u16);
    }
    if c.i16(toTarget + tgt::CURSOR) >= c.i16(toTarget + tgt::GROUP_COUNT) {
        c.set_u16(toTarget + tgt::CURSOR, 0);
    }
    if (c.u16(toPad + pad::TRIGGER) & c.u16(t + 4)) != 0 || (c.u16(toPad + pad::TRIGGER) & c.u16(t + 6)) != 0 {
        if c.i16(toTarget + tgt::CAN_SWITCH_SIDE) == 1 {
            if c.i16(toTarget + tgt::SIDE) == 0 {
                if c.i16(toTarget + tgt::ENEMY_COUNT) > 0 {
                    let old = c.i16(toTarget + tgt::CURSOR);
                    let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                    c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                    c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ENEMY_GROUPS);
                    let near = to_btl_search_rev_near_target(c);
                    c.set_u16(toTarget + tgt::CURSOR, near as u16);
                    c.set_u16(toTarget + tgt::PREVIOUS_CURSOR, old as u16);
                    c.set_u16(toTarget + tgt::SIDE, 1);
                }
            } else {
                if c.i16(toTarget + tgt::ALLY_COUNT) > 0 {
                    let old = c.i16(toTarget + tgt::CURSOR);
                    let n = c.i16(toTarget + tgt::ALLY_COUNT);
                    c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                    c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
                    let near = to_btl_search_rev_near_target(c);
                    c.set_u16(toTarget + tgt::CURSOR, near as u16);
                    c.set_u16(toTarget + tgt::PREVIOUS_CURSOR, old as u16);
                    c.set_u16(toTarget + tgt::SIDE, 0);
                }
            }
        }
    }
    if c.i16(toTarget + tgt::CURSOR) != prev_idx || c.i16(toTarget + tgt::SIDE) != prev_side {
        call::<()>(c, F_SndPlayClick, &[1u32.into()]);
    }
    let ap = c.word(toTarget + tgt::ACTIVE_GROUPS);
    let cur = c.i16(toTarget + tgt::CURSOR) as i32;
    let sel = c.int(ap.wrapping_add((cur as u32).wrapping_mul(4)));
    c.set_int(toTarget + tgt::SELECTED_MASK, sel);
    let mode = c.int(toTarget + tgt::GROUP_MODE);
    if mode == 0 || mode == 3 {
        for i in 0i32..0x1C {
            if ((sel >> i) & 1) != 0 {
                c.set_u16(toTarget + tgt::SELECTED_ID, i as u16);
            }
        }
    } else {
        c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
    }
    let depth = c.i8(g_BtlActionDepth) as i32;
    let w = g_TOBtlMenuWindowStack.wrapping_add((depth as u32).wrapping_mul(win::SIZE));
    let cursor = c.i16(toTarget + tgt::CURSOR);
    c.set_u16(w + win::CURSOR, cursor as u16);
    c.set_int(w + win::TARGET_MASK, sel);
    let side = c.i16(toTarget + tgt::SIDE);
    c.set_u16(w + win::TARGET_SIDE, side as u16);
    let owner = c.u16(toTarget + tgt::OWNER);
    call::<()>(c, F_MsSetBtlTarget, &[owner.into(), sel.into()]);
    let trig = c.u16(toPad + pad::TRIGGER);
    if (trig & 0x40) != 0 {
        let ow = c.i16(arg + win::OWNER);
        call::<()>(c, F_MsResetBtlTarget, &[ow.into()]);
        call::<i32>(c, F_TOBtlSetPrevAction, &[]);
        call::<()>(c, F_SndPlayClick, &[4u32.into()]);
    } else if (trig & 0x20) != 0 {
        let ow = c.i16(arg + win::OWNER);
        if call::<i32>(c, F_TOBtlSetNextAction, &[ow.into(), 0x3115i32.into()]) >= 0 {
            call::<()>(c, F_SndPlayClick, &[1u32.into()]);
        } else {
            call::<()>(c, F_SndPlayClick, &[3u32.into()]);
        }
    }
}

pub fn to_btl_search_rev_near_target(c: &mut Ctx) -> i32 {
    with_stack(c, 24, |c, p| {
        let cur = p;
        let tmp = p + 12;
        let mut ally_center = [0f32; 3];
        let mut i: i32 = 0;
        while i < c.i16(toTarget + tgt::ALLY_COUNT) as i32 {
            for j in 0i32..0x14 {
                if ((c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4) >> j) & 1) != 0 {
                    call::<i32>(c, F_MsGetChrBtlPos, &[j.into(), cur.into()]);
                    ally_center[0] = fadd(ally_center[0], c.float(cur));
                    ally_center[1] = 0.0;
                    ally_center[2] = fadd(ally_center[2], c.float(cur + 8));
                }
            }
            i += 1;
        }
        let ally_n = c.i16(toTarget + tgt::ALLY_COUNT) as i32 as f32;
        ally_center[0] = fdiv(ally_center[0], ally_n);
        ally_center[1] = fdiv(ally_center[1], ally_n);
        ally_center[2] = fdiv(ally_center[2], ally_n);

        let mut near_cnt: i32 = 0;
        let mut i: i32 = 0;
        while i < c.i16(toTarget + tgt::ENEMY_COUNT) as i32 {
            for j in 0x14i32..0x1C {
                if ((c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4) >> j) & 1) != 0 {
                    if call::<i32>(c, F_MsGetChrDist, &[j.into()]) == 0 {
                        near_cnt = near_cnt.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }

        let mut enemy_center = [0f32; 3];
        let mut i: i32 = 0;
        while i < c.i16(toTarget + tgt::ENEMY_COUNT) as i32 {
            for j in 0x14i32..0x1C {
                if ((c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4) >> j) & 1) != 0 {
                    if near_cnt > 0 && call::<i32>(c, F_MsGetChrDist, &[j.into()]) != 0 {
                        continue;
                    }
                    call::<i32>(c, F_MsGetChrBtlPos, &[j.into(), cur.into()]);
                    enemy_center[0] = fadd(enemy_center[0], c.float(cur));
                    enemy_center[1] = 0.0;
                    enemy_center[2] = fadd(enemy_center[2], c.float(cur + 8));
                }
            }
            i += 1;
        }
        if near_cnt == 0 {
            near_cnt = c.i16(toTarget + tgt::ENEMY_COUNT) as i32;
        }
        let near_f = near_cnt as f32;
        enemy_center[0] = fdiv(enemy_center[0], near_f);
        enemy_center[1] = fdiv(enemy_center[1], near_f);
        enemy_center[2] = fdiv(enemy_center[2], near_f);

        let sid = c.u16(toTarget + tgt::SELECTED_ID);
        call::<i32>(c, F_MsGetChrBtlPos, &[sid.into(), cur.into()]);

        let mut dir = [0f32; 3];
        let mut start_id: i32 = 0;
        let mut end_id: i32 = 0;
        let mut cnt: i32 = 0;
        let mut bits = [0i32; 20];
        let mut min_dist: f32 = 0.0;
        let mut best_score: f32 = 0.0;
        let mut best_idx: i32 = 0;

        if sid < 0x14 {
            dir[0] = fsub(enemy_center[0], ally_center[0]);
            dir[1] = fsub(enemy_center[1], ally_center[1]);
            dir[2] = fsub(enemy_center[2], ally_center[2]);
            start_id = 0x14;
            end_id = 0x1C;
            cnt = c.i16(toTarget + tgt::ENEMY_COUNT) as i32;
            for k in 0..8u32 {
                bits[k as usize] = c.int(toTarget + tgt::ENEMY_GROUPS + k * 4);
            }
            let mut i: i32 = 0;
            while i < c.i16(toTarget + tgt::ENEMY_COUNT) as i32 {
                for j in 0x14i32..0x1C {
                    if ((c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4) >> j) & 1) != 0 {
                        call::<i32>(c, F_MsGetChrBtlPos, &[j.into(), tmp.into()]);
                        let t0 = fsub(c.float(tmp), c.float(cur));
                        let t1 = fsub(c.float(tmp + 4), c.float(cur + 4));
                        let t2 = fsub(c.float(tmp + 8), c.float(cur + 8));
                        let d = fsqrt(fadd(fadd(fmul(t0, t0), fmul(t1, t1)), fmul(t2, t2)));
                        if i == 0 {
                            min_dist = d;
                        } else if flt(d, min_dist) {
                            min_dist = d;
                        }
                    }
                }
                i += 1;
            }
        } else {
            dir[0] = fsub(ally_center[0], enemy_center[0]);
            dir[1] = fsub(ally_center[1], enemy_center[1]);
            dir[2] = fsub(ally_center[2], enemy_center[2]);
            start_id = 0;
            end_id = 0x14;
            cnt = c.i16(toTarget + tgt::ALLY_COUNT) as i32;
            for k in 0..20u32 {
                bits[k as usize] = c.int(toTarget + tgt::ALLY_GROUPS + k * 4);
            }
            let mut i: i32 = 0;
            while i < c.i16(toTarget + tgt::ALLY_COUNT) as i32 {
                for j in 0i32..0x14 {
                    if ((c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4) >> j) & 1) != 0 {
                        call::<i32>(c, F_MsGetChrBtlPos, &[j.into(), tmp.into()]);
                        let t0 = fsub(c.float(tmp), c.float(cur));
                        let t1 = fsub(c.float(tmp + 4), c.float(cur + 4));
                        let t2 = fsub(c.float(tmp + 8), c.float(cur + 8));
                        let d = fsqrt(fadd(fadd(fmul(t0, t0), fmul(t1, t1)), fmul(t2, t2)));
                        if i == 0 {
                            min_dist = d;
                        } else if flt(d, min_dist) {
                            min_dist = d;
                        }
                    }
                }
                i += 1;
            }
        }

        if flt(min_dist, 1.0) {
            min_dist = 1.0;
        }

        let mut i: i32 = 0;
        while i < cnt {
            for j in start_id..end_id {
                if ((bits[i as usize] >> j) & 1) != 0 {
                    call::<i32>(c, F_MsGetChrBtlPos, &[j.into(), tmp.into()]);
                    let t0 = fsub(c.float(tmp), c.float(cur));
                    let t1 = fsub(c.float(tmp + 4), c.float(cur + 4));
                    let t2 = fsub(c.float(tmp + 8), c.float(cur + 8));
                    let dot = fadd(fadd(fmul(dir[0], t0), fmul(dir[1], t1)), fmul(dir[2], t2));
                    let len_dir = fsqrt(fadd(fadd(fmul(dir[0], dir[0]), fmul(dir[1], dir[1])), fmul(dir[2], dir[2])));
                    let len_v = fsqrt(fadd(fadd(fmul(t0, t0), fmul(t1, t1)), fmul(t2, t2)));
                    let cos_v = if feq(len_dir, 0.0) || feq(len_v, 0.0) || feq(dot, 0.0) {
                        1.0f32
                    } else {
                        fdiv(dot, fmul(len_dir, len_v))
                    };
                    let len_v = fdiv(len_v, min_dist);
                    let deg = ((cos_v as f64).acos() * 180.0 / (3.1415927f32 as f64)) as f32;
                    let score = fmul(deg, len_v);
                    if i == 0 {
                        best_score = score;
                        best_idx = 0;
                    } else if flt(score, best_score) {
                        best_score = score;
                        best_idx = i as i16 as i32;
                    }
                }
            }
            i += 1;
        }
        best_idx
    })
}

pub fn to_btl_memory_cursor_pos(c: &mut Ctx) {
    let cmd = c.u16(g_TOBtlMenuWindowStack + win::SIZE + win::COMMAND_ID);
    if cmd == 0xFFFE || cmd == 0xFFFF || cmd == 0x3002 {
        return;
    }
    let mut i: i32 = 0;
    while i <= c.i8(g_BtlActionDepth) as i32 {
        let active = c.i16(g_TOBtlActiveChrIdx) as i32;
        let sv = g_TOBtlCursorSaveTable + ((active as u32).wrapping_mul(10).wrapping_add(i as u32)).wrapping_mul(save::SIZE);
        let w = g_TOBtlMenuWindowStack + (i as u32).wrapping_mul(win::SIZE);
        let is_t = c.i8(w + win::IS_TARGET) as i16;
        c.set_u16(sv + save::IS_TARGET, is_t as u16);
        let sel_count = c.i8(w + win::SELECTION_COUNT) as i16;
        c.set_u16(sv + save::SELECTION_COUNT, sel_count as u16);
        let mut j: i32 = 0;
        while j < c.i8(w + win::SELECTION_COUNT) as i32 {
            let row = c.u16(w + win::SELECTED_ROWS + j as u32 * 2);
            c.set_u16(sv + save::SELECTED_ROWS + j as u32 * 2, row);
            let item = c.u16(w + win::SELECTED_ITEMS + j as u32 * 2);
            c.set_u16(sv + save::SELECTED_ITEMS + j as u32 * 2, item);
            j += 1;
        }
        let cid = c.u16(w + win::COMMAND_ID);
        c.set_u16(sv + save::COMMAND_ID, cid);
        let tmask = c.word(w + win::TARGET_MASK);
        c.set_word(sv + save::TARGET_MASK, tmask);
        let tside = c.u16(w + win::TARGET_SIDE);
        c.set_u16(sv + save::TARGET_SIDE, tside);
        let tmode = c.u16(w + win::TARGET_MODE);
        c.set_u16(sv + save::TARGET_MODE, tmode);
        let cur = c.u16(w + win::CURSOR);
        c.set_u16(sv + save::CURSOR, cur);
        let top = c.u16(w + win::TOP);
        c.set_u16(sv + save::TOP, top);
        i += 1;
    }
    let active = c.i16(g_TOBtlActiveChrIdx) as i32;
    c.set_u8(g_TOBtlCursorMemorySetFlags + active as u32, 1);
}

pub fn to_btl_set_default_cursor_pos(c: &mut Ctx, window: u32) {
    let _ = window;
    let depth = c.i8(g_BtlActionDepth) as i32;
    let active = c.i16(g_TOBtlActiveChrIdx) as i32;
    let sv = g_TOBtlCursorSaveTable + ((active as u32).wrapping_mul(10).wrapping_add(depth as u32)).wrapping_mul(save::SIZE);
    let w = g_TOBtlMenuWindowStack + (depth as u32).wrapping_mul(win::SIZE);
    if c.u16(w + win::COMMAND_ID) != c.u16(sv + save::COMMAND_ID) {
        return;
    }
    if c.i8(w + win::IS_TARGET) == 0 {
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        while i < c.int(w + win::COUNT) {
            let sidx = c.i8(w + win::SELECTION_INDEX) as i32;
            let saved_item = c.u16(sv + save::SELECTED_ITEMS + (sidx as u32).wrapping_mul(2));
            let items = c.word(w + win::ITEMS);
            let item = c.i16(items + i as u32 * 2);
            if saved_item as i32 == item as i32 {
                found = 1;
                break;
            }
            i += 1;
        }
        if found == 1 {
            let is_t = c.i16(sv + save::IS_TARGET);
            c.set_u8(w + win::IS_TARGET, is_t as u8);
            let idx = c.i8(w + win::SELECTION_INDEX) as i32;
            c.set_u16(w + win::SELECTED_ROWS + (idx as u32).wrapping_mul(2), i as u16);
            let idx = c.i8(w + win::SELECTION_INDEX) as i32;
            let wi = g_TOBtlMenuWindowStack + (i as u32).wrapping_mul(win::SIZE);
            let idx_i = c.i8(wi + win::SELECTION_INDEX) as i32;
            let val = c.u16(sv + save::SELECTED_ITEMS + (idx_i as u32).wrapping_mul(2));
            c.set_u16(w + win::SELECTED_ITEMS + (idx as u32).wrapping_mul(2), val);
            let cid = c.u16(sv + save::COMMAND_ID);
            c.set_u16(w + win::COMMAND_ID, cid);
            let cols = c.i16(w + win::COLS) as i32;
            let rows = c.i16(w + win::ROWS) as i32;
            let q = if cols == 0 { 0 } else { i.wrapping_div(cols) };
            let t1 = q.wrapping_mul(cols).wrapping_sub(cols);
            c.set_u16(w + win::TOP, t1 as u16);
            let count = c.int(w + win::COUNT);
            if count < cols.wrapping_mul(rows) {
                c.set_u16(w + win::TOP, 0);
            } else {
                if i < cols {
                    c.set_u16(w + win::TOP, 0);
                }
                let lines = if cols == 0 { 0 } else { count.wrapping_add(cols).wrapping_sub(1).wrapping_div(cols) };
                if i > lines.wrapping_mul(cols).wrapping_sub(cols).wrapping_sub(1) {
                    let v = lines.wrapping_mul(cols).wrapping_sub(cols.wrapping_mul(rows));
                    c.set_u16(w + win::TOP, v as u16);
                }
            }
            c.set_u16(w + win::CURSOR, i as u16);
            let tm = c.word(sv + save::TARGET_MASK);
            c.set_word(w + win::TARGET_MASK, tm);
        } else {
            c.set_u16(w + win::CURSOR, 0);
            c.set_u16(w + win::TOP, 0);
        }
    }
    if c.i8(w + win::IS_TARGET) == 1 {
        if c.word(sv + save::TARGET_MASK) != 0 {
            let mode = c.i16(sv + save::TARGET_MODE);
            match mode {
                0 => {
                    if c.i16(sv + save::TARGET_SIDE) == 0 {
                        let mut i: i32 = 0;
                        while i < 0x14 {
                            if c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4) == c.int(sv + save::TARGET_MASK) {
                                let v = c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4);
                                c.set_int(toTarget + tgt::SELECTED_MASK, v);
                                c.set_u16(toTarget + tgt::CURSOR, i as u16);
                                c.set_u16(toTarget + tgt::SIDE, 0);
                                for j in 0i32..0x14 {
                                    if ((c.int(toTarget + tgt::SELECTED_MASK) >> j) & 1) != 0 {
                                        c.set_u16(toTarget + tgt::SELECTED_ID, j as u16);
                                    }
                                }
                                let n = c.i16(toTarget + tgt::ALLY_COUNT);
                                c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                                c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
                                break;
                            }
                            i += 1;
                        }
                    } else {
                        let mut i: i32 = 0;
                        while i < 8 {
                            if c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4) == c.int(sv + save::TARGET_MASK) {
                                let v = c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4);
                                c.set_int(toTarget + tgt::SELECTED_MASK, v);
                                c.set_u16(toTarget + tgt::SIDE, 1);
                                c.set_u16(toTarget + tgt::CURSOR, i as u16);
                                for j in 0x14i32..0x1C {
                                    if ((c.int(toTarget + tgt::SELECTED_MASK) >> j) & 1) != 0 {
                                        c.set_u16(toTarget + tgt::SELECTED_ID, j as u16);
                                    }
                                }
                                let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                                c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                                c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ENEMY_GROUPS);
                                break;
                            }
                            i += 1;
                        }
                    }
                }
                2 => {
                    if c.i16(sv + save::TARGET_SIDE) == 0 {
                        let v = c.int(toTarget + tgt::ALLY_GROUPS);
                        c.set_int(toTarget + tgt::SELECTED_MASK, v);
                        let n = c.i16(toTarget + tgt::ALLY_COUNT);
                        c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                        c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
                        c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
                        c.set_u16(toTarget + tgt::CURSOR, 0);
                        c.set_u16(toTarget + tgt::SIDE, 0);
                    } else {
                        let b = c.int(toTarget + tgt::ENEMY_GROUPS);
                        c.set_u16(toTarget + tgt::SIDE, 1);
                        let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                        c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                        c.set_int(toTarget + tgt::SELECTED_MASK, b);
                        c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
                        c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ENEMY_GROUPS);
                        c.set_u16(toTarget + tgt::CURSOR, 0);
                    }
                }
                1 => {
                    if c.i16(sv + save::TARGET_SIDE) == 0 {
                        let mut i: i32 = 0;
                        while i < c.i16(toTarget + tgt::ALLY_COUNT) as i32 {
                            let tm = c.int(sv + save::TARGET_MASK);
                            if (tm & c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4)) != 0 {
                                c.set_u16(toTarget + tgt::CURSOR, i as u16);
                                let n = c.i16(toTarget + tgt::ALLY_COUNT);
                                c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                                let v = c.int(toTarget + tgt::ALLY_GROUPS + i as u32 * 4);
                                c.set_int(toTarget + tgt::SELECTED_MASK, v);
                                c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
                                c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ALLY_GROUPS);
                                c.set_u16(toTarget + tgt::SIDE, 0);
                                break;
                            }
                            i += 1;
                        }
                    } else {
                        let mut i: i32 = 0;
                        while i < c.i16(toTarget + tgt::ENEMY_COUNT) as i32 {
                            let tm = c.int(sv + save::TARGET_MASK);
                            if (tm & c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4)) != 0 {
                                c.set_u16(toTarget + tgt::SIDE, 1);
                                c.set_u16(toTarget + tgt::CURSOR, i as u16);
                                let v = c.int(toTarget + tgt::ENEMY_GROUPS + i as u32 * 4);
                                c.set_int(toTarget + tgt::SELECTED_MASK, v);
                                c.set_u16(toTarget + tgt::SELECTED_ID, 0xFF);
                                c.set_word(toTarget + tgt::ACTIVE_GROUPS, toTarget + tgt::ENEMY_GROUPS);
                                let n = c.i16(toTarget + tgt::ENEMY_COUNT);
                                c.set_u16(toTarget + tgt::GROUP_COUNT, n as u16);
                                break;
                            }
                            i += 1;
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

pub fn to_btl_reset_cursor_queue(c: &mut Ctx) {
    c.set_u16(g_TOBtlCursorQueueCount, 0);
    call::<()>(c, F_memset, &[g_TOBtlCursorQueue.into(), 0i32.into(), 0x20i32.into()]);
}

pub fn to_btl_draw_cursor_queue(c: &mut Ctx) {
    let mut i: i32 = 0;
    while i < c.i16(g_TOBtlCursorQueueCount) as i32 {
        let q = g_TOBtlCursorQueue + (i as u32).wrapping_mul(cursor_q::SIZE);
        let kind = c.i16(q + cursor_q::KIND);
        let x = c.i16(q + cursor_q::X);
        let y = c.i16(q + cursor_q::Y);
        call::<()>(c, F_TOMakePktShapeCursor, &[kind.into(), x.into(), y.into()]);
        i += 1;
    }
    c.set_u16(g_TOBtlCursorQueueCount, 0);
}

pub fn to_btl_add_cursor_queue(c: &mut Ctx, kind: i32, x: i16, y: i16) {
    let n = c.i16(g_TOBtlCursorQueueCount);
    if (n as i32) < 4 {
        let q = g_TOBtlCursorQueue + (n as i32 as u32).wrapping_mul(cursor_q::SIZE);
        c.set_u16(q + cursor_q::KIND, kind as u16);
        c.set_u16(q + cursor_q::X, x as u16);
        c.set_u16(q + cursor_q::Y, y as u16);
        c.set_u16(g_TOBtlCursorQueueCount, n.wrapping_add(1) as u16);
    }
}

pub fn to_btl_draw_damage_value2(c: &mut Ctx) {
    with_stack(c, 4, |c, p| {
        call::<()>(c, F_memset, &[p.into(), 0i32.into(), 4i32.into()]);
    });
    call::<()>(c, F_TOMkpSetEnvSubFont, &[]);
    let mut i: i32 = 0;
    while i < c.i16(g_TOBtlDamageGlyphCount) as i32 {
        let e = g_TOBtlDamageGlyphs + (i as u32).wrapping_mul(glyph::SIZE);
        let code = c.int(e + glyph::CODE);
        let x = c.i16(e + glyph::X);
        let y = c.i16(e + glyph::Y);
        let r = c.u8(e + glyph::COLOR);
        let g = c.u8(e + glyph::COLOR + 1);
        let b = c.u8(e + glyph::COLOR + 2);
        let a = c.u8(e + glyph::COLOR + 3);
        if (code as u32) < 10 {
            call::<()>(
                c,
                F_TOMakePktBtlDamageNumRGBA,
                &[code.into(), x.into(), y.into(), r.into(), g.into(), b.into(), a.into()],
            );
        } else if code == 0x3D {
            call::<()>(c, F_TOMakePktBtlIconA, &[0i32.into(), x.into(), y.into(), a.into()]);
        } else if code == 0x3C {
            call::<()>(c, F_TOMakePktBtlIconA, &[1i32.into(), x.into(), y.into(), a.into()]);
        } else if code == 0x3B {
            call::<()>(c, F_TOMakePktBtlIconA, &[2i32.into(), x.into(), y.into(), a.into()]);
        } else if code == 0x3A {
            call::<()>(c, F_TOMakePktBtlIconA, &[3i32.into(), x.into(), y.into(), a.into()]);
        }
        i += 1;
    }
    c.set_u16(g_TOBtlDamageGlyphCount, 0);
}

pub fn to_btl_draw_change_seq_anm0(c: &mut Ctx, p: i32, x: i32, y: i32) {
    call::<()>(
        c,
        F_TOMakePktSampleBlueWindowXY2,
        &[x.into(), y.into(), x.wrapping_add(0xA2).into(), y.wrapping_add(0x2C).into()],
    );
    call::<()>(c, F_TOMkpShapeXY, &[p.wrapping_add(0x1B8).into(), x.wrapping_add(2).into(), y.wrapping_add(2).into()]);
    let name = to_btl_get_chr_name(c, p);
    call::<()>(c, F_TOMkpEasyMesFontLCenter, &[name.into(), x.wrapping_add(0x61).into(), y.wrapping_add(2).into()]);
    to_btl_draw_param_plate(c, p, x.wrapping_add(2), y.wrapping_add(0x17));
}

pub fn to_btl_draw_param_plate(c: &mut Ctx, id: i32, x: i32, y: i32) {
    let r0 = [x as i16, y as i16, c.i16(g_TOBtlParamPlateW), c.i16(g_TOBtlParamPlateH)];
    // The C also computes the gauge fill box (p70) here, but never uses it.
    let col = [
        c.u8(g_TOBtlParamPlateColorR),
        c.u8(g_TOBtlParamPlateColorG),
        c.u8(g_TOBtlParamPlateColorB),
        c.u8(g_TOBtlParamPlateColorA),
    ];
    let p20 = [
        (c.i16(g_TOBtlParamPlateHpIconOfsX) as i32).wrapping_add(x) as i16,
        (c.i16(g_TOBtlParamPlateHpIconOfsY) as i32).wrapping_add(y) as i16,
    ];
    let p30 = [
        (c.i16(g_TOBtlParamPlateHpValueOfsX) as i32).wrapping_add(x) as i16,
        (c.i16(g_TOBtlParamPlateHpValueOfsY) as i32).wrapping_add(y) as i16,
    ];
    let p40 = [
        (c.i16(g_TOBtlParamPlateMpIconOfsX) as i32).wrapping_add(x) as i16,
        (c.i16(g_TOBtlParamPlateMpIconOfsY) as i32).wrapping_add(y) as i16,
    ];
    let p50 = [
        (c.i16(g_TOBtlParamPlateMpValueOfsX) as i32).wrapping_add(x) as i16,
        (c.i16(g_TOBtlParamPlateMpValueOfsY) as i32).wrapping_add(y) as i16,
    ];
    let p60 = [
        (c.i16(g_TOBtlGaugeFrameX) as i32).wrapping_add(x) as i16,
        (c.i16(g_TOBtlGaugeFrameY) as i32).wrapping_add(y) as i16,
        c.i16(g_TOBtlGaugeFrameW),
        c.i16(g_TOBtlGaugeFrameH),
    ];

    call::<()>(
        c,
        F_TOMakePktBoxXYWHRGBA,
        &[
            r0[0].into(),
            r0[1].into(),
            r0[2].into(),
            r0[3].into(),
            col[0].into(),
            col[1].into(),
            col[2].into(),
            col[3].into(),
        ],
    );
    call::<()>(c, F_TOMkpShapeXY, &[0xE9i32.into(), p20[0].into(), p20[1].into()]);
    let hp_arg = to_btl_get_chr_hp(c, id);
    let hp = to_btl_get_chr_hp(c, id);
    let hp_max = to_btl_get_chr_hp_max(c, id);
    let font_color = to_btl_get_chr_param_font_color(c, hp, hp_max);
    call::<i32>(
        c,
        F_TOMkpValueFontMClutRight,
        &[hp_arg.into(), p30[0].into(), p30[1].into(), font_color.into()],
    );
    call::<()>(c, F_TOMkpShapeXY, &[0xEAi32.into(), p40[0].into(), p40[1].into()]);
    let mp = to_btl_get_chr_mp(c, id);
    call::<i32>(c, F_TOMkpValueFontMClutRight, &[mp.into(), p50[0].into(), p50[1].into(), 0i32.into()]);
    call::<()>(c, F_TOBtlDrawLimitGauge, &[id.into(), p60[0].into(), p60[1].into()]);
}

pub fn to_btl_get_chr_hp(c: &mut Ctx, id: i32) -> i32 {
    call::<i32>(c, F_MsGetRamChrHP, &[id.into()])
}

pub fn to_btl_get_chr_mp(c: &mut Ctx, id: i32) -> i32 {
    call::<i32>(c, F_MsGetRamChrMP, &[id.into()])
}

pub fn to_btl_get_chr_hp_max(c: &mut Ctx, id: i32) -> i32 {
    call::<i32>(c, F_MsGetRamChrHPmax, &[id.into()])
}

pub fn to_btl_get_chr_mp_max(c: &mut Ctx, id: i32) -> i32 {
    call::<i32>(c, F_MsGetRamChrMPmax, &[id.into()])
}

pub fn to_btl_get_chr_name(c: &mut Ctx, a: i32) -> u32 {
    call::<u32>(c, F_TOGetSaveChrName, &[a.into()])
}

pub fn to_btl_get_chr_param_font_color(c: &mut Ctx, hp: i32, max_hp: i32) -> i32 {
    match call::<i32>(c, F_MsCalcWeakLevel, &[hp.into(), max_hp.into()]) {
        0 => 0,
        1 | 2 => 2,
        3 => 0x53,
        _ => 0,
    }
}

game! {
    F_TOBtlMakeStatusBuff => to_btl_make_status_buff(i32, u32) -> i32;
    F_TOBtlDrawStatusLimitGauge => to_btl_draw_status_limit_gauge(i32, i32, i32);
    F_TOBtlInitEnemyLimit => to_btl_init_enemy_limit();
    F_TOBtlCtrlEnemyLimit => to_btl_ctrl_enemy_limit();
    F_TOBtlDrawEnemyLimit => to_btl_draw_enemy_limit();
    F_TOBtlInitChrNum => to_btl_init_chr_num();
    F_TOBtlLoadTargetLists => to_btl_load_target_lists();
    F_TOBtlInitTargetWork => to_btl_init_target_work(i32, i32);
    F_TOBtlMakeTargetListBit => to_btl_make_target_list_bit() -> i32;
    F_TOBtlMakeTargetGroupBit => to_btl_make_target_group_bit();
    F_TOBtlMakeTargetChrStatusBit => to_btl_make_target_chr_status_bit();
    F_TOBtlMakeTargetCommandBit => to_btl_make_target_command_bit();
    F_TOBtlMakeTargetTargetBit => to_btl_make_target_target_bit() -> i32;
    F__TOBtlGetTargetPad => to_btl_get_target_pad(u32);
    F_TOBtlSearchRevNearTarget => to_btl_search_rev_near_target() -> i32;
    F_TOBtlMemoryCursorPos => to_btl_memory_cursor_pos();
    F_TOBtlSetDefaultCursorPos => to_btl_set_default_cursor_pos(u32);
    F_TOBtlResetCursorQueue => to_btl_reset_cursor_queue();
    F_TOBtlDrawCursorQueue => to_btl_draw_cursor_queue();
    F_TOBtlAddCursorQueue => to_btl_add_cursor_queue(i32, i16, i16);
    F_TOBtlDrawDamageValue2 => to_btl_draw_damage_value2();
    F_TOBtlDrawChangeSeqAnm0 => to_btl_draw_change_seq_anm0(i32, i32, i32);
    F_TOBtlDrawParamPlate => to_btl_draw_param_plate(i32, i32, i32);
    F_TOBtlGetChrHP => to_btl_get_chr_hp(i32) -> i32;
    F_TOBtlGetChrMP => to_btl_get_chr_mp(i32) -> i32;
    F_TOBtlGetChrHPmax => to_btl_get_chr_hp_max(i32) -> i32;
    F_TOBtlGetChrMPmax => to_btl_get_chr_mp_max(i32) -> i32;
    F_TOBtlGetChrName => to_btl_get_chr_name(i32) -> u32;
    F_TOBtlGetChrParamFontColor => to_btl_get_chr_param_font_color(i32, i32) -> i32;
}
