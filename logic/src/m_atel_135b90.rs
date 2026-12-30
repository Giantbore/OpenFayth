//! Atel callback queue management (clear, register, exec, query).

use crate::prelude::*;

mod entry {
    pub const FN: u32 = 0x0;
    pub const STATE: u32 = 0x4;
    pub const NAME: u32 = 0x8;
    pub const SIZE: u32 = 0x10;
}

mod queue {
    pub const ENTRIES: u32 = 0x0;
    pub const SIZE: u32 = 256;
}

const ATEL_QUEUE_COUNT: i32 = 2;
const ATEL_QUEUE_CAPACITY: i32 = 15;
const ATEL_QUEUE_SLOTS: i32 = 16;
const ATEL_CALLBACK_NAME_BYTES: u32 = 8;

fn queue_entry(i: i32, n: i32) -> u32 {
    g_AtelCallbackQueues + (i as u32) * queue::SIZE + (n as u32) * entry::SIZE
}

pub fn atel_clear_callback_que(c: &mut Ctx, i: i32) {
    let mut e: u32 = queue_entry(i, 0);
    let mut j: i32 = ATEL_QUEUE_SLOTS - 1;

    while j >= 0 {
        c.set_word(e + entry::FN, 0);
        c.set_int(e + entry::STATE, 0);
        c.set_u8(e + entry::NAME, 0);
        e = e.wrapping_add(entry::SIZE);
        j -= 1;
    }
}

pub fn atel_clear_callback_que_all(c: &mut Ctx) {
    let mut i: i32 = 0;

    while i < ATEL_QUEUE_COUNT {
        atel_clear_callback_que(c, i);
        i += 1;
    }
}

pub fn atel_regist_callback_que2(c: &mut Ctx, i: i32, fn_addr: u32, name: u32) {
    let mut n: i32 = 0;

    while n < ATEL_QUEUE_CAPACITY {
        let e: u32 = queue_entry(i, n);
        if c.word(e + entry::FN) == 0 {
            c.set_word(e + entry::FN, fn_addr);
            c.set_int(e + entry::STATE, 0);
            call::<u32>(c, F_strncpy, &[
                (e + entry::NAME).into(),
                name.into(),
                (ATEL_CALLBACK_NAME_BYTES - 1).into(),
            ]);
            c.set_u8(e + entry::NAME + (ATEL_CALLBACK_NAME_BYTES - 1), 0);
            let next: u32 = queue_entry(i, n + 1);
            c.set_word(next + entry::FN, 0);
            break;
        }
        n += 1;
    }
}

pub fn atel_regist_callback_que(c: &mut Ctx, i: i32, fn_addr: u32) {
    atel_regist_callback_que2(c, i, fn_addr, g_AtelCallbackQueDefaultName);
}

pub fn atel_exec_callback_que(c: &mut Ctx, i: i32) -> i32 {
    let mut dst: u32 = queue_entry(i, 0);
    let ret: i32;

    let fn_addr: u32 = c.word(dst + entry::FN);
    if fn_addr != 0 {
        let state_ptr: u32 = dst + entry::STATE;
        let done: i32 = call::<i32>(c, fn_addr, &[state_ptr.into()]);
        if done != 0 {
            let mut src: u32 = queue_entry(i, 1);
            let mut n: i32 = 0;
            while n < ATEL_QUEUE_CAPACITY {
                let src_fn: u32 = c.word(src + entry::FN);
                c.set_word(dst + entry::FN, src_fn);
                let src_state: i32 = c.int(src + entry::STATE);
                c.set_int(dst + entry::STATE, src_state);
                call::<u32>(c, F_strcpy, &[
                    (dst + entry::NAME).into(),
                    (src + entry::NAME).into(),
                ]);
                src = src.wrapping_add(entry::SIZE);
                dst = dst.wrapping_add(entry::SIZE);
                n += 1;
            }
            let last: u32 = queue_entry(i, ATEL_QUEUE_CAPACITY);
            c.set_word(last + entry::FN, 0);
        }
        let head: u32 = queue_entry(i, 0);
        if c.word(head + entry::FN) == 0 {
            ret = 1;
        } else {
            ret = 0;
        }
    } else {
        ret = 1;
    }
    ret
}

pub fn atel_check_callback_que(c: &mut Ctx, i: i32) -> i32 {
    let e: u32 = queue_entry(i, 0);
    if c.word(e + entry::FN) != 0 {
        1
    } else {
        0
    }
}

pub fn atel_get_callback_que_state(c: &mut Ctx, i: i32) -> i32 {
    let e: u32 = queue_entry(i, 0);
    if c.word(e + entry::FN) != 0 {
        c.int(e + entry::STATE)
    } else {
        0
    }
}

pub fn atel_get_callback_que_name(c: &mut Ctx, i: i32) -> u32 {
    let e: u32 = queue_entry(i, 0);
    if c.word(e + entry::FN) != 0 {
        e + entry::NAME
    } else {
        g_AtelCallbackQueNoneName
    }
}

pub fn atel_count_callback_que(c: &mut Ctx, arg0: i32) -> i32 {
    let mut count: i32 = 0;
    let mut index: i32 = 0;
    let mut entry_ptr: u32 = queue_entry(arg0, 0);
    if c.word(entry_ptr + entry::FN) != 0 {
        count = 1;
        loop {
            index += 1;
            if index >= ATEL_QUEUE_SLOTS {
                break;
            }
            entry_ptr = entry_ptr.wrapping_add(entry::SIZE);
            if c.word(entry_ptr + entry::FN) == 0 {
                break;
            }
            count += 1;
        }
    }
    count
}

pub fn atel_walk_callback_que_stub(c: &mut Ctx, a: i32) {
    let mut remaining: i32 = atel_count_callback_que(c, a);
    if remaining > 0 {
        loop {
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

pub fn atel_is_callback_que(c: &mut Ctx) -> i32 {
    atel_check_callback_que(c, 0)
}

game! {
    F_AtelClearCallbackQue => atel_clear_callback_que(i32);
    F_AtelClearCallbackQueAll => atel_clear_callback_que_all();
    F_AtelRegistCallbackQue2 => atel_regist_callback_que2(i32, u32, u32);
    F_AtelRegistCallbackQue => atel_regist_callback_que(i32, u32);
    F_AtelExecCallbackQue => atel_exec_callback_que(i32) -> i32;
    F_AtelCheckCallbackQue => atel_check_callback_que(i32) -> i32;
    F_AtelGetCallbackQueState => atel_get_callback_que_state(i32) -> i32;
    F_AtelGetCallbackQueName => atel_get_callback_que_name(i32) -> u32;
    F_AtelCountCallbackQue => atel_count_callback_que(i32) -> i32;
    F_AtelWalkCallbackQueStub => atel_walk_callback_que_stub(i32);
    F_AtelIsCallbackQue => atel_is_callback_que() -> i32;
}
