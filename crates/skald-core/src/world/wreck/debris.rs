//! Trümmer nach dem Bruch: Lage ablesen, liegen lassen, aufräumen. Dazu Klang und Staub.
use super::{Lump, NONE, Tear, Wrecks, stuff_name};
use crate::{
    fx::FxDesc,
    phys::{Contact, HEFT, RUB},
    scene::{PhysicsDesc, Rng},
    world::{AudioCmd, Event, Ring, Stir, World},
};
use glam::Vec3;
use rapier3d::prelude::RigidBodyHandle;
use skald_asset::shatter::Stuff;

/// Ab diesem Tempo zerspringt eine einzelne Scherbe beim Aufschlag noch einmal, m/s, und nur, wenn sie leichter ist, kg
fn crisp(k: Stuff) -> (f32, f32) {
    match k {
        Stuff::Glass => (3.5, 30.0),
        Stuff::Clay => (6.0, 5.0),
        // Kleine Steine zerstieben, große bröckeln nur
        Stuff::Stone => (7.5, 1.5),
        Stuff::Wood | Stuff::Metal => (f32::MAX, 0.0),
    }
}
/// So leise ist ein Riss gegen einen Bruch
const FAINT: f32 = 0.35;
/// So lange liegt ein Klumpen still, bis Wege ihn kennen
const CALM: f32 = 1.5;
/// So lange dauert das Verschwinden
pub(super) const FADE: f32 = 2.4;
/// Größere Klumpen bleiben liegen, kg
pub(super) const KEEP: f32 = 160.0;

impl Wrecks {
    /// Jedem neuen losen Klumpen sagen, wie lange er liegen bleibt
    pub(super) fn patience(&mut self, id: u32, d: &PhysicsDesc, rng: &mut Rng) {
        let Some(w) = self.list.get_mut(&id) else { return };
        // Von einem Haus bleiben seine Trümmer liegen, bis es zu viele sind
        let stays = w.is_building();
        for l in w.clumps.iter_mut().filter(|l| !l.fixed && !l.dead && l.wait == 1.0) {
            l.wait = if d.debris_time > 0.0 && !stays { d.debris_time * rng.range(0.6, 1.5) } else { f32::MAX };
        }
    }
    /// Körper aller losen Klumpen
    pub fn bodies(&self) -> impl Iterator<Item = RigidBodyHandle> {
        self.list.values().flat_map(|w| &w.clumps).filter(|l| !l.fixed && !l.dead).map(|l| l.body)
    }
    /// Zahl der losen Klumpen
    pub fn loose(&self) -> usize {
        self.list.values().flat_map(|w| &w.clumps).filter(|l| !l.fixed && !l.dead).count()
    }
}

