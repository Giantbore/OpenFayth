//! Map and ID guide: map file names in the registry, the shade flag, the ID draw mode and the ID map drawing.
use crate::prelude::*;

mod guide_src {
    pub const BASE: u32 = 0x0;
    pub const VERSION: u32 = 0x4;
    pub const NGRP: u32 = 0x6;
    pub const VTX: u32 = 0x18;
    pub const GRP: u32 = 0x1c;
}

mod guide_grp {
    pub const SIZE: u32 = 0x10;
    pub const TRI: u32 = 0xc;
}

mod chr {
    pub const SURFACE: u32 = 0x830;
}

/// Size of one SgMapName entry.
const MAP_NAME: u32 = 0x40;

pub fn sg_id_get_shade(c: &mut Ctx, v: u32) -> u32 {
    if sg_id_exist_shade(c) != 0 {
        return v >> 17;
    }
    0x4210
}

pub fn ch_id_get_shade(c: &mut Ctx, chr: u32) -> u32 {
    let v = c.word(chr + chr::SURFACE);
    if sg_id_exist_shade(c) != 0 {
        return v >> 17;
    }
    0x4210
}

pub fn sg_id_exist_shade(c: &mut Ctx) -> i8 {
    c.i8(g_SgIdShadeFlag)
}

pub fn sg_id_fixup_and_set(c: &mut Ctx, m: u32) {
    if m == 0 {
        call::<()>(c, F_Sg_IdSetPtr, &[0u32.into()]);
        return;
    }
    let version = c.i16(m + guide_src::VERSION) as i32;
    c.set_u8(g_SgIdShadeFlag, (version >= 0x1203) as u8);
    let diff = m.wrapping_sub(c.word(m + guide_src::BASE)) as i32;
    if diff != 0 {
        let mut i: i32 = 0;
        let grp = c.word(m + guide_src::GRP).wrapping_add(diff as u32);
        let count = c.i16(m + guide_src::NGRP) as i32;
        c.set_word(m + guide_src::BASE, diff as u32);
        let vtx = c.word(m + guide_src::VTX).wrapping_add(diff as u32);
        c.set_word(m + guide_src::VTX, vtx);
        c.set_word(m + guide_src::GRP, grp);
        // The group count and table are read once, even if the fix-ups overwrite them.
        while i < count {
            let tri_at = grp.wrapping_add((i as u32).wrapping_mul(guide_grp::SIZE)).wrapping_add(guide_grp::TRI);
            let tri = c.word(tri_at).wrapping_add(diff as u32);
            c.set_word(tri_at, tri);
            i += 1;
        }
    }
    call::<()>(c, F_Sg_IdSetPtr, &[m.into()]);
}

pub fn sg_map_set_ptr(c: &mut Ctx, map: u32) {
    sg_id_fixup_and_set(c, map);
}

pub fn sg_switch_draw_id(c: &mut Ctx) -> i32 {
    let mode = c.int(g_SgIdDrawMode).wrapping_add(1);
    c.set_int(g_SgIdDrawMode, mode);
    if mode >= 4 {
        c.set_int(g_SgIdDrawMode, 0);
    }
    c.int(g_SgIdDrawMode)
}

pub fn sg_id_init_all(c: &mut Ctx) {
    call::<()>(c, F_Sg_IdSetPtr, &[0u32.into()]);
}

pub fn sg_map_init_all(c: &mut Ctx) {
    if c.i8(ffx_debugmode) == 0 {
        call::<()>(c, F_Sg_SetResource9, &[1i32.into()]);
        return;
    }
    let value0 = call::<u32>(c, F_Sg_RegGetPtr, &[5i32.into()]);
    if value0 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapDirNames.into(), value0.into()]);
    }
    let value1 = call::<u32>(c, F_Sg_RegGetPtr, &[7i32.into()]);
    if value1 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapDirName1.into(), value1.into()]);
    }
    let value2 = call::<u32>(c, F_Sg_RegGetPtr, &[6i32.into()]);
    if value2 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapNames.into(), value2.into()]);
    }
    let value3 = call::<u32>(c, F_Sg_RegGetPtr, &[8i32.into()]);
    if value3 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapName1.into(), value3.into()]);
    }
    let value4 = call::<u32>(c, F_Sg_RegGetPtr, &[0xCi32.into()]);
    if value4 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapDirName2.into(), value4.into()]);
    }
    let value5 = call::<u32>(c, F_Sg_RegGetPtr, &[0xDi32.into()]);
    if value5 != 0 {
        call::<u32>(c, F_strcpy, &[g_SgMapName2.into(), value5.into()]);
    }
    // On the EE the entry 9 is read with its one argument only.
    let v = call::<i32>(c, F_Sg_RegGetValue, &[9i32.into()]);
    call::<()>(c, F_Sg_SetResource9, &[1i32.wrapping_sub(v).into()]);
}

