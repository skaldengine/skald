mod ear;
#[cfg(feature = "dev")]
pub mod file;
#[cfg(feature = "dev")]
pub mod steps;

use crate::{engine::Engine, perf, session::Session};
use ear::Ear;
use skald_gpu::{FRAMES, marks_since};
use skald_profile::{Drawn, KEEP, Memory, Pass, Recording, Rule, Tape};
use skald_work::Part;
use std::time::Instant;

const SOMETIMES: u32 = 16;
const PAGE: u64 = 128 << 10;

pub struct Recorder {
    pub tape: Tape,
    ear: Ear,
    zero: Instant,
    seen: Instant,
    begun: Option<Instant>,
    memory: Memory,
    looks: u32,
}
impl Default for Recorder {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            tape: Tape::new(Rule::PICTURES, KEEP),
            ear: Ear::default(),
            zero: now,
            seen: now,
            begun: None,
            memory: Memory::default(),
            looks: 0,
        }
    }
}
fn ms(from: Instant, to: Instant) -> f32 {
    to.saturating_duration_since(from).as_secs_f32() * 1000.0
}
impl Recorder {
    pub fn begin(&mut self, now: Instant) {
        if let (Some(t), Some(f)) = (self.begun, self.tape.back(0)) {
            f.ms = ms(t, now);
        }
        self.begun = Some(now);
    }
    pub fn rest(&mut self) {
        self.begun = None;
        self.tape.rest();
    }
    #[cfg(feature = "dev")]
    pub fn fresh(&mut self) {
        self.tape.clear();
        self.rest();
    }
    pub fn look(&mut self, e: &Engine) {
        if self.looks.is_multiple_of(SOMETIMES) {
            self.memory = memory(e);
        }
        self.looks = self.looks.wrapping_add(1);
        let (c, [.., lamps]) = (e.r.stats, e.r.lamp_counts());
        if let Some(f) = self.tape.back(0) {
            let things = f.drawn.things;
            f.drawn = Drawn { things, copies: c.copies, clusters: c.clusters, triangles: c.tris, lamps };
        }
    }
    pub fn end(&mut self, e: &Engine, parts: &[Part]) {
        let Some(begun) = self.begun else { return };
        if let Some(f) = self.tape.back(FRAMES - 1) {
            let pass = |(n, ms): &(String, f32)| Pass { name: skald_work::name(n), ms: *ms };
            f.passes.clear();
            f.passes.extend(e.gpu.timings.lock().iter().map(pass));
            f.card_ms = e.gpu_ms();
        }
        let f = self.tape.open();
        f.at = begun.saturating_duration_since(self.zero).as_secs_f64();
        f.ms = ms(begun, Instant::now());
        f.take(parts);
        (f.memory, f.drawn.things) = (self.memory, e.aside.things);
        self.ear.note(&e.game, f);
        self.marks();
        self.tape.judge(FRAMES);
    }
    fn marks(&mut self) {
        let from = self.seen;
        for m in marks_since(from).into_iter().filter(|m| m.end > from) {
            self.seen = self.seen.max(m.end);
            let end = m.end.saturating_duration_since(self.zero).as_secs_f64();
            self.tape.event(m.kind, &m.what, end, m.ms, m.bytes);
        }
    }
}
fn memory(e: &Engine) -> Memory {
    let s = e.r.res.streaming();
    Memory {
        textures: e.r.res.sets.values().map(|t| t.bytes).sum(),
        models: s.used as u64 * PAGE + s.ray_bytes,
        sounds: e.audio.as_ref().map_or(0, |a| a.bytes()),
        scripts: 0,
        card: e.gpu.memory().0,
        program: skald_work::ram().private,
    }
}
impl Session {
    pub fn rest(&mut self) {
        self.record.iter_mut().for_each(Recorder::rest);
    }
    pub fn recording(&self, last: usize) -> Option<Recording> {
        let r = self.record.as_ref()?;
        Some(Recording {
            game: self.e.a.name().into(),
            machine: perf::machine(),
            card: self.e.gpu.limits.name.clone(),
            target_ms: self.budget(),
            ..Recording::of(&r.tape, last)
        })
    }
}
