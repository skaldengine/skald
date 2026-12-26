use super::super::name::label;
use anyhow::{Context, Result, ensure};
use glam::{DVec3, Vec3};
use skald_core::world::{Entity, World};
use skald_edit::{Item, Project, ThingKind, Value, json};
use std::path::Path;

fn n(v: f32) -> Value {
    let v = (v as f64 * 1000.0).round() / 1000.0;
    if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
}
pub fn list(v: Vec3) -> Value {
    json!(v.to_array().map(n))
}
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

pub struct New<'a> {
    pub name: &'a str,
    pub model: &'a str,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
    pub ground: bool,
    pub solid: (Vec3, Vec3),
}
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
pub fn shift2(game: &Path, w: &World, e: &Entity, pos: Vec3) -> Result<(String, String)> {
    let (who, from) = (label(w, e), e.origin.as_ref());
    let from = from.with_context(|| format!("'{who}' comes from a script, so write the position there"))?;
    let mut p = open(game, &w.scene_name)?;
    let (item, part) = p.hit(e).with_context(|| format!("'{who}' is not in {from} any more, wait for the reload"))?;
    if p.object_at(item).is_some() {
        return stand(p, &|x, z| w.ground(x, z), item, pos, None);
    }
    let own = part.and_then(|p2| p.value(p2, "pos")).and_then(|v| Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?]));
    let [x, y] = own.unwrap_or_default();
    let pos = pos - Vec3::new(x as f32, y as f32, 0.0);
    p.set(item, "pos", list(pos))?;
    let line = p.line(item).map_or(String::new(), |l| format!(":{l}"));
    Ok((save(p)? + &line, format!("pos = [{}, {}]", n(pos.x), n(pos.y))))
}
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
    if p.object_at(item).is_some() {
        return stand(p, &|x, z| w.ground(x, z), item, pos, Some(yaw));
    }
    let pos = if p.value(item, "ground") == Some(json!(true)) { above(w, pos) } else { pos };
    turn(&mut p, item, pos, yaw)?;
    let rot = p.value(item, "rot").unwrap_or_default();
    let line = p.line(item).map_or(String::new(), |l| format!(":{l}"));
    Ok((save(p)? + &line, format!("pos = {}, rot = {rot}", list(pos))))
}
fn stand(
    mut p: Project,
    ground: &dyn Fn(f32, f32) -> f32,
    item: Item,
    pos: Vec3,
    yaw: Option<f32>,
) -> Result<(String, String)> {
    let now = p.world_place(item).context("the object does not exist any more")?;
    ensure!(!now.carried, "this object is held by another one, move that one");
    let mut to = pos.as_dvec3();
    if yaw.is_none() {
        to.z = now.pos.z;
    } else if now.ground {
        to.y -= ground(pos.x, pos.z) as f64;
    } else if let Some(soil) = now.soil {
        to.y -= ground(soil.x as f32, soil.y as f32) as f64;
    }
    let deg = yaw.map(|yaw| DVec3::new(yaw as f64, now.deg.y, now.deg.z));
    p.place_in_world(item, Some((to * 1000.0).round() / 1000.0), deg, None)?;
    let line = p.line(item).map_or(String::new(), |l| format!(":{l}"));
    let said = |key: &str| format!("{key} = {}", p.value(item, key).unwrap_or_default());
    let text = if yaw.is_some() { format!("{}, {}", said("pos"), said("rot")) } else { said("pos") };
    Ok((save(p)? + &line, text))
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
    #[test]
    fn an_object_goes_where_it_was_placed_also_below_another_one() {
        let dir = std::env::temp_dir().join(format!("skald-put-objects-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        let text = "[[object]]\nname = \"cart\"\npos = [10, 0, 0]\n\n[[object]]\nname = \"cart/box\"\nmodel = \"x\"\n";
        std::fs::write(dir.join("scenes/t.toml"), text).unwrap();
        let p = open(&dir, "t").unwrap();
        let all = p.objects("scenes/t.toml").unwrap();
        let item = p.object_item(&all, all.at("cart/box").unwrap()).unwrap();
        let (_, told) = stand(p, &|_, _| 0.0, item, Vec3::new(12.0, 1.0, -3.0), Some(90.0)).unwrap();
        assert!(told.starts_with("pos = [2") && told.contains("rot = [90"), "{told}");
        let now = std::fs::read_to_string(dir.join("scenes/t.toml")).unwrap();
        assert!(now.contains("name = \"cart\"\npos = [10, 0, 0]\n"), "{now}");
        assert!(now.contains("pos = [2, 1, -3]"), "{now}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
