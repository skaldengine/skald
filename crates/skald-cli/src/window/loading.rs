use super::{
    Opts,
    screen::{Progress, Screen},
};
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
    screen: Screen,
    shown: f32,
    fade: f32,
    time: f32,
    desk: Desk,
    pub wait: f32,
    minutes: Minutes,
}
impl Loading {
    pub fn new(gpu: &Arc<Gpu>, a: &Assets, ahead: Ahead, o: &Opts) -> Result<Self> {
        let screen = Screen::new(a)?;
        let job = Some(start(gpu, o, || Ok(ahead)));
        Ok(Self {
            desk: a.desk.clone(),
            job,
            ready: None,
            error: None,
            screen,
            shown: 0.0,
            fade: 0.0,
            time: 0.0,
            wait: 0.0,
            minutes: Minutes::default(),
        })
    }
    pub fn retry(&mut self, gpu: &Arc<Gpu>, o: &Opts) {
        (self.error, self.shown, self.minutes) = (None, 0.0, Minutes::default());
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
        let stage = self.advance(dt);
        let Some(swap) = swap else { return Ok(false) };
        let t = Instant::now();
        let (bar, fade, time) = (self.shown, self.fade, self.time);
        let left = self.minutes.tell(LOAD.left().filter(|_| self.ready.is_none()));
        let p = Progress { bar, fade, time, stage, first: LOAD.first(), left, error: self.error.as_deref() };
        let stale = self.screen.draw(gpu, swap, &p)?;
        self.wait = t.elapsed().as_secs_f32().min(0.5);
        Ok(stale)
    }
    fn advance(&mut self, dt: f32) -> usize {
        self.time += dt;
        let (stage, share) = LOAD.get();
        let ready = self.ready.is_some();
        let goal = if ready { 1.0 } else { share * 0.97 };
        let speed = if ready { 60.0 } else { 9.0 };
        self.shown = self.shown.max(self.shown + (goal - self.shown) * (1.0 - (-speed * dt).exp()));
        let step = if self.leaving() { -dt / 0.12 } else { dt / 0.5 };
        self.fade = (self.fade + step).clamp(0.0, 1.0);
        if ready { 5 } else { stage as usize }
    }
    fn leaving(&self) -> bool {
        self.ready.is_some() && self.shown > 0.985
    }
    pub fn done(&mut self) -> Option<Loaded> {
        if self.leaving() && self.fade <= 0.0 { self.ready.take() } else { None }
    }
}

#[derive(Default)]
struct Minutes(Option<u32>);
impl Minutes {
    fn tell(&mut self, left: Option<f32>) -> Option<u32> {
        let now = left.map(|s| if s > 60.0 { (s / 60.0).round() as u32 } else { 0 })?;
        self.0 = Some(self.0.map_or(now, |old| old.min(now)));
        self.0.filter(|m| *m > 0)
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

#[test]
fn the_minutes_that_are_left_never_go_up_and_end_with_the_last_one() {
    let mut m = Minutes::default();
    let all = [None, Some(290.0), Some(400.0), Some(170.0), None, Some(80.0), Some(50.0), Some(200.0)];
    assert_eq!(all.map(|s| m.tell(s)), [None, Some(5), Some(5), Some(3), None, Some(1), None, None]);
}
