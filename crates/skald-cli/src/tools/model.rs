use super::{figure, material::known};
use crate::{form, names::name_ok};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_matter::Look;
use skald_props::{ALL, Prop, Thing, Want, find, mats};
use std::path::Path;

#[derive(clap::Subcommand)]
pub enum Cmd {
    #[command(
        about = "List the models in stock with their usual size, or those whose name or description contains a word"
    )]
    List { word: Option<String> },
    #[command(
        about = "Write one of them into the game: models/<name>.skraw, prefabs/<name>.toml and the materials it needs. Repeat it with other values to replace the model and the prefab, materials stay as they are"
    )]
    New(New),
}
#[derive(clap::Args)]
pub struct New {
    #[arg(help = "Name of the model and the prefab: a–z, digits, _ and -")]
    name: String,
    #[arg(long, help = "Model to start from, see: skald model list")]
    like: String,
    #[arg(long, default_value_t = 1, help = "Another number, another piece of the same kind")]
    seed: u32,
    #[arg(
        long,
        default_value_t = 0.4,
        help = "0 = new, 1 = old: crooked boards, broken edges, moss, dents. Also the wear of materials written for it"
    )]
    wear: f32,
    #[arg(long, value_name = "X,Y,Z", value_parser = size, help = "Width, height and depth in metres: 1.2,0.8,0.8. Without it the usual size of the list")]
    size: Option<Vec3>,
    #[arg(long, help = "A loose body that falls, rolls and can be pushed, instead of one that stands fast")]
    loose: bool,
    #[arg(
        long,
        value_name = "NAME",
        help = "Materials of its own instead of those shared by all models: 'red' makes red_timber, red_iron, …"
    )]
    group: Option<String>,
    #[arg(
        long,
        default_value_t = 1024,
        help = "Edge of the pictures of new materials in pixels: 256, 512, 1024 or 2048"
    )]
    px: usize,
}
fn size(s: &str) -> Result<Vec3, String> {
    let v: Vec<f32> = s.split([',', ';']).map(|x| x.trim().parse().unwrap_or(f32::NAN)).collect();
    match v[..] {
        [x, y, z] if v.iter().all(|x| *x > 0.0 && x.is_finite()) => Ok(Vec3::new(x, y, z)),
        _ => Err("width, height and depth in metres are needed, for example 1.2,0.8,0.8".into()),
    }
}

pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<Value> {
    match c {
        Cmd::List { word } => list(word.as_deref()),
        Cmd::New(n) => create(&root.game(game), n),
    }
}
fn list(word: Option<&str>) -> Result<Value> {
    let w = word.unwrap_or("").to_lowercase();
    let figure = (figure::NAME, figure::ABOUT, [0.7, 1.8, 0.5]);
    let hits: serde_json::Map<_, _> = std::iter::once(figure)
        .chain(ALL.iter().map(|p| (p.name, p.about, p.size)))
        .filter(|p| p.0.contains(&w) || p.1.to_lowercase().contains(&w))
        .map(|(name, about, [x, y, z])| (name.to_string(), json!(format!("{about}. {x} × {y} × {z} m"))))
        .collect();
    ensure!(!hits.is_empty(), "Nothing in stock matches '{w}'. All of it: skald model list");
    Ok(Value::Object(hits))
}
fn stock(name: &str) -> Result<&'static Prop> {
    find(name).with_context(|| {
        let all: Vec<_> = std::iter::once(figure::NAME).chain(ALL.iter().map(|p| p.name)).collect();
        format!("There is no model '{name}' in stock. Available: {}", all.join(", "))
    })
}

const OURS: &str = "# Written by 'skald model new', which replaces this file when you repeat it.";

