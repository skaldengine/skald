//! Einen Vorschlag in die Dateien der Szene schreiben, mit `skald-edit`: Alles andere darin bleibt, wie es ist.
use super::super::name::label;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_core::world::{Entity, World};
use skald_edit::{Item, Project, ThingKind, Value, json};
use std::path::Path;

/// Auf Millimeter, ganze Zahlen ohne Punkt
fn n(v: f32) -> Value {
    let v = (v as f64 * 1000.0).round() / 1000.0;
    if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
}
pub fn list(v: Vec3) -> Value {
    json!(v.to_array().map(n))
}
/// Höhe über dem Gelände: So bleibt das Ding stehen, wenn sich das Gelände ändert
fn above(w: &World, p: Vec3) -> Vec3 {
    p.with_y(p.y - w.ground(p.x, p.z))
}
fn open(game: &Path, scene: &str) -> Result<Project> {
    let mut p = Project::new(game);
    p.open_scene(scene)?;
    Ok(p)
}
fn save(mut p: Project) -> Result<String> {
    let s = p.save()?;
    ensure!(s.blocked.is_empty(), "place: someone else is changing the same lines at the moment, try again");
    Ok(s.files.join(", "))
}

/// Neues Ding einer Szene
pub struct New<'a> {
    pub name: &'a str,
    pub model: &'a str,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
    /// Steht auf dem Gelände: `pos.y` zählt dann ab dort
    pub ground: bool,
    /// Halbe Kanten und Mitte eines Quaders als Festkörper, bei Größe 1
    pub solid: (Vec3, Vec3),
}
/// In die Hauptdatei der Szene. Rückgabe: Datei und neuer Text
pub fn add(game: &Path, w: &World, new: &New) -> Result<(String, String)> {
    let mut p = open(game, &w.scene_name)?;
    let s = new.scale;
    let pos = if new.ground { above(w, new.pos) } else { new.pos };
    let v = json!({
        "name": new.name, "model": new.model, "pos": list(pos), "rot": [n(new.yaw), 0, 0],
        "scale": if s.x == s.y && s.y == s.z { n(s.x) } else { list(s) }, "ground": new.ground,
        "collider": {"shape": "box", "size": list(new.solid.0), "offset": list(new.solid.1)},
    });
    let id = p.add(&format!("scenes/{}.toml", w.scene_name), ThingKind::Entity, v, None)?;
    let text = p.source(id).unwrap_or_default().trim().to_string();
    Ok((save(p)?, text))
}
/// In 2D: ein Bild oder ein Prefab
pub fn add2(game: &Path, w: &World, what: &str, prefab: bool, name: &str, pos: Vec3) -> Result<(String, String)> {
    ensure!(name.is_empty() || w.find(name).is_none(), "name: '{name}' is already used in this scene");
    let mut p = open(game, &w.scene_name)?;
    let (kind, key) = if prefab { (ThingKind::Prefab, "prefab") } else { (ThingKind::Entity, "sprite") };
    let mut v = json!({"name": name, "pos": [n(pos.x), n(pos.y)]});
    v[key] = what.into();
    let id = p.add(&format!("scenes/{}.toml", w.scene_name), kind, v, None)?;
    let text = p.source(id).unwrap_or_default().trim().to_string();
    Ok((save(p)?, text))
}
/// Ein Ding in 2D umsetzen, auch eine Zeile. Steht es allein in einem Prefab, wandert dieses
pub fn shift2(game: &Path, w: &World, e: &Entity, pos: Vec3) -> Result<(String, String)> {
    let (who, from) = (label(w, e), e.origin.as_ref());
    let from = from.with_context(|| format!("'{who}' comes from a script, so write the position there"))?;
    let mut p = open(game, &w.scene_name)?;
    let (item, part) = p.hit(e).with_context(|| format!("'{who}' is not in {from} any more, wait for the reload"))?;
    let own = part.and_then(|p2| p.value(p2, "pos")).and_then(|v| Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?]));
    let [x, y] = own.unwrap_or_default();
    let pos = pos - Vec3::new(x as f32, y as f32, 0.0);
    p.set(item, "pos", list(pos))?;
    let line = p.line(item).map_or(String::new(), |l| format!(":{l}"));
    Ok((save(p)? + &line, format!("pos = [{}, {}]", n(pos.x), n(pos.y))))
}
/// Ein Ding umsetzen, auch eine Zeile eines `[[place]]`. Neigung und Rollen bleiben
pub fn shift(game: &Path, w: &World, e: &Entity, pos: Vec3, yaw: f32) -> Result<(String, String)> {
    let who = label(w, e);
    let from = e.origin.as_ref();
    let from = from.with_context(|| format!("'{who}' comes from a script, so write the position there"))?;
    ensure!(
        from.within.is_none(),
        "'{who}' is part of a prefab, moving it would move it in every copy. Move the whole [[prefab]] in {}",
        from.root()
    );
    ensure!(from.kind != ThingKind::Scatter, "'{who}' is scattered by the [[scatter]] in {from}, it has no own place");
    let mut p = open(game, &w.scene_name)?;
    let (item, _) = p.hit(e).with_context(|| format!("'{who}' is not in {from} any more, wait for the reload"))?;
    let pos = if p.value(item, "ground") == Some(json!(true)) { above(w, pos) } else { pos };
    turn(&mut p, item, pos, yaw)?;
    let rot = p.value(item, "rot").unwrap_or_default();
    let line = p.line(item).map_or(String::new(), |l| format!(":{l}"));
    Ok((save(p)? + &line, format!("pos = {}, rot = {rot}", list(pos))))
}
fn turn(p: &mut Project, item: Item, pos: Vec3, yaw: f32) -> Result<()> {
    let mut rot = p.value(item, "rot").filter(|r| r.as_array().is_some_and(|r| r.len() == 3));
    let rot = rot.get_or_insert_with(|| json!([0, 0, 0]));
    rot[0] = n(yaw);
    let rot = rot.take();
    p.transact("Place", |p| {
        p.set(item, "pos", list(pos))?;
        p.set(item, "rot", rot)
    })
}

