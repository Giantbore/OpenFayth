//! Integration of the emulated IOP into the EE runtime (behind `FFX_IOP_LLE=1`).
//!
//! - when IOPSOUND.IRX is loaded (RPC loadfile 0x80000006, fno 0/4) the real
//!   IRX is read from the ISO (`FFX_ISO`) and loaded into the emulated IOP;
//! - the RPC calls whose SID is served by a loaded IRX (client -> SID table
//!   built from the BIND packets) go to the real server;
//! - at each VBlank the IOP advances by `IOP_CYCLES_PER_VBL` cycles (default
//!   36 864 000 / 50 = 737 280) and the SPU2 supplies 960 frames to audio.rs;
//! - the CD reads (sceCdRead of IOPSOUND) are served from the ISO by LSN.
//!
//! Variables: FFX_IOP_LLE=1, FFX_IOP_TRACE=1 (imports + RPC), FFX_SPU_TRACE=1,
//! FFX_SPU_LAX=1 (direct sum of the two cores), FFX_IOP_CYCLES=<n>.

use std::cell::RefCell;
use std::collections::HashMap;
use ffx_assets::disc_image::DiscValue;
use std::io::{Read, Seek, SeekFrom};
use std::rc::Rc;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::LazyLock;

use super::emulator::IopEmulator;
use super::{GuestBuffer, IopHost, LogLevel, RpcRequest};
use crate::iso9660::Iso;
use crate::Ctx;

pub fn enabled() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var("FFX_IOP_LLE").map(|v| v == "1").unwrap_or(false));
    *ON
}

fn cycles_per_vbl() -> u64 {
    static N: LazyLock<u64> = LazyLock::new(|| {
        std::env::var("FFX_IOP_CYCLES").ok().and_then(|v| v.parse().ok()).unwrap_or(36_864_000 / 50)
    });
    *N
}

/// IOP cycles executed before each RPC call to the emulated IOP
/// (FFX_IOP_RPC_GAP, default 1 ms = 36 864 cycles; 0 = disabled).
fn rpc_gap_cycles() -> u64 {
    use std::sync::OnceLock;
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| std::env::var("FFX_IOP_RPC_GAP").ok().and_then(|v| v.parse().ok()).unwrap_or(super::K_IOP_CLOCK_HZ / 1000))
}

fn stats_every() -> u64 {
    use std::sync::OnceLock;
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| std::env::var("FFX_IOP_STATS").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}

fn trace() -> bool {
    static T: LazyLock<bool> = LazyLock::new(|| std::env::var_os("FFX_IOP_TRACE").is_some());
    *T
}

pub struct IopLle {
    pub emu: IopEmulator,
    /// EE RPC client (address) -> SID, filled by the BINDs.
    pub binds: HashMap<u32, u32>,
    iso: Option<Iso>,
    pub vbl: u64,
    pub sound_loaded: bool,
    /// IOPSOUND auto-loaded after a p2s resume: the IRX runs without the restored IOP
    /// state, so the voice/stream statuses are wrong. We switch to the
    /// HLE model (sound.rs) for 0x69bf20 so as not to freeze the scripts.
    pub resumed_iop: bool,
    /// SID whose registration we have already waited for in vain (HLE servers): we
    /// wait only once per SID.
    bind_given_up: std::collections::HashSet<u32>,
    /// Deferred 0x1001 call (see `DEFERRED_SID`).
    deferred: Option<DeferredCall>,
    /// Bytes copied EE -> IOP by the SIF DMA of data.
    pub stat_sif_dma_bytes: u64,
    /// Cycle counter targeted at the end of the current VBlank (0: not yet synchronized).
    deadline: u64,
    /// Native reader; the emulated IOP then no longer runs.
    pub native: Option<Box<ffx_sound::Driver>>,
    /// State of the native reader read from a snapshot, taken over at first use.
    pub native_state: Option<Vec<u8>>,
    /// Sound memories of a PCSX2 state (`iopMemory.bin` then `SPU2.bin`), taken over at first use.
    pub pcsx2_state: Option<Vec<u8>>,
    native_failure: bool,
}

/// Result of `lle_rpc`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LleOutcome {
    /// Not for the emulated IOP: the HLE answers.
    NotHandled,
    /// Served: the reply is already in recvbuf, end packet to send now.
    Handled,
    /// Deferred: do not send the end packet now; it will be delivered
    /// by `sif_end_ready` once the call has been executed.
    Deferred,
}

/// IOPSOUND synchronization server (0x1001, fno 0): `while (counter !=
/// target) DelayThread(1000)`. The EE calls it in NOWAIT mode BEFORE sending
/// (on 0x1000) the commands that advance the counter. On the hardware, the
/// server thread 0x1001 sleeps while thread 0x1000 receives these commands.
/// Our RPCs being synchronous, the call is deferred until the next call
/// to IOPSOUND (or, as a last resort, DEFERRED_MAX_VBL VBlanks later), then executed; its end packet then
/// follows that of the current call.
const DEFERRED_SID: u32 = 0x1001;

struct DeferredCall {
    req: RpcRequest,
    send_bytes: Vec<u8>,
    vbl_waited: u32,
}

/// VBlanks after which a deferred call is executed even without a next call.
const DEFERRED_MAX_VBL: u32 = 30;
/// IOPSOUND: counter of the completed command batches, and the instruction of the 0x1001 server that reads it (version check).
const COUNTER_BATCHES: u32 = 0x28718;
const READ_COUNTER: (u32, u32) = (0x1fff0, 0x8c42_8718);
/// VBlanks after which a batch never completed is deemed finished: a sound may be missing, but the game continues.
const BATCH_LOST_VBL: u32 = 500;

