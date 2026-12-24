//! Der Zustandsautomat einer Figur: Bedingungen prüfen, wechseln, Oberkörper und Ebenen darüberlegen, Marken melden.
use super::{Moves, events, layer::Live, when::Facts};
use crate::anim::motion::{Drive, Playing, PoseSource, Report, SoleState};
use skald_asset::motion::{BonePose, Spot};
use std::sync::Arc;

/// Weg in den jetzigen Zustand
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Came {
    Start,
    Script,
    /// Aus diesem Zustand über den wievielten Ausweg, `None`: einer, der überall gilt
    Edge {
        from: Option<usize>,
        edge: usize,
    },
}
#[derive(Clone)]
pub struct Machine {
    pub(super) moves: Arc<Moves>,
    pub(super) now: usize,
    pub(super) source: Box<dyn PoseSource>,
    /// Sekunden in diesem Zustand
    pub(super) time: f32,
    pub(super) own: Vec<f32>,
    pub(super) came: Came,
    pub(super) layers: Vec<Live>,
    /// Zahlen des letzten Bildes, zum Erklären
    pub(super) last: Drive,
    /// Von einem Skript gewünschter Zustand
    ask: Option<usize>,
    cut: Option<f32>,
    fired: Vec<String>,
    feet: Option<[SoleState; 2]>,
    parent: Vec<i32>,
    fresh: bool,
}
impl Machine {
    pub fn new(moves: Arc<Moves>) -> Self {
        let source = moves.states[moves.start].enter();
        let parent = skald_asset::motion::Skeleton::human().parent;
        Self {
            now: moves.start,
            source,
            time: 0.0,
            own: moves.params.values().copied().collect(),
            came: Came::Start,
            layers: moves.layers.iter().map(|_| Live::default()).collect(),
            last: Drive::default(),
            ask: None,
            cut: None,
            fired: vec![],
            feet: None,
            parent,
            fresh: true,
            moves,
        }
    }
    pub(super) fn facts(&self) -> Facts<'_> {
        Facts { drive: &self.last, time: self.time, done: self.source.done(), own: &self.own }
    }
    fn next(&mut self, f: &Facts) -> Option<(usize, f32, Came)> {
        if let Some(to) = self.ask.take() {
            return (to != self.now).then_some((to, 0.3, Came::Script));
        }
        let all = &self.moves.always;
        // Ein Ausweg, der überall gilt, führt nicht in den Zustand, in dem sie schon ist
        if let Some(k) = all.iter().position(|e| e.to != self.now && e.when.holds(f)) {
            return Some((all[k].to, all[k].fade, Came::Edge { from: None, edge: k }));
        }
        let own = &self.moves.states[self.now].to;
        let k = own.iter().position(|e| e.when.holds(f))?;
        Some((own[k].to, own[k].fade, Came::Edge { from: Some(self.now), edge: k }))
    }
    fn go(&mut self, to: usize, fade: f32, came: Came, d: &Drive) {
        let mut new = self.moves.states[to].enter();
        let group = |s: usize| self.moves.states[s].sync.as_ref();
        if group(to).is_some() && group(to) == group(self.now) {
            if let Some(p) = self.source.phase() {
                new.set_phase(p);
            }
        } else if !self.source.resting() {
            // Die alte Bewegung noch ein Bild weiter: So weiß die neue auch, wie schnell sich alles bewegt
            let (mut a, mut b) = (BonePose::default(), BonePose::default());
            self.source.pose(&mut a);
            let way = self.source.step(d);
            self.source.pose(&mut b);
            new.pick_up(&a, &b, way, d.dt);
        }
        (self.now, self.time, self.came, self.cut) = (to, 0.0, came, Some(fade));
        self.source = new;
        self.feet = None;
    }
}
impl PoseSource for Machine {
    fn step(&mut self, d: &Drive) -> Spot {
        self.cut = None;
        self.time += d.dt;
        self.last = *d;
        let own = std::mem::take(&mut self.own);
        let mut f = Facts { drive: d, time: self.time, done: self.source.done(), own: &own };
        if let Some((to, fade, came)) = self.next(&f) {
            self.go(to, fade, came, d);
            (f.time, f.done) = (0.0, false);
        }
        self.source.aim_at(&f);
        let way = self.source.step(d);
        self.cut = match (self.cut, self.source.cut()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let feet = self.source.feet();
        if let Some(p) = self.source.playing() {
            events::passed(&p, &self.moves.cues, self.feet, feet, &mut self.fired);
        }
        self.feet = feet;
        if !self.layers.is_empty() {
            let phase = self.source.phase();
            for (x, l) in self.layers.iter_mut().zip(&self.moves.layers) {
                x.step(l, d, &f, phase, self.fresh);
            }
        }
        self.own = own;
        self.fresh = false;
        way
    }
    fn pose(&self, out: &mut BonePose) {
        self.source.pose(out);
        if let Some((c, w)) = &self.moves.states[self.now].upper {
            let mut p = BonePose::default();
            c.sample(self.time.rem_euclid(c.len().max(0.01)), &mut p);
            c.mask.lay(out, &p, *w, &self.parent);
        }
    }
    fn over(&self, out: &mut BonePose, spare: &mut BonePose) {
        for (x, l) in self.layers.iter().zip(&self.moves.layers) {
            x.lay(l, out, spare, &self.parent);
        }
    }
    fn cut(&self) -> Option<f32> {
        self.cut
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        self.feet
    }
    fn may_drift(&self) -> bool {
        self.source.may_drift()
    }
    fn grip(&self) -> f32 {
        self.moves.states[self.now].upper.as_ref().map_or(0.0, |(c, w)| c.two * w)
    }
    fn resting(&self) -> bool {
        self.source.resting()
    }
    fn done(&self) -> bool {
        self.source.done()
    }
    fn playing(&self) -> Option<Playing<'_>> {
        self.source.playing()
    }
    fn alone(&self) -> bool {
        let upper = self.moves.states[self.now].upper.is_some();
        !upper && self.source.alone() && self.layers.iter().all(|l| l.w <= 0.02)
    }
    fn phase(&self) -> Option<f32> {
        self.source.phase()
    }
    fn pick_up(&mut self, a: &BonePose, b: &BonePose, way: Spot, dt: f32) {
        self.source.pick_up(a, b, way, dt);
    }
    fn fired(&mut self, out: &mut Vec<String>) {
        out.append(&mut self.fired);
    }
    fn enter(&mut self, state: &str) -> bool {
        let to = self.moves.states.iter().position(|s| s.name == state);
        self.ask = to.or(self.ask);
        to.is_some()
    }
    fn set(&mut self, name: &str, v: f32) -> bool {
        let k = self.moves.params.keys().position(|k| k == name);
        k.map(|k| self.own[k] = v).is_some()
    }
    fn report(&self) -> Report {
        Report { state: self.moves.states[self.now].name.clone(), ..self.source.report() }
    }
    fn graph(&self) -> Option<serde_json::Value> {
        Some(self.moves.graph(Some(&self.facts())))
    }
    fn explain(&self) -> serde_json::Value {
        super::explain::now(self)
    }
}
