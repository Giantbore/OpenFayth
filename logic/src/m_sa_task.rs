//! Task groups of the scheduler: set up a group's memory, create, run and delete its tasks.
use crate::prelude::*;

/// Offsets in struct SaTaskGroup.
mod group {
    pub const ENTER: u32 = 0x0;
    pub const LEAVE: u32 = 0x4;
    pub const START: u32 = 0x8;
    pub const TASKS: u32 = 0xc;
    pub const SCHEDULER: u32 = 0x10;
    pub const QUEUES: u32 = 0x14;
    pub const CAPACITY: u32 = 0x18;
    pub const COUNT: u32 = 0x1c;
    pub const GROUP: u32 = 0x20;
    pub const OWNED: u32 = 0x24;
    pub const SIZE: u32 = 0x28;
}

mod task {
    pub const SIZE: u32 = 0x1310;
}

mod scheduler {
    pub const SIZE: u32 = 0x370;
}

/// Sizes of SaGroupRef, SaHookSlot and SaStartSlot.
const GROUP_SLOT: u32 = 4;
const HOOK_SLOT: u32 = 4;
const START_SLOT: u32 = 4;

/// Compact four 32-bit movie pixels to twelve RGB bytes in place.
pub fn sa_pack_rgba32_to_rgb24(c: &mut Ctx, src: u32, count: u32) {
    let mut inp = src;
    let mut out = src;
    let mut count = count & !3;
    while count != 0 {
        let v0 = c.u8(inp);
        c.set_u8(out, v0);
        let v1 = c.u8(inp.wrapping_add(1));
        c.set_u8(out.wrapping_add(1), v1);
        let v2 = c.u8(inp.wrapping_add(2));
        c.set_u8(out.wrapping_add(2), v2);
        inp = inp.wrapping_add(4);
        out = out.wrapping_add(3);
        count -= 1;
    }
}

/// Calls fn(arg); the stack is not moved.
pub fn sa_call_on_stack(c: &mut Ctx, _stack: u32, _size: i32, func: u32, arg: u32) {
    call::<()>(c, func, &[arg.into()]);
}

pub fn sa_task_start(c: &mut Ctx, _on: i32) {
    for i in (0..8u32).rev() {
        c.set_word(g_SaTaskGroups + i.wrapping_mul(GROUP_SLOT), 0);
    }
}

pub fn task_create_in_group(c: &mut Ctx, n: i32, entry: u32, arg: i32, priority: i32) -> u32 {
    let saved_scheduler = c.word(g_SaTaskScheduler);
    let grp = c.word(g_SaTaskGroups + (n as u32).wrapping_mul(GROUP_SLOT));
    let saved_capacity = c.int(g_SaTaskCapacity);
    let tasks = c.word(grp + group::TASKS);
    c.set_word(g_SaTaskTasks, tasks);
    let scheduler = c.word(grp + group::SCHEDULER);
    c.set_word(g_SaTaskScheduler, scheduler);
    let queues = c.word(grp + group::QUEUES);
    c.set_word(g_SaTaskQueues, queues);
    let capacity = c.int(grp + group::CAPACITY);
    c.set_int(g_SaTaskCapacity, capacity);
    let ret = call::<u32>(c, F_task_create_asm, &[entry.into(), arg.into(), priority.into()]);
    c.set_word(g_SaTaskScheduler, saved_scheduler);
    c.set_int(g_SaTaskCapacity, saved_capacity);
    ret
}

pub fn sa_task_create_g0(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 0, entry, arg, priority)
}

pub fn sa_task_create_g1(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 1, entry, arg, priority)
}

pub fn sa_task_create_g2(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 2, entry, arg, priority)
}

pub fn sa_task_create_g3(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 3, entry, arg, priority)
}

pub fn sa_task_create_g4(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 4, entry, arg, priority)
}

pub fn sa_task_create_g5(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 5, entry, arg, priority)
}

pub fn sa_task_create_g6(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 6, entry, arg, priority)
}

pub fn task_create_group7(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    task_create_in_group(c, 7, entry, arg, priority)
}

pub fn sa_task_run_in_group(c: &mut Ctx, n: i32) {
    let saved_scheduler = c.word(g_SaTaskScheduler);
    let slot = g_SaTaskGroups + (n as u32).wrapping_mul(GROUP_SLOT);
    let grp = c.word(slot);
    let saved_capacity = c.int(g_SaTaskCapacity);
    let addr = c.word(slot);
    c.set_word(g_SaTaskGroupAddr, addr);
    let tasks = c.word(grp + group::TASKS);
    c.set_word(g_SaTaskTasks, tasks);
    let scheduler = c.word(grp + group::SCHEDULER);
    c.set_word(g_SaTaskScheduler, scheduler);
    let queues = c.word(grp + group::QUEUES);
    c.set_word(g_SaTaskQueues, queues);
    let capacity = c.int(grp + group::CAPACITY);
    c.set_int(g_SaTaskCapacity, capacity);
    let count = c.int(grp + group::COUNT);
    c.set_int(grp + group::COUNT, count.wrapping_add(1));
    call::<()>(c, F_task_run_asm, &[]);
    c.set_word(g_SaTaskScheduler, saved_scheduler);
    c.set_int(g_SaTaskCapacity, saved_capacity);
}

