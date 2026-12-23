//! Aus der Beschreibung einer Regel wird ein Programm.
use super::{CELLS, Compiler, Formula, Remove, Rule, RuleDesc, Stage, act::Happening, program::Val};
use crate::{flow, table::Table};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

impl Rule {
    /// `nr`: Stelle in der Datei, für Zufall und Meldungen
    pub fn new(s: &Stage, d: &RuleDesc, nr: usize) -> Result<Self> {
        let name = if d.name.is_empty() { format!("rule {} for {}", nr + 1, d.r#for) } else { d.name.clone() };
        Self::compile(s, d, nr, &name).with_context(|| format!("[[rule]] '{name}'"))
    }
    fn compile(s: &Stage, d: &RuleDesc, nr: usize, name: &str) -> Result<Self> {
        let known = || s.tables.iter().map(|t| &t.name[..]).collect::<Vec<_>>().join(", ");
        let Some(table) = s.tables.iter().position(|t| t.name == d.r#for) else {
            bail!("there is no kind '{}'. Known: {}", d.r#for, known());
        };
        let scope = s.scope(table);
        let salt = 1000 * (nr as u32 + 1);
        let mut h = Compiler::new(&scope, salt);
        let when = d.when.as_ref().map(|f| h.number(&f.0)).transpose().context("when")?;
        let claim = d.claim.as_ref().map(|f| h.target(&f.0)).transpose().context("claim")?;
        let mut b = Compiler::new(&scope, salt + 500);
        let own = &s.tables[table];
        let mut set = columns(&mut b, own, &d.set, "set")?;
        let add = layers(&mut b, &s.tables[CELLS], &d.add)?;
        let cell = if d.add.is_empty() { None } else { Some(b.place()) };
        let to = d.to.as_ref().map(|f| b.target(&f.0)).transpose().context("to")?;
        ensure!(d.give.is_empty() || to.or(claim).is_some(), "give needs claim or to, so that somebody gets it");
        let mut give = vec![];
        if let Some((_, t)) = claim.or(to) {
            for (c, v) in columns(&mut b, &s.tables[t], &d.give, "give")? {
                let Val::Num(r) = v else { bail!("give adds numbers") };
                give.push((c, r));
            }
        }
        if let Some(f) = &d.go {
            let (x, z) = b.dir(&f.0).context("go")?;
            let c = own.col(flow::GO[0]).zip(own.col(flow::GO[1]));
            let Some((cx, cz)) = c else { bail!("'{}' cannot go: give it a speed in [kind.{0}]", d.r#for) };
            set.extend([(cx, Val::Num(x)), (cz, Val::Num(z))]);
        }
        let spawn = match &d.spawn {
            None => None,
            Some(n) => {
                let Some(t) = s.tables.iter().position(|t| t.name == n.kind).filter(|t| *t != CELLS) else {
                    bail!("spawn: there is no kind '{}'. Known: {}", n.kind, known());
                };
                let count = b.number(&n.count.0).context("spawn.count")?;
                let set = columns(&mut b, &s.tables[t], &n.set, "spawn.set")?;
                Some(super::Birth { table: t, count, set, around: n.around })
            }
        };
        ensure!(d.remove != Remove::Claimed || claim.is_some(), "remove = \"claimed\" needs claim");
        ensure!(d.remove != Remove::Me || table != CELLS, "cells cannot be removed");
        let period = ((d.every / s.tick).round() as u32).max(1);
        let (head, body) = (h.done(), b.done());
        Ok(Self {
            name: name.into(),
            table,
            period,
            dt: period as f32 * s.tick,
            head,
            when,
            claim,
            body,
            set,
            cell,
            add,
            to: to.filter(|_| claim.is_none()),
            give,
            spawn,
            remove: d.remove,
            event: d.event.clone(),
            touched: 0,
            spent: 0,
            gone: 0,
            born: 0,
        })
    }
}
fn columns(b: &mut Compiler, t: &Table, set: &BTreeMap<String, Formula>, what: &str) -> Result<Vec<(usize, Val)>> {
    let one = |(n, f): (&String, &Formula)| {
        let have = || t.cols.iter().filter(|c| !c.fixed).map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
        let Some(c) = t.col(n) else { bail!("{what}: '{}' has no field '{n}'. Known: {}", t.name, have()) };
        ensure!(!t.cols[c].fixed, "{what}: '{n}' of '{}' belongs to the engine. Own fields: {}", t.name, have());
        Ok((c, b.fitting(&f.0, &t.cols[c].kind).with_context(|| format!("{what}.{n}"))?))
    };
    set.iter().map(one).collect()
}
fn layers(b: &mut Compiler, cells: &Table, add: &BTreeMap<String, Formula>) -> Result<Vec<(usize, u16)>> {
    let one = |(n, f): (&String, &Formula)| {
        let Some(c) = cells.col(n).filter(|c| !cells.cols[*c].fixed) else { bail!("add: there is no layer '{n}'") };
        Ok((c, b.number(&f.0).with_context(|| format!("add.{n}"))?))
    };
    add.iter().map(one).collect()
}
/// Eine Meldung ohne Ding und Ort
pub fn said(name: &str, count: f32) -> Happening {
    Happening { name: name.into(), table: 0, id: crate::table::Id::NONE, x: 0.0, z: 0.0, count }
}
