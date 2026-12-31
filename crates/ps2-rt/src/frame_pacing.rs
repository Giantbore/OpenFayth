//! Frame pacing: one clock with absolute deadlines.
//!
//! Role: replace the `sleep(vblank_frames / vbl_hz)` wait of
//! `lib.rs::pace_vblank` by a wait aligned on absolute deadlines, with no
//! cumulative drift, with resynchronization after a large delay and a short
//! active wait before the deadline.
//!
//! Inputs: the VBlank index (`Ctx::vblank_frames`) and the pacing frequency
//! (`crate::vbl_hz()`, in VBlanks/s). Outputs: none; the effect is to block the
//! calling thread until the deadline of the current VBlank.
//!
//! Origin: `lib.rs::pace_vblank`, `frontend::on_vblank` and the cadence1
//! delivery. Since speed1, `vbl_hz()` is **always** `FFX_VBL_HZ` (50 Hz PAL):
//! `FFX_FPS` no longer drives the VBlank, only the presentation
//! (`presentation::Scheduler`). There is only one pacing clock in the
//! runtime: the `PACER` below, at 50 VBlanks/s.
//!
//! Switches:
//! - `FFX_PLAY_NOSDL=1`: test mode without window, no pacing by default
//!   (the scripts want maximum speed);
//! - `FFX_PACE_FORCE=1`: forces pacing even in windowless mode (tests);
//! - `FFX_PACE=0`: explicitly disables pacing;
//! - `FFX_PACE_SPIN=0`: EXACT historical path (one `sleep` from T0=0, no
//!   spin, no resync). Default value: 1 (new pacing);
//! - `FFX_PACE_STATS=1`: `PACE ...` and `SPEED ...` lines.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Margin before the deadline at which the `sleep` is abandoned for the active wait:
/// 0.3 ms (300_000 ns) since pass L. A 1.5 ms margin made the core spin 467-557 ms
/// per 500-VBlank slice (about 1 ms/VBlank of CPU stolen from the game, p99=101 ms);
/// 0.3 ms with `yield_now()` is enough to offset the granularity of `thread::sleep`
/// without starving the game, even on 4 loaded cores.
pub const MARGIN_SPIN: Duration = Duration::from_nanos(300_000);

/// Number of periods of delay beyond which the origin is reset (the game must not
/// "catch up" a slow scene at high speed).
pub const LAG_REALIGNMENT: u32 = 2;

/// Period of the `PACE` diagnostic, in VBlanks.
pub const PERIOD_STATS: u64 = 500;

/// Interval below which a catch-up burst is considered (much shorter than the
/// 20 ms period at 50 Hz).
pub const BURST_THRESHOLD: Duration = Duration::from_millis(15);

/// Minimal injectable clock: `now_value` reads the current instant, `sleep_value`
/// suspends the thread, `yield_now_value` yields during the active wait. The trait
/// allows testing the pacing without really sleeping (see `ClockSimulated`).
pub trait Clock {
    /// Reads the current instant.
    fn now_value(&self) -> Instant;

    /// Sleep for `duration`.
    fn sleep_value(&self, duration: Duration);

    /// One iteration of the active wait (`spin_loop` or `yield_now`).
    fn yield_now_value(&self);
}

/// Real clock (single instance, in `PACER`). `yield_now_value` now only does
/// `yield_now()` (pass L fix): the kernel immediately gives the hand back to the
/// game instead of burning a core with `spin_loop` for 1.5 ms.
pub struct ClockReal {
    turns: AtomicU64,
}

impl ClockReal {
    /// Builds a real clock; the turn counter is used to alternate
    /// `spin_loop` and `yield_now`.
    pub fn new() -> Self {
        Self { turns: AtomicU64::new(0) }
    }
}

impl Default for ClockReal {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for ClockReal {
    fn now_value(&self) -> Instant {
        Instant::now()
    }

    fn sleep_value(&self, duration: Duration) {
        std::thread::sleep(duration);
    }

