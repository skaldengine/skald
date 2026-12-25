//! `skald effect`: Effekte vom Lager der Engine aussuchen und, umgefärbt oder größer, als Datei ins Spiel schreiben.
use crate::names::name_ok;
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use skald_core::{
    assets::Folder,
    effects::{EffectDesc, Library, built_in_texts},
    files::Workspace,
};
use skald_edit::effect::{Restyle, restyle};
use skald_packages::{Packages, moved};
use std::path::Path;

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// List the effects in stock and those of the game, or those whose name or description contains a word
    List { word: Option<String> },
    /// Write one into the game as effects/<name>.toml, in another color, size or strength
    New {
        /// Name of the new effect: a–z, digits, _ and -
        name: String,
        /// Effect to start from, one in stock or of the game, see: skald effect list
        #[arg(long)]
        like: String,
        #[command(flatten)]
        look: Wish,
        /// Sound of the game that plays when it starts
        #[arg(long, value_name = "NAME")]
        sound: Option<String>,
        /// Write over an effect of this name that the game already has
        #[arg(long)]
        replace: bool,
    },
}
#[derive(clap::Args)]
pub struct Wish {
    /// Color of everything that glows: 1,0.2,0.1. Smoke, dust and stones keep theirs
    #[arg(long, value_name = "R,G,B", value_parser = color)]
    color: Option<[f32; 3]>,
    /// How large, 1 = as it is
    #[arg(long, default_value_t = 1.0)]
    size: f32,
    /// How strong: number of particles, brightness, pressure. 1 = as it is
    #[arg(long, default_value_t = 1.0)]
    power: f32,
    /// Another number, another one of the same kind. 0 = like the original
    #[arg(long, default_value_t = 0)]
    seed: u32,
}
fn color(s: &str) -> Result<[f32; 3], String> {
    let v: Vec<f32> = s.split([',', ';']).map(|x| x.trim().parse().unwrap_or(f32::NAN)).collect();
    match v[..] {
        [r, g, b] if v.iter().all(|x| (0.0..=1000.0).contains(x)) && r + g + b > 0.0 => Ok([r, g, b]),
        _ => Err("three numbers are needed, for example 1,0.2,0.1".into()),
    }
}
impl Wish {
    fn style(&self) -> Restyle {
        Restyle { color: self.color, size: self.size, power: self.power, seed: self.seed }
    }
    /// So stünde es auf der Kommandozeile, ohne was nicht geändert wurde
    fn words(&self) -> String {
        let mut t = String::new();
        if let Some([r, g, b]) = self.color {
            t += &format!(" --color {r},{g},{b}");
        }
        for (name, v) in [("size", self.size), ("power", self.power)] {
            if v != 1.0 {
                t += &format!(" --{name} {v}");
            }
        }
        if self.seed != 0 {
            t += &format!(" --seed {}", self.seed);
        }
        t
    }
}

pub fn run(root: &Workspace, game: &str, c: &Cmd) -> Result<Value> {
    let dir = root.game(game);
    let packs = match dir.join("game.toml").exists() {
        true => Folder::open(root, game)?.packs,
        false => Packages { game: dir, ..Default::default() },
    };
    match c {
        Cmd::List { word } => list(&packs, word.as_deref().unwrap_or("")),
        Cmd::New { name, like, look, sound, replace } => create(&packs, name, like, look, sound.as_deref(), *replace),
    }
}
struct Own {
    name: String,
    text: String,
    from: String,
}
fn own(packs: &Packages) -> Vec<Own> {
    let read = |name: String| {
        let file = packs.path(&format!("effects/{name}.toml")).ok()?;
        let of = packs.list.iter().find(|p| file.starts_with(&p.dir));
        let from = of.map_or("this game".into(), |p| format!("package {}", p.info.name));
        Some(Own { text: std::fs::read_to_string(file).ok()?, name, from })
    };
    packs.list("effects", "toml").into_iter().filter_map(read).collect()
}
/// Erste Zeile der Datei, wenn sie ein Kommentar ist
fn about(text: &str) -> &str {
    text.lines().next().and_then(|l| l.strip_prefix('#')).unwrap_or("").trim()
}
fn facts(text: &str, d: &EffectDesc) -> Value {
    let l = d.load();
    let mut v = json!({ "about": about(text), "particles": l.particles });
    v["seconds"] = l.seconds.map_or(json!("until stopped"), |s| json!((s * 10.0).round() / 10.0));
    if l.lamps > 0 {
        v["lamps"] = json!(l.lamps);
    }
    v
}
fn list(packs: &Packages, word: &str) -> Result<Value> {
    let w = word.to_lowercase();
    let fits = |n: &str, t: &str| n.contains(&w) || about(t).to_lowercase().contains(&w);
    let mut hits = Map::new();
    for (n, t) in built_in_texts().iter().filter(|(n, t)| fits(n, t)) {
        let d: EffectDesc = toml::from_str(t).with_context(|| format!("the engine's effects/{n}.toml"))?;
        hits.insert(n.to_string(), facts(t, &d));
    }
    // Was das Spiel unter demselben Namen hat, geht vor
    for o in own(packs).into_iter().filter(|o| fits(&o.name, &o.text)) {
        let mut v = match toml::from_str(&o.text) {
            Ok(d) => facts(&o.text, &d),
            Err(e) => json!({ "about": about(&o.text), "error": e.to_string() }),
        };
        v["from"] = json!(o.from);
        hits.insert(o.name, v);
    }
    ensure!(!hits.is_empty(), "No effect matches '{word}'. All of them: skald effect list");
    Ok(Value::Object(hits))
}