impl DeferredCall {
    /// Expected batch number; `None` if the call waits for nothing or if the module is not the known one.
    fn batch_value(&self, emu: &mut IopEmulator) -> Option<u32> {
        let word_value = |i: usize| self.send_bytes.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
        let known = emu.mem.read32(READ_COUNTER.0) == READ_COUNTER.1;
        (known && word_value(0)? != 0).then(|| word_value(4)).flatten()
    }

    /// Would the server answer right away? Otherwise its wait would run the IOP for up to two seconds (sound ahead
    /// of the game), then be cut with an arbitrary value: the game then waited for its music forever.
    fn ready(&self, emu: &mut IopEmulator) -> bool {
        self.batch_value(emu).is_none_or(|n| emu.mem.read32(COUNTER_BATCHES) == n)
    }
}

/// `Ctx` derives `Clone`: the emulated IOP (threads, memory, loaded modules) is not
/// duplicable; a copy restarts from a new, unloaded IOP.
/// Cycles to run at this VBlank so that the IOP, hence the sound, advances exactly at the game's time. The EE commands already
/// make it advance between two VBlanks (`rpc_gap_cycles`, waits): without deducting them, 420 VBlanks gave 2.2 % of
/// extra sound, an offset that grew all along the scene.
fn cycles_du_vblank(deadline: &mut u64, counter: u64, per_vbl: u64) -> u64 {
    // Start, reloaded snapshot or module loading: we resynchronize instead of catching up.
    if *deadline == 0 || counter.abs_diff(*deadline) > 4 * per_vbl {
        *deadline = counter;
    }
    *deadline += per_vbl;
    // The advance is paid over several VBlanks if needed: the sound never stops.
    deadline.saturating_sub(counter).max(per_vbl / 2)
}

impl Clone for IopLle {
    fn clone(&self) -> Self {
        IopLle::new()
    }
}

impl IopLle {
    pub fn new() -> Self {
        IopLle { pcsx2_state: None, emu: IopEmulator::new(), binds: HashMap::new(), iso: None, vbl: 0, sound_loaded: false, resumed_iop: false, bind_given_up: Default::default(), deferred: None, stat_sif_dma_bytes: 0, deadline: 0, native: None, native_state: None, native_failure: false }
    }
}

/// Host adapter: EE RAM + disc image.
struct EeHost<'a> {
    ram: &'a mut [u8],
    file: Option<Rc<RefCell<DiscValue>>>,
    iso: &'a mut Option<Iso>,
}

fn norm_ee(addr: u32) -> usize {
    (addr & 0x01FF_FFFF) as usize
}

impl<'a> EeHost<'a> {
    fn iso(&mut self) -> Option<&mut Iso> {
        if self.iso.is_none() {
            if let Ok(p) = std::env::var("FFX_ISO") {
                *self.iso = Iso::open(p).ok();
            }
        }
        self.iso.as_mut()
    }

    fn split(path: &str) -> (String, String) {
        let mut p = path.to_string();
        if let Some(i) = p.find(':') {
            p = p[i + 1..].to_string();
        }
        let p = p.replace('\\', "/");
        let p = p.trim_start_matches('/').to_string();
        let p = match p.find(';') {
            Some(i) => p[..i].to_string(),
            None => p,
        };
        match p.rsplit_once('/') {
            Some((d, b)) => (d.to_string(), b.to_string()),
            None => (String::new(), p),
        }
    }

    /// Searches for `base` in `dir` then, failing that, anywhere (depth 3).
    fn lookup(&mut self, path: &str) -> Option<(u32, u32)> {
        let (dir, base) = Self::split(path);
        let iso = self.iso()?;
        let list = if dir.is_empty() { iso.list_root().ok()? } else { iso.list_dir(&dir).ok().unwrap_or_default() };
        if let Some(e) = list.iter().find(|e| !e.is_dir && e.name.eq_ignore_ascii_case(&base)) {
            return Some((e.extent, e.size));
        }
        // Search by file name in the first-level folders.
        let roots = iso.list_root().ok()?;
        for d in roots.iter().filter(|e| e.is_dir) {
            if let Ok(sub) = iso.list_dir(&d.name) {
                if let Some(e) = sub.iter().find(|e| !e.is_dir && e.name.eq_ignore_ascii_case(&base)) {
                    return Some((e.extent, e.size));
                }
            }
        }
        None
    }
}

impl<'a> IopHost for EeHost<'a> {
    fn read_guest(&mut self, address: u32, dest: &mut [u8]) -> bool {
        let a = norm_ee(address);
        if a + dest.len() > self.ram.len() {
            return false;
        }
        dest.copy_from_slice(&self.ram[a..a + dest.len()]);
        true
    }
    fn write_guest(&mut self, address: u32, src: &[u8]) -> bool {
        let a = norm_ee(address);
        if a + src.len() > self.ram.len() {
            return false;
        }
        self.ram[a..a + src.len()].copy_from_slice(src);
        true
    }
    fn cd_read(&mut self, lsn: u32, sectors: u32, dest: &mut [u8]) -> bool {
        self.file.as_ref().is_some_and(|f| read_sectors(&mut f.borrow_mut(), lsn, sectors, dest))
    }
    fn cd_find_file(&mut self, path: &str) -> Option<(u32, u32)> {
        self.lookup(path)
    }
    fn cd_read_file(&mut self, path: &str) -> Option<Vec<u8>> {
        let (lsn, size) = self.lookup(path)?;
        let mut buf = vec![0u8; (size as usize + 2047) / 2048 * 2048];
        if !self.cd_read(lsn, (buf.len() / 2048) as u32, &mut buf) {
            return None;
        }
        buf.truncate(size as usize);
        Some(buf)
    }
    fn log(&mut self, level: LogLevel, message: &str) {
        if level == LogLevel::Debug && !trace() {
            return;
        }
        eprintln!("{message}");
    }
}

