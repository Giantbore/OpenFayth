//! Memory allocation wrappers of yiMemory: they call the game's allocator with the yiMemory source file name.
use crate::prelude::*;

pub fn yi_memory_print_constants(c: &mut Ctx) {
    let fmt = g_YiMemoryDebugDecFmt;
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x80i32.into()]);
    call::<i32>(c, F_printf, &[fmt.into(), 0x40i32.into()]);
}

pub fn yi_malloc(c: &mut Ctx, size: i32) -> u32 {
    call::<u32>(c, F_user_malloc, &[size.into(), 0xCi32.into(), g_YiMemorySrcFileName.into(), (-1i32).into()])
}

pub fn yi_malloc64(c: &mut Ctx, size: i32) -> u32 {
    call::<()>(c, F_Sg_MemSetAlign, &[0x40i32.into()]);
    call::<u32>(c, F_user_malloc, &[size.into(), 0xCi32.into(), g_YiMemorySrcFileName.into(), (-1i32).into()])
}

pub fn yi_malloc_d(c: &mut Ctx, size: i32) -> u32 {
    call::<u32>(c, F_user_mallocD, &[size.into(), 0xCi32.into(), g_YiMemorySrcFileName.into(), (-1i32).into()])
}

pub fn yi_malloc_quiet(c: &mut Ctx, size: i32) -> u32 {
    call::<()>(c, F_Sg_MemSetErrorIgnore, &[1i32.into()]);
    call::<u32>(c, F_user_malloc, &[size.into(), 0xCi32.into(), g_YiMemorySrcFileName.into(), (-1i32).into()])
}

pub fn yi_free(c: &mut Ctx, h: u32) {
    call::<()>(c, F_user_free, &[h.into(), 0xCi32.into()]);
}

pub fn yi_realloc(c: &mut Ctx, a: i32, b: i32) -> i32 {
    call::<i32>(c, F_Sg_MemReallocTmp, &[a.into(), b.into()])
}

game! {
    F_yiMemoryPrintConstants => yi_memory_print_constants();
    F_yiMalloc => yi_malloc(i32) -> u32;
    F_yiMalloc64 => yi_malloc64(i32) -> u32;
    F_yiMallocD => yi_malloc_d(i32) -> u32;
    F_yiMallocQuiet => yi_malloc_quiet(i32) -> u32;
    F_yiFree => yi_free(u32);
    F_yiRealloc => yi_realloc(i32, i32) -> i32;
}
