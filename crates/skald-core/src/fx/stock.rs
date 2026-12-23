//! Was die Karte noch nicht gesehen hat, und die Tabelle der Arten, auf die lebende Teilchen verweisen.
//! Das Spiel kennt nur Anzahl und Lebensdauer. Wo ein Teilchen gerade fliegt, weiß allein die Karte.
use super::Fx;
use crate::{
    effects::{EffectDesc, EmitterDesc, Library},
    scene::Rng,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use skald_render::{EffectBatch, EffectKind, EffectsView};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

/// Mehr Arten zugleich wären ein Fehler im Skript, etwa eine zufällige Schwere bei jedem Aufruf
const KINDS: usize = 2048;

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
    broods: Vec<Brood>,
    due: Vec<Due>,
    nr: u64,
    /// Letzter Stoß, den der Renderer bekommen hat
    shown: AtomicU64,
    /// Zahl der lebenden Teilchen, geschätzt: Ende und Anzahl
    alive: Vec<(f64, u32)>,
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
            broods: vec![],
            due: vec![],
            nr: 0,
            shown: AtomicU64::new(0),
            alive: vec![],
            stays: false,
        }
    }
}
impl Stock {
    pub fn step(&mut self, dt: f32) {
        self.now += dt as f64;
        let (now, shown) = (self.now, self.shown.load(Ordering::Relaxed));
        self.due.retain(|d| d.until > now && (self.stays || d.nr > shown));
        self.alive.retain(|a| a.0 > now);
    }
    pub fn flying(&self) -> impl Iterator<Item = (&EffectBatch, &EffectKind, f32)> {
        let on = self.due.iter().filter(|d| self.stays && d.until > self.now);
        on.map(|d| (&d.batch, &self.kinds[d.batch.kind as usize].0, (self.now - d.born) as f32))
    }
    pub fn count(&self) -> usize {
        self.alive.iter().map(|a| a.1 as usize).sum()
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
            self.models[first + i].kind = self.kind(x.kind(None), end)?;
            self.until = self.until.max(end);
        }
        Ok(Some((first as u32, n as u32)))
    }
    /// Die neue Welt übernimmt alles, was in der alten noch flog
    pub fn inherit(&mut self, old: &mut Stock, by: Vec3) {
        *self = Self { stays: self.stays, ..std::mem::take(old) };
        for d in &mut self.due {
            d.batch.pos = (Vec3::from(d.batch.pos) + by).into();
        }
    }
    /// `cams`: alle Kameras, `share`: so viel von dem, was in Massen fliegt
    pub fn view(&self, cams: &[Vec3], share: f32, wind: Vec3) -> EffectsView {
        let shown = self.shown.swap(self.nr, Ordering::Relaxed);
        let seen = |d: &&Due| d.nr > shown && d.until > self.now;
        let mut batches = vec![];
        for d in self.due.iter().filter(seen) {
            let mut b = d.batch;
            if !cams.iter().any(|c| c.distance_squared(b.pos.into()) <= d.range * d.range) {
                continue;
            }
            if !d.always && share != 1.0 {
                b.count = (b.count as f32 * share + (b.seed & 0xffff) as f32 / 65536.0) as u32;
            }
            b.age = (self.now - d.born) as f32;
            if b.count > 0 {
                batches.push(b);
            }
        }
        EffectsView {
            world: self.world,
            now: self.now,
            until: self.until,
            nr: self.nr,
            wind,
            kinds: if self.until > self.now { self.kinds.iter().map(|k| k.0).collect() } else { vec![] },
            models: self.models.clone(),
            batches,
        }
    }
}

impl Fx {
    /// `n` Teilchen einer Quelle entstehen jetzt oder entstanden vor `late` Sekunden. `set` trägt Ort, Drehung und Farbe ein
    pub(super) fn release(
        &mut self,
        l: &Library,
        e: &EmitterDesc,
        range: f32,
        (n, late): (u32, f64),
        set: impl FnOnce(&mut EffectBatch),
    ) -> Result<()> {
        let s = &mut self.stock;
        let until = s.now + e.life[1] as f64 + 0.1;
        s.until = s.until.max(until);
        let child = s.brood(l, &e.child, until)?;
        let kind = s.kind(e.kind(child), until)?;
        let mut batch = EffectBatch { count: n, seed: seed(&mut self.rng), ..e.batch(kind) };
        set(&mut batch);
        s.nr += 1;
        s.alive.push((s.now + (e.life[0] + e.life[1]) as f64 * 0.5, n));
        s.due.push(Due { nr: s.nr, born: s.now - late, until, range, always: e.always, batch });
        Ok(())
    }
}
fn seed(r: &mut Rng) -> u32 {
    (r.next() >> 32) as u32
}
