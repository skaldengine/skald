use super::{
    At, Fault, Known, Object, Place, Sheet, clash,
    describe::{describe, stated, typed},
    read::{ROOT, Reader},
    sheet::table_in,
};
use crate::{
    EntityDesc, Hang, Lift, Origin, PlaceDesc, PrefabDesc, Scale, SceneDesc, ThingKind, VehicleDesc, WheelDesc,
    file::{Changes, File, things},
    prefab::Prefabs,
};
use anyhow::{Context, Result, ensure};
use glam::{EulerRot, Vec3, Vec3Swizzles};
use skald_ui::Folder;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    sync::Arc,
};
use toml::de::DeTable;

fn text_of(a: &Folder) -> impl Fn(&str) -> Option<String> {
    move |file| a.has(file).then(|| a.text(file).ok()).flatten()
}
pub(crate) fn scene(pre: &mut Prefabs, sheets: Vec<Sheet>, out: &mut SceneDesc) -> Result<()> {
    let known = pre.known.clone();
    let text = text_of(pre.a);
    let mut reader = Reader::new(&text, &known.all);
    let list = reader.scene(sheets).map_err(|e| explain(e, &known))?;
    let mut build = Build { pre, reader: &reader, rest: BTreeMap::new(), known: &known };
    build.stand(&list, None, out)?;
    for rows in &reader.places {
        out.place.push(build.place(rows)?);
    }
    Ok(())
}
pub(crate) fn prefab(pre: &mut Prefabs, name: &str) -> Result<SceneDesc> {
    let known = pre.known.clone();
    let text = text_of(pre.a);
    let mut reader = Reader::new(&text, &known.all);
    let list = reader.alone(name).map_err(|e| explain(e, &known))?;
    let mut out = SceneDesc::default();
    Build { pre, reader: &reader, rest: BTreeMap::new(), known: &known }.stand(&list, Some(name), &mut out)?;
    Ok(out)
}
pub(crate) fn sheet(f: &File, table: &mut DeTable, known: &Known) -> Result<Sheet> {
    Sheet::take(f, table, &known.all).map_err(|e| explain(e, known))
}
fn explain(e: Fault, known: &Known) -> anyhow::Error {
    let unknown = ["there is no component", "an object has no key"].iter().any(|t| e.text.starts_with(t));
    if unknown && !known.failed.is_empty() {
        anyhow::anyhow!("{e} These files do not load: {}", known.failed.join("; "))
    } else {
        Fault { text: clash(&known.failed, e.text), at: e.at }.into()
    }
}