pub fn sg_map_save_names_to_reg(c: &mut Ctx) {
    call::<i32>(c, F_Sg_RegSetString, &[5i32.into(), g_SgMapDirNames.into()]);
    call::<i32>(c, F_Sg_RegSetString, &[7i32.into(), (g_SgMapDirNames + MAP_NAME).into()]);
    call::<i32>(c, F_Sg_RegSetString, &[6i32.into(), g_SgMapNames.into()]);
    call::<i32>(c, F_Sg_RegSetString, &[8i32.into(), (g_SgMapNames + MAP_NAME).into()]);
    call::<i32>(c, F_Sg_RegSetString, &[0xCi32.into(), (g_SgMapDirNames + 2 * MAP_NAME).into()]);
    call::<i32>(c, F_Sg_RegSetString, &[0xDi32.into(), (g_SgMapNames + 2 * MAP_NAME).into()]);
}

pub fn sg_map_set_dir_select(c: &mut Ctx, a: i32) {
    c.set_int(g_SgMapDirSelect, a);
    call::<i32>(c, F_Sg_RegSetValue, &[14i32.into(), a.into()]);
}

pub fn sg_map_get_dir_select(c: &mut Ctx) -> i32 {
    c.int(g_SgMapDirSelect)
}

pub fn sg_map_get_name(c: &mut Ctx, which: i32) -> u32 {
    let sel = c.int(g_SgMapDirSelect) as u32;
    if which != 0 {
        return g_SgMapNames.wrapping_add(sel.wrapping_mul(MAP_NAME));
    }
    g_SgMapDirNames.wrapping_add(sel.wrapping_mul(MAP_NAME))
}

pub fn sg_map_set_name(c: &mut Ctx, s: u32, on: i32) {
    let sel = c.int(g_SgMapDirSelect) as u32;
    let dst = if on != 0 {
        g_SgMapNames.wrapping_add(sel.wrapping_mul(MAP_NAME))
    } else {
        g_SgMapDirNames.wrapping_add(sel.wrapping_mul(MAP_NAME))
    };
    call::<u32>(c, F_strcpy, &[dst.into(), s.into()]);
    sg_map_save_names_to_reg(c);
}

pub fn sg_map_set_enable_shade(c: &mut Ctx, v: i8) {
    c.set_u8(g_SgMapEnableShade, v as u8);
}

pub fn sg_map_get_enable_shade(c: &mut Ctx) -> i8 {
    c.i8(g_SgMapEnableShade)
}

pub fn sg_map_init_nop(_c: &mut Ctx) {}

pub fn sg_map_init(c: &mut Ctx) {
    sg_map_init_nop(c);
    call::<()>(c, F_yiReset, &[]);
    c.set_u8(g_SgStringWorkBuf, 0);
    let sel = c.int(g_SgMapDirSelect) as u32;
    c.set_word(g_SgMapCurDirName, g_SgMapDirNames.wrapping_add(sel.wrapping_mul(MAP_NAME)));
    c.set_word(g_SgMapCurName, g_SgMapNames.wrapping_add(sel.wrapping_mul(MAP_NAME)));
    with_stack(c, 0xd0, |c, s| {
        let path0 = s;
        let path1 = s + 0x40;
        let base = s + 0x80;
        let dir = c.word(g_SgMapCurDirName);
        let name = c.word(g_SgMapCurName);
        match sg_map_get_dir_select(c) {
            1 => {
                if c.i8(g_SgMapEnableShade) != 0 {
                    call::<i32>(c, F_sprintf, &[g_SgStringWorkBuf.into(), g_SgMapPathSugiDataFmt.into(), dir.into(), name.into()]);
                    call::<u32>(c, F_strcpy, &[path0.into(), name.into()]);
                    call::<u32>(c, F_strcpy, &[path1.into(), name.into()]);
                    c.set_u8(path0 + 4, 0);
                    c.set_u8(path1 + 6, 0);
                    call::<i32>(c, F_sprintf, &[base.into(), g_SgMapPathMasterFmt.into(), path0.into(), path1.into()]);
                } else {
                    call::<i32>(c, F_sprintf, &[base.into(), g_SgMapPathSugiDataFmt.into(), dir.into(), name.into()]);
                }
            }
            0 => {
                call::<i32>(c, F_sprintf, &[base.into(), g_SgMapPathMasterFmt.into(), dir.into(), name.into()]);
            }
            2 => {
                call::<i32>(c, F_sprintf, &[base.into(), g_SgMapPathBtlMasterFmt.into(), dir.into(), name.into()]);
            }
            _ => {}
        }
        call::<i32>(c, F_sprintf, &[path0.into(), g_SgMapObjDataFileFmt.into(), base.into()]);
        call::<i32>(c, F_sprintf, &[path1.into(), g_SgMapTexDataFileFmt.into(), base.into()]);
        call::<()>(c, F_yiMapSetup, &[path0.into(), path1.into()]);
        let mut p: u32 = 0;
        if c.u8(g_SgStringWorkBuf) != 0 {
            call::<i32>(c, F_sprintf, &[path0.into(), g_SgMapIdFileFmt.into(), g_SgStringWorkBuf.into()]);
            p = call::<u32>(c, F_Sg_PcRead, &[path0.into()]);
        }
        if p == 0 {
            call::<i32>(c, F_sprintf, &[path0.into(), g_SgMapIdFileFmt.into(), base.into()]);
            p = call::<u32>(c, F_Sg_PcRead, &[path0.into()]);
        }
        sg_id_fixup_and_set(c, p);
        sg_map_save_names_to_reg(c);
    });
}

