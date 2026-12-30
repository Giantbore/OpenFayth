//! EE thread scheduler, active only with `FFX_SCHED_FIX=3`.
//!
//! Each started EE thread owns a std host thread. Only one host thread
//! runs guest code at a time: this is the "baton" (`STICK`, u64 token
//! + Condvar). A switch saves the registers of the `Ctx` into the TCB of
//! the outgoing thread, loads those of the incoming thread, then passes the baton.
//!
//! Reference semantics: `ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`
//! (strict priority, smaller = higher priority; FIFO at equal priority;
//! preemption only when a higher-priority thread becomes ready, outside
//! an interrupt; timeslice on VBlank for threads of equal priority).

use std::collections::VecDeque;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};

use crate::{Ctx, OptAddr};

pub const PRIO_COUNT: usize = 128;
pub const MAIN_ID: i32 = 1;
pub const FIRST_TID: i32 = 2;
/// Priority of the main thread (reference: `EeScheduler::reset`, 0).
pub const MAIN_PRIO: i32 = 0;
/// Host stack of each EE thread (virtual reservation, lazy).
const HOST_STACK: usize = 64 << 20;
const TRACE_CAP: u32 = 3000;

pub const KE_OK: i32 = 0;
pub const KE_ERROR: i32 = -1;
pub const KE_ILLEGAL_PRIORITY: i32 = -403;
pub const KE_ILLEGAL_THID: i32 = -406;
pub const KE_UNKNOWN_THID: i32 = -407;
pub const KE_UNKNOWN_SEMID: i32 = -408;
pub const KE_UNKNOWN_EVFID: i32 = -409;
pub const KE_DORMANT: i32 = -413;
pub const KE_NOT_DORMANT: i32 = -414;
pub const KE_NOT_SUSPEND: i32 = -415;
pub const KE_NOT_WAIT: i32 = -416;
pub const KE_RELEASE_WAIT: i32 = -418;
pub const KE_SEMA_ZERO: i32 = -419;
pub const KE_SEMA_OVF: i32 = -420;
pub const KE_EVF_COND: i32 = -421;
pub const KE_WAIT_DELETE: i32 = -425;

pub const WEF_OR: u32 = 0x01;
pub const WEF_CLEAR: u32 = 0x10;
pub const WEF_CLEAR_ALL: u32 = 0x20;

fn e(v: i32) -> u32 {
    v as u32
}

// ---------------------------------------------------------------------------
// Pure logic (without host threads): priority queues, semaphores, flags.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Dormant,
    Ready,
    Running,
    Wait,
    Suspend,
    WaitSuspend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Nothing,
    Sleep,
    Sema(i32),
    EventFlag { id: i32, bits: u32, mode: u32, res: u32 },
}

/// Registers saved at the switch (VU0 excluded: shared hardware).
#[derive(Clone)]
pub struct Regs {
    gpr: [u128; 32],
    hi: u128,
    lo: u128,
    hi1: u128,
    lo1: u128,
    fpr: [u32; 32],
    fcr31: u32,
    sa: u32,
    entry_pc: OptAddr,
    jump: OptAddr,
    pc: u32,
}

#[derive(Clone)]
pub struct Tcb {
    pub id: i32,
    pub entry: u32,
    /// Fields of `ee_thread_t` (metadata for ReferThreadStatus).
    pub gp: u32,
    pub stack: u32,
    pub stack_size: i32,
    pub attr: u32,
    pub option: u32,
    pub init_prio: i32,
    pub prio: i32,
    pub status: Status,
    pub wait: Wait,
    /// Value returned to the blocking syscall when the thread resumes.
    pub wake_ret: u32,
    pub wakeup_count: u32,
    pub suspend_count: u32,
    /// Effective values set by StartThread (a0, gp, sp).
    pub arg: u32,
    pub start_gp: u32,
    pub start_sp: u32,
    /// Token of the host thread (0 = no host thread: first pass or
    /// thread finished/restarted).
    pub host_token: u64,
    pub regs: Option<Box<Regs>>,
}

impl Tcb {
    fn new(id: i32, prio: i32) -> Self {
        Tcb {
            id,
            entry: 0,
            gp: 0,
            stack: 0,
            stack_size: 0,
            attr: 0,
            option: 0,
            init_prio: prio,
            prio,
            status: Status::Dormant,
            wait: Wait::Nothing,
            wake_ret: 0,
            wakeup_count: 0,
            suspend_count: 0,
            arg: 0,
            start_gp: 0,
            start_sp: 0,
            host_token: 0,
            regs: None,
        }
    }
}

/// Ready queues: one FIFO queue per priority (0 = the highest priority).
#[derive(Clone)]
pub struct ReadyQueues {
    q: Vec<VecDeque<i32>>,
}

impl ReadyQueues {
    pub fn new() -> Self {
        ReadyQueues { q: (0..PRIO_COUNT).map(|_| VecDeque::new()).collect() }
    }

    pub fn push(&mut self, prio: i32, tid: i32, front: bool) {
        let Some(qq) = self.q.get_mut(prio as usize) else { return };
        if front {
            qq.push_front(tid);
        } else {
            qq.push_back(tid);
        }
    }

    pub fn remove(&mut self, prio: i32, tid: i32) -> bool {
        let Some(qq) = self.q.get_mut(prio as usize) else { return false };
        match qq.iter().position(|&t| t == tid) {
            Some(p) => {
                qq.remove(p);
                true
            }
            None => false,
        }
    }

    pub fn best_prio(&self) -> Option<i32> {
        self.q.iter().position(|qq| !qq.is_empty()).map(|p| p as i32)
    }

    pub fn pop_best(&mut self) -> Option<i32> {
        let p = self.best_prio()? as usize;
        self.q[p].pop_front()
    }

    /// `RotateThreadReadyQueue`: the head of the queue goes to the tail.
    pub fn rotate(&mut self, prio: i32) {
        if let Some(qq) = self.q.get_mut(prio as usize) {
            if qq.len() > 1 {
                if let Some(h) = qq.pop_front() {
                    qq.push_back(h);
                }
            }
        }
    }

