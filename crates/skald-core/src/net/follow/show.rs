//! Der Spiegel wird zur Welt: Dinge bewegen, anziehen, Werte und Nachrichten melden.
use super::super::{
    Deed, FINE, Net,
    cells::{F, Playing, Seat, Seen, is_solid},
    rules::{From, Make},
};
use super::{Held, draw::draw};
use crate::{
    anim::Clip,
    scene::object::Place,
    world::{Char, Entity, World},
};
use glam::Vec3;
use skald_net::{
    line::SEC,
    share::{Birth, Value},
};
use std::sync::Arc;

impl Net {
    /// Vor dem Skript: alles hinstellen, wie es im gezeigten Augenblick war
    pub(in crate::net) fn mirror(&mut self, w: &mut World) {
        self.bury_dead(w);
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        let loss = f.door.conn().map_or(0.0, |c| c.pace.loss);
        f.shown = f.clock.show(now, loss).unwrap_or(0.0).max(f.shown);
        self.hear_sim(w);
        self.stand(w);
        self.mark(w);
        self.show(w);
        self.values();
        self.talk();
    }
    /// Gemischten Stand auf alle Dinge außer der eigenen Figur legen
    fn show(&mut self, w: &mut World) {
        let (dt, ease, mine) = (w.dt, (-10.0 * w.dt).exp(), self.own_things());
        let Some(f) = self.role.follow() else { return };
        for (net, c) in f.mirror.alive() {
            let (Some(ent), Some(sort)) = (self.stage.nets.get(&net).copied(), self.rules.sorts.get(c.plan)) else {
                continue;
            };
            let Some(span) = c.at(f.shown, FINE) else { continue };
            let s = Seen { mirror: &f.mirror, copy: c, span: &span, parts: &sort.parts };
            let own = mine.contains(&ent);
            let veiled = !own && c.veiled(&f.mirror.plans[c.plan], &span);
            if self.stage.veil(w, ent, veiled) {
                continue;
            }
            let nets = |n: u16| self.stage.nets.get(&n).copied();
            // Was hängt, hängt
            let on = s.thing(F::On).flatten().and_then(nets);
            let look = s.look(nets);
            let clip = (!own && sort.make == Make::Figure).then(|| s.clip(f.shown / FINE)).flatten();
            let clip = clip.map(|c| c.and_then(|p| Some((w.clip(ent, &p.name).ok()?, p))));
            let base = s.text(F::Base).filter(|_| !own).and_then(|b| w.clip(ent, &b).ok());
            let at = s.vector(F::Pos).map(|p| {
                let v = s.vector(F::Vel).unwrap_or(Vec3::ZERO);
                // Kurz weiterschätzen, falls der nächste Stand auf sich warten lässt
                (p + v * span.over.min(0.12), if span.over > 0.12 { Vec3::ZERO } else { v })
            });
            let (yaw, air, lean) = (s.yaw(), s.flag(F::Air).unwrap_or(false), s.lean());
            if matches!(sort.make, Make::Picture | Make::Puppet) {
                draw(w, ent, &s, f.shown / FINE, own);
            }
            let rides = sort.make == Make::Figure && Seat::put(s.seat(nets), w, ent);
            let Some(e) = w.get_mut(ent) else { continue };
            dress(e, &s);
            let size = e.scale;
            match on {
                Some(p) => fasten(w, ent, p, size, &s),
                None if held_by(w, ent).is_some_and(|p| self.stage.live.contains_key(&p)) => w.let_go(ent),
                None => {}
            }
            let Some(e) = w.get_mut(ent) else { continue };
            if let Some(q) = s.turn().filter(|_| !own && e.char.is_none() && on.is_none()) {
                e.rot = q;
            }
            if let Some(c) = &mut e.char {
                if let Some(l) = look {
                    c.look = l;
                }
                if let Some(b) = base {
                    c.anim.set_base(b);
                }
                if let Some(p) = clip {
                    play(c, p, f.shown / FINE);
                }
                // Die eigene weiß selbst, wie sie liegt, wenn sie hier klettern kann
                if !own || c.travel.is_none() || c.marks.far != 0 {
                    if c.marks.lean.is_some() != lean.is_some() {
                        c.anim.glide();
                    }
                    c.marks.lean = lean;
                }
            }
            if let Some((p, v)) = at.filter(|_| !own && !rides && on.is_none()) {
                if let Some(c) = &mut e.char {
                    let yaw = yaw.unwrap_or(c.yaw);
                    c.slip *= ease;
                    let (seen, guess) = (e.pos + c.slip, span.over > 0.0 && v != Vec3::ZERO);
                    // Es kam anders als vermutet: hingleiten statt springen
                    let was = self.stage.live.get_mut(&ent).is_some_and(|l| std::mem::replace(&mut l.guess, guess));
                    let off = seen + v * dt - p;
                    if was && !guess && off.length() < 2.0 {
                        c.slip = off;
                    }
                    w.lead(ent, p, yaw, air, v, span.over.min(0.12));
                } else {
                    e.pos = p;
                    if let Some(m) = e.body2.as_mut().and_then(|b| b.mover.as_mut()) {
                        m.vel = v.truncate();
                    }
                }
            }
            if let Some(on) = s.flag(F::Solid)
                && w.get(ent).is_some_and(|e| e.char.is_none() && is_solid(e).is_some_and(|b| b != on))
            {
                w.body_on(ent, on);
                let _ = w.collider(ent, on);
            }
        }
    }
    /// Eigene Felder, gemeinsame Werte und wem was gehört. Hier gilt das Neueste, nicht das Gezeigte
    fn values(&mut self) {
        let mine = self.own_things();
        let Some(f) = self.role.follow() else { return };
        for (net, c) in f.mirror.alive() {
            if c.birth == Birth::State {
                for k in 0..self.stage.state.len() {
                    let new = f.mirror.value(c, k + 1);
                    if self.stage.state[k] != new {
                        let old = std::mem::replace(&mut self.stage.state[k], new.clone());
                        self.deeds.push(Deed::State { field: k, new, old });
                    }
                }
                continue;
            }
            let Some(ent) = self.stage.nets.get(&net).copied() else { continue };
            let Some(l) = self.stage.live.get_mut(&ent) else { continue };
            l.owner = if let Value::Player(k) = f.mirror.value(c, 0) { (k as usize).checked_sub(1) } else { None };
            l.figure = f.mirror.value(c, 1) == Value::Bool(true);
            // Die Werte der eigenen Figur kommen mit ihrem Stand
            if mine.contains(&ent) {
                continue;
            }
            let own = self.rules.sorts[l.sort].own;
            for k in 0..l.own.len() {
                let new = f.mirror.value(c, own + k);
                if l.own[k] != new {
                    let old = std::mem::replace(&mut l.own[k], new.clone());
                    self.deeds.push(Deed::Field { ent, field: k, new, old });
                }
            }
        }
        for (k, p) in self.players.iter_mut().enumerate().filter_map(|(k, p)| Some((k, p.as_mut()?))) {
            let mine = |e: &u32| self.stage.live.get(e).is_some_and(|l| l.figure && l.owner == Some(k));
            if p.figure.as_ref().is_none_or(|e| !mine(e)) {
                p.figure = self.stage.live.keys().find(|e| mine(e)).copied();
            }
        }
    }
    /// Nachrichten, deren Dinge alle da sind
    fn talk(&mut self) {
        let now = self.now;
        let Some(f) = self.role.follow() else { return };
        while let Some(h) = f.held.front() {
            let early = f.mirror.newest < h.at || !f.waiting.is_empty();
            if early && now.saturating_sub(h.since) < SEC / 2 {
                break;
            }
            let Some(Held { to, message, args, .. }) = f.held.pop_front() else { break };
            if self.rules.messages[message].from != From::Client {
                self.deeds.push(Deed::Say { message, from: None, to, args });
            }
        }
    }
}
fn held_by(w: &World, ent: u32) -> Option<u32> {
    w.hung(ent)?.parent
}
fn fasten(w: &mut World, ent: u32, on: u32, scale: Vec3, s: &Seen) {
    let size = |scale: Vec3| Place { scale, ..Place::default() };
    let up = w.get(on).map_or(Vec3::ONE, |p| p.scale);
    let Some(l) = s.attach(on, size(scale).seen_from(size(up)).scale) else { return w.let_go(ent) };
    let was = w.tree.link(ent);
    if (was.parent, was.local, was.socket) == (l.parent, l.local, l.socket) {
        return;
    }
    if let Err(e) = w.hang_below(ent, l.parent, l.local, l.socket) {
        log::debug!("{e:#}");
    }
}
/// Aussehen
fn dress(e: &mut Entity, s: &Seen) {
    if let Some(v) = s.flag(F::Shown) {
        e.visible = v;
    }
    if let Some(v) = s.number(F::Fade) {
        e.dissolve = v as f32;
    }
    if let Some(v) = s.vector(F::Scale) {
        e.scale = v;
    }
    if let Some(v) = s.number(F::Glow) {
        e.glow = v as f32;
    }
    if let Some(v) = s.tint() {
        e.tint = v;
    }
    if let (Some(v), Some(l)) = (s.number(F::Light), &mut e.light)
        && (l.strength() - v as f32).abs() > 1e-3
    {
        l.power = Some(v as f32);
    }
    if let (Some(v), Some(c)) = (s.flag(F::Solid), &mut e.char) {
        c.solid = v;
    }
}
/// Dieselbe Animation an derselben Stelle wie beim Server. `t`: gezeigter Augenblick in Sekunden
fn play(c: &mut Char, want: Option<(Arc<Clip>, Playing)>, t: f64) {
    let now = c.anim.running().map(|r| (r.name.to_string(), r.t));
    let Some((clip, p)) = want else {
        if now.is_some() {
            c.anim.stop(0.2);
        }
        return;
    };
    let at = ((t - p.since) as f32 * p.rate).max(0.0);
    let looped = clip.looped && clip.len > 0.0;
    let at = if looped { at.rem_euclid(clip.len) } else { at };
    let over = !looped && !p.hold && at >= clip.len;
    let off = now.as_ref().map_or(f32::MAX, |n| {
        // Am Ende stehen geblieben ist es überall dasselbe Bild
        let d = if p.hold { n.1.min(clip.len) - at.min(clip.len) } else { n.1 - at }.abs();
        if looped { d.min(clip.len - d) } else { d }
    });
    match now {
        Some((n, _)) if n == p.name => {
            c.anim.set_speed(p.rate);
            // Von vorn begonnen
            if off > 0.35 && !over && !p.hold {
                c.anim.play(clip, 0.12, p.rate, at, p.hold);
            } else if off > 0.08 && !over {
                c.anim.seek(at);
            }
        }
        _ if over => {}
        _ => c.anim.play(clip, 0.14, p.rate, at, p.hold),
    }
}
