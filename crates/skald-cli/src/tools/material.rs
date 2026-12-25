//! `skald material`: Oberflächen vom Lager (`skald-matter`) aussuchen und als Textursatz ins Spiel schreiben.
use crate::names::name_ok;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use skald_asset::make::{is_signed, save_png};
use skald_core::files::Workspace;
use skald_matter::{ALL, Look, Preset, find, sheet};
use std::path::{Path, PathBuf};

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// List the surfaces in stock, or those whose name or description contains a word
    List { word: Option<String> },
    /// Write one of them into the game: textures/<name>_*.png and the table in materials/<name>.toml.
    /// Repeat it with other values to change the pictures, the table stays as it is
    New {
        /// Name of the material and its textures: a–z, digits, _ and -
        name: String,
        /// Surface to start from, see: skald material list
        #[arg(long)]
        like: String,
        #[command(flatten)]
        look: Wish,
        /// Edge of the pictures in pixels: 256, 512, 1024, 2048 or 4096
        #[arg(long, default_value_t = 1024)]
        px: usize,
        /// Write over pictures of this name that did not come from here
        #[arg(long)]
        replace: bool,
    },
    /// Draw surfaces side by side into one picture, to choose from. No graphics card needed
    Sheet {
        /// Names, default is everything in stock
        names: Vec<String>,
        #[command(flatten)]
        look: Wish,
        #[arg(short, long, default_value = "cache/materials.png")]
        out: PathBuf,
    },
}
#[derive(clap::Args)]
pub struct Wish {
    /// Main colour, linear: 0.3,0.1,0.06
    #[arg(long, value_name = "R,G,B", value_parser = color)]
    color: Option<Vec3>,
    /// 0 = new, 1 = worn out: rust, cracks, dirt, chipped paint
    #[arg(long, default_value_t = 0.4)]
    wear: f32,
    /// Another number, another piece of the same material
    #[arg(long, default_value_t = 1)]
    seed: u32,
}
fn color(s: &str) -> Result<Vec3, String> {
    let v: Vec<f32> = s.split([',', ';']).map(|x| x.trim().parse().unwrap_or(f32::NAN)).collect();
    match v[..] {
        [r, g, b] if v.iter().all(|x| (0.0..=1.0).contains(x)) => Ok(Vec3::new(r, g, b)),
        _ => Err("three numbers from 0 to 1 are needed, for example 0.3,0.1,0.06".into()),
    }
}
impl Wish {
    fn look(&self, px: usize) -> Result<Look> {
        ensure!((0.0..=1.0).contains(&self.wear), "--wear must be between 0 and 1, it is {}", self.wear);
        Ok(Look { px, seed: self.seed, wear: self.wear, color: self.color })
    }
}

pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<Value> {
    match c {
        Cmd::List { word } => list(word.as_deref()),
        Cmd::New { name, like, look, px, replace } => {
            let dir = root.game(game);
            create(&dir, name, stock(like)?, &look.look(*px)?, *replace)
        }
        Cmd::Sheet { names, look, out } => draw(names, &look.look(1024)?, &root.join(out)),
    }
}
fn stock(name: &str) -> Result<&'static Preset> {
    find(name).with_context(|| {
        let all: Vec<_> = ALL.iter().map(|p| p.name).collect();
        format!("There is no surface '{name}' in stock. Available: {}", all.join(", "))
    })
}
fn list(word: Option<&str>) -> Result<Value> {
    let w = word.unwrap_or("").to_lowercase();
    let hits: serde_json::Map<_, _> = ALL
        .iter()
        .filter(|p| p.name.contains(&w) || p.about.to_lowercase().contains(&w))
        .map(|p| (p.name.to_string(), json!(p.about)))
        .collect();
    ensure!(!hits.is_empty(), "Nothing in stock matches '{w}'. All of it: skald material list");
    Ok(Value::Object(hits))
}

