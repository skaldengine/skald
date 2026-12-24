//! Warum steht dieses Teil? Und je Ware: was entsteht, was gebraucht wird und was ginge.
use super::*;
use crate::desc::PartIs;

/// Eine Ware, Stück je Minute
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rate {
    /// Was entsteht und hereinkommt, was verbraucht und verkauft wird
    pub made: f32,
    pub used: f32,
    /// Was die Maschinen davon höchstens machen, und was andere höchstens verbrauchen
    pub could: f32,
    pub needs: f32,
}
impl Factory {
    /// Maschinen, die diese Ware machen
    pub(super) fn makers(&self, s: &Stage, g: usize) -> Vec<usize> {
        let t = &s.tables[MACHINES];
        let makes = |r: &usize| {
            let c = (t.u(RECIPE)[*r] as usize).checked_sub(1).map(|c| &self.list.recipes[c]);
            c.is_some_and(|c| c.makes.iter().any(|m| m.0 == g))
        };
        t.each().filter(makes).collect()
    }
    pub fn rate(&self, s: &Stage, g: usize) -> Rate {
        let t = &s.tables[MACHINES];
        let mut v = Rate { made: self.books.made_rate[g], used: self.books.used_rate[g], ..Rate::default() };
        for r in t.each() {
            let Some(c) = (t.u(RECIPE)[r] as usize).checked_sub(1) else { continue };
            let (runs, rec) = (self.list.rate(t.u(KIND)[r] as usize, c), &self.list.recipes[c]);
            let sum = |v: &[(usize, u32)]| v.iter().filter(|m| m.0 == g).map(|m| m.1 as f32).sum::<f32>() * runs;
            v.could += sum(&rec.makes);
            v.needs += sum(&rec.from);
        }
        v
    }
    fn good(&self, v: u32) -> &str {
        (v as usize).checked_sub(1).and_then(|g| self.list.goods.get(g)).map_or("nothing", |g| &g[..])
    }
    pub fn explain(&self, s: &Stage, table: usize, r: usize) -> String {
        match table {
            BELTS => self.explain_belt(s, r),
            ARMS => self.explain_arm(s, r),
            MACHINES => self.explain_machine(s, r),
            LINKS => self.explain_link(s, r),
            WAGONS => self.explain_wagon(s, r),
            _ => String::new(),
        }
    }
    fn explain_belt(&self, s: &Stage, r: usize) -> String {
        let (t, p) = (&s.tables[BELTS], self.part(s, BELTS, r));
        let most = self.list.pace(t.u(KIND)[r] as usize, s.tick);
        let mut v = vec![format!("{} {r}", p.name), format!("carries {:.0} of {most:.0} per minute", t.f(FLOW)[r])];
        if (0..4).all(|k| on(t.u(LOAD)[r], k) != 0) && t.f(FLOW)[r] < most * 0.5 {
            v.push("the goods on it wait for room ahead".into());
        }
        if p.is == PartIs::Tunnel && t.u(PAIR)[r] == 0 {
            v.push("its other end is missing or too far away".into());
        }
        if t.u(ONLY)[r] > 0 {
            v.push(format!("{} goes straight on, everything else to the sides", self.good(t.u(ONLY)[r])));
        }
        v.join(". ") + "."
    }
    fn explain_arm(&self, s: &Stage, r: usize) -> String {
        let (t, p, [from, to]) = (&s.tables[ARMS], self.part(s, ARMS, r), self.hands[r]);
        let name = |e: arms::End| if e.0 == 0 { "nothing".into() } else { self.part(s, e.0, e.1).name.clone() };
        let m = &s.tables[MACHINES];
        let full = to.0 == MACHINES && {
            let p = self.part(s, MACHINES, to.1);
            matches!(p.is, PartIs::Store | PartIs::Load) && !p.sells_any() && m.u(MADE)[to.1] >= p.desc.holds
        };
        let does = match t.u(STATE)[r] {
            CARRIES => format!("carries {}", self.good(t.u(HAND)[r])),
            HOLDS => format!("holds {} and finds no room for it", self.good(t.u(HAND)[r])),
            RETURNS => "swings back".into(),
            _ if from.0 == 0 || to.0 == 0 => "has nothing to take from or to give to".into(),
            _ if p.desc.power > 0.0 && self.power.share(self.power.arms[r]) <= 0.0 => "has no power".into(),
            _ if full => format!("waits: {} is full", name(to)),
            _ => format!("waits: {} has nothing that {} needs", name(from), name(to)),
        };
        format!("{} {r} from {} to {}. {does}.", p.name, name(from), name(to))
    }
    fn explain_machine(&self, s: &Stage, r: usize) -> String {
        let (t, p) = (&s.tables[MACHINES], self.part(s, MACHINES, r));
        let mut v = vec![format!("{} {r}", p.name)];
        if let Some(c) = (t.u(RECIPE)[r] as usize).checked_sub(1) {
            v.push(format!("makes {} at {:.0} % of what it could", self.list.recipes[c].name, t.f(BUSY)[r] * 100.0));
        }
        let missing = self.good(t.u(MISSING)[r]);
        match (p.is, t.u(STATE)[r]) {
            (PartIs::Machine, IDLE) if !p.recipes.is_empty() && t.u(RECIPE)[r] == 0 => v.push("has no recipe".into()),
            (PartIs::Machine, IDLE) => v.push("nobody needs its power".into()),
            (_, WAITS) => v.push(format!("waits for {missing}")),
            (_, CRAMMED) => v.push(format!("is full of {missing}, nobody takes it")),
            (_, DARK) if self.power.machines[r] == 0 => v.push("no pole reaches it".into()),
            (_, DARK) => v.push("there is no power".into()),
            (_, EMPTY) => v.push(format!("there is no {missing} left in the ground")),
            _ => {}
        }
        if p.desc.power > 0.0 && (0.01..0.98).contains(&t.f(POWERED)[r]) {
            v.push(format!("gets only {:.0} % of the power it needs", t.f(POWERED)[r] * 100.0));
        }
        let stock = self.list.goods.iter().enumerate().map(|(g, n)| (t.u(STOCK + g)[r], n)).filter(|n| n.0 > 0);
        let stock: Vec<String> = stock.map(|(k, n)| format!("{k} {n}")).collect();
        if !stock.is_empty() {
            v.push(format!("holds {}", stock.join(", ")));
        }
        if p.is != PartIs::Machine && t.u(ONLY)[r] > 0 {
            v.push(format!("takes only {}", self.good(t.u(ONLY)[r])));
        }
        v.join(". ") + "."
    }
    fn explain_link(&self, s: &Stage, r: usize) -> String {
        let (t, p) = (&s.tables[LINKS], self.part(s, LINKS, r));
        let own = match p.is {
            PartIs::Pole => {
                let n = self.power.nets.get((t.u(NET)[r] as usize).wrapping_sub(1)).copied().unwrap_or_default();
                format!("its net makes up to {:.0} power, {:.0} is wanted", n.free + n.burnt, n.demand)
            }
            PartIs::Pipe => format!("holds {} of {} {}", t.u(AMOUNT)[r], p.desc.holds, self.good(t.u(GOOD)[r])),
            _ => {
                let held = self.rails.held.get(r).is_some_and(|h| *h > 0);
                if held { "a wagon is on it".into() } else { "it is free".into() }
            }
        };
        format!("{} {r}. {own}.", p.name)
    }
    fn explain_wagon(&self, s: &Stage, r: usize) -> String {
        let (t, p) = (&s.tables[WAGONS], self.part(s, WAGONS, r));
        let load = format!("{} {}", t.u(AMOUNT)[r], self.good(t.u(GOOD)[r]));
        let stop = (t.u(TO)[r] as usize).checked_sub(1).filter(|m| s.tables[MACHINES].is_live(*m));
        let to = stop.map_or("nowhere".into(), |m| format!("{} {m}", self.part(s, MACHINES, m).name));
        let does = match t.u(TASK)[r] {
            FETCHES => format!("drives to {to} to load"),
            LOADS => format!("loads at {to}, {load} so far"),
            BRINGS => format!("brings {load} to {to}"),
            UNLOADS => format!("unloads {load} at {to}"),
            _ => "roams until a stop has enough to load".into(),
        };
        format!("{} {r}. {does}.", p.name)
    }
}
