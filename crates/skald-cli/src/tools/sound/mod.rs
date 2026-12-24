//! `skald sound list` und `skald sound new`: Klänge und Musik vom Lager (`skald-tones`) aussuchen und ins Spiel
//! schreiben. Alles andere hinter `skald sound` beantwortet der laufende Dev-Modus (`commands/sound.rs`).
mod music;
mod rules;
mod write;

use crate::{client, place};
use anyhow::{Result, ensure};
use clap::Parser;
use serde_json::{Value, json};
use skald_tones::{ALL, Kind, SETS, Want, song};

#[derive(Parser)]
#[command(
    name = "skald sound",
    bin_name = "skald sound",
    no_binary_name = true,
    about = "Sounds and music in stock, made from rules: steps, blows, shots, doors, weather, pieces with layers"
)]
struct Opts {
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(clap::Subcommand)]
enum Cmd {
    /// List the sounds and pieces in stock, or those whose name or description contains a word
    List { word: Option<String> },
    /// Write one of them into the game: files in sounds/ and their rules in sound/<name>.toml or music/<name>.toml.
    /// Repeat it with other values to replace the files
    New(New),
}
#[derive(clap::Args)]
struct New {
    /// Name of the sound: a–z, digits, _ and -
    name: String,
    /// Sound or piece to start from, see: skald sound list
    #[arg(long)]
    like: String,
    /// Another number, another recording of the same thing
    #[arg(long, default_value_t = 1)]
    seed: u32,
    /// Length in seconds, default is the usual one. Music takes whole groups of four bars
    #[arg(long)]
    secs: Option<f32>,
    /// 0 = soft and muffled, 1 = hard and bright
    #[arg(long, default_value_t = 0.5)]
    hard: f32,
    /// 2 = twice as large: deeper and longer. 0.25 to 4
    #[arg(long, default_value_t = 1.0)]
    size: f32,
    /// Reverberation in the file: 0 = dry, 0.3 = chamber, 0.6 = hall, 1 = cave. Leave it out where the scene has
    /// space = true
    #[arg(long, default_value_t = 0.0)]
    room: f32,
    /// How many versions take turns, 1 to 20
    #[arg(long)]
    versions: Option<usize>,
    /// Always WAV. Otherwise everything longer than 6 seconds becomes Opus, a tenth of the size
    #[arg(long)]
    wav: bool,
}
impl New {
    fn want(&self) -> Want {
        Want { seed: self.seed, secs: self.secs, hard: self.hard, size: self.size, room: self.room }
    }
    /// Derselbe Befehl noch einmal, nur mit dem, was abweicht
    fn again(&self, name: &str, like: &str) -> String {
        let mut t = format!("skald sound new {name} --like {like} --seed {}", self.seed);
        let mut add = |k: &str, v: Option<String>| t += &v.map_or(String::new(), |v| format!(" --{k} {v}"));
        let unlike = |x: f32, usual: f32| (x != usual).then(|| x.to_string());
        add("secs", self.secs.map(|s| s.to_string()));
        add("hard", unlike(self.hard, 0.5));
        add("size", unlike(self.size, 1.0));
        add("room", unlike(self.room, 0.0));
        add("versions", self.versions.map(|n| n.to_string()));
        if self.wav {
            t += " --wav";
        }
        t
    }
}
/// Gehören diese Wörter hierher und nicht an den Dev-Modus?
pub fn wants(words: &[String]) -> bool {
    words[0] == "sound" && words.get(1).is_some_and(|w| ["list", "new", "help"].contains(&w.as_str()))
}
pub fn run(here: &place::Place, words: &[String]) -> Result<()> {
    let v = match Opts::parse_from(&words[1..]).cmd {
        Cmd::List { word } => list(word.as_deref())?,
        Cmd::New(n) => create(&here.root.game(here.game()?), &n)?,
    };
    println!("{}", client::pretty(&v));
    Ok(())
}
fn list(word: Option<&str>) -> Result<Value> {
    let w = word.unwrap_or("").to_lowercase();
    let about = |k: &Kind| {
        let kind = if k.looped { "loop" } else { "once" };
        let versions = if k.versions > 1 { format!(", {} versions", k.versions) } else { String::new() };
        format!("{}. {} s, {kind}{versions}", k.about, k.secs)
    };
    let pieces = song::ALL.iter().map(|s| (s.name, format!("{}. Music, {:.0} s per part", s.about, s.secs())));
    let sets = SETS.iter().map(|(n, pre, about)| (*n, format!("{about}: writes <name>_… for each {pre}…")));
    let hits: serde_json::Map<_, _> = ALL
        .iter()
        .map(|k| (k.name, about(k)))
        .chain(sets)
        .chain(pieces)
        .filter(|(n, about)| n.contains(&w) || about.to_lowercase().contains(&w))
        .map(|(n, about)| (n.to_string(), json!(about)))
        .collect();
    ensure!(!hits.is_empty(), "Nothing in stock matches '{w}'. All of it: skald sound list");
    Ok(Value::Object(hits))
}
fn create(dir: &std::path::Path, n: &New) -> Result<Value> {
    let name = n.name.as_str();
    ensure!(crate::names::name_ok(name), "'{name}' cannot be used as a name. Allowed: letters a–z, digits, _ and -");
    if let Some((front, nr)) = name.rsplit_once('_') {
        // `name_2` hieße: zweite Fassung von `name`
        let digits = !nr.is_empty() && nr.chars().all(|c| c.is_ascii_digit());
        ensure!(!digits, "'{name}' would count as version {nr} of '{front}'. Choose a name that does not end in _{nr}");
    }
    ensure!(n.versions.is_none_or(|v| (1..=20).contains(&v)), "--versions must lie between 1 and 20");
    if let Some(s) = song::find(&n.like) {
        ensure!(n.versions.is_none(), "Music has no --versions. Write a second piece with another --seed");
        return music::write(dir, n, s);
    }
    if let Some(all) = skald_tones::set(&n.like) {
        let named: Vec<_> = all.into_iter().map(|(end, k)| (format!("{name}_{end}"), k)).collect();
        // Erst alle prüfen, dann schreiben: Eine halbe Sammlung hilft niemandem
        for (own, _) in &named {
            write::free(dir, own)?;
        }
        let made = named.iter().map(|(own, k)| write::sound(dir, own, k, n)).collect::<Result<Vec<_>>>()?;
        return Ok(json!({ "set": n.like, "sounds": made }));
    }
    let Some(k) = skald_tones::find(&n.like) else {
        let mut all: Vec<_> = ALL.iter().map(|k| k.name).chain(SETS.iter().map(|s| s.0)).collect();
        all.extend(song::ALL.iter().map(|s| s.name));
        anyhow::bail!("There is no sound '{}' in stock. Available: {}", n.like, all.join(", "));
    };
    write::free(dir, name)?;
    write::sound(dir, name, k, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::audio::book::Book;
    use std::path::PathBuf;

    /// Ein leerer Ordner, der mit dem Test verschwindet
    struct Game(PathBuf);
    impl Game {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("skald-sound-{name}-{}", std::process::id()));
            std::fs::remove_dir_all(&d).ok();
            std::fs::create_dir_all(&d).unwrap();
            Self(d)
        }
        fn run(&self, words: &str) -> Result<Value> {
            match Opts::try_parse_from(words.split(' '))?.cmd {
                Cmd::New(n) => create(&self.0, &n),
                Cmd::List { word } => list(word.as_deref()),
            }
        }
        fn has(&self, f: &str) -> bool {
            self.0.join(f).exists()
        }
        fn book(&self) -> Book {
            Book::read(&self.0).unwrap()
        }
    }
    impl Drop for Game {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }
    #[test]
    fn a_step_brings_versions_rules_and_its_ground() {
        let g = Game::new("step");
        g.run("new boot_mud --like step_mud").unwrap();
        assert!(g.has("sounds/boot_mud_1.wav") && g.has("sounds/boot_mud_5.wav") && !g.has("sounds/boot_mud.wav"));
        let b = g.book();
        assert!(b.sound["boot_mud"].volume < 0.0 && b.pair["boot/mud"][0].sound == "boot_mud");
        assert!(b.surfaces.index("mud").is_some());
        // Noch einmal mit weniger Fassungen: Die alten verschwinden, eigene Regeln bleiben
        let f = g.0.join("sound/boot_mud.toml");
        let t = std::fs::read_to_string(&f).unwrap().replace("vary = ", "every = 0.1\nvary = ");
        std::fs::write(&f, t).unwrap();
        g.run("new boot_mud --like step_mud --versions 2 --seed 4").unwrap();
        assert!(g.has("sounds/boot_mud_2.wav") && !g.has("sounds/boot_mud_3.wav"));
        assert_eq!(g.book().sound["boot_mud"].every, 0.1);
        assert!(std::fs::read_to_string(&f).unwrap().contains("--seed 4 --versions 2"));
        // Der zweite Klang für denselben Boden schreibt das Paar nicht noch einmal
        g.run("new other --like step_mud").unwrap();
        assert_eq!(g.book().pair["boot/mud"].len(), 1);
    }
    #[test]
    fn a_set_covers_every_ground() {
        let g = Game::new("set");
        g.run("new step --like steps --versions 1").unwrap();
        let b = g.book();
        assert!(["stone", "sand", "cloth", "water"].iter().all(|s| b.pair.contains_key(&format!("boot/{s}"))));
        assert!(g.has("sounds/step_gravel.wav") && g.has("sound/step_carpet.toml"));
    }
    #[test]
    fn long_sounds_become_opus_and_music_brings_its_table() {
        let g = Game::new("music");
        g.run("new wind --like wind --secs 7").unwrap();
        assert!(g.has("sounds/wind.opus") && !g.has("sounds/wind.wav"));
        g.run("new wind --like wind --secs 7 --wav").unwrap();
        assert!(g.has("sounds/wind.wav") && !g.has("sounds/wind.opus"));
        g.run("new theme --like dark --secs 8").unwrap();
        let m = g.book().music.remove("theme").unwrap();
        assert_eq!(m.start, "calm");
        assert_eq!(m.part["calm"].bars, 4);
        let named: Vec<_> = m.part.values().flat_map(|p| &p.track).map(|t| t.sound.clone()).collect();
        assert!(named.len() > 6 && named.iter().all(|n| g.has(&format!("sounds/{n}.opus"))), "{named:?}");
        assert!(m.sting.contains_key("win") && m.sting.contains_key("lose"));
        // Ein anderer Stil räumt die alten Spuren weg
        g.run("new theme --like calm --secs 8").unwrap();
        assert!(!g.has("sounds/theme_calm_drone.opus") && g.has("sounds/theme_calm_keys.opus"));
    }
    #[test]
    fn foreign_files_and_wrong_values_are_refused() {
        let g = Game::new("wrong");
        std::fs::create_dir_all(g.0.join("sounds")).unwrap();
        std::fs::write(g.0.join("sounds/mine_2.wav"), b"recorded").unwrap();
        for bad in [
            "new mine --like click",
            "new click_1 --like click",
            "new a --like nothing",
            "new a --like click --hard 3",
            "new a --like click --versions 0",
            "new a --like calm --size 2",
            "new a --like calm --versions 2",
            "list zzz",
        ] {
            assert!(g.run(bad).is_err(), "{bad}");
        }
        assert_eq!(std::fs::read(g.0.join("sounds/mine_2.wav")).unwrap(), b"recorded");
        assert!(g.run("list steps").unwrap().as_object().unwrap().contains_key("steps"));
    }
    #[test]
    fn the_guide_names_every_sound() {
        let text = include_str!("../../../../../docs/en/making-sounds.md");
        let names = ALL.iter().map(|k| k.name).chain(SETS.iter().map(|s| s.0)).chain(song::ALL.iter().map(|s| s.name));
        let missing: Vec<_> = names.filter(|n| !text.contains(&format!("`{n}`"))).collect();
        assert!(missing.is_empty(), "docs/en/making-sounds.md does not name {missing:?}");
    }
}
