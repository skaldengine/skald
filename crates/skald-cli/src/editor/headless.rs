use super::{
    Opts, Project,
    cost::Cost,
    desk::Desk,
    front::{Front, nowhere},
    hands::{Hand, Hands},
    perform,
    script::Step,
};
use crate::{boot, engine::Img};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_core::files::Workspace;
use skald_core::{input::Input, script::Game};
use skald_editor::{
    Shell,
    paint::Canvas,
    projects::{Projects, Shelf},
};
use skald_gpu::Gpu;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

const READS: Duration = Duration::from_secs(10);

pub struct Stage {
    pub front: Option<Front>,
    pub desk: Option<Desk>,
    gpu: Arc<Gpu>,
    home: PathBuf,
    o: Opts,
    shelf: Shelf,
    canvas: Canvas,
    time: f64,
    hand: Hand,
    broken: bool,
    pub pictures: Vec<PathBuf>,
    skipped: Vec<PathBuf>,
}

pub fn run(home: &Path, project: Option<Project>, validate: bool, o: &Opts) -> Result<()> {
    let steps = perform::steps(o)?;
    let root = project.as_ref().map_or_else(|| nowhere(home), |p| p.0.clone());
    let gpu = if o.paper { skald_render::paper(true)? } else { boot::gpu(None, validate, &root)? };
    let own = std::env::temp_dir().join(format!("skald-editor-{}", std::process::id()));
    let mut s = Stage {
        canvas: Canvas::new(&gpu),
        front: None,
        desk: None,
        gpu,
        home: home.into(),
        o: o.clone(),
        shelf: Shelf::apart(&own),
        time: 0.0,
        hand: perform::hand(o, &own),
        broken: steps.iter().any(|s| matches!(s, Step::Broken(_))),
        pictures: vec![],
        skipped: vec![],
    };
    let done = s.play(project, steps);
    if own.exists() {
        s.gpu.wait_idle();
        (s.front, s.desk) = (None, None);
        std::fs::remove_dir_all(&own).ok();
    }
    done
}