    fn yield_now_value(&self) {
        self.turns.fetch_add(1, Ordering::Relaxed);
        std::thread::yield_now();
    }
}

/// Pacer with absolute deadlines. The deadline of index `i` is
/// `base_instant + (i - base_index) / hz`: the actually elapsed time is never added
/// to the previous deadline, so no drift accumulates.
pub struct Pacer<H: Clock> {
    /// Clock (real or simulated).
    clock: H,
    /// Current frequency in VBlanks/s (from `crate::vbl_hz()`).
    hz: f64,
    /// Reference instant (first call or last resync).
    base_instant: Option<Instant>,
    /// VBlank index associated with `base_instant`.
    base_index: u64,
    /// Last index seen (detects a change of VBlank source).
    last_index: Option<u64>,
    /// Number of resyncs (delay > `LAG_REALIGNMENT` periods).
    realignments: u64,
    /// Cumulated time in active wait within the statistics window (ns).
    spin_ns: u128,
    /// End of the previous wait, to measure the interval between VBlanks.
    last_end: Option<Instant>,
    /// Observed intervals (ms) in the current statistics window.
    intervals: Vec<f64>,
    /// Short intervals (< `BURST_THRESHOLD`) cumulated since the start: a catch-up burst
    /// after a resync would show up here.
    intervals_short: u64,
    /// Number of calls since the start (triggers the diagnostic).
    calls: u64,
    /// Pacing with resync (`FFX_PACE_SPIN`, default 1). `false` = historical path.
    spin: bool,
    /// Active wait before the deadline; `false` (few cores) = `sleep` only,
    /// with the same deadlines and the same resync.
    wait_allowed: bool,
    /// Diagnostic (FFX_PACE_STATS).
    stats: bool,
    /// Authorized advance of the game on the clock, in VBlank periods (0 = old
    /// behavior: the game never gets ahead of the deadline). LIGHT frames thus pay
    /// for HEAVY frames: without this, an absolute deadline permanently loses the
    /// advance of fast frames and the average rate falls back to that of heavy
    /// frames (user measurement 02/12: scene 14610 = 34 vbl/s with pacing, 70 without,
    /// on the same machine).
    advance_value: u32,
}

impl<H: Clock> Pacer<H> {
    /// Builds a pacer. `spin = false` activates the exact historical path.
    pub fn new(clock: H, spin: bool, stats: bool) -> Self {
        Self {
            clock,
            hz: 0.0,
            base_instant: None,
            base_index: 0,
            last_index: None,
            realignments: 0,
            spin_ns: 0,
            last_end: None,
            intervals: Vec::new(),
            intervals_short: 0,
            calls: 0,
            spin,
            wait_allowed: true,
            stats,
            advance_value: 0,
        }
    }

    /// Allows or not the active wait, without touching the resync (see `wait_allowed`).
    pub fn with_active_wait(mut self, allowed: bool) -> Self {
        self.wait_allowed = allowed;
        self
    }

    /// Allows the game to advance by `n` periods on the clock (see `advance_value`).
    pub fn with_advance(mut self, n: u32) -> Self {
        self.advance_value = n;
        self
    }

    /// Absolute deadline of index `index` (reference instant + delay).
    fn deadline(&self, index: u64) -> Instant {
        let relative = index.saturating_sub(self.base_index);
        let wait_value = Duration::from_secs_f64(relative as f64 / self.hz);
        self.base_instant.expect("deadline computed before initialization") + wait_value
    }

    /// Resets the origin to `now_value` and associates the current index.
    fn realign(&mut self, now_value: Instant, index: u64, hz: f64) {
        self.base_instant = Some(now_value);
        // In historical mode, T0 corresponds to index 0 (the whole program):
        // this is what `vblank_frames / vbl_hz` did in the old code.
        self.base_index = if self.spin { index } else { 0 };
        self.hz = hz;
    }

