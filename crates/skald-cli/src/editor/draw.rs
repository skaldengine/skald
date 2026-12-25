use super::{desk::Desk, pace::moves, play::pose};
use crate::{engine::Eye, see::flat::owner};
use anyhow::Result;
use skald_core::input::Input;
use skald_editor::{
    paint::{Canvas, Drawing, Painter, Pictures, Top},
    profile::{Pass, WAIT, simple},
};
use skald_gpu::{FRAMES, Gpu, Swapchain};
use skald_render::show;
use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

pub(super) fn show_ui(
    gpu: &Arc<Gpu>,
    painter: &Painter,
    d: &Drawing,
    canvas: &mut Canvas,
    swap: Option<&Swapchain>,
    pictures: Pictures,
) -> Result<bool> {
    let cmd = gpu.begin()?;
    painter.draw(&cmd, canvas, d, pictures)?;
    let Some(s) = swap else { return gpu.submit(cmd, None) };
    let Some(shot) = s.acquire()? else {
        gpu.submit(cmd, None)?;
        return Ok(true);
    };
    show(&cmd, canvas.image()?, &s.images[shot.image as usize]);
    gpu.submit(cmd, Some((s, &[shot])))
}
impl Desk {
    fn moves(&mut self) -> bool {
        let picking = self.game.as_ref().is_some_and(|s| s.e.r.picking());
        moves(&self.shell.ed, &mut self.busy, &mut self.seen, picking)
    }
    pub(super) fn draw(
        &mut self,
        d: &Drawing,
        canvas: &mut Canvas,
        swap: Option<&Swapchain>,
        keys: Input,
    ) -> Result<bool> {
        let ready = self.game.is_some() && self.shell.ed.look.size != [0; 2];
        if !ready || !self.moves() {
            return self.only_ui(d, canvas, swap);
        }
        let ed = &mut self.shell.ed;
        let s = self.game.as_mut().unwrap();
        s.e.size = ed.look.size;
        let playing = ed.play.on();
        let mut edit = if playing { None } else { Some(ed.edit_view()) };
        let ask = edit.as_mut().filter(|_| ed.look.flat).and_then(|e| e.pick.take());
        let film = ed.look.film.clone().filter(|_| !playing);
        let clear_air = ed.look.side.is_some() && film.is_none() && !playing;
        let preview = self.studio.picture();
        let mut top = Top { painter: &self.painter, canvas, drawing: d, preview, edit, film, clear_air };
        let t = Instant::now();
        let stale = if let Some(t) = &mut self.together {
            t.frame(s, ed, keys, &mut self.steps, swap, &mut top)?
        } else if playing {
            super::play::frame(s, ed, keys, (&mut self.steps, &mut self.rewind), swap, &mut top)?
        } else {
            if !s.e.arrive(Duration::from_millis(8))? {
                self.busy = self.busy.max(40);
            }
            if s.e.arriving() {
                self.busy = self.busy.max(20);
            }
            let c = ed.look.view();
            pose(ed, &mut self.stage, &mut s.e.game.world.borrow_mut(), keys.dt);
            let target = Some(c.pos + c.forward() * c.dist);
            let eye = Eye { pos: Some(c.pos), target, fov: Some(c.fov), debug: ed.look.debug };
            let done = s.e.draw_with(swap, &eye, Some(&mut top));
            self.stage.strike(&mut s.e.game.world.borrow_mut());
            done?
        };
        let flat = ask.and_then(|p| Some((p, s.e.flat.as_ref()?)));
        if let Some(p) = flat.map(|(p, (cam, v))| owner::pick(v, cam, p, s.e.size)).or_else(|| s.e.r.picked()) {
            ed.picked(p, &s.e.game.world.borrow());
        }
        self.snap.step(ed, s.e.r.picture(), self.busy == 0 && !playing)?;
        ed.stats.wait_ms = self.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
        ed.stats.cpu_ms = (t.elapsed().as_secs_f32() * 1000.0 - ed.stats.wait_ms).max(0.0);
        self.profile();
        self.measure();
        Ok(stale)
    }
    pub(super) fn only_ui(&mut self, d: &Drawing, canvas: &mut Canvas, swap: Option<&Swapchain>) -> Result<bool> {
        let pictures = [self.game.as_ref().and_then(|s| s.e.r.picture()), self.studio.picture()];
        show_ui(&self.gpu, &self.painter, d, canvas, swap, pictures)
    }
    fn profile(&mut self) {
        let (ed, Some(s)) = (&mut self.shell.ed, &self.game) else { return };
        let ms = self.last.elapsed().as_secs_f32() * 1000.0;
        self.last = Instant::now();
        if ed.sound.wants() {
            let w = s.e.game.world.borrow();
            ed.sound.now = s.e.audio.as_ref().map(|a| a.state(&w, 0));
        }
        if !ed.profile.wants() || self.drawing {
            return;
        }
        if let (Some(r), true) = (&s.record, self.parked.is_some()) {
            return ed.profile.follow(&r.tape, FRAMES);
        }
        let st = &ed.stats;
        let step = if ed.play.on() { s.spent[0].min(st.cpu_ms) } else { 0.0 };
        let mut parts = vec![("interface", st.ui_ms), ("step", step), ("drawing", st.cpu_ms - step)];
        parts.push((WAIT, st.wait_ms));
        parts.retain(|p| p.1 > 0.0);
        let passes = s.e.timings().into_iter().map(|(n, ms)| Pass { name: skald_work::name(&n), ms }).collect();
        ed.profile.push(simple(ms, &parts, passes, s.e.gpu_ms()));
    }
    fn measure(&mut self) {
        let Some(s) = &self.game else { return };
        self.frames.0 += 1;
        let t = self.frames.1.elapsed().as_secs_f32();
        if t < 0.5 {
            return;
        }
        let st = &mut self.shell.ed.stats;
        st.fps = self.frames.0 as f32 / t;
        self.frames = (0, Instant::now());
        if !self.drawing {
            (st.gpu_ms, st.scopes) = (s.e.gpu_ms(), s.e.timings());
        }
        let (used, all) = self.gpu.memory();
        st.memory = [used >> 20, all >> 20];
    }
}
