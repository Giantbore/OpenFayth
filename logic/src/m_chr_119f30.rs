//! Loads the ELF symbol table of a PC-side file into EE memory, and finds the symbol that holds an address.
use crate::prelude::*;

mod ehdr {
    pub const PHOFF: u32 = 0x1c;
    pub const SHOFF: u32 = 0x20;
    pub const PHENTSIZE: u32 = 0x2a;
    pub const PHNUM: u32 = 0x2c;
    pub const SHENTSIZE: u32 = 0x2e;
    pub const SHNUM: u32 = 0x30;
    pub const SIZE: u32 = 0x34;
}

mod sect {
    pub const TYPE: u32 = 0x4;
    pub const OFFSET: u32 = 0x10;
    pub const SIZE: u32 = 0x14;
    pub const ENTSIZE: u32 = 0x24;
    pub const STRIDE: u32 = 0x28;
}

mod sym {
    pub const NAME: u32 = 0x0;
    pub const VALUE: u32 = 0x4;
    pub const SIZE: u32 = 0x8;
    pub const INFO: u32 = 0xc;
    pub const STRIDE: u32 = 0x10;
}

const ELF_LOCAL_FUNC: u8 = 0x02;
const ELF_GLOBAL_FUNC: u8 = 0x12;
const SYM_BUFFER: u32 = 0x05F01000;

fn is_func(info: u8) -> bool {
    info == ELF_LOCAL_FUNC || info == ELF_GLOBAL_FUNC
}

/// Address of element `i` of an array with elements of `stride` bytes.
fn at(base: u32, i: i32, stride: u32) -> u32 {
    base.wrapping_add((i as u32).wrapping_mul(stride))
}

pub fn sg_sym_compare(c: &mut Ctx, a: u32, b: u32) -> i32 {
    let mut kb: i32 = 1;
    let mut ka: i32 = 1;
    if is_func(c.u8(a + sym::INFO)) {
        ka = 0;
    }
    if is_func(c.u8(b + sym::INFO)) {
        kb = 0;
    }
    if ka != kb {
        return ka - kb;
    }
    c.word(b + sym::VALUE).wrapping_sub(c.word(a + sym::VALUE)) as i32
}

