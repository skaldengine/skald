//! Erste Werte von Feldern, die eine Formel haben: für jedes neue Ding einmal.
use super::{Compiler, Formula, N, Program, Regs, Rows, Stage, program::Val};
use crate::table::{Data, Type};
use anyhow::{Context, Result};

#[derive(Clone, Debug, Default)]
pub struct Init {
    p: Program,
    set: Vec<(usize, Val)>,
}
impl Init {
    pub fn new(s: &Stage, table: usize, fields: &[(usize, Formula)]) -> Result<Self> {
        let scope = s.scope(table);
        let mut c = Compiler::new(&scope, 90_000 + table as u32 * 50);
        let t = &s.tables[table];
        let one = |(col, f): &(usize, Formula)| {
            let of = || format!("fields.{} of '{}'", t.cols[*col].name, t.name);
            Ok((*col, c.fitting(&f.0, &t.cols[*col].kind).with_context(of)?))
        };
        let set = fields.iter().map(one).collect::<Result<_>>()?;
        Ok(Self { p: c.done(), set })
    }
}
impl Stage {
    /// Felder dieser neuen Zeilen füllen, außer denen in `given`
    pub fn first_values(&mut self, table: usize, rows: &[u32], given: &[usize]) {
        let init = std::mem::take(&mut self.inits[table]);
        if init.set.iter().any(|s| !given.contains(&s.0)) && !rows.is_empty() {
            self.look_around(&init.p);
            let mut g = Regs::default();
            for rows in rows.chunks(N) {
                init.p.run(&self.env(table, self.tick), Rows::List(rows), &mut g);
                for (c, v) in init.set.iter().filter(|s| !given.contains(&s.0)) {
                    let (Val::Num(r) | Val::Ref(r, _) | Val::Dir(r, _)) = v;
                    let whole = self.tables[table].cols[*c].kind != Type::Number && !matches!(v, Val::Ref(..));
                    for (k, row) in rows.iter().enumerate() {
                        let (x, b) = (g.get(*r).0[k], g.get(*r).bits()[k]);
                        match &mut self.tables[table].cols[*c].data {
                            Data::F(d) => d[*row as usize] = x,
                            Data::U(d) => d[*row as usize] = if whole { x.max(0.0) as u32 } else { b },
                        }
                    }
                }
            }
        }
        self.inits[table] = init;
    }
}
