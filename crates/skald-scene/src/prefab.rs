//! `[[prefab]]`: ein Stück Welt aus `prefabs/<name>.toml` hinstellen, beliebig oft und mit eigenen Abweichungen.
use super::{
    EntityDesc, Lift, Origin, PlaceDesc, Scale, SceneDesc,
    file::{Changes, File, things},
    object::{self, Form, Known, full},
    physics::Move,
    prefab_spot::Spot,
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3, Vec3Swizzles};
use serde::Deserialize;
use skald_render::WaterDesc;
use skald_ui::Folder;
use std::{collections::BTreeMap, sync::Arc};

/// Ein hingestelltes Prefab, ohne `set` und `without`
#[derive(Clone, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct PrefabDesc {
    /// Datei in `prefabs/`
    pub prefab: String,
    /// Die Dinge darin heißen dann `name/ding`
    #[serde(default)]
    pub name: String,
    #[serde(default, deserialize_with = "skald_2d::de::point")]
    pub pos: Vec3,
    #[serde(default, deserialize_with = "skald_2d::de::turn")]
    pub rot: [f32; 3],
    #[serde(default = "one")]
    pub scale: f32,
    /// true: pos.y zählt ab dem Boden, für alles darin gemeinsam
    #[serde(default)]
    pub ground: bool,
}
fn one() -> f32 {
    1.0
}

