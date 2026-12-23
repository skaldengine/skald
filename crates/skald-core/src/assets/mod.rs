//! Dateien finden, bei Bedarf aufbereiten und auf die Grafikkarte laden.
//! Quellen liegen im Spiel (`games/<spiel>/models`, `textures`, `sounds`) oder in `cache/art` (aus Skripten erzeugt),
//! Schrift und Rauschen in `assets`. Aufbereitetes landet in `cache/cooked`.
mod breakables;
mod build_info;
mod cooker;
mod game_info;
mod height;
mod needs;
mod speech;
mod unsaved;
mod upload;

pub use build_info::{BuildInfo, MaxSize, Split};
pub use cooker::{Cooker, Take, shard_name, voice_name};
pub use game_info::{GameInfo, Load};
pub use height::Height;
pub use needs::Needs;
pub use speech::Speech;
pub use unsaved::Unsaved;

use crate::{
    anim::motion::Libs,
    files,
    save::Saves,
    settings::{Desk, Settings},
    text::Kit,
    texts::Texts,
    ui::Font,
    world::Impacts,
};
use anyhow::{Context, Result, anyhow, ensure};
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
    /// Texte, die ein Editor geändert, aber noch nicht gespeichert hat. Sie gehen den Dateien vor
    pub unsaved: Unsaved,
    /// Einstellungen, mit denen eine neue Welt beginnt
    pub desk: Desk,
    /// Schriften, Stile und Bilder der Oberfläche
    pub kit: Arc<Kit>,
    /// Texte in der gewählten Sprache
    pub texts: Arc<Texts>,
    /// Spielstände, ohne Ordner nur im Speicher
    pub saves: Arc<Saves>,
    /// Grobe Dreiecke von Modellen, auf denen etwas wächst
    surfaces: Arc<Mutex<HashMap<String, (String, Surface)>>>,
    /// Bibliotheken aufgenommener Bewegungen
    pub libs: Libs,
    speech: speech::Cache,
}

