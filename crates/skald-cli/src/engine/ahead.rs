//! Was beim Start ohne Grafikkarte geht: Dateien, Himmel und die Welt. Es beginnt, noch bevor es ein Fenster gibt.
use anyhow::Result;
use skald_core::{
    assets::{Assets, Needs, Skies},
    files::Workspace,
    script::Game,
    world::World,
};
use std::{collections::BTreeSet, thread::JoinHandle};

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
pub struct Ahead(Job<Found>);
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
        let find = move || {
            let mut a = opened.map_or_else(|| Assets::open(&root, &game), Ok)?;
            let models = a.all_models()?;
            a.ready(&models)?;
            let scene = scene.unwrap_or(a.info.start.clone());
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
            Ok(Found { a, models, base, skies, world })
        };
        Ok(Self(aside("files", find)?))
    }
    pub(super) fn found(self) -> Result<Found> {
        wait(self.0)
    }
}