pub fn sg_load_elf_symbols(c: &mut Ctx, filename: u32) {
    with_stack(c, ehdr::SIZE, |c, eh| {
        let mut addr = SYM_BUFFER;
        let mut str_shdr: u32 = 0;
        let mut num_syms: i32 = 0;

        c.set_u8(g_SgSymLoaded, 0);
        call::<i32>(c, F_printf, &[g_SgAnalyzeElfFmt.into(), filename.into()]);
        call::<u32>(c, F_Sg_PcReadL, &[filename.into(), eh.into(), 0i32.into(), ehdr::SIZE.into()]);

        let ph_size = c.u16(eh + ehdr::PHENTSIZE) as i32;
        let ph_num = c.u16(eh + ehdr::PHNUM) as i32;
        let ph_bytes = ph_size.wrapping_mul(ph_num);
        let sh_size = c.u16(eh + ehdr::SHENTSIZE) as i32;
        let sh_num = c.u16(eh + ehdr::SHNUM) as i32;
        let sh_bytes = sh_size.wrapping_mul(sh_num);
        let phdr = call::<u32>(c, F_SgMalloc, &[ph_bytes.into()]);
        let shdr = call::<u32>(c, F_SgMalloc, &[sh_bytes.into()]);
        let ph_off = c.word(eh + ehdr::PHOFF);
        call::<u32>(c, F_Sg_PcReadL, &[filename.into(), phdr.into(), ph_off.into(), ph_bytes.into()]);
        let sh_off = c.word(eh + ehdr::SHOFF);
        call::<u32>(c, F_Sg_PcReadL, &[filename.into(), shdr.into(), sh_off.into(), sh_bytes.into()]);

        c.set_word(g_SgSymTable, 0);
        c.set_word(g_SgSymStrings, 0);

        for i in 0..sh_num {
            let s = at(shdr, i, sect::STRIDE);
            if c.word(s + sect::TYPE) == 3 {
                str_shdr = s;
            }
        }

        if str_shdr != 0 {
            c.set_word(g_SgSymStrings, addr);
            let off = c.word(str_shdr + sect::OFFSET);
            let size = c.word(str_shdr + sect::SIZE);
            call::<u32>(c, F_Sg_PcReadL, &[filename.into(), SYM_BUFFER.into(), off.into(), size.into()]);
            addr = addr.wrapping_add(size);
            while (addr & 0xF) != 0 {
                addr = addr.wrapping_add(1);
            }
        }

        if c.word(g_SgSymStrings) == 0 {
            return;
        }

        for i in 0..sh_num {
            let s = at(shdr, i, sect::STRIDE);
            if c.word(s + sect::TYPE) == 2 {
                let size = c.word(s + sect::SIZE);
                let entsize = c.word(s + sect::ENTSIZE);
                // Unsigned divide by zero gives 0xffffffff on the R5900.
                let n = if entsize == 0 { u32::MAX } else { size / entsize };
                num_syms = n as i32;
                c.set_word(g_SgSymTable, addr);
                let off = c.word(s + sect::OFFSET);
                call::<u32>(c, F_Sg_PcReadL, &[filename.into(), addr.into(), off.into(), size.into()]);
                addr = addr.wrapping_add(size);
                while (addr & 0xF) != 0 {
                    addr = addr.wrapping_add(1);
                }
                break;
            }
        }

        let strs = c.word(g_SgSymStrings);
        call::<i32>(c, F_printf, &[g_SgSymStringsAddrFmt.into(), strs.into()]);
        let table = c.word(g_SgSymTable);
        call::<i32>(c, F_printf, &[g_SgSymTableAddrFmt.into(), table.into()]);
        call::<i32>(c, F_printf, &[g_SgDebugLastFmt.into(), addr.into()]);

        if table != 0 && strs != 0 {
            call::<()>(c, F_qsort, &[table.into(), num_syms.into(), 0x10i32.into(), F_Sg_SymCompare.into()]);
            c.set_int(g_SgSymCount, 0);
            c.set_int(g_SgSymFuncStart, 0);
            for i in 0..num_syms {
                if is_func(c.u8(at(table, i, sym::STRIDE) + sym::INFO)) {
                    c.set_int(g_SgSymFuncStart, i);
                    break;
                }
            }
            let mut i = c.int(g_SgSymFuncStart);
            if i < num_syms {
                loop {
                    let info = c.u8(at(table, i, sym::STRIDE) + sym::INFO);
                    if is_func(info) {
                        let n = c.int(g_SgSymCount).wrapping_add(1);
                        c.set_int(g_SgSymCount, n);
                    } else {
                        break;
                    }
                    i = i.wrapping_add(1);
                    if i >= num_syms {
                        break;
                    }
                }
            }
            let start = c.int(g_SgSymFuncStart);
            let count = c.int(g_SgSymCount);
            call::<i32>(c, F_printf, &[g_SgSymTopCountFmt.into(), start.into(), count.into()]);
            if c.int(g_SgSymCount) != 0 {
                c.set_u8(g_SgSymLoaded, 1);
            }
        }

        call::<()>(c, F_SgFree, &[shdr.into()]);
        call::<()>(c, F_SgFree, &[phdr.into()]);
    });
}

pub fn sg_get_func_name(c: &mut Ctx, a: u32) -> u32 {
    c.set_word(g_SgSymFound, 0);
    if c.u8(g_SgSymLoaded) == 0 {
        return g_SgEmptyFuncName;
    }
    let table = c.word(g_SgSymTable);
    let start = c.int(g_SgSymFuncStart);
    let mut p = at(table, start, sym::STRIDE);
    let mut n = c.int(g_SgSymCount).wrapping_sub(1);
    while n != -1 {
        if a >= c.word(p + sym::VALUE) {
            c.set_word(g_SgSymFound, p);
            let strs = c.word(g_SgSymStrings);
            return strs.wrapping_add(c.word(p + sym::NAME));
        }
        n = n.wrapping_sub(1);
        p = p.wrapping_add(sym::STRIDE);
    }
    g_SgEmptyFuncName
}

pub fn sg_sym_get_addr(c: &mut Ctx) -> i32 {
    let found = c.word(g_SgSymFound);
    if found == 0 {
        return 0;
    }
    if c.u8(g_SgSymLoaded) == 0 {
        return 0;
    }
    c.int(found + sym::VALUE)
}

pub fn sg_sym_get_size(c: &mut Ctx) -> i32 {
    let found = c.word(g_SgSymFound);
    if found == 0 {
        return 0;
    }
    if c.u8(g_SgSymLoaded) == 0 {
        return 0;
    }
    c.int(found + sym::SIZE)
}

game! {
    F_Sg_SymCompare => sg_sym_compare(u32, u32) -> i32;
    F_Sg_LoadElfSymbols => sg_load_elf_symbols(u32);
    F_Sg_GetFuncName => sg_get_func_name(u32) -> u32;
    F_Sg_SymGetAddr => sg_sym_get_addr() -> i32;
    F_Sg_SymGetSize => sg_sym_get_size() -> i32;
}
