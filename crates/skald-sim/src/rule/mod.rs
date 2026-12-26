mod act;
mod ask;
mod build;
mod compile;
mod desc;
mod init;
mod math;
mod parse;
mod program;
mod run;

pub use act::Happening;
pub use ask::Ask;
pub use build::said;
pub use compile::{CELLS, Compiler, Scope};
pub use desc::{Formula, Remove, RuleDesc, SpawnDesc};
pub use init::Init;
pub use math::N;
pub use program::Program;
pub use run::{Env, Now, Regs, Rows, slope};

use crate::{
    flow::Flow,
    ground::Ground,
    spots::Spots,
    table::{Id, Table},
};
use program::{Reg, Val};
use skald_work::{chunks, gather};

pub const CHUNK: usize = 4096;

pub struct Stage {
    pub tables: Vec<Table>,
    pub ground: Ground,
    pub spots: Vec<Spots>,
    pub spotted: Vec<u32>,
    pub flows: Vec<Flow>,
    pub params: Vec<(String, f32)>,
    pub goals: Vec<String>,
    pub inits: Vec<Init>,
    pub kept: std::ops::Range<usize>,
    pub leaving: Vec<(usize, Id)>,
    pub now: Now,
    pub tick: f32,
    pub seed: u64,
}
impl Stage {
    pub fn env(&self, own: usize, dt: f32) -> Env<'_> {
        Env {
            tables: &self.tables,
            own,
            ground: self.ground,
            spots: &self.spots,
            flows: &self.flows,
            params: &self.params,
            time: self.now,
            dt,
            seed: self.seed,
        }
    }
    pub fn scope(&self, own: usize) -> Scope<'_> {
        Scope { tables: &self.tables, own, params: &self.params, goals: &self.goals }
    }
    pub fn spot(&mut self, table: usize, cell: f32) {
        if self.spotted[table] != self.now.tick {
            self.spotted[table] = self.now.tick;
            self.spots[table].build(&self.tables[table], cell);
        }
    }
    pub fn look_around(&mut self, p: &Program) {
        p.near.iter().for_each(|(t, r)| self.spot(*t, r.clamp(1.0, 64.0)));
    }
    fn take(&mut self, table: usize, row: usize) {
        if self.kept.contains(&table) {
            let id = self.tables[table].id(row);
            self.leaving.push((table, id));
        } else {
            self.tables[table].remove(row);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub name: String,
    pub table: usize,
    period: u32,
    dt: f32,
    head: Program,
    when: Option<Reg>,
    claim: Option<(Reg, usize)>,
    body: Program,
    set: Vec<(usize, Val)>,
    cell: Option<Reg>,
    add: Vec<(usize, Reg)>,
    to: Option<(Reg, usize)>,
    give: Vec<(usize, Reg)>,
    spawn: Option<Birth>,
    remove: Remove,
    event: Option<String>,
    pub touched: u64,
    pub spent: u64,
    pub gone: u64,
    pub born: u64,
}
#[derive(Clone, Debug)]
struct Birth {
    table: usize,
    count: Reg,
    set: Vec<(usize, Val)>,
    around: f32,
}
#[derive(Default)]
struct Part {
    rows: Vec<u32>,
    claims: Vec<u32>,
    set: Vec<Vec<u32>>,
    cell: Vec<u32>,
    add: Vec<Vec<f32>>,
    to: Vec<u32>,
    give: Vec<Vec<f32>>,
    count: Vec<f32>,
    born: Vec<Vec<u32>>,
}

impl Rule {
    pub fn takes(&self) -> Option<usize> {
        match self.remove {
            Remove::No => None,
            Remove::Me => Some(self.table),
            Remove::Claimed => self.claim.map(|c| c.1),
        }
    }
    pub fn bears(&self) -> Option<usize> {
        self.spawn.as_ref().map(|b| b.table)
    }
    pub fn run(&mut self, s: &mut Stage, out: &mut Vec<Happening>) {
        let start = skald_work::Instant::now();
        let rows = s.tables[self.table].rows();
        if s.tables[self.table].count() == 0 {
            return;
        }
        s.look_around(&self.head);
        s.look_around(&self.body);
        let env = s.env(self.table, self.dt);
        let mut parts: Vec<Part> = gather(rows.div_ceil(CHUNK), 2, |some, out| {
            let mut g = Regs::default();
            out.extend(some.map(|c| self.find(&env, c, rows, &mut g)));
        });
        if let Some((_, t)) = self.claim {
            let mut taken = vec![false; s.tables[t].rows()];
            for p in &mut parts {
                let mut first = |id: &u32| !std::mem::replace(&mut taken[crate::table::Id(*id).row()], true);
                let won: Vec<bool> = p.claims.iter().map(&mut first).collect();
                let mut k = won.iter();
                p.rows.retain(|_| *k.next().unwrap());
                let mut k = won.iter();
                p.claims.retain(|_| *k.next().unwrap());
            }
        }
        let env = s.env(self.table, self.dt);
        chunks(&mut parts, 2, 1, |_, some| {
            let mut g = Regs::default();
            some.iter_mut().for_each(|p| self.work(&env, p, &mut g));
        });
        self.touched = parts.iter().map(|p| p.rows.len() as u64).sum();
        let (gone, born) = self.act(s, parts, out);
        (self.gone, self.born) = (self.gone + gone as u64, self.born + born as u64);
        self.spent = start.elapsed().as_nanos() as u64;
    }
    fn find(&self, e: &Env, c: usize, rows: usize, g: &mut Regs) -> Part {
        let (from, to) = (c * CHUNK, ((c + 1) * CHUNK).min(rows));
        let (t, n) = (&e.tables[self.table], self.period as usize);
        let first = from + (n - (from + e.time.tick as usize) % n) % n;
        let mut p = Part { rows: Vec::with_capacity((to - from) / n + 1), ..Default::default() };
        let turn: Vec<u32> = if n > 1 { (first..to).step_by(n).map(|r| r as u32).collect() } else { vec![] };
        let blocks = if n > 1 { turn.len().div_ceil(N) } else { (to - from).div_ceil(N) };
        for b in 0..blocks {
            let block = if n > 1 {
                Rows::List(&turn[b * N..((b + 1) * N).min(turn.len())])
            } else {
                Rows::From(from + b * N, N.min(to - from - b * N))
            };
            self.head.run(e, block, g);
            let live = t.live();
            for k in 0..block.len() {
                let r = block.row(k);
                if live[r] == 0 || self.when.is_some_and(|w| g.get(w).0[k] == 0.0) {
                    continue;
                }
                if let Some((c, table)) = self.claim {
                    let id = g.get(c).bits()[k];
                    if e.tables[table].at(crate::table::Id(id)).is_none() {
                        continue;
                    }
                    p.claims.push(id);
                }
                p.rows.push(r as u32);
            }
        }
        p
    }
    fn work(&self, e: &Env, p: &mut Part, g: &mut Regs) {
        let n = p.rows.len();
        let make = |k: usize| (0..k).map(|_| Vec::with_capacity(n)).collect::<Vec<Vec<u32>>>();
        let real = |k: usize| (0..k).map(|_| Vec::with_capacity(n)).collect::<Vec<Vec<f32>>>();
        (p.set, p.add, p.give) = (make(self.set.len()), real(self.add.len()), real(self.give.len()));
        p.born = make(self.spawn.as_ref().map_or(0, |b| b.set.len()));
        for rows in p.rows.chunks(N) {
            let (a, z) = (rows[0] as usize, rows[rows.len() - 1] as usize);
            let block = if z - a + 1 == rows.len() { Rows::From(a, rows.len()) } else { Rows::List(rows) };
            self.body.run(e, block, g);
            let m = rows.len();
            let bits = |v: &Val, kind: &crate::table::Type, to: &mut Vec<u32>| match v {
                Val::Ref(r, _) => to.extend_from_slice(&g.get(*r).bits()[..m]),
                Val::Num(r) | Val::Dir(r, _) if *kind == crate::table::Type::Number => {
                    to.extend_from_slice(&g.get(*r).bits()[..m])
                }
                Val::Num(r) | Val::Dir(r, _) => to.extend(g.get(*r).0[..m].iter().map(|v| v.max(0.0) as u32)),
            };
            let own = &e.tables[self.table].cols;
            for ((c, v), to) in self.set.iter().zip(&mut p.set) {
                bits(v, &own[*c].kind, to);
            }
            if let Some(b) = &self.spawn {
                p.count.extend_from_slice(&g.get(b.count).0[..m]);
                for ((c, v), to) in b.set.iter().zip(&mut p.born) {
                    bits(v, &e.tables[b.table].cols[*c].kind, to);
                }
            }
            if let Some(c) = self.cell {
                p.cell.extend_from_slice(&g.get(c).bits()[..m]);
            }
            if let Some((w, _)) = self.to {
                p.to.extend_from_slice(&g.get(w).bits()[..m]);
            }
            self.add.iter().zip(&mut p.add).for_each(|((_, r), to)| to.extend_from_slice(&g.get(*r).0[..m]));
            self.give.iter().zip(&mut p.give).for_each(|((_, r), to)| to.extend_from_slice(&g.get(*r).0[..m]));
        }
    }
}
