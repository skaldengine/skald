//! Was ein Gast nicht wissen darf: Wer hinter einer Wand steht, von dem erfährt er nur, dass es ihn gibt. Gesehen wird
//! mit Vorsprung, damit niemand aus dem Nichts erscheint: von dort, wo jemand gleich sein wird, um die Ecke herum und
//! von seiner Kamera aus. Im Zweifel ist etwas zu sehen.
use crate::{
    net::{Live, Stage},
    phys::Sight,
    world::{Entity, World},
};
use glam::Vec3;
use skald_net::share::Value;
use std::collections::HashMap;

/// So lange bleibt zu sehen, was einmal zu sehen war, Sekunden
const HOLD: f64 = 0.8;
/// Öfter sieht niemand nach
const OFTEN: f64 = 0.05;
/// Strahlen in einem Schritt für alle zusammen. Bei 64 Spielern kommt damit jeder etwa sechsmal in der Sekunde dran
const MOST: usize = 700;
/// So viele Sekunden und seine Leitung ist jemand voraus, höchstens das Letzte
const AHEAD: f32 = 0.3;
const FAR_AHEAD: f32 = 0.6;
/// Näher ist jeder zu bemerken, Meter
const NEAR: f32 = 3.0;
/// Weiter weg genügt jedes zweite Mal: Dort kommt niemand schnell um eine Ecke, und auf einer großen Karte sind es die
/// meisten
const REMOTE: f32 = 80.0;
/// So weit beugt sich jemand um eine Ecke, und so weit steht eine Kamera höchstens weg
const LEAN: f32 = 0.7;
const CAMERA: f32 = 6.0;
/// Durch so viele Scheiben hintereinander
const PANES: usize = 4;
/// Wer dieses Zeichen trägt, verbirgt nichts, etwa ein Zaun mit einer Kiste als Körper
const CLEAR: &str = "see_through";

