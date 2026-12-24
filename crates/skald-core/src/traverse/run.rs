//! Ein Schritt der Fortbewegung: der Zustand bewegt die Figur, entscheidet, womit es weitergeht, und sagt, welche Haltung
//! dazu gehört.
use super::{
    Frame, Go, Mode, Travel, clips,
    ctx::{self, Ctx, Me},
    hang,
};
use crate::anim::Hold;
use glam::{Quat, Vec3};

impl Travel {
    /// Ein Bild. `me` geht hinein und kommt am neuen Ort heraus
    pub(super) fn run(&mut self, me: &mut Me, cx: &Ctx) -> Frame {
        self.cool -= cx.dt;
        self.held += cx.dt;
        self.limbs.run(cx);
        let walked = !self.attached();
        if walked {
            self.held = 0.0;
        }
        let f = self.step(me, cx);
        if walked && self.attached() {
            // Vom Boden weg: der neue Zustand bewegt sie schon in diesem Bild
            return Frame { cut: true, ..self.step(me, &Ctx { new: true, ..*cx }) };
        }
        f
    }
    fn step(&mut self, me: &mut Me, cx: &Ctx) -> Frame {
        let ask = self.ask;
        let was = self.mode.name();
        let mut f = Frame {
            hold: None,
            clip: "",
            take: None,
            pace: 1.0,
            afloat: 0.0,
            placed: false,
            launch: None,
            pull: None,
            cut: std::mem::take(&mut self.fresh),
        };
        let before = me.vel;
        let (body, mut go) = match &mut self.mode {
            Mode::Foot => (None, self.on_foot(me, cx, &mut f)),
            Mode::Way(w) => {
                f.clip = w.clip;
                f.pace = clips::find(&self.clips, w.clip).map_or(1.0, |c| c.len / w.len());
                let (b, then) = w.run(me, &mut self.limbs, cx);
                if let Some(t) = &w.take {
                    let (at, pace) = t.now(w.t, w.len(), cx.dt);
                    (f.take, f.pace) = (Some((t.clip.clone(), at)), pace);
                }
                (Some((b, 25.0)), then.map(|t| t.go(me, cx)))
            }
            Mode::Hang(h) => {
                let (b, go) = h.run(me, &mut self.limbs, &ask, cx);
                f.clip = if h.braced { "tr_hang" } else { "tr_dangle" };
                (Some((b, 38.0)), go)
            }
            Mode::Wall(w) => {
                f.clip = "tr_climb";
                let (b, go) = w.run(me, &mut self.limbs, &ask, cx);
                (Some((b, 25.0)), go)
            }
            Mode::Ladder(r) => {
                f.clip = "tr_climb";
                let (b, go) = r.run(me, &mut self.limbs, &ask, cx);
                (Some((b, 10.0)), go)
            }
            Mode::Rope(r) => {
                f.clip = r.clip();
                let (b, go) = r.run(me, &mut self.limbs, &ask, cx);
                f.pull = r.load(me.id);
                (Some((b, 40.0)), go)
            }
            Mode::Swim(s) => {
                let (b, go) = s.run(me, &ask, cx);
                (f.clip, f.pace) = s.look();
                f.afloat = clips::afloat(f.clip);
                if self.limbs.0.iter().any(|l| l.goal().w > 0.0) {
                    self.limbs.free(0.2);
                }
                (Some((b, 62.0)), go)
            }
            Mode::Squeeze(q) => {
                (f.clip, f.placed) = ("tr_squeeze", true);
                self.out = q.dir();
                (None, q.run(me, &mut self.limbs, &ask, cx))
            }
        };
        f.hold = match body {
            Some((b, point)) => {
                let (rock, floor) = (self.mode.rock().near(me, cx), self.mode.floor());
                Some(Hold { rock, floor, ..self.limbs.hold(b, point) })
            }
            None if self.attached() => {
                let rock = self.mode.rock().near(me, cx);
                Some(Hold { walks: true, rock, ..self.limbs.hold(Quat::IDENTITY, 0.0) })
            }
            None => None,
        };
        if let Some(Go::Jump(v) | Go::Fall(v)) = &mut go {
            *v += self.mode.ride(me.pos, cx);
        }
        if let Some(b) = f.hold.filter(|h| !h.walks) {
            self.out = b.body * Vec3::Z;
        }
        if let Some(go) = go {
            f.launch = self.follow(go);
            (f.hold, f.placed) = (f.hold.filter(|_| self.attached()), f.placed && self.attached());
        }
        let now = self.mode.name();
        if now != was {
            (self.fresh, f.cut) = (self.attached(), f.cut || !self.attached());
            self.tell(now, 0.0, before.length());
        }
        f
    }
    /// Neuen Zustand annehmen. Gibt die Geschwindigkeit zurück, wenn sie jetzt frei ist.
    pub(super) fn follow(&mut self, go: Go) -> Option<Vec3> {
        let (mode, out) = match go {
            Go::Walk(v) => (Mode::Foot, Some(v)),
            Go::Fall(v) | Go::Jump(v) => {
                (self.flight, self.cool) = (Some(ctx::level(v)), 0.32);
                (Mode::Foot, Some(v + Vec3::Y * 1e-3))
            }
            Go::Way(w) => (Mode::Way(self.choice.dress(w, &self.clips)), None),
            Go::Hang(l) => (Mode::Hang(hang::Hang::new(l)), None),
            Go::Wall(w) => (Mode::Wall(w), None),
            Go::Ladder(r) => (Mode::Ladder(r), None),
            Go::Rope(r) => (Mode::Rope(r), None),
            Go::Swim(s) => (Mode::Swim(s), None),
            Go::Squeeze(q) => (Mode::Squeeze(q), None),
        };
        self.mode = mode;
        self.push = 0.0;
        if self.attached() {
            (self.flight, self.top) = (None, None);
        } else {
            self.bare();
        }
        out
    }
}