pub fn sa_task_run_g0(c: &mut Ctx) {
    sa_task_run_in_group(c, 0);
}

pub fn sa_task_run_g1(c: &mut Ctx) {
    sa_task_run_in_group(c, 1);
}

pub fn sa_task_run_g2(c: &mut Ctx) {
    sa_task_run_in_group(c, 2);
}

pub fn sa_task_run_g3(c: &mut Ctx) {
    sa_task_run_in_group(c, 3);
}

pub fn sa_task_run_g4(c: &mut Ctx) {
    sa_task_run_in_group(c, 4);
}

pub fn sa_task_run_g5(c: &mut Ctx) {
    sa_task_run_in_group(c, 5);
}

pub fn sa_task_run_g6(c: &mut Ctx) {
    sa_task_run_in_group(c, 6);
}

pub fn sa_task_run_g7(c: &mut Ctx) {
    sa_task_run_in_group(c, 7);
}

pub fn sa_task_delete_in_group(c: &mut Ctx, n: i32) {
    let slot = g_SaTaskGroups + (n as u32).wrapping_mul(GROUP_SLOT);
    let task = c.word(slot);
    if c.int(task + group::OWNED) != 0 {
        call::<()>(c, F_user_free, &[task.into(), 0xAi32.into()]);
    }
    c.set_word(slot, 0);
}

pub fn sa_task_delete_g0(c: &mut Ctx) {
    sa_task_delete_in_group(c, 0);
}

pub fn sa_task_delete_g1(c: &mut Ctx) {
    sa_task_delete_in_group(c, 1);
}

pub fn sa_task_delete_g2(c: &mut Ctx) {
    sa_task_delete_in_group(c, 2);
}

pub fn sa_task_delete_g3(c: &mut Ctx) {
    sa_task_delete_in_group(c, 3);
}

pub fn sa_task_delete_g4(c: &mut Ctx) {
    sa_task_delete_in_group(c, 4);
}

pub fn sa_task_delete_g5(c: &mut Ctx) {
    sa_task_delete_in_group(c, 5);
}

pub fn sa_task_delete_g6(c: &mut Ctx) {
    sa_task_delete_in_group(c, 6);
}

pub fn sa_task_delete_g7(c: &mut Ctx) {
    sa_task_delete_in_group(c, 7);
}

pub fn task_create_global(c: &mut Ctx, grp: u32, entry: u32, arg: i32, priority: i32) -> u32 {
    let saved_scheduler = c.word(g_SaTaskScheduler);
    let saved_capacity = c.int(g_SaTaskCapacity);
    let tasks = c.word(grp + group::TASKS);
    c.set_word(g_SaTaskTasks, tasks);
    let scheduler = c.word(grp + group::SCHEDULER);
    c.set_word(g_SaTaskScheduler, scheduler);
    let queues = c.word(grp + group::QUEUES);
    c.set_word(g_SaTaskQueues, queues);
    let capacity = c.int(grp + group::CAPACITY);
    c.set_int(g_SaTaskCapacity, capacity);
    let ret = call::<u32>(c, F_task_create_asm, &[entry.into(), arg.into(), priority.into()]);
    c.set_word(g_SaTaskScheduler, saved_scheduler);
    c.set_int(g_SaTaskCapacity, saved_capacity);
    ret
}

pub fn task_create_asm_thunk(c: &mut Ctx, entry: u32, arg: i32, priority: i32) -> u32 {
    call::<u32>(c, F_task_create_asm, &[entry.into(), arg.into(), priority.into()])
}

pub fn sa_task_buff_size_get(_c: &mut Ctx, n: i32) -> i32 {
    /* One 0x20-byte queue link per task, plus the fixed scheduler area and alignment slack. */
    let n = n as u32;
    (n.wrapping_mul(task::SIZE).wrapping_add(n << 5).wrapping_add(0x607) & 0xFFFF_FFC0) as i32
}