/// Jemand an einer Leitung
pub struct Seer {
    pub seat: usize,
    /// Durch wessen Augen er sieht
    pub figure: Option<u32>,
    /// Wo er seine Kamera haben will. Geglaubt wird es nur in der Nähe der Figur
    pub cam: Vec3,
    pub ping: f32,
    /// Er darf alles wissen
    pub all: bool,
}
/// Etwas, das verborgen sein kann
struct Mark {
    id: u32,
    owner: Option<usize>,
    team: Option<Value>,
    at: Body,
    /// Weiter weg erfährt es ohnehin niemand, Meter
    range: f32,
}
#[derive(Clone, Copy)]
struct Body {
    pos: Vec3,
    vel: Vec3,
    tall: f32,
    wide: f32,
}
impl Body {
    fn of(e: &Entity) -> Self {
        let s = e.scale.y.abs();
        match &e.char {
            Some(c) => Self { pos: e.pos, vel: c.vel, tall: c.desc.height * s, wide: c.desc.radius * s },
            None => Self { pos: e.pos, vel: Vec3::ZERO, tall: 1.6 * s, wide: 0.6 * s },
        }
    }
    fn up(&self, part: f32) -> Vec3 {
        self.pos + Vec3::Y * self.tall * part
    }
}
#[derive(Default)]
pub struct Veil {
    /// Je Ding und Platz: bis zu dieser Sekunde darf er wissen, wo es ist
    until: HashMap<u32, Vec<f64>>,
    /// Je Platz: wann er zuletzt nachsah und zum wievielten Mal
    last: Vec<(f64, u32)>,
    /// Wer als Letzter an der Reihe war
    turn: usize,
    /// Weiter sieht in diesem Spiel niemand, Meter. Gesetzt vom Skript, etwa weil dort der Nebel dicht ist
    pub far: Option<f32>,
    /// Strahlen seit Beginn, je Platz
    pub rays: Vec<u64>,
}
/// Dieselbe Mannschaft weiß voneinander. Wer in keiner ist, hat keine Freunde
fn friends(a: Option<&Value>, b: Option<&Value>) -> bool {
    a.is_some() && a == b && !matches!(a, Some(Value::None)) && *a.unwrap_or(&Value::None) != Value::Text("".into())
}
impl Veil {
    /// Bis zu dieser Sekunde erfährt er, wo es ist
    pub fn show(&mut self, ent: u32, seat: usize, until: f64) {
        let u = self.until.entry(ent).or_insert_with(|| vec![f64::MIN; 64]);
        if let Some(u) = u.get_mut(seat) {
            *u = u.max(until);
        }
    }
    pub fn forget(&mut self, ent: u32) {
        self.until.remove(&ent);
    }
    fn shows(&self, ent: u32, seat: usize) -> f64 {
        self.until.get(&ent).and_then(|u| u.get(seat)).copied().unwrap_or(f64::MIN)
    }
    /// Reihum sehen sich alle um, so viele, wie in einen Schritt passen
    pub fn look(&mut self, w: &World, stage: &Stage, seers: &[Seer]) {
        self.until.retain(|id, _| stage.live.contains_key(id));
        let far = self.far.unwrap_or(f32::INFINITY);
        let mark = |(id, l): (&u32, &Live)| {
            let range = stage.rules.sight(l.sort).min(far);
            Some(Mark { id: *id, owner: l.owner, team: stage.team(*id).cloned(), at: Body::of(w.get(*id)?), range })
        };
        let all: Vec<Mark> = stage.live.iter().filter(|l| stage.can_hide(l.1)).filter_map(mark).collect();
        if all.is_empty() {
            return;
        }
        self.last.resize(64, (f64::MIN, 0));
        self.rays.resize(64, 0);
        let mut rays = 0;
        for _ in 0..seers.len() {
            if rays >= MOST {
                break;
            }
            self.turn = (self.turn + 1) % seers.len();
            let s = &seers[self.turn];
            let Some(last) = self.last.get_mut(s.seat) else { continue };
            if s.all || stage.secs - last.0 < OFTEN {
                continue;
            }
            *last = (stage.secs, last.1.wrapping_add(1));
            let n = last.1;
            let used = self.one(w, stage, s, &all, n);
            self.rays[s.seat] += used as u64;
            rays += used;
        }
    }
    fn one(&mut self, w: &World, stage: &Stage, s: &Seer, all: &[Mark], n: u32) -> usize {
        let Some(id) = s.figure else { return 0 };
        let Some(me) = w.get(id).map(Body::of) else { return 0 };
        let (now, team) = (stage.secs, stage.team(id));
        let ahead = (AHEAD + s.ping.clamp(0.0, 1000.0) / 1000.0).min(FAR_AHEAD);
        let head = me.up(0.92);
        let others = all.iter().filter(|m| m.id != id && m.owner != Some(s.seat) && !friends(team, m.team.as_ref()));
        let (mut rays, mut eye) = (0, None);
        for m in others {
            if self.shows(m.id, s.seat) > now + HOLD * 0.5 {
                continue;
            }
            let way = m.at.up(0.55) - head;
            let away = way.length();
            // Wer eben noch zu sehen war, geht erst etwas weiter draußen verloren
            let known = if self.shows(m.id, s.seat) > now { 1.1 } else { 1.0 };
            let every = if away > REMOTE { 2 } else { 1 };
            if away > m.range * known || n.wrapping_add(m.id) % every != 0 {
                continue;
            }
            let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
            let mut clear = |from: Vec3, to: Vec3| {
                rays += 1;
                is_clear(w, from, to)
            };
            let open = if away < NEAR {
                true
            } else if clear(head, m.at.up(0.95)) {
                // Von Auge zu Auge gilt es in beide Richtungen
                m.owner.into_iter().for_each(|k| self.show(id, k, now + HOLD));
                true
            } else {
                let edge = side * (m.at.wide + 0.25);
                let second = match n / every % 4 {
                    2 => beyond(w, head, head - side * LEAN),
                    3 => beyond(w, head, head + side * LEAN),
                    k => *eye.get_or_insert_with(|| beyond(w, head, soon(s, &me, head, ahead, k == 0))),
                };
                clear(head, m.at.up(0.55) + edge)
                    || clear(head, m.at.up(0.55) - edge)
                    || (m.at.vel.length() > 0.5 && clear(head, m.at.up(0.7) + m.at.vel * ahead))
                    || clear(second, m.at.up(0.95))
                    || clear(second, m.at.up(0.25))
            };
            if open {
                self.show(m.id, s.seat, now + HOLD);
            }
        }
        rays
    }
    /// Vor wem dieses Ding gerade verborgen ist, ein Bit je Platz
    pub fn from(&self, stage: &Stage, id: u32, l: &Live, seers: &[Seer]) -> u64 {
        let team = stage.team(id);
        let knows = |s: &Seer| {
            s.all
                || s.figure == Some(id)
                || l.owner == Some(s.seat)
                || self.shows(id, s.seat) > stage.secs
                || s.figure.is_some_and(|f| friends(stage.team(f), team))
        };
        seers.iter().filter(|s| !knows(s)).fold(0, |m, s| m | 1 << s.seat)
    }
}
/// Wo sein Kopf gleich sein wird, oder seine Kamera
fn soon(s: &Seer, me: &Body, head: Vec3, ahead: f32, walks: bool) -> Vec3 {
    let runs = me.vel.length() > 0.5;
    if s.cam.distance(head) < CAMERA && !(walks && runs) { s.cam } else { head + me.vel * ahead }
}
/// So weit, wie der Kopf dorthin kommt: Durch eine Wand beugt sich niemand
fn beyond(w: &World, head: Vec3, to: Vec3) -> Vec3 {
    let d = to - head;
    let wall =
        w.phys.look(head, d, d.length() + 0.15, w.height.as_deref(), &Sight { loose: false, ..Default::default() });
    wall.map_or(to, |h| head + d.normalize_or_zero() * (h.dist - 0.15).max(0.0))
}
/// Liegt dazwischen nichts Festes? Loses kann im nächsten Augenblick weg sein, und durch Glas sieht man
fn is_clear(w: &World, from: Vec3, to: Vec3) -> bool {
    let d = (to - from).normalize_or_zero();
    let (mut at, mut s) = (from, Sight { loose: false, ..Default::default() });
    for _ in 0..PANES {
        let Some(h) = w.phys.look(at, d, at.distance(to) - 0.05, w.height.as_deref(), &s) else { return true };
        let marked = || w.get(h.entity).is_some_and(|e| e.tags.iter().any(|t| t == CLEAR));
        if h.entity == 0 || !(marked() || w.is_clear(h.entity)) {
            return false;
        }
        (at, s.ignore) = (h.pos, h.entity);
    }
    true
}
