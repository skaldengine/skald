//! Schläge und Druckwellen: Welche Bindungen reißen, und was danach noch zusammenhängt.
use super::{Grip, Lump, NONE, grip, stuff_name};
use crate::{
    phys::Contact,
    world::{Blast, Event, Stir, World},
};
use glam::Vec3;
use std::collections::VecDeque;

/// Ein Schlag auf ein zerbrechliches Ding
#[derive(Clone, Copy, Debug)]
pub struct Smash {
    pub at: Vec3,
    /// Ns
    pub impulse: Vec3,
    /// So weit reicht er in m, 0 = wie es dem Stoff und der Wucht entspricht
    pub radius: f32,
    /// Tempo des Treffers in m/s, 0 = unbekannt. Schnelles schlägt durch, Langsames schiebt nur
    pub speed: f32,
    /// Vom Rechnen der Körper gemeldet: welches Stück er traf, 0 = das ganze Ding. Der Stoß steckt dann schon in der
    /// Bewegung von allem, was lose war
    pub felt: Option<u32>,
}
impl Smash {
    /// Was der Stoß im Stoff anrichtet, Ns
    fn bite(&self) -> f32 {
        self.impulse.length() * self.edge()
    }
    fn edge(&self) -> f32 {
        (self.speed / 12.0).clamp(1.0, 9.0).sqrt()
    }
}
/// Eine gerissene Bindung
#[derive(Clone, Copy)]
pub(super) struct Tear {
    pub at: Vec3,
    pub area: f32,
}
/// Ein Schlag, der nicht reicht, hinterlässt diesen Anteil als Schaden
const LASTING: f32 = 0.5;
/// So viel vom Stoß geht höchstens in Risse, der Rest bewegt weiter
const SPENT: f32 = 0.6;
/// So lange gleiten Stücke, die auf einmal zerfallen
const SLICK: f32 = 1.4;
/// So viele Bilder rechnet ein Trümmerfeld seine Last nach
const BUSY: u32 = 150;

/// Schaden an einer Bindung, 1 = sie reißt. Weit weg vom Schlag spürt sie nichts.
fn harm(s: &Smash, reach: f32, at: Vec3, area: f32, g: &Grip) -> f32 {
    let d = at.distance(s.at) / reach;
    s.bite() * (-d * d).exp() / (area.max(g.least).max(1e-6) * g.tough)
}

