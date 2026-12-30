//! Meswin DVD/file helpers for loading menu resources and reading TO data.

use crate::prelude::*;

mod sys_vt {
    pub const READ_FILE: u32 = 0x00;
    pub const F8: u32 = 0x08;
    pub const F10: u32 = 0x10;
    pub const F14: u32 = 0x14;
}

pub fn to_dvd_file_read_auto(c: &mut Ctx, group: i32, id: i32) -> u32 {
    let vt: u32 = call(c, F_GetCD, &[]);

    let f10 = c.word(vt + sys_vt::F10);
    call::<i32>(c, f10, &[group.into()]);

    let f14 = c.word(vt + sys_vt::F14);
    let size: i32 = call(c, f14, &[id.into()]);
    if size == 0 {
        return 0;
    }

    let buf: u32 = call(c, F_user_malloc, &[size.into(), 2i32.into(), g_TOMeswinSrcFileName.into(), 0xC67i32.into()]);
    if buf == 0 {
        return 0;
    }

    call::<()>(c, F_TODVDFileRead, &[group.into(), id.into(), buf.into()]);
    buf
}

pub fn to_dvd_file_start_read(c: &mut Ctx, group: i32, id: i32, buffer: u32) {
    let vt: u32 = call(c, F_GetCD, &[]);
    c.set_word(g_TOCdLib, vt);

    let cd = c.word(g_TOCdLib);
    let f10 = c.word(cd + sys_vt::F10);
    call::<i32>(c, f10, &[group.into()]);

    let f14 = c.word(cd + sys_vt::F14);
    let size: i32 = call(c, f14, &[id.into()]);
    if size != 0 {
        let read_file = c.word(cd + sys_vt::READ_FILE);
        call::<i32>(c, read_file, &[id.into(), buffer.into(), 0u32.into(), 0u32.into()]);
    }
}

pub fn to_dvd_file_read_poll(c: &mut Ctx) -> i32 {
    let cd = c.word(g_TOCdLib);
    let f8 = c.word(cd + sys_vt::F8);
    call::<i32>(c, f8, &[1i32.into()])
}

pub fn to_dvd_file_get_size(c: &mut Ctx, a: i32) -> i32 {
    let vt: u32 = call(c, F_GetCD, &[]);
    let f10 = c.word(vt + sys_vt::F10);
    call::<i32>(c, f10, &[0x12i32.into()]);

    let f14 = c.word(vt + sys_vt::F14);
    call::<i32>(c, f14, &[a.into()])
}

pub fn to_meswin_get_build_date_string(_c: &mut Ctx) -> u32 {
    g_TOMeswinBuildDateString
}

game! {
    F_TODVDFileReadAuto => to_dvd_file_read_auto(i32, i32) -> u32;
    F_TODVDFileStartRead => to_dvd_file_start_read(i32, i32, u32) -> ();
    F_TODVDFileReadPoll => to_dvd_file_read_poll() -> i32;
    F_TODVDFileGetSize => to_dvd_file_get_size(i32) -> i32;
    F_TOMeswinGetBuildDateString => to_meswin_get_build_date_string() -> u32;
}