fn create(packs: &Packages, name: &str, like: &str, w: &Wish, sound: Option<&str>, replace: bool) -> Result<Value> {
    let dir = &packs.game;
    ensure!(name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    let file = dir.join("effects").join(format!("{name}.toml"));
    ensure!(replace || !file.exists(), "{} already exists, --replace writes over it", file.display());
    let own = own(packs);
    let stock = built_in_texts().iter().find(|e| e.0 == like).map(|e| e.1);
    let text = own.iter().find(|o| o.name == like).map(|o| o.text.as_str()).or(stock).with_context(|| {
        if let Some(now) = moved::effect(like) {
            return now;
        }
        let all: Vec<_> = built_in_texts().iter().map(|e| e.0).collect();
        format!("There is no effect '{like}'. In stock: {}", all.join(", "))
    })?;
    let mut new = restyle(text, &w.style()).with_context(|| format!("effect '{like}'"))?;
    let made = format!("# Made with: skald effect new {name} --like {like}{}\n", w.words());
    let at = if new.starts_with('#') { new.find('\n').map_or(new.len(), |i| i + 1) } else { 0 };
    new.insert_str(at, &made);
    let mut d: EffectDesc = toml::from_str(&new)?;
    if let Some(s) = sound {
        ensure!(d.sound.is_none(), "'{like}' already has a [sound], change its name in the file");
        new = format!("{}\n[sound]\nname = {}\n", new.trim_end(), toml::Value::from(s));
        d = toml::from_str(&new)?;
    }
    // Kinder aus dem Spiel gehören dazu, was darin sonst noch falsch ist, nicht
    let mut l = Library::plain();
    for e in d.emitter.iter().map(|e| &e.child).filter(|c| !c.is_empty()) {
        if let Some(Own { name, text, .. }) = own.iter().find(|o| o.name == *e) {
            l.put(name, toml::from_str(text).with_context(|| format!("effects/{name}.toml"))?)?;
        }
    }
    l.put(name, d.clone())?;
    std::fs::create_dir_all(dir.join("effects"))?;
    std::fs::write(&file, &new)?;
    let mut v = facts(&new, &d);
    (v["effect"], v["like"], v["file"]) = (json!(name), json!(like), json!(file));
    v["next"] = json!(format!(
        "fx:play(\"{name}\", {{ pos = p }}) starts it. To see it: skald strip 0.05,0.2,0.5,1 --code \
         \"fx:play('{name}', {{ pos = v3(0, 1, 0) }})\" --cam 0,1.5,5 --target 0,1,0"
    ));
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wish() -> Wish {
        Wish { color: Some([0.1, 0.3, 1.0]), size: 2.0, power: 1.0, seed: 3 }
    }
    #[test]
    fn a_new_effect_can_be_made_from_stock_and_from_the_game() {
        let dir = std::env::temp_dir().join(format!("skald_effect_{}", std::process::id()));
        let packs = Packages { game: dir.clone(), ..Default::default() };
        let r = create(&packs, "cold_cut", "explosion", &wish(), Some("swish"), false).unwrap();
        assert_eq!((r["effect"].as_str(), r["like"].as_str()), (Some("cold_cut"), Some("explosion")));
        let text = std::fs::read_to_string(dir.join("effects/cold_cut.toml")).unwrap();
        let made = "# Made with: skald effect new cold_cut --like explosion --color 0.1,0.3,1 --size 2 --seed 3";
        assert_eq!(text.lines().nth(1), Some(made));
        assert_eq!(toml::from_str::<EffectDesc>(&text).unwrap().sound.unwrap().name, "swish");
        let e = create(&packs, "cold_cut", "explosion", &wish(), None, false).unwrap_err();
        assert!(e.to_string().contains("--replace"), "{e}");
        create(&packs, "colder", "cold_cut", &wish(), None, false).unwrap();
        let l = list(&packs, "cold").unwrap();
        assert_eq!(l["colder"]["from"], "this game");
        let none = |like| create(&packs, "x", like, &wish(), None, false).unwrap_err().to_string();
        assert!(none("nothing").contains("explosion"));
        assert!(none("slash_sword").contains("skald package add effects"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[test]
    fn the_list_can_be_searched() {
        let none = &Packages { game: "no such folder".into(), ..Default::default() };
        let all = list(none, "").unwrap();
        assert_eq!(all.as_object().unwrap().len(), built_in_texts().len());
        assert_eq!(all["campfire"]["seconds"], "until stopped");
        assert!(list(none, "firework").unwrap().as_object().unwrap().len() < 9);
        assert!(list(none, "zzz").is_err());
        assert_eq!(color("1, 0.5;0"), Ok([1.0, 0.5, 0.0]));
        assert!(color("0,0,0").is_err() && color("red").is_err());
    }
}
