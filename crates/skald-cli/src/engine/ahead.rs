use anyhow::Result;
use skald_core::{
    assets::{Assets, Far, Needs, Skies},
    files::{self, Workspace},
    scene::SceneDesc,
    script::Game,
    world::World,
};
use skald_render::Side;
use std::{
    collections::BTreeSet,
    sync::mpsc::{Receiver, channel},
    thread::JoinHandle,
};

type Job<T> = JoinHandle<Result<T>>;

pub(super) fn aside<T: Send + 'static>(name: &str, f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<Job<T>> {
    Ok(std::thread::Builder::new().name(name.into()).stack_size(8 << 20).spawn(f)?)
}
pub(super) fn wait<T>(h: Job<T>) -> Result<T> {
    let name = h.thread().name().unwrap_or_default().to_string();
    h.join().unwrap_or_else(|_| anyhow::bail!("loading crashed ({name})"))
}

pub struct Ahead {
    files: Job<Found>,
    side: Receiver<Side>,
    pub(super) lenient: bool,
    pub(super) beside: bool,
}
pub(super) fn wanted(a: &Assets, first: &str, page: bool) -> Result<Side> {
    let flat = SceneDesc::head(a, first)?.is_flat();
    let mut s = Side { own: a.shaders(), flat, quality: a.desk.settings.quality(), ..Side::default() };
    let mut scenes = vec![first.to_string()];
    if files::finished() || page && flat {
        scenes = a.list("scenes", "toml");
        for d in scenes.iter().filter_map(|n| SceneDesc::head(a, n).ok()) {
            s.both |= d.is_flat() != flat;
            s.land |= d.land.is_some();
        }
    }
    if !flat || s.both {
        s.rare = a.rare(&scenes);
    }
    Ok(s)
}
pub(super) struct Found {
    pub a: Assets,
    pub models: BTreeSet<String>,
    pub base: Needs,
    pub skies: Job<Skies>,
    pub world: Job<World>,
}
impl Ahead {
    pub fn new(root: &Workspace, game: &str, scene: Option<&str>, opened: Option<Assets>) -> Result<Self> {
        let page = opened.is_some();
        let (root, game, scene) = (root.clone(), game.to_string(), scene.map(String::from));
        let (tell, side) = channel();
        let find = move || {
            let mut a = opened.map_or_else(|| Assets::open(&root, &game), Ok)?;
            a.far = Far::Now;
            let scene = scene.unwrap_or(a.info.start.clone());
            let _ = tell.send(wanted(&a, &scene, page)?);
            let models = a.models_for(&scene)?;
            a.ready(&models)?;
            let skies = {
                let a = a.clone();
                aside("skies", move || a.read_skies(|_| true))?
            };
            a.load_infos(&models)?;
            let world = {
                let (a, scene) = (a.clone(), scene.clone());
                aside("world", move || Game::world(&a, &scene))?
            };
            let base = a.needs(Some(&scene))?;
            a.load_infos(&base.models)?;
            Ok(Found { a, models, base, skies, world })
        };
        Ok(Self { files: aside("files", find)?, side, lenient: false, beside: page && files::finished() })
    }
    pub fn lenient(self, on: bool) -> Self {
        Self { lenient: on, ..self }
    }
    pub(super) fn side(&self) -> Option<Side> {
        self.side.recv().ok().map(|s| Side { beside: self.beside, ..s })
    }
    pub(super) fn found(self) -> Result<Found> {
        wait(self.files)
    }
}
