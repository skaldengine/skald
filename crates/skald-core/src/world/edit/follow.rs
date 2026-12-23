//! Eine Welt einem geänderten Text nachführen: Nur was anders ist, entsteht neu. Alles andere bleibt stehen.
use super::{
    super::{Body, World, build::grounds},
    plan::{Own, Was, pair},
};
use crate::weather::Weather;
use crate::{
    assets::{Assets, Height},
    land::Country,
    scene::{EntityDesc, PlaceDesc, Row, ScatterDesc, SceneDesc, quat_deg},
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_render::WaterSet;
use std::{
    fmt::{Debug, Write},
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

/// Welche Dinge der Welt aus welcher Beschreibung entstanden sind
#[derive(Default)]
pub struct Follow {
    entity: Vec<Own>,
    place: Vec<Own>,
    scatter: Vec<Own>,
    water: u64,
    zone: u64,
    weather: u64,
}
impl Follow {
    /// Einer frisch gebauten Welt ansehen, was woraus entstand
    pub fn adopt(w: &World) -> Self {
        let mut all = w.entities.iter().peekable();
        let mut entity = vec![];
        for d in &w.scene.entity {
            let mut ids: Vec<u32> = all.next().map(|e| e.id).into_iter().collect();
            // Waffen und anderes, was die Beschreibung mitbringt
            while let Some(e) = all.next_if(|e| e.origin.is_none() && e.attach.is_some()) {
                ids.push(e.id);
            }
            entity.push(Own { key: hash(&bare(d)), ids });
        }
        let rows = |p: &PlaceDesc| Own {
            key: hash(&bare(&p.base)),
            ids: all.by_ref().take(p.rows.len()).map(|e| e.id).collect(),
        };
        let place = w.scene.place.iter().map(rows).collect();
        let grown = w.scene.scatter.iter().zip(&w.grown);
        let scatter = grown.map(|(s, (a, b))| Own { key: hash(s), ids: (*a..*b).collect() }).collect();
        let [water, zone, weather] = [hash(&w.scene.water), hash(&w.scene.zone), hash(&w.scene.weather)];
        Self { entity, place, scatter, water, zone, weather }
    }
}
/// Was zu tun war
#[derive(Default, Debug, Clone, Copy)]
pub struct Followed {
    pub made: usize,
    pub gone: usize,
    /// An Ort und Stelle geändert
    pub kept: usize,
}

impl World {
    /// Die Welt zu dieser Szene, `f` muss von derselben Welt stammen. Bei einem Fehler fehlt nur, was ihn ausgelöst hat
    pub fn adapt(&mut self, a: &Assets, f: &mut Follow, s: SceneDesc) -> Result<Followed> {
        let mut done = Followed::default();
        let mats = a.materials()?;
        self.models = grounds(a, &mats);
        self.materials = mats.into_iter().map(|m| m.0).collect();
        self.scene = s;
        self.follow_land(a, f)?;
        let sky = hash(&self.scene.weather);
        if sky != f.weather {
            self.weather = Weather::new(&self.scene, self.height.as_deref(), 0)?;
            f.weather = sky;
        }
        self.load_walls(a)?;
        self.settle_scene();
        let wet = hash(&self.scene.water);
        if wet != f.water {
            self.water = Arc::new(WaterSet::new(&self.scene.water));
            f.water = wet;
        }
        let zone = hash(&self.scene.zone);
        if zone != f.zone {
            f.zone = zone;
            self.plan_zones();
            self.tend_zones(a, true)?;
        }
        let mut bad = None;
        let s = std::mem::take(&mut self.scene);
        self.follow_entities(&mut f.entity, &s.entity, &mut done, &mut bad);
        self.follow_places(&mut f.place, &s.place, &mut done, &mut bad);
        self.scene = s;
        let moved = done.made + done.gone + done.kept > 0;
        self.follow_scatter(a, &mut f.scatter, moved, &mut done, &mut bad);
        if let Err(e) = self.set_the_mood(a) {
            bad.get_or_insert(e);
        }
        bad.map_or(Ok(done), Err)
    }
    /// Ein geänderter Boden hebt alles neu, was auf ihm steht
    fn follow_land(&mut self, a: &Assets, f: &mut Follow) -> Result<()> {
        let old = self.height.as_ref().and_then(|h| h.soil::<Country>());
        let new = self.scene.land.as_ref().map(|n| a.land(n)).transpose()?;
        let same = match (&old, &new) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if same {
            return Ok(());
        }
        self.height = match new {
            Some(c) => Some(Arc::new(Height::of_land(c))),
            None => a.height.clone(),
        };
        self.phys.renew_soil();
        self.renew_scape();
        let all = f.entity.iter_mut().chain(&mut f.scatter);
        all.for_each(|o| o.key = 0);
        f.weather = 0;
        Ok(())
    }
    fn follow_entities(
        &mut self,
        old: &mut Vec<Own>,
        new: &[EntityDesc],
        done: &mut Followed,
        bad: &mut Option<anyhow::Error>,
    ) {
        let keys: Vec<u64> = new.iter().map(|d| hash(&bare(d))).collect();
        let mut plan = pair(std::mem::take(old), &keys);
        let gone = plan.gone();
        done.gone += gone.len();
        self.remove_all(&gone);
        for (i, d) in new.iter().enumerate() {
            let ids = match plan.take(i) {
                Was::Same(o) => {
                    if let Some(e) = o.ids.first().and_then(|id| self.get_mut(*id)) {
                        e.origin.clone_from(&d.origin);
                    }
                    o.ids
                }
                Was::Other(o) if self.fits(&o, d) && self.redo(o.ids[0], d).is_ok() => {
                    done.kept += 1;
                    o.ids
                }
                other => {
                    self.remove_all(&other.ids());
                    done.made += 1;
                    let first = self.next;
                    match self.spawn(d) {
                        Ok(_) => (first..self.next).collect(),
                        Err(e) => {
                            let at = d.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
                            bad.get_or_insert(e.context(format!("{at}, entity '{}'", d.name)));
                            vec![]
                        }
                    }
                }
            };
            old.push(Own { key: if ids.is_empty() { 0 } else { keys[i] }, ids });
        }
        self.remove_all(&plan.gone());
    }
    /// Lässt sich dieses Ding ändern, ohne neu zu entstehen?
    fn fits(&self, o: &Own, d: &EntityDesc) -> bool {
        let one = if let [id] = o.ids[..] { self.get(id) } else { None };
        one.is_some_and(|e| {
            e.char.is_none() && d.character.is_none() && e.rope.is_none() && d.rope.is_none() && e.model == d.model
        })
    }
    /// Ein Ding an Ort und Stelle nach neuer Beschreibung
    pub fn redo(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        self.check_paint(d)?;
        self.phys.remove(id);
        let y = if d.ground { self.ground(d.pos.x, d.pos.z) } else { 0.0 };
        let e = self.get_mut(id).context("the thing is gone")?;
        e.describe(d);
        e.pos.y += y;
        e.name.clone_from(&d.name);
        e.paint = (!d.paint.is_empty()).then(|| Arc::new(d.paint.clone()));
        e.body = d.collider.as_ref().map(|c| body(Arc::new(c.clone()), d.mass));
        if e.body.is_some() { self.collider(id, true) } else { Ok(()) }
    }
    fn follow_places(
        &mut self,
        old: &mut Vec<Own>,
        new: &[PlaceDesc],
        done: &mut Followed,
        bad: &mut Option<anyhow::Error>,
    ) {
        // Der Schlüssel meint nur, was die Zeilen gemeinsam haben: Einzelne Zeilen ändern sich an Ort und Stelle
        let keys: Vec<u64> = new.iter().map(|p| hash(&bare(&p.base))).collect();
        let mut plan = pair(std::mem::take(old), &keys);
        let gone = plan.gone();
        done.gone += gone.len();
        self.remove_all(&gone);
        for (i, p) in new.iter().enumerate() {
            let mut ids = match plan.take(i) {
                Was::Same(o) => o.ids,
                other => {
                    self.remove_all(&other.ids());
                    vec![]
                }
            };
            let extra = ids.split_off(ids.len().min(p.rows.len()));
            done.gone += extra.len();
            self.remove_all(&extra);
            for (nr, (id, r)) in ids.iter().zip(&p.rows).enumerate() {
                done.kept += self.row(*id, p, r, nr) as usize;
            }
            if ids.len() < p.rows.len() {
                let (n, first) = (ids.len(), self.next);
                let more = PlaceDesc { rows: p.rows[n..].to_vec(), ..p.clone() };
                done.made += more.rows.len();
                if let Err(e) = self.place(&more) {
                    let at = p.origin().map(|o| o.to_string()).unwrap_or_default();
                    bad.get_or_insert(e.context(format!("{at}, [[place]]")));
                }
                for id in first..self.next {
                    if let Some(e) = self.get_mut(id) {
                        e.row = e.row.map(|r| r + n as u32);
                        ids.push(id);
                    }
                }
            }
            old.push(Own { key: keys[i], ids });
        }
        self.remove_all(&plan.gone());
    }
    /// Eine Zeile an Ort und Stelle. Rückgabe: Es hat sich etwas geändert
    fn row(&mut self, id: u32, p: &PlaceDesc, r: &Row, nr: usize) -> bool {
        let y = if p.base.ground { self.ground(r.pos.x, r.pos.z) } else { 0.0 };
        let Some(e) = self.get_mut(id) else { return false };
        (e.origin, e.row) = (p.base.origin.clone(), Some(nr as u32));
        let model = &p.models[r.model as usize];
        let at = (r.pos + Vec3::Y * y, quat_deg(r.rot), r.scale);
        let look = (r.variation, r.snow, r.glow);
        if (e.pos, e.rot, e.scale) == at && (e.variation, e.snow, e.glow) == look && e.model == *model {
            return false;
        }
        (e.pos, e.rot, e.scale) = at;
        (e.variation, e.snow, e.glow) = look;
        e.model.clone_from(model);
        true
    }
    /// `moved`: Womöglich hat sich verschoben, worauf etwas wächst
    fn follow_scatter(
        &mut self,
        a: &Assets,
        old: &mut Vec<Own>,
        moved: bool,
        done: &mut Followed,
        bad: &mut Option<anyhow::Error>,
    ) {
        let new: Vec<ScatterDesc> = self.scene.scatter.clone();
        let keys: Vec<u64> = new.iter().map(hash).collect();
        let mut plan = pair(std::mem::take(old), &keys);
        self.remove_all(&plan.gone());
        self.grown.clear();
        for (i, s) in new.iter().enumerate() {
            let ids = match plan.take(i) {
                Was::Same(o) if s.on.is_empty() || !moved => o.ids,
                other => {
                    self.remove_all(&other.ids());
                    done.made += 1;
                    let first = self.next;
                    if let Err(e) = self.scatter(a, s) {
                        bad.get_or_insert(e.context(format!("[[scatter]] no. {}", i + 1)));
                    }
                    (first..self.next).collect()
                }
            };
            self.grown.push((ids.first().copied().unwrap_or(0), ids.last().map_or(0, |i| i + 1)));
            old.push(Own { key: keys[i], ids });
        }
        self.remove_all(&plan.gone());
    }
}
fn bare(d: &EntityDesc) -> EntityDesc {
    EntityDesc { origin: None, ..d.clone() }
}
fn body(desc: Arc<crate::scene::ColliderDesc>, mass: f32) -> Body {
    Body { desc, mass, on: false, at: Default::default(), rode: Default::default() }
}
fn hash(v: &impl Debug) -> u64 {
    struct Sink(DefaultHasher);
    impl Write for Sink {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            s.hash(&mut self.0);
            Ok(())
        }
    }
    let mut h = Sink(DefaultHasher::new());
    let _ = write!(h, "{v:?}");
    h.0.finish()
}
