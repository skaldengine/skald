mod breakables;
mod brought;
mod cooker;
mod example;
mod faces;
mod grasp;
mod held;
mod missing;
mod needs;
mod outlook;
mod parts;
mod played;
mod rare;
mod shipped;
mod speech;
mod steady;
mod tables;
mod upload;
mod volumes;
mod worn;

pub use cooker::{Cooker, OutlookInfo, ShardNames, Start, Take, is_outlook, shard_name, voice_name};
pub use faces::Surface;
pub use grasp::Grasps;
pub use needs::Needs;
pub use outlook::Far;
pub use skald_scene::Height;
pub use skald_ui::{BuildInfo, Edge, Folder, GameInfo, Load, MaxSize, Split, Unsaved};
pub use speech::Speech;
pub(crate) use steady::Steady;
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
pub(crate) use brought::{bring, brought_in};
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
    pub folder: Folder,
    pub cook: Cooker,
    pub models: HashMap<String, Arc<MeshInfo>>,
    pieces: BTreeMap<String, String>,
    pub height: Option<Arc<Height>>,
    pub font: Font,
    pub desk: Desk,
    pub kit: Arc<Kit>,
    pub texts: Arc<Texts>,
    pub saves: Arc<Saves>,
    pub trials: Arc<Saves>,
    faces: faces::Faces,
    pub(crate) last_track: crate::cars::LastTrack,
    pub libs: Libs,
    speech: speech::Cache,
    pub shelf: Arc<Shelf>,
    pub(crate) lands: Lands,
    pub far: Far,
    outlook: outlook::Outlooks,
    components: Vec<(Option<String>, PathBuf)>,
    pub(crate) steady: Option<Arc<Steady>>,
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
            trials: Default::default(),
            desk: Desk::default(),
            faces: Default::default(),
            last_track: Default::default(),
            libs,
            speech: Default::default(),
            lands: Default::default(),
            far: Far::Never,
            outlook: Default::default(),
            components: vec![],
            steady: None,
        };
        a.desk.settings = Settings::new(&a)?;
        a.desk.settings.flat = a.is_flat_game();
        a.refresh_words()?;
        Ok(a)
    }
    pub fn apart(&self) -> Self {
        let (saves, trials) = Default::default();
        let (texts, kit) = (Arc::new(self.texts.apart()), Arc::new(self.kit.apart()));
        Self { saves, trials, texts, kit, ..self.clone() }
    }
    pub fn name(&self) -> &str {
        self.game.file_name().and_then(|n| n.to_str()).unwrap_or("game")
    }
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
            trials: Default::default(),
            desk: Desk::default(),
            speech: Default::default(),
            faces: Default::default(),
            last_track: Default::default(),
            lands: Default::default(),
            far: Far::Never,
            outlook: Default::default(),
            components: vec![],
            steady: None,
        }
    }
    pub fn height_map(&self, n: &str) -> Result<Arc<Height>> {
        if n == "none" {
            return Ok(Arc::new(Height::none()));
        }
        self.packs.allows(n)?;
        let p = self.cook.raw_or_cooked(n);
        ensure!(files::exists(&p), "the height map {n} is missing in {}", self.game.display());
        Ok(Arc::new(Height::load(&p)?))
    }

    pub fn reread(&mut self) -> Result<()> {
        self.folder.reread()?;
        self.cook.repack(self.folder.packs.clone());
        self.forget_lists();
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
    pub fn sounds(&self) -> Vec<PathBuf> {
        let [game, art, cooked] = [&self.game, &self.cook.art, &self.cook.cooked].map(|d| d.join("sounds"));
        let packs = self.packs.dirs().map(|d| d.join("sounds"));
        let speech = [self.game.join("speech"), self.cook.cooked.join("speech")];
        std::iter::once(game).chain(packs).chain([art, cooked]).chain(speech).collect()
    }

    pub fn impacts(&self) -> Result<Impacts> {
        if !files::exists(self.game.join("impacts.toml")) {
            return Ok(Impacts::default());
        }
        let i: Impacts = self.toml("impacts.toml")?;
        i.check(&crate::effects::Library::load(self)?).context("impacts.toml")?;
        Ok(i)
    }

    fn read_materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        if crate::FLAT {
            return Ok(vec![]);
        }
        let mut all: BTreeMap<String, MaterialDesc> = Default::default();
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
