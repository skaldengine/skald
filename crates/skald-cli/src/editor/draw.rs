//! Ein Bild des Editors: das Spiel mit der Oberfläche darüber, oder nur die Oberfläche.
use super::{desk::Desk, play::pose};
use crate::{
    engine::{Beside, Eye},
    see::flat::owner,
};
use anyhow::Result;
use skald_core::input::Input;
use skald_editor::{
    Editor,
    paint::{Canvas, Drawing, Painter, Pictures, Sight, Top},
    profile::{Frame, Part, WAIT},
};
use skald_gpu::{Gpu, Swapchain};
use skald_render::{Overlay, PRESETS, Pick, show};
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
fn eye(ed: &Editor) -> Eye {
    let c = ed.look.view();
    Eye { pos: Some(c.pos), target: Some(c.pos + c.forward() * c.dist), fov: Some(c.fov), debug: ed.look.debug }
}
fn sight(ed: &mut Editor) -> (Sight, Option<Pick>) {
    let mut edit = ed.edit_view();
    // In 2D weiß die Grafikkarte nicht, wem ein Punkt gehört. Die Antwort kommt vom Prozessor, siehe unten
    let ask = if ed.look.flat { edit.pick.take() } else { None };
    let bare = ed.play.on();
    let film = ed.look.film.clone().filter(|_| !bare);
    let clear_air = ed.look.side.is_some() && film.is_none();
    (Sight { edit: Some(edit), film, clear_air, bare }, ask)
}
impl Desk {
    pub(super) fn draw(
        &mut self,
        d: &Drawing,
        canvas: &mut Canvas,
        swap: Option<&Swapchain>,
        keys: Input,
    ) -> Result<bool> {
        self.fresh = false;
        let Some(s) = &mut self.game else { return self.only_ui(d, canvas, swap) };
        let ed = &mut self.shell.ed;
        let (on, begun) = (ed.play.on(), Instant::now());
        let picking = s.e.r.picking() || s.e.r.aside_picking();
        let turn = self.views.turn(ed, picking, s.e.a.desk.settings.base() == PRESETS[0]);
        let [shown, hidden] = [(ed.look.at, ed.look.size), (ed.play.screen.at, ed.play.screen.size)];
        let (main, beside) = if on { (hidden, shown) } else { (shown, hidden) };
        let (first, mut second) = if on { (turn.game, turn.scene) } else { (turn.scene, turn.game) };
        if beside.0.is_none() {
            s.e.r.rest_aside();
        }
        if first || second {
            s.e.r.make_due(!first)?;
        }
        if !self.views.stays(on, beside.0.is_some()) || first && !s.e.r.is_due(true) {
            if second {
                self.views.owe(!on as usize);
            }
            second = false;
        }
        if !first && !second && !(on && turn.goes) {
            return self.only_ui(d, canvas, swap);
        }
        s.e.size = [main.1, beside.1, s.e.size].into_iter().find(|z| *z != [0; 2]).unwrap_or(s.e.size);
        let looks = if on { second } else { first };
        let (mut scene, ask) = if looks { sight(ed) } else { Default::default() };
        let mut game = Sight::default();
        let (own, other) = if on { (&mut game, &mut scene) } else { (&mut scene, &mut game) };
        let start = s.e.game.world.borrow().first_camera();
        if first && second {
            s.e.second.follows = Some(if on { ed.look.view().pos } else { start.pos });
        }
        let window = swap.filter(|_| !second);
        let mut top;
        let over: Option<&mut dyn Overlay> = if !first {
            None
        } else if second {
            Some(own)
        } else {
            let (painter, preview) = (&self.painter, self.studio.picture());
            top = Top { painter, canvas: &mut *canvas, drawing: d, preview, sight: own, plays: on };
            Some(&mut top)
        };
        let mut stale = if let Some(t) = &mut self.together {
            t.frame(s, ed, keys, &mut self.steps, window, over)?
        } else if on {
            super::play::frame(s, ed, keys, (&mut self.steps, &mut self.rewind), window, over)?
        } else {
            if !s.e.arrive(Duration::from_millis(8))? {
                self.views.stir(40);
            }
            // Texturen hängt nur ein neues Bild ein. Danach braucht es noch einige, bis Licht und Kanten ruhig sind
            if s.e.arriving() {
                self.views.stir(20);
            }
            pose(ed, &mut self.stage, &mut s.e.game.world.borrow_mut(), keys.dt);
            let done = over.map_or(Ok(false), |o| s.e.draw_with(window, &eye(ed), Some(o)));
            self.stage.strike(&mut s.e.game.world.borrow_mut());
            done?
        };
        if second {
            let b = Beside { size: beside.1, same: first, cam: (!on).then_some(start) };
            s.e.draw_beside(&if on { eye(ed) } else { Eye::default() }, &b, other)?;
        } else if !first {
            s.e.unseen();
        }
        self.fresh = first || second;
        let flat = if on { &s.e.second.flat } else { &s.e.flat };
        let flat = ask.and_then(|p| Some((p, flat.as_ref()?)));
        let hit = flat.map(|(p, (cam, v))| owner::pick(v, cam, p, ed.look.size));
        if let Some(p) = hit.or_else(|| if on { s.e.r.aside_picked() } else { s.e.r.picked() }) {
            ed.picked(p, &s.e.game.world.borrow());
        }
        // Verlauf und Startseite bekommen ihr Bild, sobald Licht und Kanten ruhig sind
        self.snap.step(ed, s.e.r.picture(), self.views.left() == 0 && turn.scene && !on)?;
        // Warten auf Karte und Bildschirm ist keine Arbeit
        ed.stats.wait_ms = self.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
        ed.stats.cpu_ms = (begun.elapsed().as_secs_f32() * 1000.0 - ed.stats.wait_ms).max(0.0);
        self.profile();
        self.measure();
        if !first || second {
            stale |= self.only_ui(d, canvas, swap)?;
        }
        Ok(stale)
    }
    /// Nur die Oberfläche neu, das Bild des Spiels steht
    pub(super) fn only_ui(&mut self, d: &Drawing, canvas: &mut Canvas, swap: Option<&Swapchain>) -> Result<bool> {
        let r = self.game.as_ref().map(|s| &s.e.r);
        let own = r.and_then(|r| r.picture());
        let other = r.and_then(|r| r.aside_picture()).or(own);
        let [scene, game] = if self.shell.ed.play.on() { [other, own] } else { [own, other] };
        show_ui(&self.gpu, &self.painter, d, canvas, swap, [scene, game, self.studio.picture()])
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