    /// Waits for the deadline of VBlank `index` at frequency `hz`.
    ///
    /// Spin mode (default): sleep until 1.5 ms before the deadline, then active wait;
    /// resync if the delay exceeds two periods.
    /// Historical mode (`FFX_PACE_SPIN=0`): a single `sleep` of
    /// `index / hz - elapsed` from T0, without spin or resync.
    pub fn wait_for(&mut self, index: u64, hz: f64) {
        assert!(hz > 0.0 && hz.is_finite(), "invalid pacing frequency: {hz}");
        let now_value = self.clock.now_value();

        let invalid_origin = self.base_instant.is_none()
            || (self.hz - hz).abs() > f64::EPSILON
            // Vertical blanks passed without waiting (skipped scene): their time is not owed.
            || self.last_index.map_or(false, |d| index < d || self.spin && index > d + 1);
        if invalid_origin {
            self.realign(now_value, index, hz);
        }

        let period = Duration::from_secs_f64(1.0 / hz);
        let deadline = self.deadline(index);

        if self.spin {
            // Large delay: the missed deadlines are abandoned instead of being caught up
            // in a burst; the current deadline becomes "now" again.
            if now_value > deadline + period.saturating_mul(LAG_REALIGNMENT) {
                self.realignments += 1;
                self.realign(now_value, index, hz);
            }
            let deadline = self.deadline(index);
            // Authorized advance: we only wait if the game is ahead of the clock by more than
            // `advance_value` periods.
            let deadline = deadline.checked_sub(period.saturating_mul(self.advance_value)).unwrap_or(deadline);
            let rest = deadline.saturating_duration_since(now_value);
            // If the game is already late (remainder = 0), we do NOT spin:
            // the processor must go to the game, not to the active wait.
            if !self.wait_allowed {
                if rest > Duration::ZERO {
                    self.clock.sleep_value(rest);
                }
            } else if rest > MARGIN_SPIN {
                self.clock.sleep_value(rest - MARGIN_SPIN);
                self.active_wait(deadline);
            } else if rest > Duration::ZERO {
                self.active_wait(deadline);
            }
        } else if deadline > now_value {
            // Exact historical behavior: a single sleep of the remaining duration.
            self.clock.sleep_value(deadline - now_value);
        }

        let end_value = self.clock.now_value();
        self.record(end_value);
        self.last_index = Some(index);
    }

    /// Short active wait until the absolute deadline, counting the time actually spent
    /// spinning (`spin_ms` of the diagnostic).
    fn active_wait(&mut self, deadline: Instant) {
        let start_data = self.clock.now_value();
        while self.clock.now_value() < deadline {
            self.clock.yield_now_value();
        }
        let end_value = self.clock.now_value();
        self.spin_ns = self.spin_ns.saturating_add(end_value.saturating_duration_since(start_data).as_nanos());
    }

    /// Records the interval between two ends of wait (the real observed periodicity)
    /// and emits the diagnostic every `PERIOD_STATS` VBlanks.
    fn record(&mut self, end_value: Instant) {
        if let Some(prec) = self.last_end {
            let interval = end_value.saturating_duration_since(prec);
            let interval_ms = interval.as_secs_f64() * 1e3;
            if interval < BURST_THRESHOLD {
                self.intervals_short += 1;
            }
            if self.stats && self.intervals.len() < PERIOD_STATS as usize {
                self.intervals.push(interval_ms);
            }
        }
        self.last_end = Some(end_value);
        self.calls += 1;
        if self.stats && self.calls % PERIOD_STATS == 0 {
            self.print_stats();
            self.intervals.clear();
            self.spin_ns = 0;
        }
    }

