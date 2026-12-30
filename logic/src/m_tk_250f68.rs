//! HDD menu task callbacks and save CRC-16 checksum.
use crate::prelude::*;

mod sa_task_group {
    pub const CALL_START: u32 = 8;
}

mod task {
    pub const CONTROL_STEP: u32 = 28;
}

pub fn tk_menu_exec_hdd_copy_task(c: &mut Ctx) {
    call::<()>(c, F_Thunk_hdd_ReadModuleFiles, &[]);
    c.set_int(g_TkMenuHddCopyTaskActive, 1);
}

pub fn menu_hdd_close(c: &mut Ctx) {
    c.set_int(g_TkMenuHddCopyTaskActive, 0);
    let group = call::<u32>(c, F_MenuMain_GetTask, &[]);
    if group != 0 {
        let start = c.word(group.wrapping_add(sa_task_group::CALL_START));
        call::<u32>(
            c,
            start,
            &[F_TkMenuExecHddCopyTask.into(), 0i32.into(), 0i32.into()],
        );
    }
}

pub fn tk_menu_ctrl_hdd(c: &mut Ctx, t: u32) {
    call::<u16>(c, F_TOMenuGetControlPad, &[]);
    call::<u16>(c, F_TOMenuGetControlPadRep, &[]);
    call::<u16>(c, F_TOMenuGetControlPadTrg, &[]);
    let step = c.int(t.wrapping_add(task::CONTROL_STEP));
    match step {
        0 => {
            menu_hdd_close(c);
            c.set_int(t.wrapping_add(task::CONTROL_STEP), 1);
        }
        1 => {
            if c.int(g_TkMenuHddCopyTaskActive) != 0 {
                /* volatile: async HDD copy task completion flag */
                call::<()>(c, F_TkMenuMainSleepMenu, &[0x14i32.into()]);
                call::<()>(c, F_TkMenuMainActiveMenu, &[1i32.into(), 0i32.into()]);
            }
        }
        _ => {}
    }
}

/* Callbacks of the HDD menu; most of them have nothing to do. */

pub fn menu_hdd_draw_nop_inner(_c: &mut Ctx) {}

pub fn menu_hdd_draw_nop(c: &mut Ctx) {
    menu_hdd_draw_nop_inner(c);
}

pub fn menu_hdd_regist_nop(_c: &mut Ctx) {}

pub fn func_00251080(_c: &mut Ctx) -> i32 {
    1
}

pub fn menu_hdd_window_reset(c: &mut Ctx, p: u32) {
    c.set_int(p.wrapping_add(7 * 4), 0);
}

pub fn menu_hdd_sleep_nop(_c: &mut Ctx) {}

pub fn menu_hdd_remove_nop(_c: &mut Ctx) {}

/* Save checksum: CRC-16/CCITT (poly 0x1021, init 0xFFFF, inverted result) over SaveData with its checksum
 * field cleared. The table loop stops at 254, so tab[255] stays zero; real memory card saves verify with it. */
pub fn tk_calc_crc16(c: &mut Ctx, n: i32, p: u32) -> i32 {
    let mut tab = [0u16; 256];
    let mut i: i32 = 255;
    while i >= 0 {
        tab[i as usize] = 0;
        i -= 1;
    }
    let mut crc: u32 = 0xFFFF;
    let mut j: u32 = 0;
    while j < 255 {
        let mut val: u32 = j << 8;
        let mut k: u32 = 0;
        while k < 8 {
            if (val & 0x8000) != 0 {
                val = ((val << 1) ^ 0x1021) & 0xFFFF;
            } else {
                val = (val << 1) & 0xFFFF;
            }
            k = k.wrapping_add(1);
        }
        tab[j as usize] = val as u16;
        j = j.wrapping_add(1);
    }
    let mut n_left = n;
    let mut p_addr = p;
    while n_left > 0 {
        let idx = ((c.u8(p_addr) as u32) ^ (crc >> 8)) & 0xFF;
        crc = ((tab[idx as usize] as u32) ^ (crc << 8)) & 0xFFFF;
        p_addr = p_addr.wrapping_add(1);
        n_left -= 1;
    }
    ((!crc) & 0xFFFF) as i32
}

game! {
    F_TkMenuExecHddCopyTask => tk_menu_exec_hdd_copy_task();
    F_MenuHdd_Close => menu_hdd_close();
    F_TkMenuCtrlHdd => tk_menu_ctrl_hdd(u32);
    F_MenuHdd_DrawNop_Inner => menu_hdd_draw_nop_inner();
    F_MenuHdd_DrawNop => menu_hdd_draw_nop();
    F_MenuHdd_RegistNop => menu_hdd_regist_nop();
    F_func_00251080 => func_00251080() -> i32;
    F_MenuHdd_WindowReset => menu_hdd_window_reset(u32);
    F_MenuHdd_SleepNop => menu_hdd_sleep_nop();
    F_MenuHdd_RemoveNop => menu_hdd_remove_nop();
    F_TkCalcCrc16 => tk_calc_crc16(i32, u32) -> i32;
}
