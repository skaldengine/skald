//! `skald edit` im Fenster: Ereignisse verteilen, Takt halten.
use super::{Opts, desk::Desk, input::Pad, windows::Pane};
use crate::boot;
use anyhow::Result;
use raw_window_handle::HasDisplayHandle;
use skald_core::files::Workspace;
use skald_core::input::Input;
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow},
    window::WindowId,
};

pub struct App {
    root: Workspace,
    game: String,
    validate: bool,
    o: Opts,
    panes: Vec<Pane>,
    desk: Option<Desk>,
    pad: Pad,
    last: Instant,
    pub result: Result<()>,
}
impl App {
    pub fn new(root: &Workspace, game: &str, validate: bool, o: Opts) -> Result<Self> {
        let (root, game) = (root.clone(), game.into());
        let (pad, last) = (Pad::default(), Instant::now());
        Ok(Self { root, game, validate, o, panes: vec![], desk: None, pad, last, result: Ok(()) })
    }
    fn open(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let gpu = boot::gpu(Some(el.display_handle()?.as_raw()), self.validate, &self.root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        self.desk = Some(Desk::new(gpu, &self.root, &self.game, &self.o, false)?);
        Ok(())
    }
    /// Zu jedem Fenster des Editors eines des Betriebssystems
    fn windows(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some(d) = &mut self.desk else { return Ok(()) };
        while self.panes.len() < d.shell.wins.len() {
            let w = &d.shell.wins[self.panes.len()];
            let title = if self.panes.is_empty() { title(d) } else { format!("{} – Skald", w.place.title) };
            self.panes.push(Pane::open(el, &d.gpu, &w.ctx, &w.place, &title)?);
        }
        while self.panes.len() > d.shell.wins.len() {
            d.gpu.wait_idle();
            self.panes.pop();
        }
        Ok(())
    }
    fn round(&mut self, el: &ActiveEventLoop) -> Result<()> {
        self.windows(el)?;
        let Some(d) = &mut self.desk else { return Ok(()) };
        d.pump(false)?;
        let now = Instant::now();
        let ed = &d.shell.ed;
        let alive = d.game.is_some() && (d.busy > 0 || ed.prefs.realtime || ed.play.on());
        let front = self.panes.iter().any(|p| p.win.has_focus());
        // Im Hintergrund soll der Editor nicht heizen
        let fps = if ed.play.on() {
            1000
        } else if front {
            ed.prefs.fps.max(10)
        } else {
            8
        };
        let least = Duration::from_secs_f32(1.0 / fps as f32);
        let due = alive && now - self.last >= least;
        for i in 0..self.panes.len() {
            let p = &mut self.panes[i];
            if !(i == 0 && due) && p.due > now {
                continue;
            }
            let Some(size) = p.fit()? else {
                p.due = now + Duration::from_millis(100);
                continue;
            };
            let mut keys = Input::default();
            if i == 0 {
                let scale = d.shell.wins[0].ctx.pixels_per_point();
                keys = self.pad.take((now - self.last).as_secs_f32(), d, scale)?;
                self.last = now;
            }
            let raw = p.input();
            let r = d.frame(i, raw, size, &mut p.canvas, Some(&p.swap), keys)?;
            p.stale |= r.stale;
            p.due = Instant::now() + r.again.min(Duration::from_secs(3600));
            p.state.handle_platform_output(&p.win, r.platform);
            p.grab(i == 0 && (d.shell.ed.look.flying || d.shell.ed.play.captured && !self.pad.cursor));
            if let Some(w) = d.shell.wins.get_mut(i) {
                p.place(&mut w.place);
            }
        }
        if let Some(p) = self.panes.first() {
            p.win.set_title(&title(d));
        }
        if d.quit {
            d.shell.store(true);
            el.exit();
        }
        // Befehle von außen kommen ohne Ereignis: oft genug nachsehen
        let soon = now + Duration::from_millis(12);
        let next = if alive { (self.last + least).min(soon) } else { soon };
        el.set_control_flow(ControlFlow::WaitUntil(next));
        Ok(())
    }
}
fn title(d: &Desk) -> String {
    format!("{} – {} – Skald", d.shell.ed.docs.scene, d.shell.ed.game)
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.desk.is_none()
            && let Err(e) = self.open(el)
        {
            self.result = Err(e);
            el.exit();
        }
    }
    fn window_event(&mut self, _: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let Some(i) = self.panes.iter().position(|p| p.win.id() == id) else { return };
        let Some(d) = &mut self.desk else { return };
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
                d.shell.ed.play.captured = false;
            }
            _ => {}
        }
        if i == 0 && d.shell.ed.play.captured && self.pad.event(&e, &mut d.shell.ed.play.captured) {
            return;
        }
        let p = &mut self.panes[i];
        if p.state.on_window_event(&p.win, &e).repaint {
            p.due = Instant::now();
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        let (DeviceEvent::MouseMotion { delta }, Some(p), Some(d)) = (e, self.panes.first_mut(), &self.desk) else {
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
            self.result = Err(e);
            el.exit();
        }
    }
}
