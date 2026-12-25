//! Ein Spielstand wird wieder eine Simulation. Er kann aus einer älteren Fassung des Spiels sein: Was es noch gibt,
//! findet nach Namen an seinen Platz, und was fehlt, steht danach in [`Sim::lost`].
use super::{FORMAT, Head, Sheet, pack::Body};
use crate::{
    Flat, Ground, Land, Sim, SimDesc,
    flow::Order,
    rule::CELLS,
    series::Series,
    share::sound,
    table::{Column, Data, MOST, Type},
};
use anyhow::{Result, bail, ensure};
use std::{
    collections::BTreeMap,
    panic::{AssertUnwindSafe, catch_unwind},
};

impl Sim {
    /// Eine Simulation nach dieser Beschreibung, mit dem Zustand aus einem Spielstand
    pub fn load(desc: SimDesc, land: &dyn Land, bytes: &[u8]) -> Result<Self> {
        Self::read(desc, land, Body::unpack(bytes)?)
    }
    /// Aus einem Spielstand mit Boden, höchstens `most` Bytes: Er kam über eine Leitung
    pub(crate) fn join(desc: SimDesc, bytes: &[u8], most: usize) -> Result<Self> {
        let body = Body::open(bytes, most)?;
        let new = catch_unwind(AssertUnwindSafe(|| Self::read(desc, &Flat, body)));
        let s = new.unwrap_or_else(|_| bail!("the saved simulation is damaged"))?;
        sound(&s)?;
        Ok(s)
    }
    fn read(desc: SimDesc, land: &dyn Land, mut body: Body) -> Result<Self> {
        let n = u32::from_le_bytes(body.text(4)?.try_into()?) as usize;
        let head: Head = serde_json::from_slice(body.text(n)?)?;
        ensure!(head.format <= FORMAT, "it was saved by a newer version of this game");
        let mut s = Self::empty(desc, land, head.seed)?;
        let was = head.ground();
        for sheet in &head.tables {
            s.read_table(sheet, was, &mut body)?;
        }
        if head.tables.iter().any(|t| t.name == "cells" && t.columns.iter().any(|c| c.0 == "walkable")) {
            s.reopen();
        }
        s.clock.restore(head.tick, head.clock);
        s.stage.now = s.clock.now();
        s.wind = head.wind.map_or(s.wind, Into::into);
        for (n, v) in &mut s.stage.params {
            *v = head.params.get(n).copied().unwrap_or(*v);
        }
        let t = &s.clock.desc;
        if head.time.is_some_and(|h| h != [t.tick, t.day]) {
            s.lost.push("the time of day: [time] has another tick or day than back then".into());
        }
        s.series = Series::from_parts(head.series.0, head.series.1, head.series.2, head.series.3);
        s.orders = head
            .orders
            .into_iter()
            .map(|o| o.map(|(to, many)| s.order(to.into(), many)))
            .collect::<Vec<Option<Order>>>();
        s.aim_all();
        if let (Some(t), Some(mut h)) = (&mut s.town, head.town) {
            if !h.points.is_empty() {
                let n = h.points.iter().map(|n| *n as usize).sum();
                let (x, z) = (body.column(n)?, body.column(n)?);
                h.lay(&x, &z)?;
            }
            let clock = s.clock.clone();
            h.enter(t, &mut s.stage, &clock, was, &mut s.lost);
        }
        if let (Some(f), Some(h)) = (&mut s.factory, head.factory) {
            h.enter(f, &mut s.stage, &mut s.lost);
        }
        Ok(s)
    }
    fn read_table(&mut self, sheet: &Sheet, was: Option<Ground>, body: &mut Body) -> Result<()> {
        let n = sheet.rows;
        let turn: Vec<u16> = body.column(n)?.into_iter().map(|t| t as u16).collect();
        let (live, free) = (body.column(n)?, body.column(sheet.free)?);
        let k = self.stage.tables.iter().position(|t| t.name == sheet.name);
        let there = |live: &[u32]| live.iter().filter(|l| **l != 0).count();
        let Some(k) = k else {
            if there(&live) > 0 {
                self.lost.push(format!("{} {}: there is no such kind any more", there(&live), sheet.name));
            }
            return (0..sheet.columns.len()).try_for_each(|_| body.column(n).map(drop));
        };
        if k == CELLS {
            return self.read_cells(sheet, was, body);
        }
        ensure!(n <= MOST, "the saved table '{}' is too long", sheet.name);
        let t = &mut self.stage.tables[k];
        t.restore(turn, live, free);
        // Zeilen, deren Wort es nicht mehr gibt, je Spalte und Wort
        let mut gone: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
        for (name, words) in &sheet.columns {
            let v = body.column(n)?;
            let Some(c) = t.col(name) else { continue };
            let new = changed(&t.cols[c], words);
            let most = t.cols[c].words();
            match &mut t.cols[c].data {
                Data::F(x) => x.iter_mut().zip(v).for_each(|(x, v)| *x = f32::from_bits(v)),
                Data::U(x) => {
                    for (r, (x, v)) in x.iter_mut().zip(v).enumerate() {
                        let Some(new) = &new else {
                            *x = if (v as u64) < most { v } else { 0 };
                            continue;
                        };
                        *x = new.get(v as usize).copied().flatten().unwrap_or_else(|| {
                            let word = words.get(v as usize).map_or("", |w| &w[..]);
                            gone.entry((&name[..], word)).or_default().push(r);
                            0
                        });
                    }
                }
            }
        }
        for ((field, word), rows) in gone {
            let rows: Vec<usize> = rows.into_iter().filter(|r| t.is_live(*r)).collect();
            if rows.is_empty() {
                continue;
            }
            let what = if sheet.name == "buildings" { "building" } else { "part" };
            let owns = sheet.name == "buildings" || crate::factory::NAMES.contains(&&sheet.name[..]);
            if owns && field == "kind" {
                // Eine Art Haus oder Teil, die es nicht mehr gibt
                rows.iter().for_each(|r| t.remove(*r));
                let n = rows.len();
                self.lost.push(format!("{n} {} '{word}': there is no [{what}.{word}] any more", sheet.name));
            } else {
                let n = rows.len();
                self.lost.push(format!("'{word}' as {field} of {n} {}: this word is gone", sheet.name));
            }
        }
        Ok(())
    }
    /// Hat sich der Boden geändert, zählt für jede neue Zelle die, die früher dort lag. Wo keine war, gilt der Anfang
    fn read_cells(&mut self, sheet: &Sheet, was: Option<Ground>, body: &mut Body) -> Result<()> {
        let g = self.stage.ground;
        let was = was.or_else(|| (sheet.rows == g.cells()).then_some(g));
        let same = was == Some(g);
        if !same {
            let what = if was.is_some() { "part of the layers" } else { "all layers" };
            self.lost.push(format!("{what}: [ground] has another area or cell than back then"));
        }
        for (name, _) in &sheet.columns {
            let v = body.column(sheet.rows)?;
            let t = &mut self.stage.tables[CELLS];
            let (Some(c), Some(was)) = (t.col(name), was) else { continue };
            for (i, x) in t.f_mut(c).iter_mut().enumerate() {
                if let Some(v) = was.under(&g, i).and_then(|k| v.get(k)) {
                    *x = f32::from_bits(*v);
                }
            }
        }
        Ok(())
    }
}
/// Haben die Wörter einer Auswahl heute andere Nummern? Dann zu jeder alten die neue
fn changed(c: &Column, words: &[String]) -> Option<Vec<Option<u32>>> {
    match &c.kind {
        Type::Choice(now) if **now != *words => {
            Some(words.iter().map(|w| now.iter().position(|n| n == w).map(|k| k as u32)).collect())
        }
        _ => None,
    }
}