/// Gelesene Prefabs einer Szene
pub(super) struct Prefabs<'a> {
    pub a: &'a Folder,
    pub known: Arc<Known>,
    /// Unveränderte, jedes nur einmal gelesen
    pub done: BTreeMap<String, Arc<SceneDesc>>,
    /// Was gerade gelesen wird, damit sich keins selbst enthält
    open: Vec<String>,
}
impl<'a> Prefabs<'a> {
    pub fn new(a: &'a Folder) -> Self {
        Self { a, known: Known::of(a), done: BTreeMap::new(), open: vec![] }
    }
    /// Ein Prefab in seinen eigenen Koordinaten
    pub fn plain(&mut self, name: &str) -> Result<Arc<SceneDesc>> {
        if let Some(p) = self.done.get(name) {
            return Ok(p.clone());
        }
        let p = Arc::new(self.read(name, Changes::default())?);
        self.done.insert(name.into(), p.clone());
        Ok(p)
    }
    fn read(&mut self, name: &str, c: Changes) -> Result<SceneDesc> {
        ensure!(!self.open.iter().any(|o| o == name), "the prefab contains itself: {} → {name}", self.open.join(" → "));
        let file = format!("prefabs/{name}.toml");
        let text = self.a.text(&file)?;
        self.open.push(name.into());
        let mut out = SceneDesc::default();
        let f = File::new(&file, &text);
        let mut t = f.table()?;
        if object::form(&f, &t)? == Form::New {
            ensure!(
                c.is_empty(),
                "{file} is in the new form, so set and without of a [[prefab]] cannot reach into it. Place it \
                 with an [[object]]"
            );
            let out = object::prefab(self, name)?;
            self.open.pop();
            return Ok(out);
        }
        things(&f, &mut t, &mut out, c, self)?;
        self.open.pop();
        if let Some(k) = t.keys().next() {
            let line = f.line(k.span().start);
            anyhow::bail!("{file}:{line}: '{}' does not belong into a prefab, only things in [[…]] do", k.get_ref());
        }
        ensure!(out.zone.is_empty(), "{file}: a prefab cannot contain a [[zone]]");
        Ok(out)
    }
    /// `d` aufstellen und seine Dinge an `out` anhängen
    pub fn put(&mut self, d: PrefabDesc, at: Origin, c: Changes, out: &mut SceneDesc) -> Result<()> {
        ensure!(d.scale > 0.0, "{at}: scale of a prefab has to be a positive number");
        let here = || format!("{at}: prefab '{}'", d.prefab);
        let p = if c.is_empty() { self.plain(&d.prefab) } else { self.read(&d.prefab, c).map(Arc::new) };
        let p = p.with_context(here)?;
        out.put(&p, &d, Some(&Arc::new(at.clone())));
        Ok(())
    }
    /// Dasselbe Prefab einmal je Zeile. `rows`: Spalten, Text und seine erste Zeile in der Datei
    pub fn put_rows(
        &mut self,
        d: PrefabDesc,
        at: Origin,
        c: Changes,
        rows: (Option<&str>, &str, u32),
        out: &mut SceneDesc,
    ) -> Result<()> {
        let here = || format!("{at}: prefab '{}'", d.prefab);
        let p = if c.is_empty() { self.plain(&d.prefab) } else { self.read(&d.prefab, c).map(Arc::new) };
        let p = p.with_context(here)?;
        // Ein Prefab aus Bildern oder Körpern steht in der Ebene
        let all = || p.entity.iter().chain(p.place.iter().map(|p| &p.base));
        let (sprite, body) = (all().find_map(|e| e.sprite.clone()), all().find_map(|e| e.body.clone()));
        let base = EntityDesc { rot: d.rot, scale: Scale::One(d.scale), sprite, body, ..Default::default() };
        let list = PlaceDesc::new(base, rows.0, rows.1, rows.2).with_context(here)?;
        for (i, r) in list.rows.iter().enumerate() {
            let s = r.scale;
            ensure!(s.x > 0.0 && s.x == s.y && s.y == s.z, "{}:{}: a prefab needs one positive scale", at.file, r.line);
            let name = if d.name.is_empty() { String::new() } else { format!("{}{}", d.name, i + 1) };
            let one = PrefabDesc { name, pos: r.pos, rot: r.rot, scale: s.x, ..d.clone() };
            out.put(&p, &one, Some(&Arc::new(Origin { line: r.line, ..at.clone() })));
        }
        Ok(())
    }
}
fn placed(origin: &Option<Arc<Origin>>, by: Option<&Arc<Origin>>) -> Option<Arc<Origin>> {
    match (origin, by) {
        (Some(o), Some(by)) => Some(Arc::new(o.inside(by))),
        (o, _) => o.clone(),
    }
}
impl SceneDesc {
    pub(super) fn is_bare(&self) -> bool {
        self.counts() == [0; 11] && self.scatter.is_empty() && self.vehicle.is_empty()
    }
    /// In der Reihenfolge von `Lift::of`
    fn counts(&self) -> [usize; 11] {
        let [e, p, l] = [self.entity.len(), self.place.len(), self.light.len()];
        let [v, c, r, j] = [self.volume.len(), self.cloth.len(), self.rope.len(), self.joint.len()];
        [e, p, l, self.mist.len(), self.water.len(), self.indoor.len(), self.decal.len(), v, c, r, j]
    }
    /// Alles aus `p` verschoben, gedreht und vergrößert anhängen. `by` hat es hingestellt.
    pub fn put(&mut self, p: &SceneDesc, d: &PrefabDesc, by: Option<&Arc<Origin>>) {
        self.put_at(p, d, by, d.ground.then(|| d.pos.xz()));
    }
    pub(super) fn put_at(&mut self, p: &SceneDesc, d: &PrefabDesc, by: Option<&Arc<Origin>>, soil: Option<Vec2>) {
        let (s, start) = (Spot::new(d), self.entity.len());
        let drives = p.vehicle.iter().any(|v| v.body.is_empty());
        let root = if d.name.is_empty() && drives { format!("{}#{}", d.prefab, start + 1) } else { d.name.clone() };
        for e in &p.entity {
            let is_root = e.hang.as_ref().is_some_and(|h| h.is_root);
            let name = if is_root { root.clone() } else { full(&d.name, &e.name) };
            let (pos, rot, scale) = (s.point(e.pos), s.turn(e.rot), s.size(e.scale));
            let mut e = EntityDesc { name, origin: placed(&e.origin, by), pos, rot, scale, ..e.clone() };
            e.aims().for_each(|p| *p = s.point(*p));
            if let Some(h) = &mut e.hang {
                (h.parent, h.is_root) = (h.parent.map(|p| p + start), false);
            }
            self.entity.push(e);
        }
        let inside = |n: &str| p.entity.iter().any(|e| !e.name.is_empty() && e.name == n);
        self.put_rest(p, &PrefabDesc { name: root, ..d.clone() }, by, &inside, soil);
    }
    pub(super) fn put_rest(
        &mut self,
        p: &SceneDesc,
        d: &PrefabDesc,
        by: Option<&Arc<Origin>>,
        inside: &dyn Fn(&str) -> bool,
        soil: Option<Vec2>,
    ) {
        let (s, count) = (Spot::new(d), p.counts());
        let mut start = self.counts();
        start[0] -= count[0];
        let full = |n: &str| full(&d.name, n);
        for q in &p.place {
            let mut q = q.clone();
            q.base.origin = placed(&q.base.origin, by);
            q.base.aims().for_each(|p| *p = s.point(*p));
            for r in &mut q.rows {
                (r.pos, r.rot, r.scale) = (s.point(r.pos), s.turn(r.rot), r.scale * s.scale);
            }
            self.place.push(q);
        }
        self.light.extend(p.light.iter().map(|l| super::LightDesc {
            pos: s.point(l.pos),
            dir: s.rot * l.dir,
            target: l.target.map(|t| s.point(t)),
            ..l.clone()
        }));
        self.mist.extend(p.mist.iter().map(|m| super::MistDesc {
            pos: s.point(m.pos),
            rot: s.turn(m.rot),
            size: m.size * s.scale,
            ..*m
        }));
        self.decal.extend(p.decal.iter().map(|d| d.moved(s.point(d.pos), s.rot, s.scale)));
        self.indoor.extend(p.indoor.iter().map(|r| super::IndoorDesc {
            pos: s.point(r.pos),
            size: r.size * s.scale,
            turn: r.turn + d.rot[0],
            ..*r
        }));
        self.water.extend(p.water.iter().map(|w| WaterDesc { name: full(&w.name), ..s.water(w) }));
        for c in &p.scatter {
            let mut c = c.clone();
            c.on.iter_mut().filter(|n| inside(n)).for_each(|n| *n = full(n));
            // Auf Dingen heißt eine Mitte bei 0: überall
            if c.on.is_empty() || c.center != Vec2::ZERO {
                c.center = s.flat(c.center);
            }
            for l in [&mut c.along, &mut c.path].into_iter().chain(&mut c.paths).chain(&mut c.areas) {
                l.iter_mut().for_each(|q| *q = s.flat(*q));
            }
            for q in &mut c.avoid {
                let m = s.flat(Vec2::new(q[0], q[1]));
                *q = [m.x, m.y, q[2] * s.scale];
            }
            c.radius = c.radius.map(|r| r * s.scale);
            c.scale = c.scale.map(|r| r * s.scale);
            for w in [&mut c.path_width, &mut c.row, &mut c.margin, &mut c.spacing] {
                *w *= s.scale;
            }
            self.scatter.push(c);
        }
        let (point, turn) = (|p| s.point(p), |r| s.turn(r));
        let (name, scale, root) = (&full, s.scale, &d.name);
        self.put_yard(p, &Move { point: &point, turn: &turn, name, by, inside, root, scale });
        self.lift.extend(p.lift.iter().map(|l| Lift {
            at: s.flat(l.at),
            of: std::array::from_fn(|k| l.of[k].iter().map(|i| i + start[k]).collect()),
        }));
        if let Some(at) = soil {
            // Wer darin schon an seinem eigenen Fleck Boden hängt, wird nicht noch einmal gehoben
            let own = |k: usize, i: usize| p.lift.iter().any(|l| l.of[k].contains(&i));
            let of = |k: usize| (0..count[k]).filter(|i| !own(k, *i)).map(|i| i + start[k]).collect();
            self.lift.push(Lift { at, of: std::array::from_fn(of) });
        }
    }
    /// Was auf dem Boden steht, auf ihn heben. Einmal, bevor die Dinge entstehen. `true`: auch Wasser wurde bewegt.
    pub fn settle(&mut self, ground: impl Fn(f32, f32) -> f32) -> bool {
        let mut wet = false;
        for l in std::mem::take(&mut self.lift) {
            let y = ground(l.at.x, l.at.y);
            let [entity, place, light, mist, water, indoor, decal, volume, cloth, rope, joint] = &l.of;
            for i in entity {
                let e = &mut self.entity[*i];
                e.pos.y += if e.ground { 0.0 } else { y };
                e.aims().for_each(|p| p.y += y);
            }
            for i in place {
                let p = &mut self.place[*i];
                let up = if p.base.ground { 0.0 } else { y };
                p.rows.iter_mut().for_each(|r| r.pos.y += up);
                p.base.aims().for_each(|p| p.y += y);
            }
            for i in light {
                let l = &mut self.light[*i];
                l.pos.y += y;
                l.target.iter_mut().for_each(|t| t.y += y);
            }
            mist.iter().for_each(|i| self.mist[*i].pos.y += y);
            decal.iter().for_each(|i| self.decal[*i].pos.y += y);
            indoor.iter().for_each(|i| self.indoor[*i].pos.y += y);
            water.iter().for_each(|i| self.water[*i].shift(Vec3::Y * y));
            wet |= !water.is_empty();
            volume.iter().for_each(|i| self.volume[*i].pos.y += y);
            cloth.iter().for_each(|i| self.cloth[*i].pos.y += y);
            // Was an einem Ding hängt, steigt mit ihm
            for i in rope {
                let r = &mut self.rope[*i];
                r.from.y += if r.a.is_empty() { y } else { 0.0 };
                r.to.y += if r.b.is_empty() { y } else { 0.0 };
            }
            for i in joint {
                let j = &mut self.joint[*i];
                let up = if j.b.is_empty() { y } else { 0.0 };
                j.to.iter_mut().for_each(|t| t.y += up);
            }
        }
        wet
    }
}