impl World {
    /// Zuschlagen. Gibt zurück, wie viel vom Schwung das Zerbrechen verbraucht hat: 0 = es hielt, 1 = alles
    pub fn smash(&mut self, id: u32, s: &Smash) -> f32 {
        let Some(shards) = self.wrecks.list.get(&id).map(|w| w.shards.clone()).or_else(|| self.breakable(id).cloned())
        else {
            return 0.0;
        };
        let g = grip(&shards);
        let j = s.bite();
        let reach = if s.radius > 0.0 { s.radius } else { g.reach * (1.0 + (1.0 + j / 60.0).ln() * 0.55) };
        let whole = !self.wrecks.list.contains_key(&id);
        if whole {
            // Erst nachsehen, ob überhaupt etwas reißt: Ein Kratzer zerlegt noch keine Mauer
            let e = self.get(id).unwrap();
            let (at, size) = (e.xform(), (e.scale.x * e.scale.y * e.scale.z).powf(2.0 / 3.0));
            let n = shards.bonds.len();
            let old = self.wrecks.dents.entry(id).or_insert_with(|| vec![0.0; n]);
            let mut torn = false;
            for (b, old) in shards.bonds.iter().zip(old) {
                let h = harm(s, reach, at.transform_point3(b.at), b.area * size, &g);
                torn |= *old + h >= 1.0;
                // Ganz schwache Stöße ermüden nichts, sonst zerfiele alles, was lange rollt
                *old += if *old + h < 1.0 && h > 0.15 { h * LASTING } else { 0.0 };
            }
            if !torn || !self.take_apart(id) {
                return 0.0;
            }
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        // Das nächste Stück zuerst mit all seinen Bindungen, dann das übernächste, bis der Stoß verbraucht ist:
        // So schlägt eine Kugel ein Loch, statt die ganze Mauer zu lockern
        let mut hit: Vec<(f32, usize)> = vec![];
        for (k, b) in w.bonds.iter().enumerate() {
            hit.push((b.hurt + harm(s, reach, w.bond_at(b), w.area(b.of), &g), k));
        }
        let away: Vec<f32> = (0..w.chips.len()).map(|k| w.spot(k).distance_squared(s.at)).collect();
        let far = |k: usize| {
            let b = &w.shards.bonds[w.bonds[k].of as usize];
            away[b.a as usize].min(away[b.b as usize])
        };
        hit.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)).then(a.1.cmp(&b.1)));
        let (mut tears, mut left) = (vec![], j * SPENT);
        for (h, k) in hit {
            let b = w.bonds[k];
            let (at, area) = (w.bond_at(&b), w.area(b.of));
            let cost = area * g.tough * (1.0 - b.hurt);
            if h >= 1.0 && (tears.is_empty() || cost <= left) {
                left -= cost;
                tears.push(Tear { at, area });
                w.bonds[k].hurt = f32::MAX;
            } else if h - b.hurt > 0.15 {
                w.bonds[k].hurt += ((h - b.hurt) * LASTING).min(0.9 - b.hurt.min(0.9));
            }
        }
        w.bonds.retain(|b| b.hurt < f32::MAX);
        // Ein Brocken, der irgendwo aufschlägt, spränge sonst mit demselben Schwung noch einmal hoch. Was eben noch
        // heil war, birst zur Seite
        let loose = |c: &super::Chip| w.lump(c).is_some_and(|l| !l.fixed);
        let landed = s.felt.is_some_and(|k| k > 0 && w.chips.get(k as usize - 1).is_some_and(loose));
        let push = |c: &super::Chip| match s.felt {
            Some(_) if landed || loose(c) => (0.0, if whole { 0.35 } else { 0.0 }),
            _ => (0.7, 0.35),
        };
        let push: Vec<_> = w.chips.iter().map(push).collect();
        if tears.is_empty() {
            self.shove_chips(id, s, reach, &push);
            return 0.0;
        }
        self.part(id);
        self.shove_chips(id, s, reach, &push);
        self.tell_break(id, &tears);
        ((1.0 - (left + j * (1.0 - SPENT)) / j.max(1e-3)) / s.edge()).clamp(0.12, 1.0)
    }
    /// Stoß auf die losen Klumpen in der Nähe verteilen. `push`: Anteil nach vorn und zur Seite für jedes Stück
    fn shove_chips(&mut self, id: u32, s: &Smash, reach: f32, push: &[(f32, f32)]) {
        let Some(w) = self.wrecks.list.get(&id) else { return };
        // Ein Treffer nimmt mit, was vor ihm liegt. Verteilt auf die halbe Wand bliebe er darin stecken
        let wide = reach * if s.speed > 0.0 { 0.6 } else { 1.4 };
        let mut near: Vec<(usize, usize, f32, f32, Vec3)> = vec![];
        for (k, c) in w.chips.iter().enumerate().filter(|(_, c)| c.lump != NONE) {
            let (l, p) = (&w.clumps[c.lump as usize], w.spot(k));
            let d = p.distance(s.at) / wide;
            if !l.fixed && !l.dead && d < 2.0 {
                near.push((k, c.lump as usize, (-d * d).exp(), c.mass, p));
            }
        }
        let all: f32 = near.iter().map(|n| n.2 * n.3).sum();
        let j = s.impulse;
        for (of, l, k, mass, p) in near {
            let (ahead, aside) = push[of];
            // Nahe Stücke fliegen auch zur Seite weg, nicht nur nach vorne
            let out = (p - s.at).normalize_or_zero() * j.length() * aside;
            let share = (j * ahead + out) * (k * mass / all.max(1e-3));
            self.phys.push_clump(w.clumps[l].body, share, p, 16.0);
        }
    }
    /// Druckwelle: Jede Bindung spürt den Druck an ihrem Ort. Stoßen tut sie danach `Phys::blast`.
    pub(in crate::world) fn blast_wrecks(&mut self, b: &Blast) {
        let ids: Vec<u32> = self
            .entities
            .iter()
            .filter(|e| {
                let r = self.wrecks.kinds.get(&e.model).and_then(|_| self.models.get(&e.model));
                r.is_some_and(|m| {
                    let mid = e.xform().transform_point3(m.center);
                    e.breaks && mid.distance(b.pos) < b.radius + m.radius * e.scale.max_element()
                })
            })
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(shards) = self.breakable(id).cloned() else { continue };
            let (g, e) = (grip(&shards), self.get(id).unwrap());
            let at = e.xform();
            let whole = !self.wrecks.list.contains_key(&id);
            let over = |p: Vec3| b.at(p).0 / g.tough;
            if whole && !shards.bonds.iter().any(|x| over(at.transform_point3(x.at)) >= 1.0) {
                continue;
            }
            if !self.take_apart(id) {
                continue;
            }
            let w = self.wrecks.list.get_mut(&id).unwrap();
            let mut tears = vec![];
            for mut x in std::mem::take(&mut w.bonds) {
                let (p, area) = (w.bond_at(&x), w.area(x.of));
                x.hurt += over(p);
                if x.hurt >= 1.0 { tears.push(Tear { at: p, area }) } else { w.bonds.push(x) }
            }
            if !tears.is_empty() {
                self.part(id);
                self.tell_break(id, &tears);
            }
        }
    }
    /// Alles auf einmal zerfallen lassen
    pub fn crumble(&mut self, id: u32) -> bool {
        if !self.take_apart(id) {
            return false;
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        w.chips.iter_mut().for_each(|c| c.anchor = false);
        let bonds = std::mem::take(&mut w.bonds);
        let tears: Vec<Tear> = bonds.iter().map(|b| Tear { at: w.bond_at(b), area: w.area(b.of) }).collect();
        self.part(id);
        // Passgenaue Stücke blieben sonst aufeinander stehen wie eine Trockenmauer
        let w = self.wrecks.list.get_mut(&id).unwrap();
        w.slick = SLICK;
        w.clumps.iter().filter(|l| !l.dead).for_each(|l| self.phys.slip(l.body, 0.04));
        for (k, c) in w.chips.iter().enumerate().filter(|(_, c)| c.lump != NONE) {
            let to = Vec3::new(self.rng.range(-1.0, 1.0), self.rng.range(-0.3, 0.2), self.rng.range(-1.0, 1.0));
            self.phys.push_clump(w.clumps[c.lump as usize].body, to * c.mass * 1.4, w.spot(k), 1.5);
        }
        self.tell_break(id, &tears);
        true
    }
    /// Nach gerissenen Bindungen: Was nicht mehr zusammenhängt, wird ein eigener Klumpen
    pub(super) fn part(&mut self, id: u32) {
        let now = self.time;
        let Some(w) = self.wrecks.list.get_mut(&id) else { return };
        let n = w.chips.len();
        let mut next: Vec<Vec<u32>> = vec![vec![]; n];
        for b in &w.bonds {
            let s = &w.shards.bonds[b.of as usize];
            next[s.a as usize].push(s.b);
            next[s.b as usize].push(s.a);
        }
        let mut group = vec![NONE; n];
        let mut groups: Vec<(u32, Vec<usize>, bool)> = vec![];
        for k in 0..n {
            if group[k] != NONE || w.chips[k].lump == NONE {
                continue;
            }
            let (me, lump) = (groups.len() as u32, w.chips[k].lump);
            let (mut all, mut held) = (vec![], false);
            let mut todo = VecDeque::from([k]);
            group[k] = me;
            while let Some(c) = todo.pop_front() {
                all.push(c);
                held |= w.chips[c].anchor && w.clumps[lump as usize].fixed;
                for &o in &next[c] {
                    if group[o as usize] == NONE && w.chips[o as usize].lump == lump {
                        group[o as usize] = me;
                        todo.push_back(o as usize);
                    }
                }
            }
            groups.push((lump, all, held));
        }
        for old in 0..w.clumps.len() as u32 {
            let l = w.clumps[old as usize].clone();
            if l.dead {
                continue;
            }
            let mut mine: Vec<&(u32, Vec<usize>, bool)> = groups.iter().filter(|g| g.0 == old).collect();
            // Der alte Körper bleibt bei dem, was steht. Bei losen Klumpen behält ihn der größte Rest
            mine.sort_by_key(|g| std::cmp::Reverse((g.2, g.1.len())));
            let stay = if l.fixed { mine.iter().filter(|g| g.2).count() } else { 1 };
            for g in mine.iter().skip(stay) {
                let bodies: Vec<_> = g.1.iter().map(|c| w.chips[*c].body).collect();
                let body = self.phys.split_clump(l.body, &bodies, id);
                let to = w.clumps.len() as u32;
                let wait = 1.0;
                g.1.iter().for_each(|c| w.chips[*c].lump = to);
                let count = g.1.len() as u32;
                w.clumps.push(Lump { body, fixed: false, count, calm: 0.0, fade: 0.0, born: now, wait, ..l });
            }
            let left: usize = mine.iter().take(stay).map(|g| g.1.len()).sum();
            let l = &mut w.clumps[old as usize];
            l.count = left as u32;
            if left == 0 {
                self.phys.drop_clump(l.body);
                l.dead = true;
            }
        }
        w.busy = BUSY;
        self.wrecks.patience(id, &self.scene.physics, &mut self.rng);
    }
    /// Skripten, Lautsprechern und Teilchen sagen, was gebrochen ist
    pub(super) fn tell_break(&mut self, id: u32, tears: &[Tear]) {
        let Some(w) = self.wrecks.list.get(&id) else { return };
        let (area, kind) = (tears.iter().map(|t| t.area).sum::<f32>(), stuff_name(w.shards.kind));
        let pos = tears.iter().map(|t| t.at * t.area).sum::<Vec3>() / area.max(1e-9);
        let own = self.phys.rules.kind_name(w.kind).to_string();
        let left = w.standing();
        let at: Vec<(Vec3, f32)> = tears.iter().map(|t| (t.at, t.area)).collect();
        self.sound_break(kind, &own, pos, area, &at);
        self.events.push(Event::Stir(Stir::Break { who: id, pos, area, left }));
    }
    /// Aufpralle des letzten Rechenschritts auf Zerbrechliches
    pub(crate) fn feel_wrecks(&mut self, touches: &[Contact]) {
        if self.wrecks.kinds.is_empty() {
            return;
        }
        for t in touches.iter().flat_map(|t| [*t, t.flip()]) {
            // Trümmer desselben Dings zerreiben sich nicht gegenseitig
            if t.a.id == t.b.id || t.speed < 1.2 {
                continue;
            }
            let s =
                Smash { at: t.pos, impulse: -t.normal * t.impulse, radius: 0.0, speed: t.speed, felt: Some(t.a.part) };
            let used = self.smash(t.a.id, &s);
            if used > 0.0 {
                // Die Wand gab nach: Was sie traf, fliegt mit dem Rest seines Schwungs weiter
                self.phys.go_on(t.b, t.a.id, -t.normal, t.speed * (1.0 - used) * 0.9);
            }
        }
    }
}
