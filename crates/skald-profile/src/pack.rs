use crate::{Cause, Drawn, Event, Frame, Garbage, Kept, Line, Memory, Pass, Search, Section, Tape};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const FORMAT: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    pub game: String,
    pub machine: String,
    pub card: String,
    pub target_ms: f32,
    pub steps_only: bool,
    pub frames: Vec<Frame>,
    pub stutters: Vec<Kept>,
}
#[derive(Serialize, Deserialize)]
struct Packed {
    skald_profile: u32,
    game: String,
    machine: String,
    card: String,
    target_ms: f32,
    steps_only: bool,
    names: Vec<String>,
    frames: Vec<PackedFrame>,
    stutters: Vec<PackedKept>,
}
#[derive(Serialize, Deserialize)]
struct PackedFrame {
    nr: u64,
    at: f64,
    ms: f32,
    time: f32,
    scene: usize,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rests: bool,
    sections: Vec<(usize, u8, u32, f32, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<(usize, usize, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    searches: Vec<(usize, usize, u32, u32, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    passes: Vec<(usize, f32)>,
    card_ms: f32,
    memory: [u64; 6],
    drawn: [u32; 5],
    garbage: [u64; 2],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    events: Vec<(usize, String, f32, f32, u64)>,
}
#[derive(Serialize, Deserialize)]
struct PackedKept {
    frame: PackedFrame,
    usual_ms: f32,
    causes: Vec<PackedCause>,
}
#[derive(Serialize, Deserialize)]
struct PackedCause {
    id: usize,
    ms: f32,
    text: String,
    help: String,
    at: Option<usize>,
}

impl Recording {
    pub fn of(tape: &Tape, last: usize) -> Self {
        let skip = tape.frames.len().saturating_sub(last);
        let (frames, stutters) =
            (tape.frames.range(skip..).cloned().collect(), tape.stutters.iter().cloned().collect());
        Self { frames, stutters, ..Self::default() }
    }
    pub fn text(&self) -> Result<String> {
        let mut names = Names::default();
        let frames = self.frames.iter().map(|f| names.frame(f)).collect();
        let stutters = self.stutters.iter().map(|k| names.kept(k)).collect();
        let packed = Packed {
            skald_profile: FORMAT,
            game: self.game.clone(),
            machine: self.machine.clone(),
            card: self.card.clone(),
            target_ms: self.target_ms,
            steps_only: self.steps_only,
            names: names.all.iter().map(|n| n.to_string()).collect(),
            frames,
            stutters,
        };
        Ok(serde_json::to_string(&packed)?)
    }
    pub fn parse(text: &str) -> Result<Self> {
        #[derive(Deserialize)]
        struct Head {
            skald_profile: Option<u32>,
        }
        const FOREIGN: &str = "This file is no recording of skald perf record";
        let head: Head = serde_json::from_str(text).context(FOREIGN)?;
        let format = head.skald_profile.context(FOREIGN)?;
        ensure!(format <= FORMAT, "This recording was made by a newer Skald. Open it with that version");
        let p: Packed = serde_json::from_str(text).context("This recording is damaged. Record it again")?;
        let read = Read(p.names.iter().map(|n| skald_work::name(n)).collect());
        Ok(Self {
            frames: p.frames.into_iter().map(|f| read.frame(f)).collect::<Result<_>>()?,
            stutters: p.stutters.into_iter().map(|k| read.kept(k)).collect::<Result<_>>()?,
            game: p.game,
            machine: p.machine,
            card: p.card,
            target_ms: p.target_ms,
            steps_only: p.steps_only,
        })
    }
}

fn round(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}
#[derive(Default)]
struct Names {
    all: Vec<&'static str>,
    places: HashMap<&'static str, usize>,
}
impl Names {
    fn put(&mut self, name: &'static str) -> usize {
        *self.places.entry(name).or_insert_with(|| {
            self.all.push(name);
            self.all.len() - 1
        })
    }
    fn frame(&mut self, f: &Frame) -> PackedFrame {
        let (m, d) = (&f.memory, &f.drawn);
        PackedFrame {
            nr: f.nr,
            at: (f.at * 1e6).round() / 1e6,
            ms: round(f.ms),
            time: round(f.time),
            scene: self.put(f.scene),
            rests: f.rests,
            sections: f.sections.iter().map(|s| self.section(s)).collect(),
            lines: f.lines.iter().map(|l| (self.put(l.at), self.put(l.function), round(l.ms))).collect(),
            searches: f.searches.iter().map(|s| self.search(s)).collect(),
            passes: f.passes.iter().map(|p| (self.put(p.name), round(p.ms))).collect(),
            card_ms: round(f.card_ms),
            memory: [m.textures, m.models, m.sounds, m.scripts, m.card, m.program],
            drawn: [d.things, d.copies, d.clusters, d.triangles, d.lamps],
            garbage: [f.garbage.made, f.garbage.freed],
            events: f.events.iter().map(|e| self.event(e)).collect(),
        }
    }
    fn section(&mut self, s: &Section) -> (usize, u8, u32, f32, f32) {
        (self.put(s.name), s.depth, s.calls, round(s.ms), round(s.own_ms))
    }
    fn search(&mut self, s: &Search) -> (usize, usize, u32, u32, f32) {
        (self.put(s.at), self.put(s.call), s.calls, s.things, round(s.ms))
    }
    fn event(&mut self, e: &Event) -> (usize, String, f32, f32, u64) {
        (self.put(e.kind), e.what.clone(), round(e.from), round(e.ms), e.bytes)
    }
    fn kept(&mut self, k: &Kept) -> PackedKept {
        let one = |c: &Cause| PackedCause {
            id: self.put(c.id),
            ms: round(c.ms),
            text: c.text.clone(),
            help: c.help.clone(),
            at: c.at.map(|a| self.put(a)),
        };
        let causes = k.causes.iter().map(one).collect();
        PackedKept { frame: self.frame(&k.frame), usual_ms: round(k.usual_ms), causes }
    }
}
struct Read(Vec<&'static str>);
impl Read {
    fn name(&self, k: usize) -> Result<&'static str> {
        self.0.get(k).copied().context("This recording is damaged: a name is missing. Record it again")
    }
    fn frame(&self, f: PackedFrame) -> Result<Frame> {
        let section = |(n, depth, calls, ms, own_ms)| Ok(Section { name: self.name(n)?, depth, calls, ms, own_ms });
        let line = |(at, function, ms)| Ok(Line { at: self.name(at)?, function: self.name(function)?, ms });
        let search = |(at, call, calls, things, ms)| {
            Ok(Search { at: self.name(at)?, call: self.name(call)?, calls, things, ms })
        };
        let event = |(kind, what, from, ms, bytes)| Ok(Event { kind: self.name(kind)?, what, from, ms, bytes });
        let [textures, models, sounds, scripts, card, program] = f.memory;
        let [things, copies, clusters, triangles, lamps] = f.drawn;
        Ok(Frame {
            nr: f.nr,
            at: f.at,
            ms: f.ms,
            time: f.time,
            scene: self.name(f.scene)?,
            rests: f.rests,
            sections: f.sections.into_iter().map(section).collect::<Result<_>>()?,
            lines: f.lines.into_iter().map(line).collect::<Result<_>>()?,
            searches: f.searches.into_iter().map(search).collect::<Result<_>>()?,
            passes: f.passes.into_iter().map(|(n, ms)| Ok(Pass { name: self.name(n)?, ms })).collect::<Result<_>>()?,
            card_ms: f.card_ms,
            memory: Memory { textures, models, sounds, scripts, card, program },
            drawn: Drawn { things, copies, clusters, triangles, lamps },
            garbage: Garbage { made: f.garbage[0], freed: f.garbage[1] },
            events: f.events.into_iter().map(event).collect::<Result<_>>()?,
        })
    }
    fn kept(&self, k: PackedKept) -> Result<Kept> {
        let one = |c: PackedCause| {
            let at = c.at.map(|a| self.name(a)).transpose()?;
            Ok(Cause { id: self.name(c.id)?, ms: c.ms, text: c.text, help: c.help, at })
        };
        let causes = k.causes.into_iter().map(one).collect::<Result<_>>()?;
        Ok(Kept { frame: self.frame(k.frame)?, usual_ms: k.usual_ms, causes })
    }
}
