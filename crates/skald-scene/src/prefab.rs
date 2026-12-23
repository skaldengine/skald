//! `[[prefab]]`: ein Stück Welt aus `prefabs/<name>.toml` hinstellen, beliebig oft und mit eigenen Abweichungen.
use super::{
    EntityDesc, Lift, Origin, PlaceDesc, Scale, SceneDesc,
    file::{Changes, File, things},
    physics::Move,
    quat_deg,
};
use anyhow::{Context, Result, ensure};
use glam::{EulerRot, Quat, Vec2, Vec3, Vec3Swizzles};
use serde::Deserialize;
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
    a: &'a Folder,
    /// Unveränderte, jedes nur einmal gelesen
    pub done: BTreeMap<String, Arc<SceneDesc>>,
    /// Was gerade gelesen wird, damit sich keins selbst enthält
    open: Vec<String>,
}
impl<'a> Prefabs<'a> {
    pub fn new(a: &'a Folder) -> Self {
        Self { a, done: BTreeMap::new(), open: vec![] }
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
/// Lage eines Prefabs
struct Spot {
    pos: Vec3,
    rot: Quat,
    deg: [f32; 3],
    scale: f32,
}
impl Spot {
    fn point(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot * (p * self.scale)
    }
    /// In der Ebene, nur um die Senkrechte gedreht
    fn flat(&self, p: Vec2) -> Vec2 {
        let q = Quat::from_rotation_y(self.deg[0].to_radians()) * Vec3::new(p.x, 0.0, p.y);
        self.pos.xz() + q.xz() * self.scale
    }
    fn turn(&self, r: [f32; 3]) -> [f32; 3] {
        // Um die Senkrechte gedreht bleibt jede Zahl genau, wie sie im Text steht
        if self.deg[1] == 0.0 && self.deg[2] == 0.0 {
            return [r[0] + self.deg[0], r[1], r[2]];
        }
        let (y, x, z) = (self.rot * quat_deg(r)).to_euler(EulerRot::YXZ);
        [y, x, z].map(f32::to_degrees)
    }
    fn size(&self, s: Scale) -> Scale {
        match s {
            Scale::One(s) => Scale::One(s * self.scale),
            Scale::Flat(s) => Scale::Flat(s.map(|s| s * self.scale)),
            Scale::Each(s) => Scale::Each(s.map(|s| s * self.scale)),
        }
    }
}
impl SceneDesc {
    /// In der Reihenfolge von `Lift::of`
    fn counts(&self) -> [usize; 7] {
        let [e, p, l] = [self.entity.len(), self.place.len(), self.light.len()];
        [e, p, l, self.mist.len(), self.water.len(), self.indoor.len(), self.decal.len()]
    }
    /// Alles aus `p` verschoben, gedreht und vergrößert anhängen. `by` hat es hingestellt.
    pub fn put(&mut self, p: &SceneDesc, d: &PrefabDesc, by: Option<&Arc<Origin>>) {
        let s = Spot { pos: d.pos, rot: quat_deg(d.rot), deg: d.rot, scale: d.scale };
        let full = |n: &str| if d.name.is_empty() || n.is_empty() { n.into() } else { format!("{}/{n}", d.name) };
        let of = |e: &EntityDesc| match (&e.origin, by) {
            (Some(o), Some(by)) => Some(Arc::new(o.inside(by))),
            (o, _) => o.clone(),
        };
        let start = self.counts();
        for e in &p.entity {
            let (origin, name) = (of(e), full(&e.name));
            self.entity.push(EntityDesc {
                name,
                origin,
                pos: s.point(e.pos),
                rot: s.turn(e.rot),
                scale: s.size(e.scale),
                ..e.clone()
            });
        }
        for q in &p.place {
            let mut q = q.clone();
            q.base.origin = of(&q.base);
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
        self.mist.extend(p.mist.iter().map(|m| super::MistDesc { pos: s.point(m.pos), size: m.size * s.scale, ..*m }));
        self.decal.extend(p.decal.iter().map(|d| d.moved(s.point(d.pos), s.rot, s.scale)));
        self.indoor.extend(p.indoor.iter().map(|r| super::IndoorDesc {
            pos: s.point(r.pos),
            size: r.size * s.scale,
            turn: r.turn + d.rot[0],
            ..*r
        }));
        for w in &p.water {
            let mut w = w.clone();
            w.name = full(&w.name);
            w.pos = s.point(w.pos);
            w.size = w.size.map(|x| x * s.scale);
            for q in &mut w.path {
                let v = s.point(Vec3::new(q[0], q[1], q[2]));
                *q = [v.x, v.y, v.z, q[3] * s.scale];
            }
            self.water.push(w);
        }
        let inner = |n: &String| p.entity.iter().any(|e| !n.is_empty() && e.name == *n);
        for c in &p.scatter {
            let mut c = c.clone();
            c.on.iter_mut().filter(|n| inner(n)).for_each(|n| *n = full(n));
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
            for w in [&mut c.path_width, &mut c.row, &mut c.margin] {
                *w *= s.scale;
            }
            self.scatter.push(c);
        }
        let (point, turn) = (|p| s.point(p), |r| s.turn(r));
        self.put_yard(p, &Move { point: &point, turn: &turn, name: &full, by, scale: s.scale });
        self.lift.extend(p.lift.iter().map(|l| Lift {
            at: s.flat(l.at),
            of: std::array::from_fn(|k| l.of[k].iter().map(|i| i + start[k]).collect()),
        }));
        if d.ground {
            // Wer darin schon an seinem eigenen Fleck Boden hängt, wird nicht noch einmal gehoben
            let count = p.counts();
            let own = |k: usize, i: usize| p.lift.iter().any(|l| l.of[k].contains(&i));
            let of = |k: usize| (0..count[k]).filter(|i| !own(k, *i)).map(|i| i + start[k]).collect();
            self.lift.push(Lift { at: d.pos.xz(), of: std::array::from_fn(of) });
        }
    }
    /// Was auf dem Boden steht, auf ihn heben. Einmal, bevor die Dinge entstehen. `true`: auch Wasser wurde bewegt.
    pub fn settle(&mut self, ground: impl Fn(f32, f32) -> f32) -> bool {
        let mut wet = false;
        for l in std::mem::take(&mut self.lift) {
            let y = ground(l.at.x, l.at.y);
            let [entity, place, light, mist, water, indoor, decal] = &l.of;
            for i in entity {
                let e = &mut self.entity[*i];
                e.pos.y += if e.ground { 0.0 } else { y };
            }
            for i in place {
                let p = &mut self.place[*i];
                let up = if p.base.ground { 0.0 } else { y };
                p.rows.iter_mut().for_each(|r| r.pos.y += up);
            }
            light.iter().for_each(|i| self.light[*i].pos.y += y);
            mist.iter().for_each(|i| self.mist[*i].pos.y += y);
            decal.iter().for_each(|i| self.decal[*i].pos.y += y);
            indoor.iter().for_each(|i| self.indoor[*i].pos.y += y);
            for i in water {
                let w = &mut self.water[*i];
                w.pos.y += y;
                w.path.iter_mut().for_each(|p| p[1] += y);
                wet = true;
            }
        }
        wet
    }
}
