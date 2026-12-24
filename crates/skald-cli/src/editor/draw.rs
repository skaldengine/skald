//! Ein Bild des Editors: das Spiel mit der Oberfläche darüber, oder nur die Oberfläche.
use super::desk::Desk;
use crate::{engine::Eye, see::flat::owner};
use anyhow::Result;
use skald_core::input::Input;
use skald_editor::{
    paint::{Canvas, Drawing, Painter, Pictures, Top},
    profile::{Frame, Part, WAIT},
};
use skald_gpu::{Gpu, Swapchain};
use skald_render::show;
use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

/// Die Oberfläche in ihr Bild zeichnen und das ins Fenster bringen. Rückgabe: Das Fenster braucht neue Bilder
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
    /// Muss das Spiel in diesem Bild neu gezeichnet werden?
    fn moves(&mut self) -> bool {
        let l = &self.shell.ed.look;
        let shows = l.film.is_some() || l.stage.is_some();
        let film = if shows { self.shell.ed.sequence.time.to_bits() } else { 0 };
        let now = Some((l.view(), l.size, l.debug, film));
        if self.seen != now || l.pick.is_some() {
            self.busy = self.busy.max(40);
            self.seen = now;
        }
        let picking = self.game.as_ref().is_some_and(|s| s.e.r.picking());
        let run = self.busy > 0 || picking || self.shell.ed.prefs.realtime || self.shell.ed.play.on();
        self.busy = self.busy.saturating_sub(1);
        run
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
        // In 2D weiß die Grafikkarte nicht, wem ein Punkt gehört. Die Antwort kommt vom Prozessor, siehe unten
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
            // Texturen hängt nur ein neues Bild ein. Danach braucht es noch einige, bis Licht und Kanten ruhig sind
            if s.e.arriving() {
                self.busy = self.busy.max(20);
            }
            let c = ed.look.view();
            {
                let mut w = s.e.game.world.borrow_mut();
                // Zwischenszene: Bis das Bild gezeichnet ist, stehen alle auf ihren Plätzen darin
                let r = ed.look.stage.take().unwrap_or_default();
                self.stage.set(&mut w, r.fresh, &r.steps);
                ed.sequence.staged = (!r.steps.is_empty()).then(|| (ed.sequence.time, ed.docs.p.revision()));
                w.breathe(if ed.prefs.realtime { keys.dt } else { 0.0 });
                w.run_effects();
                // Was mit der Entfernung verschwindet, richtet sich nach dem Drehpunkt, nicht nach dem fernen Auge
                (w.cam.pos, w.cam.target) = (ed.look.cam.pos, ed.look.cam.pivot());
            }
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
        // Verlauf und Startseite bekommen ihr Bild, sobald Licht und Kanten ruhig sind
        self.snap.step(ed, s.e.r.picture(), self.busy == 0 && !playing)?;
        // Warten auf Karte und Bildschirm ist keine Arbeit
        ed.stats.wait_ms = self.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
        ed.stats.cpu_ms = (t.elapsed().as_secs_f32() * 1000.0 - ed.stats.wait_ms).max(0.0);
        self.profile();
        self.measure();
        Ok(stale)
    }
    /// Nur die Oberfläche neu, das Bild des Spiels steht
    pub(super) fn only_ui(&mut self, d: &Drawing, canvas: &mut Canvas, swap: Option<&Swapchain>) -> Result<bool> {
        let pictures = [self.game.as_ref().and_then(|s| s.e.r.picture()), self.studio.picture()];
        show_ui(&self.gpu, &self.painter, d, canvas, swap, pictures)
    }
    /// Für den Profiler jedes Bild, nur solange er zu sehen ist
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
        let part = |name: &str, ms: f32| Part { name: name.into(), depth: 0, ms };
        let st = &ed.stats;
        let step = if ed.play.on() { s.spent[0].min(st.cpu_ms) } else { 0.0 };
        let mut cpu = vec![part("interface", st.ui_ms), part("game", step), part("drawing", st.cpu_ms - step)];
        cpu.push(part(WAIT, st.wait_ms));
        cpu.retain(|p| p.ms > 0.0);
        let gpu = s.e.timings().into_iter().map(|(n, ms)| part(&n, ms)).collect();
        ed.profile.push(Frame { ms, cpu, gpu, gpu_ms: s.e.gpu_ms(), ..Default::default() });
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
        // Zeiten des Studios gehören nicht hierher
        if !self.drawing {
            (st.gpu_ms, st.scopes) = (s.e.gpu_ms(), s.e.timings());
        }
        let (used, all) = self.gpu.memory();
        st.memory = [used >> 20, all >> 20];
    }
}
