//! Eine Stadt, die woanders gerechnet wird: Hier stehen nur ihre Spalten. Die Listen dazu müssen trotzdem stimmen,
//! denn nach ihnen wird gezeichnet und gefragt, und vielleicht rechnet morgen diese Seite weiter.
use super::*;
use crate::roads::{Node, Seg};

impl Town {
    /// Leer, bis der erste Stand kommt
    pub(crate) fn blank(&mut self, s: &mut Stage, clock: &Clock) {
        (self.roads.nodes, self.roads.segs, self.roads.version) = (vec![], vec![], 0);
        self.traffic = Traffic::new(self.traffic.length, self.traffic.tick);
        self.zones.fill(0);
        self.undo = Default::default();
        self.events.clear();
        self.vacant.clear();
        self.fresh_built.clear();
        self.lay(s, vec![], vec![], u32::MAX);
        self.relist(s, clock);
    }
    /// Diese Straßen gelten jetzt
    pub(crate) fn lay(&mut self, s: &mut Stage, nodes: Vec<Node>, segs: Vec<Seg>, version: u32) {
        (self.roads.nodes, self.roads.segs, self.roads.version) = (nodes, segs, version);
        self.roads.sort_in(&s.ground);
        // Auch wenn dieselbe Zahl schon einmal galt
        self.routes.version = version.wrapping_sub(1);
        self.fresh(s);
    }
    /// Häuser kamen dazu oder verschwanden: alle Listen neu. Versorgt sind sie weiter so, wie es der andere sagt
    pub(crate) fn relist(&mut self, s: &mut Stage, clock: &Clock) {
        let served = s.tables[HOUSES].f(SERVED).to_vec();
        self.reset(s, clock);
        s.tables[HOUSES].f_mut(SERVED).copy_from_slice(&served);
        self.changed += 1;
    }
    /// Ehe sich eine Zeile ändert: aus allen Listen, in denen sie steht
    pub(crate) fn strike(&mut self, s: &Stage, table: usize, row: usize) {
        self.listed(s, table, row, take_out);
        let e = s.tables[table].u(EDGE)[row];
        if let (CARTS, Some(q)) = (table, self.traffic.lanes.get_mut(e.wrapping_sub(1) as usize)) {
            q.retain(|r| *r as usize != row);
        }
    }
    /// Und danach wieder hinein
    pub(crate) fn mirror_in(&mut self, s: &Stage, table: usize, row: usize) {
        if !s.tables[table].is_live(row) {
            return;
        }
        self.listed(s, table, row, put_in);
        let (e, since) = (s.tables[table].u(EDGE)[row], s.tables[table].u(SINCE));
        if let (CARTS, Some(q)) = (table, self.traffic.lanes.get_mut(e.wrapping_sub(1) as usize)) {
            // Eine Schlange: Wer eher auf die Kante kam, ist weiter vorn
            let k = q.iter().rposition(|r| since[*r as usize] <= since[row]).map_or(0, |k| k + 1);
            q.insert(k, row as u32);
        }
    }
    fn listed(&mut self, s: &Stage, table: usize, row: usize, f: fn(&mut Vec<u32>, usize)) {
        let one = |col: usize, list: &mut Vec<Vec<u32>>| {
            let h = s.tables[HOUSES].at(Id(s.tables[table].u(col)[row]));
            if let Some(l) = h.and_then(|h| list.get_mut(h)) {
                f(l, row);
            }
        };
        if table == CARTS {
            return one(OWNER, &mut self.carts);
        }
        one(HOME, &mut self.residents);
        one(JOB, &mut self.staff);
        if s.tables[table].u(EDGE)[row] == 0 {
            one(PLACE, &mut self.inside);
        }
    }
    /// Nur die Uhr und wo alle sind
    pub(crate) fn glance(&mut self, s: &mut Stage, clock: &Clock, turn: Option<usize>) {
        self.look_at(clock);
        self.places(s, turn);
    }
    /// Ab jetzt wird hier gerechnet: Jeder braucht eine Zeit, zu der er wieder an der Reihe ist
    pub(crate) fn go_on_alone(&mut self, s: &mut Stage, clock: &Clock) {
        self.look_at(clock);
        let (first, wide) = (self.now.tick + 1, self.now.per_hour);
        for t in [PEOPLE, CARTS] {
            for (r, u) in s.tables[t].u_mut(UNTIL).iter_mut().enumerate() {
                // Wer unterwegs ist, weiß es. Die in den Häusern kommen über die nächste Stunde verteilt dran
                if *u < first {
                    *u = first + r as u32 % wide;
                }
            }
        }
        self.relist(s, clock);
        self.count_vacant(s);
    }
}
