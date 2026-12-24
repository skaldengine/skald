//! Wer einen Shader benutzt: Materialien, Gewässer und Schritte der Szene, Quellen eines Effekts.
use super::role::{Role, Table};
use crate::{editor::Cx, material};
use skald_edit::{Info, Item, Kind, ThingId};

#[derive(Clone, Debug, PartialEq)]
pub struct User {
    pub id: ThingId,
    pub role: Role,
    /// So heißt es in einer Auswahl
    pub title: String,
    /// Nur Materialien
    pub material: Option<String>,
}
/// Alle in geöffneten Dateien. Materialien gehören immer dazu
pub fn of(cx: &mut Cx, shader: &str) -> Vec<User> {
    let docs = &mut cx.ed.docs;
    let _ = docs.p.open("materials.toml");
    let _ = docs.p.open_folder("materials");
    let scene = docs.list();
    let p = &docs.p;
    let near = |f: &&str| *f == "materials.toml" || f.starts_with("materials/") || f.starts_with("effects/");
    let files = p.files().filter(near).flat_map(|f| p.list(f));
    let special = |i: &Info| p.get(i.id, if i.key == "screen" { "picture" } else { "decal" }).is_some();
    let one = |i: Info| {
        let same = i.kind != Kind::Root && p.get(i.id, "shader")?.as_str()? == shader;
        same.then(|| user(&i, p.get(i.id, "at").is_some_and(|a| a == "light"), special(&i)))?
    };
    files.chain(scene.iter().cloned()).filter_map(one).collect()
}
/// `special`: ein Material mit `decal`, ein Schritt mit `picture`
fn user(i: &Info, light: bool, special: bool) -> Option<User> {
    let name = if i.name.is_empty() { &i.label } else { &i.name };
    let (role, title) = match (i.file.split('/').next()?, i.key.as_str()) {
        ("effects", "emitter") => {
            let effect = i.file.trim_start_matches("effects/").trim_end_matches(".toml");
            (Role::Particle, format!("Particles {name} of {effect}"))
        }
        ("scenes" | "prefabs", "water") => (Role::Water, format!("Water {name}")),
        ("scenes", "compute") => (Role::Cell, format!("Step {name}")),
        ("scenes", "screen") if light => (Role::Light, "Light of the scene".into()),
        ("scenes", "screen") if special => (Role::Draw, format!("Picture {name}")),
        ("scenes", "screen") => (Role::Screen, "Picture of the scene".into()),
        ("materials" | "materials.toml", k) if !k.is_empty() => {
            let role = if special { Role::Decal } else { Role::Thing };
            return Some(User { id: i.id, role, title: format!("Material {k}"), material: Some(k.into()) });
        }
        _ => return None,
    };
    Some(User { id: i.id, role, title, material: None })
}
/// Modell eines Dings der Szene, und je Material des Modells, welches es statt dessen trägt
pub fn worn(cx: &Cx, i: Item) -> Option<(String, Vec<(String, String)>)> {
    let l = cx.live.as_ref()?;
    let w = l.game.world.borrow();
    let e = cx.ed.docs.map.ids(i).into_iter().filter_map(|id| w.get(id)).find(|e| !e.model.is_empty())?;
    let mut all: Vec<(String, String)> = vec![];
    for m in l.a.models.get(&e.model)?.materials.iter().filter(|m| !m.is_empty()) {
        if !all.iter().any(|a| a.0 == *m) {
            let now = e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m);
            all.push((m.clone(), now.clone()));
        }
    }
    (!all.is_empty()).then(|| (e.model.clone(), all))
}
/// Tabelle eines Materials, leer: Es steht nicht im Spiel
pub fn look(cx: &mut Cx, name: &str) -> Table {
    let p = &mut cx.ed.docs.p;
    material::find(p, name).and_then(|id| p.values(id)?.as_object().cloned()).unwrap_or_default()
}

#[test]
fn users_say_what_they_are() {
    let info = |file: &str, key: &str, name: &str| {
        let [key, file, name, label] = [key, file, name, "label"].map(String::from);
        Info { id: ThingId(1), kind: Kind::Table, key, file, line: 1, name, group: String::new(), label, rows: 0 }
    };
    let of = |f: &str, k: &str, n: &str, light, decal| user(&info(f, k, n), light, decal).map(|u| (u.role, u.title));
    assert_eq!(of("materials.toml", "gold", "", false, true), Some((Role::Decal, "Material gold".into())));
    assert_eq!(of("scenes/a.toml", "screen", "", true, false), Some((Role::Light, "Light of the scene".into())));
    assert_eq!(of("scenes/a.toml", "screen", "soft", false, true), Some((Role::Draw, "Picture soft".into())));
    let sparks = Some((Role::Particle, "Particles glow of torch".to_string()));
    assert_eq!(of("effects/torch.toml", "emitter", "glow", false, false), sparks);
    assert_eq!(of("scenes/a.toml", "entity", "", false, false), None);
}
