use skald_core::{
    input::{
        Force, Input,
        steer::steering,
        wheel::{Goal, Learn, Order, Part, Rig, Wheels, Word},
    },
    settings::{Desk, Pulls, Settings, Val},
};
use std::{sync::Arc, time::Instant};

const STEERS: f32 = 0.3;
const STALE: f64 = 0.1;
const HERE: &str = "wheel";
const FLIP: &str = "steering.force_flip";

pub struct Wheel {
    hub: Option<Wheels>,
    asked: bool,
    begun: Instant,
    pub rig: Rig,
    others: bool,
    goal: Option<Goal>,
    learn: Option<Learn>,
    force: Option<(Force, f64)>,
}
impl Default for Wheel {
    fn default() -> Self {
        Self {
            hub: None,
            asked: cfg!(test),
            begun: Instant::now(),
            rig: Rig::default(),
            others: false,
            goal: None,
            learn: None,
            force: None,
        }
    }
}
impl Wheel {
    #[cfg(test)]
    pub fn with(hub: Option<Wheels>) -> Self {
        Self { hub, ..Self::default() }
    }
    #[cfg(test)]
    pub fn wait(&self, secs: f64) {
        self.hub.iter().for_each(|h| h.wait(secs));
    }
    #[cfg(test)]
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
        if !self.asked {
            (self.asked, self.hub) = (true, Wheels::open());
        }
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
        let own = d.settings.saved.devices.entry(l.id.clone()).or_default();
        own.name = name.unwrap_or_default();
        if let Some(range) = l.apply(&mut own.profile)
            && let Err(e) = d.settings.set("steering.range", Val::Num(range as f64))
        {
            log::warn!("The turning range of the steering wheel was not kept: {e}");
        }
        (d.learn, d.learned, self.goal, self.learn) = (None, self.goal, None, None);
    }
    fn push(&mut self, d: &mut Desk) {
        let now = self.now();
        if let Some(f) = std::mem::take(&mut d.force).into_iter().flatten().next() {
            self.force = Some((f, now));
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
        if d.learn == Some(Goal::Force) {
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
        let Some(h) = &self.hub else { return };
        let devices = h.devices();
        if devices.is_empty() && !self.rig.here() {
            return;
        }
        let now = self.now();
        self.rig.see(&devices, self.others && !apart, now);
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
        Word::Unsure => {
            log::info!("'{name}' did not move, so the direction of its force was not found out");
            if d.learn == Some(Goal::Force) {
                (d.learn, d.learned, d.missed) = (None, Some(Goal::Force), true);
            }
            return;
        }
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
