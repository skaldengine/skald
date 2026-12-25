//! Stoffe in der Welt: aufhängen, an Figuren anziehen, jedes Bild mit Wind, Körpern und Wänden rechnen.
use super::things::CHAR;
use super::{Char, Entity, Event, Stir, World};
use crate::{
    anim::Form,
    phys::End,
    scene::{ClothDesc, EntityDesc, Scale},
    soft::{self, Air, Cloth, Hold, Limb, Pin, PinDesc, Wall},
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use skald_asset::weave::{Knot, Weave};
use skald_work::each_with;
use std::{collections::BTreeMap, sync::Arc};

/// Weiter weg von jeder Kamera steht der Stoff still. In einem Spiel, das alle Mitspieler rechnen, tut er es nie
const FAR: f32 = 90.0;

/// Alle Stoffe einer Welt
#[derive(Clone, Default)]
pub struct Cloths {
    /// Gewebe je Modell
    pub kinds: BTreeMap<String, Arc<Weave>>,
    /// Nach Nummer des Dings
    pub list: BTreeMap<u32, Cloth>,
}

/// Wo ein Punkt läge, wenn der Stoff starr an den Knochen hinge
fn skinned(c: &Char, k: &Knot, scale: f32) -> Vec3 {
    let (p, mut out, mut all) = (Vec3::from(k.pos), Vec3::ZERO, 0.0);
    for (j, w) in k.joints.iter().zip(k.weights).filter(|w| w.1 > 0) {
        let (Some((q, at)), Some(b)) = (c.anim.global.get(*j as usize), c.anim.rig.bind.get(*j as usize)) else {
            continue;
        };
        out += (*at + *q * ((p - *b) * scale)) * w as f32;
        all += w as f32;
    }
    out / f32::max(all, 1.0)
}
/// Festgenähte Punkte eines Umhangs
fn hem(c: &Char, w: &Weave) -> Vec<u32> {
    let bones: Vec<u8> = w.desc.pins.iter().filter_map(|n| c.anim.rig.bone(n)).map(|b| b as u8).collect();
    let top = w.knots.iter().map(|k| k.pos[1]).fold(f32::MIN, f32::max);
    let sewn = |k: &Knot| {
        let most = (0..4).max_by_key(|i| k.weights[*i]).unwrap_or(0);
        if bones.is_empty() { k.pos[1] >= top - w.desc.hem } else { bones.contains(&k.joints[most]) }
    };
    (0u32..).zip(&w.knots).filter(|(_, k)| sewn(k)).map(|(i, _)| i).collect()
}
/// Körper einer Figur als Kapseln, jetzt und vor einem Bild
fn limbs_of(e: &Entity, c: &Char, plan: &crate::anim::DollPlan, dt: f32, out: &mut Vec<Limb>) {
    let s = e.scale.x;
    for p in &plan.parts {
        let (q, at) = c.anim.global[p.bone];
        let (vel, spin) = c.anim.moving(p.bone, dt.max(1e-3));
        let mut put = |a: Vec3, b: Vec3, r: f32| {
            let now = [a, b].map(|x| at + q * (x * s));
            let then = now.map(|x| x - (vel + spin.cross(x - at)) * dt);
            out.push(Limb { a: [then[0], now[0]], b: [then[1], now[1]], r: r * s });
        };
        match p.form {
            Form::Capsule { a, b, r } => put(a, b, r),
            Form::Box { mid, half } => {
                // Breiter Brustkorb: zwei Kapseln übereinander
                let r = half.z.min(half.y);
                let x = Vec3::X * (half.x - r * 0.6).max(0.0);
                let y = Vec3::Y * (half.y - r).max(0.0);
                put(mid + y - x, mid + y + x, r);
                put(mid - y - x, mid - y + x, r);
            }
        }
    }
}

impl World {
    /// Ein Tuch aufhängen. Gibt seine Nummer zurück.
    pub fn hang(&mut self, d: &ClothDesc) -> Result<u32> {
        d.check()?;
        let weave = self.cloths.kinds.get(&d.model).cloned();
        let weave = weave.with_context(|| format!("the model '{}' is not listed in fabrics.toml", d.model))?;
        let as_thing = EntityDesc {
            origin: d.origin.clone(),
            name: d.name.clone(),
            model: d.model.clone(),
            pos: d.pos,
            rot: d.rot,
            scale: Scale::One(d.scale),
            paint: d.paint.clone(),
            tags: d.tags.clone(),
            far: d.far,
            ..Default::default()
        };
        let (at, s) = (as_thing.quat(), d.scale);
        let place = |p: Vec3| d.pos + at * (p * s);
        let mut c = Cloth::new(weave.clone(), s, place);
        (c.wind, c.tear) = (d.wind, d.tear.unwrap_or(weave.desc.tear));
        for p in &d.pin {
            if weave.desc.solid { c.groups.push(p.name.clone()) } else { self.stitch(&mut c, p)? }
        }
        let id = self.spawn(&as_thing)?;
        if weave.desc.solid {
            self.fill(id, &c, &d.pin)?;
            self.get_mut(id).into_iter().for_each(|e| e.roams = true);
            self.cloths.list.insert(id, c);
            return Ok(id);
        }
        // Es hängt schon eine Weile, wenn man es zum ersten Mal sieht
        let wind = self.wind_at(d.pos);
        for i in 0..(d.settle * 60.0) as usize {
            let time = i as f32 / 60.0 - d.settle;
            let a = Air { dt: 1.0 / 60.0, time, gravity: self.phys.rules.gravity, wind, limbs: &[], walls: &[] };
            c.step(&a);
        }
        c.rips.clear();
        self.cloths.list.insert(id, c);
        Ok(id)
    }
    /// Punkte dort festmachen, wo sie gerade sind
    fn stitch(&self, c: &mut Cloth, d: &PinDesc) -> Result<()> {
        let to = self.end(&d.to)?;
        let (o, q) = self.end_at(to).with_context(|| format!("'{}' no longer exists", d.to))?;
        let hold = if to.id == 0 { Hold::World } else { Hold::Thing(to) };
        let group = c.groups.len() as u32;
        c.groups.push(d.name.clone());
        let new: Vec<Pin> = soft::knots(d, &c.weave)
            .into_iter()
            .map(|knot| Pin { knot, to: hold, at: q.inverse() * (c.p[knot as usize] - o), group })
            .collect();
        c.pin(new);
        Ok(())
    }
    /// Ein hängendes Tuch zusätzlich festmachen
    pub fn sew(&mut self, id: u32, d: &PinDesc) -> Result<()> {
        d.check()?;
        if self.cloths.list.get(&id).is_some_and(|c| c.weave.desc.solid) {
            return self.sew_solid(id, d);
        }
        let Some(mut c) = self.cloths.list.remove(&id) else { return Ok(()) };
        let done = self.stitch(&mut c, d);
        self.cloths.list.insert(id, c);
        done
    }
    /// Druckwelle auf alle Stoffe
    pub(super) fn blast_cloths(&mut self, b: &super::Blast) {
        let solid: Vec<u32> = self.cloths.list.iter().filter(|c| c.1.weave.desc.solid).map(|c| *c.0).collect();
        solid.into_iter().for_each(|id| self.blast_solid(id, b));
        for c in self.hanging() {
            let weight = c.weave.desc.weight.max(0.05);
            c.shove(b.pos, b.radius, |p| {
                let (power, dir) = b.at(p);
                dir * (power / weight * 0.1).min(18.0)
            });
        }
    }
    fn hanging(&mut self) -> impl Iterator<Item = &mut Cloth> {
        let Self { cloths, entities, .. } = self;
        let entities = &*entities;
        let here = move |id: u32| entities.at(id).is_none_or(|i| !entities[i].is_off());
        let thin = cloths.list.iter_mut().filter(move |(id, c)| !c.weave.desc.solid && here(**id));
        thin.map(|(_, c)| c)
    }
    pub fn slash(&mut self, a: Vec3, b: Vec3, r: f32) -> (usize, usize) {
        let ropes = self.phys.cut_ropes(a, b, r);
        (ropes, self.hanging().map(|c| c.slash(a, b, r)).sum())
    }
    /// Am Ende eines Bildes, wenn alles andere an seinem Platz ist
    pub(crate) fn drape(&mut self) {
        if self.cloths.kinds.is_empty() {
            return;
        }
        self.dress();
        let dt = self.dt;
        let mut list = std::mem::take(&mut self.cloths.list);
        list.retain(|id, _| self.index(*id).is_some());
        let mut work: Vec<(&Entity, &mut Cloth)> = vec![];
        for (id, c) in &mut list {
            let e = self.get(*id).unwrap();
            if c.weave.desc.solid
                || !e.visible
                || e.is_off()
                || e.pos.distance(self.eye(e.pos)) > FAR.max(e.far.min(200.0))
            {
                continue;
            }
            work.push((e, c));
        }
        let (gravity, time) = (self.phys.rules.gravity, self.clock());
        // Ein Stoff liest die Welt und ändert nur sich selbst
        each_with(&mut work, 1, |_, (e, c)| {
            self.lead_cloth(e, c);
            let (lo, hi) = c.bounds();
            let limbs = self.bodies_near(lo - 0.3, hi + 0.3);
            let walls = self.walls(c, e.id, lo, hi);
            let wind = self.wind_at((lo + hi) * 0.5);
            c.step(&Air { dt, time, gravity, wind, limbs: &limbs, walls: &walls });
        });
        for (id, c) in &mut list {
            if let Some(pos) = std::mem::take(&mut c.rips).first() {
                self.events.push(Event::Stir(Stir::Rip { who: *id, pos: *pos }));
            }
        }
        self.cloths.list = list;
    }
    /// Figuren, deren Modell Stoff hat, ziehen ihn an
    fn dress(&mut self) {
        for e in self.entities.of(CHAR) {
            let (Some(c), Some(w)) = (&e.char, self.cloths.kinds.get(&e.model)) else { continue };
            let s = e.scale.x;
            let at = |k: u32| skinned(c, &w.knots[k as usize], s);
            let own = self.cloths.list.get(&e.id);
            if own.is_some_and(|o| Arc::ptr_eq(&o.weave, w) && o.scale == s) {
                continue;
            }
            let mut new = Cloth::new(w.clone(), s, |p| p);
            new.pin(hem(c, w).into_iter().map(|knot| Pin { knot, to: Hold::Wearer, at: Vec3::ZERO, group: 0 }));
            let all: Vec<Vec3> = (0..w.knots.len() as u32).map(at).collect();
            new.put(&all);
            self.cloths.list.insert(e.id, new);
        }
    }
    /// Feste Punkte dorthin, wo ihr Halt jetzt ist
    fn lead_cloth(&self, e: &Entity, c: &mut Cloth) {
        let s = e.scale.x;
        if let Some(who) = &e.char {
            let w = c.weave.clone();
            let far = c.pins.first().map(|p| skinned(who, &w.knots[p.knot as usize], s).distance(c.p[p.knot as usize]));
            if far.is_some_and(|f| f > 2.5 || f.is_nan()) {
                // Versetzt worden: ohne Schwung neu ansetzen
                let all: Vec<Vec3> = w.knots.iter().map(|k| skinned(who, k, s)).collect();
                c.put(&all);
            }
            c.lead(|p| match p.to {
                Hold::Thing(t) => self.hold_at(t, p.at),
                Hold::World => Some(p.at),
                Hold::Wearer => Some(skinned(who, &w.knots[p.knot as usize], s)),
            });
            return;
        }
        c.lead(|p| match p.to {
            Hold::Thing(t) => self.hold_at(t, p.at),
            _ => Some(p.at),
        });
    }
    fn hold_at(&self, t: End, p: Vec3) -> Option<Vec3> {
        if let Some(w) = self.wrecks.list.get(&t.id) {
            return w.carry(p);
        }
        let (o, q): (Vec3, Quat) = self.end_at(t)?;
        Some(o + q * p)
    }
    fn bodies_near(&self, lo: Vec3, hi: Vec3) -> Vec<Limb> {
        let mut out = vec![];
        for e in self.entities.of(CHAR).filter(|e| e.visible && !e.is_off()) {
            let Some(c) = &e.char else { continue };
            let r = c.desc.height * e.scale.x * 1.2;
            let mid = c.anim.global.first().map_or(e.pos, |g| g.1);
            if mid.distance(mid.clamp(lo, hi)) < r
                && let Some(k) = self.chars.get(&c.name)
            {
                limbs_of(e, c, &k.doll, self.dt, &mut out);
            }
        }
        out.retain(|l| {
            let (a, b) = (l.a[1].min(l.b[1]) - l.r, l.a[1].max(l.b[1]) + l.r);
            a.cmple(hi).all() && b.cmpge(lo).all()
        });
        out
    }
    /// Boden und Körper unter und neben dem Stoff
    fn walls(&self, c: &Cloth, own: u32, lo: Vec3, hi: Vec3) -> Vec<Wall> {
        let mut out = self.phys.walls(&c.p, &c.v, (lo, hi), own, self.dt);
        if let Some(h) = &self.height {
            for (k, p) in c.p.iter().enumerate() {
                let y = h.at(p.x, p.z);
                if p.y < y + 0.12 {
                    let n = Vec3::new(
                        h.at(p.x - 0.2, p.z) - h.at(p.x + 0.2, p.z),
                        0.4,
                        h.at(p.x, p.z - 0.2) - h.at(p.x, p.z + 0.2),
                    );
                    out.push(Wall {
                        knot: k as u32,
                        at: Vec3::new(p.x, y, p.z),
                        normal: n.normalize(),
                        vel: Vec3::ZERO,
                    });
                }
            }
        }
        out
    }
}