    /// Writes the `PACE ...` diagnostic line (mean, p50, p99, standard deviation
    /// of the intervals in ms, cumulated resyncs, spin time of the window).
    fn print_stats(&self) {
        if self.intervals.is_empty() {
            return;
        }
        let mut trie = self.intervals.clone();
        trie.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let n = trie.len();
        let average = trie.iter().sum::<f64>() / n as f64;
        let p50 = trie[(n * 50 / 100).min(n - 1)];
        let p99 = trie[(n * 99 / 100).min(n - 1)];
        let variance = trie.iter().map(|x| (x - average).powi(2)).sum::<f64>() / n as f64;
        eprintln!(
            "PACING mean_interval={:.3} p50={:.3} p99={:.3} std_dev={:.3} resyncs={} spin_ms={:.3} short_intervals={}",
            average,
            p50,
            p99,
            variance.sqrt(),
            self.realignments,
            self.spin_ns as f64 / 1e6,
            self.intervals_short,
        );
    }

    /// Number of cumulated resyncs (diagnostic and tests).
    pub fn realignments(&self) -> u64 {
        self.realignments
    }

    /// Number of cumulated short intervals (tests: no catch-up burst).
    pub fn intervals_short(&self) -> u64 {
        self.intervals_short
    }

    /// Absolute deadline of the next VBlank (end of the current wait + period).
    /// Used by the unlimited presentation mode to never exceed the time allotted to
    /// the game: `None` if pacing is not active.
    pub fn next_deadline(&self) -> Option<Instant> {
        self.last_end.map(|end_value| end_value + Duration::from_secs_f64(1.0 / self.hz))
    }
}

/// Decides whether the VBlank must be paced on the real-time clock. Pure logic,
/// no environment: testable and documented in one single place.
///
/// Rule (speed1): pacing active by default as soon as there is a window, so that
/// the game logic always runs at 50 Hz real time whatever `FFX_FPS`. Test scripts
/// without window (`FFX_PLAY_NOSDL=1`) keep maximum speed, unless `FFX_PACE_FORCE=1`.
/// `FFX_PACE=0` is an explicit opt-out, `FFX_PACE=1` an explicit request.
pub fn pace_required_from(force: bool, pace: Option<&str>, without_window: bool) -> bool {
    if force {
        return true;
    }
    match pace {
        Some("0") => false,
        Some("1") => true,
        _ => !without_window,
    }
}

/// Game speed in percent, chosen by the player (menu).
pub static SPEED: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(100);
/// Scene skipped by the player: the game runs as fast as possible, without image or sound.
pub static PASS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The game prepares itself behind a black screen (five seconds on the console), before its first logo: as fast as possible, without sound.
pub static OPENING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Neither the clock nor the sound holds the game back.
pub fn unpaced() -> bool { PASS.load(std::sync::atomic::Ordering::Relaxed) || OPENING.load(std::sync::atomic::Ordering::Relaxed) }

/// `FFX_PACE_FORCE`, `FFX_PACE`, `FFX_PLAY_NOSDL`: see `pace_required_from`.
pub fn pace_required() -> bool {
    static A: OnceLock<bool> = OnceLock::new();
    *A.get_or_init(|| {
        let force = std::env::var("FFX_PACE_FORCE").map(|v| v == "1").unwrap_or(false);
        let pace = std::env::var("FFX_PACE").ok();
        let without_window = std::env::var_os("FFX_PLAY_NOSDL").is_some();
        pace_required_from(force, pace.as_deref(), without_window)
    })
}

/// Minimal number of cores to allow the active wait. Below that (shared machine,
/// ARM handhelds), the `sleep` alone leaves the CPU to the game.
pub const CORES_MIN_SPIN: usize = 4;

/// Enough cores for the active wait? Does NOT choose the historical path: without
/// resync, a 2-core machine would replay at high speed the whole delay of a long
/// load and sleep `index / hz` (17 s at index 870) when resuming a state.
pub fn cores_enough() -> bool {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) >= CORES_MIN_SPIN
}

/// `FFX_PACE_SPIN`: pacing with resync (default 1). `0` = historical path,
/// only on explicit request.
pub fn spin_active() -> bool {
    static A: OnceLock<bool> = OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_PACE_SPIN").map(|v| v != "0").unwrap_or(true))
}

