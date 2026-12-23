//! Was beim Start ohne Grafikkarte geht: Dateien, Himmel und die Welt. Es beginnt, noch bevor es ein Fenster gibt.
use anyhow::Result;
use skald_core::{
    assets::{Assets, Needs, Skies},
    files::Workspace,
    scene::SceneDesc,
    script::Game,
    world::World,
};
use std::{
    collections::BTreeSet,
    path::PathBuf,
    sync::mpsc::{Receiver, channel},
    thread::JoinHandle,
};

type Job<T> = JoinHandle<Result<T>>;

/// Etwas auf einem eigenen Thread anfangen
pub(super) fn aside<T: Send + 'static>(name: &str, f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<Job<T>> {
    Ok(std::thread::Builder::new().name(name.into()).stack_size(8 << 20).spawn(f)?)
}
pub(super) fn wait<T>(h: Job<T>) -> Result<T> {
    let name = h.thread().name().unwrap_or_default().to_string();
    h.join().unwrap_or_else(|_| anyhow::bail!("loading crashed ({name})"))
}

/// Läuft schon, [`super::Engine::load`] holt es ab
pub struct Ahead(Job<Found>, Receiver<Side>);
/// Welche Seite des Renderers die erste Szene braucht: Ordner und Namen der eigenen Shader, und ob sie flach ist
pub(super) type Side = ((PathBuf, Vec<String>), bool);
/// Die Dateien sind gelesen, Himmel und Welt entstehen noch
pub(super) struct Found {
    pub a: Assets,
    pub models: BTreeSet<String>,
    /// Was die erste Szene braucht
    pub base: Needs,
    pub skies: Job<Skies>,
    pub world: Job<World>,
}
impl Ahead {
    /// `opened`: das schon geöffnete Spiel mit seinen Einstellungen, sonst werden seine Dateien gelesen
    pub fn new(root: &Workspace, game: &str, scene: Option<&str>, opened: Option<Assets>) -> Result<Self> {
        let (root, game, scene) = (root.clone(), game.to_string(), scene.map(String::from));
        let (tell, side) = channel();
        let find = move || {
            let mut a = opened.map_or_else(|| Assets::open(&root, &game), Ok)?;
            let scene = scene.unwrap_or(a.info.start.clone());
            // Danach können die Shader schon anfangen
            let _ = tell.send((a.shaders(), SceneDesc::head(&a, &scene)?.is_flat()));
            let models = a.all_models()?;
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
            // Dazu kommen Straßen und Höhlen ihres Landes
            a.load_infos(&base.models)?;
            Ok(Found { a, models, base, skies, world })
        };
        Ok(Self(aside("files", find)?, side))
    }
    /// `None`: Es fehlt etwas, [`Self::found`] sagt was
    pub(super) fn side(&self) -> Option<Side> {
        self.1.recv().ok()
    }
    pub(super) fn found(self) -> Result<Found> {
        wait(self.0)
    }
}