pub fn sa_task_init2(c: &mut Ctx, n: i32, grp: u32, owned: i32) -> u32 {
    let task_bytes = (n as u32).wrapping_mul(task::SIZE);
    let saved_scheduler = c.word(g_SaTaskScheduler);
    let saved_capacity = c.int(g_SaTaskCapacity);
    let mut task_base = grp.wrapping_add(group::SIZE);
    let mut align = task_base & 0xF;
    if align != 0 {
        align = align.wrapping_sub(0x10);
        task_base = task_base.wrapping_sub(align);
    }
    c.set_word(grp + group::TASKS, task_base);
    let mut i: u32 = 0;
    while i < 8 {
        if c.word(g_SaTaskGroups + i.wrapping_mul(GROUP_SLOT)) == 0 {
            break;
        }
        i += 1;
    }
    if i == 8 {
        call::<()>(
            c,
            F_movie_err,
            &[g_SaTaskGroupMaxAssertStr.into(), g_SaTaskSrcFileName.into(), 0xFEi32.into()],
        );
    }
    c.set_word(g_SaTaskGroups + i.wrapping_mul(GROUP_SLOT), grp);
    c.set_int(grp + group::GROUP, i as i32);
    c.set_word(grp + group::TASKS, task_base);
    c.set_word(g_SaTaskTasks, task_base);
    c.set_word(grp + group::SCHEDULER, task_base.wrapping_add(task_bytes));
    let scheduler = c.word(grp + group::SCHEDULER);
    c.set_word(g_SaTaskScheduler, scheduler);
    let queues = c.word(grp + group::SCHEDULER).wrapping_add(scheduler::SIZE);
    c.set_word(grp + group::QUEUES, queues);
    let queues = c.word(grp + group::QUEUES);
    c.set_word(g_SaTaskQueues, queues);
    c.set_int(grp + group::CAPACITY, n);
    c.set_int(g_SaTaskCapacity, n);
    let start = c.word(g_SaGroupStartSlots + i.wrapping_mul(START_SLOT));
    c.set_word(grp + group::START, start);
    let enter = c.word(g_SaGroupEnterHooks + i.wrapping_mul(HOOK_SLOT));
    c.set_word(grp + group::ENTER, enter);
    let leave = c.word(g_SaGroupLeaveHooks + i.wrapping_mul(HOOK_SLOT));
    c.set_word(grp + group::LEAVE, leave);
    c.set_int(grp + group::OWNED, owned);
    c.set_int(grp + group::COUNT, 0);
    call::<()>(c, F_task_init_asm, &[]);
    c.set_word(g_SaTaskScheduler, saved_scheduler);
    c.set_int(g_SaTaskCapacity, saved_capacity);
    grp
}

pub fn sa_task_init(c: &mut Ctx, n: i32) -> u32 {
    let size = sa_task_buff_size_get(c, n);
    let mem = call::<u32>(
        c,
        F_user_malloc,
        &[size.into(), 10i32.into(), g_SaTaskSrcFileName.into(), 0x11Ai32.into()],
    );
    sa_task_init2(c, n, mem, 1)
}

game! {
    F_SaCallOnStack => sa_call_on_stack(u32, i32, u32, u32);
    F_SaPackRgba32ToRgb24 => sa_pack_rgba32_to_rgb24(u32, u32);
    F_sa_task_start => sa_task_start(i32);
    F_task_create_in_group => task_create_in_group(i32, u32, i32, i32) -> u32;
    F_sa_task_create_g0 => sa_task_create_g0(u32, i32, i32) -> u32;
    F_sa_task_create_g1 => sa_task_create_g1(u32, i32, i32) -> u32;
    F_sa_task_create_g2 => sa_task_create_g2(u32, i32, i32) -> u32;
    F_sa_task_create_g3 => sa_task_create_g3(u32, i32, i32) -> u32;
    F_sa_task_create_g4 => sa_task_create_g4(u32, i32, i32) -> u32;
    F_sa_task_create_g5 => sa_task_create_g5(u32, i32, i32) -> u32;
    F_sa_task_create_g6 => sa_task_create_g6(u32, i32, i32) -> u32;
    F_task_create_group7 => task_create_group7(u32, i32, i32) -> u32;
    F_sa_task_run_in_group => sa_task_run_in_group(i32);
    F_sa_task_run_g0 => sa_task_run_g0();
    F_sa_task_run_g1 => sa_task_run_g1();
    F_sa_task_run_g2 => sa_task_run_g2();
    F_sa_task_run_g3 => sa_task_run_g3();
    F_sa_task_run_g4 => sa_task_run_g4();
    F_sa_task_run_g5 => sa_task_run_g5();
    F_sa_task_run_g6 => sa_task_run_g6();
    F_sa_task_run_g7 => sa_task_run_g7();
    F_sa_task_delete_in_group => sa_task_delete_in_group(i32);
    F_sa_task_delete_g0 => sa_task_delete_g0();
    F_sa_task_delete_g1 => sa_task_delete_g1();
    F_sa_task_delete_g2 => sa_task_delete_g2();
    F_sa_task_delete_g3 => sa_task_delete_g3();
    F_sa_task_delete_g4 => sa_task_delete_g4();
    F_sa_task_delete_g5 => sa_task_delete_g5();
    F_sa_task_delete_g6 => sa_task_delete_g6();
    F_sa_task_delete_g7 => sa_task_delete_g7();
    F_task_create_global => task_create_global(u32, u32, i32, i32) -> u32;
    F_task_create_asm_thunk => task_create_asm_thunk(u32, i32, i32) -> u32;
    F_sa_task_buff_size_get => sa_task_buff_size_get(i32) -> i32;
    F_sa_task_init2 => sa_task_init2(i32, u32, i32) -> u32;
    F_sa_task_init => sa_task_init(i32) -> u32;
}