/// `FFX_PACE_ADVANCE`: authorized advance of the game on the clock, in VBlank periods
/// (default 8 = 160 ms; 0 = old behavior, no advance). User PC measurement
/// (3 slow scenes, 3 passes): advance 0 = 34-39 vbl/s, 4 = 45-50, 8 = 50 everywhere, 16 = 50.
pub fn active_advance() -> u32 {
    static A: OnceLock<u32> = OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_PACE_ADVANCE").ok().and_then(|v| v.parse::<u32>().ok()).map(|v| v.min(16)).unwrap_or(8))
}

/// `FFX_PACE_STATS`: enables the `PACE` line (default 0 = no diagnostic).
pub fn stats_active() -> bool {
    static A: OnceLock<bool> = OnceLock::new();
    *A.get_or_init(|| std::env::var("FFX_PACE_STATS").map(|v| v == "1").unwrap_or(false))
}

/// The only pacing clock of the runtime: 50 VBlanks/s (`crate::vbl_hz()`),
/// independent of `FFX_FPS` (which only concerns the presentation).
static PACER: OnceLock<Mutex<Pacer<ClockReal>>> = OnceLock::new();

/// Single entry point: waits for the deadline of VBlank `index` at `hz` VBlanks/s.
///
/// Called by `lib.rs::pace_vblank` as soon as pacing is required (window,
/// `FFX_PACE=1`, `FFX_PACE_FORCE=1`); in windowless test mode, no call.
pub fn wait_for_vblank(index: u64, hz: f64) {
    let pacer = PACER.get_or_init(|| {
        Mutex::new(
            Pacer::new(ClockReal::new(), spin_active(), stats_active())
                .with_active_wait(cores_enough())
                .with_advance(active_advance()),
        )
    });
    if let Ok(mut p) = pacer.lock() {
        p.wait_for(index, hz);
    }
}

