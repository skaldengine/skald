use anyhow::Result;
use skald_core::{
    assets::{Assets, Far, Needs, Skies, Start},
    files::{self, Workspace},
    scene::SceneDesc,
    script::Game,
    world::World,
};
use skald_render::{Level, Quality, Side};
use skald_work::{Clock, part};
use std::{
    collections::BTreeSet,
    sync::{
        Arc,
        mpsc::{Receiver, channel},
    },
    thread::JoinHandle,
};

type Job<T> = JoinHandle<Result<T>>;

const SLOW: f32 = 2000.0;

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
    let head = SceneDesc::head(a, first)?;
    let flat = head.is_flat();
    let mut s = Side { own: a.shaders(), flat, quality: quality(a, first, &head), ..Side::default() };
    let mut scenes = vec![first.to_string()];
    if files::finished() || page && flat {
        scenes = a.list("scenes", "toml");
        for (n, d) in scenes.iter().filter_map(|n| Some((n, SceneDesc::head(a, n).ok()?))) {
            if s.quality.hair == Level::Off {
                s.quality.hair = quality(a, n, &d).hair;
            }
            s.both |= d.is_flat() != flat;
            s.land |= d.land.is_some();
        }
    }
    if !flat || s.both {
        s.rare = a.rare(&scenes);
        s.worn = super::wear::first_worn(a, first, flat);
    }
    Ok(s)
}
fn quality(a: &Assets, name: &str, d: &SceneDesc) -> Quality {
    let mut s = a.desk.settings.clone();
    s.enter(name, &d.presets, d.is_flat()).ok();
    s.quality()
}
pub(super) struct Found {
    pub a: Assets,
    pub models: BTreeSet<String>,
    pub base: Needs,
    pub skies: Job<Skies>,
    pub world: Job<World>,
    pub start: Option<Arc<Start>>,
}
fn say(took: &[skald_work::Part]) {
    let Some(all) = took.first().filter(|all| all.ms >= SLOW) else { return };
    let parts = took.iter().filter(|p| p.depth == 1).map(|p| format!("{} {:.1}", p.name, p.ms / 1e3));
    log::info!("The files were read in {:.1} s ({})", all.ms / 1e3, parts.collect::<Vec<_>>().join(", "));
}
impl Ahead {
    pub fn new(root: &Workspace, game: &str, scene: Option<&str>, opened: Option<Assets>) -> Result<Self> {
        let page = opened.is_some();
        let (root, game, scene) = (root.clone(), game.to_string(), scene.map(String::from));
        let (tell, side) = channel();
        let find = move || {
            skald_work::begin(Clock::Wall);
            let (mut a, start) = {
                part!("game");
                let a = opened.map_or_else(|| Assets::open(&root, &game), Ok)?;
                let start = a.cook.start();
                (a, start)
            };
            a.far = Far::Now;
            let scene = scene.unwrap_or(a.info.start.clone());
            let models = {
                part!("scenes");
                let _ = tell.send(wanted(&a, &scene, page)?);
                a.models_for(&scene)?
            };
            {
                part!("models");
                a.ready(&models)?;
            }
            let skies = {
                let a = a.clone();
                aside("skies", move || a.read_skies(|_| true))?
            };
            {
                part!("models");
                a.load_infos(&models)?;
            }
            let world = {
                let (a, scene, start) = (a.clone(), scene.clone(), start.clone());
                aside("world", move || {
                    let _start = start;
                    Game::world(&a, &scene)
                })?
            };
            let base = {
                part!("land and needs");
                a.needs(Some(&scene))?
            };
            {
                part!("models");
                a.load_infos(&base.models)?;
            }
            say(&skald_work::end());
            Ok(Found { a, models, base, skies, world, start })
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