/// Turn of the VBlank of the IOP run on another core (FFX_IOP_THREAD=0: on the game's thread).
///
/// The game continues meanwhile; it takes the IOP back (`Ctx::lle_join_up`) as soon as it talks to it, at the next VBlank
/// at the latest. What the IOP writes in the game's RAM is set aside and applied at that moment: the instant is fixed by the
/// course of the game, never by the speed of the cores, and the result stays reproducible.
#[derive(Default)]
pub struct TaskIop {
    thread_value: Option<(SyncSender<Box<IopLle>>, Receiver<(Box<IopLle>, Vec<(usize, Vec<u8>)>)>)>,
    in_course: bool,
}

impl Clone for TaskIop {
    fn clone(&self) -> Self {
        assert!(!self.in_course, "context copy during an IOP slice");
        TaskIop::default()
    }
}

impl TaskIop {
    pub fn in_course(&self) -> bool {
        self.in_course
    }

    fn launch(&mut self, lle: Box<IopLle>) {
        let (sending, _) = self.thread_value.get_or_insert_with(|| {
            let (sending, work_value) = sync_channel::<Box<IopLle>>(1);
            let (rendering, return_value) = sync_channel(1);
            std::thread::Builder::new()
                .name("iop".into())
                .spawn(move || {
                    let mut disc: Option<DiscValue> = None;
                    for mut lle in work_value {
                        if let Some(p) = lle.native.as_mut() {
                            let writes = super::native_sound::turn(p);
                            lle.vbl += 1;
                            if rendering.send((lle, writes)).is_err() {
                                return;
                            }
                            continue;
                        }
                        if disc.is_none() {
                            disc = std::env::var("FFX_ISO").ok().and_then(|p| DiscValue::open_data(p).ok()).map(DiscValue::for_the_game);
                        }
                        let IopLle { emu, iso, vbl, deadline, .. } = &mut *lle;
                        let mut host_value = HostDeferred { writes: Vec::new(), disc: disc.as_mut(), iso };
                        let cycles = cycles_du_vblank(deadline, emu.cycles(), cycles_per_vbl());
                        emu.run_cycles(&mut host_value, cycles);
                        *vbl += 1;
                        let writes = host_value.writes;
                        let pcm = lle.emu.spu2.drain_output();
                        crate::sound::push_pcm(&pcm);
                        if rendering.send((lle, writes)).is_err() {
                            return;
                        }
                    }
                })
                .expect("IOP thread");
            (sending, return_value)
        });
        sending.send(lle).expect("IOP thread stopped");
        self.in_course = true;
    }
}

fn on_thread() -> bool {
    static F: LazyLock<bool> =
        LazyLock::new(|| std::env::var("FFX_IOP_THREAD").map_or(true, |v| v != "0") && !trace() && stats_every() == 0);
    *F
}

/// Host adapter of the turn run on another core: no access to the game's RAM, writes set aside.
struct HostDeferred<'a> {
    writes: Vec<(usize, Vec<u8>)>,
    disc: Option<&'a mut DiscValue>,
    iso: &'a mut Option<Iso>,
}

impl HostDeferred<'_> {
    fn in_ram(address: u32, n: usize) -> bool {
        norm_ee(address) + n <= 0x0200_0000
    }

    /// File search and read: same rules as the direct adapter, which does not touch the RAM.
    fn direct<T>(&mut self, f: impl FnOnce(&mut EeHost) -> T) -> T {
        let file = self.disc.as_ref().and_then(|d| d.try_clone().ok()).map(|d| Rc::new(RefCell::new(d)));
        f(&mut EeHost { ram: &mut Vec::new(), file, iso: self.iso })
    }
}

impl IopHost for HostDeferred<'_> {
    /// During a turn, the IOP only reads the game's RAM to check that a destination exists (sceSifSetDma); it
    /// immediately overwrites its content.
    fn read_guest(&mut self, address: u32, dest: &mut [u8]) -> bool {
        Self::in_ram(address, dest.len())
    }
    fn write_guest(&mut self, address: u32, src: &[u8]) -> bool {
        if !Self::in_ram(address, src.len()) {
            return false;
        }
        self.writes.push((norm_ee(address), src.to_vec()));
        true
    }
    fn cd_read(&mut self, lsn: u32, sectors: u32, dest: &mut [u8]) -> bool {
        self.disc.as_mut().is_some_and(|d| read_sectors(d, lsn, sectors, dest))
    }
    fn cd_find_file(&mut self, path: &str) -> Option<(u32, u32)> {
        self.direct(|h| h.cd_find_file(path))
    }
    fn cd_read_file(&mut self, path: &str) -> Option<Vec<u8>> {
        self.direct(|h| h.cd_read_file(path))
    }
    fn log(&mut self, level: LogLevel, message: &str) {
        if level != LogLevel::Debug {
            eprintln!("{message}");
        }
    }
}