/// Wo ein Ding im Text steht: `scenes/valley/rocks.toml:12`, bei Teilen eines Prefabs in dessen Datei
pub struct Lines(Option<Project>);
impl Lines {
    pub fn new(game: &Path, scene: &str) -> Self {
        Self(open(game, scene).ok())
    }
    pub fn of(&self, e: &Entity) -> Option<String> {
        let (p, o) = (self.0.as_ref()?, e.origin.as_ref()?);
        let (whole, part) = p.hit(e)?;
        Some(format!("{}:{}", o.file, p.line(part.unwrap_or(whole))?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FILE: &str = "[env]\nfog = 1\n\n[[entity]]\nname = \"a\"\nmodel = \"x\"\npos = [1, 2, 3] # here\nrot = [5, 6, 7]\n\n\
                        [[place]]\nmodel = \"y\"\nrows = \"\"\"\n1 0 1 90\n2 0 2\n\"\"\"\n";
    #[test]
    fn only_the_position_changes() {
        let dir = std::env::temp_dir().join(format!("skald-put-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        std::fs::write(dir.join("scenes/t.toml"), FILE).unwrap();
        let mut p = open(&dir, "t").unwrap();
        let a = p.find("t", "a").unwrap();
        turn(&mut p, a.into(), Vec3::new(4.0, 0.5, -1.25), 90.0).unwrap();
        let mut from = p.scene("t").into_iter().filter_map(|i| p.origin(i));
        let o = from.find(|o| o.0.kind == ThingKind::Place).unwrap().0;
        let row = p.resolve(&o, Some(1)).unwrap();
        turn(&mut p, row, Vec3::new(5.0, 0.0, 6.0), 45.0).unwrap();
        save(p).unwrap();
        let t = std::fs::read_to_string(dir.join("scenes/t.toml")).unwrap();
        assert!(t.contains("pos = [4, 0.5, -1.25] # here\nrot = [90, 6, 7]\n"), "{t}");
        assert!(t.contains("\n1 0 1 90\n5 0 6 45\n") && t.starts_with("[env]\nfog = 1\n"), "{t}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
