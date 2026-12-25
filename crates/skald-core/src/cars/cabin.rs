//! Lenkrad, Mensch am Steuer, Wischer und Leuchten: eigene Dinge, die am Auto hängen.
use super::wipers::Wipers;
use crate::{
    anim::Rim,
    scene::{Kind, LightDesc},
    world::{Entity, MOST, World},
};
use anyhow::Result;
use glam::{Quat, Vec3};
use skald_drive::{Car, CarDesc, desc::Side};
use skald_scene::cars::Make;

#[derive(Default, Clone, Debug)]
pub struct Cabin {
    wheel: u32,
    driver: u32,
    pub(super) glass: u32,
    crank: u32,
    /// So weit ist die Kurbel gedreht, Bogenmaß
    pub crank_turn: f32,
    brake: u32,
    front: u32,
    reverse: u32,
    /// Der Mensch am Steuer fehlt, weil dort jemand anders sitzt oder niemand
    pub empty: bool,
    /// Welche Kameras im Auto sitzen, je Bild ein Bit
    pub inside: u8,
    /// Was davon den Bildern eines geteilten Bildschirms schon gesagt ist
    told: u8,
    /// Licht an, 0 bis 1
    pub lights: f32,
    /// Glühfäden sind träge
    warm: f32,
    pub wipers: Wipers,
    pub broken: Broken,
}
/// Was ein Aufprall zerschlagen hat
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Broken {
    pub glass: bool,
    pub front: bool,
    pub rear: bool,
    /// Aus einem Spielstand: Auch die Splitter der Scheiben sind weg
    #[serde(skip)]
    pub swept: bool,
}
/// Ein Kegel für beide Scheinwerfer: Aus der Ferne sind es ohnehin nicht zwei
fn beam(d: &CarDesc, share: f32) -> LightDesc {
    LightDesc {
        kind: Kind::Spot,
        pos: d.lamps.beam_at,
        dir: Vec3::new(0.0, -0.05, -1.0),
        kelvin: 5200.0,
        color: Some([1.0; 3]),
        power: Some(d.lamps.beam * share),
        radius: 0.08,
        range: 160.0,
        inner: Some(4.0),
        outer: 36.0,
        gap: 0.6,
        fog: 0.6,
        ..Default::default()
    }
}
/// So weit ist das Lenkrad nach rechts gedreht, Bogenmaß
pub(super) fn turned(d: &CarDesc, car: &Car) -> f32 {
    car.s.steer / d.steering.lock.to_radians().max(0.01) * d.steering.turns * std::f32::consts::PI
}
impl World {
    /// Das Lenkrad eines Autos in der Welt, wenn jemand auf dem Platz `seat` es vor sich hat
    pub(crate) fn helm(&self, id: u32, seat: Vec3) -> Option<Rim> {
        let (v, e) = (self.car(id)?, self.get(id)?);
        let d = &v.make.desc.cabin;
        let ahead = !d.wheel.is_empty() && (seat.x - d.at.x).abs() < 0.3 && seat.z > d.at.z;
        let [radius, round, deep] = ahead.then(|| self.grasps.rim(&d.wheel))??;
        let (s, q) = (e.scale.x, e.rot * Quat::from_rotation_x(-d.tilt.to_radians()));
        let at = e.pos + e.rot * d.at * s + q * Vec3::Z * deep * s;
        Some(Rim { at, q, radius: radius * s, round: round * s, turn: v.wheel_turn() })
    }
}
impl Cabin {
    /// Ein Aufprall mit `hard` m/s auf dieser Seite. Zurück kommen die Lampen, die dabei erloschen, mit ihrem Ding
    pub(super) fn strike(&mut self, d: &CarDesc, hard: f32, side: Side) -> Option<(&'static str, u32)> {
        let over = d.lamps.breaks > 0.0 && hard >= d.lamps.breaks;
        let (out, name, thing) = match side {
            Side::Front => (&mut self.broken.front, "front lamps", self.front),
            Side::Rear => (&mut self.broken.rear, "rear lamps", self.brake),
            _ => return None,
        };
        let new = over && thing > 0 && !*out;
        *out |= new;
        new.then_some((name, thing))
    }
    /// Leuchten und Scheiben: Sie sitzen außen und werden schmutzig
    pub(super) fn outside(&self) -> [u32; 4] {
        [self.brake, self.front, self.reverse, self.glass]
    }
    pub(super) fn new(d: &CarDesc, mut spawn: impl FnMut(&str) -> Result<u32>) -> Result<Self> {
        let [wheel, driver, glass, crank, brake, front, reverse] = Make::cabin(d);
        Ok(Self {
            wheel: spawn(wheel)?,
            driver: spawn(driver)?,
            glass: spawn(glass)?,
            crank: spawn(crank)?,
            brake: spawn(brake)?,
            front: spawn(front)?,
            reverse: spawn(reverse)?,
            wipers: Wipers {
                blades: d.wiper.iter().map(|w| spawn(&w.model)).collect::<Result<_>>()?,
                ..Default::default()
            },
            ..Default::default()
        })
    }
    pub fn things(&self) -> impl Iterator<Item = u32> {
        let fixed = [self.wheel, self.driver, self.glass, self.crank, self.brake, self.front, self.reverse];
        fixed.into_iter().chain(self.wipers.blades.iter().copied())
    }
    /// Wischer an die Scheibe setzen, einmal, wenn beide am Auto sind
    pub(super) fn fit(&self, w: &mut World, d: &CarDesc, car: &Car) -> Result<()> {
        self.wipers.fit(w, &d.wiper, self.glass, (car.origin(), car.s.rot))
    }
    pub fn sit(&mut self, view: usize, on: bool) {
        let bit = 1u8 << view.min(MOST - 1);
        self.inside = if on { self.inside | bit } else { self.inside & !bit };
    }
    /// Sitzt der eine im Auto und der andere sieht es von außen, fehlt der Mensch nur im Bild des einen
    fn veil(&mut self, w: &mut World, clear: bool) -> bool {
        let shared = w.panes.count() > 1;
        let mask = if shared { self.inside } else { 0 };
        if mask != self.told {
            let glass = if clear { 0 } else { self.glass };
            for thing in [self.driver, glass].into_iter().filter(|t| *t > 0) {
                (0..MOST).for_each(|k| w.panes.hide(thing, k, mask >> k & 1 == 1));
            }
            self.told = mask;
        }
        !shared && self.inside & 1 == 1
    }
    /// Nur ein Stoß des Autos bricht die Scheiben. Bräche sie etwas anderes, blieben die Splitter in der Luft stehen
    pub(super) fn guard(&self, w: &mut World) {
        w.get_mut(self.glass).into_iter().for_each(|e| e.breaks = false);
    }
    /// Alle Scheiben bersten und fliegen mit dem Tempo weiter, das der Wagen vor dem Stoß hatte. true: gerade eben
    pub(super) fn burst(&mut self, w: &mut World, id: u32, car: &Car, vel: Vec3) -> bool {
        if self.broken.glass {
            return false;
        }
        let dt = w.dt.max(1e-3);
        let Some(e) = w.get_mut(self.glass).filter(|e| !e.breaks) else { return false };
        (e.pos, e.rot, e.breaks) = (car.origin(), car.s.rot, true);
        if w.breakable(self.glass).is_none() {
            self.guard(w);
            return false;
        }
        // Was an etwas hing, ist danach lose. Sein Tempo steckt im Weg seit dem letzten Bild
        if let Err(e) = w.hang_in_place(self.glass, Some(id)) {
            log::debug!("{e:#}");
        }
        if let Some(e) = w.get_mut(self.glass) {
            e.prev.w_axis = (e.pos - vel * dt).extend(1.0);
        }
        self.broken.glass = w.crumble(self.glass);
        self.broken.glass
    }
    pub(super) fn mend(&mut self, w: &mut World) {
        self.broken = Broken::default();
        w.mend(self.glass);
        self.guard(w);
    }
    pub(super) fn show(&mut self, w: &mut World, d: &CarDesc, car: &Car, seen: bool, jumped: bool) {
        let (pos, rot) = (car.origin(), car.s.rot);
        let on = if car.pedals.brake > 0.02 && car.s.gear >= 0 { 1.0 } else { 0.0 };
        self.warm += (on - self.warm) * 0.45;
        let turn = turned(d, car);
        let [calm, full] = d.lamps.glow;
        // Rollt es nur, stehen die Pedale still
        if car.pedals.throttle > 0.02 && car.s.gear > 0 {
            self.crank_turn = (self.crank_turn + car.s.engine * w.dt) % std::f32::consts::TAU;
        }
        let (aside, twist) = car.saddle();
        let ring = rot * Quat::from_rotation_x(-d.cabin.tilt.to_radians()) * Quat::from_rotation_z(-turn);
        let hidden = self.veil(w, d.cabin.clear);
        let lights = if self.broken.front { 0.0 } else { self.lights };
        let [stop, back] = if self.broken.rear { [0.0; 2] } else { [self.warm * full, self.lights * calm] };
        let all = [
            (self.wheel, d.cabin.at, ring, seen, None),
            (self.driver, aside, rot * twist, seen && !hidden && !self.empty, None),
            (self.crank, d.cabin.crank_at, rot * Quat::from_rotation_x(-self.crank_turn), seen, None),
            (self.glass, Vec3::ZERO, rot, seen && !self.broken.swept && (d.cabin.clear || !hidden), None),
            (self.brake, Vec3::ZERO, rot, seen, Some(stop + (1.0 - self.warm) * back)),
            (self.front, Vec3::ZERO, rot, seen, Some(lights)),
            (self.reverse, Vec3::ZERO, rot, seen, Some(if car.s.gear < 0 { 1.0 } else { 0.0 })),
        ];
        for (thing, at, turn, seen, glow) in all.into_iter().filter(|a| a.0 > 0) {
            let at = pos + rot * at;
            let shines = thing == self.front && d.lamps.beam > 0.0 && lights > 0.0;
            let lit =
                |e: &Entity| glow.is_none_or(|g| e.glow == g) && (thing != self.front || e.light.is_some() == shines);
            if !jumped && w.stands(thing, at, turn, seen) && w.get(thing).is_none_or(lit) {
                continue;
            }
            let Some(e) = w.get_mut(thing) else { continue };
            (e.pos, e.rot, e.visible) = (at, turn, seen);
            glow.into_iter().for_each(|g| e.glow = g);
            if jumped {
                e.prev = e.xform();
            }
            if thing == self.front && d.lamps.beam > 0.0 {
                e.light = (lights > 0.0).then(|| beam(d, lights));
            }
        }
        self.wipers.show(w, &d.wiper, (pos, rot), seen && !self.broken.glass, jumped);
    }
}