/// `game.toml` lesen. Fehlt sie, nennt die Meldung die vorhandenen Spiele.
fn game_info(root: &Path, dir: &Path) -> Result<GameInfo> {
    let f = dir.join("game.toml");
    let t = files::read_to_string(&f).map_err(|e| {
        let have: Vec<_> = std::fs::read_dir(root.join("games"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        anyhow!("{e}. Available games: {have:?}")
    })?;
    toml::from_str(&t).with_context(|| f.display().to_string())
}

impl Assets {
    /// `root` enthält `games/`, `shaders/` und `cache/`.
    pub fn open(root: &Path, game: &str) -> Result<Self> {
        let dir = root.join("games").join(game);
        let info = game_info(root, &dir)?;
        let cook = Cooker::new(root, game, &dir);
        // Im fertigen Spiel gibt es keine Rohdateien, dort liegt alles aufbereitet
        let h = cook.raw_or_cooked(&info.height);
        let height = if files::exists(&h) { Some(Arc::new(Height::load(&h)?)) } else { None };
        let f = cook.raw_or_cooked("font.json");
        let font = Font::parse(&files::read_to_string(&f)?)?;
        let libs = Libs::new(&cook, &dir);
        let mut a = Self {
            root: root.into(),
            game: dir,
            cook,
            info,
            models: HashMap::new(),
            height,
            font: font.clone(),
            kit: Arc::new(Kit::bare(font)),
            texts: Default::default(),
            saves: Default::default(),
            unsaved: Default::default(),
            desk: Desk::default(),
            surfaces: Default::default(),
            libs,
            speech: Default::default(),
        };
        a.desk.settings = Settings::new(&a)?;
        a.refresh_words()?;
        Ok(a)
    }
    /// Texte neu lesen, Schriften und Bilder der Oberfläche nur, wenn sich daran etwas geändert hat
    pub fn refresh_words(&mut self) -> Result<()> {
        self.texts = Arc::new(Texts::load(self)?);
        let stamp = Kit::stamp(self);
        if self.kit.stamp != stamp {
            let mut kit = Kit::load(self)?;
            kit.stamp = stamp;
            self.kit = Arc::new(kit);
        }
        Ok(())
    }

    /// Leeres Spiel für Prüfungen
    #[cfg(test)]
    pub fn bare() -> Self {
        let root = std::env::temp_dir().join(format!("skald-bare-{}", std::process::id()));
        let game = root.join("games/bare");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("materials.toml"), "").unwrap();
        let cook = Cooker::new(&root, "bare", &game);
        let font = Font::parse(r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
        Self {
            libs: Libs::new(&cook, &game),
            cook,
            info: toml::from_str("title = 'bare'\nstart = 'bare'").unwrap(),
            models: HashMap::new(),
            height: None,
            kit: Arc::new(Kit::bare(font.clone())),
            font,
            texts: Default::default(),
            saves: Default::default(),
            unsaved: Default::default(),
            desk: Desk::default(),
            speech: Default::default(),
            surfaces: Default::default(),
            root,
            game,
        }
    }
    /// Eigene Höhenkarte einer Szene
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        let p = self.cook.raw_or_cooked(n);
        ensure!(files::exists(&p), "the height map {n} is missing in {}", self.game.display());
        Ok(Arc::new(Height::load(&p)?))
    }

    /// Text aus dem Spielordner, Fehler nennen die Datei.
    pub fn text(&self, rel: &str) -> Result<String> {
        match self.unsaved.text(rel) {
            Some(t) => Ok(t.to_string()),
            None => Ok(files::read_to_string(self.game.join(rel))?),
        }
    }
    /// Gibt es diese Datei im Spielordner?
    pub fn has(&self, rel: &str) -> bool {
        self.unsaved.text(rel).is_some() || files::exists(self.game.join(rel))
    }
    pub fn toml<T: serde::de::DeserializeOwned>(&self, rel: &str) -> Result<T> {
        toml::from_str(&self.text(rel)?).with_context(|| format!("error in {}", self.game.join(rel).display()))
    }

    /// Namen aller Dateien mit dieser Endung in einem Ordner des Spiels.
    pub fn list(&self, dir: &str, ext: &str) -> Vec<String> {
        let v = files::list(self.game.join(dir)).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
            .collect();
        self.unsaved.list(dir, ext, v)
    }
    /// Dateien mit dieser Endung in einem Ordner des Spiels und allen darunter, mit ganzem Pfad ab dem Spielordner.
    /// Nach diesem Pfad sortiert, auf jedem System gleich, lose und aus Paketen.
    pub fn below(&self, dir: &str, ext: &str) -> Vec<String> {
        let v = files::walk(self.game.join(dir)).into_iter();
        let v = v
            .filter(|p| p.extension().is_some_and(|x| x == ext))
            .filter_map(|p| Some(p.strip_prefix(&self.game).ok()?.to_str()?.replace('\\', "/")))
            .collect();
        self.unsaved.below(dir, ext, v)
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
    pub fn sounds(&self) -> [PathBuf; 5] {
        let [game, art, cooked] = [&self.game, &self.cook.art, &self.cook.cooked].map(|d| d.join("sounds"));
        [game, art, cooked, self.game.join("speech"), self.cook.cooked.join("speech")]
    }

    /// Klang und Staub beim Aufprall, `impacts.toml` ist freiwillig
    pub fn impacts(&self) -> Result<Impacts> {
        if !files::exists(self.game.join("impacts.toml")) {
            return Ok(Impacts::default());
        }
        let i: Impacts = self.toml("impacts.toml")?;
        i.check().context("impacts.toml")?;
        Ok(i)
    }

    /// Aus `materials.toml` und allen Dateien in `materials/`
    pub fn materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        let mut all: BTreeMap<String, MaterialDesc> = self.toml("materials.toml")?;
        for f in self.list("materials", "toml") {
            let f = format!("materials/{f}.toml");
            for (n, m) in self.toml::<BTreeMap<String, MaterialDesc>>(&f)? {
                ensure!(all.insert(n.clone(), m).is_none(), "{f}: the material '{n}' already exists in another file");
            }
        }
        Ok(all.into_iter().collect())
    }
}
