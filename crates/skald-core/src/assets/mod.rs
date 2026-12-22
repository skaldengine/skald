//! Dateien finden, bei Bedarf aufbereiten und auf die Grafikkarte laden.
//! Quellen liegen im Spiel (`games/<spiel>/models`, `textures`, `sounds`) oder in `cache/art` (aus Skripten erzeugt),
//! Schrift und Rauschen in `assets`. Aufbereitetes landet in `cache/cooked`.
mod cooker;
mod game_info;
mod height;
mod needs;
mod upload;

pub use cooker::Cooker;
pub use game_info::{GameInfo, Load};
pub use height::Height;
pub use needs::Needs;

use crate::ui::Font;
use anyhow::{Context, Result, bail, ensure};
use cooker::stamp;
use glam::Vec3;
use skald_asset::{Mesh, MeshInfo, Texture};
use skald_render::MaterialDesc;
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Dreiecke der Oberfläche eines Modells
type Surface = Arc<Vec<[Vec3; 3]>>;

#[derive(Clone)]
pub struct Assets {
    pub root: PathBuf,
    pub game: PathBuf,
    /// Aufbereiter für Modelle und Texturen, auch auf anderen Threads benutzbar
    pub cook: Cooker,
    pub info: GameInfo,
    pub models: HashMap<String, Arc<MeshInfo>>,
    pub height: Option<Arc<Height>>,
    pub font: Font,
    /// Grobe Dreiecke von Modellen, auf denen etwas wächst
    surfaces: Arc<Mutex<HashMap<String, (String, Surface)>>>,
}

/// `game.toml` lesen. Fehlt sie, nennt die Meldung die vorhandenen Spiele.
fn game_info(root: &Path, dir: &Path) -> Result<GameInfo> {
    let f = dir.join("game.toml");
    let t = std::fs::read_to_string(&f).with_context(|| {
        let have: Vec<_> = std::fs::read_dir(root.join("games"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        format!("{} is missing. Available games: {have:?}", f.display())
    })?;
    toml::from_str(&t).with_context(|| f.display().to_string())
}

impl Assets {
    /// `root` enthält `games/`, `shaders/` und `cache/`.
    pub fn open(root: &Path, game: &str) -> Result<Self> {
        let dir = root.join("games").join(game);
        let info = game_info(root, &dir)?;
        let cook = Cooker::new(root, game, &dir);
        std::fs::create_dir_all(&cook.cooked)?;
        // Im fertigen Spiel gibt es keine Rohdateien, dort liegt alles aufbereitet
        let h = cook.raw_or_cooked(&info.height, Path::exists);
        let height = if h.is_file() { Some(Arc::new(Height::load(&h)?)) } else { None };
        let f = cook.raw_or_cooked("font.json", Path::exists);
        let font = Font::parse(&std::fs::read_to_string(&f).with_context(|| format!("{} is missing", f.display()))?)?;
        Ok(Self {
            root: root.into(),
            game: dir,
            cook,
            info,
            models: HashMap::new(),
            height,
            font,
            surfaces: Default::default(),
        })
    }

    /// Eigene Höhenkarte einer Szene
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        let p = self.cook.raw_or_cooked(n, Path::is_file);
        ensure!(p.is_file(), "the height map {n} is missing in {}", self.game.display());
        Ok(Arc::new(Height::load(&p)?))
    }

    /// Text aus dem Spielordner, Fehler nennen die Datei.
    pub fn text(&self, rel: &str) -> Result<String> {
        let p = self.game.join(rel);
        match std::fs::read_to_string(&p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!("{} is missing", p.display()),
            t => t.with_context(|| format!("cannot read {}", p.display())),
        }
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", self.game.join(rel).display()))
    }

    /// Namen aller Dateien mit dieser Endung in einem Ordner des Spiels.
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let mut v: Vec<_> = std::fs::read_dir(self.game.join(dir))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
            .collect();
        v.sort();
        v
    }
    pub fn characters(&self) -> Result<Vec<String>> {
        Ok(self.list("characters", "toml"))
    }

    pub fn mesh(&self, name: &str) -> Result<Mesh> {
        self.cook.mesh(name)
    }
    /// Oberfläche eines Modells als Dreiecke, für Bewuchs
    pub fn surface(&self, name: &str) -> Result<Surface> {
        let key = stamp(&self.cook.mesh_files(name).0).unwrap_or_default();
        if let Some((k, t)) = self.surfaces.lock().unwrap().get(name)
            && *k == key
        {
            return Ok(t.clone());
        }
        let m = self.mesh(name)?;
        let t: Surface = Arc::new(
            m.rt_indices
                .chunks_exact(3)
                .map(|t| [0, 1, 2].map(|i| Vec3::from(m.vertices[t[i] as usize].pos)))
                .collect(),
        );
        self.surfaces.lock().unwrap().insert(name.into(), (key, t.clone()));
        Ok(t)
    }
    pub fn set(&self, name: &str) -> Result<[Texture; 3]> {
        self.cook.set(name)
    }
    /// Klänge: roh oder aus dem fertigen Spiel
    pub fn sounds(&self) -> [PathBuf; 3] {
        [&self.game, &self.cook.art, &self.cook.cooked].map(|d| d.join("sounds"))
    }

    pub fn materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        Ok(self.toml::<BTreeMap<String, MaterialDesc>>("materials.toml")?.into_iter().collect())
    }
}
