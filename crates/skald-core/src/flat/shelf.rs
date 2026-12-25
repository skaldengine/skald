//! Bilder für 2D, jedes nur einmal gelesen. Alle Szenen eines Spiels teilen sie sich.
use anyhow::{Context, Result, ensure};
use skald_render::Art;
use skald_scene::flat2d::{Atlas, ENDINGS, Paper, Sheet, tiles::TileSet};
use skald_ui::Folder;
use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::{Arc, Mutex, OnceLock},
    time::SystemTime,
};

/// Ein Bogen und, sobald ihn jemand zeichnet, seine Bilder für die Karte
pub struct Drawn {
    pub sheet: Sheet,
    art: OnceLock<Arc<Art>>,
    files: Files,
}
impl Drawn {
    pub fn art(&self) -> &Arc<Art> {
        self.art.get_or_init(|| art(&self.sheet.name, &self.sheet.atlas))
    }
    /// Sind nur Knochen oder Bewegungen anders, bleiben die Bilder, die schon auf der Karte liegen
    pub(super) fn keep_art(&self, old: &Self) {
        if let Some(art) = old.art.get()
            && same(&self.sheet.atlas, &old.sheet.atlas)
        {
            let _ = self.art.set(art.clone());
        }
    }
}
fn same(a: &Atlas, b: &Atlas) -> bool {
    (&a.color, &a.normal, &a.glow) == (&b.color, &b.normal, &b.glow)
}
/// Ein Satz Kacheln, sonst wie [`Drawn`]
pub struct Laid {
    pub set: Arc<TileSet>,
    art: OnceLock<Arc<Art>>,
    files: Files,
}
impl Laid {
    pub fn art(&self) -> &Arc<Art> {
        self.art.get_or_init(|| art(&self.set.name, &self.set.atlas))
    }
}
fn art(name: &str, a: &Atlas) -> Arc<Art> {
    let px = |p: &Option<Paper>| p.as_ref().map(|p| p.px.clone());
    let (n, g) = (px(&a.normal), px(&a.glow));
    Arc::new(Art::new(name, [a.color.w, a.color.h], &a.color.px, n.as_deref(), g.as_deref()))
}
/// Dateien mit ihrem Alter
type Files = Vec<(PathBuf, Option<SystemTime>)>;
fn is_fresh(all: &Files) -> bool {
    all.iter().all(|(p, t)| age(p) == *t)
}
pub struct Shelf {
    folder: Folder,
    all: Mutex<HashMap<String, Arc<Drawn>>>,
    sets: Mutex<HashMap<String, Arc<Laid>>>,
}
impl Shelf {
    pub fn new(folder: &Folder) -> Self {
        Self { folder: folder.clone(), all: Default::default(), sets: Default::default() }
    }
    pub fn has(&self, name: &str) -> bool {
        ENDINGS.iter().chain(&["toml"]).any(|x| self.folder.has(&format!("sprites/{name}.{x}")))
    }
    /// Gibt es den eigenen Shader, den ein Bild nennt?
    pub fn check_effect(&self, name: &str) -> Result<()> {
        let file = format!("shaders/{name}.slang");
        ensure!(
            name.is_empty() || self.folder.has(&file),
            "sprite.effect: {file} is missing in the folder of the game"
        );
        Ok(())
    }
    /// Datei aus dem Ordner des Spiels. Text kommt so, wie er im Editor steht
    pub(super) fn read(&self, n: &str) -> Result<Vec<u8>> {
        if n.ends_with(".toml") {
            return Ok(self.folder.text(n)?.as_bytes().to_vec());
        }
        let p = self.folder.packs.path(n)?;
        skald_files::read(p).with_context(|| format!("{n} is missing"))
    }
    pub fn get(&self, name: &str) -> Result<Arc<Drawn>> {
        if let Some(d) = self.all.lock().unwrap().get(name) {
            return Ok(d.clone());
        }
        let f = &self.folder;
        let sheet = Sheet::load(name, |n| f.has(n), |n| self.read(n))?;
        let files = self.aged(&sheet.files);
        let d = Arc::new(Drawn { sheet, art: OnceLock::new(), files });
        self.all.lock().unwrap().insert(name.into(), d.clone());
        Ok(d)
    }
    fn aged(&self, all: &[String]) -> Files {
        let place = |n: &String| self.folder.packs.path(n).unwrap_or_else(|_| self.folder.game.join(n));
        all.iter().map(place).map(|p| (p.clone(), age(&p))).collect()
    }
    /// Satz aus `tiles/<name>.toml`
    pub fn tiles(&self, name: &str) -> Result<Arc<Laid>> {
        if let Some(d) = self.sets.lock().unwrap().get(name) {
            return Ok(d.clone());
        }
        let d = self.wrap(Arc::new(TileSet::load(name, |n| self.read(n))?));
        self.sets.lock().unwrap().insert(name.into(), d.clone());
        Ok(d)
    }
    /// Satz, der nicht aus `tiles/` kommt
    pub fn wrap(&self, set: Arc<TileSet>) -> Arc<Laid> {
        let files = self.aged(&set.files);
        Arc::new(Laid { set, art: OnceLock::new(), files })
    }
    /// Vergessen, was aus diesen Dateien kommt, auch wenn sich nur ihr Text im Editor geändert hat
    pub fn forget(&self, files: &BTreeSet<String>) {
        let other = |n: &String, d: &Arc<Drawn>| {
            !files.contains(&format!("sprites/{n}.toml")) && !d.sheet.files.iter().any(|f| files.contains(f))
        };
        self.all.lock().unwrap().retain(|n, d| other(n, d));
    }
    /// Sätze aus diesen Dateien neu lesen, auch wenn sich nur ihr Text im Editor geändert hat. Lässt sich einer nicht
    /// lesen, bleibt er, wie er war. Dazu: Karten müssen neu gelegt werden
    pub fn retile(&self, files: &BTreeSet<String>) -> (bool, Result<()>) {
        let mut sets = self.sets.lock().unwrap();
        // Wer beim letzten Mal nicht zu lesen war, ist es jetzt vielleicht
        let name = |f: &String| f.strip_prefix("tiles/").and_then(|f| f.strip_suffix(".toml")).map(String::from);
        let (mut new, mut bad) = (files.iter().filter_map(name).any(|n| !sets.contains_key(&n)), Ok(()));
        for (n, old) in sets.iter_mut().filter(|(n, _)| files.contains(&format!("tiles/{n}.toml"))) {
            match TileSet::load(n, |f| self.read(f)) {
                Ok(s) => {
                    let d = self.wrap(Arc::new(s));
                    if let Some(art) = old.art.get()
                        && same(&d.set.atlas, &old.set.atlas)
                    {
                        let _ = d.art.set(art.clone());
                    }
                    (*old, new) = (d, true);
                }
                Err(e) => bad = bad.and(Err(e)),
            }
        }
        (new, bad)
    }
    /// Vergessen, was sich auf der Platte geändert hat. Zurück kommen die Namen
    pub fn refresh(&self) -> Vec<String> {
        let mut all = self.all.lock().unwrap();
        let mut sets = self.sets.lock().unwrap();
        let mut old: Vec<String> = all.iter().filter(|(_, d)| !is_fresh(&d.files)).map(|(n, _)| n.clone()).collect();
        old.extend(sets.iter().filter(|(_, d)| !is_fresh(&d.files)).map(|(n, _)| n.clone()));
        all.retain(|_, d| is_fresh(&d.files));
        sets.retain(|_, d| is_fresh(&d.files));
        old
    }
}
fn age(p: &PathBuf) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}