/// Datei des Spiels, in der das Material schon steht
pub(super) fn known(dir: &Path, name: &str) -> Result<Option<PathBuf>> {
    let more = std::fs::read_dir(dir.join("materials")).into_iter().flatten().flatten().map(|f| f.path());
    for f in std::iter::once(dir.join("materials.toml")).chain(more) {
        if f.extension().is_none_or(|e| e != "toml") || !f.exists() {
            continue;
        }
        let t: toml::Table = std::fs::read_to_string(&f)?
            .parse()
            .with_context(|| format!("{} cannot be read, fix it first", f.display()))?;
        if t.contains_key(name) {
            return Ok(Some(f));
        }
    }
    Ok(None)
}
fn foreign(dir: &Path, name: &str) -> Option<PathBuf> {
    let all = std::fs::read_dir(dir.join("textures")).into_iter().flatten().flatten().map(|f| f.path());
    let ours = |p: &PathBuf| {
        let stem = p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix(name)).unwrap_or_default();
        ["_base", "_norm", "_orm", "_height", "_mask"].contains(&stem)
    };
    all.filter(ours).find(|p| !is_signed(p))
}
fn create(dir: &Path, name: &str, p: &Preset, l: &Look, replace: bool) -> Result<Value> {
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    if ![256, 512, 1024, 2048, 4096].contains(&l.px) {
        bail!("--px must be 256, 512, 1024, 2048 or 4096, it is {}", l.px);
    }
    if let Some(f) = foreign(dir, name).filter(|_| !replace) {
        bail!("{} is not from this command, --replace writes over it. Or take another name", f.display());
    }
    let old = known(dir, name)?;
    let s = p.surface(l);
    s.save(&dir.join("textures"), name)?;
    let layer = format!("a = {{ set = \"{name}\", size = {:?}{} }}", s.size, p.layer);
    let table = format!("# {}\n[{name}]\n{layer}\n{}\n", p.about, p.extra);
    let file = match &old {
        Some(f) => f.clone(),
        None => {
            let f = dir.join("materials").join(format!("{name}.toml"));
            ensure!(!f.exists(), "{} already exists and holds other materials, choose another name", f.display());
            std::fs::create_dir_all(dir.join("materials"))?;
            std::fs::write(&f, table.trim_end().to_string() + "\n")?;
            f
        }
    };
    Ok(json!({
        "material": name, "like": p.name, "about": p.about, "tile_metres": s.size, "relief_metres": s.depth,
        "table": file, "table_written": old.is_none(), "textures": dir.join("textures").join(format!("{name}_*.png")),
        "next": format!("paint = {{ old = \"{name}\" }} at an [[entity]] puts it on a model"),
    }))
}

/// Kante eines Musters in Punkten, und wie viele nebeneinander
const EACH: usize = 224;
const GAP: usize = 6;
fn draw(names: &[String], l: &Look, out: &Path) -> Result<Value> {
    let all: Vec<&Preset> = match names {
        [] => ALL.iter().collect(),
        n => n.iter().map(|n| stock(n)).collect::<Result<_>>()?,
    };
    let cols = (all.len() as f32).sqrt().ceil().clamp(1.0, 8.0) as usize;
    let cell = EACH + GAP;
    let (w, h) = (cols * cell, all.len().div_ceil(cols) * cell);
    let mut px = vec![20u8; w * h * 3];
    for (i, p) in all.iter().enumerate() {
        for (k, c) in sheet(&p.surface(l), EACH).iter().enumerate() {
            let (x, y) = (i % cols * cell + k % EACH, i / cols * cell + k / EACH);
            px[(y * w + x) * 3..][..3].copy_from_slice(c);
        }
    }
    save_png(out, w as u32, h as u32, 3, &px)?;
    let rows: Vec<_> = all.chunks(cols).map(|r| r.iter().map(|p| p.name).collect::<Vec<_>>().join(", ")).collect();
    Ok(json!({ "picture": out, "rows": rows }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_material_can_be_repeated() {
        let dir = std::env::temp_dir().join(format!("skald_material_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let l = Look { px: 256, ..Default::default() };
        let r = create(&dir, "wall", find("brick").unwrap(), &l, false).unwrap();
        assert_eq!(r["table_written"], true);
        let text = std::fs::read_to_string(dir.join("materials/wall.toml")).unwrap();
        let t: toml::Table = text.parse().unwrap();
        let m: skald_render::MaterialDesc = t["wall"].clone().try_into().unwrap();
        assert_eq!((m.a.set.as_str(), m.a.size), ("wall", 1.5));
        // Beim zweiten Mal bleiben die Zeilen des Menschen stehen
        std::fs::write(dir.join("materials/wall.toml"), text + "moss = 0.5\n").unwrap();
        let r = create(&dir, "wall", find("concrete").unwrap(), &l, false).unwrap();
        assert_eq!(r["table_written"], false);
        assert!(std::fs::read_to_string(dir.join("materials/wall.toml")).unwrap().contains("moss"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn pictures_from_elsewhere_stay_unless_asked() {
        let dir = std::env::temp_dir().join(format!("skald_material_own_{}", std::process::id()));
        let (own, l) = (dir.join("textures/wall_base.png"), Look { px: 256, ..Default::default() });
        std::fs::create_dir_all(dir.join("textures")).unwrap();
        std::fs::write(&own, "painted").unwrap();
        let e = create(&dir, "wall", find("brick").unwrap(), &l, false).unwrap_err();
        assert!(e.to_string().contains("--replace"), "{e}");
        assert_eq!(std::fs::read(&own).unwrap(), b"painted");
        create(&dir, "wall", find("brick").unwrap(), &l, true).unwrap();
        create(&dir, "wall", find("brick").unwrap(), &l, false).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn every_table_can_be_read() {
        for p in ALL {
            let t: toml::Table =
                format!("[x]\na = {{ set = \"x\", size = 1.0{} }}\n{}", p.layer, p.extra).parse().unwrap();
            t["x"].clone().try_into::<skald_render::MaterialDesc>().unwrap_or_else(|e| panic!("{}: {e}", p.name));
        }
    }
}
