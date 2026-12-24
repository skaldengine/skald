//! `skald model`: Dinge vom Lager (`skald-props`) aussuchen und als Modell mit Prefab und Materialien ins Spiel
//! schreiben. Die Oberflächen dazu malt `skald-matter`, wie bei `skald material`.
use super::material::known;
use crate::names::name_ok;
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_matter::Look;
use skald_props::{ALL, Prop, Thing, Want, find, mats};
use std::path::Path;

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// List the models in stock with their usual size, or those whose name or description contains a word
    List { word: Option<String> },
    /// Write one of them into the game: models/<name>.skraw, prefabs/<name>.toml and the materials it needs.
    /// Repeat it with other values to replace the model and the prefab, materials stay as they are
    New(New),
}
#[derive(clap::Args)]
pub struct New {
    /// Name of the model and the prefab: a–z, digits, _ and -
    name: String,
    /// Model to start from, see: skald model list
    #[arg(long)]
    like: String,
    /// Another number, another piece of the same kind
    #[arg(long, default_value_t = 1)]
    seed: u32,
    /// 0 = new, 1 = old: crooked boards, broken edges, moss, dents. Also the wear of materials written for it
    #[arg(long, default_value_t = 0.4)]
    wear: f32,
    /// Width, height and depth in metres: 1.2,0.8,0.8. Without it the usual size of the list
    #[arg(long, value_name = "X,Y,Z", value_parser = size)]
    size: Option<Vec3>,
    /// A loose body that falls, rolls and can be pushed, instead of one that stands fast
    #[arg(long)]
    loose: bool,
    /// Materials of its own instead of those shared by all models: 'red' makes red_timber, red_iron, …
    #[arg(long, value_name = "NAME")]
    group: Option<String>,
    /// Edge of the pictures of new materials in pixels: 256, 512, 1024 or 2048
    #[arg(long, default_value_t = 1024)]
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
    let hits: serde_json::Map<_, _> = ALL
        .iter()
        .filter(|p| p.name.contains(&w) || p.about.to_lowercase().contains(&w))
        .map(|p| {
            let [x, y, z] = p.size;
            (p.name.to_string(), json!(format!("{}. {x} × {y} × {z} m", p.about)))
        })
        .collect();
    ensure!(!hits.is_empty(), "Nothing in stock matches '{w}'. All of it: skald model list");
    Ok(Value::Object(hits))
}
fn stock(name: &str) -> Result<&'static Prop> {
    find(name).with_context(|| {
        let all: Vec<_> = ALL.iter().map(|p| p.name).collect();
        format!("There is no model '{name}' in stock. Available: {}", all.join(", "))
    })
}

/// Daran erkennt der Befehl beim zweiten Mal seine eigene Datei
const OURS: &str = "# Written by 'skald model new', which replaces this file when you repeat it.";

fn create(dir: &Path, n: &New) -> Result<Value> {
    let name = n.name.as_str();
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    ensure!([256, 512, 1024, 2048].contains(&n.px), "--px must be 256, 512, 1024 or 2048, it is {}", n.px);
    let p = stock(&n.like)?;
    ensure!(
        !n.loose || p.kg > 0.0,
        "'{}' stands fast and cannot be --loose. Leave it out, or give the entity a mass and a simple collider yourself",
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
    let text = t.prefab(name, p.about, n.loose);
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
        "next": format!("[[prefab]] with prefab = \"{name}\" and pos = [0, 0, 0] puts it into a scene"),
    }))
}
/// Derselbe Befehl noch einmal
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
/// Steht in jeder Materialdatei des Befehls
const MADE: &str = "'skald model new'";

/// Schreibt das Material `kind` unter dem Namen `name`, wenn das Spiel noch keins mit diesem Namen hat
fn material(dir: &Path, kind: &str, name: &str, n: &New) -> Result<bool> {
    let picture = dir.join("textures").join(format!("{name}_base.png"));
    let old = known(dir, name)?;
    if let Some(f) = &old {
        // Steht die Tabelle im Repository und ihre Bilder nicht, werden sie noch einmal gemalt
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
            // Bilder dieses Namens können zu einem Material gehören, das anders heißt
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
        // Beim zweiten Mal ist es ein anderes Ding, die Materialien des Menschen bleiben
        std::fs::write(dir.join("materials/timber.toml"), file("materials/timber.toml") + "moss = 0.5\n").unwrap();
        let r = create(&dir, &New { size: Some(Vec3::splat(1.2)), ..wish("box", "crate") }).unwrap();
        assert_eq!((&r["replaced"], &r["materials_written"]), (&json!(true), &json!([])));
        assert!(file("materials/timber.toml").contains("moss"));
        assert_eq!(entities(&file("prefabs/box.toml"))[0].mass, 0.0);
        // Eigene Materialien, und Bilder, die fehlen, kommen wieder
        let red = || create(&dir, &New { group: Some("red".into()), ..wish("red_box", "crate") }).unwrap();
        assert!(red()["materials_written"].as_array().unwrap().contains(&json!("red_timber")));
        let m = skald_asset::RawMesh::load(&dir.join("models/red_box.skraw")).unwrap();
        assert!(m.materials.iter().all(|m| m.starts_with("red_")));
        std::fs::remove_file(dir.join("textures/red_timber_base.png")).unwrap();
        assert_eq!(red()["materials_written"], json!([]));
        assert!(dir.join("textures/red_timber_base.png").exists());
        // Was jemand sich angeeignet hat, gehört ihm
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
