//! Listen, die aus den Spalten entstehen: wer wo wohnt, arbeitet und steht, welche Häuser was anbieten.
use super::{Town, Works, col::*, put_in};
use crate::{
    clock::Clock,
    rule::Stage,
    spots::Spots,
    table::{Id, X, Z},
};

/// Wer etwas Bestimmtes anbietet, nach Orten sortiert
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub rows: Vec<u32>,
    pub spots: Spots,
}
impl Town {
    /// Listen und Wecker aus den Spalten neu aufbauen
    pub(crate) fn reset(&mut self, s: &mut Stage, clock: &Clock) {
        self.look_at(clock);
        self.stale = true;
        for l in [&mut self.residents, &mut self.staff, &mut self.inside, &mut self.carts] {
            *l = vec![vec![]; s.tables[HOUSES].rows()];
        }
        self.wheels = Default::default();
        for (k, t) in [PEOPLE, CARTS].into_iter().enumerate() {
            for r in s.tables[t].each() {
                self.wheels[k].add(r, s.tables[t].u(UNTIL)[r]);
            }
        }
        for r in s.tables[PEOPLE].each() {
            for (col, list) in [(HOME, &mut self.residents), (JOB, &mut self.staff)] {
                if let Some(h) = s.tables[HOUSES].at(Id(s.tables[PEOPLE].u(col)[r])) {
                    put_in(&mut list[h], r);
                }
            }
            if let (Some(h), 0) = (s.tables[HOUSES].at(Id(s.tables[PEOPLE].u(PLACE)[r])), s.tables[PEOPLE].u(EDGE)[r]) {
                put_in(&mut self.inside[h], r);
            }
        }
        for c in s.tables[CARTS].each() {
            if let Some(h) = s.tables[HOUSES].at(Id(s.tables[CARTS].u(OWNER)[c])) {
                put_in(&mut self.carts[h], c);
            }
        }
        self.find_fires(s);
        self.fresh(s);
    }
    /// Nach Änderungen: Wege, Gruppen, Leitungen
    pub fn fresh(&mut self, s: &mut Stage) {
        if self.routes.version != self.roads.version {
            self.routes.rebuild(&self.roads);
            self.traffic.fit(&self.roads);
        }
        if !std::mem::take(&mut self.stale) {
            return;
        }
        let t = &s.tables[HOUSES];
        let n = t.rows();
        for l in [&mut self.residents, &mut self.staff, &mut self.inside, &mut self.carts] {
            l.resize(n, vec![]);
        }
        let group = |good: &dyn Fn(&Works) -> bool| {
            let ok: Vec<u32> =
                (0..n).map(|r| (t.is_live(r) && good(&self.list.works[t.u(KIND)[r] as usize])) as u32).collect();
            let mut spots = Spots::default();
            spots.build_from(&ok, t.f(X), t.f(Z), 48.0);
            Group { rows: (0..n as u32).filter(|r| ok[*r as usize] != 0).collect(), spots }
        };
        self.tagged = self.list.tags.iter().map(|t| group(&|w| w.is_a(t))).collect();
        let g = 0..self.list.goods.len();
        let has = |w: &Works, g: usize| w.makes.contains(&g) || w.keeps.contains(&g);
        let sent = |w: &Works, g: usize| w.gate && self.list.sells_out[g] > 0.0;
        self.makers = g.clone().map(|g| group(&|w| has(w, g) || sent(w, g))).collect();
        self.shops = g.map(|g| group(&|w| w.sells.contains(&g))).collect();
        self.all = group(&|_| true);
        self.fresh_built.clear();
        self.feed(s);
    }
}