struct Build<'b, 'a, 'r> {
    pre: &'b mut Prefabs<'a>,
    reader: &'b Reader<'r>,
    rest: BTreeMap<String, Arc<SceneDesc>>,
    known: &'b Known,
}
struct Flat {
    places: Vec<Place>,
    turns: Vec<[f32; 3]>,
    soil: Vec<Option<usize>>,
    names: Vec<String>,
}
impl Flat {
    fn new(list: &[Object], within: bool) -> Self {
        let places = Object::places(list);
        let mut turns: Vec<[f32; 3]> = Vec::with_capacity(list.len());
        let mut soil: Vec<Option<usize>> = Vec::with_capacity(list.len());
        for (i, o) in list.iter().enumerate() {
            turns.push(match o.parent.map(|p| turns[p]) {
                None => o.rot,
                Some([turn, 0.0, 0.0]) => [o.rot[0] + turn, o.rot[1], o.rot[2]],
                Some(_) => {
                    let (y, x, z) = places[i].rot.to_euler(EulerRot::YXZ);
                    [y, x, z].map(f32::to_degrees)
                }
            });
            soil.push(if o.ground { Some(i) } else { o.parent.and_then(|p| soil[p]) });
        }
        let name = |o: &Object| {
            let path = o.path.text();
            if !within {
                return path.to_string();
            }
            path.strip_prefix(ROOT).map(|p| p.trim_start_matches('/')).unwrap_or(path).to_string()
        };
        Self { places, turns, soil, names: list.iter().map(name).collect() }
    }
}
impl Build<'_, '_, '_> {
    fn stand(&mut self, list: &[Object], within: Option<&str>, out: &mut SceneDesc) -> Result<()> {
        let flat = Flat::new(list, within.is_some());
        let base = out.entity.len();
        let mut lifts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, o) in list.iter().enumerate() {
            let mut e = describe(o)?;
            let Place { pos, scale, .. } = flat.places[i];
            (e.pos, e.rot, e.ground) = (pos, flat.turns[i], o.ground);
            e.scale = if scale == Vec3::splat(scale.x) { Scale::One(scale.x) } else { Scale::Each(scale.into()) };
            let called = o.named || ["vehicle", "wheel"].iter().any(|c| o.components.contains_key(*c));
            e.name = if called { flat.names[i].clone() } else { String::new() };
            e.origin = Some(self.origin(o));
            if let Some(p) = o.parent {
                let up = flat.places[p];
                e.aims().for_each(|at| *at = up.below(Place::at(*at)).pos);
                if let Some(g) = flat.soil[p] {
                    lifts.entry(g).or_default().push(base + i);
                }
            }
            let is_root = within.is_some() && i == 0;
            if o.parent.is_some() || !o.active || is_root {
                let (parent, socket) = (o.parent.map(|p| base + p), o.socket.clone());
                let hang = Hang { parent, local: o.place(), socket, active: o.active, is_root };
                e.hang = Some(Box::new(hang));
            } else if o.socket.is_some() {
                o.at.fail::<()>("at needs a figure above it: name = \"figure/thing\"")?;
            }
            out.entity.push(e);
        }
        for (g, all) in lifts {
            let mut of: [Vec<usize>; 11] = Default::default();
            of[0] = all;
            out.lift.push(Lift { at: flat.places[g].pos.xz(), of });
        }
        self.vehicles(list, &flat, out)?;
        self.copies(list, &flat, base, out)?;
        let used: BTreeSet<&String> = list.iter().filter_map(|o| o.prefab.as_ref()).collect();
        for name in used.into_iter().filter(|n| within != Some(n.as_str())) {
            self.pre.plain(name)?;
        }
        Ok(())
    }
    fn origin(&self, o: &Object) -> Arc<Origin> {
        let one = |at: &At| {
            let (kind, nr) = self.reader.mark(at);
            Origin { file: at.file.clone(), kind, nr, line: at.line, within: None }
        };
        let within = (o.by != o.at).then(|| Arc::new(one(&o.by)));
        Arc::new(Origin { within, ..one(&o.at) })
    }
    fn vehicles(&self, list: &[Object], flat: &Flat, out: &mut SceneDesc) -> Result<()> {
        let mut own: BTreeMap<usize, Vec<WheelDesc>> = BTreeMap::new();
        for (i, o) in list.iter().enumerate() {
            let Some(wheel) = stated(o, "wheel") else { continue };
            let (mut at, mut up) = (o.place(), o.parent);
            while let Some(p) = up.filter(|p| !list[*p].components.contains_key("vehicle")) {
                (at, up) = (list[p].place().below(at), list[p].parent);
            }
            let Some(car) = up else { continue };
            let wheel: WheelDesc = typed(o, "wheel", wheel)?;
            let one = WheelDesc { at: at.pos, turn: o.rot[0], on: flat.names[i].clone(), ..wheel };
            own.entry(car).or_default().push(one);
        }
        for (i, o) in list.iter().enumerate() {
            let Some(vehicle) = stated(o, "vehicle") else { continue };
            let desc: VehicleDesc = typed(o, "vehicle", vehicle)?;
            let (name, wheel) = (flat.names[i].clone(), own.remove(&i).unwrap_or_default());
            out.vehicle.push(VehicleDesc { body: name.clone(), name, wheel, ..desc });
        }
        Ok(())
    }
    fn copies(&mut self, list: &[Object], flat: &Flat, base: usize, out: &mut SceneDesc) -> Result<()> {
        let names: HashSet<&str> = flat.names.iter().map(String::as_str).collect();
        for (i, o) in list.iter().enumerate() {
            let mut next = o.prefab.clone();
            while let Some(prefab) = next.take() {
                let Some(model) = self.reader.model(&prefab) else { break };
                next.clone_from(&model.base);
                let rest = if model.old { self.pre.plain(&prefab)? } else { self.rest(&prefab)? };
                if rest.is_bare() {
                    continue;
                }
                let Place { pos, scale, .. } = flat.places[i];
                let even = scale.x > 0.0 && scale.abs_diff_eq(Vec3::splat(scale.x), 1e-4 * scale.x);
                if !even {
                    o.by.fail::<()>(format!("'{}': this prefab needs one positive scale for all axes", o.path))?;
                }
                let name = flat.names[i].clone();
                let d = PrefabDesc { prefab, name, pos, rot: flat.turns[i], scale: scale.x, ground: false };
                let (by, soil) = (self.origin(o), flat.soil[i].map(|g| flat.places[g].pos.xz()));
                let first = out.entity.len();
                if model.old {
                    out.put_at(&rest, &d, Some(&by), soil);
                } else {
                    let inside = |n: &str| names.contains(full(&d.name, n).as_str());
                    out.put_rest(&rest, &d, Some(&by), &inside, soil);
                }
                for e in out.entity.iter_mut().skip(first) {
                    let own = Place { pos: e.pos, rot: e.quat(), scale: e.scale.vec() };
                    let local = own.seen_from(flat.places[i]);
                    let hang = Hang { parent: Some(base + i), local, ..Default::default() };
                    e.hang.get_or_insert_with(|| Box::new(hang)).parent.get_or_insert(base + i);
                }
            }
        }
        Ok(())
    }
    fn rest(&mut self, name: &str) -> Result<Arc<SceneDesc>> {
        if let Some(rest) = self.rest.get(name) {
            return Ok(rest.clone());
        }
        let file = format!("prefabs/{name}.toml");
        let text = self.pre.a.text(&file)?;
        let f = File::new(&file, &text);
        let mut table = table_in(&f, &text)?;
        sheet(&f, &mut table, self.known)?;
        let mut out = SceneDesc::default();
        things(&f, &mut table, &mut out, Changes::default(), self.pre)?;
        ensure!(out.zone.is_empty(), "{file}: a prefab cannot contain a [[zone]]");
        if let Some(model) = self.reader.model(name) {
            for rows in &model.places {
                out.place.push(self.place(rows)?);
            }
        }
        let out = Arc::new(out);
        self.rest.insert(name.into(), out.clone());
        Ok(out)
    }
    fn place(&self, rows: &super::block::Rows) -> Result<PlaceDesc> {
        let o = self.reader.shared(rows)?;
        let single = ["character", "vehicle", "wheel", "camera"];
        let what = single.into_iter().find(|c| o.components.contains_key(*c));
        let what = what.or(o.socket.is_some().then_some("at")).or((!o.active).then_some("active"));
        if let Some(what) = what {
            o.at.fail::<()>(format!("a [[place]] cannot have '{what}', write an [[object]] for each"))?;
        }
        let origin =
            Origin { file: o.at.file.clone(), kind: ThingKind::Place, nr: rows.nr, line: o.at.line, within: None };
        let scale = if o.scale == Vec3::splat(o.scale.x) { Scale::One(o.scale.x) } else { Scale::Each(o.scale.into()) };
        let shared =
            EntityDesc { origin: Some(Arc::new(origin)), rot: o.rot, scale, ground: o.ground, ..describe(&o)? };
        PlaceDesc::new(shared, rows.columns.as_deref(), &rows.text, rows.first)
            .with_context(|| format!("{}: [[place]]", o.at))
    }
}
pub(crate) fn full(outer: &str, name: &str) -> String {
    if outer.is_empty() || name.is_empty() { name.into() } else { format!("{outer}/{name}") }
}
