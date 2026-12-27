use super::{Opts, page::Page};
use crate::{
    engine::{Ahead, Engine, Loaded},
    session::Session,
};
use anyhow::Result;
use skald_core::{assets::Assets, audio::Audio, settings::Desk};
use skald_gpu::{Gpu, Swapchain};
use skald_render::LOAD;
use std::{
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub struct Loading {
    job: Option<JoinHandle<Result<Loaded>>>,
    ready: Option<Loaded>,
    pub error: Option<String>,
    page: Page,
    desk: Desk,
    pub wait: f32,
}
impl Loading {
    pub fn new(gpu: &Arc<Gpu>, a: &Assets, ahead: Ahead, o: &Opts) -> Result<Self> {
        let page = Page::new(a)?;
        let job = Some(start(gpu, o, || Ok(ahead)));
        Ok(Self { desk: a.desk.clone(), job, ready: None, error: None, page, wait: 0.0 })
    }
    pub fn retry(&mut self, gpu: &Arc<Gpu>, o: &Opts) {
        self.error = None;
        self.page.again();
        let (root, game, scene, desk) = (o.root.clone(), o.game.clone(), o.scene.clone(), self.desk.clone());
        self.job = Some(start(gpu, o, move || {
            let mut a = Assets::open(&root, &game)?;
            a.desk = desk;
            Ahead::new(&root, &game, scene.as_deref(), Some(a))
        }));
    }
    pub fn frame(&mut self, gpu: &Arc<Gpu>, swap: Option<&Swapchain>, dt: f32, dev: bool) -> Result<bool> {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.job.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("Loading crashed"))) {
                Ok(r) => self.ready = Some(r),
                Err(e) if dev => {
                    log::error!("{e:#}");
                    self.error = Some(format!("{e:#}"));
                }
                Err(e) => return Err(e),
            }
        }
        let stage = self.page.advance(dt, self.ready.is_some());
        let Some(swap) = swap else { return Ok(false) };
        let t = Instant::now();
        let stale = self.page.draw(gpu, swap, stage, self.error.as_deref())?;
        self.wait = t.elapsed().as_secs_f32().min(0.5);
        Ok(stale)
    }
    pub fn done(&mut self) -> Option<Loaded> {
        self.ready.take_if(|_| self.page.is_full() && self.page.is_gone())
    }
}

const SIZE: [u32; 2] = [1920, 1080];
const SHARPEN: Duration = Duration::from_millis(150);

fn start(
    gpu: &Arc<Gpu>,
    o: &Opts,
    ahead: impl FnOnce() -> Result<Ahead> + Send + 'static,
) -> JoinHandle<Result<Loaded>> {
    let (gpu, root, dev) = (gpu.clone(), o.root.clone(), o.dev);
    LOAD.begin(0, 1);
    std::thread::Builder::new()
        .name("loading".into())
        .stack_size(8 << 20)
        .spawn(move || Engine::load(&gpu, &root, ahead()?.lenient(dev), SIZE, SHARPEN))
        .expect("Thread")
}
pub fn begin(gpu: &Arc<Gpu>, l: Loaded, o: &Opts, size: [u32; 2]) -> Result<Session> {
    let store = o.save.as_deref().map(Session::load_store).unwrap_or_default();
    if o.save.is_some() && o.bot.is_none() {
        l.open_saves(&super::saves_dir(&o.root, &o.game, o.dev));
    }
    let mut e = Engine::new(gpu.clone(), l, size, store)?;
    e.gently();
    if !o.mute {
        let device = e.a.desk.settings.get("sound.device");
        e.audio = Audio::open(&e.a.sounds(), device.text());
        let mic = e.a.desk.settings.get("sound.microphone");
        e.audio.iter_mut().for_each(|a| a.microphone(mic.text()));
        e.sounds_on(device.text());
    }
    e.play_for_someone();
    if e.applied.auto {
        e.r.quality.scale = (e.r.quality.scale * (1080.0 / size[1] as f32).min(1.0)).max(0.36);
    }
    e.game.set_bot(&e.a, o.bot.as_deref())?;
    o.link.apply(&e.game)?;
    let mut s = Session::new(e);
    s.save = o.save.clone().filter(|_| o.bot.is_none());
    s.e.choose(&o.set)?;
    s.prefs = o.prefs.clone();
    s.record = s.record.take().filter(|_| o.hitches && o.bench.is_none());
    Ok(s)
}
