//! Der Editor ohne Fenster: Schritte aus einer Datei ausführen, Bilder machen, prüfen. Für Tests und Agenten.
use super::{
    Opts, Project,
    desk::Desk,
    front::{Front, nowhere},
    script::Step,
    windows::TEXTURE,
};
use crate::{boot, engine::Img};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_core::files::Workspace;
use skald_core::input::Input;
use skald_editor::{
    egui::{self, RawInput, ViewportId, pos2, vec2},
    paint::Canvas,
    projects::Shelf,
};
use skald_gpu::Gpu;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

pub struct Stage {
    /// Startfenster oder Editor, immer genau eines
    pub front: Option<Front>,
    pub desk: Option<Desk>,
    gpu: Arc<Gpu>,
    home: PathBuf,
    o: Opts,
    /// Projekte eines Skripts, nicht die des Benutzers
    shelf: Shelf,
    canvas: Canvas,
    size: [u32; 2],
    scale: f32,
    time: f64,
    /// Ereignisse für das nächste Bild
    pub events: Vec<egui::Event>,
    pub mods: egui::Modifiers,
    pub mouse: egui::Pos2,
    pub pictures: Vec<PathBuf>,
}

pub fn run(home: &Path, project: Option<Project>, validate: bool, o: &Opts) -> Result<()> {
    let steps: Vec<Step> = match &o.script {
        Some(p) => {
            let t = std::fs::read_to_string(p).with_context(|| format!("{} cannot be read", p.display()))?;
            serde_json::from_str(&t).with_context(|| p.display().to_string())?
        }
        None => vec![],
    };
    let root = project.as_ref().map_or_else(|| nowhere(home), |p| p.0.clone());
    let gpu = boot::gpu(None, validate, &root)?;
    // Jeder Lauf beginnt ohne Projekte, was er anlegt, ist danach wieder weg
    let own = std::env::temp_dir().join(format!("skald-editor-{}", std::process::id()));
    let mut s = Stage {
        canvas: Canvas::new(&gpu),
        front: None,
        desk: None,
        gpu,
        home: home.into(),
        o: o.clone(),
        shelf: Shelf::apart(&own),
        size: o.size,
        scale: o.scale,
        time: 0.0,
        events: vec![],
        mods: Default::default(),
        mouse: pos2(-10.0, -10.0),
        pictures: vec![],
    };
    let done = s.play(project, steps);
    if own.exists() {
        // Offene Dateien ließen sich nicht löschen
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
        for (i, x) in steps.into_iter().enumerate() {
            let name = format!("step {} of {n}: {}", i + 1, serde_json::to_string(&x)?);
            self.act(x).with_context(|| name)?;
        }
        if let Some(p) = self.o.shot.clone() {
            self.shot(&p)?;
        }
        let messages = self.gpu.messages.0.lock().len();
        ensure!(messages == 0, "{messages} messages from the Vulkan validation layer");
        let ms = self.desk.as_ref().map(|d| {
            let st = &d.shell.ed.stats;
            json!({"ui": st.ui_ms, "cpu": st.cpu_ms, "gpu": st.gpu_ms, "memory_mb": st.memory[0], "passes": st.scopes})
        });
        println!("{:#}", json!({"steps": n, "images": self.pictures, "ms": ms}));
        Ok(())
    }
    /// Im Fenster beginnt dafür ein neuer Prozess, hier geht es im selben weiter
    fn open(&mut self, project: Option<Project>) -> Result<()> {
        self.gpu.wait_idle();
        (self.front, self.desk) = (None, None);
        self.canvas = Canvas::new(&self.gpu);
        let Some((root, game)) = project else {
            self.front = Some(Front::new(self.gpu.clone(), &self.home, self.shelf.clone())?);
            return self.frames(10);
        };
        let mut d = Desk::new(self.gpu.clone(), &root, &game, &self.o, true)?;
        d.shell.ed.projects.shelf = self.shelf.clone();
        self.desk = Some(d);
        self.frames(2)?;
        self.desk()?.pump(true)?;
        self.frames(40)
    }
    /// Für alles, was nur mit einem offenen Projekt geht
    pub fn desk(&mut self) -> Result<&mut Desk> {
        self.desk.as_mut().context("no project is open")
    }
    pub fn find_text(&self, t: &str) -> Option<egui::Rect> {
        match (&self.front, &self.desk) {
            (Some(f), _) => f.page.find_text(t),
            (_, Some(d)) => d.shell.find_text(t),
            _ => None,
        }
    }
    /// Hat jemand ein anderes Projekt ausgesucht?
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
        // Die Szene von der Kommandozeile gehört zum ersten
        self.o.scene = None;
        self.open(next.map(|d| Workspace::of(&self.home, &d)))
    }
    /// So viele Bilder weiter, jedes 1/60 s
    pub fn frames(&mut self, n: u32) -> Result<()> {
        for _ in 0..n {
            if let Some(d) = &mut self.desk {
                d.pump(false)?;
            }
            self.time += 1.0 / 60.0;
            let mut raw = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    pos2(0.0, 0.0),
                    vec2(self.size[0] as f32, self.size[1] as f32) / self.scale,
                )),
                max_texture_side: Some(TEXTURE),
                time: Some(self.time),
                events: std::mem::take(&mut self.events),
                ..Default::default()
            };
            if let Some(v) = raw.viewports.get_mut(&ViewportId::ROOT) {
                v.native_pixels_per_point = Some(self.scale);
            }
            let keys = Input { dt: 1.0 / 60.0, ..Default::default() };
            if let Some(d) = &mut self.desk {
                d.frame(0, raw, self.size, &mut self.canvas, None, keys)?;
            } else if let Some(f) = &mut self.front {
                f.frame(raw, self.size, &mut self.canvas, None)?;
            }
            self.switch()?;
        }
        Ok(())
    }
    pub fn settle(&mut self, most: f32) -> Result<()> {
        let end = Instant::now() + Duration::from_secs_f32(most);
        self.frames(10)?;
        let open = |d: &Desk| {
            let l = &d.shell.ed.library;
            let previews = !d.studio.plays() && (d.drawing || l.thumbs.missing());
            let all = [(previews, "previews"), (d.busy > 1, "the picture"), (l.round == 0 || l.busy(), "the library")];
            all.into_iter().find(|x| x.0).map(|x| x.1)
        };
        // Ein neues Projekt öffnet sich, sobald es angelegt ist, dann geht es mit ihm weiter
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
    pub fn shot(&mut self, p: &Path) -> Result<()> {
        let (w, h, px) = self.canvas.capture()?;
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        Img { w, h, px }.save(p)?;
        self.pictures.push(p.into());
        Ok(())
    }
}