/// Deadline of the next VBlank on the real clock, for the unlimited presentation
/// mode (`FFX_FPS=0`): never exceed the time left to the game.
pub fn next_deadline() -> Option<Instant> {
    PACER.get().and_then(|p| p.lock().ok()).and_then(|p| p.next_deadline())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as Lock};

    /// Simulated clock: `sleep_value` advances time (with an adjustable overshoot,
    /// to reproduce late wake-ups), `yield_now_value` advances by a small step so that the
    /// active wait ends. `advance` allows injecting a large delay.
    #[derive(Clone)]
    pub struct ClockSimulated {
        instant: Arc<Lock<Instant>>,
        /// Overshoot added to each `sleep_value` (late wake-up of `thread::sleep`).
        overrun: Duration,
        /// Time step consumed by one iteration of the active wait.
        spin_step: Duration,
        /// Number of active-wait iterations (test: no spin if late).
        yields: Arc<std::sync::atomic::AtomicU64>,
    }

    impl ClockSimulated {
        pub fn new(overrun: Duration, spin_step: Duration) -> Self {
            Self {
                instant: Arc::new(Lock::new(Instant::now())),
                overrun,
                spin_step,
                yields: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            }
        }

        /// Number of active-wait iterations performed.
        pub fn yields(&self) -> u64 {
            self.yields.load(std::sync::atomic::Ordering::Relaxed)
        }

        /// Artificially advances the clock (slow scene, suspension, etc.).
        pub fn advance(&self, duration: Duration) {
            let mut g = self.instant.lock().unwrap();
            *g += duration;
        }

        pub fn now_simulate(&self) -> Instant {
            *self.instant.lock().unwrap()
        }
    }

    impl Clock for ClockSimulated {
        fn now_value(&self) -> Instant {
            *self.instant.lock().unwrap()
        }

        fn sleep_value(&self, duration: Duration) {
            let mut g = self.instant.lock().unwrap();
            *g += duration + self.overrun;
        }

        fn yield_now_value(&self) {
            self.yields.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut g = self.instant.lock().unwrap();
            *g += self.spin_step;
        }
    }

    /// Absolute deadlines: with a perfect clock (no overshoot), the ends of wait fall
    /// exactly at T0 + index/50 Hz, with no drift.
    #[test]
    fn deadlines_absolute_without_derive() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(),true, false);
        let t0 = clock.now_simulate();
        for i in 0..20 {
            pacer.wait_for(i, 50.0);
        }
        let elapsed_value = clock.now_simulate() - t0;
        // 19 periods have elapsed between index 0 and index 19.
        assert!(elapsed_value >= Duration::from_secs_f64(19.0 / 50.0));
        assert!(elapsed_value < Duration::from_secs_f64(19.0 / 50.0) + Duration::from_millis(1));
        assert_eq!(pacer.realignments(), 0);
    }

    /// A delay of more than two periods resets the origin: a single event counted,
    /// and no burst (the next VBlank does not wait 100 ms).
    #[test]
    fn realignment_after_lag_without_burst() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(),true, false);
        for i in 0..10 {
            pacer.wait_for(i, 50.0);
        }
        assert_eq!(pacer.realignments(), 0);
        // Slow scene: 500 ms = 25 periods of delay.
        clock.advance(Duration::from_millis(500));
        pacer.wait_for(10, 50.0);
        assert_eq!(pacer.realignments(), 1);
        let after = clock.now_simulate();
        // The next VBlank must fall about 20 ms later, not about 520 ms.
        pacer.wait_for(11, 50.0);
        let elapsed_value = clock.now_simulate() - after;
        assert!(elapsed_value >= Duration::from_millis(19));
        assert!(elapsed_value <= Duration::from_millis(21));
        assert_eq!(pacer.realignments(), 1);
        // The resync must never produce a short catch-up interval.
        assert_eq!(pacer.intervals_short(), 0);
    }

    /// A skipped scene: thousands of vertical blanks without waiting must not be waited for afterwards.
    #[test]
    fn skipped_blanks_are_not_waited_for() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(), true, false).with_advance(8);
        for i in 0..10 { pacer.wait_for(i, 50.0); }
        clock.advance(Duration::from_secs(5));
        let before = clock.now_simulate();
        for i in 9000..9010 { pacer.wait_for(i, 50.0); }
        assert!(clock.now_simulate() - before < Duration::from_millis(250));
    }

    /// No drift over 10 000 simulated periods with late wake-ups of 2 ms: the active
    /// wait compensates the sleep overshoot, the gap stays below one period
    /// (and no resync is triggered).
    #[test]
    fn derive_step_on_dix_thousand_periods() {
        let clock = ClockSimulated::new(Duration::from_millis(2), Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(),true, false);
        let t0 = clock.now_simulate();
        for i in 0..10_000 {
            pacer.wait_for(i, 50.0);
        }
        let elapsed_value = clock.now_simulate() - t0;
        let ideal = Duration::from_secs_f64(9_999.0 / 50.0);
        let gap = if elapsed_value > ideal { elapsed_value - ideal } else { ideal - elapsed_value };
        assert!(gap < Duration::from_millis(20), "cumulative gap: {gap:?}");
        assert_eq!(pacer.realignments(), 0);
    }

    /// The historical mode (`FFX_PACE_SPIN=0`) reproduces exactly
    /// `sleep(index/hz - elapsed)` from T0=0: with an initial index of 870,
    /// the first call sleeps 17.4 s and no resync takes place.
    #[test]
    fn mode_history_identical() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(),false, false);
        let t0 = clock.now_simulate();
        pacer.wait_for(870, 50.0);
        assert_eq!(clock.now_simulate() - t0, Duration::from_secs_f64(870.0 / 50.0));
        assert_eq!(pacer.realignments(), 0);
    }

    /// Few cores: `sleep` only, but immediate start at index 870 and a single
    /// resync after 500 ms of delay, without catch-up burst.
    #[test]
    fn without_active_wait_realignment_rest() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(), true, false).with_active_wait(false);
        let t0 = clock.now_simulate();
        pacer.wait_for(870, 50.0);
        assert_eq!(clock.now_simulate(), t0);
        clock.advance(Duration::from_millis(500));
        pacer.wait_for(871, 50.0);
        assert_eq!(pacer.realignments(), 1);
        let after = clock.now_simulate();
        pacer.wait_for(872, 50.0);
        assert_eq!(clock.now_simulate() - after, Duration::from_millis(20));
        assert_eq!(pacer.intervals_short(), 0);
        assert_eq!(clock.yields(), 0);
    }

    /// Mission criterion on simulated clock: whatever `FFX_FPS`, the runtime delivers
    /// 50 VBlanks per simulated second and presents about `FFX_FPS` images;
    /// `FFX_FPS=0` presents the maximum allowed by the machine.
    #[test]
    fn fifty_vblanks_per_second_which_that_either_ffx_fps() {
        for fps in [50u64, 60, 120, 144, 240, 0] {
            let clock = ClockSimulated::new(Duration::from_millis(1), Duration::from_micros(100));
            let mut pacer = Pacer::new(clock.clone(), true, false);
            let mut plan = if fps > 0 {
                Some(crate::presentation::Scheduler::new_value(fps as f64, 50.0))
            } else {
                None
            };
            let t0 = clock.now_simulate();
            let mut images = 0usize;
            for index in 0..50 {
                pacer.wait_for(index, 50.0);
                if let Some(p) = plan.as_mut() {
                    let decision = p.schedule_value();
                    images += usize::from(decision.image_real) + decision.intermediate.len();
                } else {
                    // Unlimited: the real clock gives increasing factors
                    // between two VBlanks (4 simulated frames here).
                    let mut previous = -1.0;
                    for millis in [0u64, 4, 8, 16] {
                        let t = crate::presentation::t_from_clock(
                            Duration::from_millis(millis),
                            Duration::from_millis(20),
                        );
                        assert!(t > previous && t < 1.0, "fps=0 t={t}");
                        previous = t;
                    }
                    images += 4;
                }
            }
            let elapsed_value = clock.now_simulate() - t0;
            // 50 calls only count 49 intervals between the first and the last
            // VBlank (T0 is the deadline of index 0).
            let vbl_per_s = 49.0 / elapsed_value.as_secs_f64();
            assert!(
                (49.5..=50.5).contains(&vbl_per_s),
                "fps={fps} vbl_per_s={vbl_per_s} (elapsed={elapsed_value:?})"
            );
            if fps > 0 {
                assert!((images as i64 - fps as i64).abs() <= 2, "fps={fps} images={images}");
            } else {
                assert!(images > 50, "fps=0 images={images}");
            }
        }
    }

    /// When the VBlank is already late, no active-wait iteration: the CPU stays
    /// available to the game (pass L fix).
    #[test]
    fn none_spin_when_game_is_in_lag() {
        let clock = ClockSimulated::new(Duration::ZERO, Duration::from_micros(100));
        let mut pacer = Pacer::new(clock.clone(), true, false);
        pacer.wait_for(0, 50.0);
        assert_eq!(clock.yields(), 0);
        // 25 ms of delay = more than one 20 ms period.
        clock.advance(Duration::from_millis(25));
        pacer.wait_for(1, 50.0);
        assert_eq!(clock.yields(), 0, "spin must be disabled when late");
        // At the next deadline, the spin resumes (0.3 ms window).
        pacer.wait_for(2, 50.0);
        assert!(clock.yields() > 0);
    }

    /// Pacing is active by default in a window, never in windowless test mode;
    /// `FFX_PACE_FORCE=1` and `FFX_PACE=1` restore it, `FFX_PACE=0`
    /// removes it. `FFX_FPS` plays no part in this decision.
    #[test]
    fn pace_per_default_in_window_only() {
        assert!(pace_required_from(false, None, false));
        assert!(!pace_required_from(false, None, true));
        assert!(pace_required_from(true, None, true));
        assert!(pace_required_from(false, Some("1"), true));
        assert!(!pace_required_from(false, Some("0"), false));
        assert!(pace_required_from(true, Some("0"), true));
    }
}