fn read_sectors(f: &mut DiscValue, lsn: u32, sectors: u32, dest: &mut [u8]) -> bool {
    let n = (sectors as usize) * 2048;
    if lsn >= ffx_assets::voices::SECTOR_VOICE { return dest.len() >= n && ffx_assets::voices::read_sectors(lsn, &mut dest[..n]); }
    if dest.len() < n || f.seek(SeekFrom::Start(lsn as u64 * 2048)).is_err() {
        return false;
    }
    let mut got = 0usize;
    while got < n {
        match f.read(&mut dest[got..n]) {
            Ok(0) => break,
            Ok(k) => got += k,
            Err(_) => return false,
        }
    }
    dest[got..n].fill(0);
    true
}

impl Ctx {
    /// Waits for the end of the current IOP turn (if any) and applies what it wrote to the game's RAM.
    pub fn lle_join_up(&mut self) {
        if !self.iop_task.in_course {
            return;
        }
        let (_, return_value) = self.iop_task.thread_value.as_ref().expect("IOP thread");
        let (lle, writes) = return_value.recv().expect("the IOP thread stopped");
        self.iop_task.in_course = false;
        for (a, bytes_value) in writes {
            self.ram[a..a + bytes_value.len()].copy_from_slice(&bytes_value);
        }
        self.iop_lle = Some(lle);
    }

    fn lle_get(&mut self) -> Box<IopLle> {
        self.lle_join_up();
        let mut lle = self.iop_lle.take().unwrap_or_else(|| Box::new(IopLle::new()));
        // Reloaded snapshot: the native reader resumes the sound where it was.
        let wanted = super::native_sound::wanted() || lle.native_state.is_some();
        if wanted && lle.sound_loaded && !lle.resumed_iop && lle.native.is_none() && !lle.native_failure {
            let irx = self.lle_read_file(&mut lle, "cdrom0:\\IOPSOUND.IRX;1");
            if irx.is_none() { eprintln!("NATIVE SOUND: IOPSOUND.IRX unreadable, previous sound kept"); }
            lle.native_failure = !irx.is_some_and(|i| super::native_sound::resume(&mut lle, &i));
        }
        lle
    }

    /// PCSX2 state loaded: the sound module already runs and its two game clients are bound.
    pub(crate) fn lle_state_pcsx2(&mut self, memories: Vec<u8>) {
        let lle = self.iop_lle.get_or_insert_with(|| Box::new(IopLle::new()));
        lle.sound_loaded = true;
        lle.binds.extend([(0x0069_bf20, 0x1000), (0x0069_bf48, 0x1001)]);
        lle.pcsx2_state = Some(memories);
    }

