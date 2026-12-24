//! Unterwegs sein: von Haus zu Haus über die Straßen, ein Ereignis je Kante. Wer keinen Weg hat, geht quer hinüber.
use super::*;
use crate::{
    roads::{Leg, Spot},
    table::{HEADING, Table},
};
use skald_work::gather;

pub(crate) fn ahead(yaw: f32) -> Vec2 {
    let (s, c) = crate::exact::sin_cos(yaw.to_radians());
    Vec2::new(-s, -c)
}
pub(crate) fn yaw(d: Vec2) -> f32 {
    crate::exact::atan2(-d.x, -d.y).to_degrees()
}
impl Town {
    /// Wo ein Haus an der Straße liegt
    pub(crate) fn spot(&self, s: &Stage, house: usize) -> Option<Spot> {
        let t = &s.tables[HOUSES];
        let seg = t.u(SEG)[house].checked_sub(1)?;
        Some(Spot { seg, s: t.f(AT)[house] })
    }
    pub fn door(&self, s: &Stage, house: usize) -> Vec2 {
        let deep = self.works(s, house).desc.size[1];
        self.at(s, HOUSES, house) + ahead(s.tables[HOUSES].f(HEADING)[house]) * deep * 0.5
    }
    /// Meter zwischen zwei Häusern
    pub(crate) fn far(&self, s: &Stage, a: usize, b: usize) -> f32 {
        let ways = self.spot(s, a).zip(self.spot(s, b));
        let way = ways.and_then(|(a, b)| self.routes.dist(&self.roads, a, b));
        way.unwrap_or_else(|| self.at(s, HOUSES, a).distance(self.at(s, HOUSES, b)) * 1.3)
    }
    fn speed(&self, table: usize) -> f32 {
        let v = if table == PEOPLE { self.people.walk } else { self.desc.carts.as_ref().map_or(3.0, |c| c.speed) };
        // Wer gar nicht vorankommt, wäre nie da
        v.max(0.05)
    }
    /// Stunden für diesen Weg
    pub(crate) fn hours(&self, s: &Stage, table: usize, a: usize, b: usize) -> f32 {
        self.far(s, a, b) / (self.speed(table) * self.now.dt * self.now.per_hour as f32)
    }
    /// Aus `from` hinaus zum Haus `to`
    pub(crate) fn set_out(&mut self, s: &mut Stage, table: usize, row: usize, from: usize, to: usize) {
        s.tables[table].u_mut(PLACE)[row] = s.tables[HOUSES].id(to).0;
        match self.spot(s, from) {
            Some(a) => {
                self.take_road(s, table, row, a, to);
                s.tables[table].u_mut(OUT)[row] = s.tables[HOUSES].id(from).0;
            }
            None => {
                let door = self.door(s, from);
                self.cross(s, table, row, door, to);
            }
        }
    }
    /// Von einer Stelle der Straße zum Haus `to`
    pub(crate) fn take_road(&mut self, s: &mut Stage, table: usize, row: usize, a: Spot, to: usize) {
        // Wer unterwegs umkehrt, kommt aus keinem Haus
        s.tables[table].u_mut(OUT)[row] = 0;
        let b = self.spot(s, to);
        let edge = b.and_then(|b| self.routes.first(&self.roads, a, b));
        let Some((edge, b)) = edge.zip(b) else {
            let p = self.roads.segs[a.seg as usize].curve.at(a.s);
            return self.cross(s, table, row, p, to);
        };
        if table == CARTS {
            self.traffic.enter(edge, row as u32);
        }
        self.leg(s, table, row, edge, a.s, b, 0);
    }
    pub(crate) fn cross(&mut self, s: &mut Stage, table: usize, row: usize, from: Vec2, to: usize) {
        let t = &mut s.tables[table];
        (t.u_mut(EDGE)[row], t.f_mut(FROM)[row], t.f_mut(TO)[row]) = (DIRECT, from.x, from.y);
        t.u_mut(SINCE)[row] = self.now.tick;
        let way = from.distance(self.door(s, to)) / (self.speed(table) * self.now.dt);
        self.ring(s, table, row, self.now.tick + way.ceil() as u32);
    }
    /// Ein Stück Weg beginnen
    #[allow(clippy::too_many_arguments)]
    fn leg(&mut self, s: &mut Stage, table: usize, row: usize, edge: u32, from: f32, to: Spot, prev: u32) {
        let last = edge / 2 == to.seg;
        let end = if last {
            to.s
        } else if edge & 1 == 1 {
            0.0
        } else {
            self.roads.len(edge / 2)
        };
        let next = if last { None } else { self.routes.next(&self.roads, self.roads.head(edge), to.seg) };
        let t = &mut s.tables[table];
        (t.f_mut(FROM)[row], t.f_mut(TO)[row]) = (from, end);
        (t.u_mut(EDGE)[row], t.u_mut(PREV)[row]) = (edge + 1, prev);
        (t.u_mut(NEXT)[row], t.u_mut(SINCE)[row]) = (next.map_or(0, |n| n + 1), self.now.tick);
        let ticks = self.ticks(table, edge, (end - from).abs());
        self.ring(s, table, row, self.now.tick + ticks);
    }
    /// Schritte für so viele Meter auf dieser Kante
    pub(crate) fn ticks(&self, table: usize, edge: u32, way: f32) -> u32 {
        let v = self.speed(table) * self.roads.desc(edge / 2).speed.max(0.05);
        (way / (v * self.now.dt)).ceil() as u32
    }
    /// Am Ende eines Stücks. `true` = angekommen
    pub(crate) fn go_on(&mut self, s: &mut Stage, table: usize, row: usize) -> bool {
        let t = &s.tables[table];
        let (e, next) = (t.u(EDGE)[row], t.u(NEXT)[row]);
        if e == DIRECT {
            return true;
        }
        let edge = e - 1;
        let to = self.house(s, table, row, PLACE).and_then(|h| self.spot(s, h));
        let Some(to) = to.filter(|_| next > 0) else {
            if table == CARTS {
                self.off_road(s, row);
            }
            return true;
        };
        // Der Baum kann sich seit dem Beginn geändert haben: Es gilt, was angekündigt war
        let next = next - 1;
        if table == CARTS {
            let there = t.u(SINCE)[row] + self.ticks(CARTS, edge, (t.f(TO)[row] - t.f(FROM)[row]).abs());
            let mut wake = vec![];
            let ok = self.traffic.pass(&self.roads, edge, next, row as u32, there, self.now.tick, &mut wake);
            self.rouse(s, wake);
            if !ok {
                return false;
            }
        }
        let from = if next & 1 == 1 { self.roads.len(next / 2) } else { 0.0 };
        self.leg(s, table, row, next, from, to, e);
        false
    }
    /// Karren wecken, aber keinen, der noch gar nicht am Ende ist
    pub(crate) fn rouse(&mut self, s: &mut Stage, wake: Vec<(u32, u32)>) {
        for (r, tick) in wake {
            let (t, r) = (&s.tables[CARTS], r as usize);
            let e = t.u(EDGE)[r];
            if !t.is_live(r) || e == 0 || e == DIRECT {
                continue;
            }
            let there = t.u(SINCE)[r] + self.ticks(CARTS, e - 1, (t.f(TO)[r] - t.f(FROM)[r]).abs());
            let (tick, until) = (tick.max(there), t.u(UNTIL)[r]);
            if until <= self.now.tick || tick < until {
                self.ring(s, CARTS, r, tick);
            }
        }
    }
    /// Einen Karren aus den Schlangen nehmen
    pub(crate) fn off_road(&mut self, s: &mut Stage, row: usize) {
        let (e, next) = (s.tables[CARTS].u(EDGE)[row], s.tables[CARTS].u(NEXT)[row]);
        if e > 0 && e != DIRECT {
            let mut wake = vec![];
            self.traffic.forget(e - 1, next.checked_sub(1), row as u32, self.now.tick, &mut wake);
            self.rouse(s, wake);
        }
    }
    /// Stelle auf der Straße, an der jemand gerade ist
    pub(crate) fn underway(&self, s: &Stage, table: usize, row: usize) -> Option<Spot> {
        let t = &s.tables[table];
        let e = t.u(EDGE)[row];
        if e == 0 || e == DIRECT {
            return None;
        }
        let (a, b) = (t.f(FROM)[row], t.f(TO)[row]);
        let way = self.free(t, table, row, 0.0).min((b - a).abs());
        Some(Spot { seg: (e - 1) / 2, s: a + (b - a).signum() * way })
    }
    /// Meter seit dem Beginn des Stücks bei freier Bahn
    fn free(&self, t: &Table, table: usize, row: usize, part: f32) -> f32 {
        let e = t.u(EDGE)[row];
        let k = if e == DIRECT { 1.0 } else { self.roads.desc((e - 1) / 2).speed.max(0.05) };
        let ticks = self.now.tick.saturating_sub(t.u(SINCE)[row]) as f32 + part;
        ticks.max(0.0) * self.now.dt * self.speed(table) * k
    }
    /// Ort und Richtung eines Menschen, der unterwegs ist. `part`: Anteil am nächsten Schritt
    pub fn walker(&self, s: &Stage, row: usize, part: f32) -> Option<(Vec2, Vec2, f32)> {
        let t = &s.tables[PEOPLE];
        let e = t.u(EDGE)[row];
        if e == 0 {
            return None;
        }
        let way = self.free(t, PEOPLE, row, part);
        let to = self.house(s, PEOPLE, row, PLACE);
        if e == DIRECT {
            return Some(self.straight(t, row, way, self.door(s, to?)));
        }
        let luck = t.u(LUCK)[row];
        let wide = self.roads.desc((e - 1) / 2).width * 0.5;
        // Am Rand, jeder auf seiner Spur
        let lane = (wide - 0.5 - (luck >> 4 & 255) as f32 / 255.0 * wide * 0.55).max(0.2);
        let side = if luck & 1 == 1 { lane } else { -lane };
        let l = leg_of(t, row);
        let (mut p, mut d) = self.roads.pose(&l, way, side);
        // Das erste und letzte Stück führt von der Tür an den Rand und zurück
        let left = (l.len() - way).max(0.0);
        // Steht das Haus weiter weg, etwa auf einem Platz, geht es schräg hinüber
        let near = |p: Vec2, h: usize, k: f32, back: f32| {
            let door = self.door(s, h);
            let (far, over) = (door.distance(p), door - p);
            let t = (1.0 - k / far.max(3.0)).clamp(0.0, 1.0);
            // Über einen Platz geht jeder in einem anderen Bogen, sonst liefen alle hintereinander her
            let arc = ((luck >> 20 & 255) as f32 / 255.0 - 0.5) * (far - 5.0).max(0.0) * 0.6;
            let q = p + over * t + over.perp().normalize_or_zero() * arc * crate::exact::sin(t * std::f32::consts::PI);
            (q, (d + (q - p) * 0.4 * back).normalize_or(d))
        };
        if let (0, Some(h)) = (l.next, to) {
            (p, d) = near(p, h, left, 1.0);
        } else if let (0, Some(h)) = (l.prev, self.house(s, PEOPLE, row, OUT)) {
            (p, d) = near(p, h, way, -1.0);
        }
        Some((p, d, way))
    }
    fn straight(&self, t: &Table, row: usize, way: f32, to: Vec2) -> (Vec2, Vec2, f32) {
        let from = Vec2::new(t.f(FROM)[row], t.f(TO)[row]);
        let d = (to - from).normalize_or(Vec2::X);
        (from + d * way.min(from.distance(to)), d, way)
    }
    /// Alle Karren auf den Straßen: Zeile, Ort, Richtung, Meter
    pub fn wagons(&self, s: &Stage, part: f32) -> Vec<(u32, Vec2, Vec2, f32)> {
        let t = &s.tables[CARTS];
        // Die meisten Stücke sind leer, die sind schneller aussortiert als verteilt
        let busy = |e: &u32| !self.traffic.lanes[*e as usize].is_empty();
        let edges: Vec<u32> = (0..self.traffic.lanes.len() as u32).filter(busy).collect();
        let mut out: Vec<_> = gather(edges.len(), 32, |some, v| {
            for e in edges[some].iter().copied() {
                let desc = self.roads.desc(e / 2);
                let lanes = desc.lanes.max(1) as f32;
                let start = |r: usize| {
                    let a = t.f(FROM)[r];
                    if e & 1 == 1 { self.roads.len(e / 2) - a } else { a }
                };
                let free = |r: u32| {
                    let r = r as usize;
                    start(r) + self.free(t, CARTS, r, part).min(leg_of(t, r).len())
                };
                self.traffic.places(&self.roads, e, free, |r, s, lane| {
                    let side = desc.width * 0.5 * (lane as f32 + 0.5) / lanes;
                    let l = leg_of(t, r as usize);
                    let way = (s - start(r as usize)).max(0.0);
                    let (p, d) = self.roads.pose(&l, way, side);
                    v.push((r, p, d, way));
                });
            }
        });
        for r in t.each().filter(|r| t.u(EDGE)[*r] == DIRECT) {
            if let Some(h) = self.house(s, CARTS, r, PLACE) {
                let (p, d, w) = self.straight(t, r, self.free(t, CARTS, r, part), self.door(s, h));
                out.push((r as u32, p, d, w));
            }
        }
        out
    }
    /// Orte in die Tabellen schreiben, für Regeln und Skripte. `turn`: nur, wer in dieser Runde von [`TURNS`] dran ist
    pub fn places(&self, s: &mut Stage, turn: Option<usize>) {
        let n = s.tables[PEOPLE].rows();
        let some = turn.map_or(0..n, |k| n * k / TURNS..n * (k + 1) / TURNS);
        let first = some.start;
        let one = |r: usize| {
            let t = &s.tables[PEOPLE];
            if !t.is_live(r) {
                return None;
            }
            let here = || self.house(s, PEOPLE, r, PLACE).map(|h| (self.at(s, HOUSES, h), Vec2::Y));
            self.walker(s, r, 0.0).map(|w| (w.0, w.1)).or_else(here)
        };
        let all: Vec<Option<(Vec2, Vec2)>> =
            gather(some.len(), 1024, |part, out| out.extend(part.map(|k| one(first + k))));
        let wagons = if turn.is_none_or(|k| k == 0) { self.wagons(s, 0.0) } else { vec![] };
        let mut put = |t: usize, r: usize, p: Vec2, d: Vec2| {
            let t = &mut s.tables[t];
            (t.f_mut(X)[r], t.f_mut(Z)[r], t.f_mut(HEADING)[r]) = (p.x, p.y, yaw(d));
        };
        all.iter()
            .enumerate()
            .filter_map(|(r, p)| p.map(|p| (first + r, p)))
            .for_each(|(r, (p, d))| put(PEOPLE, r, p, d));
        wagons.into_iter().for_each(|(r, p, d, _)| put(CARTS, r as usize, p, d));
    }
}
/// In so vielen Schritten kommt jeder einmal dran, der nicht verfolgt wird
pub const TURNS: usize = 16;
fn leg_of(t: &Table, row: usize) -> Leg {
    Leg { edge: t.u(EDGE)[row] - 1, from: t.f(FROM)[row], to: t.f(TO)[row], prev: t.u(PREV)[row], next: t.u(NEXT)[row] }
}
