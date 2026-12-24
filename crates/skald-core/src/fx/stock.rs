//! Was die Karte noch nicht gesehen hat, und die Tabelle der Arten, auf die lebende Teilchen verweisen.
//! Das Spiel kennt nur Anzahl und Lebensdauer. Wo ein Teilchen gerade fliegt, weiß allein die Karte.
use super::{
    Fx,
    homes::Homes,
    looks::{Looks, Who},
};
use crate::{
    effects::{EffectDesc, EmitterDesc, Library},
    scene::Rng,
};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use skald_render::{EffectBatch, EffectKind, EffectsView};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

/// Mehr Arten zugleich wären ein Fehler im Skript, etwa eine zufällige Schwere bei jedem Aufruf
const KINDS: usize = 2048;

/// Was außerhalb der Effekte liegt und doch zählt
pub struct Scenery<'a> {
    /// Fern von allen Kameras entsteht nichts
    pub cams: &'a [Vec3],
    /// So viel von dem, was in Massen fliegt
    pub share: f32,
    pub wind: Vec3,
    /// Zeile + 1 eines Dings im Bild, 0 = nicht zu sehen
    pub row: &'a dyn Fn(u32) -> u32,
}
struct Due {
    nr: u64,
    born: f64,
    until: f64,
    range: f32,
    always: bool,
    batch: EffectBatch,
}
/// Vorlagen eines Effekts, der aus anderen Teilchen entsteht
struct Brood {
    effect: Arc<EffectDesc>,
    first: usize,
    n: usize,
}
pub(super) struct Stock {
    /// Unterscheidet Welten. Nur für den Renderer, kein Zufall im Spiel hängt daran
    world: u64,
    pub now: f64,
    until: f64,
    kinds: Vec<(EffectKind, f64)>,
    models: Vec<EffectBatch>,
    pub looks: Looks,
    broods: Vec<Brood>,
    due: Vec<Due>,
    homes: Homes,
    nr: u64,
    /// Letzter Stoß, den der Renderer bekommen hat
    shown: AtomicU64,
    /// Zahl der lebenden Teilchen, geschätzt: Ende in Hundertsteln einer Sekunde und wie viele dann vergehen
    alive: BTreeMap<u64, u64>,
    /// Dass eine Zahl keine war, steht schon im Protokoll
    warned: bool,
    /// Stöße bleiben bis zu ihrem Ende, statt nur bis die Karte sie kennt
    pub stays: bool,
}
impl Default for Stock {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            world: NEXT.fetch_add(1, Ordering::Relaxed),
            now: 0.0,
            until: 0.0,
            kinds: vec![],
            models: vec![],
            looks: Looks::default(),
            broods: vec![],
            due: vec![],
            homes: Homes::default(),
            nr: 0,
            shown: AtomicU64::new(0),
            alive: BTreeMap::new(),
            warned: false,
            stays: false,
        }
    }
}
impl Stock {
    pub fn step(&mut self, dt: f32) {
        self.now += dt as f64;
        let (now, shown) = (self.now, self.shown.load(Ordering::Relaxed));
        self.due.retain(|d| d.until > now && (self.stays || d.nr > shown));
        while self.alive.first_key_value().is_some_and(|(end, _)| *end as f64 <= now * 100.0) {
            self.alive.pop_first();
        }
    }
    pub fn flying(&self) -> impl Iterator<Item = (&EffectBatch, &EffectKind, f32)> {
        let on = self.due.iter().filter(|d| self.stays && d.until > self.now);
        on.map(|d| (&d.batch, &self.kinds[d.batch.kind as usize].0, (self.now - d.born) as f32))
    }
    /// Fliegt womöglich noch etwas?
    pub fn busy(&self) -> bool {
        self.until > self.now
    }
    pub fn count(&self) -> usize {
        self.alive.values().sum::<u64>() as usize
    }
    /// Platz einer Art in der Tabelle. Sie bleibt dort, bis das letzte Teilchen vergangen ist
    fn kind(&mut self, k: EffectKind, until: f64) -> Result<u32> {
        let now = self.now;
        if let Some(i) = self.kinds.iter().position(|s| s.0 == k) {
            self.kinds[i].1 = self.kinds[i].1.max(until);
            return Ok(i as u32);
        }
        let i = match self.kinds.iter().position(|s| s.1 < now) {
            Some(i) => i,
            None => {
                ensure!(self.kinds.len() < KINDS, "more than {KINDS} different kinds of particles at once");
                self.kinds.push((k, until));
                self.kinds.len() - 1
            }
        };
        self.kinds[i] = (k, until);
        Ok(i as u32)
    }
    /// Platz für eine Quelle, 0 = keiner frei
    pub fn home(&mut self, id: u32, at: (Vec3, Quat, f32), life: f32) -> u32 {
        self.homes.take(id, at, self.now, self.now + life as f64 + 0.1)
    }
    /// Die Quelle steht jetzt dort
    pub fn settle(&mut self, id: u32, pos: Vec3, rot: Quat) {
        self.homes.settle(id, pos, rot);
    }
    /// Eine Zahl, die keine ist, etwa die Richtung eines Vektors ohne Länge, breitete sich über das ganze Bild aus
    fn accepts(&mut self, e: &EmitterDesc, b: &EffectBatch) -> bool {
        let rest = [b.spread, b.outward, e.gravity, e.drag, e.wind];
        let all: [&[f32]; 9] = [&b.pos, &b.step, &b.area, &b.vel, &b.rot, &b.tint, &b.life, &b.size, &rest];
        let good = all.iter().all(|v| v.iter().all(|x| x.is_finite()));
        if !good && !std::mem::replace(&mut self.warned, true) {
            log::warn!(
                "Particles were left out: their place, speed, size or color is not a number. Normalizing a vector \
                 of length 0 in a script does that"
            );
        }
        good
    }
    /// Vorlagen für die Kinder eines Teilchens, das spätestens zur Zeit `until` vergeht
    fn brood(&mut self, l: &Library, name: &str, until: f64) -> Result<Option<(u32, u32)>> {
        if name.is_empty() {
            return Ok(None);
        }
        let e = l.get(name)?.clone();
        let own: Vec<&EmitterDesc> = e.emitter.iter().filter(|x| x.burst > 0).collect();
        let b = match self.broods.iter().position(|b| Arc::ptr_eq(&b.effect, &e)) {
            Some(i) => i,
            None => {
                let first = self.models.len();
                self.models.extend(own.iter().map(|x| x.batch(0)));
                self.broods.push(Brood { effect: e.clone(), first, n: own.len() });
                self.broods.len() - 1
            }
        };
        let (first, n) = (self.broods[b].first, self.broods[b].n);
        for (i, x) in own.iter().enumerate() {
            let end = until + x.life[1] as f64 + 0.1;
            let look = self.looks.place(x, None, self.now, end)?;
            self.models[first + i].kind = self.kind(EffectKind { own: look, ..x.kind(None) }, end)?;
            self.until = self.until.max(end);
        }
        Ok(Some((first as u32, n as u32)))
    }
    /// Die neue Welt übernimmt alles, was in der alten noch flog
    pub fn inherit(&mut self, old: &mut Stock, by: Vec3) {
        *self = Self { stays: self.stays, ..std::mem::take(old) };
        self.looks.orphan();
        for d in &mut self.due {
            d.batch.pos = (Vec3::from(d.batch.pos) + by).into();
        }
        self.homes.orphan(by);
    }
    /// Dinge, auf denen seit dem letzten Bild etwas entstand: jedes einmal, aufsteigend
    pub fn things(&self) -> Vec<u32> {
        let shown = self.shown.load(Ordering::Relaxed);
        let new = self.due.iter().filter(|d| d.nr > shown && d.batch.thing > 0);
        let mut all: Vec<u32> = new.map(|d| d.batch.thing).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    /// Ohne Druckwellen, die kommen von den Quellen
    pub fn view(&self, s: &Scenery) -> EffectsView {
        let shown = self.shown.swap(self.nr, Ordering::Relaxed);
        let seen = |d: &&Due| d.nr > shown && d.until > self.now;
        let mut batches = vec![];
        for d in self.due.iter().filter(seen) {
            let mut b = d.batch;
            if !s.cams.iter().any(|c| c.distance_squared(b.pos.into()) <= d.range * d.range) {
                continue;
            }
            if !d.always && s.share != 1.0 {
                b.count = (b.count as f32 * s.share + (b.seed & 0xffff) as f32 / 65536.0) as u32;
            }
            b.age = (self.now - d.born) as f32;
            let there = b.thing == 0 || {
                b.thing = (s.row)(b.thing);
                b.thing > 0
            };
            if b.count > 0 && there {
                batches.push(b);
            }
        }
        EffectsView {
            world: self.world,
            now: self.now,
            until: self.until,
            nr: self.nr,
            wind: s.wind,
            kinds: if self.until > self.now { self.kinds.iter().map(|k| k.0).collect() } else { vec![] },
            looks: if self.until > self.now { self.looks.view() } else { vec![] },
            models: self.models.clone(),
            batches,
            homes: self.homes.view(),
            gusts: vec![],
            flows: vec![],
        }
    }
}

impl Fx {
    /// `n` Teilchen einer Quelle entstehen jetzt oder entstanden vor `late` Sekunden. `who`: sie hat eigene Werte für
    /// ihren Shader. `set` trägt Ort, Drehung und Farbe ein
    pub(super) fn release(
        &mut self,
        l: &Library,
        e: &EmitterDesc,
        range: f32,
        (n, late, who): (u32, f64, Who),
        set: impl FnOnce(&mut EffectBatch),
    ) -> Result<()> {
        if !e.model.is_empty() && !self.stock.stays {
            let mut b = EffectBatch { count: n, ..e.batch(0) };
            set(&mut b);
            if self.stock.accepts(e, &b) {
                self.pieces.add(e, &b, &mut self.rng);
            }
            return Ok(());
        }
        let mut batch = EffectBatch { count: n, seed: seed(&mut self.rng), ..e.batch(0) };
        set(&mut batch);
        let s = &mut self.stock;
        if !s.accepts(e, &batch) {
            return Ok(());
        }
        // Auf der Karte ist sie eine halbe Zahl, darüber wäre sie unendlich
        batch.tint = batch.tint.map(|v| v.clamp(0.0, 6e4));
        let until = s.now + e.life[1] as f64 + 0.1;
        s.until = s.until.max(until);
        let child = s.brood(l, &e.child, until)?;
        let look = s.looks.place(e, who, s.now, until)?;
        let kind = s.kind(EffectKind { own: look, ..e.kind(child) }, until)?;
        batch.kind = kind;
        self.lamps.add(e, s.kinds[kind as usize].0, &batch, s.now - late, &mut self.rng);
        s.nr += 1;
        let end = s.now + (e.life[0] + e.life[1]) as f64 * 0.5;
        *s.alive.entry((end * 100.0).round() as u64).or_default() += n as u64;
        s.due.push(Due { nr: s.nr, born: s.now - late, until, range, always: e.always, batch });
        Ok(())
    }
}
fn seed(r: &mut Rng) -> u32 {
    (r.next() >> 32) as u32
}
