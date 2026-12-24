//! Gehen in Massen: wohin die Regel oder der Befehl will, Abstand zu den anderen, nie durch Wände.
use super::{GO_X, GO_Z, ORDER, Order, PACE, WAS_X, WAS_Z};
use crate::{
    ground::Ground,
    spots::Spots,
    table::{AGE, HEADING, Table, X, Z},
};
use glam::Vec2;
use skald_work::{chunks, each_with, gather};

/// Wie sich eine Art bewegt
#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub speed: f32,
    /// Grad je Sekunde
    pub turn: f32,
    pub radius: f32,
    pub apart: bool,
    /// Bleibt auf begehbarem Boden
    pub ground: bool,
}
struct Step {
    at: Vec2,
    heading: f32,
    pace: f32,
    there: bool,
}
/// Ein Schritt für alle. `open`: Tempo je Zelle, siehe [`super::open`]
pub fn walk(t: &mut Table, m: &Mover, g: &Ground, open: &[f32], s: &Spots, orders: &mut [Option<Order>], dt: f32) {
    let one = |r: usize| step(t, m, g, open, s, orders, dt, r);
    let all: Vec<Option<Step>> = gather(t.rows(), 512, |r, out| out.extend(r.map(one)));
    // Die neuen Orte kommen in die Spalten von vorhin, dann sind es die jetzigen: Nichts wird zweimal kopiert
    let mut take = |c: usize| std::mem::take(t.f_vec(c));
    let (was, mut now) = ((take(X), take(Z)), (take(WAS_X), take(WAS_Z)));
    let (mut heading, mut pace) = (take(HEADING), take(PACE));
    const PART: usize = 4096;
    let places = now.0.chunks_mut(PART).zip(now.1.chunks_mut(PART));
    let mut parts: Vec<_> = places.zip(heading.chunks_mut(PART).zip(pace.chunks_mut(PART))).collect();
    each_with(&mut parts, 1, |k, ((x, z), (h, p))| {
        for (i, s) in all[k * PART..].iter().take(x.len()).enumerate() {
            match s {
                Some(s) => (x[i], z[i], h[i], p[i]) = (s.at.x, s.at.y, s.heading, s.pace),
                None => (x[i], z[i]) = (was.0[k * PART + i], was.1[k * PART + i]),
            }
        }
    });
    for (c, v) in [(X, now.0), (Z, now.1), (WAS_X, was.0), (WAS_Z, was.1), (HEADING, heading), (PACE, pace)] {
        *t.f_vec(c) = v;
    }
    if orders.iter().all(Option::is_none) {
        return;
    }
    for r in (0..all.len()).filter(|r| all[*r].as_ref().is_some_and(|s| s.there)) {
        let k = std::mem::take(&mut t.u_mut(ORDER)[r]) as usize;
        if let Some(Some(o)) = orders.get_mut(k.wrapping_sub(1)) {
            o.many = o.many.saturating_sub(1);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn step(
    t: &Table,
    m: &Mover,
    g: &Ground,
    open: &[f32],
    s: &Spots,
    orders: &[Option<Order>],
    dt: f32,
    r: usize,
) -> Option<Step> {
    if !t.is_live(r) {
        return None;
    }
    let p = Vec2::new(t.f(X)[r], t.f(Z)[r]);
    let mut want = Vec2::new(t.f(GO_X)[r], t.f(GO_Z)[r]).clamp_length_max(1.0);
    let order = (t.u(ORDER)[r] as usize).checked_sub(1).and_then(|k| orders.get(k)?.as_ref());
    let mut there = false;
    if let Some(o) = order {
        let d = p.distance(o.to);
        // Einer steht am Punkt, tausend stehen als Kreis darum
        there = d < (m.radius * 1.2).max((o.many as f32).sqrt() * m.radius * 1.15);
        want = if d < g.cell * 1.5 { (o.to - p).normalize_or_zero() } else { o.field.dir(p) };
    }
    let mut push = Vec2::ZERO;
    if m.apart {
        let reach = m.radius * 2.6;
        s.each(p, reach, |k, q, d2| {
            if k as usize == r {
                return;
            }
            let d = d2.sqrt();
            // Genau aufeinander: jeder in seine Richtung
            let away = if d > 1e-3 { (p - q) / d } else { crate::exact::dir(r as f32 * 2.4) };
            push += away * (1.0 - d / reach) * if d < m.radius * 2.0 { 2.2 } else { 0.7 };
        });
        push = push.clamp_length_max(1.5);
    }
    let v = (want + push).clamp_length_max(1.0);
    let mut heading = t.f(HEADING)[r];
    let mut speed = v.length();
    if speed > 0.05 {
        let to = crate::exact::atan2(-v.x, -v.y).to_degrees();
        let off = (to - heading + 180.0).rem_euclid(360.0) - 180.0;
        let most = (m.turn * dt).max(0.0);
        heading += off.clamp(-most, most);
        heading = (heading + 180.0).rem_euclid(360.0) - 180.0;
        // Wer sich erst umdrehen muss, läuft noch nicht
        speed *= (1.0 - (off.abs() - most).max(0.0) / 120.0).clamp(0.1, 1.0);
    } else {
        speed = 0.0;
    }
    let here = g.at(p.x, p.y);
    let k = if m.ground { open[here].max(0.3) } else { 1.0 };
    let go = v.normalize_or_zero() * speed * m.speed * k * dt;
    let free = |q: Vec2| g.inside(q) && (!m.ground || open[g.at(q.x, q.y)] > 0.0 || open[here] == 0.0);
    let q = [p + go, p + Vec2::new(go.x, 0.0), p + Vec2::new(0.0, go.y)].into_iter().find(|q| free(*q)).unwrap_or(p);
    Some(Step { at: q, heading, pace: t.f(PACE)[r] + p.distance(q), there })
}
/// Alle werden älter
pub fn age(t: &mut Table, dt: f32) {
    chunks(t.f_mut(AGE), 16384, 2, |_, v| v.iter_mut().for_each(|a| *a += dt));
}
