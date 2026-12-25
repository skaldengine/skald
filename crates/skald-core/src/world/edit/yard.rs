//! Seile, Stoffe, Räder und Räume im Editor: Wer sich ändert, oder woran er hängt sich bewegt, entsteht neu.
use super::plan::{Own, Was, pair};
use crate::{
    scene::{ChainDesc, ClothDesc, Origin, SceneDesc, VehicleDesc, VolumeDesc},
    world::{
        World,
        yard::{Cart, Volume},
    },
};
use anyhow::{Context, Result};
use std::{
    fmt::Debug,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

/// Was in der Welt aus welchem Stück Text entstand
#[derive(Default)]
pub(super) struct Yarn {
    rope: Vec<Own>,
    cloth: Vec<Own>,
    vehicle: Vec<Own>,
    volume: Own,
}
type From = Option<Arc<Origin>>;
/// Ein Tuch hängt sich beim Entstehen erst aus. Beim Ziehen an einer Flagge genügt ein kurzer Blick
const SETTLE: f32 = 0.5;

impl Yarn {
    pub fn adopt(w: &World) -> Self {
        let made = |o: &From| {
            let own = w.entities.iter().filter(|e| o.is_some() && e.origin == *o);
            own.map(|e| e.id).collect::<Vec<_>>()
        };
        let s = &w.scene;
        let own = |o: &From, key: u64| Own { key, ids: made(o) };
        Self {
            rope: s.rope.iter().map(|d| own(&d.origin, w.tied(&bare(d), &[&d.a, &d.b]))).collect(),
            cloth: s.cloth.iter().map(|d| own(&d.origin, w.tied(&bare(d), &ends(d)))).collect(),
            vehicle: s.vehicle.iter().map(|d| own(&d.origin, w.tied(&bare(d), &parts(d)))).collect(),
            volume: Own {
                key: print(&s.volume),
                ids: w.yard.volumes.iter().take(s.volume.len()).map(|v| v.id).collect(),
            },
        }
    }
}
fn ends(d: &ClothDesc) -> Vec<&String> {
    d.pin.iter().map(|p| &p.to).collect()
}
fn parts(d: &VehicleDesc) -> Vec<&String> {
    let wheels = d.wheel.iter().map(|w| &w.on).filter(|on| !on.is_empty());
    std::iter::once(&d.body).chain(wheels).collect()
}
/// Ohne Herkunft: Zeilennummern verschieben sich, ohne dass sich etwas ändert
trait Bare: Clone {
    fn origin(&mut self) -> &mut From;
}
impl Bare for ChainDesc {
    fn origin(&mut self) -> &mut From {
        &mut self.origin
    }
}
impl Bare for ClothDesc {
    fn origin(&mut self) -> &mut From {
        &mut self.origin
    }
}
impl Bare for VehicleDesc {
    fn origin(&mut self) -> &mut From {
        &mut self.origin
    }
}
fn bare<T: Bare>(d: &T) -> T {
    let mut d = d.clone();
    *d.origin() = None;
    d
}
fn print(d: &impl Debug) -> u64 {
    let mut h = DefaultHasher::new();
    format!("{d:?}").hash(&mut h);
    h.finish()
}

impl World {
    /// Inhalt einer Beschreibung und die Dinge, an denen sie hängt, mit ihrer Lage: Entsteht eins neu, reißt alles ab
    fn tied(&self, d: &impl Debug, ends: &[&String]) -> u64 {
        let at: Vec<_> = ends.iter().map(|n| self.end(n).ok().map(|e| (e.id, self.end_at(e)))).collect();
        print(&(d, at))
    }
    /// Rückgabe: So viele Dinge sind neu
    pub(super) fn follow_yard(&mut self, y: &mut Yarn, s: &SceneDesc, bad: &mut Option<anyhow::Error>) -> usize {
        let keys: Vec<_> = s.rope.iter().map(|d| (self.tied(&bare(d), &[&d.a, &d.b]), &d.origin)).collect();
        let mut n = self.redo_some(&mut y.rope, &keys, bad, |w, i| {
            w.rope(&s.rope[i]).with_context(|| format!("[[rope]] '{}'", s.rope[i].name))
        });
        let keys: Vec<_> = s.cloth.iter().map(|d| (self.tied(&bare(d), &ends(d)), &d.origin)).collect();
        n += self.redo_some(&mut y.cloth, &keys, bad, |w, i| {
            let mut d = s.cloth[i].clone();
            d.settle = d.settle.min(SETTLE);
            Ok(vec![w.hang(&d).with_context(|| format!("[[cloth]] '{}'", d.name))?])
        });
        let keys: Vec<_> = s.vehicle.iter().map(|d| (self.tied(&bare(d), &parts(d)), &d.origin)).collect();
        n += self.redo_some(&mut y.vehicle, &keys, bad, |w, i| {
            let d = s.vehicle[i].clone();
            let body = w.end(&d.body)?.id;
            w.yard.carts.retain(|v| v.id != body);
            w.vehicle(d).with_context(|| format!("[[vehicle]] '{}'", s.vehicle[i].name))?;
            Ok(w.yard.carts.last().map(Cart::made).unwrap_or_default())
        });
        self.drop_vehicles(s);
        let key = print(&s.volume);
        if key != y.volume.key {
            self.yard.volumes.retain(|v| !y.volume.ids.contains(&v.id));
            y.volume = Own { key, ids: vec![] };
            for d in &s.volume {
                match self.volume(d.clone()) {
                    Ok(id) => y.volume.ids.push(id),
                    Err(e) => drop(bad.get_or_insert(e)),
                }
            }
        }
        n
    }
    fn redo_some(
        &mut self,
        old: &mut Vec<Own>,
        keys: &[(u64, &From)],
        bad: &mut Option<anyhow::Error>,
        make: impl Fn(&mut Self, usize) -> Result<Vec<u32>>,
    ) -> usize {
        let all: Vec<u64> = keys.iter().map(|k| k.0).collect();
        let mut plan = pair(std::mem::take(old), &all);
        self.unhang(&plan.gone());
        let mut made = 0;
        for (i, (key, from)) in keys.iter().enumerate() {
            let ids = match plan.take(i) {
                Was::Same(o) => {
                    // Die Zeile kann eine andere sein
                    self.entities.iter_mut().filter(|e| o.ids.contains(&e.id)).for_each(|e| e.origin = (*from).clone());
                    o.ids
                }
                other => {
                    self.unhang(&other.ids());
                    let ids = make(self, i).unwrap_or_else(|e| {
                        bad.get_or_insert(e);
                        vec![]
                    });
                    made += ids.len();
                    ids
                }
            };
            old.push(Own { key: *key, ids });
        }
        made
    }
    fn unhang(&mut self, ids: &[u32]) {
        self.cloths.list.retain(|id, _| !ids.contains(id));
        self.yard.carts.retain(|v| !v.wheels.iter().any(|w| ids.contains(w)));
        self.remove_all(ids);
    }
    /// Mitten im Spiel: Kräfte in Räumen und die Werte von Wagen gelten sofort. Was ein Skript aufgestellt hat, bleibt
    pub(super) fn retune_yard(&mut self, s: &SceneDesc) {
        for d in &s.volume {
            let same = |v: &&mut Volume| !d.name.is_empty() && v.desc.name == d.name;
            if let Some(v) = self.yard.volumes.iter_mut().find(same)
                && d.check().is_ok()
            {
                let on = v.desc.on;
                v.desc = VolumeDesc { on, ..d.clone() };
            }
        }
        for d in s.vehicle.iter().filter(|d| d.check().is_ok()) {
            if let Some(v) = self.yard.carts.iter_mut().find(|v| v.desc.body == d.body)
                && v.desc.wheel.len() == d.wheel.len()
            {
                let wheel = v.desc.wheel.clone();
                v.desc = VehicleDesc { wheel, ..d.clone() };
            }
        }
    }
}