    pub fn len(&self) -> usize {
        self.q.iter().map(|q| q.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Default for ReadyQueues {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SemaSignal {
    Woke(i32),
    Incremented,
    Overflow,
}

/// `SignalSema`: a waiting waiter is woken up (without touching the counter),
/// otherwise the counter is incremented up to `max`.
pub fn sema_signal(count: &mut u32, max: u32, waiters: &mut VecDeque<i32>) -> SemaSignal {
    if let Some(t) = waiters.pop_front() {
        return SemaSignal::Woke(t);
    }
    if *count >= max {
        return SemaSignal::Overflow;
    }
    *count += 1;
    SemaSignal::Incremented
}

/// Immediate `WaitSema` / `PollSema`: decrements if possible.
pub fn sema_take(count: &mut u32) -> bool {
    if *count > 0 {
        *count -= 1;
        true
    } else {
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvWaiter {
    pub tid: i32,
    pub bits: u32,
    pub mode: u32,
    pub res: u32,
}

/// Condition of a flag: OR if `WEF_OR`, otherwise AND.
pub fn evf_cond(current: u32, req: u32, mode: u32) -> bool {
    if mode & WEF_OR != 0 {
        current & req != 0
    } else {
        current & req == req
    }
}

/// Side effect of a satisfaction: `WEF_CLEAR_ALL` empties, `WEF_CLEAR` removes `req`.
pub fn evf_consume(bits: &mut u32, req: u32, mode: u32) {
    if mode & WEF_CLEAR_ALL != 0 {
        *bits = 0;
    } else if mode & WEF_CLEAR != 0 {
        *bits &= !req;
    }
}

/// Wakes up, in FIFO order, the waiters whose condition is satisfied
/// (taking into account the side effects of the previous ones). Returns each
/// waiter woken up with the observed value of the bits.
pub fn evf_release(bits: &mut u32, waiters: &mut VecDeque<EvWaiter>) -> Vec<(EvWaiter, u32)> {
    let mut woken = Vec::new();
    let mut i = 0;
    while i < waiters.len() {
        let w = waiters[i];
        if evf_cond(*bits, w.bits, w.mode) {
            let observed = *bits;
            evf_consume(bits, w.bits, w.mode);
            waiters.remove(i);
            woken.push((w, observed));
        } else {
            i += 1;
        }
    }
    woken
}

#[derive(Clone, Default)]
pub struct EvfObj {
    pub bits: u32,
    pub attr: u32,
    pub option: u32,
    pub init: u32,
    pub waiters: VecDeque<EvWaiter>,
}

/// State of the scheduler (part of the `Ctx`).
#[derive(Clone)]
pub struct KState {
    pub on: bool,
    pub cur: i32,
    pub tcbs: crate::fxhash::FxHashMap<i32, Tcb>,
    pub ready: ReadyQueues,
    pub next_tid: i32,
    pub sema_waiters: crate::fxhash::FxHashMap<i32, VecDeque<i32>>,
    pub evf: crate::fxhash::FxHashMap<i32, EvfObj>,
    pub next_evf: i32,
    /// A thread has become ready: check preemption at the next safe point.
    pub need_resched: bool,
    /// Timeslice expired (VBlank): rotation between threads of the same priority.
    pub slice_expired: bool,
    pub trace: bool,
    pub trace_left: u32,
    pub switches: u64,
    pub idle_frames: u64,
    pub shutdown_done: bool,
}

impl Default for KState {
    fn default() -> Self {
        KState {
            on: false,
            cur: MAIN_ID,
            tcbs: Default::default(),
            ready: ReadyQueues::new(),
            next_tid: FIRST_TID,
            sema_waiters: Default::default(),
            evf: Default::default(),
            next_evf: 1,
            need_resched: false,
            slice_expired: false,
            trace: false,
            trace_left: TRACE_CAP,
            switches: 0,
            idle_frames: 0,
            shutdown_done: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Baton and host threads.
// ---------------------------------------------------------------------------

/// Token of the host thread allowed to run guest code. The main thread
/// has token 1; each following host thread receives a new token (a token
/// is never reassigned, so a parked host never wakes up).
static STICK: Mutex<u64> = Mutex::new(1);
static STICK_CV: Condvar = Condvar::new();
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(2);

#[derive(Clone, Copy)]
struct SendPtr(*mut Ctx);

// SAFETY: only one host thread touches the Ctx at a time (baton holder).
unsafe impl Send for SendPtr {}

fn wait_stick(token: u64) {
    let mut g = STICK.lock().unwrap_or_else(|e| e.into_inner());
    while *g != token {
        g = STICK_CV.wait(g).unwrap_or_else(|e| e.into_inner());
    }
}

/// Keeps the host thread forever (EE thread finished or killed).
fn park_forever() -> ! {
    let mut g = STICK.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        g = STICK_CV.wait(g).unwrap_or_else(|e| e.into_inner());
    }
}

fn spawn_host(p: SendPtr, token: u64, entry: u32) {
    let r = std::thread::Builder::new()
        .name(format!("ee-thread-{token}"))
        .stack_size(HOST_STACK)
        .spawn(move || host_main(p, token, entry));
    if let Err(err) = r {
        eprintln!("KT: cannot create the host thread: {err}");
        std::process::exit(101);
    }
}

fn host_main(p: SendPtr, token: u64, entry: u32) {
    wait_stick(token);
    let res = std::panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: only the baton holder accesses the Ctx.
        let c = unsafe { &mut *p.0 };
        if let Some(f) = c.call_fn {
            f(c, entry);
        } else {
            eprintln!("KT: call_fn absent");
        }
    }));
    if res.is_err() {
        eprintln!("KT: panic in an EE thread, stopping the process");
        std::process::exit(101);
    }
    // Return from the entry = implicit ExitThread.
    let c = unsafe { &mut *p.0 };
    c.kt_exit_current(false);
}

/// Passes the baton from `from` (current) to `to`. If `back`, waits until `from`
/// takes the baton back. No reference to the Ctx is kept during the wait.
///
/// SAFETY: `c` points to the shared Ctx; the caller holds the baton.
unsafe fn kt_switch(c: *mut Ctx, from: i32, to: i32, back: bool) {
    let (my_token, to_token, spawn) = {
        let cx = &mut *c;
        cx.kt_save_regs(from);
        let my_token = cx.kt.tcbs.get(&from).map(|t| t.host_token).unwrap_or(0);
        let fresh = cx.kt.tcbs.get(&to).map(|t| t.host_token == 0).unwrap_or(false);
        cx.kt.switches += 1;
        if cx.kt.trace {
            cx.kt_log(format!("SW {from}->{to} back={back} fresh={fresh}"));
        }
        let mut spawn = None;
        if fresh {
            let (tok, entry, arg, sp, gp) = {
                let t = cx.kt.tcbs.get_mut(&to).expect("target thread");
                let tok = NEXT_TOKEN.fetch_add(1, Ordering::Relaxed);
                t.host_token = tok;
                (tok, t.entry, t.arg, t.start_sp, t.start_gp)
            };
            cx.kt_fresh_regs(entry, arg, sp, gp);
            spawn = Some((tok, entry));
        } else {
            cx.kt_load_regs(to);
        }
        if let Some(t) = cx.kt.tcbs.get_mut(&to) {
            t.status = Status::Running;
        }
        cx.kt.cur = to;
        let to_token = cx.kt.tcbs.get(&to).map(|t| t.host_token).unwrap_or(0);
        (my_token, to_token, spawn)
    };
    if let Some((tok, entry)) = spawn {
        spawn_host(SendPtr(c), tok, entry);
    }
    {
        let mut g = STICK.lock().unwrap_or_else(|e| e.into_inner());
        *g = to_token;
    }
    STICK_CV.notify_all();
    if back {
        wait_stick(my_token);
    }
}

// ---------------------------------------------------------------------------
// Scheduler (methods on the Ctx).
// ---------------------------------------------------------------------------

impl Ctx {
    /// Initializes the main thread at the first pass in mode 3.
    pub fn kt_ensure(&mut self) {
        if self.kt.on {
            return;
        }
        self.kt.on = true;
        self.kt.trace = std::env::var("FFX_KTRACE").map(|v| v == "1").unwrap_or(false);
        let mut main = Tcb::new(MAIN_ID, MAIN_PRIO);
        main.status = Status::Running;
        main.host_token = 1;
        main.gp = self.u32(28);
        self.kt.tcbs.insert(MAIN_ID, main);
        self.kt.cur = MAIN_ID;
    }

    pub fn kt_log(&mut self, msg: String) {
        if !self.kt.trace || self.kt.trace_left == 0 {
            return;
        }
        self.kt.trace_left -= 1;
        eprintln!("KT vbl={} {}", self.vblank_frames, msg);
    }

    fn kt_save_regs(&mut self, tid: i32) {
        let r = Regs {
            gpr: self.gpr,
            hi: self.hi,
            lo: self.lo,
            hi1: self.hi1,
            lo1: self.lo1,
            fpr: self.fpr,
            fcr31: self.fcr31,
            sa: self.sa,
            entry_pc: self.entry_pc,
            jump: self.jump,
            pc: self.pc,
        };
        if let Some(t) = self.kt.tcbs.get_mut(&tid) {
            t.regs = Some(Box::new(r));
        }
    }

    fn kt_load_regs(&mut self, tid: i32) {
        let regs = self.kt.tcbs.get_mut(&tid).and_then(|t| t.regs.take());
        if let Some(r) = regs {
            self.gpr = r.gpr;
            self.hi = r.hi;
            self.lo = r.lo;
            self.hi1 = r.hi1;
            self.lo1 = r.lo1;
            self.fpr = r.fpr;
            self.fcr31 = r.fcr31;
            self.sa = r.sa;
            self.entry_pc = r.entry_pc;
            self.jump = r.jump;
            self.pc = r.pc;
        }
    }

    /// Initial state of a started thread (like `StartThread` of the reference).
    fn kt_fresh_regs(&mut self, entry: u32, arg: u32, sp: u32, gp: u32) {
        self.gpr = [0u128; 32];
        self.hi = 0;
        self.lo = 0;
        self.hi1 = 0;
        self.lo1 = 0;
        self.fpr = [0u32; 32];
        self.fcr31 = 0;
        self.sa = 0;
        self.entry_pc = OptAddr::None;
        self.jump = OptAddr::None;
        self.pc = entry;
        self.set32(4, arg);
        self.set32(28, gp);
        self.set32(29, sp);
        self.set32(31, 0);
    }

    /// Removes `tid` from the queues and the wait objects.
    fn kt_detach(&mut self, tid: i32) {
        let (prio, wait) = match self.kt.tcbs.get(&tid) {
            Some(t) => (t.prio, t.wait),
            None => return,
        };
        self.kt.ready.remove(prio, tid);
        match wait {
            Wait::Sema(id) => {
                if let Some(q) = self.kt.sema_waiters.get_mut(&id) {
                    q.retain(|&t| t != tid);
                }
            }
            Wait::EventFlag { id, .. } => {
                if let Some(o) = self.kt.evf.get_mut(&id) {
                    o.waiters.retain(|w| w.tid != tid);
                }
            }
            _ => {}
        }
        if let Some(t) = self.kt.tcbs.get_mut(&tid) {
            t.wait = Wait::Nothing;
        }
    }

    /// Puts a thread in Ready (back of the queue) or Suspend if suspended.
    fn kt_enqueue(&mut self, tid: i32, front: bool) {
        let suspended = match self.kt.tcbs.get_mut(&tid) {
            Some(t) => {
                if t.suspend_count > 0 {
                    t.status = Status::Suspend;
                    true
                } else {
                    t.status = Status::Ready;
                    let p = t.prio;
                    self.kt.ready.push(p, tid, front);
                    false
                }
            }
            None => true,
        };
        if !suspended {
            self.kt.need_resched = true;
        }
    }

    /// `makeReady` of the reference: wakes up `tid` with `ret` as the return value
    /// of the blocking syscall.
    fn kt_make_ready(&mut self, tid: i32, ret: u32) {
        let wait = match self.kt.tcbs.get(&tid) {
            Some(t) => t.wait,
            None => return,
        };
        match wait {
            Wait::Sema(id) => {
                if let Some(q) = self.kt.sema_waiters.get_mut(&id) {
                    q.retain(|&t| t != tid);
                }
            }
            Wait::EventFlag { id, .. } => {
                if let Some(o) = self.kt.evf.get_mut(&id) {
                    o.waiters.retain(|w| w.tid != tid);
                }
            }
            _ => {}
        }
        if let Some(t) = self.kt.tcbs.get_mut(&tid) {
            t.wait = Wait::Nothing;
            t.wake_ret = ret;
        }
        self.kt_enqueue(tid, false);
        if self.kt.trace {
            self.kt_log(format!("WAKE tid={tid} ret=0x{ret:08x}"));
        }
    }

    /// Removes a thread (finished or killed): it becomes Dormant. The host thread
    /// is kept waiting forever (accepted leak).
    fn kt_remove(&mut self, tid: i32, delete: bool) {
        self.kt_detach(tid);
        if delete && tid != MAIN_ID {
            self.kt.tcbs.remove(&tid);
        } else if let Some(t) = self.kt.tcbs.get_mut(&tid) {
            t.status = Status::Dormant;
            t.wakeup_count = 0;
            t.suspend_count = 0;
            t.wake_ret = 0;
            t.regs = None;
            if tid != MAIN_ID {
                t.host_token = 0;
            }
        }
        if self.kt.trace {
            self.kt_log(format!("EXIT tid={tid} delete={delete}"));
        }
    }

    fn kt_set_running(&mut self, tid: i32) {
        if let Some(t) = self.kt.tcbs.get_mut(&tid) {
            t.status = Status::Running;
        }
        self.kt.cur = tid;
    }

    fn kt_shutdown_dump(&mut self) {
        if !self.kt.trace || self.kt.shutdown_done {
            return;
        }
        self.kt.shutdown_done = true;
        let mut ids: Vec<i32> = self.kt.tcbs.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let line = {
                let t = &self.kt.tcbs[&id];
                format!(
                    "KT END tid={id} status={:?} prio={} wait={:?} wakeups={} suspend={}",
                    t.status, t.prio, t.wait, t.wakeup_count, t.suspend_count
                )
            };
            eprintln!("KT vbl={} {}", self.vblank_frames, line);
        }
        eprintln!(
            "KT STATS switches={} idle_frames={} vbl={} threads={}",
            self.kt.switches,
            self.kt.idle_frames,
            self.vblank_frames,
            self.kt.tcbs.len()
        );
    }

    /// One idle frame: the current thread is blocked, no thread
    /// ready. We run the simulated hardware (VBlank, alarms, CD).
    fn kt_idle_frame(&mut self) {
        self.kt.idle_frames += 1;
        if self.kt.trace && self.kt.idle_frames % 1024 == 1 {
            let msg = format!("IDLE frames={} cur={} steps={}", self.kt.idle_frames, self.kt.cur, self.steps_left);
            self.kt_log(msg);
        }
        self.fire_vblank();
        let period = self.vblank_period.max(1);
        self.steps_left = self.steps_left.saturating_sub(period);
    }

    /// Chooses the next ready thread and passes it the baton. If `back`, the
    /// current thread (already put in its waiting state or in the queue) waits for
    /// its return and the function returns `true`. Returns `false` if the
    /// current thread has been abandoned (the caller must then park its host).
    fn kt_reschedule(&mut self, back: bool) -> bool {
        let c = self as *mut Ctx;
        loop {
            let me = self.kt.cur;
            if self.steps_left == 0 {
                // Clean stop: the main thread resumes and goes back up to main.rs.
                self.kt_shutdown_dump();
                self.kt_detach(MAIN_ID);
                if me == MAIN_ID {
                    self.kt_set_running(MAIN_ID);
                    return true;
                }
                self.kt_detach(me);
                // SAFETY: the current thread holds the baton. It never takes
                // the hand back: it parks itself, the main thread goes back up to main.rs.
                unsafe { kt_switch(c, me, MAIN_ID, false) };
                park_forever();
            }
            if let Some(next) = self.kt.ready.pop_best() {
                if next == me {
                    self.kt_set_running(me);
                    return true;
                }
                if self.kt.trace && self.kt.trace_left > 0 {
                    let msg = format!("PICK {next} from {me}");
                    self.kt_log(msg);
                }
                // SAFETY: the current thread holds the baton.
                unsafe { kt_switch(c, me, next, back) };
                return back;
            }
            self.kt_idle_frame();
        }
    }

    /// Blocks the current thread (`wait` already set by the caller or here) and
    /// returns the value set by the wake-up.
    pub fn kt_block(&mut self, wait: Wait) -> u32 {
        let me = self.kt.cur;
        if let Some(t) = self.kt.tcbs.get_mut(&me) {
            t.wait = wait;
            t.status = if t.suspend_count > 0 { Status::WaitSuspend } else { Status::Wait };
        }
        if self.kt.trace {
            self.kt_log(format!("BLOCK tid={me} wait={wait:?}"));
        }
        self.kt_reschedule(true);
        self.kt.tcbs.get(&me).map(|t| t.wake_ret).unwrap_or(0)
    }

    /// Yields the processor: the current one goes to the head (preemption) or to the tail
    /// (rotation) of its queue.
    pub fn kt_yield(&mut self, front: bool) {
        let me = self.kt.cur;
        let prio = match self.kt.tcbs.get_mut(&me) {
            Some(t) => {
                t.status = Status::Ready;
                t.prio
            }
            None => return,
        };
        self.kt.ready.push(prio, me, front);
        self.kt_reschedule(true);
    }

    /// Preemption point: outside an interrupt, if a higher-priority thread
    /// is ready (or the timeslice expired), the current one yields.
    pub fn kt_check_resched(&mut self) {
        if !self.kt.on || (!self.kt.need_resched && !self.kt.slice_expired) {
            return;
        }
        if self.irq_depth != 0 {
            return;
        }
        let me = self.kt.cur;
        let (running, prio) = match self.kt.tcbs.get(&me) {
            Some(t) => (t.status == Status::Running, t.prio),
            None => return,
        };
        if !running {
            return;
        }
        let best = self.kt.ready.best_prio();
        let slice = self.kt.slice_expired;
        self.kt.need_resched = false;
        self.kt.slice_expired = false;
        match best {
            Some(b) if b < prio => self.kt_yield(true),
            Some(b) if slice && b == prio => self.kt_yield(false),
            _ => {}
        }
    }

    /// End of the current thread (ExitThread / ExitDeleteThread / return from the entry).
    /// The main thread does not quit the process: it stays waiting
    /// until the clean stop. An EE thread never returns.
    pub fn kt_exit_current(&mut self, delete: bool) -> u32 {
        if self.irq_depth != 0 {
            return e(KE_ERROR);
        }
        let me = self.kt.cur;
        if me == MAIN_ID {
            self.kt_remove(me, false);
            self.kt_reschedule(true);
            return 0;
        }
        self.kt_remove(me, delete);
        self.kt_reschedule(false);
        park_forever()
    }

    // --- Syscall dispatch in mode 3 -----------------------------------------

    /// Returns `Some(value)` if the syscall is handled by the scheduler,
    /// `None` otherwise (the old table takes over).
    pub fn kt_syscall(&mut self, n: u32) -> Option<u32> {
        self.kt_ensure();
        let isafe = n & 0x8000_0000 != 0;
        let r = match n {
            0x04 | 0x23 => return Some(self.kt_exit_current(false)),
            0x24 => return Some(self.kt_exit_current(true)),
            0x20 => self.kt_create_thread(),
            0x21 => self.kt_delete_thread(),
            0x22 => self.kt_start_thread(),
            0x25 | 0xFFFF_FFDA => self.kt_terminate_thread(),
            0x29 | 0xFFFF_FFD6 => self.kt_change_prio(),
            0x2B | 0xFFFF_FFD4 => self.kt_rotate(isafe),
            0x2D | 0xFFFF_FFD2 => self.kt_release_wait(),
            0x2F | 0xFFFF_FFD1 => self.kt.cur as u32,
            0x30 | 0xFFFF_FFCF => self.kt_refer_thread(),
            0x32 => self.kt_sleep(),
            0x33 | 0xFFFF_FFCC => self.kt_wakeup(),
            0x35 | 0xFFFF_FFCA => self.kt_cancel_wakeup(),
            0x37 | 0xFFFF_FFC8 => self.kt_suspend(),
            0x39 | 0xFFFF_FFC6 => self.kt_resume(),
            0x40 => self.create_sema(),
            0x41 | 0xFFFF_FFB7 => self.kt_delete_sema(),
            0x42 | 0xFFFF_FFBD => self.kt_signal_sema(),
            0x44 => self.kt_wait_sema(),
            0x45 | 0xFFFF_FFBA => self.kt_poll_sema(),
            0x47 | 0xFFFF_FFB8 => self.kt_refer_sema(),
            0x50 => self.kt_create_evf(),
            0x51 => self.kt_delete_evf(),
            0x52 | 0xFFFF_FFAD => self.kt_set_evf(),
            0x54 | 0xFFFF_FFAB => self.kt_clear_evf(),
            0x56 => self.kt_wait_evf(),
            0x57 | 0xFFFF_FFA8 => self.kt_poll_evf(),
            0x59 | 0xFFFF_FFA6 => self.kt_refer_evf(),
            _ => return None,
        };
        if !isafe {
            self.kt_check_resched();
        }
        Some(r)
    }

    fn kt_create_thread(&mut self) -> u32 {
        let addr = self.u32(4);
        if addr == 0 {
            return e(KE_ERROR);
        }
        // ee_thread_t : status +0, func +4, stack +8, stack_size +12,
        // gp_reg +16, initial_priority +20, current_priority +24, attr +28, option +32.
        let entry = self.rw(addr.wrapping_add(4));
        let stack = self.rw(addr.wrapping_add(8));
        let stack_size = self.rw(addr.wrapping_add(12)) as i32;
        let gp = self.rw(addr.wrapping_add(16));
        let prio = self.rw(addr.wrapping_add(20)) as i32;
        let attr = self.rw(addr.wrapping_add(28));
        let option = self.rw(addr.wrapping_add(32));
        if stack_size < 0 {
            return e(KE_ERROR);
        }
        if prio < 1 || prio >= PRIO_COUNT as i32 {
            return e(KE_ILLEGAL_PRIORITY);
        }
        let tid = self.kt.next_tid;
        self.kt.next_tid += 1;
        let mut t = Tcb::new(tid, prio);
        t.entry = entry;
        t.gp = gp;
        t.stack = stack;
        t.stack_size = stack_size;
        t.attr = attr;
        t.option = option;
        self.kt.tcbs.insert(tid, t);
        if self.kt.trace {
            self.kt_log(format!("CREATE tid={tid} entry=0x{entry:08x} prio={prio} stack=0x{stack:08x}/{stack_size}"));
        }
        tid as u32
    }

    fn kt_delete_thread(&mut self) -> u32 {
        let id = self.i32(4);
        if id <= MAIN_ID {
            return e(KE_ILLEGAL_THID);
        }
        match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) if t.status != Status::Dormant => return e(KE_NOT_DORMANT),
            _ => {}
        }
        self.kt.tcbs.remove(&id);
        0
    }

    fn kt_start_thread(&mut self) -> u32 {
        let tid = self.i32(4);
        let arg = self.u32(5);
        let caller_gp = self.u32(28);
        let caller_sp = self.u32(29);
        {
            let Some(t) = self.kt.tcbs.get_mut(&tid) else { return e(KE_UNKNOWN_THID) };
            if t.status != Status::Dormant {
                return e(KE_NOT_DORMANT);
            }
            t.arg = arg;
            t.start_gp = if t.gp != 0 { t.gp } else { caller_gp };
            // Reference: top of stack = (stack + stack_size) aligned on 16, otherwise sp of the caller.
            t.start_sp = if t.stack != 0 {
                t.stack.wrapping_add(t.stack_size as u32) & !0xF
            } else {
                caller_sp
            };
            t.wakeup_count = 0;
            t.suspend_count = 0;
            t.wait = Wait::Nothing;
            t.wake_ret = 0;
            t.regs = None;
            t.host_token = 0;
        }
        if self.kt.trace {
            let entry = self.kt.tcbs.get(&tid).map(|t| t.entry).unwrap_or(0);
            self.kt_log(format!("START tid={tid} entry=0x{entry:08x} arg=0x{arg:08x}"));
        }
        self.kt_enqueue(tid, false);
        e(KE_OK)
    }

    fn kt_terminate_thread(&mut self) -> u32 {
        let id = self.i32(4);
        if id == 0 || id == self.kt.cur {
            return e(KE_ILLEGAL_THID);
        }
        match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) if t.status == Status::Dormant => return e(KE_DORMANT),
            _ => {}
        }
        self.kt_remove(id, false);
        0
    }

