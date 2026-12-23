//! Laufende Paare: vor dem Gehen das Ziel nachführen, nach dem Gehen den anderen mitnehmen und die Griffe setzen.
use super::{
    super::{
        Event, World,
        tie::{Tie, Tied},
    },
    Lead, Pair, back, travel,
};
use crate::anim::motion::Reach;
use glam::Vec3;
use skald_asset::motion::Spot;

/// So kurz vor dem Ende gilt eine Animation als zu Ende gespielt, Sekunden
const NEARLY: f32 = 0.3;

impl Pair {
    /// Platz von `k`, wenn der andere bei `at` steht und beide Animationen so weit sind wie jetzt
    fn beside(&self, k: usize, at: Spot, u: [f32; 2]) -> Spot {
        let [a, b] = [0, 1].map(|i| {
            let s = &self.side[i];
            travel(s.clip.as_ref(), s.meet, s.t.max(s.meet), u[i])
        });
        let rel = back(a).then(self.rel).then(b);
        at.then(if k == 1 { rel } else { back(rel) })
    }
    /// Wer dem anderen folgt
    fn follower(&self) -> usize {
        (self.desc.lead != Lead::B) as usize
    }
}
impl World {
    /// Vor dem Gehen
    pub(crate) fn lead_pairs(&mut self) {
        for p in std::mem::take(&mut self.pairs.now) {
            let k = p.follower();
            for s in &p.side {
                if let Some(c) = self.get_mut(s.id).and_then(|e| e.char.as_mut()) {
                    (c.want, c.vel) = (Vec3::ZERO, Vec3::ZERO);
                }
            }
            // Der andere kann aufgehalten werden: das Ziel gilt von dort aus, wo er gerade ist
            if !p.met && p.desc.lead != Lead::Both {
                let (me, he) = (&p.side[k], &p.side[1 - k]);
                if let Some((at, u)) = self.spot_of(he.id) {
                    let then = at.then(travel(he.clip.as_ref(), he.t, he.meet, u));
                    let to = then.then(if k == 1 { p.rel } else { back(p.rel) });
                    let anim = self.get_mut(me.id).and_then(|e| e.char.as_mut()).map(|c| &mut c.anim);
                    if let Some(w) = anim.and_then(|a| a.warp.as_mut()) {
                        (w.to, w.yaw) = (to.pos, Some(to.yaw));
                    }
                }
            }
            self.pairs.now.push(p);
        }
    }
    /// Nach dem Gehen
    pub(crate) fn keep_pairs(&mut self) {
        for mut p in std::mem::take(&mut self.pairs.now) {
            let end = p.side.iter_mut().any(|s| self.look_after(s));
            if end || p.side.iter().all(|s| s.over) {
                self.end_pair(p, if end { "apart" } else { "done" });
                continue;
            }
            self.start_late(&mut p);
            self.close_up(&p);
            if !p.met && p.side[0].t >= p.side[0].meet {
                p.met = true;
                self.note_pair(&p, "meet");
            }
            self.join_hands(&mut p);
            self.pairs.now.push(p);
        }
    }
    /// Wie weit ist sie? `true`: Sie tut inzwischen etwas anderes
    fn look_after(&self, s: &mut super::Side) -> bool {
        let Some(c) = self.get(s.id).and_then(|e| e.char.as_ref()) else { return true };
        let Some(clip) = s.clip.as_ref().filter(|_| !s.over && s.waits.is_none()) else { return false };
        match c.anim.current() {
            Some((n, t, _)) if n == clip.name && t >= s.t => (s.t, s.over) = (t, t >= clip.len),
            _ if s.t >= clip.len - NEARLY => s.over = true,
            _ => return true,
        }
        false
    }
    /// b beginnt, sobald a so weit ist
    fn start_late(&mut self, p: &mut Pair) {
        let (now, last) = (p.side[0].t, p.side[0].over);
        let s = &mut p.side[1];
        if s.waits.is_none_or(|t| now < t && !last) {
            return;
        }
        s.waits = None;
        let c = self.get_mut(s.id).and_then(|e| e.char.as_mut());
        if let (Some(c), Some(clip)) = (c, &s.clip) {
            c.anim.play(clip.clone(), p.how.fade, p.how.speed, 0.0, p.how.hold[1]);
        }
    }
    fn close_up(&mut self, p: &Pair) {
        let k = p.follower();
        let (me, he) = (&p.side[k], &p.side[1 - k]);
        let (Some((at, um)), Some((lead, uh))) = (self.spot_of(me.id), self.spot_of(he.id)) else { return };
        let mut u = [um; 2];
        u[1 - k] = uh;
        // Ohne eigene Animation wird sie bis zum Treffen herangezogen
        let share = match (p.met, me.clip.is_some() && me.waits.is_none()) {
            (true, _) if p.desc.stay && (!me.over || me.clip.is_none()) => 1.0,
            (false, false) => (self.dt / (p.side[0].meet - p.side[0].t + self.dt).max(1e-4)).clamp(0.0, 1.0),
            _ => return,
        };
        let to = p.beside(k, lead, u);
        let step = (to.pos - at.pos).with_y(0.0) * share;
        let turn = crate::anim::motion::wrap_rad(to.yaw - at.yaw) * share;
        let next = at.pos + step;
        // Auf einer Schräge ändert ein merklicher Schritt auch die Höhe
        let y = if step.length() > 0.01 { self.below(next.x, next.z, next.y + 0.3).y } else { next.y };
        let e = self.get_mut(me.id).unwrap();
        let c = e.char.as_mut().unwrap();
        e.pos = if c.grounded { next.with_y(y) } else { next };
        c.yaw += turn.to_degrees();
        e.rot = glam::Quat::from_rotation_y(c.yaw.to_radians());
    }
    fn join_hands(&mut self, p: &mut Pair) {
        let t = p.side[0].t;
        for (g, now) in p.desc.hold.iter().zip(&mut p.grab) {
            let on = t >= now.0 && t < now.1;
            if on == now.2 {
                continue;
            }
            now.2 = on;
            let (who, other) = if g.who.is_a() { (0, 1) } else { (1, 0) };
            let bone = self.bone(p.side[other].id, &g.on);
            let Some(c) = self.get_mut(p.side[who].id).and_then(|e| e.char.as_mut()) else { continue };
            c.tie(
                g.hand(),
                on.then_some(Tie {
                    what: Tied::Hand(g.hand()),
                    to: p.side[other].id,
                    bone,
                    at: g.at,
                    rot: None,
                    bar: None,
                }),
            );
        }
    }
    fn note_pair(&mut self, p: &Pair, what: &'static str) {
        self.events.push(Event::Pair { name: p.name.clone(), a: p.side[0].id, b: p.side[1].id, what });
    }
    fn end_pair(&mut self, p: Pair, what: &'static str) {
        for s in &p.side {
            let Some(c) = self.get_mut(s.id).and_then(|e| e.char.as_mut()) else { continue };
            c.pair = 0;
            c.anim.warp = None;
        }
        for (g, _) in p.desc.hold.iter().zip(&p.grab).filter(|x| x.1.2) {
            let id = p.side[!g.who.is_a() as usize].id;
            if let Some(c) = self.get_mut(id).and_then(|e| e.char.as_mut()) {
                c.tie(g.hand(), None);
            }
        }
        self.note_pair(&p, what);
    }
    /// Was diese Figur gerade mit einer anderen tut, endet
    pub(super) fn unpair(&mut self, id: u32) {
        while let Some(k) = self.pairs.now.iter().position(|p| p.side.iter().any(|s| s.id == id)) {
            let p = self.pairs.now.remove(k);
            self.end_pair(p, "apart");
        }
    }
}
impl super::super::Char {
    /// Hand an etwas legen, das sich bewegt, oder loslassen
    fn tie(&mut self, k: usize, t: Option<Tie>) {
        self.ties.retain(|t| t.what != Tied::Hand(k));
        let to = t.map(|_| Reach { w: 1.0, ..Default::default() });
        self.anim.motion().reach(k, to, 0.15);
        self.ties.extend(t);
    }
}