    fn lle_read_file(&mut self, lle: &mut IopLle, path_value: &str) -> Option<Vec<u8>> {
        EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso: &mut lle.iso }.cd_read_file(path_value)
    }

    fn lle_write(&mut self, writes: Vec<(usize, Vec<u8>)>) {
        for (a, o) in writes {
            self.ram[a..a + o.len()].copy_from_slice(&o);
        }
    }

    /// Game call served by the native reader.
    fn native_rpc(&mut self, mut lle: Box<IopLle>, req: RpcRequest) -> LleOutcome {
        let sending: Vec<u8> = (0..req.send.size.min(0x10000)).map(|k| self.rb(req.send.address.wrapping_add(k))).collect();
        let p = lle.native.as_mut().expect("native reader");
        let size_value = req.receive.size as usize;
        let mut answer = p.rpc(req.sid, req.function, &sending, size_value);
        if answer.is_none() && lle.deferred.is_none() {
            lle.deferred = Some(DeferredCall { req, send_bytes: sending, vbl_waited: 0 });
            self.iop_lle = Some(lle);
            return LleOutcome::Deferred;
        }
        // Only one wait at a time: the next one receives the counter of the moment.
        if answer.is_none() {
            answer = p.rpc(req.sid, req.function, &[], size_value);
        }
        let writes = super::native_sound::writes(p);
        self.lle_write(writes);
        self.native_answer(&req, &answer.unwrap_or_default());
        self.native_deferred(&mut lle);
        self.iop_lle = Some(lle);
        LleOutcome::Handled
    }

    fn native_answer(&mut self, req: &RpcRequest, answer: &[u8]) {
        let a = norm_ee(req.receive.address);
        if req.receive.address != 0 && a + answer.len() <= self.ram.len() {
            self.ram[a..a + answer.len()].copy_from_slice(answer);
        }
    }

    /// Serves the pending call if its command batch is complete.
    fn native_deferred(&mut self, lle: &mut IopLle) {
        let (Some(d), Some(p)) = (lle.deferred.as_ref(), lle.native.as_mut()) else { return };
        if d.vbl_waited >= BATCH_LOST_VBL {
            let batch_value = d.send_bytes.get(4..8).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()));
            eprintln!("NATIVE SOUND: command batch {batch_value} never finished (counter {}), considered done", p.counter());
            p.force_counter(batch_value);
        }
        let Some(r) = p.rpc(d.req.sid, d.req.function, &d.send_bytes, d.req.receive.size as usize) else { return };
        let d = lle.deferred.take().unwrap();
        self.native_answer(&d.req, &r);
        match self.sif_end_deferred.take() {
            Some(end_value) => self.sif_end_ready.push(end_value),
            None => eprintln!("NATIVE SOUND: WARNING deferred completion lost sid=0x{:x}", d.req.sid),
        }
    }

    /// p2s/snapshot resume: IOPSOUND was not loaded into the LLE IOP
    /// (IOP state not serialized). If the game talks to the sound servers 0x1000/0x1001,
    /// we load IOPSOUND.IRX from the ISO to register its RPC servers.
    fn lle_ensure_iopsound(&mut self, lle: &mut IopLle) {
        if lle.sound_loaded {
            return;
        }
        let paths = [
            "cdrom0:\\FFX\\SOUND\\IOPSOUND.IRX;1",
            "cdrom0:\\FFX\\SOUND\\IOPSOUND.IRX",
            "\\FFX\\SOUND\\IOPSOUND.IRX;1",
            "IOPSOUND.IRX",
        ];
        let emu = &mut lle.emu;
        let iso = &mut lle.iso;
        let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
        for path in paths {
            let r = emu.load_module(&mut host, path, &[]);
            if r.module_id > 0 {
                let srv_count = emu.rpc_server_count();
                lle.sound_loaded = true;
                lle.resumed_iop = true;
                eprintln!(
                    "IOP-LLE: IOPSOUND auto-loaded (resume) id={} start={} RPC servers={} -> HLE sound fallback",
                    r.module_id, r.start_result, srv_count
                );
                // Let the IOP threads initialize and register the servers.
                let quantum = super::K_IOP_CLOCK_HZ / 1000;
                let mut waited = 0u64;
                while waited < super::K_IOP_CLOCK_HZ {
                    emu.run_cycles(&mut host, quantum);
                    waited += quantum;
                    if emu.has_rpc_server(0x1000) && emu.has_rpc_server(0x1001) {
                        break;
                    }
                }
                eprintln!(
                    "IOP-LLE: IOPSOUND servers after init: 0x1000={} 0x1001={} ({} cycles)",
                    emu.has_rpc_server(0x1000),
                    emu.has_rpc_server(0x1001),
                    waited
                );
                return;
            }
        }
        eprintln!("IOP-LLE: IOPSOUND auto-load FAILED (IRX not found on ISO)");
    }

    /// Called for each RPC BIND/CALL (from `synthesize_sif_rpc_response`).
    /// Returns `true` if the emulated IOP handled the call (the reply is already in recvbuf).
    pub(crate) fn lle_rpc(&mut self, src: u32, cid: u32, cd: u32, recvbuf: u32) -> LleOutcome {
        if !enabled() {
            return LleOutcome::NotHandled;
        }
        let word32 = self.rw(src.wrapping_add(32));
        if cid == 0x8000_0009 {
            // BIND: we remember client -> SID.
            let mut lle = self.lle_get();
            lle.binds.insert(cd, word32);
            let sid = word32;
            // p2s resume: IOPSOUND not loaded -> load it to register 0x1000/0x1001.
            if !lle.sound_loaded && (sid == 0x1000 || sid == 0x1001) {
                self.lle_ensure_iopsound(&mut lle);
            }
            // On the hardware, sceSifBindRpc retries as long as the server does not
            // exist, while the IOP runs. Here the IOP only runs at the VBlanks:
            // just after loading IOPSOUND, its threads have not yet
            // registered 0x1000/0x1001 and the init call (0x1000 fno 1: timer,
            // libsd) went to the HLE -> sound threads never woken up, EE blocked
            // at vbl 19 (BUG-1). We therefore make the IOP advance until the registration
            // (at most 1 s IOP, only once per SID; the system SIDs 0x8000xxxx
            // stay served by the HLE).
            let native = lle.native.is_some() && super::native_sound::is_sound_server(sid);
            if !native && lle.sound_loaded && sid != 0 && sid < 0x8000_0000 && !lle.emu.has_rpc_server(sid) && !lle.bind_given_up.contains(&sid) {
                let IopLle { emu, iso, .. } = &mut *lle;
                let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
                let quantum = super::K_IOP_CLOCK_HZ / 1000;
                let mut waited = 0u64;
                while !emu.has_rpc_server(sid) && waited < super::K_IOP_CLOCK_HZ {
                    emu.run_cycles(&mut host, quantum);
                    waited += quantum;
                }
                let ok = emu.has_rpc_server(sid);
                if !ok {
                    lle.bind_given_up.insert(sid);
                }
                if trace() || stats_every() != 0 {
                    eprintln!("IOP-LLE bind sid=0x{sid:x} wait={} cycles server={}", waited, if ok { "yes" } else { "non (HLE)" });
                }
            }
            self.iop_lle = Some(lle);
            return LleOutcome::NotHandled;
        }
        if cid != 0x8000_000A {
            return LleOutcome::NotHandled;
        }
        let fno = word32;
        let send = self.sif_last_send;
        let ssize = self.rw(src.wrapping_add(36));
        let rsize = self.rw(src.wrapping_add(44));
        let mut lle = self.lle_get();
        let mut sid = lle.binds.get(&cd).copied().unwrap_or(0);
        // p2s resume: load IOPSOUND if the game calls 0x1000/0x1001 without a server.
        if !lle.sound_loaded && (sid == 0x1000 || sid == 0x1001) {
            self.lle_ensure_iopsound(&mut lle);
        }
        // p2s resume: EE bind lost (snapshot). If the SID is unknown and IOPSOUND not
        // loaded, try a speculative load (typical 0x1001 fno 0 sync).
        // Only the two clients of the sound driver: those of the disc (0x78d850, 0x567e08, 0x567590) also pass here.
        let client_sound = cd == 0x0069_bf20 || cd == 0x0069_bf48;
        if client_sound && sid == 0 && !lle.sound_loaded && fno == 0 && ssize <= 0x20 {
            self.lle_ensure_iopsound(&mut lle);
        }
        // p2s resume: EE bind lost (snapshot). If IOPSOUND is loaded and the
        // SID unknown, we infer 0x1001 (sync, fno 0, small load) or 0x1000.
        if client_sound && sid == 0 && lle.sound_loaded {
            let guess = if lle.emu.has_rpc_server(0x1001) && fno == 0 && ssize <= 0x20 {
                Some(0x1001u32)
            } else if lle.emu.has_rpc_server(0x1000) {
                Some(0x1000u32)
            } else if lle.emu.has_rpc_server(0x1001) {
                Some(0x1001u32)
            } else {
                None
            };
            if let Some(g) = guess {
                eprintln!("IOP-LLE: bind infere cd=0x{cd:08x} -> sid=0x{g:x} (fno=0x{fno:x} ssize={ssize})");
                lle.binds.insert(cd, g);
                sid = g;
            }
        }
        if lle.native.is_some() && super::native_sound::is_sound_server(sid) {
            let req = RpcRequest {
                client_address: cd,
                sid,
                function: fno,
                send: GuestBuffer { address: send, size: ssize },
                receive: GuestBuffer { address: recvbuf, size: rsize },
                ..Default::default()
            };
            return self.native_rpc(lle, req);
        }
        // p2s resume: IRX without IOP state -> wrong sound statuses. HLE fallback.
        if lle.resumed_iop && cd == 0x0069_bf20 {
            self.iop_lle = Some(lle);
            return LleOutcome::NotHandled;
        }
        let mut handled = false;

        if sid == 0x8000_0006 && (fno == 0 || fno == 4) {
            // sceSifLoadModule : struct { u32 arg_len; u32 modres; char path[252]; char args[252]; }
            let mut path_raw = vec![0u8; 252];
            let mut args_raw = vec![0u8; 252];
            let arg_len = (self.rw(send) as usize).min(252);
            for k in 0..252u32 {
                path_raw[k as usize] = self.rb(send.wrapping_add(8 + k));
                args_raw[k as usize] = self.rb(send.wrapping_add(260 + k));
            }
            let end = path_raw.iter().position(|&b| b == 0).unwrap_or(252);
            let path = String::from_utf8_lossy(&path_raw[..end]).to_string();
            let up = path.to_ascii_uppercase();
            if trace() {
                eprintln!("IOP-LLE loadfile fno={fno} path={path:?} arg_len={arg_len}");
            }
            if up.contains("IOPSOUND") && !lle.sound_loaded && super::native_sound::wanted() {
                lle.native = self.lle_read_file(&mut lle, &path).and_then(|i| super::native_sound::create_value(&i));
                eprintln!("NATIVE SOUND: {}", if lle.native.is_some() { "active" } else { "FAILED, previous sound kept" });
                if lle.native.is_some() {
                    lle.sound_loaded = true;
                    if recvbuf != 0 {
                        self.ww(recvbuf, 1);
                        self.ww(recvbuf.wrapping_add(4), 0);
                    }
                    handled = true;
                }
            }
            if up.contains("IOPSOUND") && !lle.sound_loaded {
                let IopLle { emu, iso, .. } = &mut *lle;
                let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
                let r = emu.load_module(&mut host, &path, &args_raw[..arg_len]);
                eprintln!(
                    "IOP-LLE: IOPSOUND charge id={} start={} serveurs RPC={}",
                    r.module_id,
                    r.start_result,
                    emu.rpc_server_count()
                );
                if r.module_id > 0 {
                    lle.sound_loaded = true;
                    if recvbuf != 0 {
                        self.ww(recvbuf, r.module_id as u32);
                        self.ww(recvbuf.wrapping_add(4), r.start_result as u32);
                    }
                    handled = true;
                }
            }
        } else if sid != 0 && lle.emu.has_rpc_server(sid) {
            let req = RpcRequest {
                client_address: cd,
                sid,
                function: fno,
                send: GuestBuffer { address: send, size: ssize },
                receive: GuestBuffer { address: recvbuf, size: rsize },
                ..Default::default()
            };
            // The IOP runs in parallel with the EE: between two sends, its threads
            // advance (end of CD read, callbacks). Without this, a command that
            // depends on a load started by the previous batch (IOPSOUND: 0x26
            // then 0x28, table [0x2873c]) finds the data missing.
            let gap = rpc_gap_cycles();
            if gap != 0 {
                let IopLle { emu, iso, .. } = &mut *lle;
                let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
                emu.run_cycles(&mut host, gap);
            }
            if sid == DEFERRED_SID && fno == 0 && lle.deferred.is_none() {
                // The sent data is copied now: the EE may reuse its send buffer
                // before the execution.
                let n = (ssize as usize).min(0x1000);
                let send_bytes: Vec<u8> = (0..n as u32).map(|k| self.rb(send.wrapping_add(k))).collect();
                lle.deferred = Some(DeferredCall { req, send_bytes, vbl_waited: 0 });
                if trace() { eprintln!("IOP-LLE rpc sid=0x{sid:x} fno=0x{fno:x} DEFERRED ssize={ssize} rsize={rsize}"); }
                self.iop_lle = Some(lle);
                return LleOutcome::Deferred;
            }
            let IopLle { emu, iso, .. } = &mut *lle;
            let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
            let r = emu.handle_rpc(&mut host, &req);
            if trace() {
                eprintln!("IOP-LLE rpc sid=0x{sid:x} fno=0x{fno:x} ssize={ssize} rsize={rsize} handled={}", r.handled);
            }
            handled = r.handled;
        }
        if !handled && lle.sound_loaded && (sid == 0x1000 || sid == 0x1001) {
            eprintln!("IOP-LLE rpc NOT SERVED sid=0x{sid:x} fno=0x{fno:x} (server absent)");
        }
        // A deferred call runs after the next call to the same module.
        if handled && sid != DEFERRED_SID && lle.emu.has_rpc_server(DEFERRED_SID) && lle.emu.has_rpc_server(sid)
            && { let IopLle { emu, deferred, .. } = &mut *lle; deferred.as_ref().is_some_and(|d| d.ready(emu)) }
        {
            if trace() { eprintln!("IOP-LLE: triggers deferred execution after sid=0x{sid:x} fno=0x{fno:x}"); }
            self.lle_run_deferred(&mut lle);
        }
        self.iop_lle = Some(lle);
        if handled {
            LleOutcome::Handled
        } else {
            LleOutcome::NotHandled
        }
    }

    /// SIF DMA EE -> IOP (sceSifSetDma on the EE side): copies `size` bytes from the EE
    /// RAM `src` to the IOP RAM `dst`. The SIF command packets (header
    /// {size, ..., cid 0x8000_00xx}) are ignored: they are served by the HLE
    /// and `lle_rpc`. Without this copy, the data buffers that IOPSOUND receives
    /// from the EE (e.g. 0x6cb70, the stream table read by thread 0x2499c) stay empty.
    pub(crate) fn lle_sif_dma(&mut self, src: u32, dst: u32, size: u32) {
        if !enabled() {
            return;
        }
        self.lle_join_up();
        let Some(lle) = self.iop_lle.as_mut() else { return };
        if !lle.sound_loaded {
            return;
        }
        let w0 = self.rw(src);
        let cid = self.rw(src.wrapping_add(8));
        if (cid & 0xFFFF_FF00) == 0x8000_0000 && (w0 & 0xFF) as u32 <= size.max(16) && (w0 & 0xFF) >= 16 {
            return; // SIF command packet
        }
        let phys = dst & 0x001F_FFFF;
        let len = size.min(0x0020_0000 - phys) as usize;
        let mut buf = vec![0u8; len];
        for (k, b) in buf.iter_mut().enumerate() {
            *b = self.rb(src.wrapping_add(k as u32));
        }
        let Some(lle) = self.iop_lle.as_mut() else { return };
        match lle.native.as_mut() {
            Some(p) => p.transfer(phys, &buf),
            None => { let _ = lle.emu.mem.write_ram(phys, &buf); }
        }
        lle.stat_sif_dma_bytes += len as u64;
        if trace() {
            eprintln!("IOP-LLE sif-dma EE 0x{src:08x} -> IOP 0x{phys:06x} {len} o");
        }
    }

    /// Runs the deferred call (if any) and makes its end packet deliverable.
    fn lle_run_deferred(&mut self, lle: &mut IopLle) {
        let Some(d) = lle.deferred.take() else { return };
        let IopLle { emu, iso, .. } = lle;
        let mut req = d.req;
        if let Some(srv) = emu.rpc.server(req.sid) {
            if srv.buffer != 0 && !d.send_bytes.is_empty() {
                let _ = emu.mem.write_ram(srv.buffer, &d.send_bytes);
            }
        }
        req.send = GuestBuffer { address: 0, size: 0 };
        // The size sent stays visible to the handler (a2) as at the call.
        let ssize = d.send_bytes.len() as u32;
        let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
        let r = emu.handle_rpc_sized(&mut host, &req, ssize);
        if trace() {
            let ra = req.receive.address;
            let (r0,r1,r2,r3) = if ra != 0 {
                (self.rw(ra), self.rw(ra.wrapping_add(4)), self.rw(ra.wrapping_add(8)), self.rw(ra.wrapping_add(12)))
            } else { (0,0,0,0) };
            let s7028=self.rw(0x00327028); let s702c=self.rw(0x0032702c); let s7010=self.rw(0x00327010); let s7014=self.rw(0x00327014);
            eprintln!(
                "IOP-LLE rpc sid=0x{:x} fno=0x{:x} deferred EXECUTE handled={} recv=[0x{:08x},0x{:08x},0x{:08x},0x{:08x}] snd@32728={:08x}/{:08x} @32710={:08x}/{:08x} waits={}",
                req.sid, req.function, r.handled, r0, r1, r2, r3, s7028, s702c, s7010, s7014, emu.stat_offthread_waits
            );
        }
        if let Some(end) = self.sif_end_deferred.take() {
            if trace() { eprintln!("IOP-LLE: deferred end queued pktbuf=0x{:08x}", end.0); }
            self.sif_end_ready.push(end);
        } else {
            eprintln!("IOP-LLE: WARNING deferred end lost (sif_end_deferred empty) sid=0x{:x}", req.sid);
        }
    }

    /// Called at each VBlank: advances the IOP and pushes the SPU2 audio.
    pub(crate) fn lle_vblank(&mut self) {
        if !enabled() {
            return;
        }
        self.lle_join_up();
        if self.iop_lle.is_none() {
            return;
        }
        let mut lle = self.lle_get();
        if lle.native.is_some() {
            if let Some(d) = lle.deferred.as_mut() {
                d.vbl_waited += 1;
            }
            self.native_deferred(&mut lle);
            if on_thread() {
                self.iop_task.launch(lle);
                return;
            }
            let writes = super::native_sound::turn(lle.native.as_mut().unwrap());
            self.lle_write(writes);
            lle.vbl += 1;
            self.iop_lle = Some(lle);
            return;
        }
        // Last resort: a deferred call whose commands do not arrive is
        // run after DEFERRED_MAX_VBL VBlanks (otherwise the EE would wait for its end).
        let IopLle { emu, deferred, .. } = &mut *lle;
        if let Some(d) = deferred.as_mut() {
            d.vbl_waited += 1;
            let execute = match d.batch_value(emu) {
                None => d.vbl_waited >= DEFERRED_MAX_VBL,
                Some(_) if d.ready(emu) => true,
                Some(batch_value) if d.vbl_waited >= BATCH_LOST_VBL => {
                    eprintln!("IOP-LLE: sound command batch {batch_value} never finished (counter {}), treated as finished", emu.mem.read32(COUNTER_BATCHES));
                    emu.mem.write32(COUNTER_BATCHES, batch_value);
                    true
                }
                Some(_) => false,
            };
            if execute {
                self.lle_run_deferred(&mut lle);
            }
        }
        if on_thread() {
            self.iop_task.launch(lle);
            return;
        }
        {
            let IopLle { emu, iso, vbl, stat_sif_dma_bytes, deadline, .. } = &mut *lle;
            let mut host = EeHost { ram: &mut self.abi.ram, file: self.iso.clone(), iso };
            let cycles = cycles_du_vblank(deadline, emu.cycles(), cycles_per_vbl());
            emu.run_cycles(&mut host, cycles);
            *vbl += 1;
            // Status line: every 100 vbl with FFX_IOP_TRACE, or every
            // FFX_IOP_STATS vbl (e.g. FFX_IOP_STATS=10), without the cost of the traces.
            let every = stats_every();
            if (every != 0 && *vbl % every == 0) || (*vbl % 100 == 0 && trace()) {
                eprintln!(
                    "IOP-LLE vbl={} iop_cycles={} instr={} threads={} srv={} kon={} spu_bytes={} waits_outside_thread={} aborts={} callback_max={} callbacks_cuts={} instr_aot={} dma_ee_iop={}",
                    vbl,
                    emu.cycles(),
                    emu.total_instructions,
                    emu.thread_count(),
                    emu.rpc_server_count(),
                    emu.spu2.stat_kon,
                    emu.spu2.stat_trans_bytes,
                    emu.stat_offthread_waits,
                    emu.stat_offthread_giveups,
                    emu.stat_callback_max,
                    emu.stat_callbacks_cuts,
                    emu.stat_aot_instructions,
                    stat_sif_dma_bytes
                );
                super::emulator::interp_hist_dump();
            }
        }
        let pcm = lle.emu.spu2.drain_output();
        crate::sound::push_pcm(&pcm);
        self.iop_lle = Some(lle);
    }
}

