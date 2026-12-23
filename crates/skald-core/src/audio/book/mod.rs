//! `sound.toml`: das Mischpult eines Spiels, seine Klänge und Oberflächen. Ohne die Datei gelten die Vorgaben hier.
//! Alle Lautstärken stehen in Dezibel, 0 = wie aufgenommen.
mod bus;
mod music;
mod sound;
mod surface;

pub use bus::{BusToml, Desk, DuckToml, SnapBus, Snapshot};
pub use music::{Music, PartToml, Sting, Track};
pub use sound::{Follow, Pair, SoundRule, Target};
pub use surface::{Surface, Surfaces};

use crate::{assets::Assets, files};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_sound::mixer::Speakers;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Master {
    /// Ziel der Lautheit in LUFS, zu dem der Mischer langsam hinregelt. Ohne Angabe bleibt alles, wie es ist
    pub loudness: Option<f32>,
    /// Höchste Spitze in dB
    pub peak: f32,
    /// So viele Klänge werden zugleich gerechnet, die übrigen laufen stumm mit
    pub voices: usize,
    /// So viele davon mit Kopfhörerfilter und Hindernissen in jedem Bild
    pub fine: usize,
    /// stereo, headphones, 5.1, 7.1. Ohne Angabe passend zum Gerät
    pub output: Option<Speakers>,
    /// Kilobit je Sekunde und Kanal im fertigen Spiel
    pub quality: u32,
}
impl Default for Master {
    fn default() -> Self {
        Self { loudness: None, peak: -1.0, voices: 56, fine: 24, output: None, quality: 64 }
    }
}
/// Die Datei, wie sie dasteht
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct File {
    master: Option<Master>,
    bus: BTreeMap<String, BusToml>,
    snapshot: BTreeMap<String, Snapshot>,
    surface: BTreeMap<String, Surface>,
    sound: BTreeMap<String, SoundRule>,
    pair: BTreeMap<String, Vec<Pair>>,
}
impl File {
    fn join(&mut self, o: Self) -> Result<()> {
        fn all<T>(what: &str, a: &mut BTreeMap<String, T>, b: BTreeMap<String, T>) -> Result<()> {
            for (k, v) in b {
                if a.insert(k.clone(), v).is_some() {
                    bail!("[{what}.{k}] is already defined in another file");
                }
            }
            Ok(())
        }
        if o.master.is_some() && self.master.is_some() {
            bail!("[master] is already defined in another file");
        }
        self.master = self.master.take().or(o.master);
        all("bus", &mut self.bus, o.bus)?;
        all("snapshot", &mut self.snapshot, o.snapshot)?;
        for (k, v) in o.surface {
            let s = self.surface.entry(k.clone()).or_default();
            ensure!(s.join(v), "[surface.{k}] has the same value in two files. Only `names` may come from several");
        }
        all("sound", &mut self.sound, o.sound)?;
        all("pair", &mut self.pair, o.pair)
    }
}
/// Die TOML-Dateien eines Ordners
fn tomls(dir: PathBuf) -> Vec<PathBuf> {
    let mut v = files::list(dir);
    v.retain(|p| p.extension().is_some_and(|x| x == "toml"));
    v
}
/// Fertig zum Benutzen
#[derive(Clone, Debug)]
pub struct Book {
    pub master: Master,
    pub desk: Desk,
    pub surfaces: Arc<Surfaces>,
    pub sound: BTreeMap<String, SoundRule>,
    pub pair: BTreeMap<String, Vec<Pair>>,
    pub music: BTreeMap<String, Music>,
    /// Fingerabdruck der Dateien, daran ist eine Änderung zu erkennen
    pub print: u64,
}
impl Default for Book {
    fn default() -> Self {
        Self::build(File::default(), BTreeMap::new()).expect("the built-in mixing desk is valid")
    }
}
impl Book {
    /// Auch, was im Editor noch nicht gespeichert ist
    pub fn load(a: &Assets) -> Result<Self> {
        let all = |dir: &str| a.list(dir, "toml").into_iter().map(|n| a.game.join(format!("{dir}/{n}.toml"))).collect();
        let text = |p: &Path| a.text(&p.strip_prefix(&a.game)?.to_string_lossy().replace('\\', "/"));
        Self::from(&a.game, a.has("sound.toml"), all("sound"), all("music"), text)
    }
    /// `dir`: Ordner des Spiels
    pub fn read(dir: &Path) -> Result<Self> {
        let one = files::exists(dir.join("sound.toml"));
        Self::from(dir, one, tomls(dir.join("sound")), tomls(dir.join("music")), |p| Ok(files::read_to_string(p)?))
    }
    fn from(
        dir: &Path,
        one: bool,
        mut own: Vec<PathBuf>,
        mut pieces: Vec<PathBuf>,
        text: impl Fn(&Path) -> Result<String>,
    ) -> Result<Self> {
        // Gleiche Reihenfolge, gleicher Fingerabdruck
        own.sort();
        pieces.sort();
        let mut print = DefaultHasher::new();
        // `sound.toml` und alles in `sound/` zählen zusammen
        let mut f = File::default();
        for p in one.then(|| dir.join("sound.toml")).into_iter().chain(own) {
            f.join(parse(&p, &text(&p)?, &mut print)?).with_context(|| format!("error in {}", p.display()))?;
        }
        let mut music = BTreeMap::new();
        for p in pieces {
            let n = p.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            let m: Music = parse(&p, &text(&p)?, &mut print)?;
            m.check().with_context(|| format!("error in {}", p.display()))?;
            music.insert(n, m);
        }
        let b = Self::build(f, music).with_context(|| format!("error in {}", dir.join("sound.toml").display()))?;
        Ok(Self { print: print.finish(), ..b })
    }
    fn build(f: File, music: BTreeMap<String, Music>) -> Result<Self> {
        let desk = Desk::build(f.bus, f.snapshot)?;
        let surfaces = Surfaces::build(f.surface);
        for (n, s) in &f.sound {
            s.check().with_context(|| format!("[sound.{n}]"))?;
            if let Some(b) = &s.bus {
                desk.bus(b).with_context(|| format!("[sound.{n}]"))?;
            }
        }
        for n in f.pair.keys() {
            let Some((a, b)) = n.split_once('/') else { bail!("[[pair.{n}]] must be named \"what/surface\"") };
            if b != "*" && surfaces.index(b).is_none() && surfaces.index(a).is_none() {
                bail!("[[pair.\"{n}\"]]: neither '{a}' nor '{b}' is a surface. Available: {}", surfaces.names());
            }
        }
        let surfaces = Arc::new(surfaces);
        Ok(Self { master: f.master.unwrap_or_default(), desk, surfaces, sound: f.sound, pair: f.pair, music, print: 0 })
    }
    /// Alle Klänge, die hier genannt sind, und wo
    pub fn named(&self) -> Vec<(String, String)> {
        let mut v = vec![];
        for (n, s) in &self.sound {
            v.extend(s.files.iter().map(|f| (f.clone(), format!("sound.toml, [sound.{n}]"))));
        }
        for (n, p) in &self.pair {
            v.extend(p.iter().map(|p| (p.sound.clone(), format!("sound.toml, [[pair.\"{n}\"]]"))));
        }
        for (n, m) in &self.music {
            v.extend(m.sounds().map(|s| (s.to_string(), format!("music/{n}.toml"))));
        }
        v
    }
    /// Was beim Auftreffen von `a` auf `b` klingt
    pub fn meet(&self, a: &str, b: &str) -> Option<&[Pair]> {
        let k = [format!("{a}/{b}"), format!("{b}/{a}"), format!("{a}/*"), format!("*/{b}"), "*/*".into()];
        k.iter().find_map(|k| self.pair.get(k)).map(|v| v.as_slice())
    }
}
fn parse<T: serde::de::DeserializeOwned>(p: &Path, t: &str, print: &mut DefaultHasher) -> Result<T> {
    t.hash(print);
    toml::from_str(t).with_context(|| format!("error in {}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn book(t: &str) -> Result<Book> {
        Book::build(toml::from_str(t)?, BTreeMap::new())
    }
    #[test]
    fn a_full_file_is_understood() {
        let b = book(
            r#"
            [master]
            loudness = -20
            output = "5.1"
            [bus.steps]
            parent = "effects"
            volume = -3
            eq = [{ kind = "highpass", hz = 60 }]
            [bus.music]
            duck = [{ by = "voice", amount = -9 }]
            [snapshot.battle]
            bus.ambience = { volume = -8, cutoff = 3000 }
            [surface.stone]
            names = ["klamm_*"]
            absorb = [0.05, 0.08, 0.12]
            [sound.step]
            bus = "steps"
            files = ["a", "b"]
            vary = 2
            by = [{ value = "wind", to = "volume", range = [-20, 0] }]
            [[pair."boot/stone"]]
            sound = "step"
            "#,
        )
        .unwrap();
        assert_eq!(b.surfaces.find(["klamm_wand"]), b.surfaces.index("stone"));
        let at = |n: &str| b.desk.bus(n).unwrap();
        assert!(at("steps") > at("effects"));
        assert_eq!(b.desk.buses[at("music")].duck[0].by, at("voice"));
        assert_eq!(b.meet("boot", "stone").unwrap()[0].sound, "step");
        assert!(b.meet("boot", "wood").is_none());
    }
    #[test]
    fn mistakes_are_named() {
        let e = |t: &str| format!("{:#}", book(t).unwrap_err());
        assert!(e("[bus.a]\nparent='b'\n[bus.b]\nparent='a'").contains("circle"));
        assert!(e("[bus.a]\nparent='nope'").contains("nope"));
        assert!(e("[sound.x]\nbus='nope'").contains("nope"));
        assert!(e("[bus.a]\nvolumen=1").contains("volumen"));
        assert!(e("[[pair.\"a/b\"]]\nsound='x'").contains("surface"));
    }
    #[test]
    fn several_files_count_as_one() {
        let f = |t: &str| toml::from_str::<File>(t).unwrap();
        let mut a = f("[bus.a]\n[sound.x]\nvolume=-3");
        a.join(f("[master]\npeak=-2\n[sound.y]\nbus='a'")).unwrap();
        assert!(a.join(f("[sound.x]")).unwrap_err().to_string().contains("sound.x"));
        let b = Book::build(a, BTreeMap::new()).unwrap();
        assert_eq!((b.master.peak, b.sound.len()), (-2.0, 2));
    }
}
