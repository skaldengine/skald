mod seat;
mod table;

use super::{
    Opts, Project,
    checks::Rest,
    hands::{Hand, Hands},
    pace::{GLANCE, Pace, Watch},
    perform,
    script::Step,
};
use anyhow::{Result, ensure};
use serde_json::json;
use skald_core::{files::Workspace, input::Input, script::Game};
use skald_editor::{
    Shell,
    projects::{Projects, Shelf},
};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use table::Table;

const FRAME: f32 = 1.0 / 60.0;
const LONG: Duration = Duration::from_secs(3600);

pub struct Bare {
    front: Option<Projects>,
    table: Option<Table>,
    home: PathBuf,
    o: Opts,
    shelf: Shelf,
    hand: Hand,
    time: f64,
    skipped: Vec<PathBuf>,
    drawn: u32,
}

pub fn run(home: &Path, project: Option<Project>, o: &Opts) -> Result<()> {
    let steps = perform::steps(o)?;
    let own = std::env::temp_dir().join(format!("skald-editor-{}", std::process::id()));
    let mut b = Bare {
        front: None,
        table: None,
        home: home.into(),
        o: o.clone(),
        shelf: Shelf::apart(&own),
        hand: perform::hand(o, &own),
        time: 0.0,
        skipped: vec![],
        drawn: 0,
    };
    let done = b.play(project, steps);
    if own.exists() {
        (b.front, b.table) = (None, None);
        std::fs::remove_dir_all(&own).ok();
    }
    done
}

impl Bare {
    fn play(&mut self, project: Option<Project>, steps: Vec<Step>) -> Result<()> {
        self.start(project)?;
        let n = steps.len();
        perform::all(self, steps)?;
        let (rest, skipped, drawn) = (&self.hand.notes.rests, &self.skipped, self.drawn);
        println!("{:#}", json!({"steps": n, "rest": rest, "skipped": skipped, "drawn": drawn}));
        Ok(())
    }
    fn start(&mut self, project: Option<Project>) -> Result<()> {
        (self.front, self.table) = (None, None);
        let Some((root, game)) = project else {
            let mut page = Projects::new(self.shelf.clone());
            page.watch();
            page.bar.own = self.o.bar;
            self.front = Some(page);
            return self.frames(10);
        };
        let mut t = Table::new(&root, &game, self.o.scene.as_deref())?;
        t.shell.ed.projects.shelf = self.shelf.clone();
        t.shell.wins[0].bar.own = self.o.bar;
        self.table = Some(t);
        self.frames(40)
    }
    fn switch(&mut self) -> Result<()> {
        let next = match (&mut self.front, &mut self.table) {
            (Some(f), _) => f.chosen().map(Some),
            (_, Some(t)) => t.next.take(),
            _ => None,
        };
        let Some(next) = next else { return Ok(()) };
        let ed = self.table.as_ref().map(|t| &t.shell.ed);
        for dir in ed.map(|e| e.root.game(&e.game)).iter().chain(&next) {
            self.shelf.remember(dir);
        }
        self.o.scene = None;
        self.start(next.map(|d| Workspace::of(&self.home, &d)))
    }
    fn frame(&mut self) -> Result<(Duration, bool)> {
        let raw = perform::input(&self.o, self.time, std::mem::take(&mut self.hand.events));
        let mut done = (LONG, false);
        if let Some(t) = &mut self.table {
            let keys = Input { dt: FRAME, ..self.hand.notes.keys.clone() };
            done = t.frame(raw, self.o.size, keys);
        } else if let Some(f) = &mut self.front {
            done.0 = f.frame(raw, self.o.size).again;
        }
        self.drawn += done.1 as u32;
        self.switch()?;
        Ok(done)
    }
    fn waits(&self) -> Option<&'static str> {
        if let Some(f) = &self.front {
            return f.busy().then_some("the project");
        }
        let ed = &self.table.as_ref()?.shell.ed;
        let library = ed.library.round == 0 || ed.library.busy();
        [(library, "the library"), (ed.sync.fetches(), "a model")].into_iter().find(|x| x.0).map(|x| x.1)
    }
}
impl Hands for Bare {
    fn hand(&mut self) -> &mut Hand {
        &mut self.hand
    }
    fn front(&mut self) -> Option<&mut Projects> {
        self.front.as_mut()
    }
    fn shell(&mut self) -> Option<&mut Shell> {
        self.table.as_mut().map(|t| &mut t.shell)
    }
    fn game(&mut self) -> Option<&mut Game> {
        self.table.as_mut().map(|t| &mut t.game)
    }
    fn frames(&mut self, n: u32) -> Result<()> {
        for _ in 0..n {
            self.time += FRAME as f64;
            self.frame()?;
        }
        if n > 1
            && let Some(t) = &mut self.table
        {
            t.catch_up();
        }
        Ok(())
    }
    fn settle(&mut self, most: f32) -> Result<()> {
        let end = Instant::now() + Duration::from_secs_f32(most);
        self.frames(10)?;
        while let Some(what) = self.waits() {
            ensure!(Instant::now() < end, "after {most} seconds the editor still waits for {what}");
            std::thread::sleep(Duration::from_millis(5));
            self.frames(1)?;
        }
        self.frames(5)
    }
    fn shot(&mut self, p: &Path) -> Result<()> {
        self.skipped.push(p.into());
        Ok(())
    }
    fn rest(&mut self, seconds: f32) -> Result<Rest> {
        self.settle(60.0)?;
        self.frames(200)?;
        let (begin, time) = (Instant::now(), self.time);
        let (mut now, mut last, mut due) = (begin, begin, begin);
        let (mut r, mut watch) = (Rest { seconds, ..Rest::default() }, Watch::default());
        while now < begin + Duration::from_secs_f32(seconds) {
            r.wakes += 1;
            let waits = self.table.as_ref().is_some_and(|t| t.shell.ed.waits());
            let pace = self.table.as_ref().map(|t| Pace::new(&t.shell.ed, true, t.views.left(), true, waits));
            if watch.news(waits) {
                due = due.min(last + GLANCE);
            }
            if due <= now || pace.as_ref().is_some_and(|p| p.due(now, last)) {
                self.time = time + (now - begin).as_secs_f64();
                let (again, scene) = self.frame()?;
                (r.scene, r.surface) = (r.scene + scene as u32, r.surface + !scene as u32);
                (last, due) = (now, now + again.min(LONG));
            }
            now = pace.map_or(due, |p| p.next(now, last, due)).max(now + Duration::from_micros(100));
        }
        Ok(r)
    }
}