impl World {
    /// Skripten, Lautsprechern und Teilchen sagen, was gebrochen ist
    pub(super) fn tell_break(&mut self, id: u32, tears: &[Tear]) {
        let Some(w) = self.wrecks.list.get(&id) else { return };
        let (kind, left) = (w.shards.kind, w.standing());
        let own = self.phys.rules.kind_name(w.kind).to_string();
        let (pos, area) = self.sound_tears(kind, &own, tears, 1.0);
        self.events.push(Event::Stir(Stir::Break { who: id, pos, area, left }));
    }
    /// Es knackt und rieselt: Hier ist etwas gerissen, das noch hält
    pub(super) fn tell_crack(&mut self, id: u32, tears: &[Tear]) {
        let Some(kind) = self.wrecks.list.get(&id).map(|w| &w.shards).or_else(|| self.breakable(id)).map(|s| s.kind)
        else {
            return;
        };
        let own = match self.wrecks.list.get(&id) {
            Some(w) => self.phys.rules.kind_name(w.kind).to_string(),
            None => self.get(id).and_then(|e| e.body.as_ref()).map(|b| b.desc.material.clone()).unwrap_or_default(),
        };
        let (pos, area) = self.sound_tears(kind, &own, tears, FAINT);
        self.events.push(Event::Stir(Stir::Crack { who: id, pos, area }));
    }
    /// Eine lose Scherbe schlägt auf und zerfällt zu Krümeln, statt liegen zu bleiben. `true`: Es gibt sie nicht mehr
    pub(super) fn grind(&mut self, t: &Contact) -> bool {
        let Self { wrecks, phys, yard, .. } = self;
        let (Some(w), Some(k)) = (wrecks.list.get_mut(&t.a.id), (t.a.part as usize).checked_sub(1)) else {
            return false;
        };
        let stuff = w.shards.grade(k).kind;
        let (fast, heavy) = crisp(stuff);
        // Manche halten mehr aus als andere
        if t.speed < fast * (0.7 + 0.8 * (k as f32 * 0.618).fract()) {
            return false;
        }
        let Some(c) = w.chips.get_mut(k).filter(|c| c.mass < heavy) else { return false };
        let one = |l: &&mut Lump| !l.fixed && !l.dead && l.fade == 0.0 && l.count == 1;
        let Some(l) = w.clumps.get_mut(c.lump as usize).filter(one) else { return false };
        let kind = stuff_name(stuff);
        let own = if stuff == w.shards.kind { phys.rules.kind_name(w.kind).to_string() } else { String::new() };
        // Ohne Krümel verschwände sie einfach vor aller Augen
        if !yard.impacts.breaks.iter().any(|b| (b.kind == own || b.kind == kind) && !b.fx.is_empty()) {
            return false;
        }
        (l.dead, c.lump) = (true, NONE);
        phys.drop_clump(l.body);
        let area = (w.shards.pieces[k].volume * w.scale.x * w.scale.y * w.scale.z).powf(2.0 / 3.0);
        self.sound_break(kind, &own, &[Tear { at: t.pos, area, kind: stuff }], 0.6);
        true
    }
    /// Nach dem Rechenschritt: neue Lagen, Ruhe, Verschwinden
    pub(crate) fn read_wrecks(&mut self) {
        if self.wrecks.list.is_empty() {
            return;
        }
        let (dt, most) = (self.dt, self.scene.physics.debris);
        let Self { wrecks, phys, .. } = self;
        let mut old: Vec<(f32, u32, usize)> = vec![];
        for (id, w) in &mut wrecks.list {
            let (mut gone, building) = (vec![], w.is_building());
            if w.slick > 0.0 {
                w.slick -= dt;
                if w.slick <= 0.0 {
                    w.clumps.iter().filter(|l| !l.dead).for_each(|l| phys.slip(l.body, RUB));
                }
            }
            for (k, l) in w.clumps.iter_mut().enumerate().filter(|(_, l)| !l.dead) {
                l.prev = l.at;
                let Some(c) = phys.clump(l.body) else { continue };
                l.at = c.at;
                if l.fixed {
                    continue;
                }
                l.calm = if c.asleep || c.vel.length() < 0.05 { l.calm + dt } else { 0.0 };
                if building && c.mass >= HEFT {
                    let lies = l.calm > CALM && l.fade == 0.0;
                    if lies && !l.laid {
                        phys.lay_down(l.body, *id);
                    } else if l.laid && !lies {
                        phys.pick_up(l.body);
                    }
                    l.laid = lies;
                }
                phys.roll_clump(l.body, *id, l.prev, l.at);
                let lost = c.at.0.y < -400.0;
                if l.fade > 0.0 || lost || (l.calm > l.wait && c.mass < KEEP) {
                    l.fade += dt / FADE;
                    if l.fade >= 1.0 || lost {
                        l.dead = true;
                        phys.drop_clump(l.body);
                        gone.push(k as u32);
                    }
                } else {
                    old.push((l.born + if c.mass < KEEP { 0.0 } else { 1e6 }, *id, k));
                }
            }
            if !gone.is_empty() {
                w.chips.iter_mut().filter(|c| gone.contains(&c.lump)).for_each(|c| c.lump = NONE);
            }
        }
        // Zu viele: die ältesten kleinen gehen zuerst
        if old.len() > most {
            old.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            for (_, id, k) in old.iter().take(old.len() - most) {
                wrecks.list.get_mut(id).unwrap().clumps[*k].fade = 0.01;
            }
        }
    }
    /// Dasselbe für jeden Stoff, der dabei riss. `base`: der des ganzen Dings, nur er klingt wie `own`
    fn sound_tears(&mut self, base: Stuff, own: &str, tears: &[Tear], loud: f32) -> (Vec3, f32) {
        let mut kinds: Vec<Stuff> = tears.iter().map(|t| t.kind).collect();
        kinds.sort_unstable();
        kinds.dedup();
        if kinds.len() < 2 {
            let kind = kinds.first().copied().unwrap_or(base);
            return self.sound_break(stuff_name(kind), if kind == base { own } else { "" }, tears, loud);
        }
        for k in kinds {
            let some: Vec<Tear> = tears.iter().filter(|t| t.kind == k).copied().collect();
            self.sound_break(stuff_name(k), if k == base { own } else { "" }, &some, loud);
        }
        let area = tears.iter().map(|t| t.area).sum::<f32>();
        (tears.iter().map(|t| t.at * t.area).sum::<Vec3>() / area.max(1e-9), area)
    }
    /// Bruch hören und sehen: Staub quillt aus den Rissen, nicht aus der Mitte des Dings. Gibt deren Mitte und Fläche
    fn sound_break(&mut self, stuff: &str, own: &str, tears: &[Tear], loud: f32) -> (Vec3, f32) {
        let area = tears.iter().map(|t| t.area).sum::<f32>();
        let pos = tears.iter().map(|t| t.at * t.area).sum::<Vec3>() / area.max(1e-9);
        let table = self.yard.impacts.clone();
        let find = |n: &str| table.breaks.iter().find(|b| b.kind == n);
        let Some(b) = find(own).or_else(|| find(stuff)) else { return (pos, area) };
        let big = !b.heavy_sound.is_empty() && area >= b.heavy;
        let name = if big { &b.heavy_sound } else { &b.sound };
        let s = (area / b.heavy.max(1e-3)).clamp(0.02, 1.0).powf(0.35);
        if !name.is_empty() {
            let pitch = self.rng.range(b.pitch[0], b.pitch[1]) * (1.25 - 0.25 * s);
            let (vol, range) = (b.vol * loud * (0.35 + 0.65 * s), b.range * loud * (0.6 + 0.4 * s));
            self.audio.push(AudioCmd::Play { name: name.clone(), how: Ring::at(pos, vol, pitch, range) });
        }
        let step = tears.len().div_ceil(14).max(1);
        for t in tears.iter().step_by(step) {
            for f in &b.fx {
                let n = (f.count as f32 * loud * (t.area / b.heavy.max(1e-3) * 14.0).clamp(0.12, 1.0)).ceil() as u32;
                self.puff(&FxDesc { pos: t.at + f.pos, ..f.clone() }, n);
            }
        }
        (pos, area)
    }
}