fn create(dir: &Path, n: &New) -> Result<Value> {
    let name = n.name.as_str();
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    ensure!([256, 512, 1024, 2048].contains(&n.px), "--px must be 256, 512, 1024 or 2048, it is {}", n.px);
    if n.like == figure::NAME {
        ensure!(
            n.size.is_none() && !n.loose && n.group.is_none(),
            "A figure takes no --size, --loose or --group. Give the object that stands in the scene a scale instead"
        );
        return figure::create(dir, name);
    }
    let p = stock(&n.like)?;
    ensure!(
        !n.loose || p.kg > 0.0,
        "'{}' stands fast and cannot be --loose. Leave it out, or give it a mass and a simple collider yourself",
        p.name
    );
    let prefab = dir.join("prefabs").join(format!("{name}.toml"));
    let models = dir.join("models");
    let old = prefab.exists().then(|| std::fs::read_to_string(&prefab)).transpose()?;
    match &old {
        Some(t) => ensure!(
            t.starts_with(OURS),
            "{} was not written by this command or is yours by now, choose another name",
            prefab.display()
        ),
        None => ensure!(
            !models.join(format!("{name}.skraw")).exists(),
            "The game already has a model '{name}', choose another name"
        ),
    }
    if let Some(g) = &n.group {
        ensure!(name_ok(g), "--group '{g}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    }
    let mut t = p.make(&Want { seed: n.seed, wear: n.wear, size: n.size })?;
    let (mut new, mut kept) = (vec![], vec![]);
    for m in t.materials() {
        let own = n.group.as_ref().map_or(m.to_string(), |g| format!("{g}_{m}"));
        if material(dir, m, &own, n)? { new.push(own) } else { kept.push(own) }
    }
    let (text, objects) = (t.prefab(name, p.about, n.loose), form::of_objects(dir));
    let text = if objects { form::prefab(name, &text)? } else { text };
    let word = if objects { "object" } else { "prefab" };
    if let Some(g) = &n.group {
        t.regroup(g);
    }
    for q in &t.parts {
        q.mesh.save(&models.join(format!("{}.skraw", Thing::model(name, q))))?;
    }
    let again = again(n);
    let head = format!("{OURS}\n# Delete these lines to make it yours. Command: {again}\n");
    skald_edit::write(&prefab, &(head + &text))?;
    let (lo, hi) = t.bounds();
    let measure = (hi - lo).to_array().map(|x| (x as f64 * 100.0).round() / 100.0);
    let kg = n.loose.then(|| (t.kg as f64 * 10.0).round() / 10.0);
    Ok(json!({
        "model": name, "like": p.name, "about": p.about, "metres": measure, "triangles": t.triangles(),
        "parts": t.parts.iter().map(|q| Thing::model(name, q)).collect::<Vec<_>>(),
        "kg": kg, "prefab": prefab, "replaced": old.is_some(),
        "materials_written": new, "materials_kept": kept,
        "next": format!("[[{word}]] with prefab = \"{name}\" and pos = [0, 0, 0] puts it into a scene"),
    }))
}
fn again(n: &New) -> String {
    let mut t = format!("skald model new {} --like {} --seed {} --wear {}", n.name, n.like, n.seed, n.wear);
    if let Some(s) = n.size {
        t += &format!(" --size {},{},{}", s.x, s.y, s.z);
    }
    if n.loose {
        t += " --loose";
    }
    if let Some(g) = &n.group {
        t += &format!(" --group {g}");
    }
    t
}
const MADE: &str = "'skald model new'";

fn material(dir: &Path, kind: &str, name: &str, n: &New) -> Result<bool> {
    let picture = dir.join("textures").join(format!("{name}_base.png"));
    let old = known(dir, name)?;
    if let Some(f) = &old {
        if picture.exists() || !std::fs::read_to_string(f)?.contains(MADE) {
            return Ok(false);
        }
    }
    let file = dir.join("materials").join(format!("{name}.toml"));
    ensure!(
        old.is_some() || !file.exists(),
        "{} exists but holds no material '{name}'. Add one there, or rename the file",
        file.display()
    );
    let m = mats::find(kind).with_context(|| format!("There is no material '{kind}' in stock"))?;
    let (size, layer) = match m.like {
        "" => (1.0, ""),
        like => {
            let p = skald_matter::find(like).with_context(|| format!("There is no surface '{like}' in stock"))?;
            let s = p.surface(&Look { px: n.px, seed: 1, wear: n.wear, color: m.color.map(Vec3::from) });
            if !picture.exists() {
                s.save(&dir.join("textures"), name)?;
            }
            (s.size, p.layer)
        }
    };
    if old.is_none() {
        skald_edit::write(&file, &format!("# For models of {MADE}, yours to change\n{}", m.table(name, size, layer)))?;
    }
    Ok(old.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::scene::EntityDesc;

    fn wish(name: &str, like: &str) -> New {
        New { name: name.into(), like: like.into(), seed: 1, wear: 0.4, size: None, loose: false, group: None, px: 256 }
    }
    fn entities(text: &str) -> Vec<EntityDesc> {
        let t: toml::Table = text.parse().unwrap_or_else(|e| panic!("{e}\n{text}"));
        let all = t["entity"].as_array().unwrap().clone();
        all.into_iter().map(|e| e.try_into().unwrap_or_else(|e| panic!("{e}\n{text}"))).collect()
    }
    #[test]
    fn a_new_model_can_be_repeated() {
        let dir = std::env::temp_dir().join(format!("skald_model_{}", std::process::id()));
        let file = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        let r = create(&dir, &New { loose: true, ..wish("box", "crate") }).unwrap();
        assert_eq!((&r["replaced"], &r["materials_kept"]), (&json!(false), &json!([])));
        assert!(dir.join("models/box.skraw").exists());
        let e = &entities(&file("prefabs/box.toml"))[0];
        assert!(e.model == "box" && e.mass > 1.0 && e.collider.is_some());
        std::fs::write(dir.join("materials/timber.toml"), file("materials/timber.toml") + "moss = 0.5\n").unwrap();
        let r = create(&dir, &New { size: Some(Vec3::splat(1.2)), ..wish("box", "crate") }).unwrap();
        assert_eq!((&r["replaced"], &r["materials_written"]), (&json!(true), &json!([])));
        assert!(file("materials/timber.toml").contains("moss"));
        assert_eq!(entities(&file("prefabs/box.toml"))[0].mass, 0.0);
        let red = || create(&dir, &New { group: Some("red".into()), ..wish("red_box", "crate") }).unwrap();
        assert!(red()["materials_written"].as_array().unwrap().contains(&json!("red_timber")));
        let m = skald_asset::RawMesh::load(&dir.join("models/red_box.skraw")).unwrap();
        assert!(m.materials.iter().all(|m| m.starts_with("red_")));
        std::fs::remove_file(dir.join("textures/red_timber_base.png")).unwrap();
        assert_eq!(red()["materials_written"], json!([]));
        assert!(dir.join("textures/red_timber_base.png").exists());
        std::fs::write(dir.join("prefabs/box.toml"), "[[entity]]\nmodel = \"box\"\n").unwrap();
        let e = create(&dir, &wish("box", "crate")).unwrap_err().to_string();
        assert!(e.contains("choose another name"), "{e}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn every_prefab_can_be_read() {
        for p in ALL {
            let t = p.make(&Want::default()).unwrap();
            for loose in [false, true] {
                let all = entities(&t.prefab("x", p.about, loose));
                assert_eq!(all.iter().filter(|e| !e.model.is_empty()).count(), t.parts.len(), "{}", p.name);
            }
        }
    }
    #[test]
    fn a_game_of_objects_gets_prefabs_of_objects() {
        let root = std::env::temp_dir().join(format!("skald_model_objects_{}", std::process::id()));
        let root = Workspace::flat(root);
        let dir = root.game("probe");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("game.toml"), "format = 2\ntitle = \"Probe\"\nstart = \"start\"\n").unwrap();
        let mut scene = String::new();
        for p in ALL {
            for loose in [false, p.kg > 0.0] {
                let name = format!("{}{}", p.name, if loose { "_loose" } else { "" });
                let text = p.make(&Want::default()).unwrap().prefab(&name, p.about, loose);
                let file = dir.join(format!("prefabs/{name}.toml"));
                skald_edit::write(&file, &form::prefab(&name, &text).unwrap()).unwrap();
                scene += &format!("[[object]]\nname = \"{name}{}\"\nprefab = \"{name}\"\n", scene.len());
            }
        }
        skald_edit::write(&dir.join("scenes/start.toml"), &scene).unwrap();
        let folder = skald_core::assets::Folder::open(&root, "probe").unwrap();
        let s = skald_core::scene::SceneDesc::load(&folder, "start").unwrap();
        let crate_ = s.entity.iter().find(|e| e.name.starts_with("crate_loose")).unwrap();
        assert!(crate_.mass > 1.0 && crate_.collider.is_some() && crate_.model == "crate_loose");
        std::fs::remove_dir_all(&*root).unwrap();
    }
    #[test]
    fn every_material_can_be_read() {
        for m in mats::ALL {
            let p = skald_matter::find(m.like);
            assert!(m.like.is_empty() || p.is_some(), "{}: no surface '{}'", m.name, m.like);
            let text = m.table(m.name, 1.0, p.map_or("", |p| p.layer));
            let t: toml::Table = text.parse().unwrap_or_else(|e| panic!("{}: {e}", m.name));
            let r = t[m.name].clone().try_into::<skald_render::MaterialDesc>();
            r.unwrap_or_else(|e| panic!("{}: {e}", m.name));
        }
    }
}
