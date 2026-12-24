//! Welche Eingaben in einem Bild an der Reihe sind: beim Server die der Gäste, überall die der Leute vor diesem
//! Bildschirm, und beim Mitspieler zuerst alles noch einmal, was der Server anders gerechnet hat.
use super::{
    super::{
        Net, Role,
        mates::{Hands, own_of},
        moment::moment,
        own::Pin,
    },
    Job, Settled, Todo,
};
use crate::world::World;
use skald_net::{bits::Reader, share::Press};

/// Ohne Antwort vom Server sammelt sich nichts ohne Ende an
const OPEN: usize = 240;

impl Net {
    pub(in crate::net) fn plan(&mut self, w: &mut World) {
        self.todo.clear();
        self.let_go(w);
        if w.dt > 0.0 {
            self.plan_guests(w);
        }
        let all = self.locals();
        // Mehrere vor einem Schirm: Jeder hat sein Gerät für sich
        w.desk.apart |= all.len() > 1 && all.iter().any(|(_, h)| h.device.is_some());
        for (k, hands) in all {
            self.plan_local(w, k, hands);
        }
    }
    fn plan_guests(&mut self, w: &mut World) {
        let here = self.locals();
        let Role::Serve(s) = &mut self.role else { return };
        let far = |k: &usize| !here.iter().any(|l| l.0 == *k);
        for (k, seat) in s.seats.iter_mut().enumerate().filter(|(k, s)| s.met && far(k)) {
            let before = self.todo.len();
            while let Some(p) = seat.queue.pop() {
                seat.saw(p.seen, self.stage.secs, p.secs());
                match self.players[k].as_ref().and_then(|p| p.figure) {
                    Some(ent) => {
                        self.todo.push_back(Todo::Walk(Job { player: k, ent, dt: p.secs(), press: p, again: false }))
                    }
                    None => self.players[k].iter_mut().for_each(|q| q.turn(p)),
                }
            }
            let Some(ent) = self.players[k].as_ref().and_then(|p| p.figure) else { continue };
            if self.todo.len() > before {
                continue;
            }
            if seat.queue.idle < 0.3 {
                w.hold(ent);
            } else {
                // Seit einer Weile nichts gehört: Er steht mit leeren Händen da, aber er fällt weiter
                let dt = Press::units(w.dt);
                let press = Press { dt, look: [0; 2], mv: [0; 2], down: 0, pull: [0; 4], wheel: 0, ..seat.queue.done };
                let dt = press.secs();
                self.todo.push_back(Todo::Walk(Job { player: k, ent, dt, press, again: false }));
            }
        }
    }
    /// Einer vor diesem Bildschirm
    fn plan_local(&mut self, w: &mut World, k: usize, hands: Hands) {
        let ease = (-10.0 * w.dt).exp();
        let settled = if self.leads() { None } else { self.settle(w, k) };
        let Some(figure) = self.players[k].as_ref().map(|p| p.figure) else { return };
        if let Some(e) = figure.and_then(|e| w.get_mut(e)) {
            e.char.iter_mut().for_each(|c| c.slip *= ease);
            e.body2.iter_mut().for_each(|b| b.ease(ease));
        }
        if let Some(v) = figure.and_then(|e| w.car_mut(e)) {
            v.ease(ease);
        }
        if let (Some((all, was)), Some(ent)) = (settled, figure) {
            let base = own_of(&mut self.role, &mut self.mates, self.me, k).and_then(|o| o.base);
            if let (Some(p), Some(b)) = (&mut self.players[k], base) {
                p.now = b;
            }
            let again = |p: Press| Todo::Walk(Job { player: k, ent, dt: p.secs(), press: p, again: true });
            self.todo.extend(all.into_iter().map(again));
            self.todo.push_back(Todo::Settled(k, was));
        }
        if w.dt <= 0.0 {
            return;
        }
        let mut p = hands.press(w);
        w.dt = p.secs();
        let shown = self.role.follow().map_or(0.0, |f| f.shown);
        if let Some(o) = own_of(&mut self.role, &mut self.mates, self.me, k) {
            o.count += 1;
            (p.n, p.seen) = (o.count, moment(shown));
            o.open.push_back(p);
            while o.open.len() > OPEN {
                o.open.pop_front();
            }
        }
        match figure {
            Some(ent) => self.todo.push_back(Todo::Walk(Job { player: k, ent, dt: p.secs(), press: p, again: false })),
            None => self.players[k].iter_mut().for_each(|q| q.turn(p)),
        }
    }
    /// Stimmt die eigene Figur noch mit dem Server überein? Sonst: welche Eingaben sie neu gehen muss
    fn settle(&mut self, w: &mut World, k: usize) -> Option<(Vec<Press>, Settled)> {
        let figure = self.players.get(k)?.as_ref()?.figure;
        let own = own_of(&mut self.role, &mut self.mates, self.me, k)?;
        own.turn_to(w, figure);
        let mine = own.pin.as_mut()?.1.take()?;
        let mut r = Reader::new(&mine);
        let n = r.get(32).ok()?;
        own.last = n;
        if !r.bit().ok()? {
            while own.open.front().is_some_and(|o| o.n <= n) {
                own.open.pop_front();
            }
            // Beim Server fährt es gerade niemand nach Eingaben
            own.turn_to(w, None);
            return None;
        }
        let ent = figure?;
        let pin = Pin::read(&mut r, &self.stage, ent).ok()?;
        // Ohne `net.move` weiß hier niemand, wohin es lenkt: Dann zeigt es, was der Server sagt
        if pin.needs_script() && !self.moves {
            return None;
        }
        own.settle(w, &mut self.stage, ent, n, &pin)
    }
}