// ------------------------------------------------------------ IOP instant
fn w_req(w: &mut crate::snapshot::W, q: &RpcRequest) {
    w.u64(q.call_token);
    for v in [q.client_address, q.server_address, q.server_function, q.server_buffer, q.sid, q.function, q.mode] {
        w.u32(v);
    }
    for v in [q.send.address, q.send.size, q.receive.address, q.receive.size, q.end_function, q.end_parameter] {
        w.u32(v);
    }
}

fn r_req(r: &mut crate::snapshot::R) -> std::io::Result<RpcRequest> {
    Ok(RpcRequest {
        call_token: r.u64()?,
        client_address: r.u32()?,
        server_address: r.u32()?,
        server_function: r.u32()?,
        server_buffer: r.u32()?,
        sid: r.u32()?,
        function: r.u32()?,
        mode: r.u32()?,
        send: GuestBuffer { address: r.u32()?, size: r.u32()? },
        receive: GuestBuffer { address: r.u32()?, size: r.u32()? },
        end_function: r.u32()?,
        end_parameter: r.u32()?,
    })
}

impl IopLle {
    /// Full state of the LLE IOP ("IOPE" block), outside the SPU2.
    pub fn snap_write(&self, w: &mut crate::snapshot::W) {
        let mut b: Vec<(&u32, &u32)> = self.binds.iter().collect();
        b.sort();
        w.usize(b.len());
        for (k, v) in b {
            w.u32(*k);
            w.u32(*v);
        }
        w.u64(self.vbl);
        w.bool(self.sound_loaded);
        w.bool(self.resumed_iop);
        let mut g: Vec<&u32> = self.bind_given_up.iter().collect();
        g.sort();
        w.usize(g.len());
        for s in g {
            w.u32(*s);
        }
        w.bool(self.deferred.is_some());
        if let Some(d) = self.deferred.as_ref() {
            w_req(w, &d.req);
            w.blob(&d.send_bytes);
            w.u32(d.vbl_waited);
        }
        w.u64(self.stat_sif_dma_bytes);
        self.emu.snap_write(w);
    }

    pub fn snap_read(&mut self, r: &mut crate::snapshot::R) -> std::io::Result<()> {
        self.binds.clear();
        let n = r.usize()?;
        for _ in 0..n {
            let k = r.u32()?;
            let v = r.u32()?;
            self.binds.insert(k, v);
        }
        self.vbl = r.u64()?;
        self.sound_loaded = r.bool()?;
        self.resumed_iop = r.bool()?;
        self.bind_given_up.clear();
        let n = r.usize()?;
        for _ in 0..n {
            self.bind_given_up.insert(r.u32()?);
        }
        self.deferred = if r.bool()? {
            let req = r_req(r)?;
            let send_bytes = r.blob()?.to_vec();
            let vbl_waited = r.u32()?;
            Some(DeferredCall { req, send_bytes, vbl_waited })
        } else {
            None
        };
        self.stat_sif_dma_bytes = r.u64()?;
        self.emu.snap_read(r)
    }
}