    fn kt_change_prio(&mut self) -> u32 {
        let mut id = self.i32(4);
        let prio = self.i32(5);
        if prio < 1 || prio >= PRIO_COUNT as i32 {
            return e(KE_ILLEGAL_PRIORITY);
        }
        if id == 0 {
            id = self.kt.cur;
        }
        let (status, old) = match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) => (t.status, t.prio),
        };
        if status == Status::Ready {
            self.kt.ready.remove(old, id);
        }
        if let Some(t) = self.kt.tcbs.get_mut(&id) {
            t.prio = prio;
        }
        if status == Status::Ready {
            self.kt.ready.push(prio, id, false);
        }
        self.kt.need_resched = true;
        0
    }

    fn kt_rotate(&mut self, isafe: bool) -> u32 {
        let mut prio = self.i32(4);
        let me = self.kt.cur;
        let my_prio = self.kt.tcbs.get(&me).map(|t| t.prio).unwrap_or(MAIN_PRIO);
        if prio == 0 {
            prio = my_prio;
        }
        if prio < 0 || prio >= PRIO_COUNT as i32 {
            return e(KE_ILLEGAL_PRIORITY);
        }
        if my_prio == prio && !isafe && self.irq_depth == 0 {
            self.kt_yield(false);
        } else {
            self.kt.ready.rotate(prio);
        }
        0
    }

    fn kt_release_wait(&mut self) -> u32 {
        let id = self.i32(4);
        if id == 0 {
            return e(KE_ILLEGAL_THID);
        }
        match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) if t.status != Status::Wait && t.status != Status::WaitSuspend => return e(KE_NOT_WAIT),
            _ => {}
        }
        self.kt_make_ready(id, e(KE_RELEASE_WAIT));
        0
    }

    fn kt_refer_thread(&mut self) -> u32 {
        let mut id = self.i32(4);
        if id == 0 {
            id = self.kt.cur;
        }
        let out = self.u32(5);
        let vals = {
            let Some(t) = self.kt.tcbs.get(&id) else { return e(KE_UNKNOWN_THID) };
            let raw = match t.status {
                Status::Running => 0x01,
                Status::Ready => 0x02,
                Status::Wait => 0x04,
                Status::WaitSuspend => 0x0c,
                Status::Suspend => 0x08,
                Status::Dormant => 0x10,
            };
            let (wt, wid) = match t.wait {
                Wait::Sleep => (1, 0),
                Wait::Sema(s) => (2, s as u32),
                Wait::EventFlag { id, .. } => (3, id as u32),
                Wait::Nothing => (0, 0),
            };
            [
                raw,
                t.entry,
                t.stack,
                t.stack_size as u32,
                t.gp,
                t.init_prio as u32,
                t.prio as u32,
                t.attr,
                t.option,
                wt,
                wid,
                t.wakeup_count,
            ]
        };
        if out == 0 {
            return e(KE_ERROR);
        }
        for (i, v) in vals.iter().enumerate() {
            self.ww(out.wrapping_add(4 * i as u32), *v);
        }
        0
    }

    fn kt_sleep(&mut self) -> u32 {
        if self.irq_depth != 0 {
            return e(KE_ERROR);
        }
        let me = self.kt.cur;
        if let Some(t) = self.kt.tcbs.get_mut(&me) {
            if t.wakeup_count > 0 {
                t.wakeup_count -= 1;
                return 0;
            }
        }
        self.kt_block(Wait::Sleep)
    }

    fn kt_wakeup(&mut self) -> u32 {
        let id = self.i32(4);
        if id == 0 || id == self.kt.cur {
            return e(KE_ILLEGAL_THID);
        }
        let (status, wait) = match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) => (t.status, t.wait),
        };
        if status == Status::Dormant {
            return e(KE_DORMANT);
        }
        if (status == Status::Wait || status == Status::WaitSuspend) && wait == Wait::Sleep {
            self.kt_make_ready(id, 0);
        } else if let Some(t) = self.kt.tcbs.get_mut(&id) {
            t.wakeup_count += 1;
        }
        0
    }

    fn kt_cancel_wakeup(&mut self) -> u32 {
        let mut id = self.i32(4);
        if id == 0 {
            id = self.kt.cur;
        }
        match self.kt.tcbs.get_mut(&id) {
            None => e(KE_UNKNOWN_THID),
            Some(t) => {
                let old = t.wakeup_count;
                t.wakeup_count = 0;
                old
            }
        }
    }

    fn kt_suspend(&mut self) -> u32 {
        let mut id = self.i32(4);
        if id == 0 {
            id = self.kt.cur;
        }
        let (status, prio) = match self.kt.tcbs.get(&id) {
            None => return e(KE_UNKNOWN_THID),
            Some(t) => (t.status, t.prio),
        };
        if status == Status::Dormant {
            return e(KE_DORMANT);
        }
        if status == Status::Running && self.irq_depth != 0 {
            return e(KE_ERROR);
        }
        if let Some(t) = self.kt.tcbs.get_mut(&id) {
            t.suspend_count += 1;
        }
        match status {
            Status::Running => {
                // Self-suspension: the thread waits to be resumed.
                if let Some(t) = self.kt.tcbs.get_mut(&id) {
                    t.status = Status::Suspend;
                }
                self.kt_reschedule(true);
            }
            Status::Ready => {
                self.kt.ready.remove(prio, id);
                if let Some(t) = self.kt.tcbs.get_mut(&id) {
                    t.status = Status::Suspend;
                }
            }
            Status::Wait => {
                if let Some(t) = self.kt.tcbs.get_mut(&id) {
                    t.status = Status::WaitSuspend;
                }
            }
            _ => {}
        }
        0
    }

    fn kt_resume(&mut self) -> u32 {
        let id = self.i32(4);
        if id == 0 {
            return e(KE_ILLEGAL_THID);
        }
        let status = {
            let Some(t) = self.kt.tcbs.get_mut(&id) else { return e(KE_UNKNOWN_THID) };
            if t.suspend_count == 0 {
                return e(KE_NOT_SUSPEND);
            }
            t.suspend_count -= 1;
            if t.suspend_count != 0 {
                return 0;
            }
            t.status
        };
        match status {
            Status::WaitSuspend => {
                if let Some(t) = self.kt.tcbs.get_mut(&id) {
                    t.status = Status::Wait;
                }
            }
            Status::Suspend => self.kt_enqueue(id, false),
            _ => {}
        }
        0
    }

    // --- Semaphores ----------------------------------------------------------

    fn kt_delete_sema(&mut self) -> u32 {
        let id = self.i32(4);
        if !self.semas.contains_key(&id) {
            return e(KE_UNKNOWN_SEMID);
        }
        if let Some(q) = self.kt.sema_waiters.remove(&id) {
            for tid in q {
                self.kt_make_ready(tid, e(KE_WAIT_DELETE));
            }
        }
        self.delete_sema();
        id as u32
    }

    fn kt_signal_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let outcome = {
            let Some(s) = self.semas.get_mut(&id) else { return e(KE_UNKNOWN_SEMID) };
            let q = self.kt.sema_waiters.entry(id).or_default();
            sema_signal(&mut s.2, s.1, q)
        };
        match outcome {
            SemaSignal::Woke(tid) => {
                self.kt_make_ready(tid, id as u32);
                id as u32
            }
            SemaSignal::Incremented => id as u32,
            SemaSignal::Overflow => e(KE_SEMA_OVF),
        }
    }

    fn kt_wait_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let took = match self.semas.get_mut(&id) {
            None => return e(KE_UNKNOWN_SEMID),
            Some(s) => sema_take(&mut s.2),
        };
        if took {
            return id as u32;
        }
        if self.irq_depth != 0 {
            return e(KE_ERROR);
        }
        let me = self.kt.cur;
        self.kt.sema_waiters.entry(id).or_default().push_back(me);
        self.kt_block(Wait::Sema(id))
    }

    fn kt_poll_sema(&mut self) -> u32 {
        let id = self.i32(4);
        match self.semas.get_mut(&id) {
            None => e(KE_UNKNOWN_SEMID),
            Some(s) => {
                if sema_take(&mut s.2) {
                    id as u32
                } else {
                    e(KE_SEMA_ZERO)
                }
            }
        }
    }

    fn kt_refer_sema(&mut self) -> u32 {
        let id = self.i32(4);
        let out = self.u32(5);
        let Some((init, max, count)) = self.semas.get(&id).copied() else { return e(KE_UNKNOWN_SEMID) };
        if out == 0 {
            return e(KE_ERROR);
        }
        let waiters = self.kt.sema_waiters.get(&id).map(|q| q.len() as u32).unwrap_or(0);
        // ee_sema_t : count, max_count, init_count, wait_threads, attr, option.
        let vals = [count, max, init, waiters, 0, 0];
        for (i, v) in vals.iter().enumerate() {
            self.ww(out.wrapping_add(4 * i as u32), *v);
        }
        0
    }

    // --- Event flags -----------------------------------------------------------

    fn kt_create_evf(&mut self) -> u32 {
        let addr = self.u32(4);
        if addr == 0 {
            return e(KE_ERROR);
        }
        // EeEventFlagParam : attr +0, option +4, bits +8.
        let attr = self.rw(addr);
        let option = self.rw(addr.wrapping_add(4));
        let init = self.rw(addr.wrapping_add(8));
        let id = self.kt.next_evf;
        self.kt.next_evf += 1;
        self.kt.evf.insert(id, EvfObj { bits: init, attr, option, init, waiters: VecDeque::new() });
        id as u32
    }

    fn kt_delete_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let Some(o) = self.kt.evf.remove(&id) else { return e(KE_UNKNOWN_EVFID) };
        for w in o.waiters {
            self.kt_make_ready(w.tid, e(KE_WAIT_DELETE));
        }
        0
    }

    fn kt_set_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let bits = self.u32(5);
        let woken = match self.kt.evf.get_mut(&id) {
            None => return e(KE_UNKNOWN_EVFID),
            Some(o) => {
                o.bits |= bits;
                evf_release(&mut o.bits, &mut o.waiters)
            }
        };
        for (w, observed) in woken {
            if w.res != 0 {
                self.ww(w.res, observed);
            }
            self.kt_make_ready(w.tid, 0);
        }
        0
    }

    fn kt_clear_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let mask = self.u32(5);
        match self.kt.evf.get_mut(&id) {
            None => e(KE_UNKNOWN_EVFID),
            Some(o) => {
                o.bits &= mask;
                0
            }
        }
    }

    fn kt_wait_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let bits = self.u32(5);
        let mode = self.u32(6);
        let res = self.u32(7);
        let immediate = match self.kt.evf.get_mut(&id) {
            None => return e(KE_UNKNOWN_EVFID),
            Some(o) => {
                if evf_cond(o.bits, bits, mode) {
                    let observed = o.bits;
                    evf_consume(&mut o.bits, bits, mode);
                    Some(observed)
                } else {
                    None
                }
            }
        };
        if let Some(observed) = immediate {
            if res != 0 {
                self.ww(res, observed);
            }
            return 0;
        }
        if self.irq_depth != 0 {
            return e(KE_ERROR);
        }
        let me = self.kt.cur;
        if let Some(o) = self.kt.evf.get_mut(&id) {
            o.waiters.push_back(EvWaiter { tid: me, bits, mode, res });
        }
        self.kt_block(Wait::EventFlag { id, bits, mode, res })
    }

    fn kt_poll_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let bits = self.u32(5);
        let mode = self.u32(6);
        let res = self.u32(7);
        let observed = match self.kt.evf.get_mut(&id) {
            None => return e(KE_UNKNOWN_EVFID),
            Some(o) => {
                if evf_cond(o.bits, bits, mode) {
                    let observed = o.bits;
                    evf_consume(&mut o.bits, bits, mode);
                    observed
                } else {
                    return e(KE_EVF_COND);
                }
            }
        };
        if res != 0 {
            self.ww(res, observed);
        }
        0
    }

    fn kt_refer_evf(&mut self) -> u32 {
        let id = self.i32(4);
        let out = self.u32(5);
        let vals = match self.kt.evf.get(&id) {
            None => return e(KE_UNKNOWN_EVFID),
            Some(o) => [o.attr, o.option, o.init, o.bits, o.waiters.len() as u32, 0, 0],
        };
        if out == 0 {
            return e(KE_ERROR);
        }
        for (i, v) in vals.iter().enumerate() {
            self.ww(out.wrapping_add(4 * i as u32), *v);
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kt_ready_queue_priority_and_fifo() {
        let mut q = ReadyQueues::new();
        q.push(5, 10, false);
        q.push(5, 11, false);
        q.push(3, 12, false);
        assert_eq!(q.best_prio(), Some(3));
        assert_eq!(q.pop_best(), Some(12));
        assert_eq!(q.pop_best(), Some(10));
        q.push(5, 13, true);
        assert_eq!(q.pop_best(), Some(13));
        assert_eq!(q.pop_best(), Some(11));
        assert_eq!(q.pop_best(), None);
        assert!(q.is_empty());
    }

    #[test]
    fn kt_ready_queue_remove_and_rotate() {
        let mut q = ReadyQueues::new();
        q.push(7, 1, false);
        q.push(7, 2, false);
        q.push(7, 3, false);
        q.rotate(7);
        assert_eq!(q.pop_best(), Some(2));
        assert!(q.remove(7, 3));
        assert!(!q.remove(7, 3));
        assert_eq!(q.pop_best(), Some(1));
        assert!(q.is_empty());
    }

    #[test]
    fn kt_sema_signal_wakes_then_counts_then_overflows() {
        let mut count = 0u32;
        let mut w = VecDeque::from(vec![9]);
        assert_eq!(sema_signal(&mut count, 1, &mut w), SemaSignal::Woke(9));
        assert_eq!(count, 0);
        assert_eq!(sema_signal(&mut count, 1, &mut w), SemaSignal::Incremented);
        assert_eq!(count, 1);
        assert_eq!(sema_signal(&mut count, 1, &mut w), SemaSignal::Overflow);
        assert_eq!(count, 1);
    }

    #[test]
    fn kt_sema_take_decrements_only_when_positive() {
        let mut c = 1u32;
        assert!(sema_take(&mut c));
        assert_eq!(c, 0);
        assert!(!sema_take(&mut c));
    }

    #[test]
    fn kt_evf_condition_and_or() {
        assert!(evf_cond(0b101, 0b100, 0));
        assert!(!evf_cond(0b001, 0b101, 0));
        assert!(evf_cond(0b001, 0b101, WEF_OR));
        assert!(!evf_cond(0, 0b1, WEF_OR));
    }

    #[test]
    fn kt_evf_consume_modes() {
        let mut b = 0b111u32;
        evf_consume(&mut b, 0b010, WEF_CLEAR);
        assert_eq!(b, 0b101);
        evf_consume(&mut b, 0b001, 0);
        assert_eq!(b, 0b101);
        evf_consume(&mut b, 0, WEF_CLEAR_ALL);
        assert_eq!(b, 0);
    }

    #[test]
    fn kt_evf_release_fifo_with_side_effects() {
        let mut bits = 0b0001u32;
        let mut w = VecDeque::from(vec![
            EvWaiter { tid: 2, bits: 0b0010, mode: WEF_OR | WEF_CLEAR, res: 0x100 },
            EvWaiter { tid: 3, bits: 0b0001, mode: WEF_CLEAR, res: 0x104 },
            EvWaiter { tid: 4, bits: 0b1000, mode: 0, res: 0 },
        ]);
        let woken = evf_release(&mut bits, &mut w);
        assert_eq!(woken.len(), 1);
        assert_eq!(woken[0].0.tid, 3);
        assert_eq!(woken[0].1, 0b0001);
        assert_eq!(bits, 0);
        assert_eq!(w.len(), 2);
        bits |= 0b1000;
        let woken = evf_release(&mut bits, &mut w);
        assert_eq!(woken.len(), 1);
        assert_eq!(woken[0].0.tid, 4);
        assert_eq!(woken[0].1, 0b1000);
        assert_eq!(bits, 0b1000);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].tid, 2);
    }

    #[test]
    fn kt_ctx_sema_signal_and_poll_via_syscalls() {
        let mut c = Ctx::new();
        c.semas.insert(7, (0, 2, 0));
        c.set32(4, 7);
        assert_eq!(c.kt_syscall(0x42), Some(7));
        assert_eq!(c.kt_syscall(0x42), Some(7));
        assert_eq!(c.kt_syscall(0x42), Some(e(KE_SEMA_OVF)));
        assert_eq!(c.kt_syscall(0x45), Some(7));
        assert_eq!(c.kt_syscall(0x45), Some(7));
        assert_eq!(c.kt_syscall(0x45), Some(e(KE_SEMA_ZERO)));
        c.set32(4, 99);
        assert_eq!(c.kt_syscall(0x42), Some(e(KE_UNKNOWN_SEMID)));
        assert_eq!(c.kt_syscall(0x1234_5678), None);
    }

    #[test]
    fn kt_ctx_evf_poll_set_clear() {
        let mut c = Ctx::new();
        c.ww(0x1000, 0);
        c.ww(0x1004, 0);
        c.ww(0x1008, 0b101);
        c.set32(4, 0x1000);
        let id = c.kt_syscall(0x50).unwrap() as i32;
        assert!(id >= 1);
        // AND 0b100 : satisfait (bits = 0b101), observe 0b101 en res.
        c.set32(4, id as u32);
        c.set32(5, 0b100);
        c.set32(6, 0);
        c.set32(7, 0x2000);
        assert_eq!(c.kt_syscall(0x57), Some(0));
        assert_eq!(c.rw(0x2000), 0b101);
        // Same request with WEF_CLEAR: bits = 0b001.
        c.set32(6, WEF_CLEAR);
        assert_eq!(c.kt_syscall(0x57), Some(0));
        assert_eq!(c.kt.evf[&id].bits, 0b001);
        // AND 0b100 ne satisfait plus.
        assert_eq!(c.kt_syscall(0x57), Some(e(KE_EVF_COND)));
        // OR 0b001 satisfait.
        c.set32(5, 0b001);
        c.set32(6, WEF_OR);
        assert_eq!(c.kt_syscall(0x57), Some(0));
        // SetEventFlag 0b1000 then ClearEventFlag mask 0b0001.
        c.set32(4, id as u32);
        c.set32(5, 0b1000);
        assert_eq!(c.kt_syscall(0x52), Some(0));
        assert_eq!(c.kt.evf[&id].bits, 0b1001);
        c.set32(5, 0b0001);
        assert_eq!(c.kt_syscall(0x54), Some(0));
        assert_eq!(c.kt.evf[&id].bits, 0b0001);
        c.set32(4, 0x7777);
        assert_eq!(c.kt_syscall(0x52), Some(e(KE_UNKNOWN_EVFID)));
    }

    #[test]
    fn kt_ctx_thread_ids_and_priority_checks() {
        let mut c = Ctx::new();
        // ee_thread_t a 0x1000 : func 0x00100000, stack 0, stack_size 0x1000, gp 0, prio 0x40.
        c.ww(0x1000, 0);
        c.ww(0x1004, 0x0010_0000);
        c.ww(0x1008, 0);
        c.ww(0x100c, 0x1000);
        c.ww(0x1010, 0);
        c.ww(0x1014, 0x40);
        c.set32(4, 0x1000);
        assert_eq!(c.kt_syscall(0x20), Some(FIRST_TID as u32));
        // Invalid priority.
        c.ww(0x1014, 0);
        c.set32(4, 0x1000);
        assert_eq!(c.kt_syscall(0x20), Some(e(KE_ILLEGAL_PRIORITY)));
        // GetThreadId returns the current thread (main = 1).
        assert_eq!(c.kt_syscall(0x2F), Some(MAIN_ID as u32));
        // Start an unknown thread / the main thread.
        c.set32(4, 99);
        assert_eq!(c.kt_syscall(0x22), Some(e(KE_UNKNOWN_THID)));
        c.set32(4, MAIN_ID as u32);
        assert_eq!(c.kt_syscall(0x22), Some(e(KE_NOT_DORMANT)));
    }
}
