//! Der Zustandsautomat einer Figur: Bedingungen prüfen, wechseln, den Oberkörper darüberlegen.
use super::{Moves, when::Facts};
use crate::anim::motion::{Drive, PoseSource, Report, SoleState};
use skald_asset::motion::{BonePose, Spot};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone)]
pub struct Machine {
    moves: Arc<Moves>,
    now: usize,
    source: Box<dyn PoseSource>,
    /// Sekunden in diesem Zustand
    time: f32,
    own: BTreeMap<String, f32>,
    /// Von einem Skript gewünschter Zustand
    ask: Option<usize>,
    cut: Option<f32>,
    parent: Vec<i32>,
}
impl Machine {
    pub fn new(moves: Arc<Moves>) -> Self {
        let source = moves.states[moves.start].enter();
        let parent = skald_asset::motion::Skeleton::human().parent;
        Self { now: moves.start, source, time: 0.0, own: moves.params.clone(), ask: None, cut: None, parent, moves }
    }
    fn go(&mut self, to: usize, fade: f32) {
        (self.now, self.time, self.cut) = (to, 0.0, Some(fade));
        self.source = self.moves.states[to].enter();
    }
}
impl PoseSource for Machine {
    fn step(&mut self, d: &Drive) -> Spot {
        self.cut = None;
        self.time += d.dt;
        let f = Facts { drive: d, time: self.time, done: self.source.done(), own: &self.own };
        self.source.aim_at(&f);
        let next = match self.ask.take() {
            Some(to) => (to != self.now).then_some((to, 0.3)),
            None => self.moves.states[self.now].to.iter().find(|e| e.1.holds(&f)).map(|e| (e.0, e.2)),
        };
        if let Some((to, fade)) = next {
            self.go(to, fade);
        }
        let way = self.source.step(d);
        self.cut = match (self.cut, self.source.cut()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        way
    }
    fn pose(&self, out: &mut BonePose) {
        self.source.pose(out);
        if let Some((c, w)) = &self.moves.states[self.now].upper {
            let mut p = BonePose::default();
            c.sample(self.time.rem_euclid(c.len()), &mut p);
            c.mask.lay(out, &p, *w, &self.parent);
        }
    }
    fn cut(&self) -> Option<f32> {
        self.cut
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        self.source.feet()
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
    fn enter(&mut self, state: &str) -> bool {
        let to = self.moves.states.iter().position(|s| s.name == state);
        self.ask = to.or(self.ask);
        to.is_some()
    }
    fn set(&mut self, name: &str, v: f32) -> bool {
        self.own.get_mut(name).map(|x| *x = v).is_some()
    }
    fn report(&self) -> Report {
        Report { state: self.moves.states[self.now].name.clone(), ..self.source.report() }
    }
}
