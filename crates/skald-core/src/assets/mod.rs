//! Dateien finden, bei Bedarf aufbereiten und auf die Grafikkarte laden.
//! Quellen liegen im Spiel (`models`, `textures`, `sounds`) oder im gemeinsamen Vorrat des Arbeitsordners (`cache/art`),
//! Schrift und Rauschen in `assets` der Engine. Aufbereitetes landet in `cache/cooked`.
mod breakables;
mod cooker;
mod faces;
mod grasp;
mod held;
mod needs;
mod outlook;
mod parts;
mod rare;
mod shipped;
mod speech;
mod tables;
mod upload;
mod volumes;

pub use cooker::{Cooker, OutlookInfo, ShardNames, Take, is_outlook, shard_name, voice_name};
pub use faces::Surface;
pub use grasp::Grasps;
pub use needs::Needs;
pub use outlook::Far;
pub use skald_scene::Height;
pub use skald_ui::{BuildInfo, Edge, Folder, GameInfo, Load, MaxSize, Split, Unsaved};
pub use speech::Speech;
pub use upload::Skies;

use crate::files::Workspace;
use crate::{
    anim::motion::Libs,
    files,
    flat::Shelf,
    land::Lands,
    save::Saves,
    settings::{Desk, Settings},
    text::Kit,
    texts::Texts,
    ui::Font,
    world::Impacts,
};
use anyhow::{Context, Result, ensure};
pub(crate) use cooker::stamp;
use skald_asset::{MeshInfo, Model, Texture};
use skald_render::MaterialDesc;
use std::{
    collections::{BTreeMap, HashMap},
    ops::{Deref, DerefMut},
    path::PathBuf,
    sync::Arc,
};

#[derive(Clone)]
pub struct Assets {
    /// `game.toml` und Texte. Seine Felder und Funktionen gibt es auch direkt an `Assets`
    pub folder: Folder,
    /// Aufbereiter für Modelle und Texturen, auch auf anderen Threads benutzbar
    pub cook: Cooker,
    pub models: HashMap<String, Arc<MeshInfo>>,
    /// Zu Modellen, von deren Bruchstücken `models` weiß: woraus diese entstanden, siehe [`Self::recut`]
    pieces: BTreeMap<String, String>,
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
    /// Grobe Dreiecke der Modelle, auf denen etwas wächst oder an denen man anstößt
    faces: faces::Faces,
    /// Bibliotheken aufgenommener Bewegungen
    pub libs: Libs,
    speech: speech::Cache,
    /// Bilder für 2D-Szenen
    pub shelf: Arc<Shelf>,
    /// Länder, die schon gerechnet sind
    pub(crate) lands: Lands,
    /// Bekommen Zonen ihre Fernsicht?
    pub far: Far,
    outlook: outlook::Outlooks,
    components: Vec<(Option<String>, PathBuf)>,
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
        let cook = Cooker::new(root, game, &folder);
        // Im fertigen Spiel gibt es keine Rohdateien, dort liegt alles aufbereitet
        folder.packs.allows(&folder.info.height).context("game.toml, height")?;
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
            shelf: Arc::new(Shelf::new(&folder)),
            folder,
            cook,
            models: HashMap::new(),
            pieces: Default::default(),
            height,
            font: font.clone(),
            kit: Arc::new(Kit::bare(font)),
            texts: Default::default(),
            saves: Default::default(),
            desk: Desk::default(),
            faces: Default::default(),
            libs,
            speech: Default::default(),
            lands: Default::default(),
            far: Far::Never,
            outlook: Default::default(),
            components: vec![],
        };
        a.desk.settings = Settings::new(&a)?;
        a.refresh_words()?;
        Ok(a)
    }
    /// Name des Spiels, zugleich der seines Ordners
    pub fn name(&self) -> &str {
        self.game.file_name().and_then(|n| n.to_str()).unwrap_or("game")
    }
    /// Texte neu lesen, Schriften und Bilder der Oberfläche nur, wenn sich daran etwas geändert hat
    pub fn refresh_words(&mut self) -> Result<()> {
        self.learn_components();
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
        let cook = Cooker::new(&root, "bare", &folder);
        let font = Font::parse(r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
        Self {
            libs: Libs::new(&cook, &game),
            cook,
            shelf: Arc::new(Shelf::new(&folder)),
            folder,
            models: HashMap::new(),
            pieces: Default::default(),
            height: None,
            kit: Arc::new(Kit::bare(font.clone())),
            font,
            texts: Default::default(),
            saves: Default::default(),
            desk: Desk::default(),
            speech: Default::default(),
            faces: Default::default(),
            lands: Default::default(),
            far: Far::Never,
            outlook: Default::default(),
            components: vec![],
        }
    }
    /// Eigene Höhenkarte einer Szene
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        if n == "none" {
            return Ok(Arc::new(Height::none()));
        }
        self.packs.allows(n)?;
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

    pub fn mesh(&self, name: &str) -> Result<Model> {
        self.cook.mesh(name)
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
        i.check(&crate::effects::Library::load(self)?).context("impacts.toml")?;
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
        // Ein 2D-Spiel braucht keine
        if self.has("materials.toml") || !self.is_flat_game() {
            all.extend(self.toml::<BTreeMap<String, MaterialDesc>>("materials.toml")?);
        }
        for f in self.list("materials", "toml") {
            let f = format!("materials/{f}.toml");
            for (n, m) in self.toml::<BTreeMap<String, MaterialDesc>>(&f)? {
                ensure!(all.insert(n.clone(), m).is_none(), "{f}: the material '{n}' already exists in another file");
            }
        }
        all.extend(self.land_materials()?);
        Ok(all.into_iter().collect())
    }
}
