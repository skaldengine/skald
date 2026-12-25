//! Szene wechseln, neu aufbauen, spielen und danach genau zum Stand davor zurück.
use super::{
    desk::{Desk, live},
    rewind::Rewind,
    sound,
};
use crate::{engine::Engine, session::Session};
use anyhow::Result;
use skald_core::{assets::Assets, input::Input, script::Game, tick::Stage, world::World};
use skald_editor::{
    Cx, Editor,
    play::{Mode, Start},
    toast::Tone,
    together,
    viewport::Cam,
};
use skald_gpu::Swapchain;
use skald_render::Overlay;
use std::{mem::take, path::PathBuf};

impl Desk {
    /// Fehler gehören in die Konsole und als Hinweis ins Bild, der alte Stand bleibt
    pub(super) fn tell(&mut self, r: Result<()>) -> bool {
        if let Err(e) = &r {
            log::error!("{e:#}");
            self.shell.ed.toasts.add(Tone::Bad, format!("{e:#}"));
        }
        r.is_ok()
    }
    pub(super) fn open(&mut self, scene: &str) {
        // Die bisherige muss nur nachholen, was sie versäumt hat, wenn sie stehen bleibt
        let missed = take(&mut self.missed);
        self.stop();
        let Some(s) = &mut self.game else { return };
        let old = self.shell.ed.docs.scene.clone();
        let mut r = self.shell.ed.docs.open(scene);
        self.shell.ed.docs.p.publish(&s.e.a);
        r = r.and_then(|_| still(s, scene));
        if !self.tell(r) {
            // Im Bild steht weiter die alte Welt: Baum und Eigenschaften dürfen nicht schon die neue meinen
            if self.shell.ed.docs.scene != old
                && let Err(e) = self.shell.ed.docs.open(&old)
            {
                log::error!("{e:#}");
            }
            if missed {
                self.rebuild();
            }
            return;
        }
        opened(&mut self.shell.ed, &self.game.as_ref().unwrap().e.game.world.borrow());
    }
    pub(super) fn rebuild(&mut self) {
        self.missed = self.shell.ed.play.on();
        if self.together.is_some() {
            if let Some(s) = &self.game {
                self.shell.ed.docs.p.publish(&s.e.a);
            }
            return self.round_again();
        }
        let scene = self.shell.ed.docs.scene.clone();
        if self.parked.is_none()
            && let Some(s) = &mut self.game
        {
            self.shell.ed.docs.p.publish(&s.e.a);
            let r = still(s, &scene);
            if self.tell(r) {
                self.shell.ed.enter_world(&self.game.as_ref().unwrap().e.game.world.borrow());
                self.shell.ed.problem = None;
            }
        }
    }
    /// Dateien sind anders. Was in `own` steht, führt der Editor selbst nach, auch Bilder in 2D, deren Text bei ihm offen
    /// ist. Für alles andere entsteht die Welt neu, beim Spielen erst danach: Das laufende Spiel baut der Dev-Modus
    pub(super) fn changed(&mut self) {
        let (files, remade) = (take(&mut self.dev.changed), take(&mut self.dev.remade));
        self.shell.ed.disk_changed();
        if files.iter().any(|p| self.dev.is_art(p) || self.dev.is_shader(p)) {
            self.studio.outdated();
        }
        let inside = |p: &PathBuf, d: &str| self.dev.within(p).is_some_and(|r| r.starts_with(d));
        let own = |p: &PathBuf| {
            ["scenes", "prefabs", "materials", "materials.toml", "cutscenes", "lands", "tracks", "effects", "shaders"]
                .into_iter()
                .any(|d| inside(p, d))
        };
        if files.iter().any(|p| inside(p, "shaders")) {
            self.shell.ed.shaders.proof.touch();
        }
        if let Some(s) = self.game.as_ref().filter(|_| files.iter().any(|p| inside(p, "effects")))
            && let Err(e) = s.e.game.world.borrow_mut().know_effects(&s.e.a)
        {
            log::error!("{e:#}");
        }
        let (docs, play) = (&self.shell.ed.docs.p, self.shell.ed.play.on());
        let picture = |p: &PathBuf| {
            let rel = p.strip_prefix(docs.game()).ok().map(|r| r.to_string_lossy().replace('\\', "/"));
            rel.is_some_and(|r| {
                (r.starts_with("sprites/") || !play && r.starts_with("tiles/")) && docs.root(&r).is_some()
            })
        };
        // Ein Modell kommt erst mit seinen neuen Maßen, eine Textur nur auf die Karte
        let mut other = files.iter().filter(|p| !own(p) && !self.dev.is_art(p) && !picture(p)).peekable();
        if self.dev.still && (remade || other.peek().is_some()) {
            self.rebuild();
        } else if remade || other.any(|p| !p.extension().is_some_and(|x| x == "luau" || x == "talk")) {
            // In der bearbeiteten Welt läuft kein Skript, und niemand spricht
            self.missed = true;
        }
        self.busy = 60;
    }
    /// Nachladen, was der geänderte Text braucht
    pub(super) fn supply(&mut self, f: impl FnOnce(&mut Engine) -> Result<()>) {
        if let Some(s) = &mut self.game {
            let r = f(&mut s.e);
            self.tell(r);
        }
    }
    pub(super) fn play(&mut self, from: Start) {
        let scene = self.shell.ed.docs.scene.clone();
        let idle = self.parked.is_none() && self.together.is_none();
        let Some(s) = self.game.as_mut().filter(|_| idle) else { return };
        self.shell.ed.docs.p.publish(&s.e.a);
        self.shell.ed.before_play(&s.e.game.world.borrow());
        // Von der Kamera aus spielt man allein
        let wish = (from == Start::Scene)
            .then(|| together::wish(&mut Cx { ed: &mut self.shell.ed, live: Some(live(s)) }))
            .flatten();
        // Tasten und Optionen können sich seit dem letzten Mal geändert haben
        let own = s.e.a.desk.settings.again(&s.e.a).map(|n| s.e.a.desk.settings = n);
        let r = if let Some(w) = wish {
            own.and_then(|_| self.round(w))
        } else {
            let own = own.and_then(|_| know(s, &scene));
            own.and_then(|_| begun(&self.shell.ed, &s.e.a, from)).and_then(|g| {
                self.parked = Some(s.e.exchange(g)?);
                Ok(())
            })
        };
        if !self.tell(r) {
            return;
        }
        let s = self.game.as_mut().unwrap();
        if !self.mute && s.e.audio.is_none() {
            s.e.audio = sound::open(s);
        }
        (s.paused, s.error) = (false, None);
        // Eine Runde baut der Editor selbst neu auf
        self.dev.still = self.together.is_some();
        playing(&mut self.shell.ed, &s.e.game.world.borrow(), from);
        self.rewind = Rewind::default();
    }
    /// Nur im laufenden Spiel, nie in der stillen Szene
    pub(super) fn code(&mut self, code: &str) {
        if let Some(s) = self.game.as_mut().filter(|_| self.shell.ed.play.on()) {
            s.e.a.unsaved.replace(self.shell.ed.docs.p.unsaved());
            let r = s.e.game.eval(code).map(drop);
            self.tell(r);
        }
    }
    pub(super) fn pause(&mut self, on: bool) {
        paused(&mut self.shell.ed, on);
    }
    pub(super) fn stop(&mut self) {
        let (true, Some(s)) = (self.shell.ed.play.on(), &mut self.game) else { return };
        let r = match (self.together.take(), self.parked.take()) {
            (Some(t), _) => t.leave(s),
            (_, Some(old)) => s.e.exchange(old).map(drop),
            _ => Ok(()),
        };
        self.shell.ed.together.round = None;
        (s.error, s.paused) = (None, true);
        s.e.audio = None;
        self.tell(r);
        stopped(&mut self.shell.ed, &self.game.as_ref().unwrap().e.game.world.borrow());
        self.dev.still = true;
        (self.steps, self.rewind) = (0, Rewind::default());
        if take(&mut self.missed) {
            self.rebuild();
        }
    }
}
pub(super) fn opened(ed: &mut Editor, w: &World) {
    let scene = ed.docs.scene.clone();
    ed.enter_world(w);
    ed.look.enter(&scene, w);
    let _ = skald_editor::files::write(&ed.dir().join("scene.txt"), scene.as_bytes());
}
pub(super) fn begun(ed: &Editor, a: &Assets, from: Start) -> Result<Game> {
    let mut g = Game::new(a, &ed.docs.scene, Default::default())?;
    if from == Start::Camera {
        hero_to(&mut g, &ed.look.cam)?;
    }
    if let Some(b) = &ed.bots.watch {
        g.set_bot(a, Some(b))?;
    }
    Ok(g)
}
pub(super) fn playing(ed: &mut Editor, w: &World, from: Start) {
    ed.enter_play(w);
    ed.play.steps = ed.docs.p.steps().1;
    let alone = ed.bots.watch.is_none();
    let p = &mut ed.play;
    (p.mode, p.start, p.captured, p.error) = (Mode::Running, from, alone, None);
}
pub(super) fn paused(ed: &mut Editor, on: bool) {
    let p = &mut ed.play;
    if p.on() {
        p.mode = if on { Mode::Paused } else { Mode::Running };
        (p.again, p.captured) = (false, p.captured && !on);
    }
}
pub(super) fn stopped(ed: &mut Editor, w: &World) {
    ed.back_to_edit(w);
    // Verwerfen geht nur bis dorthin, wo jemand anders eine Datei geändert hat: Dessen Arbeit nimmt niemand zurück
    let (steps, now) = ed.docs.p.steps();
    let own = steps[ed.play.steps.min(now)..now].iter().rev().take_while(|s| !s.1).count();
    (ed.play.fresh, ed.play.last) = (own, ed.docs.p.step_id());
    ed.bots.watch = None;
    let p = &mut ed.play;
    (p.mode, p.captured, p.again, p.error, p.time) = (Mode::Edit, false, false, None, 0.0);
}
pub(super) fn pose(ed: &mut Editor, stage: &mut Stage, w: &mut World, dt: f32) {
    // Zwischenszene: Bis das Bild gezeichnet ist, stehen alle auf ihren Plätzen darin
    let r = ed.look.stage.take().unwrap_or_default();
    stage.set(w, r.fresh, &r.steps);
    ed.sequence.staged = (!r.steps.is_empty()).then(|| (ed.sequence.time, ed.docs.p.revision()));
    w.breathe(if ed.prefs.realtime { dt } else { 0.0 });
    w.run_effects();
    // Was mit der Entfernung verschwindet, richtet sich nach dem Drehpunkt, nicht nach dem fernen Auge
    (w.cam.pos, w.cam.target) = (ed.look.cam.pos, ed.look.cam.pivot());
}
fn still(s: &mut Session, scene: &str) -> Result<()> {
    know(s, scene)?;
    let w = Game::world(&s.e.a, scene)?;
    s.e.replace(Game::still(&s.e.a, w)?)
}
/// Was seit dem Start in die Szene kam, kennt das Spiel nur in Teilen, etwa ein Modell ohne seine Bruchstücke
pub(super) fn know(s: &mut Session, scene: &str) -> Result<()> {
    let need = s.e.a.needs(Some(scene))?;
    s.e.know(&need.models)
}
/// Die Spielfigur dorthin, wo die Kamera steht: auf den Boden darunter. Als Luau, damit die Aufzeichnung davon weiß
fn hero_to(g: &mut Game, c: &Cam) -> Result<()> {
    let code = {
        let w = g.world.borrow();
        let hero = |e: &&skald_core::world::Entity| e.char.is_some() && !e.name.is_empty();
        let named = |n: &str| w.entities.iter().filter(hero).find(|e| e.name == n);
        let Some(e) = named("held").or_else(|| w.entities.iter().find(hero)) else { return Ok(()) };
        let y = w.below(c.pos.x, c.pos.z, c.pos.y).y;
        format!("world:find({:?}):teleport(v3({}, {y}, {}), {})", e.name, c.pos.x, c.pos.z, c.yaw)
    };
    g.eval(&code).map(drop)
}

/// Ein Bild des laufenden Spiels
pub(super) fn frame(
    s: &mut Session,
    ed: &mut Editor,
    keys: Input,
    (steps, rewind): (&mut u32, &mut Rewind),
    swap: Option<&Swapchain>,
    top: &mut dyn Overlay,
) -> Result<bool> {
    let step = *steps > 0;
    *steps = steps.saturating_sub(1);
    let input = if step { Input { dt: 1.0 / 60.0, ..Default::default() } } else { keys };
    let input = rewind.step(s, ed, input, step)?;
    s.paused = ed.play.winding.is_some() || (ed.play.mode == Mode::Paused && !step);
    // Was der Dev-Modus sonst ins Bild schreibt, zeigt hier der Editor
    if let Some((n, _)) = s.note.take() {
        ed.toasts.add(Tone::Agent, n);
    }
    if let Some(b) = s.banner.take() {
        ed.toasts.add(Tone::Bad, b);
    }
    let r = s.frame_with(input, swap, Some(top))?;
    let p = &mut ed.play;
    p.time = s.e.game.world.borrow().time as f32;
    p.captured &= s.error.is_none();
    p.error.clone_from(&s.error);
    Ok(r)
}
