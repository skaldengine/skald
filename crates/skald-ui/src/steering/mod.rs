mod bot;
mod measured;

use crate::{
    input::{
        Force, Input,
        steer::steering,
        wheel::{Goal, Learn, Order, Part, Reading, Rig, Wheels, Word},
    },
    settings::{Desk, Pulls, Settings},
};
pub use bot::{BotWheel, Invented, Model};

use measured::keep;
use skald_work::Instant;
use std::sync::Arc;

const STEERS: f32 = 0.3;
const STALE: f64 = 0.1;
const LONGEST: f64 = 30.0;
const TURNED: f32 = 5.0;
const HERE: &str = "wheel";
const FLIP: &str = "steering.force_flip";

pub struct Steering {
    hub: Option<Wheels>,
    asked: bool,
    begun: Instant,
    pub rig: Rig,
    pub used: bool,
    seen: f32,
    others: bool,
    goal: Option<Goal>,
    learn: Option<Learn>,
    since: Option<f64>,
    force: Option<(Force, f64)>,
}
impl Default for Steering {
    fn default() -> Self {
        Self {
            hub: None,
            asked: false,
            begun: Instant::now(),
            rig: Rig::default(),
            used: false,
            seen: 0.0,
            others: false,
            goal: None,
            learn: None,
            since: None,
            force: None,
        }
    }
}
impl Steering {
    pub fn with(hub: Wheels) -> Self {
        Self { hub: Some(hub), asked: true, ..Self::default() }
    }
    pub fn open(&mut self) {
        if !self.asked {
            (self.asked, self.hub) = (true, Wheels::open());
        }
    }
    pub fn wait(&self, secs: f64) {
        self.hub.iter().for_each(|h| h.wait(secs));
    }
    pub fn look(&self) {
        self.hub.iter().for_each(Wheels::look);
    }
    pub fn clock(&self) -> f64 {
        self.hub.as_ref().map_or(0.0, Wheels::now)
    }
    fn now(&self) -> f64 {
        let told = self.hub.as_ref().and_then(Wheels::told);
        told.unwrap_or_else(|| self.begun.elapsed().as_secs_f64())
    }
    pub fn claims(&self, vendor: Option<u16>, product: Option<u16>) -> bool {
        self.rig.parts().iter().any(|p| (Some(p.found.vendor), Some(p.found.product)) == (vendor, product))
    }
    pub fn name(&self) -> String {
        self.rig.main().map(|p| p.found.name.clone()).unwrap_or_default()
    }
    pub fn let_go(&mut self) {
        let now = self.now();
        self.rig.let_go(now);
        self.force = None;
        if let Some(h) = &self.hub {
            h.let_go();
        }
    }
    pub fn serve(&mut self, d: &mut Desk) {
        let here = self.rig.main().is_some();
        if d.machine.can.contains(HERE) != here {
            let can = &mut Arc::make_mut(&mut d.machine).can;
            if here {
                can.insert(HERE.into())
            } else {
                can.remove(HERE)
            };
        }
        d.wheel = self.name();
        if let Some(p) = self.rig.main().filter(|p| p.found.id != d.settings.saved.wheel) {
            d.settings.saved.wheel = p.found.id.clone();
        }
        self.study(d);
        self.push(d);
        d.reading = self.reading();
        let pulls = |p: &Part| Pulls::of(d.settings.tune().flip.or(d.settings.profile(&p.found.id).flip));
        d.pulls = self.rig.main().filter(|p| p.found.force).map(pulls);
    }
    fn study(&mut self, d: &mut Desk) {
        let now = self.now();
        if self.goal != d.learn {
            self.goal = d.learn;
            self.learn = self.goal.filter(|g| *g != Goal::Force).map(|g| Learn::new(g, &self.rig, now));
        }
        let Some(l) = self.learn.as_mut().and_then(|l| l.step(&self.rig, now)) else { return };
        let name = self.rig.parts().iter().find(|p| p.found.id == l.id).map(|p| p.found.name.clone());
        keep(d, &l, name.unwrap_or_default());
        (d.learn, d.learned, self.goal, self.learn) = (None, self.goal, None, None);
    }
    fn reading(&self) -> Option<Reading> {
        if self.goal != Some(Goal::Force) {
            return self.learn.as_ref()?.reading(&self.rig, self.now());
        }
        let p = self.rig.main()?;
        let h = p.helm()?;
        let (id, value) = (p.found.id.clone(), *p.raw.axes.get(h.axis)?);
        Some(Reading { id, axis: h.axis, from: (h.left + h.right) * 0.5, value, progress: None })
    }
    fn push(&mut self, d: &mut Desk) {
        let now = self.now();
        if let Some(f) = std::mem::take(&mut d.force).into_iter().flatten().next() {
            self.force = Some((f, now));
        }
        if self.rig.main().is_none() {
            d.no_force();
        }
        let Some(h) = &self.hub else { return };
        for (id, word) in h.words() {
            let name = self.rig.parts().iter().find(|p| p.found.id == id).map(|p| p.found.name.clone());
            hear(d, &id, name.unwrap_or_default(), word);
        }
        let t = d.settings.tune();
        let main = self.rig.main().and_then(|p| Some((p, p.helm()?)));
        let order = |force: Force, test: bool| {
            let (p, helm) = main?;
            let flip = t.flip.or(p.profile.flip);
            Some(Order { id: p.found.id.clone(), force, strength: t.strength, helm, flip, test })
        };
        self.since = (d.learn == Some(Goal::Force)).then(|| self.since.unwrap_or(now));
        if let Some(since) = self.since {
            if now - since > LONGEST {
                h.let_go();
                return missed(d);
            }
            match order(Force::NONE, true).filter(|_| t.strength > 0.0 && main.is_some_and(|m| m.0.found.force)) {
                Some(o) => h.ask(o),
                None => {
                    h.let_go();
                    (d.learn, d.learned) = (None, Some(Goal::Force));
                }
            }
            return;
        }
        let wanted = self.force.filter(|f| now - f.1 < STALE && self.rig.in_hand());
        let free = !d.seized && self.learn.is_none();
        match wanted.filter(|_| free).and_then(|f| order(f.0, false)) {
            Some(o) => h.ask(o),
            None => h.let_go(),
        }
    }
    pub fn poll(&mut self, s: &Settings, apart: bool) {
        self.used = false;
        let Some(h) = &self.hub else { return };
        let devices = h.devices();
        if devices.is_empty() && !self.rig.here() {
            return;
        }
        let (now, held) = (self.now(), self.rig.in_hand());
        self.rig.see(&devices, self.others && !apart, now);
        let (at, holds) = (self.rig.degrees().unwrap_or(0.0), self.rig.in_hand());
        let turned = holds && (!held || (at - self.seen).abs() > TURNED) && self.goal != Some(Goal::Force);
        self.used = turned || self.rig.fresh().is_some();
        if self.used || !holds {
            self.seen = at;
        }
        self.rig.dress(|f| (s.profile(&f.id), s.tune()));
    }
    pub fn steer(&mut self, i: &mut Input) {
        self.others = i.mv.x.abs() > STEERS;
        if !self.others || i.seats.is_some() {
            (i.steer, i.steer_turn) = steering(&self.rig);
            i.mv.x = i.steer.unwrap_or(i.mv.x);
        }
    }
}
fn missed(d: &mut Desk) {
    log::info!("The direction of the force of the steering wheel was not found out");
    if d.learn == Some(Goal::Force) {
        (d.learn, d.learned, d.missed) = (None, Some(Goal::Force), true);
    }
}
fn hear(d: &mut Desk, id: &str, name: String, word: Word) {
    let flip = match word {
        Word::Measured(flip) => {
            log::info!(
                "The direction of the force of '{name}' is known now: {}",
                if flip { "reversed" } else { "normal" }
            );
            flip
        }
        Word::Turned(flip) => {
            log::warn!("'{name}' pulled away from the middle, so the direction of its force was turned round");
            flip
        }
        Word::Unsure => return missed(d),
        Word::Off => {
            log::warn!(
                "'{name}' keeps pulling the wrong way and gets no more force. Calibrate it in the page for keys"
            );
            return;
        }
    };
    let s = &mut d.settings.saved;
    s.values.remove(FLIP);
    let own = s.devices.entry(id.into()).or_default();
    own.values.remove(FLIP);
    own.profile.flip = Some(flip);
    if !name.is_empty() {
        own.name = name;
    }
    if d.learn == Some(Goal::Force) {
        (d.learn, d.learned) = (None, Some(Goal::Force));
    }
}
