//! Eine Welt einem geänderten Text nachführen: Nur was anders ist, entsteht neu. Alles andere bleibt stehen.
use super::{
    super::{Entity, World, build::grounds},
    plan::{Own, Was, pair},
};
use crate::weather::Weather;
use crate::{
    assets::Assets,
    scene::{EntityDesc, PlaceDesc, Row, SceneDesc, quat_deg},
};
use anyhow::Result;
use glam::Vec3;
use std::{
    fmt::{Debug, Write},
    hash::{DefaultHasher, Hash, Hasher},
    mem::swap,
};

/// Welche Dinge der Welt aus welcher Beschreibung entstanden sind
#[derive(Default)]
pub struct Follow {
    pub(super) entity: Vec<Own>,
    place: Vec<Own>,
    pub(super) scatter: Vec<Own>,
    /// Felder aus Bewuchs, mit dem Inhalt der Beschreibung
    pub(super) fields: Vec<(u64, u64)>,
    water: u64,
    decal: u64,
    zone: u64,
    rest: u64,
    pub(super) weather: u64,
    yard: super::yard::Yarn,
}
impl Follow {
    /// Einer frisch gebauten Welt ansehen, was woraus entstand
    pub fn adopt(w: &World) -> Self {
        // Die Straße liegt vor allem anderen da und gehört keiner Beschreibung
        let road = w.garage.as_ref().map_or(0, |g| g.road);
        let mut all = w.entities.iter().filter(|e| e.id != road).peekable();
        let extra = |e: &Entity| e.origin.is_none() && (e.attach.is_some() || w.car_of(e.id).is_some());
        let mut entity = vec![];
        for d in &w.scene.entity {
            let mut ids: Vec<u32> = all.next().map(|e| e.id).into_iter().collect();
            // Waffen, Räder und anderes, was die Beschreibung mitbringt
            while let Some(e) = all.next_if(|e| extra(e)) {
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
        let scatter = grown.map(|(s, (a, b, _))| Own { key: hash(s), ids: (*a..*b).collect() }).collect();
        let fields = w.scene.scatter.iter().zip(&w.grown).filter_map(|(s, g)| Some((hash(s), g.2?))).collect();
        let (s, yard) = (&w.scene, super::yard::Yarn::adopt(w));
        let [water, decal, zone] = [hash(&s.water), hash(&s.decal), hash(&s.zone)];
        let (weather, rest) = (hash(&s.weather), rest(s));
        Self { entity, place, scatter, fields, water, decal, zone, rest, weather, yard }
    }
    /// Leinwand, Karten, Strecke und Baupläne der Autos stehen vor dem ersten Ding fest: Dafür muss die Welt neu entstehen
    pub fn outgrown(&self, s: &SceneDesc) -> bool {
        rest(s) != self.rest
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
        self.know_models(a)?;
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
            f.water = wet;
            self.tend_water(true, true)?;
        }
        let zone = hash(&self.scene.zone);
        if zone != f.zone {
            f.zone = zone;
            self.drop_zones()?;
            self.plan_zones();
            self.tend_zones(a, true)?;
        }
        let mut bad = None;
        let stuck = hash(&self.scene.decal);
        if stuck != f.decal {
            f.decal = stuck;
            match self.scene.decal.iter().try_for_each(|d| self.check_decal(d)) {
                Ok(()) => self.collect_decals(),
                Err(e) => bad = Some(e),
            }
        }
        self.tend_decals();
        // Nur die Listen heraus: Wer entsteht, fragt die Szene nach anderem, ein Auto etwa nach seinem Bauplan
        let mut s = SceneDesc::default();
        lists(&mut self.scene, &mut s);
        self.follow_entities(&mut f.entity, &s.entity, &mut done, &mut bad);
        self.follow_places(&mut f.place, &s.place, &mut done, &mut bad);
        done.made += self.follow_yard(&mut f.yard, &s, &mut bad);
        lists(&mut self.scene, &mut s);
        let moved = done.made + done.gone + done.kept > 0;
        self.follow_scatter(a, f, moved, &mut done, &mut bad);
        if let Err(e) = self.set_the_mood(a) {
            bad.get_or_insert(e);
        }
        bad.map_or(Ok(done), Err)
    }
    /// Modelle und Materialien, die seit dem Bau dieser Welt dazugekommen sind
    pub fn know_models(&mut self, a: &Assets) -> Result<()> {
        let mats = a.materials()?;
        self.models = grounds(a, &mats, self.scape.as_deref())?;
        self.shades.renew(a, &mats)?;
        self.decal_materials = mats.iter().filter(|m| m.1.decal.is_some()).map(|m| m.0.clone()).collect();
        self.materials = mats.into_iter().map(|m| m.0).collect();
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
        let one = if let [id] = o.ids[..] { Some(id) } else { None };
        d.character.is_none() && one.is_some_and(|id| self.can_redo(id, d))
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
}
fn bare(d: &EntityDesc) -> EntityDesc {
    EntityDesc { origin: None, ..d.clone() }
}
/// Was hier Stück für Stück nachgeführt wird, mit dem einer leeren Szene tauschen und zurück
fn lists(a: &mut SceneDesc, b: &mut SceneDesc) {
    swap(&mut a.entity, &mut b.entity);
    swap(&mut a.place, &mut b.place);
    swap(&mut a.rope, &mut b.rope);
    swap(&mut a.cloth, &mut b.cloth);
    swap(&mut a.vehicle, &mut b.vehicle);
    swap(&mut a.volume, &mut b.volume);
}
fn rest(s: &SceneDesc) -> u64 {
    hash(&(&s.flat, &s.track, &s.fleet, &s.height))
}
pub(super) fn hash(v: &impl Debug) -> u64 {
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
