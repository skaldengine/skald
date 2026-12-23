//! Dateien finden, bei Bedarf aufbereiten und auf die Grafikkarte laden.
//! Quellen liegen im Spiel (`models`, `textures`, `sounds`) oder im gemeinsamen Vorrat des Arbeitsordners (`cache/art`),
//! Schrift und Rauschen in `assets` der Engine. Aufbereitetes landet in `cache/cooked`.
mod breakables;
mod cooker;
mod needs;
mod speech;
mod upload;

pub use cooker::{Cooker, Take, shard_name, voice_name};
pub use needs::Needs;
pub use skald_scene::Height;
pub use skald_ui::{BuildInfo, Folder, GameInfo, Load, MaxSize, Split, Unsaved};
pub use speech::Speech;

use crate::files::Workspace;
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
use anyhow::{Context, Result, ensure};
use cooker::stamp;
use glam::Vec3;
use skald_asset::{Mesh, MeshInfo, Texture};
use skald_render::MaterialDesc;
use std::{
    collections::{BTreeMap, HashMap},
    ops::{Deref, DerefMut},
    path::PathBuf,
    sync::{Arc, Mutex},
};

/// Dreiecke der Oberfläche eines Modells
type Surface = Arc<Vec<[Vec3; 3]>>;

#[derive(Clone)]
pub struct Assets {
    /// `game.toml` und Texte. Seine Felder und Funktionen gibt es auch direkt an `Assets`
    pub folder: Folder,
    /// Aufbereiter für Modelle und Texturen, auch auf anderen Threads benutzbar
    pub cook: Cooker,
    pub models: HashMap<String, Arc<MeshInfo>>,
    pub height: Option<Arc<Height>>,
    pub font: Font,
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

impl Deref for Assets {
    type Target = Folder;
    #[inline]
    fn deref(&self) -> &Folder {
        &self.folder
    }
}
impl DerefMut for Assets {
    fn deref_mut(&mut self) -> &mut Folder {
        &mut self.folder
    }
}
impl Assets {
    pub fn open(root: &Workspace, game: &str) -> Result<Self> {
        let folder = Folder::open(root, game)?;
        let cook = Cooker::new(root, game, &folder.game, folder.packs.clone());
        // Im fertigen Spiel gibt es keine Rohdateien, dort liegt alles aufbereitet
        let h = cook.raw_or_cooked(&folder.info.height);
        let height = if folder.info.height == "none" {
            Some(Arc::new(Height::none()))
        } else if files::exists(&h) {
            Some(Arc::new(Height::load(&h)?))
        } else {
            None
        };
        let f = cook.raw_or_cooked("font.json");
        let font = Font::parse(&files::read_to_string(&f)?)?;
        let libs = Libs::new(&cook, &folder.game);
        let mut a = Self {
            folder,
            cook,
            models: HashMap::new(),
            height,
            font: font.clone(),
            kit: Arc::new(Kit::bare(font)),
            texts: Default::default(),
            saves: Default::default(),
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
            let mut kit = Kit::load(self, self.font.clone())?;
            kit.stamp = stamp;
            self.kit = Arc::new(kit);
        }
        Ok(())
    }

    /// Leeres Spiel für Prüfungen
    #[cfg(test)]
    pub fn bare() -> Self {
        let root = Workspace::flat(std::env::temp_dir().join(format!("skald-bare-{}", std::process::id())));
        let game = root.game("bare");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("materials.toml"), "").unwrap();
        let folder = Folder::with(&root, &game, toml::from_str("title = 'bare'\nstart = 'bare'").unwrap());
        let cook = Cooker::new(&root, "bare", &game, folder.packs.clone());
        let font = Font::parse(r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
        Self {
            libs: Libs::new(&cook, &game),
            cook,
            folder,
            models: HashMap::new(),
            height: None,
            kit: Arc::new(Kit::bare(font.clone())),
            font,
            texts: Default::default(),
            saves: Default::default(),
            desk: Desk::default(),
            speech: Default::default(),
            surfaces: Default::default(),
        }
    }
    /// Eigene Höhenkarte einer Szene
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        if n == "none" {
            return Ok(Arc::new(Height::none()));
        }
        let p = self.cook.raw_or_cooked(n);
        ensure!(files::exists(&p), "the height map {n} is missing in {}", self.game.display());
        Ok(Arc::new(Height::load(&p)?))
    }

    /// `game.toml` neu lesen, samt den Paketen, die sie nennt
    pub fn reread(&mut self) -> Result<()> {
        self.folder.reread()?;
        self.cook.repack(self.folder.packs.clone());
        Ok(())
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
    pub fn sounds(&self) -> Vec<PathBuf> {
        let [game, art, cooked] = [&self.game, &self.cook.art, &self.cook.cooked].map(|d| d.join("sounds"));
        let packs = self.packs.dirs().map(|d| d.join("sounds"));
        let speech = [self.game.join("speech"), self.cook.cooked.join("speech")];
        std::iter::once(game).chain(packs).chain([art, cooked]).chain(speech).collect()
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
        let mut all: BTreeMap<String, MaterialDesc> = Default::default();
        // Zuerst die Pakete, dann überschreibt das Spiel, was es selbst haben will
        for p in self.packs.list.iter() {
            let f = p.dir.join("materials.toml");
            if !files::exists(&f) {
                continue;
            }
            let own: BTreeMap<String, MaterialDesc> =
                toml::from_str(&files::read_to_string(&f)?).with_context(|| format!("error in {}", f.display()))?;
            for (n, m) in own {
                let twice = all.insert(n.clone(), m).is_some();
                ensure!(!twice, "{}: the material '{n}' already exists in another package", f.display());
            }
        }
        all.extend(self.toml::<BTreeMap<String, MaterialDesc>>("materials.toml")?);
        for f in self.list("materials", "toml") {
            let f = format!("materials/{f}.toml");
            for (n, m) in self.toml::<BTreeMap<String, MaterialDesc>>(&f)? {
                ensure!(all.insert(n.clone(), m).is_none(), "{f}: the material '{n}' already exists in another file");
            }
        }
        Ok(all.into_iter().collect())
    }
}
