//! Quelldateien finden und aufbereiten. Merkt sich über Kennungen, was im Cache noch aktuell ist.
mod alone;
mod girth;
mod lamp;
mod mesh;
mod outlook;
mod shards;
mod speech;
mod texture;
mod track;
mod weave;

pub(super) use outlook::outlook_name;
pub use outlook::{OutlookInfo, is_outlook};
pub(super) use shards::whole;
pub use shards::{ShardNames, shard_name};
pub(super) use weave::fabrics;

pub use speech::{Take, voice_name};

use crate::files;
use crate::files::Workspace;
use anyhow::Result;
use skald_asset::make;
use skald_packages::Packages;
use skald_ui::{Folder, Unsaved};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::UNIX_EPOCH,
};

/// Macht aus Rohdateien fertige Engine-Dateien. Merkt sich, was schon aktuell ist.
#[derive(Clone)]
pub struct Cooker {
    /// Ordner des Spiels, seine Dateien gehen vor
    pub game: PathBuf,
    pub art: PathBuf,
    /// Was jedes Spiel braucht: Schrift, blaues Rauschen
    pub basic: PathBuf,
    /// Selbst erzeugte Grundtexturen, falls es keine besseren gibt
    pub made: PathBuf,
    pub cooked: PathBuf,
    /// Aufbereitetes aus dem Ordner des Spiels. Getrennt, weil zwei Spiele gleiche Namen benutzen dürfen
    own: PathBuf,
    /// Was auch ein fertiges Spiel noch rechnen kann, Länder und Wegenetze. Es schreibt nichts neben sein Programm,
    /// sondern zum Benutzer
    kept: PathBuf,
    marked: Arc<Mutex<mesh::Marked>>,
    /// Textursätze, von denen es erst die kleinen Stufen gibt, siehe [`Self::set_soon`]
    begun: Arc<Mutex<BTreeMap<String, Arc<texture::Turn>>>>,
    packs: Packages,
    /// Texte aus dem Editor, die noch nicht gespeichert sind
    unsaved: Unsaved,
}

/// Kennung einer Quelldatei: ändert sich, sobald die Datei neu geschrieben wird.
pub(crate) fn stamp(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    Some(format!("{}-{}", m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_micros()))
}

impl Cooker {
    /// `folder` ist der Ordner des Spiels.
    pub(super) fn new(root: &Workspace, game: &str, folder: &Folder) -> Self {
        let cooked = root.join("cache/cooked");
        // Auch ein Spiel neben `games/` bekommt seinen Platz darin
        let own = cooked.join(game.trim_start_matches("../"));
        let id = folder.info.clone().own(game);
        let user = || files::personal::user_dir(&id).unwrap_or_else(|| std::env::temp_dir().join(&id));
        Self {
            game: folder.game.clone(),
            art: root.join("cache/art"),
            basic: root.engine("assets"),
            made: root.join("cache/basis"),
            kept: if files::finished() { user().join("cache") } else { own.clone() },
            own,
            cooked,
            marked: Default::default(),
            begun: Default::default(),
            packs: folder.packs.clone(),
            unsaved: folder.unsaved.clone(),
        }
    }
    pub(super) fn repack(&mut self, packs: Packages) {
        self.packs = packs;
    }
    /// Eine Datei, die im fertigen Spiel nur noch bei den aufbereiteten liegt.
    pub(crate) fn raw_or_cooked(&self, n: &str) -> PathBuf {
        Some(self.source(n)).filter(|p| files::exists(p)).unwrap_or_else(|| files::place(&self.cooked, n))
    }
    fn fresh(&self, out: &Path, key: &str) -> bool {
        out.exists() && std::fs::read_to_string(out.with_extension("key")).is_ok_and(|k| k == key)
    }
    fn done(&self, out: &Path, key: &str) -> Result<()> {
        self.replace(&out.with_extension("key"), key.as_bytes())
    }
    /// Erst daneben schreiben: der Cache kann über Hardlinks mit einem anderen Ordner geteilt sein
    fn replace(&self, out: &Path, b: &[u8]) -> Result<()> {
        let tmp = files::beside(out);
        std::fs::create_dir_all(out.parent().unwrap())?;
        std::fs::write(&tmp, b)?;
        Ok(std::fs::rename(tmp, out)?)
    }

    /// Eine Quelldatei: erst im Spiel, dann in seinen Paketen, dann in `cache/art`, dann in `assets`.
    /// Ohne Treffer der Ort in `cache/art`.
    pub fn source(&self, rel: &str) -> PathBuf {
        let rest = [&self.art, &self.basic, &self.made].map(|d| files::place(d, rel));
        let found = self.packs.raw(rel).or_else(|| rest.into_iter().find(|p| files::exists(p)));
        found.unwrap_or_else(|| files::place(&self.art, rel))
    }
    /// Wohin Aufbereitetes aus dieser Quelle gehört
    fn target(&self, src: &Path) -> PathBuf {
        if let Some(p) = self.packs.list.iter().find(|p| src.starts_with(&p.dir)) {
            // Je Fassung: Zwei Spiele dürfen verschiedene Fassungen desselben Pakets haben
            return self.cooked.join(format!("package_{}_{}", p.info.name, p.info.version));
        }
        if src.starts_with(&self.game) { self.own.clone() } else { self.cooked.clone() }
    }
    pub fn mesh_files(&self, name: &str) -> (PathBuf, PathBuf) {
        if is_outlook(name) {
            return (self.outlook_file(name, "skraw"), self.outlook_file(name, "skm"));
        }
        // Ein Bruchstück liegt dort, wo sein ganzes Modell liegt
        let raw = self.source(&format!("models/{}.skraw", shards::whole(name).unwrap_or(name)));
        let raw = if raw.is_file() { raw } else { self.track_file(name).unwrap_or(raw) };
        let out = files::place(&self.target(&raw), &format!("{name}.skm"));
        (raw, out)
    }
    /// Ordner der Rohbilder und die drei aufbereiteten Dateien
    pub fn set_files(&self, name: &str) -> (PathBuf, [PathBuf; 3]) {
        if is_outlook(name) {
            let out = ["0.skt", "1.skt", "2.skt"].map(|k| self.outlook_file(name, k));
            return (out[0].parent().unwrap().into(), out);
        }
        let base = self.source(&format!("textures/{name}_base.png"));
        let out = self.target(&base);
        (base.parent().unwrap().into(), [0, 1, 2].map(|i| files::place(&out, &format!("{name}.{i}.skt"))))
    }
    /// Wo das Netz der Wege einer Szene liegt: was dieser Rechner gebaut hat, was das fertige Spiel mitbringt
    pub fn nav_files(&self, scene: &str) -> [PathBuf; 2] {
        [&self.kept, &self.cooked].map(|d| files::place(d, &format!("nav_{scene}.nav")))
    }
    /// Wo fertig gerechnete Länder liegen, ebenso
    pub fn land_dirs(&self) -> [PathBuf; 2] {
        [self.kept.clone(), self.cooked.clone()]
    }
    pub fn has_mesh(&self, name: &str) -> bool {
        let (a, b) = self.mesh_files(name);
        files::exists(a) || files::exists(b)
    }
    pub fn has_set(&self, name: &str) -> bool {
        let (a, b) = self.set_files(name);
        let raw = files::place(&a, &format!("{name}_base.png"));
        files::exists(raw) || files::exists(&b[0]) || make::BASIC.contains(&name)
    }
}
