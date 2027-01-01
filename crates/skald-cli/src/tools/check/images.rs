use skald_core::{assets::Assets, effects::Library, files, scene::SceneDesc};
use skald_render::{OwnKind, Shade, Shelf};
use std::collections::BTreeMap;

pub fn hints(a: &Assets) -> Vec<String> {
    let shelf = Shelf::load(&a.shaders());
    if !shelf.shaders.iter().any(|s| s.values.iter().any(|v| v.kind == OwnKind::Image)) {
        return vec![];
    }
    let mut all = Bare { shelf, told: vec![] };
    all.materials(a);
    all.lands(a);
    all.effects(a);
    all.scenes(a);
    all.told
}
struct Bare {
    shelf: Shelf,
    told: Vec<String>,
}
impl Bare {
    fn ask(&mut self, at: &str, shader: &str, values: &Shade) {
        let Some((_, s)) = self.shelf.find(shader) else { return };
        self.told.extend(s.unset(values).map(|v| {
            format!(
                "Hint: {at}: {} has the image '{v}', but `values` does not name it, so it is white and flat. Write \
                 {v} = \"NAME\" into `values`, with the name of a texture set, or {v} = \"\" if it is meant to be white",
                s.label
            )
        }));
    }
    fn table(&mut self, at: &str, t: &toml::Table) {
        let Some(shader) = t.get("shader").and_then(|s| s.as_str()) else { return };
        let values = t.get("values").cloned().unwrap_or_else(|| toml::Value::Table(Default::default()));
        if let Ok(values) = values.try_into::<Shade>() {
            self.ask(at, shader, &values);
        }
    }
    fn materials(&mut self, a: &Assets) {
        let files = homes(a);
        for (name, m) in a.materials().unwrap_or_default() {
            if let (Some(shader), Some(file)) = (&m.shader, files.get(&name)) {
                self.ask(&format!("{file}, [{name}]"), shader, &m.values);
            }
        }
    }
    fn lands(&mut self, a: &Assets) {
        for n in a.list("lands", "toml") {
            let Ok(d) = a.land_desc(&n) else { continue };
            for g in &d.ground {
                self.table(&format!("lands/{n}.toml, [[ground]] '{}'", g.name), &g.material);
            }
            for l in &d.layer {
                if let Some(t) = &l.water {
                    self.table(&format!("lands/{n}.toml, water of the [[layer]] '{}'", l.name), t);
                }
            }
            if let Some(t) = &d.sea_water {
                self.table(&format!("lands/{n}.toml, sea_water"), t);
            }
        }
    }
    fn effects(&mut self, a: &Assets) {
        let Ok(all) = Library::load(a) else { return };
        for n in a.list("effects", "toml") {
            for (i, e) in all.find(&n).into_iter().flat_map(|d| &d.emitter).enumerate() {
                self.ask(&format!("effects/{n}.toml, [[emitter]] {}", called(&e.name, i)), &e.shader, &e.values);
            }
        }
    }
    fn scenes(&mut self, a: &Assets) {
        for s in a.list("scenes", "toml") {
            let Ok(d) = SceneDesc::load(a, &s) else { continue };
            let water = d.water.iter().enumerate();
            let water = water.map(|(i, w)| ("water", called(&w.name, i), &w.shader, &w.values));
            let steps = d.compute.iter().map(|c| ("compute", called(&c.name, 0), &c.shader, &c.values));
            let screens = d.screen.iter().map(|c| ("screen", called(c.key(), 0), &c.shader, &c.values));
            for (kind, name, shader, values) in water.chain(steps).chain(screens) {
                self.ask(&format!("scenes/{s}.toml, [[{kind}]] {name}"), shader, values);
            }
        }
    }
}
fn called(name: &str, i: usize) -> String {
    if name.is_empty() { format!("no. {}", i + 1) } else { format!("'{name}'") }
}
fn homes(a: &Assets) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for p in a.packs.list.iter() {
        let f = p.dir.join("materials.toml");
        let all = files::read_to_string(&f).ok().and_then(|t| t.parse::<toml::Table>().ok());
        let file = format!("materials.toml of the package '{}'", p.info.name);
        out.extend(all.unwrap_or_default().into_iter().map(|(n, _)| (n, file.clone())));
    }
    let more = a.list("materials", "toml").into_iter().map(|f| format!("materials/{f}.toml"));
    for file in std::iter::once("materials.toml".to_string()).chain(more) {
        let all = a.toml::<toml::Table>(&file).unwrap_or_default();
        out.extend(all.into_iter().map(|(n, _)| (n, file.clone())));
    }
    out
}
