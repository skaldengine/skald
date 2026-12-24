//! Einsturz: Löst sich viel auf einmal von einem Bauwerk, hören es alle, Stücke rutschen aneinander ab, und wo sie
//! aufschlagen, steigt Staub auf. Was darunter noch steht, bekommt den Schlag zu spüren.
use super::{Smash, Wreck, stuff_name};
use crate::{
    fx::FxDesc,
    phys::Contact,
    world::{AudioCmd, Event, Ring, Stir, World},
};
use glam::Vec3;

/// So viel muss sich auf einmal lösen, kg, und dieser Teil von allem
const LEAST: f32 = 400.0;
const SHARE: f32 = 0.02;
/// So lange nach dem letzten Stück ist ein Einsturz vorbei, s
const OVER: f32 = 1.5;
/// So lange und mit so wenig Reibung rutschen die Stücke danach
const SLIDE: (f32, f32) = (1.2, 0.3);
/// Schwächer trifft ein Stück das, was noch steht, nicht: m/s und Ns. Und mehr Schläge zählt ein Bild nicht
const BLOW: (f32, f32) = (2.0, 120.0);
const BLOWS: usize = 6;
/// Ab diesem Stoß rechnet ein Haus nach, was es nun trägt, Ns. So viele Bilder später liegt es still
const LOAD: f32 = 250.0;
const SETTLE: u32 = 30;
/// So viele Staubwolken eines Bildes
const CLOUDS: usize = 8;

/// Was sich gerade löst
#[derive(Clone, Copy, Default)]
pub(super) struct Fall {
    kg: f32,
    /// Orte mal Masse
    at: Vec3,
    age: f32,
    told: bool,
}
impl Fall {
    pub fn add(&mut self, kg: f32, at: Vec3) {
        self.kg += kg;
        self.at += at * kg;
        self.age = 0.0;
    }
}
impl Wreck {
    fn mass(&self) -> f32 {
        self.chips.iter().map(|c| c.mass).sum()
    }
}

impl World {
    /// Einmal je Bild: Ist gerade so viel gefallen, dass es ein Einsturz ist?
    pub(super) fn tell_falls(&mut self) {
        let mut news = vec![];
        for (id, w) in self.wrecks.list.iter_mut().filter(|w| w.1.fall.kg > 0.0) {
            w.fall.age += self.dt;
            if !w.fall.told && w.fall.kg >= LEAST.max(w.mass() * SHARE) {
                w.fall.told = true;
                w.slick = w.slick.max(SLIDE.0);
                let loose = w.clumps.iter().filter(|l| !l.fixed && !l.dead);
                loose.for_each(|l| self.phys.slip(l.body, SLIDE.1));
                news.push((*id, w.fall.at / w.fall.kg, w.fall.kg, w.standing(), w.shards.kind, w.kind));
            }
            if w.fall.age > OVER {
                w.fall = Fall::default();
            }
        }
        for (who, pos, mass, left, kind, own) in news {
            let own = self.phys.rules.kind_name(own).to_string();
            let table = self.yard.impacts.clone();
            if let Some(c) = table.fall(&own, stuff_name(kind)).filter(|c| !c.sound.is_empty() && mass >= c.mass) {
                let pitch = self.rng.range(c.pitch[0], c.pitch[1]);
                let vol = c.vol * (mass / (c.mass * 8.0).max(1.0)).clamp(0.3, 1.0).sqrt();
                self.audio.push(AudioCmd::Play { name: c.sound.clone(), how: Ring::at(pos, vol, pitch, c.range) });
            }
            self.events.push(Event::Stir(Stir::Collapse { who, pos, mass, left }));
        }
    }
    /// Stücke von Bauwerken, die in diesem Schritt aufschlugen, die heftigsten zuerst
    pub(super) fn feel_falls(&mut self, touches: &[Contact]) {
        let (mut blows, mut clouds) = (0, 0);
        for t in touches.iter().filter(|t| t.impulse >= BLOW.1.min(LOAD)) {
            for t in [*t, t.flip()] {
                let Some(w) = self.wrecks.list.get_mut(&t.a.id).filter(|w| w.is_building()) else { continue };
                let lump = |part: u32| {
                    let c = w.chips.get((part as usize).checked_sub(1)?)?;
                    Some((c.lump, w.lump(c)?.fixed))
                };
                let (Some((mine, fixed)), other) = (lump(t.a.part), lump(t.b.part)) else { continue };
                let same = t.a.id == t.b.id;
                if same && other.is_none_or(|o| o.0 == mine) {
                    continue;
                }
                if fixed && t.impulse >= LOAD {
                    w.busy = w.busy.max(SETTLE + 2);
                    w.truss.stir(SETTLE);
                }
                // Anderes, das ein Haus trifft, spürt schon `feel_wrecks`
                if same && fixed && t.speed >= BLOW.0 && t.impulse >= BLOW.1 && blows < BLOWS {
                    blows += 1;
                    let (at, impulse, felt) = (t.pos, -t.normal * t.impulse, Some(t.a.part));
                    self.smash(t.a.id, &Smash { at, impulse, radius: 0.0, speed: t.speed, felt });
                }
                if !fixed && clouds < CLOUDS && self.raise_dust(&t) {
                    clouds += 1;
                }
            }
        }
    }
    /// Staub, wo ein schweres Stück aufschlägt
    fn raise_dust(&mut self, t: &Contact) -> bool {
        let table = self.yard.impacts.clone();
        let Some(c) = table.fall(self.phys.rules.kind_name(t.a.kind), "").filter(|c| !c.fx.is_empty()) else {
            return false;
        };
        let much = t.impulse / (c.mass * 2.0).max(1.0);
        for f in &c.fx {
            let n = (f.count as f32 * much.clamp(0.0, 1.5)).round() as u32;
            if n > 0 {
                self.puff(&FxDesc { pos: t.pos + f.pos, ..f.clone() }, n);
            }
        }
        true
    }
}
