//! Deckung aus der Umgebung: Mauern, Kisten, Fässer, Türrahmen, Ecken. Jeder Rand des Netzes, hinter dem etwas steht,
//! wird einmal abgetastet, und danach nur noch die Kacheln, die sich geändert haben. Wer nie fragt, zahlt nichts.
//! Fahrzeuge stehen nicht im Netz: Wo sie gerade Schutz geben, rechnet erst die Frage aus.
use super::{Ai, Nav, sense::sight_clear};
use crate::{
    phys::{Beam, Sight},
    world::World,
};
use glam::Vec3;
use skald_nav::{Spot, Tile};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Ein Platz an einer Deckung
#[derive(Clone, Copy, Debug)]
pub struct Cover {
    pub at: Vec3,
    /// Dorthin steht das, was schützt
    pub dir: Vec3,
    /// Man kann im Stehen darüber schießen und muss sich dahinter ducken
    pub low: bool,
    /// Ein Schritt nach links oder rechts, mit dem Gesicht zur Deckung, und man sieht daran vorbei
    pub lean: [bool; 2],
}
/// Gesucht wird Schutz vor allen `foes` (Orte der Füße)
#[derive(Clone, Debug)]
pub struct Guard {
    pub from: Vec3,
    pub foes: Vec<Vec3>,
    pub radius: f32,
    /// Näher als so darf kein Gegner sein
    pub near: f32,
    /// Plätze, an denen schon jemand ist
    pub apart: Vec<Vec3>,
    /// Nur, wo man auch schießen kann
    pub shoot: bool,
    pub most: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Hide {
    pub cover: Cover,
    pub score: f32,
}
#[derive(Clone, Default)]
pub(super) struct Covers {
    on: bool,
    /// Festgehaltene Stände teilen sie sich, solange sich nichts ändert
    tiles: Arc<BTreeMap<(i32, i32), Arc<Vec<Cover>>>>,
    /// Kacheln, die neu müssen
    due: BTreeSet<(i32, i32)>,
}
impl Covers {
    pub fn stale(&mut self, list: &[Arc<Tile>]) {
        if self.on {
            self.due.extend(list.iter().map(|t| t.at));
        }
    }
    /// Diese Kacheln gibt es nicht mehr
    pub fn forget(&mut self, list: &[(i32, i32)]) {
        for t in list {
            self.due.remove(t);
            Arc::make_mut(&mut self.tiles).remove(t);
        }
    }
}

/// Alle so vielen Meter ein Platz am Rand
const EACH: f32 = 1.2;
/// Schultern geduckt, Augen im Stehen
const LOW: f32 = 0.95;
const HIGH: f32 = 1.5;
/// Halbe Breite, die geschützt sein muss
const SIDE: f32 = 0.25;
/// Ein Schritt zur Seite, und so weit muss man dort sehen
const STEP: f32 = 0.9;
const VIEW: f32 = 3.0;
/// Augen eines Gegners
const EYE: Vec3 = Vec3::new(0.0, 1.62, 0.0);
/// So viele Plätze werden mit Sehstrahlen geprüft
const FINALS: usize = 12;

/// Rechts von jemandem, der dorthin schaut
fn right(dir: Vec3) -> Vec3 {
    dir.cross(Vec3::Y)
}

impl Nav {
    /// Ab jetzt weiß das Netz, wo Deckung ist
    pub fn find_covers(&mut self, w: &World) {
        if self.covers.on {
            return;
        }
        self.covers.on = true;
        self.covers.due = self.nets[0].mesh.tiles().into_iter().collect();
        self.renew_covers(w, usize::MAX);
    }
    /// Höchstens `most` Kacheln neu abtasten. Fast immer gibt es keine
    pub(super) fn renew_covers(&mut self, w: &World, most: usize) {
        if self.covers.due.is_empty() {
            return;
        }
        let list: Vec<_> = self.covers.due.iter().copied().take(most).collect();
        let reach = self.nets[0].desc.radius + 0.7;
        let mut rims: Vec<((i32, i32), Vec3, Vec3)> = vec![];
        for t in &list {
            self.covers.due.remove(t);
            Arc::make_mut(&mut self.covers.tiles).remove(t);
            let m = &self.nets[0].mesh;
            let Some(slot) = m.slot(*t) else { continue };
            for (a, b, mid) in m.shut(slot) {
                let way = (b - a).with_y(0.0);
                let out = right(way.normalize_or_zero());
                let out = if out.dot(a - mid) < 0.0 { -out } else { out };
                let n = (way.length() / EACH).ceil().max(1.0);
                // Ganz kurze Kanten sind Ecken, die gehören zu ihren Nachbarn
                if out != Vec3::ZERO && way.length() > 0.3 {
                    rims.extend((0..n as usize).map(|i| (*t, a.lerp(b, (i as f32 + 0.5) / n), out)));
                }
            }
        }
        let beams: Vec<Beam> = rims
            .iter()
            .flat_map(|(_, at, dir)| {
                let (r, dir) = (right(*dir), *dir);
                let ray = |side: f32, y: f32, max: f32| Beam { from: *at + r * side + Vec3::Y * y, dir, max };
                [
                    ray(0.0, LOW, reach),
                    ray(-SIDE, LOW, reach),
                    ray(SIDE, LOW, reach),
                    ray(0.0, HIGH, reach),
                    ray(-STEP, HIGH, VIEW),
                    ray(STEP, HIGH, VIEW),
                ]
            })
            .collect();
        let s = Sight { loose: false, ..Default::default() };
        let hits = w.phys.looks(&beams, 0.0, w.height.as_deref(), &s);
        let m = &self.nets[0].mesh;
        for ((tile, at, dir), h) in rims.iter().zip(hits.chunks(6)) {
            if h[..3].iter().any(|h| h.is_none()) {
                continue;
            }
            let low = h[3].is_none();
            // Vorbeischauen kann nur, wer dort auch stehen kann
            let stand = |side: f32| m.nearest(*at + right(*dir) * side, 0.3, 0.6).is_some();
            let lean = [!low && h[4].is_none() && stand(-STEP), !low && h[5].is_none() && stand(STEP)];
            let all = Arc::make_mut(&mut self.covers.tiles).entry(*tile).or_default();
            Arc::make_mut(all).push(Cover { at: *at, dir: *dir, low, lean });
        }
    }
    /// Alles bekannte im Umkreis
    pub fn shields(&self, at: Vec3, reach: f32) -> Vec<Cover> {
        let r = &self.nets[0].mesh.raster;
        let (x, z) = ([at.x - reach, at.x + reach].map(|v| r.tile(v)), [at.z - reach, at.z + reach].map(|v| r.tile(v)));
        let all = self.covers.tiles.range((x[0], i32::MIN)..=(x[1], i32::MAX));
        let all = all.filter(|(t, _)| (z[0]..=z[1]).contains(&t.1)).flat_map(|(_, c)| c.iter());
        all.filter(|c| c.at.distance_squared(at) < reach * reach).copied().collect()
    }
    /// Plätze hinter Fahrzeugen, die gerade stehen
    fn cars(&self, w: &World, at: Vec3, reach: f32) -> Vec<Cover> {
        let mut out = vec![];
        for v in w.garage.iter().flat_map(|g| g.cars.values()) {
            let (p, rot) = (v.car.origin(), v.car.s.rot);
            if v.car.s.vel.length() > 0.5 || p.distance(at) > reach + 3.0 || (rot * Vec3::Y).y < 0.8 {
                continue;
            }
            let [long, wide, high] = v.make.desc.size.map(|v| v * 0.5);
            let (ahead, side) = ((rot * Vec3::NEG_Z).with_y(0.0).normalize(), (rot * Vec3::X).with_y(0.0).normalize());
            // An jeder Längsseite zwei, vor und hinter ihm einer
            for (a, b) in [(0.5, 1.0), (-0.5, 1.0), (0.5, -1.0), (-0.5, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
                let dir = if b == 0.0 { -ahead * a } else { -side * b };
                let rim = ahead * a * long + side * b * wide - dir * 0.5;
                let Some(s) = self.nets[0].mesh.nearest(p + rim, 0.4, 1.0) else { continue };
                let low = high * 2.0 < HIGH;
                let lean =
                    if low || b == 0.0 { [!low; 2] } else { [ahead * a, -ahead * a].map(|d| right(dir).dot(d) < 0.0) };
                out.push(Cover { at: s.at, dir, low, lean });
            }
        }
        out
    }
}
impl Ai {
    /// Die besten Plätze, an denen einen keiner der Gegner sieht, bester zuerst
    pub fn hide(&mut self, w: &World, q: &Guard) -> Vec<Hide> {
        let Some(nav) = &mut self.nav else { return vec![] };
        nav.find_covers(w);
        let Some(from) = nav.spot(0, q.from) else { return vec![] };
        let mut all = nav.shields(q.from, q.radius);
        all.extend(nav.cars(w, q.from, q.radius));
        let fair = |c: &Cover| {
            if q.shoot && !c.low && c.lean == [false; 2] || q.apart.iter().any(|p| p.distance(c.at) < 1.3) {
                return None;
            }
            // Wie gut es zwischen ihm und jedem Gegner steht: ab 65 Grad daneben gar nicht mehr
            let mut good = 1.0f32;
            for f in &q.foes {
                let d = (*f - c.at).with_y(0.0);
                if d.length() < q.near {
                    return None;
                }
                good = good.min((d.normalize_or_zero().dot(c.dir) - 0.42) / 0.45);
            }
            let use_of = if c.low || c.lean != [false; 2] { 0.2 } else { 0.0 };
            let far = c.at.distance(q.from) / q.radius.max(1.0);
            (good > 0.0).then_some(Hide { cover: *c, score: 0.45 * good + use_of + 0.35 * (1.0 - far) })
        };
        let mut all: Vec<Hide> = all.iter().filter_map(fair).collect();
        let best = |a: &Hide, b: &Hide| b.score.total_cmp(&a.score);
        all.sort_by(best);
        all.truncate(FINALS);
        if all.is_empty() {
            return all;
        }
        // Was auf dem Weg weiter ist als in der Luft, verliert
        let mut scratch = std::mem::take(&mut nav.scratch);
        let ways = nav.nets[0].mesh.field(&mut scratch, from, &nav.filter(&Default::default()), q.radius * 2.0 + 8.0);
        nav.scratch = scratch;
        all.retain_mut(|h| {
            let spot: Option<Spot> = nav.nets[0].mesh.nearest(h.cover.at, 0.5, 0.8);
            let Some(d) = spot.and_then(|s| ways.distance(s)) else { return false };
            h.score -= 0.35 * ((d - h.cover.at.distance(q.from)) / q.radius.max(1.0)).clamp(0.0, 1.0);
            let hidden = |f: &Vec3| !sight_clear(w, *f + EYE, h.cover.at + Vec3::Y * LOW);
            h.score > 0.0 && q.foes.iter().all(hidden)
        });
        all.sort_by(best);
        all.truncate(q.most);
        all
    }
}
