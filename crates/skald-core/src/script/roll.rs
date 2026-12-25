//! Ein Spiel im Modell `rollback`: feste Schritte, so viele wie nötig, und zurück, wenn eine angenommene Eingabe falsch
//! war. `net/roll` weiß, wer was drückte, hier wird gerechnet.
use super::{Game, SharedNet, fault::Faults, net::Heap};
use crate::{
    assets::Assets,
    input::Input,
    net::{Hush, Kept as Seats},
    world::{AudioCmd, Goto, Kept, Moment, Shown},
};
use anyhow::{Result, bail};
use skald_work::Instant;
use std::{collections::VecDeque, time::Duration};

/// Alle so viele Schritte wird ein Stand festgehalten, solange nicht alles feststeht
const EVERY: u32 = 3;
/// So lange darf ein Bild dauern, in dem jemand eine laufende Runde nachrechnet
const HURRY: Duration = Duration::from_millis(40);

/// Stand vor dem Schritt `at`
struct Stand {
    at: u32,
    world: Kept,
    heap: Heap,
    seats: Seats,
}
#[derive(Default)]
pub(super) struct Rolled {
    past: VecDeque<Stand>,
    /// Eingabe dieses Bildschirms je Schritt, damit Kamera und Menü beim zweiten Mal dasselbe tun
    inputs: VecDeque<(u32, Input)>,
    /// Was seit dem letzten Schritt gedrückt und gedreht wurde
    open: Input,
    /// Klänge, die schon zu hören waren
    heard: VecDeque<(u32, String)>,
    /// Gewünschter Szenenwechsel und sein Schritt. `true`: Er kam von außen, beim Nachrechnen wünscht ihn niemand mehr
    goto: Option<(u32, Goto, bool)>,
    before: Option<Moment>,
    shown: Option<Shown>,
}
/// Klänge, die beim zweiten Rechnen etwas anders klingen, sind trotzdem dieselben
fn key(c: &AudioCmd) -> String {
    match c {
        AudioCmd::Play { name, .. } => format!("play {name}"),
        AudioCmd::Loop { key, .. } => format!("loop {key}"),
        AudioCmd::Hit { what, surface, .. } => format!("hit {what} {surface}"),
        c => format!("{c:?}"),
    }
}
impl Rolled {
    fn add(&mut self, i: Input) {
        let o = &mut self.open;
        *o = Input { look: o.look + i.look, wheel: o.wheel + i.wheel, down: o.down | i.down, ..i };
    }
    /// Eingabe für den nächsten Schritt. Gedreht wird nur einmal
    fn take(&mut self, now: &Input, t: u32) -> Input {
        let next = Input { look: Default::default(), wheel: 0.0, ..now.clone() };
        let i = std::mem::replace(&mut self.open, next);
        self.inputs.push_back((t, i.clone()));
        while self.inputs.len() > 128 {
            self.inputs.pop_front();
        }
        i
    }
}
impl Game {
    /// Ein Bild
    pub(super) fn roll(&mut self, a: &Assets, input: Input, out: [u32; 2]) -> Result<()> {
        let n = self.net.clone().expect("only called with a net.toml");
        if let Some(s) = &mut self.rolled.shown {
            self.world.borrow_mut().settle_glide(s);
        }
        if self.world.borrow().base.is_none() {
            // Auch was mit den Zonen kam, gehört zum Anfang der Runde
            n.borrow_mut().stage.adopt(&mut self.world.borrow_mut());
            self.world.borrow_mut().begin_round();
        }
        let dt = input.dt.clamp(0.0, 0.25);
        self.rolled.add(input.clone());
        n.borrow_mut().hear_round(&self.world.borrow());
        // Was von außen kommt, gilt erst, wenn die Vergangenheit stimmt
        let told = std::mem::take(&mut n.borrow_mut().deeds);
        if let Some(g) = self.join_round(a, &n)? {
            return self.enter(a, g);
        }
        // Auch ein Szenenwechsel, den jemand zwischen zwei Bildern wollte, gehört zum nächsten Schritt
        if let Some(g) = self.world.borrow_mut().goto.take() {
            let t = n.borrow_mut().round().map_or(0, |r| r.roll.tick);
            self.rolled.goto.get_or_insert((t, g, true));
        }
        let mut wrong = Faults::default();
        wrong.note(self.correct(a, &n, out));
        n.borrow_mut().deeds = told;
        wrong.note(self.script.net_end(&n));
        let (count, hurry) = {
            let mut n = n.borrow_mut();
            let (now, rate) = (n.now, n.rules.desc.tick as f64);
            n.round().map_or((0, false), |r| r.due(dt, now, rate))
        };
        let (start, calm) = (Instant::now(), n.borrow().is_simulated());
        let mut marks = (vec![], vec![], false);
        for k in 0..count {
            // Nur eine gerechnete Leitung braucht jedes Mal gleich viele Schritte
            if hurry && if calm { k >= 120 } else { start.elapsed() > HURRY } {
                break;
            }
            let Some(t) = n.borrow_mut().round().filter(|r| r.roll.may_step()).map(|r| r.roll.tick) else { break };
            self.keep(&n, t)?;
            let i = self.rolled.take(&input, t);
            n.borrow_mut().press_step(&i, &self.world.borrow());
            if k + 1 == count {
                self.rolled.before = Some(self.world.borrow().moment());
            }
            let sounds = self.world.borrow().audio.len();
            wrong.note(self.roll_step(a, &n, t, i, out));
            let mut w = self.world.borrow_mut();
            self.rolled.heard.extend(w.audio[sounds..].iter().map(|c| (t, key(c))));
            marks.0.append(&mut w.stamps);
            marks.1.append(&mut w.drops);
            marks.2 |= w.cut;
            wrong.note(w.tend_zones(a, false));
            if let Some(r) = n.borrow_mut().round() {
                r.roll.decide();
            }
        }
        {
            let mut w = self.world.borrow_mut();
            (w.stamps, w.drops, w.cut) = marks;
        }
        n.borrow_mut().send_round();
        if let Some(g) = self.leave_round(&n) {
            wrong.note(self.enter(a, g));
            return wrong.end();
        }
        let part = n.borrow_mut().round().map_or(1.0, |r| r.part());
        if let Some(from) = &self.rolled.before {
            let s = self.world.borrow_mut().glide(from, part, self.rolled.shown.as_ref());
            self.rolled.shown = Some(s);
        }
        wrong.end()
    }
    fn roll_step(&mut self, a: &Assets, n: &SharedNet, t: u32, input: Input, out: [u32; 2]) -> Result<()> {
        let dt = 1.0 / n.borrow().rules.desc.tick as f32;
        {
            let mut w = self.world.borrow_mut();
            n.borrow_mut().check(&w, t);
            w.begin(Input { dt, ..input });
            w.ui.begin(out);
            w.pane_lines();
        }
        let mut wrong = Faults::default();
        wrong.note(self.script.net_turn(n, &self.world, t));
        wrong.note(self.script.tick(&self.world));
        wrong.note(self.script.net_end(n));
        self.world.borrow_mut().step();
        wrong.note(self.script.after(&self.world));
        let mut w = self.world.borrow_mut();
        n.borrow_mut().stage.adopt(&mut w);
        if let Some(g) = w.goto.take() {
            self.rolled.goto.get_or_insert((t, g, false));
        }
        if let Some(scene) = w.prepare.take() {
            drop(w);
            wrong.note(self.prepare(a, &scene, self.replay.seed));
        }
        wrong.end()
    }
    /// Stand festhalten, wenn der Schritt `t` mit etwas Angenommenem gerechnet wird
    fn keep(&mut self, n: &SharedNet, t: u32) -> Result<()> {
        let mut n = n.borrow_mut();
        let Some(r) = n.round() else { return Ok(()) };
        // Was sich gerade als falsch herausstellt, braucht seinen Stand noch
        let sure = r.roll.sure().min(r.roll.doubt().unwrap_or(u32::MAX));
        let firm = r.roll.firm(t);
        let past = &mut self.rolled.past;
        // Einer vor dem ersten unsicheren Schritt genügt
        while past.len() > 1 && past[1].at <= sure {
            past.pop_front();
        }
        if firm && sure >= t {
            past.clear();
            return Ok(());
        }
        if past.back().is_none_or(|p| t >= p.at + EVERY) {
            let world = self.world.borrow().keep();
            past.push_back(Stand { at: t, world, heap: self.script.net_heap()?, seats: n.keep() });
        }
        Ok(())
    }
    /// Zurück zum ersten falschen Schritt und von dort neu rechnen
    fn correct(&mut self, a: &Assets, n: &SharedNet, out: [u32; 2]) -> Result<()> {
        let (wrong, tick) = {
            let mut n = n.borrow_mut();
            let Some(r) = n.round() else { return Ok(()) };
            r.roll.decide();
            let Some(t) = r.roll.wrong() else { return Ok(()) };
            (t, r.roll.tick)
        };
        while self.rolled.past.len() > 1 && self.rolled.past.back().is_some_and(|p| p.at > wrong) {
            self.rolled.past.pop_back();
        }
        let Some(s) = self.rolled.past.back().filter(|p| p.at <= wrong) else {
            bail!("the input of step {wrong} came after that step was forgotten, please report this");
        };
        let from = s.at;
        let hush = {
            let (mut w, mut n) = (self.world.borrow_mut(), n.borrow_mut());
            let test = w.store.get("_test").cloned();
            w.go_back(&s.world);
            test.map(|t| w.store.insert("_test".into(), t));
            n.go_back(&s.seats);
            n.replaying = true;
            if let Some(r) = n.round() {
                r.again += tick - from;
            }
            Hush::begin(&mut w)
        };
        self.script.net_go_back(&s.heap)?;
        self.rolled.goto.take_if(|g| g.0 >= from && !g.2);
        let old: Vec<String> = {
            let k = self.rolled.heard.partition_point(|h| h.0 < from);
            self.rolled.heard.drain(k..).map(|h| h.1).collect()
        };
        let mut wrong = Faults::default();
        for t in from..tick {
            if t > from {
                wrong.note(self.keep(n, t));
            }
            let i = self.rolled.inputs.iter().find(|i| i.0 == t).map_or(Input::default(), |i| i.1.clone());
            if t + 1 == tick {
                self.rolled.before = Some(self.world.borrow().moment());
            }
            let sounds = self.world.borrow().audio.len();
            wrong.note(self.roll_step(a, n, t, i, out));
            let w = self.world.borrow();
            self.rolled.heard.extend(w.audio[sounds..].iter().map(|c| (t, key(c))));
        }
        n.borrow_mut().replaying = false;
        let mut old = old;
        let mut w = self.world.borrow_mut();
        // Nachholen, was beim ersten Mal nicht zu hören war
        let new = hush.new_sounds(&w).filter(|c| match old.iter().position(|o| *o == key(c)) {
            Some(k) => {
                old.swap_remove(k);
                false
            }
            None => !matches!(c, AudioCmd::Loop { .. }),
        });
        let new: Vec<_> = new.cloned().collect();
        hush.silence(&mut w);
        w.audio.extend(new);
        while self.rolled.heard.len() > 4096 {
            self.rolled.heard.pop_front();
        }
        wrong.end()
    }
    /// Gast: Die Szene des Gastgebers entsteht nebenher, hier geht es so lange weiter
    fn join_round(&mut self, a: &Assets, n: &SharedNet) -> Result<Option<Goto>> {
        let n = n.borrow();
        let Some(c) = n.coming() else { return Ok(None) };
        self.prepare(a, &c.scene, c.seed)?;
        let done = n.is_simulated() || self.is_prepared();
        Ok(done.then(|| Goto { scene: c.scene.clone(), seam: None, store: Some(c.store.clone()) }))
    }
    /// Die Szene wechselt, sobald feststeht, dass wirklich alle das wollten. Gästen sagt es der Gastgeber
    fn leave_round(&mut self, n: &SharedNet) -> Option<Goto> {
        let mut n = n.borrow_mut();
        let r = n.round()?;
        if r.is_guest() {
            self.rolled.goto = None;
            return None;
        }
        let sure = r.roll.sure();
        self.rolled.goto.take_if(|g| g.0 < sure).map(|g| Goto { seam: None, ..g.1 })
    }
}