pub fn sg_id_toggle_color_by_surface(c: &mut Ctx) {
    let v = c.int(g_SgIdColorBySurface).wrapping_add(1) & 1;
    c.set_int(g_SgIdColorBySurface, v);
}

pub fn sg_id_draw_main(c: &mut Ctx) {
    let pkt = call::<u32>(c, F_Sg_PacketGetPtr, &[]);
    let m = call::<u32>(c, F_Sg_IdGetPtr, &[]);
    let mut i: i32 = 0;
    if m != 0 && c.int(g_SgIdDrawMode) != 0 {
        i = 0;
        let b2 = call::<u32>(c, F_Ch_SysGetScreenMatrixPtr, &[]);
        let b1 = call::<u32>(c, F_Ch_SysGetCameraMatrixPtr, &[]);
        with_stack(c, 0x80, |c, s| {
            let m1 = s;
            let m2 = s + 0x40;
            call::<u32>(c, F_memset, &[m2.into(), 0i32.into(), 64i32.into()]);
            call::<()>(c, F_sceVu0UnitMatrix, &[m2.into()]);
            // The zoom goes through the double routines of the game: doubles travel in 64-bit integer registers.
            let zoom = call::<f32>(c, F_Sg_IdGetZoom, &[]);
            let d = call::<u64>(c, F_fptodp, &[Value::F(zoom)]);
            let q = call::<u64>(c, F_dpdiv, &[0x3ff0_0000_0000_0000u64.into(), d.into()]);
            let scale = call::<f32>(c, F_dptofp, &[q.into()]);
            c.set_float(m2 + 40, scale);
            c.set_float(m2 + 20, scale);
            c.set_float(m2, scale);
            call::<()>(c, F_sceVu0MulMatrix, &[m1.into(), b1.into(), b2.into()]);
            call::<()>(c, F_sceVu0MulMatrix, &[m1.into(), m1.into(), m2.into()]);
            while i < c.i16(m + guide_src::NGRP) as i32 {
                let vtx = c.word(m + guide_src::VTX);
                let grp = c
                    .word(m + guide_src::GRP)
                    .wrapping_add((i as u32).wrapping_mul(guide_grp::SIZE));
                let dma = c.word(dmaGif);
                call::<()>(c, F_Sg_IdDrawLines, &[vtx.into(), grp.into(), m1.into(), pkt.into(), dma.into()]);
                call::<()>(c, F_FlushCache, &[0i32.into()]);
                call::<()>(c, F_sceDmaSend, &[dma.into(), pkt.into()]);
                call::<i32>(c, F_sceGsSyncPath, &[0i32.into(), 0i32.into()]);
                i += 1;
            }
        });
    }
}

game! {
    F_Sg_IdGetShade => sg_id_get_shade(u32) -> u32;
    F_Ch_IdGetShade => ch_id_get_shade(u32) -> u32;
    F_Sg_IdExistShade => sg_id_exist_shade() -> i8;
    F_Sg_IdFixupAndSet => sg_id_fixup_and_set(u32);
    F_Sg_MapSetPtr => sg_map_set_ptr(u32);
    F_Sg_SwitchDrawId => sg_switch_draw_id() -> i32;
    F_Sg_IdInitAll => sg_id_init_all();
    F_Sg_MapInitAll => sg_map_init_all();
    F_Sg_MapSaveNamesToReg => sg_map_save_names_to_reg();
    F_Sg_MapSetDirSelect => sg_map_set_dir_select(i32);
    F_Sg_MapGetDirSelect => sg_map_get_dir_select() -> i32;
    F_Sg_MapGetName => sg_map_get_name(i32) -> u32;
    F_Sg_MapSetName => sg_map_set_name(u32, i32);
    F_Sg_MapSetEnableShade => sg_map_set_enable_shade(i8);
    F_Sg_MapGetEnableShade => sg_map_get_enable_shade() -> i8;
    F_Sg_MapInitNop => sg_map_init_nop();
    F_Sg_MapInit => sg_map_init();
    F_Sg_IdToggleColorBySurface => sg_id_toggle_color_by_surface();
    F_Sg_IdDrawMain => sg_id_draw_main();
}
