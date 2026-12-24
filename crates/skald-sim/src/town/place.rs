//! Bauen und abreißen: Passt es hier, was kostet es, und was geschieht mit allen, die es betrifft?
use super::{
    travel::{ahead, yaw},
    *,
};
use crate::{
    ground::{STEEP, WATER},
    roads::Spot,
    rule::CELLS,
    table::HEADING,
};

/// Abstand zwischen Straßenrand und Haus
pub(super) const FRONT: f32 = 1.0;

/// Antwort auf die Frage, ob etwas hierher passt
#[derive(Clone, Debug, Default)]
pub struct Fit {
    pub kind: usize,
    /// Leer = ja
    pub why: String,
    pub at: Vec2,
    pub yaw: f32,
    pub money: f32,
    pub spot: Option<Spot>,
    /// Der Platz ist gut, nur Geld oder Waren fehlen
    pub dear: bool,
}
impl Fit {
    pub fn ok(&self) -> bool {
        self.why.is_empty()
    }
    /// Für alles, was die Stadt nicht bezahlt
    pub(super) fn free(mut self) -> Self {
        if std::mem::take(&mut self.dear) {
            self.why.clear();
        }
        self
    }
}
/// Rechteck mit Drehung
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub at: Vec2,
    pub half: Vec2,
    pub right: Vec2,
}
impl Plan {
    pub fn new(at: Vec2, size: Vec2, yaw: f32) -> Self {
        let f = ahead(yaw);
        Self { at, half: size * 0.5, right: Vec2::new(-f.y, f.x) }
    }
    fn up(&self) -> Vec2 {
        self.right.perp()
    }
    pub fn corners(&self) -> [Vec2; 4] {
        let (r, u) = (self.right * self.half.x, self.up() * self.half.y);
        [self.at - r - u, self.at + r - u, self.at + r + u, self.at - r + u]
    }
    pub fn dist(&self, p: Vec2) -> f32 {
        let d = p - self.at;
        (Vec2::new(d.dot(self.right), d.dot(self.up())).abs() - self.half).max(Vec2::ZERO).length()
    }
    /// Abstand zum Rand, innen negativ
    pub fn edge(&self, p: Vec2) -> f32 {
        let d = p - self.at;
        let d = Vec2::new(d.dot(self.right), d.dot(self.up())).abs() - self.half;
        d.max(Vec2::ZERO).length() + d.max_element().min(0.0)
    }
    pub fn hits(&self, o: &Self) -> bool {
        // Ein Stück dürfen sie sich teilen: Häuser stehen Wand an Wand, in einer Kurve rücken sie hinten zusammen
        let d = o.at - self.at;
        [self.right, self.up(), o.right, o.up()].iter().all(|a| {
            let wide = |p: &Self| p.half.x * p.right.dot(*a).abs() + p.half.y * p.up().dot(*a).abs();
            d.dot(*a).abs() < wide(self) + wide(o) - 0.45
        })
    }
}
impl Town {
    pub fn plan_of(&self, s: &Stage, h: usize) -> Plan {
        Plan::new(self.at(s, HOUSES, h), self.works(s, h).size(), s.tables[HOUSES].f(HEADING)[h])
    }
    /// Passt dieses Haus hierher? Liegt eine Straße in der Nähe, rückt es an ihren Rand. Steht es dort schon, bleibt
    /// es: An einer Kreuzung rückte es sonst beim zweiten Fragen zur anderen hinüber, und was eben noch passte, passte
    /// nicht mehr
    pub fn fits(&self, s: &Stage, kind: usize, at: Vec2, turn: f32) -> Fit {
        let front = FRONT + self.list.works[kind].size().y * 0.5;
        let stands = |seg: u32| {
            let c = &self.roads.segs[seg as usize].curve;
            let s = c.nearest(at).0;
            let to = c.at(s) - at;
            let off = to.length() - self.roads.desc(seg).width * 0.5 - front;
            let turned = (yaw(to) - turn + 180.0).rem_euclid(360.0) - 180.0;
            (off.abs() < 0.1).then_some((turned.abs(), Spot { seg, s }, yaw(to)))
        };
        let all = self.roads.about(at, front + 14.0).into_iter().filter_map(stands);
        let Some((_, spot, yaw)) = all.min_by(|a, b| a.0.total_cmp(&b.0)) else { return self.moved(s, kind, at, turn) };
        self.judge(s, Fit { kind, at, yaw, spot: Some(spot), ..Fit::default() })
    }
    /// Erst die Straße, dann der Platz, dann das Geld
    fn judge(&self, s: &Stage, mut f: Fit) -> Fit {
        let w = &self.list.works[f.kind];
        let lost = (f.spot.is_none() && !w.desc.far).then(|| format!("a {} needs a street", w.name));
        let no = lost.or_else(|| self.blocked(s, f.kind, &f));
        f.money = w.desc.cost.money();
        let poor = if no.is_none() { self.too_dear(s, w, f.money) } else { None };
        f.dear = poor.is_some();
        f.why = no.or(poor).unwrap_or_default();
        f
    }
    /// Wie [`Town::fits`], immer an den Rand der nächsten Straße
    pub(crate) fn moved(&self, s: &Stage, kind: usize, at: Vec2, turn: f32) -> Fit {
        let size = self.list.works[kind].size();
        let mut f = Fit { kind, at, yaw: turn, ..Fit::default() };
        if let Some(h) = self.roads.nearest(at, size.y * 0.5 + 14.0) {
            let right = Vec2::new(-h.dir.y, h.dir.x);
            let side = if (at - h.at).dot(right) >= 0.0 { right } else { -right };
            f.at = h.at + side * (self.roads.desc(h.spot.seg).width * 0.5 + FRONT + size.y * 0.5);
            (f.yaw, f.spot) = (yaw(-side), Some(h.spot));
        }
        self.judge(s, f)
    }
    /// Genau hier, ohne zu rücken: für Pläne. Die Straße, zu der man hinausgeht, darf weiter weg sein
    pub fn placed(&self, s: &Stage, kind: usize, at: Vec2, yaw: f32) -> Fit {
        let reach = self.list.works[kind].size().y * 0.5 + 40.0;
        let spot = self.roads.nearest(at, reach).map(|h| h.spot);
        self.judge(s, Fit { kind, at, yaw, spot, ..Fit::default() })
    }
    pub(super) fn blocked(&self, s: &Stage, kind: usize, f: &Fit) -> Option<String> {
        let (w, g, c) = (&self.list.works[kind], &s.ground, &s.tables[CELLS]);
        let p = Plan::new(f.at, w.size(), f.yaw);
        if !p.corners().iter().all(|c| g.inside(*c)) {
            return Some("outside the area".into());
        }
        let limit = self.desc.ground().slope;
        for q in p.corners().into_iter().chain([p.at]) {
            let i = g.at(q.x, q.y);
            if c.f(WATER)[i] > 0.0 {
                return Some("under water".into());
            }
            if c.f(STEEP)[i] > limit {
                return Some("too steep".into());
            }
        }
        if let Some(on) = &w.on {
            if s.value(on, g.at(f.at.x, f.at.y)) == 0.0 {
                return Some(format!("needs ground with {}", w.desc.on.as_ref().map_or("", |f| &f.0)));
            }
        }
        let reach = w.size().length() * 0.5;
        let mut hit = None;
        self.all.spots.each(f.at, reach + self.widest(), |h, _, _| {
            if hit.is_none() && s.tables[HOUSES].is_live(h as usize) && p.hits(&self.plan_of(s, h as usize)) {
                hit = Some(h as usize);
            }
        });
        // Was in diesem Schritt gebaut wurde, steht noch nicht in den Gruppen
        let new = || self.fresh_built.iter().map(|h| *h as usize);
        let hit = hit.or_else(|| new().find(|h| s.tables[HOUSES].is_live(*h) && p.hits(&self.plan_of(s, *h))));
        if let Some(h) = hit {
            return Some(format!("a {} is in the way", self.works(s, h).name));
        }
        for seg in self.roads.about(f.at, reach + 6.0) {
            let half = self.roads.desc(seg).width * 0.5 + FRONT * 0.5;
            if self.roads.segs[seg as usize].curve.pts.iter().any(|q| p.dist((*q).into()) < half) {
                return Some("a street is in the way".into());
            }
        }
        None
    }
    fn widest(&self) -> f32 {
        self.list.works.iter().map(|w| w.size().length() * 0.5).fold(0.0, f32::max)
    }
    fn too_dear(&self, s: &Stage, w: &Works, money: f32) -> Option<String> {
        if (self.books.money as f32) < money {
            return Some(format!("costs {money:.0}, the town has {:.0}", self.books.money));
        }
        w.cost.iter().find_map(|(g, n)| self.too_few(s, *g, *n))
    }
    /// Liegt von dieser Ware nicht genug in den Lagern?
    pub(super) fn too_few(&self, s: &Stage, g: usize, n: f32) -> Option<String> {
        let t = &s.tables[HOUSES];
        let free = |h: usize| (t.f(self.list.stock(g))[h] - t.f(self.list.held(g))[h]).max(0.0);
        let have: f32 = t.each().filter(|h| self.works(s, *h).desc.homes == 0).map(free).sum();
        (have < n).then(|| format!("needs {n:.0} {}, there are {have:.0}", self.list.goods[g]))
    }
    /// Hinstellen, ohne zu fragen und ohne zu bezahlen
    pub(crate) fn put_up(&mut self, s: &mut Stage, f: &Fit) -> Option<usize> {
        let id = s.tables[HOUSES].spawn()?;
        let (h, w) = (id.row(), self.list.works[f.kind].clone());
        let luck = Dice::new(s.seed, h as u32, 0x100C).bits(self.now.tick);
        let t = &mut s.tables[HOUSES];
        t.put(h, f.at, f.yaw);
        t.u_mut(KIND)[h] = f.kind as u32;
        (t.u_mut(SEG)[h], t.f_mut(AT)[h]) = f.spot.map_or((0, 0.0), |p| (p.seg + 1, p.s));
        t.u_mut(LOOK)[h] = luck;
        t.u_mut(WANTS)[h] = w.desc.workers;
        for (n, f) in &w.desc.fields {
            if let (crate::desc::FieldDesc::Number(f), Some(c)) = (f, s.tables[HOUSES].col(n)) {
                s.tables[HOUSES].cols[c].set(h, f.0.parse().unwrap_or(0.0));
            }
        }
        for l in [&mut self.residents, &mut self.staff, &mut self.inside, &mut self.carts] {
            l.resize(l.len().max(h + 1), vec![]);
            l[h].clear();
        }
        let start = self.capital(&w);
        s.tables[HOUSES].f_mut(CASH)[h] = start;
        self.books.flow("invested", start);
        for _ in 0..w.carts {
            let Some(c) = s.tables[CARTS].spawn() else { break };
            let t = &mut s.tables[CARTS];
            t.put(c.row(), f.at, f.yaw);
            (t.u_mut(OWNER)[c.row()], t.u_mut(PLACE)[c.row()]) = (id.0, id.0);
            put_in(&mut self.carts[h], c.row());
        }
        self.stale = true;
        self.fresh_built.push(h as u32);
        self.changed += 1;
        Some(h)
    }
    /// Kosten bezahlen: Geld und Waren aus den Lagern der Stadt. `k` = -1 gibt es zurück
    pub(crate) fn bill(&mut self, s: &mut Stage, kind: usize, k: f32) {
        let w = self.list.works[kind].clone();
        let money = w.desc.cost.money() * k;
        self.books.town("building", -money as f64);
        self.books.flow("built", -money);
        let homes = |t: &Self, s: &Stage, h: usize| t.works(s, h).desc.homes > 0;
        for (g, n) in w.cost.iter().copied() {
            let (stock, held) = (self.list.stock(g), self.list.held(g));
            let mut left = n * k;
            for h in s.tables[HOUSES].each().collect::<Vec<_>>() {
                if left == 0.0 || homes(self, s, h) {
                    continue;
                }
                let t = &mut s.tables[HOUSES];
                // Zurückgegebenes nimmt der erste, der so etwas lagert
                let take = if left > 0.0 { left.min((t.f(stock)[h] - t.f(held)[h]).max(0.0)) } else { left };
                t.f_mut(stock)[h] += -take;
                left -= take;
            }
            self.books.built[g] += (n * k - left) as f64;
        }
    }
    /// Ein Haus verschwindet mit allem, was daran hängt
    pub fn take_down(&mut self, s: &mut Stage, h: usize) {
        let spot = self.spot(s, h);
        for r in self.staff[h].clone() {
            self.quit(s, r as usize);
        }
        for r in self.residents[h].clone() {
            self.move_out(s, r as usize);
        }
        let inside = std::mem::take(&mut self.inside[h]);
        let cash = s.tables[HOUSES].f(CASH)[h];
        self.books.town("closed firms", cash as f64);
        for g in 0..self.list.goods.len() {
            self.books.lost[g] += s.tables[HOUSES].f(self.list.stock(g))[h] as f64;
        }
        let carts = std::mem::take(&mut self.carts[h]);
        s.tables[HOUSES].remove(h);
        for c in carts {
            self.call_off(s, c as usize);
        }
        for r in inside {
            // Hinaus auf die Straße und nach Hause
            let r = r as usize;
            s.tables[PEOPLE].u_mut(PLACE)[r] = 0;
            s.tables[PEOPLE].u_mut(CAME)[r] = 0;
            let home = self.house(s, PEOPLE, r, HOME);
            let live = |p: Spot| self.roads.segs[p.seg as usize].live;
            match (home, spot.filter(|p| live(*p))) {
                (Some(to), Some(p)) => {
                    s.tables[PEOPLE].u_mut(PLACE)[r] = s.tables[HOUSES].id(to).0;
                    (s.tables[PEOPLE].u_mut(DOING)[r], s.tables[PEOPLE].u_mut(STAY)[r]) = (AT_HOME, 0);
                    self.take_road(s, PEOPLE, r, p, to);
                }
                _ => self.ring(s, PEOPLE, r, self.now.tick + 1),
            }
        }
        self.stale = true;
        self.changed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_to_wall_is_fine() {
        let a = Plan::new(Vec2::ZERO, Vec2::new(8.0, 10.0), 0.0);
        assert!(!a.hits(&Plan::new(Vec2::new(8.0, 1.0), Vec2::new(8.0, 10.0), 0.0)));
        assert!(a.hits(&Plan::new(Vec2::new(7.0, 1.0), Vec2::new(8.0, 10.0), 0.0)));
        assert!(a.hits(&Plan::new(Vec2::new(8.0, 1.0), Vec2::new(8.0, 10.0), 45.0)));
        assert!((a.dist(Vec2::new(7.0, 9.0)) - 5.0).abs() < 1e-4);
        let b = Plan::new(Vec2::ZERO, Vec2::new(8.0, 10.0), 90.0);
        assert!((b.dist(Vec2::new(7.0, 0.0)) - 2.0).abs() < 1e-4);
    }
}
