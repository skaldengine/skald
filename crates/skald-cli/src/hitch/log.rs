//! Jedes Bild mit seinen Zeiten: Grundlage für `--bench` und die Suche nach Rucklern.
use crate::session::Session;
use skald_gpu::{FRAMES, Hold};
use skald_work::Part;
use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

/// Abschnitt, in dem der Prozessor auf die Karte wartet. Das ist keine Arbeit
pub const WAIT: &str = "wait for the card";

/// Ein Bild, alle Zeiten in ms
#[derive(Clone)]
pub struct Frame {
    /// Als seine Arbeit begann
    pub at: Instant,
    pub real: f32,
    /// Skript, Physik und Animation
    pub step: f32,
    /// Bild vorbereiten, ohne Abschicken und Warten
    pub draw: f32,
    /// Warten auf Karte, Treiber und Bildschirm
    pub wait: f32,
    pub gpu: f32,
    pub hold: Hold,
    pub scale: f32,
    /// Spielzeit und Szene
    pub time: f32,
    pub scene: String,
    pub passes: Vec<(String, f32)>,
    /// Arbeit des Prozessors: `step` oder `draw`, Abschnitt darin, Zeit ohne seine Teile
    pub parts: Vec<(&'static str, &'static str, f32)>,
    /// Bild der Aufzeichnung
    pub replay: usize,
}
#[derive(Default)]
pub struct Log {
    pub frames: VecDeque<Frame>,
}
impl Log {
    /// `real`: Abstand zum vorigen Bild. Er enthält dessen Arbeit
    pub fn push(&mut self, s: &Session, real: f32) {
        // Die Zeiten der Karte kommen erst, wenn das Bild fertig ist
        let passes = s.e.timings();
        if let Some(f) = self.frames.len().checked_sub(FRAMES).and_then(|k| self.frames.get_mut(k)) {
            f.gpu = s.e.gpu_ms();
            f.passes = passes;
        }
        let hold = s.e.gpu.hold();
        if let Some(f) = self.frames.back_mut() {
            f.real = real;
            f.wait += hold.wait();
            f.hold = Hold { queue: f.hold.queue, ..hold };
        }
        let w = s.e.game.world.borrow();
        self.frames.push_back(Frame {
            at: Instant::now(),
            real: 0.0,
            step: s.spent[0],
            draw: s.spent[1],
            wait: s.spent[2],
            gpu: 0.0,
            hold: Hold { queue: hold.queue, ..Hold::default() },
            scale: s.scale,
            time: w.time as f32,
            scene: w.scene_name.clone(),
            passes: vec![],
            parts: parts(s.work.last()),
            replay: s.e.game.replay.frames.len(),
        });
    }
    /// Nur die letzten Sekunden behalten
    pub fn trim(&mut self, seconds: f32) {
        let mut sum: f32 = self.frames.iter().map(|f| f.real).sum();
        while sum > seconds * 1000.0 && self.frames.len() > 60 {
            sum -= self.frames.pop_front().map_or(0.0, |f| f.real);
        }
    }
    /// Das jüngste Bild, von dem alle Zeiten feststehen
    pub fn settled(&self) -> Option<usize> {
        self.frames.len().checked_sub(FRAMES + 1)
    }
}

/// Abschnitte eines Bildes, die der Rede wert sind
fn parts(all: &[Part]) -> Vec<(&'static str, &'static str, f32)> {
    let mut top = "";
    let mut out = Vec::with_capacity(16);
    for p in all.iter().filter(|p| p.depth > 0) {
        if p.depth == 1 {
            top = p.name;
        }
        if p.own_ms > 0.05 && p.name != WAIT {
            out.push((top, p.name, p.own_ms));
        }
    }
    out
}
/// Abschnitte des Prozessors, die länger brauchten als in den Bildern davor
pub fn longer(f: &Frame, before: &[&Frame], top: &str, least: f32) -> Vec<(&'static str, f32)> {
    let of = |f: &Frame, name: &str| f.parts.iter().filter(|p| p.0 == top && p.1 == name).map(|p| p.2).sum::<f32>();
    let more = |p: &(&str, &'static str, f32)| (p.1, p.2 - median(before.iter().map(|b| of(b, p.1))));
    let mut v: Vec<_> = f.parts.iter().filter(|p| p.0 == top).map(more).filter(|p| p.1 > least).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}

/// Mittlerer Wert, unbeeindruckt von Ausreißern
pub fn median(v: impl Iterator<Item = f32>) -> f32 {
    let mut v: Vec<f32> = v.collect();
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}
/// Übliche Zeit je Abschnitt der Karte
pub fn usual<'a>(all: impl Iterator<Item = &'a Frame>) -> HashMap<&'a str, f32> {
    let mut m = HashMap::<&str, Vec<f32>>::new();
    for (n, t) in all.flat_map(|f| &f.passes) {
        m.entry(n).or_default().push(*t);
    }
    m.into_iter().map(|(n, v)| (n, median(v.into_iter()))).collect()
}
/// Abschnitte, die in diesem Bild länger brauchten als sonst, der schlimmste zuerst
pub fn slower<'a>(f: &'a Frame, usual: &HashMap<&str, f32>, least: f32) -> Vec<(&'a str, f32)> {
    let mut more: Vec<_> = f
        .passes
        .iter()
        .map(|(n, t)| (n.as_str(), t - usual.get(n.as_str()).unwrap_or(&0.0)))
        .filter(|p| p.1 > least)
        .collect();
    more.sort_by(|a, b| b.1.total_cmp(&a.1));
    more
}
