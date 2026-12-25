//! `skald edit` im Fenster: Ereignisse verteilen, Takt halten.
use super::{
    Opts, Project, again,
    desk::Desk,
    front::{Front, nowhere},
    input::Pad,
    pace::{GLANCE, Pace, Watch},
    windows::{Pane, screen, title},
};
use crate::boot;
use anyhow::Result;
use raw_window_handle::HasDisplayHandle;
use skald_core::files::Workspace;
use skald_core::input::Input;
use skald_editor::projects::Shelf;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

const HIDDEN: Duration = Duration::from_secs(1);
const LONGEST: Duration = Duration::from_millis(250);

pub struct App {
    /// Dateien der Engine
    home: PathBuf,
    project: Option<Project>,
    validate: bool,
    o: Opts,
    panes: Vec<Pane>,
    /// Solange kein Projekt offen ist
    front: Option<Front>,
    desk: Option<Desk>,
    /// Schließen, sobald das neue Projekt fertig ist
    leaving: bool,
    pad: Pad,
    last: Instant,
    watch: Watch,
    pub result: Result<()>,
}
impl App {
    pub fn new(home: &Path, project: Option<Project>, validate: bool, o: Opts) -> Self {
        let (home, pad, last) = (home.into(), Pad::default(), Instant::now());
        let (panes, front, desk) = (vec![], None, None);
        let (leaving, watch, result) = (false, Watch::default(), Ok(()));
        Self { home, project, validate, o, panes, front, desk, leaving, pad, last, watch, result }
    }
    fn open(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let root = self.project.as_ref().map_or_else(|| nowhere(&self.home), |p| p.0.clone());
        let gpu = boot::gpu(Some(el.display_handle()?.as_raw()), self.validate, &root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let mut problem = None;
        if let Some((root, game)) = &self.project {
            match Desk::new(gpu.clone(), root, game, &self.o, false) {
                Ok(d) => {
                    Shelf::default().remember(&root.game(game));
                    self.desk = Some(d);
                    return Ok(());
                }
                // Wer von einem anderen Projekt kommt, sieht keine Konsole und will ein anderes aussuchen können
                Err(e) if self.o.alone => {
                    log::error!("{e:#}");
                    problem = Some(format!("{game} could not be opened: {e:#}"));
                }
                Err(e) => return Err(e),
            }
        }
        self.project = None;
        let mut f = Front::new(gpu, &self.home, Shelf::default())?;
        f.page.problem = problem;
        self.front = Some(f);
        Ok(())
    }
    /// Das Startfenster, bis ein Projekt ausgesucht ist
    fn begin(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some(f) = &mut self.front else { return Ok(()) };
        if self.panes.is_empty() {
            // Mit 150 % Skalierung braucht dieselbe Seite mehr Bildpunkte
            let k = screen(el, None).map_or(1.0, |m| m.scale_factor());
            let mut place = f.page.place.clone();
            place.size = place.size.map(|s| (s as f64 * k) as u32);
            self.panes.push(Pane::open(el, &f.gpu, &f.page.ctx, &place, "Skald")?);
        }
        let (p, now) = (&mut self.panes[0], Instant::now());
        if self.watch.news(false) {
            p.due = p.due.min(now);
        }
        if p.due <= now {
            match p.fit()? {
                None => p.due = now + HIDDEN,
                Some(size) => {
                    let raw = p.input();
                    let r = f.frame(raw, size, &mut p.canvas, Some(&p.swap))?;
                    p.stale |= r.stale;
                    p.due = Instant::now() + r.again.min(Duration::from_secs(3600));
                    p.state.handle_platform_output(&p.win, r.platform);
                }
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(p.due));
        let dir = f.page.chosen();
        if self.leaving && (dir.is_some() || !f.page.creating()) {
            dir.iter().for_each(|d| Shelf::default().remember(d));
            el.exit();
            return Ok(());
        }
        let Some(dir) = dir else { return Ok(()) };
        let (root, game) = Workspace::of(&self.home, &dir);
        match Desk::new(f.gpu.clone(), &root, &game, &self.o, false) {
            Ok(d) => {
                Shelf::default().remember(&dir);
                f.gpu.wait_idle();
                self.panes.clear();
                (self.front, self.desk, self.project) = (None, Some(d), Some((root, game)));
                el.set_control_flow(ControlFlow::Poll);
            }
            // Mit einem kaputten Projekt endet nicht der Editor
            Err(e) => {
                log::error!("{e:#}");
                f.page.problem = Some(format!("{game} could not be opened: {e:#}"));
                p.due = Instant::now();
            }
        }
        Ok(())
    }
    /// Zu jedem Fenster des Editors eines des Betriebssystems
    fn windows(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some(d) = &mut self.desk else { return Ok(()) };
        while self.panes.len() < d.shell.wins.len() {
            let w = &d.shell.wins[self.panes.len()];
            let title = if self.panes.is_empty() { title(&d.shell.ed) } else { format!("{} – Skald", w.place.title) };
            self.panes.push(Pane::open(el, &d.gpu, &w.ctx, &w.place, &title)?);
        }
        while self.panes.len() > d.shell.wins.len() {
            d.gpu.wait_idle();
            self.panes.pop();
        }
        Ok(())
    }
    fn round(&mut self, el: &ActiveEventLoop) -> Result<()> {
        if self.front.is_some() {
            return self.begin(el);
        }
        self.windows(el)?;
        let Some(d) = &mut self.desk else { return Ok(()) };
        d.pump(false)?;
        let now = Instant::now();
        let ed = &d.shell.ed;
        let front = self.panes.iter().any(|p| p.win.has_focus());
        let waits = d.waits();
        let hidden = self.panes.first().is_none_or(|p| p.is_hidden());
        let ready = d.game.is_some() && !hidden;
        let pace = Pace::new(ed, ready, d.views.left(), front, waits || d.sound.rings());
        let due = pace.due(now, self.last);
        if self.watch.news(waits) {
            let soon = self.last + GLANCE;
            self.panes.iter_mut().for_each(|p| p.due = p.due.min(soon));
        }
        let (keys_before, mut main, mut others) = (d.views.keys(), false, false);
        for i in 0..self.panes.len() {
            let p = &mut self.panes[i];
            if !(i == 0 && due) && p.due > now {
                continue;
            }
            let Some(size) = p.fit()? else {
                p.due = now + HIDDEN;
                continue;
            };
            let mut keys = Input::default();
            if i == 0 {
                let game = d.shell.ed.play.screen.at.and_then(|at| d.shell.wins.get(at));
                let scale = game.unwrap_or(&d.shell.wins[0]).ctx.pixels_per_point();
                keys = self.pad.take((now - self.last).min(LONGEST).as_secs_f32(), d, scale)?;
                self.last = now;
            }
            (main, others) = (main || i == 0, others || i > 0);
            let raw = p.input();
            let r = d.frame(i, raw, size, &mut p.canvas, Some(&p.swap), keys)?;
            p.stale |= r.stale;
            p.due = Instant::now() + r.again.min(Duration::from_secs(3600));
            p.state.handle_platform_output(&p.win, r.platform);
            if let Some(w) = d.shell.wins.get_mut(i) {
                p.place(&mut w.place);
            }
        }
        let changed = d.views.keys() != keys_before;
        let grabs = d.shell.ed.grabs(self.pad.cursor);
        let shown = [d.shell.ed.look.at, d.shell.ed.play.screen.at];
        for (i, p) in self.panes.iter_mut().enumerate() {
            p.grab(grabs == Some(i));
            if i > 0 && main && d.fresh && shown.contains(&Some(i)) {
                p.due = now;
            } else if i == 0 && others || i > 0 && changed {
                p.due = p.due.min(self.last + GLANCE);
            }
        }
        if let Some(p) = self.panes.first() {
            p.win.set_title(&title(&d.shell.ed));
        }
        if d.quit {
            // Auch wenn es niemand gefragt hat, etwa auf einen Befehl von außen
            let _ = d.shell.ed.docs.keep(0.0);
            d.shell.store(true);
            d.game.iter_mut().for_each(|s| s.store(true));
            if let Some(p) = d.next.take() {
                let words = [("--mute", self.o.mute), ("--validate", self.validate)];
                again::start(p, &words.iter().filter(|w| w.1).map(|w| w.0).collect::<Vec<_>>())?;
            }
            el.exit();
        }
        let due = self.panes.iter().map(|p| p.due).min().unwrap_or(now);
        el.set_control_flow(ControlFlow::WaitUntil(pace.next(now, self.last, due)));
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.desk.is_none()
            && self.front.is_none()
            && let Err(e) = self.open(el)
        {
            self.result = Err(e);
            el.exit();
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let Some(i) = self.panes.iter().position(|p| p.win.id() == id) else { return };
        let Some(d) = &mut self.desk else {
            if matches!(e, WindowEvent::CloseRequested) {
                // Mitten im Anlegen bliebe ein halber Ordner liegen
                self.leaving = self.front.as_ref().is_some_and(|f| f.page.creating());
                if !self.leaving {
                    el.exit();
                }
                return;
            }
            let p = &mut self.panes[i];
            if p.state.on_window_event(&p.win, &e).repaint {
                p.due = Instant::now();
            }
            return;
        };
        match &e {
            WindowEvent::CloseRequested if i == 0 => skald_editor::shell::quit(&mut d.shell.ed),
            WindowEvent::CloseRequested => {
                d.shell.close(i);
                d.gpu.wait_idle();
                self.panes.remove(i);
                return;
            }
            WindowEvent::Focused(false) => {
                self.pad.clear();
                d.shell.ed.play.captured &= d.shell.ed.play.screen.at != Some(i);
            }
            WindowEvent::ModifiersChanged(m) => self.pad.holds(m.state()),
            _ => {}
        }
        let play = &d.shell.ed.play;
        if play.captured && play.screen.at == Some(i) && self.pad.event(&e, &mut d.shell.ed.play.captured) {
            return;
        }
        let p = &mut self.panes[i];
        if p.state.on_window_event(&p.win, &e).repaint {
            p.due = Instant::now();
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        let at = self.panes.iter().position(|p| p.grabbed).unwrap_or(0);
        let (DeviceEvent::MouseMotion { delta }, Some(p), Some(d)) = (e, self.panes.get_mut(at), &self.desk) else {
            return;
        };
        if d.shell.ed.play.captured {
            self.pad.moved(delta);
        } else if p.state.on_mouse_motion(delta) && p.grabbed {
            p.due = Instant::now();
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.round(el) {
            // Etwa die Grafikkarte ist weg: Was offen ist, bietet der nächste Start wieder an
            self.desk.iter_mut().for_each(|d| drop(d.shell.ed.docs.keep(0.0)));
            self.result = Err(e);
            el.exit();
        }
    }
}
