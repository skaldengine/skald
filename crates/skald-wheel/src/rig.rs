use crate::fit::Rest;
use crate::kind::{places, shared};
use crate::name::{Spot, hat, split, spot};
use crate::{AXES, Fit, Found, Helm, Kind, Profile, Raw, Role, Tune, Turn};
use std::collections::BTreeSet;

const TAKES: f32 = 5.0;
const CALM: f64 = 0.5;
const DOWN: f32 = 0.5;

#[derive(Clone, Debug)]
pub struct Part {
    pub found: Found,
    pub raw: Raw,
    pub profile: Profile,
    pub tune: Tune,
    rests: [Rest; AXES],
}
impl Part {
    fn new(found: Found) -> Self {
        let (raw, profile, tune) = Default::default();
        Self { found, raw, profile, tune, rests: Default::default() }
    }
    fn place(&self, role: Role) -> Option<usize> {
        places(&self.found).iter().find(|p| p.0 == role).map(|p| p.1)
    }
    fn lies(&self) -> Option<Turn> {
        let plain = || self.place(Role::Steer).map(Turn::plain);
        self.profile.steer.or_else(plain)
    }
    pub fn helm(&self) -> Option<Helm> {
        let (t, own) = (self.lies()?, &self.tune);
        Some(Helm { axis: t.axis, left: t.left, right: t.right, range: own.range, invert: own.invert })
    }
    pub fn turn(&self) -> Option<f32> {
        let t = self.lies()?;
        Some(t.value(&self.raw) * if self.tune.invert { -1.0 } else { 1.0 })
    }
    fn fit(&self, role: Role) -> Option<Fit> {
        if let Some(f) = self.profile.fits.get(&role) {
            return Some(*f);
        }
        if let Some(f) = shared(&self.found).and_then(|two| two.into_iter().find(|s| s.0 == role)) {
            return Some(f.1);
        }
        let k = self.place(role)?;
        self.rests[k].fit(k)
    }
    fn pedal(&self, role: Role) -> f32 {
        let lever = role == Role::Handbrake && self.found.kind == Kind::Handbrake && self.place(role).is_none();
        match self.fit(role) {
            Some(f) => f.value(&self.raw),
            None => (lever && self.raw.button(0)) as u8 as f32,
        }
    }
    fn loose(&self, k: usize) -> bool {
        let known = self.profile.fits.values().any(|f| f.axis == k) || self.profile.steer.is_some_and(|t| t.axis == k);
        self.found.axes[k] && !known && !places(&self.found).iter().any(|p| p.1 == k)
    }
    fn value(&self, s: Spot) -> f32 {
        match s {
            Spot::Role(r) => self.pedal(r),
            Spot::Steer(right) => self.turn().map_or(0.0, |t| if right { t } else { -t }.max(0.0)),
            Spot::Hat(k) => self.raw.hat()[k] as u8 as f32,
            Spot::Button(k) => self.raw.button(k) as u8 as f32,
            Spot::Axis(k) => self.rests[k].fit(k).map_or(0.0, |f| f.value(&self.raw)),
        }
    }
    fn down(&self, main: bool) -> Vec<String> {
        let name = |n: String| if main { n } else { format!("{}:{n}", self.found.id) };
        let hats = self.raw.hat();
        let lever = self.found.kind == Kind::Handbrake && self.pedal(Role::Handbrake) > DOWN;
        (0..self.found.buttons.min(128))
            .filter(|k| self.raw.button(*k) && !lever)
            .map(|k| name(format!("Button{}", k + 1)))
            .chain((0..4).filter(|k| hats[*k]).map(|k| name(hat(k).into())))
            .chain(
                (0..AXES)
                    .filter(|k| self.loose(*k) && self.value(Spot::Axis(*k)) > DOWN)
                    .map(|k| name(format!("Axis{}", k + 1))),
            )
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub degrees: f32,
    pub pedals: [f32; 4],
    pub buttons: u128,
    pub hat: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct Rig {
    parts: Vec<Part>,
    hand: bool,
    anchor: f32,
    free: f64,
    down: BTreeSet<String>,
    fresh: Vec<String>,
}
impl Rig {
    pub fn holding(h: &Hold) -> Self {
        let places = [1, 5, 6, 7];
        let mut found = Found::new(0, 0, "Steering wheel of a bot", Kind::Wheel).with(&[0, 1, 5, 6, 7], 128, true);
        found.says[7] = Some(Role::Handbrake);
        let mut raw = Raw::default();
        places.iter().for_each(|k| raw.axes[*k] = 1.0);
        let mut rig = Self::default();
        rig.see(&[(found.clone(), raw.clone())], false, 0.0);
        raw.axes[0] = (0.5 + h.degrees / Tune::default().range).clamp(0.0, 1.0);
        places.iter().zip(h.pedals).for_each(|(k, p)| raw.axes[*k] = 1.0 - p.clamp(0.0, 1.0));
        (raw.buttons, raw.hat) = (h.buttons, h.hat);
        rig.see(&[(found, raw)], false, 1.0);
        rig.hand = true;
        rig
    }
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }
    pub fn here(&self) -> bool {
        !self.parts.is_empty()
    }
    pub fn main(&self) -> Option<&Part> {
        let wheel = |p: &&Part| p.found.kind == Kind::Wheel;
        self.parts.iter().filter(wheel).find(|p| p.found.force).or_else(|| self.parts.iter().find(wheel))
    }
    pub fn dress(&mut self, what: impl Fn(&Found) -> (Profile, Tune)) {
        self.parts.iter_mut().for_each(|p| (p.profile, p.tune) = what(&p.found));
    }
    pub fn see(&mut self, devices: &[(Found, Raw)], others: bool, now: f64) {
        let old = self.main().map(|p| p.found.id.clone());
        self.parts.retain(|p| devices.iter().any(|d| d.0 == p.found));
        for (found, raw) in devices {
            let at = self.parts.iter().position(|p| p.found == *found).unwrap_or_else(|| {
                self.parts.push(Part::new(found.clone()));
                self.parts.len() - 1
            });
            let p = &mut self.parts[at];
            p.raw = raw.clone();
            (0..AXES).for_each(|k| p.rests[k].see(raw.axes[k]));
        }
        let main = self.main().map(|p| p.found.id.clone());
        let roles = Role::PEDALS.into_iter().filter(|r| self.role(*r) > DOWN).map(|r| r.name().to_string());
        let down: BTreeSet<String> =
            self.parts.iter().flat_map(|p| p.down(Some(&p.found.id) == main.as_ref())).chain(roles).collect();
        self.fresh = down.difference(&self.down).cloned().collect();
        self.down = down;
        let at = self.degrees().unwrap_or(0.0);
        if main != old || main.is_none() || others {
            (self.hand, self.anchor, self.free) = (false, at, now + CALM);
        } else if !self.hand && now < self.free {
            self.anchor = at;
        } else if (at - self.anchor).abs() > TAKES || !self.fresh.is_empty() {
            self.hand = true;
        }
    }
    pub fn in_hand(&self) -> bool {
        self.hand
    }
    pub fn let_go(&mut self, now: f64) {
        (self.hand, self.anchor, self.free) = (false, self.degrees().unwrap_or(0.0), now + CALM);
    }
    pub fn steer(&self) -> Option<f32> {
        let p = self.main().filter(|_| self.hand)?;
        Some(p.tune.steer(p.turn()?))
    }
    pub fn degrees(&self) -> Option<f32> {
        let p = self.main()?;
        Some(p.turn()? * p.tune.range * 0.5)
    }
    pub fn range(&self) -> Option<f32> {
        self.main().map(|p| p.tune.range)
    }
    fn role(&self, r: Role) -> f32 {
        self.parts.iter().map(|p| p.pedal(r)).fold(0.0, f32::max)
    }
    pub fn value(&self, name: &str) -> f32 {
        let (id, rest) = split(name);
        let Some(s) = spot(rest) else { return 0.0 };
        match (id, s) {
            (Some(id), _) => self.parts.iter().find(|p| p.found.id == id).map_or(0.0, |p| p.value(s)),
            (None, Spot::Role(r)) => self.role(r),
            (None, _) => self.main().map_or(0.0, |p| p.value(s)),
        }
    }
    pub fn fresh(&self) -> Option<&str> {
        self.fresh.first().map(String::as_str)
    }
}

#[cfg(test)]
#[path = "rig_tests.rs"]
mod tests;
