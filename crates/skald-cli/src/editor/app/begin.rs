use super::{
    super::{
        desk::Desk,
        windows::{Pane, screen},
    },
    App, HIDDEN,
};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_editor::{projects::Shelf, shell::bar::Press};
use std::time::{Duration, Instant};
use winit::event_loop::{ActiveEventLoop, ControlFlow};

impl App {
    pub(super) fn begin(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some(f) = &mut self.front else { return Ok(()) };
        if self.panes.is_empty() {
            let k = screen(el, None).map_or(1.0, |m| m.scale_factor());
            let mut place = f.page.place.clone();
            place.size = place.size.map(|s| (s as f64 * k) as u32);
            self.panes.push(Pane::open(el, &self.bell, &f.gpu, &f.page.ctx, &place, "Skald")?);
        }
        let (p, now) = (&mut self.panes[0], Instant::now());
        if self.watch.news(false) | p.stirred() {
            p.due = p.due.min(now);
        }
        if p.due <= now {
            match p.fit()? {
                None => p.due = now + HIDDEN,
                Some(size) => {
                    p.before(&mut f.page.bar);
                    let raw = p.input();
                    let r = f.frame(raw, size, &mut p.canvas, Some(&p.swap))?;
                    p.stale |= r.stale;
                    p.due = Instant::now() + r.again.min(Duration::from_secs(3600));
                    p.state.handle_platform_output(&p.win, r.platform);
                    p.after(&mut f.page.bar);
                }
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(p.due));
        if f.page.bar.press.take() == Some(Press::Close) {
            return self.turn_away(el);
        }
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
            Err(e) => {
                log::error!("{e:#}");
                f.page.problem = Some(format!("{game} could not be opened: {e:#}"));
                p.due = Instant::now();
            }
        }
        Ok(())
    }
    pub(super) fn turn_away(&mut self, el: &ActiveEventLoop) -> Result<()> {
        self.leaving = self.front.as_ref().is_some_and(|f| f.page.creating());
        if !self.leaving {
            el.exit();
        }
        Ok(())
    }
}
