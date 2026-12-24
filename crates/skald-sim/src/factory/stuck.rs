//! Wo ist der Engpass? Von der Maschine, die wartet, rückwärts bis zu dem, was wirklich fehlt. Rechnet nur, wenn
//! jemand fragt.
use super::*;
use crate::{
    desc::PartIs,
    town::{
        Stuck,
        chain::listed,
        stuck::{Cause, many, more, plural},
    },
};

/// Ab diesem Anteil der letzten Minute zählt eine Maschine als aufgehalten
const HELD: f32 = 0.3;
/// So ausgelastet schafft sie nicht mehr
const LIMIT: f32 = 0.85;

fn stuck(much: f32, what: String, (why, help): Cause) -> Option<Stuck> {
    (much > 0.0).then_some(Stuck { much: much.min(1.0), what, why, help })
}
impl Factory {
    /// Das Schlimmste zuerst. `None` = nichts hält diese Fabrik auf
    pub fn stuck(&self, s: &Stage) -> Option<Stuck> {
        let t = &s.tables[MACHINES];
        let all: Vec<usize> = t.each().filter(|r| self.part(s, MACHINES, *r).is == PartIs::Machine).collect();
        if all.is_empty() {
            let help = "build something that digs or buys, then a machine that uses it".into();
            return stuck(1.0, "Nothing is made".into(), ("there is no machine".into(), help));
        }
        let found = [
            self.no_recipe(s, &all),
            self.unplugged(s, &all),
            self.short_of_power(s),
            self.waiting(s, &all),
            self.piling_up(s, &all),
            self.few_wagons(s),
        ];
        found.into_iter().flatten().max_by(|a, b| a.much.total_cmp(&b.much))
    }
    fn no_recipe(&self, s: &Stage, all: &[usize]) -> Option<Stuck> {
        let t = &s.tables[MACHINES];
        let idle = |r: &&usize| t.u(RECIPE)[**r] == 0 && !self.part(s, MACHINES, **r).recipes.is_empty();
        let n = all.iter().filter(idle).count();
        let first = all.iter().find(idle)?;
        let p = self.part(s, MACHINES, *first);
        let help = format!("choose one, for example {}", self.list.recipes[p.recipes[0]].name);
        let what = format!("{} of {} stand still", n, many(all.len(), "machine"));
        stuck(n as f32 / all.len() as f32 * 0.9, what, ("they have no recipe".into(), help))
    }
    fn unplugged(&self, s: &Stage, all: &[usize]) -> Option<Stuck> {
        let t = &s.tables[MACHINES];
        let net = |r: usize| self.power.nets.get((self.power.machines[r] as usize).wrapping_sub(1));
        let lost = |r: &&usize| {
            let p = self.part(s, MACHINES, **r);
            p.desc.power > 0.0 && net(**r).is_none_or(|n| n.free + n.burnt <= 0.0)
        };
        let n = all.iter().filter(lost).count();
        let r = *all.iter().find(lost)?;
        let at = format!("near {:.0}, {:.0}", t.f(X)[r], t.f(Z)[r]);
        let cause = if self.power.machines[r] == 0 {
            (format!("no pole reaches the one {at}"), "set a pole beside it and join it to the others".into())
        } else {
            let fuel = self.list.parts.iter().find(|p| p.desc.gives > 0.0);
            let help = fuel.map_or("give a [part] gives, so that it makes power".into(), |p| {
                format!("build {} in reach of a pole, and see that it gets its fuel", many(1, &p.name))
            });
            (format!("nothing makes power for the one {at}"), help)
        };
        let what =
            format!("{} without power", if n == 1 { "One machine is".into() } else { format!("{n} machines are") });
        stuck(n as f32 / all.len() as f32, what, cause)
    }
    fn short_of_power(&self, s: &Stage) -> Option<Stuck> {
        let n = self.power.nets.iter().filter(|n| n.demand > 0.0 && n.free + n.burnt > 0.0);
        let n = n.min_by(|a, b| a.share.total_cmp(&b.share)).filter(|n| n.share < 0.98)?;
        let all = n.free + n.burnt;
        let what = format!("Machines run at {:.0} % speed", n.share * 100.0);
        let why = format!("they want {:.0} power and get {all:.0}", n.demand);
        let t = &s.tables[MACHINES];
        let cold = |r: &usize| self.part(s, MACHINES, *r).desc.gives > 0.0 && t.u(STATE)[*r] == WAITS;
        let cold: Vec<usize> = t.each().filter(cold).collect();
        let help = if let Some(r) = cold.first() {
            let good = (t.u(MISSING)[*r] as usize).checked_sub(1).map_or("fuel", |g| &self.list.goods[g]);
            format!("bring {good} to {} that burn nothing now", many(cold.len(), "generator"))
        } else {
            let maker = self.list.parts.iter().filter(|p| p.desc.gives > 0.0);
            let maker = maker.min_by(|a, b| (a.desc.cost / a.desc.gives).total_cmp(&(b.desc.cost / b.desc.gives)));
            maker.map_or("add a part that gives power".into(), |g| {
                format!("{} would do", more(((n.demand - all) / g.desc.gives).ceil().max(1.0) as usize, &g.name))
            })
        };
        stuck((1.0 - n.share) * 1.2, what, (why, help))
    }
    /// Maschinen, denen eine Zutat fehlt
    fn waiting(&self, s: &Stage, all: &[usize]) -> Option<Stuck> {
        let t = &s.tables[MACHINES];
        let mut lack = vec![0; self.list.goods.len()];
        for r in all.iter().filter(|r| t.f(LACK)[**r] > HELD) {
            if let Some(g) = (t.u(MISSING)[*r] as usize).checked_sub(1) {
                lack[g] += 1;
            }
        }
        let (n, g) = lack.iter().enumerate().map(|(g, n)| (*n, g)).max_by_key(|l| l.0).filter(|l| l.0 > 0)?;
        let (mut why, help) = self.trace(s, g);
        why.insert(0, format!("they wait for {}", self.list.goods[g]));
        let what = format!("{n} of {} stand still", many(all.len(), "machine"));
        stuck(n as f32 / all.len() as f32, what, (listed(&why), help))
    }
    /// Von einer Ware, die fehlt, bis zu dem, an dem es hängt
    fn trace(&self, s: &Stage, mut g: usize) -> (Vec<String>, String) {
        let (mut seen, mut chain) = (vec![], vec![]);
        let t = &s.tables[MACHINES];
        loop {
            seen.push(g);
            let good = &self.list.goods[g];
            let makers = self.makers(s, g);
            if makers.is_empty() {
                let bought = t.each().any(|r| self.part(s, MACHINES, r).buys[g] > 0.0);
                if bought {
                    chain.push(format!("too little of the bought {good} arrives"));
                    return (chain, "lay a second belt or a faster one from where it is bought, or earn more".into());
                }
                chain.push(format!("nothing makes {good}"));
                let who = |p: &&Part| p.recipes.iter().any(|c| self.list.recipes[*c].makes.iter().any(|m| m.0 == g));
                let part = self.list.parts.iter().find(who);
                return (
                    chain,
                    part.map_or(format!("give a [part] a recipe for {good}"), |p| {
                        format!("build {}", many(1, &p.name))
                    }),
                );
            }
            let mean = |c: usize| makers.iter().map(|r| t.f(c)[*r]).sum::<f32>() / makers.len() as f32;
            let name = &self.part(s, MACHINES, makers[0]).name;
            let state = |v: u32| makers.iter().filter(|r| t.u(STATE)[**r] == v).count();
            if state(EMPTY) * 2 > makers.len() {
                chain.push(format!("the ground under {} is empty", many(makers.len(), name)));
                return (chain, format!("move them to where there is still {good}"));
            }
            if state(DARK) * 2 > makers.len() {
                chain.push(format!("{} have no power", plural(name)));
                return (chain, "build more that makes power, or join them to a pole".into());
            }
            if mean(BUSY) > LIMIT {
                chain.push(format!("{} cannot make more {good}", many(makers.len(), name)));
                let r = self.rate(s, g);
                let each = (r.could / makers.len() as f32).max(1e-6);
                let n = ((r.needs - r.could) / each).ceil().max(1.0) as usize;
                return (chain, format!("{} would do", more(n, name)));
            }
            if mean(FULL) > HELD {
                chain.push(format!("{good} piles up in {}", plural(name)));
                return (chain, format!("more or faster arms, belts or wagons for {good} from there would help"));
            }
            let missing = makers
                .iter()
                .filter(|r| t.f(LACK)[**r] > HELD)
                .find_map(|r| (t.u(MISSING)[*r] as usize).checked_sub(1));
            match missing {
                Some(next) if !seen.contains(&next) => {
                    chain.push(format!("{} wait for {}", plural(name), self.list.goods[next]));
                    g = next;
                }
                Some(next) => {
                    chain.push(format!("{} wait for {}", plural(name), self.list.goods[next]));
                    return (chain, format!("put the first {} in by hand or buy it", self.list.goods[next]));
                }
                None => {
                    chain.push(format!("too little {good} arrives"));
                    return (chain, format!("see that a belt or an arm brings {good} to all of them"));
                }
            }
        }
    }
    /// Maschinen, die nichts loswerden
    fn piling_up(&self, s: &Stage, all: &[usize]) -> Option<Stuck> {
        let t = &s.tables[MACHINES];
        let full: Vec<usize> = all.iter().copied().filter(|r| t.f(FULL)[*r] > 0.5).collect();
        let r = *full.first()?;
        let c = (t.u(RECIPE)[r] as usize).checked_sub(1)?;
        let good = self.list.recipes[c].makes.first().map_or("goods", |m| &self.list.goods[m.0]);
        let what = format!("{} of {} are full", full.len(), many(all.len(), "machine"));
        let why = format!("more {good} is made than anyone takes");
        let help = format!("sell {good} or build something that uses it");
        stuck(full.len() as f32 / all.len() as f32 * 0.4, what, (why, help))
    }
    fn few_wagons(&self, s: &Stage) -> Option<Stuck> {
        let (t, w) = (&s.tables[MACHINES], &s.tables[WAGONS]);
        let is = |r: &usize| self.part(s, MACHINES, *r).is == PartIs::Load;
        let full = |r: &usize| t.u(MADE)[*r] as f32 > self.part(s, MACHINES, *r).desc.holds as f32 * 0.9;
        let (n, stuck_at) = (t.each().filter(is).count(), t.each().filter(is).filter(full).count());
        if stuck_at == 0 {
            return None;
        }
        let idle = w.each().filter(|r| w.u(TASK)[*r] == ROAMS).count();
        let cause = if idle > 0 {
            let help =
                "check that the rails lead from the loading stop to an unloading stop with room, and back".into();
            (format!("{} find no way or no room", many(idle, "wagon")), help)
        } else {
            let k = w.each().next().map_or("wagon", |r| &self.part(s, WAGONS, r).name);
            ("every wagon is busy".to_string(), format!("{} would help", more(1, k)))
        };
        stuck(0.35 * stuck_at as f32 / n as f32, format!("{stuck_at} of {} are full", many(n, "loading stop")), cause)
    }
}
