//! Dem Weg folgen: in Bögen um Ecken, langsamer vor engen, sanft ankommen, anderen und Wänden ausweichen.
use super::{Flight, Goal, Mover, NEW, Phase, Walk, flat};
use crate::{
    ai::Nav,
    world::{Event, World},
};
use glam::{Vec2, Vec3};
use skald_nav::{DOOR, Jam, Mate, Mesh, Spot, Ways, avoid};

/// Weiter weg von jeder Kamera und jedem Spieler genügt es, seltener nachzudenken
const FAR: f32 = 55.0;
/// So stark bremst jemand, m/s²
const BRAKE: f32 = 3.2;

fn wrap(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
pub(super) fn yaw_of(d: Vec2) -> f32 {
    (-d.x).atan2(-d.y).to_degrees()
}
impl Walk {
    pub(super) fn steer(&mut self, m: &mut Mover, id: u32, nav: &mut Nav, w: &mut World, frame: u32) {
        let Some(e) = w.get(id) else { return };
        let (p, c) = (e.pos, e.char.as_ref().unwrap());
        let (radius, height, yaw) = (c.desc.radius * e.scale.x, c.desc.height * e.scale.y, c.yaw);
        let dt = w.dt;
        if m.hop.is_some() {
            return self.fly(m, id, nav, w);
        }
        let far = w.onlooker(p).distance(p) > FAR;
        if c.frozen || dt <= 0.0 || (far && !(frame + id).is_multiple_of(3)) {
            return;
        }
        let dt = if far { dt * 3.0 } else { dt };
        let net = &nav.nets[m.net].mesh;
        let was = m.spot.filter(|s| net.valid(*s)).map(|s| net.slide(s, p));
        let near = |s: &Spot| flat(s.at - p).length() < 0.3 && (s.at.y - p.y).abs() < 1.3;
        m.spot = was.filter(near).or_else(|| nav.spot(m.net, p));
        let mut want = self.course(m, nav, p, dt, w);
        self.doors(m, nav, p, &mut want);
        if m.phase == Phase::Hopping {
            return self.fly(m, id, nav, w);
        }
        let want = self.past(m, (id, p, radius, height), want, &nav.nets[m.net].mesh);
        let v = self.dodge(m, (id, p, radius, height), want, &nav.nets[m.net].mesh, dt);
        self.pace(m, p, want.length(), dt, frame);
        let face = m.order.face.and_then(|f| w.get(f)).map(|f| flat(f.pos - p));
        let to = match (face, m.phase) {
            (Some(d), _) if d.length() > 0.1 => Some(yaw_of(d)),
            (_, Phase::There) => m.order.yaw,
            _ if v.length() > 0.2 => Some(yaw_of(v)),
            _ => None,
        };
        let turn = to.map_or(0.0, |t| {
            let d = wrap(t - yaw);
            // Kleine Winkel sanfter, sonst zappelt der Kopf
            let rate = (m.order.turn * (d.abs() / 25.0).clamp(0.12, 1.0) * dt).max(0.0);
            d.clamp(-rate, rate)
        });
        let ahead = if face.is_some() { 1.0 } else { stride(wrap(yaw_of(v) - yaw - turn), v.length()) };
        let vel = Vec3::new(v.x, 0.0, v.y) * ahead;
        m.vel = v;
        let told = self.tell(m, id, p);
        w.events.extend(told);
        let c = w.get_mut(id).and_then(|e| e.char.as_mut()).unwrap();
        (c.want, c.yaw) = (vel, yaw + turn);
    }
    /// Gewünschte Geschwindigkeit entlang des Wegs
    fn course(&mut self, m: &mut Mover, nav: &Nav, p: Vec3, dt: f32, w: &World) -> Vec2 {
        let rest = |v: Vec2| v * (1.0 - 9.0 * dt).max(0.0);
        let Some(goal) = self.target(m, w) else { return rest(m.vel) };
        let net = &nav.nets[m.net].mesh;
        let near = flat(goal - p).length() < m.order.near + 0.05 && (goal.y - p.y).abs() < 1.6;
        if m.phase == Phase::There {
            // Wer beiseite ging, kommt zurück
            let away = flat(goal - p).length() > m.order.near + if m.order.hold { 0.25 } else { 0.9 };
            if !away {
                return rest(m.vel);
            }
            (m.phase, m.asks) = (Phase::Going, Some(NEW));
        }
        let (Some(path), Some(spot)) = (&mut m.path, m.spot) else { return rest(m.vel) };
        if near && m.phase == Phase::Going && (path.legs.len() < 24 || path.whole) && net.ray(spot, goal).wall.is_none()
        {
            (m.phase, m.slow) = (Phase::There, 0.0);
            return rest(m.vel);
        }
        if m.phase != Phase::Going {
            return rest(m.vel);
        }
        // Wo auf dem Weg? Meist im selben oder einem der nächsten Vielecke
        let on = |i: &usize| path.legs.get(*i).is_some_and(|l| l.poly == spot.poly);
        let leg = (m.leg..m.leg + 10).find(on).or_else(|| (m.leg.saturating_sub(4)..m.leg).rev().find(on));
        match leg {
            Some(l) => m.leg = l,
            None if m.asks.is_none() => m.asks = Some(NEW),
            None => {}
        }
        let end = Spot { at: path.end, poly: path.legs.last().unwrap().poly };
        if path.whole && path.end.distance(goal) > 0.03 && net.valid(end) {
            let r = net.ray(end, goal);
            if r.wall.is_none() && r.at.poly == end.poly {
                path.end = r.at.at;
            }
        }
        m.corners = net.corners(path, m.leg, spot.at, 3, false);
        let Some(first) = m.corners.first().copied() else { return rest(m.vel) };
        let last = m.corners.len() == 1 && first.jump.is_none();
        let d = flat(first.at - p).length();
        if let Some(j) = first.jump.filter(|_| d < 0.18 || (d < 0.45 && m.vel.length() > 2.5)) {
            m.hop = Some(Flight::new(j, first.leg));
            m.phase = Phase::Hopping;
            return m.vel;
        }
        if last && !path.whole && d < 0.35 {
            // Ein Zwischenziel ist nicht das Ende: gleich nachsehen, wie weit das Netz inzwischen reicht
            if m.part {
                m.asks = m.asks.or(Some(NEW));
            } else {
                m.phase = Phase::Blocked;
            }
            return rest(m.vel);
        }
        self.along(m, p, (d, last), dt)
    }
    /// Richtung und Tempo zur nächsten Ecke, mit Blick auf die übernächste
    fn along(&self, m: &mut Mover, p: Vec3, (d, last): (f32, bool), dt: f32) -> Vec2 {
        let c = &m.corners;
        let to = flat(c[0].at - p);
        let mut dir = to.normalize_or_zero();
        let mut top = self.haste(m, p);
        let stop = |v: f32, d: f32| (v * v + 2.0 * BRAKE * d.max(0.0)).sqrt();
        if let Some(n) = c.get(1).filter(|_| c[0].jump.is_none()) {
            let next = flat(n.at - c[0].at);
            let bend = dir.angle_to(next.normalize_or(dir)).abs();
            // Weit ausholen, wie man es um eine Hausecke tut
            let wide = to - flat(n.at - p).normalize_or_zero() * d * 0.42 * (bend / 1.6).min(1.0);
            dir = wide.normalize_or(dir);
            let slow = m.order.speed * (1.0 - 0.62 * (bend / 2.2).min(1.0));
            top = top.min(stop(slow.max(0.7), d - 0.25));
        } else if last {
            top = top.min(stop(0.0, d - m.order.near * 0.85).max(0.28));
        } else {
            top = top.min(stop(m.order.speed.clamp(1.0, 3.5), d));
        }
        let want = m.jam.turn(m.vel, dir * top, m.crowded, dt);
        m.vel + (want - m.vel).clamp_length_max(m.order.accel * dt)
    }
    /// Türen auf den nächsten Metern anklopfen und davor warten
    fn doors(&self, m: &Mover, nav: &mut Nav, p: Vec3, want: &mut Vec2) {
        if nav.doors.is_empty() || m.phase != Phase::Going {
            return;
        }
        let Some(path) = &m.path else { return };
        let ahead = path.legs[m.leg.min(path.legs.len())..].iter().take(4);
        let area = ahead.map(|l| nav.nets[m.net].mesh.area(l.poly)).find(|a| *a >= DOOR);
        let Some(k) = area.map(|a| (a - DOOR) as usize) else { return };
        let gap = flat(nav.doors[k].at - p).length();
        if gap < 1.9 {
            let key = m.order.costs.contains_key(&nav.doors[k].desc.name);
            nav.knock(k, p, key);
            if nav.doors[k].open < 0.55 && gap < nav.doors[k].desc.depth + 0.7 {
                *want = Vec2::ZERO;
            }
        }
    }
    fn dodge(&mut self, m: &mut Mover, me: (u32, Vec3, f32, f32), want: Vec2, net: &Mesh, dt: f32) -> Vec2 {
        let (id, p, radius, height) = me;
        let still = want.length() < 0.05 && m.vel.length() < 0.05;
        if still && m.order.hold {
            // Er rührt sich nicht, egal wer kommt
            m.crowded = false;
            return want;
        }
        let ahead = if want.length() > 2.5 { 1.5 } else { 2.2 };
        self.close.clear();
        let close = &mut self.close;
        let chased = if let Goal::Entity(t) = m.order.goal { t } else { 0 };
        self.grid.near(flat(p), (want.length().max(1.0) + 1.6) * ahead * 0.75 + radius, |i, d| {
            let f = &self.figs[i];
            let up = f.at.y - p.y;
            if f.id != id && up < height && -up < f.height && !(f.id == chased && d > m.order.near) {
                close.push((d, Mate { at: flat(f.at), vel: f.vel, radius: f.radius + 0.04, share: f.share }));
            }
        });
        m.crowded = false;
        if still && !close.iter().any(|n| n.0 < radius + n.1.radius + 0.9 && n.1.vel.length() > 0.2) {
            return want;
        }
        close.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.mates.clear();
        self.mates.extend(close.iter().take(10).map(|n| n.1));
        if m.walls.0.distance(p) > 0.35
            && let Some(s) = m.spot
        {
            let mut lines = vec![];
            net.walls(s, 1.6, &mut lines);
            m.walls = (p, lines.iter().map(|(a, b)| (flat(*a), flat(*b))).collect());
        }
        let top = want.length().max(m.order.speed * 0.5) * 1.2;
        // Wer steht und nur Platz macht, tut es gemächlich
        let top = if still { 0.7 } else { top };
        let ways = Ways { at: flat(p), vel: m.vel, want, radius, top, ahead, wall: 0.25 };
        m.crowded = Jam::crowded(&ways, &self.mates);
        avoid(&ways, &self.mates, &m.walls.1, dt)
    }
    /// Kommt er voran? Sonst anderen Weg suchen und irgendwann aufgeben.
    fn pace(&mut self, m: &mut Mover, p: Vec3, want: f32, dt: f32, frame: u32) {
        if m.phase != Phase::Going || want < 0.25 {
            m.pace = (0.0, 0.0, p);
            return;
        }
        (m.pace.0, m.pace.1) = (m.pace.0 + dt, m.pace.1 + want * dt);
        if m.pace.0 < 0.5 {
            return;
        }
        let way = flat(p - m.pace.2).length() / m.pace.1.max(0.01);
        m.pace = (0.0, 0.0, p);
        if way > 0.25 {
            m.slow = (m.slow - 0.5).max(0.0);
            return;
        }
        let mut crowd = 0;
        self.grid.near(flat(p), 1.4, |_, _| crowd += 1);
        // Im Gedränge ist Warten normal
        m.slow += if crowd > 3 { 0.15 } else { 0.5 };
        let due = [1.0, 2.5, 4.5];
        if m.slow >= due[(m.tries as usize).min(2)] {
            m.tries += 1;
            (m.asks, m.spot) = (Some(frame), None);
            if m.tries > 3 {
                m.phase = Phase::Stuck;
            }
        }
    }
    /// Angekommen oder gescheitert? Einmal melden.
    fn tell(&mut self, m: &mut Mover, id: u32, p: Vec3) -> Option<Event> {
        let kind = match m.phase {
            Phase::There => "arrived",
            Phase::Blocked => "blocked",
            Phase::Stuck => "stuck",
            _ => {
                m.told = m.told.filter(|_| m.phase == Phase::Waiting);
                return None;
            }
        };
        (m.told.replace(m.phase) != Some(m.phase)).then(|| Event::Note {
            kind,
            who: id,
            by: 0,
            pos: p,
            name: String::new(),
            value: 0.0,
        })
    }
}
/// Beim Drehen geht niemand schräg: Je weiter der Weg vom Blick abweicht, desto kürzer der Schritt.
fn stride(off: f32, speed: f32) -> f32 {
    let free = if speed < 0.5 { 70.0 } else { 40.0 };
    (1.0 - (off.abs() - free) / 70.0).clamp(0.05, 1.0)
}
