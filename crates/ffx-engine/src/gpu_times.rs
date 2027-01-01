//! Trials only (`FFX_GPU_TIMES=1`): how long the graphics card spends on each part of a picture. The parts are bounded by marks; now
//! and then one picture is measured and read back later, without waiting for the card. Averages go to the log as `GPUTIME` lines.
use crate::Engine;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};

const MARKS: u32 = 32;
/// Pictures averaged on one line of the log.
const AVERAGED: u32 = 40;
/// What the card must know for it.
pub(crate) const FEATURES: wgpu::Features = wgpu::Features::TIMESTAMP_QUERY.union(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS);
pub(crate) fn wanted() -> bool { std::env::var_os("FFX_GPU_TIMES").is_some() }

struct Pending { buffer: wgpu::Buffer, names: Vec<&'static str>, ready: Arc<AtomicBool> }
#[derive(Default)]
struct State { names: Vec<&'static str>, pending: Option<Pending>, sums: Vec<(&'static str, f64)>, pictures: u32 }
pub(crate) struct GpuTimes { set: wgpu::QuerySet, resolved: wgpu::Buffer, state: Mutex<State> }

impl GpuTimes {
    pub(crate) fn new(d: &wgpu::Device) -> GpuTimes {
        GpuTimes { set: d.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: MARKS }),
            resolved: d.create_buffer(&wgpu::BufferDescriptor { label: None, size: 8 * MARKS as u64, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false }),
            state: Default::default() }
    }
}

/// Adds to each name the time since the mark before it.
fn add(sums: &mut Vec<(&'static str, f64)>, names: &[&'static str], ticks: &[u64], period: f64) {
    for (name, t) in names.iter().zip(ticks).skip(1).zip(ticks).map(|((n, b), a)| (*n, b.saturating_sub(*a) as f64 * period / 1e6)) {
        match sums.iter_mut().find(|s| s.0 == name) { Some(s) => s.1 += t, None => sums.push((name, t)) }
    }
}

impl Engine {
    /// End of the part `name`. The first mark of a picture only starts the clock.
    pub fn mark(&self, name: &'static str) {
        let Some(t) = &self.times else { return };
        let mut s = t.state.lock().unwrap();
        if s.pending.is_some() || s.names.len() >= MARKS as usize { return; }
        let mut e = self.device.create_command_encoder(&Default::default());
        e.write_timestamp(&t.set, s.names.len() as u32);
        self.file.submit([e.finish()]);
        s.names.push(name);
    }

    /// The picture is finished: its marks are read as soon as the card has gone past them.
    pub fn marks_end(&self) {
        let Some(t) = &self.times else { return };
        let mut s = t.state.lock().unwrap();
        if let Some(p) = s.pending.take_if(|p| p.ready.load(Ordering::Acquire)) {
            let ticks: Vec<u64> = p.buffer.slice(..).get_mapped_range().chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
            add(&mut s.sums, &p.names, &ticks, self.file.get_timestamp_period() as f64);
            s.pictures += 1;
            if s.pictures == AVERAGED {
                let sums = std::mem::take(&mut s.sums);
                let parts: Vec<String> = sums.iter().map(|(n, v)| format!("{n}={:.2}", v / AVERAGED as f64)).collect();
                eprintln!("GPUTIME total={:.2} {}", sums.iter().map(|v| v.1).sum::<f64>() / AVERAGED as f64, parts.join(" "));
                s.pictures = 0;
            }
        }
        let names = std::mem::take(&mut s.names);
        if s.pending.is_some() || names.len() < 2 { return; }
        let size = 8 * names.len() as u64;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.resolve_query_set(&t.set, 0..names.len() as u32, &t.resolved, 0);
        e.copy_buffer_to_buffer(&t.resolved, 0, &buffer, 0, size);
        self.file.submit([e.finish()]);
        let ready = Arc::new(AtomicBool::new(false));
        let told = ready.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| told.store(r.is_ok(), Ordering::Release));
        s.pending = Some(Pending { buffer, names, ready });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parts_between_marks() {
        let mut s = Vec::new();
        for _ in 0..2 { super::add(&mut s, &["start", "a", "b", "a"], &[10, 1_000_010, 3_000_010, 3_500_010], 1.0); }
        assert_eq!(s, [("a", 3.0), ("b", 4.0)]);
    }
}
