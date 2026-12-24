//! Aus der Beschreibung werden Tabellen, übersetzte Regeln und die ersten Bewohner.
use super::{Goal, Kind, Sim, Spent};
use crate::{
    chance::Dice,
    clock::Clock,
    desc::{FieldDesc, KindDesc, SimDesc},
    factory::{self, Factory},
    flow::{self, Flow, Mover},
    ground::{Ground, Land},
    layer::Layer,
    rule::{Ask, CELLS, Formula, Init, Rule, Stage},
    series::Series,
    table::{Column, Table, Type},
    town::{Town, col},
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;

impl Sim {
    /// Alles übersetzt, aber noch niemand da
    pub(crate) fn empty(desc: SimDesc, land: &dyn Land, seed: u64) -> Result<Self> {
        let (time, gd) = (desc.time(), desc.ground());
        let ground = Ground::new(gd.area, gd.cell);
        let clock = Clock::new(time.clone());
        let mut cells = ground.table(land, gd.steep);
        let mut layers = vec![];
        for (n, d) in &desc.layer {
            if cells.col(n).is_some() {
                bail!("[layer.{n}]: this name belongs to the engine");
            }
            let col = cells.cols.len();
            cells.add(Column::new(n, Type::Number));
            let period = ((d.every / time.tick).round() as u32).max(1);
            layers.push(Layer { desc: d.clone(), col, period, touched: false });
        }
        let n = cells.rows();
        cells.fill(n);
        let mut tables = vec![cells];
        if desc.has_town() {
            let names = |m: Vec<&String>| m.into_iter().cloned().collect::<Vec<_>>();
            tables.push(col::people(&names(desc.sickness.keys().collect()), &names(desc.need.keys().collect())));
            tables.push(col::houses(&names(desc.building.keys().collect()), &names(desc.goods.keys().collect())));
            tables.push(col::carts());
        } else if desc.has_factory() {
            let names = |m: Vec<&String>| m.into_iter().cloned().collect::<Vec<_>>();
            let (parts, recipes) = (names(desc.part.keys().collect()), names(desc.recipe.keys().collect()));
            tables.extend(factory::col::tables(&parts, &recipes, &names(desc.goods.keys().collect())));
        }
        let first = tables.len();
        tables.extend(desc.kind.iter().map(|(n, k)| Table::new(n).at_most(k.most)));
        let count = tables.len();
        let stage = Stage {
            tables,
            ground,
            spots: vec![Default::default(); count],
            spotted: vec![u32::MAX; count],
            flows: vec![Flow::default(); desc.goal.len()],
            params: desc.param.iter().map(|(n, v)| (n.clone(), *v)).collect(),
            goals: desc.goal.keys().cloned().collect(),
            inits: vec![Init::default(); count],
            // Ohne Stadt leer, dann fangen die eigenen Arten gleich hinter den Zellen an
            kept: CELLS + 1..first,
            leaving: vec![],
            now: clock.now(),
            tick: time.tick,
            seed,
        };
        let mut s = Self {
            kinds: vec![],
            rules: vec![],
            goals: vec![],
            orders: vec![],
            open: vec![],
            events: vec![],
            series: Series::default(),
            asks: vec![],
            wind: Vec2::new(1.0, 0.3),
            spent: Spent::default(),
            town: None,
            factory: None,
            follow: false,
            past: None,
            led: false,
            lost: vec![],
            layers,
            clock,
            stage,
            desc,
        };
        s.reopen();
        s.start_layers()?;
        s.start_kinds(first)?;
        s.start_goals()?;
        if s.desc.has_town() {
            s.found()?;
        }
        s.factory = s.desc.has_factory().then(|| Factory::new(&s.desc, &s.stage));
        for (i, r) in s.desc.rule.iter().enumerate() {
            let r = Rule::new(&s.stage, r, i)?;
            if s.desc.has_town() {
                ensure!(
                    r.takes() != Some(col::CARTS),
                    "[[rule]] '{}': a cart goes with its building. remove takes your own kinds, people and buildings",
                    r.name
                );
                ensure!(
                    !matches!(r.bears(), Some(col::HOUSES | col::CARTS)),
                    "[[rule]] '{}': buildings come from a [zone] or sim:build and bring their carts. spawn makes your \
                     own kinds",
                    r.name
                );
            }
            s.rules.push(r);
        }
        for l in &mut s.layers {
            let name = &s.stage.tables[CELLS].cols[l.col].name;
            l.touched = s.desc.rule.iter().any(|r| r.add.contains_key(name) || r.set.contains_key(name));
        }
        for (n, f) in &s.desc.series {
            s.asks.push((n.clone(), Ask::read(&s.stage, &f.0).with_context(|| format!("[series] {n}"))?));
        }
        Ok(s)
    }
    fn start_layers(&mut self) -> Result<()> {
        for l in &self.layers {
            let name = self.stage.tables[CELLS].cols[l.col].name.clone();
            let a = Ask::new(&self.stage, "sum", "cells", Some(&l.desc.start.0), None);
            let a = a.with_context(|| format!("[layer.{name}] start"))?;
            let v = self.stage.values(&a);
            let to = self.stage.tables[CELLS].f_mut(l.col);
            to.iter_mut().zip(v).for_each(|(t, v)| *t = v.clamp(l.desc.min, l.desc.max));
        }
        Ok(())
    }
    fn start_kinds(&mut self, first: usize) -> Result<()> {
        let all: Vec<_> = self.desc.kind.clone().into_iter().collect();
        let mut formulas = vec![];
        for (i, (n, d)) in all.iter().enumerate() {
            let table = first + i;
            if d.speed > 0.0 {
                for c in flow::columns() {
                    self.stage.tables[table].add(c);
                }
            }
            let f = add_fields(&mut self.stage.tables, table, &d.fields, &format!("[kind.{n}]"))?;
            formulas.push((table, f));
            let mover = (d.speed > 0.0).then_some(Mover {
                speed: d.speed,
                turn: d.turn,
                radius: d.radius,
                apart: d.apart,
                ground: d.ground,
            });
            self.kinds.push(Kind { table, desc: d.clone(), mover });
        }
        for (t, f) in formulas {
            self.stage.inits[t] = Init::new(&self.stage, t, &f)?;
        }
        Ok(())
    }
    /// Felder der Menschen und Häuser, dann die Stadt selbst, noch leer
    fn found(&mut self) -> Result<()> {
        let mine = self.desc.people.clone().unwrap_or_default().fields;
        let f = add_fields(&mut self.stage.tables, col::PEOPLE, &mine, "[people]")?;
        self.stage.inits[col::PEOPLE] = Init::new(&self.stage, col::PEOPLE, &f)?;
        for (n, b) in &self.desc.building {
            let t = &self.stage.tables[col::HOUSES];
            let new = b.fields.iter().filter(|f| t.col(f.0).is_none()).map(|(n, f)| (n.clone(), f.clone())).collect();
            let what = format!("[building.{n}]");
            if !add_fields(&mut self.stage.tables, col::HOUSES, &new, &what)?.is_empty() {
                bail!("{what}: the first value of a field has to be a number");
            }
        }
        let own = format!("{:?} {:?}", self.desc.rule, self.desc.series);
        self.follow = own.contains("people") || own.contains("carts");
        self.town = Some(Town::new(&self.desc, &self.clock, &self.stage)?);
        Ok(())
    }
    /// Alle Arten an ihre Orte
    pub(super) fn populate(&mut self) -> Result<()> {
        for k in self.kinds.clone() {
            let name = self.stage.tables[k.table].name.clone();
            self.scatter(k.table, &name, &k.desc)?;
        }
        Ok(())
    }
    fn scatter(&mut self, table: usize, name: &str, d: &KindDesc) -> Result<()> {
        let g = self.stage.ground;
        let good = match &d.r#where {
            Some(f) => {
                let a = Ask::new(&self.stage, "sum", "cells", Some(&f.0), None);
                Some(self.stage.values(&a.with_context(|| format!("[kind.{name}] where"))?))
            }
            None => None,
        };
        let ok = |c: usize| good.as_ref().is_none_or(|g| g[c] != 0.0) && (!d.ground || self.open[c] > 0.0);
        let cells: Vec<u32> = (0..g.cells()).filter(|c| ok(*c)).map(|c| c as u32).collect();
        if cells.is_empty() || d.start == 0 {
            return Ok(());
        }
        let dice = Dice::new(self.stage.seed, 0, table as u32);
        // Nachbarn bekommen benachbarte Zeilen: Was nah beieinander steht, wird zusammen gelesen, das ist viel schneller
        let mut all: Vec<(u32, u32)> = (0..d.start).map(|i| (cells[dice.pick(i, cells.len())], i)).collect();
        all.sort_unstable_by_key(|(c, i)| (curve(*c as usize % g.w, *c as usize / g.w), *i));
        let mut new = vec![];
        for (c, i) in all {
            let t = &mut self.stage.tables[table];
            let Some(id) = t.spawn() else { break };
            let in_cell = Vec2::new(dice.then(1).range(i, -0.5, 0.5), dice.then(2).range(i, -0.5, 0.5));
            t.put(id.row(), g.mid(c as usize) + in_cell * g.cell, dice.then(3).range(i, -180.0, 180.0));
            new.push(id.row() as u32);
        }
        self.stage.first_values(table, &new, &[]);
        Ok(())
    }
    fn start_goals(&mut self) -> Result<()> {
        for (n, d) in &self.desc.goal {
            let ask = d.r#where.as_ref().map(|f| Ask::new(&self.stage, "sum", "cells", Some(&f.0), None));
            let ask = ask.transpose().with_context(|| format!("[goal.{n}] where"))?;
            if ask.is_none() && d.pos.is_none() {
                bail!("[goal.{n}] needs where or pos");
            }
            let period = if d.every > 0.0 { ((d.every / self.stage.tick) as u32).max(1) } else { 0 };
            self.goals.push(Goal { desc: d.clone(), ask, period });
        }
        self.aim_all();
        Ok(())
    }
}
/// Nummer einer Zelle auf einer Kurve, die nah beieinander bleibt (Morton)
fn curve(x: usize, z: usize) -> u64 {
    let wide = |v: usize| (0..24).fold(0u64, |a, b| a | ((v >> b & 1) as u64) << (2 * b));
    wide(x) | wide(z) << 1
}
/// Eigene Felder an eine Tabelle hängen. Zurück kommen die, deren erster Wert eine Formel ist
fn add_fields(
    all: &mut [Table],
    table: usize,
    fields: &std::collections::BTreeMap<String, FieldDesc>,
    what: &str,
) -> Result<Vec<(usize, Formula)>> {
    let mut out = vec![];
    for (n, f) in fields {
        if all[table].col(n).is_some() {
            bail!("{what}: the field '{n}' exists already");
        }
        let c = match f {
            FieldDesc::Number(f) => match f.0.parse::<f32>() {
                Ok(v) => Column::new(n, Type::Number).starts(v),
                Err(_) => {
                    out.push((all[table].cols.len(), f.clone()));
                    Column::new(n, Type::Number)
                }
            },
            FieldDesc::Ref(k) => {
                let Some(t) = all.iter().position(|t| t.name == *k) else {
                    bail!("{what}: field '{n}' leads to '{k}', which does not exist");
                };
                Column::new(n, Type::Ref(t))
            }
            FieldDesc::Choice(c) => Column::new(n, Type::Choice(c.clone().into())),
        };
        all[table].add(c);
    }
    Ok(out)
}