impl Stage {
    fn play(&mut self, project: Option<Project>, steps: Vec<Step>) -> Result<()> {
        self.open(project)?;
        let n = steps.len();
        perform::all(self, steps)?;
        let wrong = self.desk.as_ref().and_then(|d| d.shell.ed.play.error.clone()).filter(|_| !self.broken);
        ensure!(wrong.is_none(), "at the end the game does not run: {}", wrong.unwrap_or_default());
        if let Some(p) = self.o.shot.clone() {
            self.shot(&p)?;
        }
        let messages = self.gpu.messages.0.lock().len();
        ensure!(messages == 0, "{messages} messages from the Vulkan validation layer");
        let ms = self.desk.as_ref().map(|d| {
            let st = &d.shell.ed.stats;
            json!({"ui": st.ui_ms, "cpu": st.cpu_ms, "gpu": st.gpu_ms, "memory_mb": st.memory[0], "passes": st.scopes})
        });
        let costs = &self.hand.notes.costs;
        let (images, skipped) = (&self.pictures, &self.skipped);
        println!("{:#}", json!({"steps": n, "images": images, "skipped": skipped, "ms": ms, "costs": costs}));
        Ok(())
    }
    fn open(&mut self, project: Option<Project>) -> Result<()> {
        self.gpu.wait_idle();
        (self.front, self.desk) = (None, None);
        self.canvas = Canvas::new(&self.gpu);
        let Some((root, game)) = project else {
            let mut f = Front::new(self.gpu.clone(), &self.home, self.shelf.clone())?;
            f.page.watch();
            f.page.bar.own = self.o.bar;
            self.front = Some(f);
            return self.frames(10);
        };
        let mut d = Desk::new(self.gpu.clone(), &root, &game, &self.o, true)?;
        d.shell.ed.projects.shelf = self.shelf.clone();
        self.desk = Some(d);
        self.frames(2)?;
        let broken = self.broken;
        let d = self.desk()?;
        match d.pump(true) {
            Err(e) if broken => d.shell.ed.play.error = Some(format!("{e:#}")),
            done => done?,
        }
        self.frames(40)
    }
    fn desk(&mut self) -> Result<&mut Desk> {
        self.desk.as_mut().context("no project is open")
    }
    fn switch(&mut self) -> Result<()> {
        let next = match (&mut self.front, &mut self.desk) {
            (Some(f), _) => f.page.chosen().map(Some),
            (_, Some(d)) => d.next.take(),
            _ => None,
        };
        let Some(next) = next else { return Ok(()) };
        let ed = self.desk.as_ref().map(|d| &d.shell.ed);
        for dir in ed.map(|e| e.root.game(&e.game)).iter().chain(&next) {
            self.shelf.remember(dir);
        }
        self.o.scene = None;
        self.open(next.map(|d| Workspace::of(&self.home, &d)))
    }
}
impl Hands for Stage {
    fn hand(&mut self) -> &mut Hand {
        &mut self.hand
    }
    fn front(&mut self) -> Option<&mut Projects> {
        self.front.as_mut().map(|f| &mut f.page)
    }
    fn shell(&mut self) -> Option<&mut Shell> {
        self.desk.as_mut().map(|d| &mut d.shell)
    }
    fn game(&mut self) -> Option<&mut Game> {
        self.desk.as_mut()?.game.as_mut().map(|s| &mut s.e.game)
    }
    fn frames(&mut self, n: u32) -> Result<()> {
        for _ in 0..n {
            if let Some(d) = &mut self.desk {
                d.pump(false)?;
            }
            self.time += 1.0 / 60.0;
            let raw = perform::input(&self.o, self.time, std::mem::take(&mut self.hand.events));
            let keys = Input { dt: 1.0 / 60.0, ..self.hand.notes.keys.clone() };
            if let Some(d) = &mut self.desk {
                d.frame(0, raw, self.o.size, &mut self.canvas, None, keys)?;
            } else if let Some(f) = &mut self.front {
                f.frame(raw, self.o.size, &mut self.canvas, None)?;
            }
            self.switch()?;
        }
        Ok(())
    }
    fn read_files(&mut self) -> Result<()> {
        let end = Instant::now() + READS;
        while self.desk.as_ref().is_some_and(Desk::reads) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
            self.frames(1)?;
        }
        if let Some(s) = self.shell().map(|s| &s.ed.sync).filter(|s| s.fetches()) {
            s.await_model(end);
            self.frames(2)?;
        }
        Ok(())
    }
    fn settle(&mut self, most: f32) -> Result<()> {
        let end = Instant::now() + Duration::from_secs_f32(most);
        self.frames(10)?;
        let open = |d: &Desk| {
            let l = &d.shell.ed.library;
            let works = !d.shell.ed.play.on() && !d.studio.plays();
            let previews = works && (d.drawing || l.thumbs.missing());
            let all = [
                (previews, "previews"),
                (d.views.left() > 1, "the picture"),
                (l.round == 0 || l.busy(), "the library"),
                (d.shell.ed.projects.assets.looks(), "the free assets"),
            ];
            all.into_iter().find(|x| x.0).map(|x| x.1)
        };
        loop {
            let busy = match (&self.front, &self.desk) {
                (Some(f), _) => {
                    std::thread::sleep(Duration::from_millis(5));
                    f.page.busy().then_some("the project")
                }
                (_, d) => d.as_ref().and_then(open),
            };
            let Some(what) = busy else { break };
            ensure!(Instant::now() < end, "after {most} seconds the editor still waits for {what}");
            self.frames(1)?;
        }
        self.frames(5)
    }
    fn cost(&mut self, frames: u32) -> Result<Cost> {
        self.measure(frames)
    }
    fn shot(&mut self, p: &Path) -> Result<()> {
        if self.gpu.is_paper() {
            self.skipped.push(p.into());
            return Ok(());
        }
        let (w, h, px) = self.canvas.capture()?;
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Img { w, h, px }.save(p)?;
        self.pictures.push(p.into());
        Ok(())
    }
}
