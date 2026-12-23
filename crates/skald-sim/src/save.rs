//! Spielstände: Spalten hintereinander, die Bytes nach Wertigkeit sortiert, damit sie sich gut packen lassen. Ein
//! neueres Spiel darf andere Felder und Häuser haben: Zugeordnet wird nach Namen.
use crate::{
    Land, Sim, SimDesc,
    flow::Order,
    roads::{Roads, Round, Traffic},
    series::Series,
    table::{Data, Id, Table, Type},
    town::{Books, col},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MARK: &[u8; 8] = b"skaldsm1";

#[derive(Serialize, Deserialize)]
struct Head {
    tick: u32,
    clock: [f32; 3],
    seed: u64,
    params: BTreeMap<String, f32>,
    tables: Vec<Sheet>,
    /// Ziel und Zahl je Befehl
    orders: Vec<Option<([f32; 2], u32)>>,
    series: (u32, u32, usize, BTreeMap<String, Vec<f32>>),
    town: Option<TownHead>,
}
#[derive(Serialize, Deserialize)]
struct Sheet {
    name: String,
    rows: usize,
    free: usize,
    columns: Vec<(String, Vec<String>)>,
}
#[derive(Serialize, Deserialize)]
struct TownHead {
    goods: Vec<String>,
    roads: Roads,
    traffic: Traffic,
    books: Books,
    /// Wo die Wege Staus schon kennen, und die offenen Stellen der letzten Zählung
    #[serde(default)]
    round: Round,
    #[serde(default)]
    vacant: Vec<u32>,
    zones: Vec<(u8, u32)>,
    zone_names: Vec<String>,
}
/// Die Bytes gleicher Stelle nebeneinander: Zahlen, die sich ähneln, unterscheiden sich nur in den hinteren
fn shuffle(v: impl ExactSizeIterator<Item = u32> + Clone, out: &mut Vec<u8>) {
    (0..4).for_each(|k| out.extend(v.clone().map(|x| (x >> (8 * k)) as u8)));
}
fn unshuffle(from: &mut &[u8], n: usize) -> Result<Vec<u32>> {
    ensure!(from.len() >= n * 4, "the saved simulation is cut off");
    let (a, rest) = from.split_at(n * 4);
    *from = rest;
    Ok((0..n).map(|i| (0..4).map(|k| (a[k * n + i] as u32) << (8 * k)).sum()).collect())
}
impl Sim {
    pub fn save(&self) -> Result<Vec<u8>> {
        let mut body = vec![];
        let mut tables = vec![];
        for (i, t) in self.stage.tables.iter().enumerate() {
            let skip = if i == 0 { crate::ground::LAYERS } else { 0 };
            shuffle(t.turns().iter().map(|t| *t as u32), &mut body);
            shuffle(t.live().iter().copied(), &mut body);
            shuffle(t.frees().iter().copied(), &mut body);
            for c in &t.cols[skip..] {
                match &c.data {
                    Data::F(v) => shuffle(v.iter().map(|v| v.to_bits()), &mut body),
                    Data::U(v) => shuffle(v.iter().copied(), &mut body),
                }
            }
            let words = |c: &crate::table::Column| match &c.kind {
                Type::Choice(w) => w.to_vec(),
                _ => vec![],
            };
            let columns = t.cols[skip..].iter().map(|c| (c.name.clone(), words(c))).collect();
            tables.push(Sheet { name: t.name.clone(), rows: t.rows(), free: t.frees().len(), columns });
        }
        let town = self.town.as_ref().map(|t| TownHead {
            goods: t.list.goods.clone(),
            roads: t.roads.clone(),
            traffic: t.traffic.clone(),
            books: t.books.clone(),
            round: t.routes.round.clone(),
            vacant: t.vacant().to_vec(),
            zones: runs(&t.zones),
            zone_names: t.list.zones.iter().map(|z| z.0.clone()).collect(),
        });
        let (every, since, len, all) = self.series.parts();
        let head = Head {
            tick: self.clock.tick,
            clock: self.clock.state(),
            seed: self.stage.seed,
            params: self.stage.params.iter().cloned().collect(),
            orders: self.orders.iter().map(|o| o.as_ref().map(|o| (o.to.into(), o.many))).collect(),
            series: (every, since, len, all.clone()),
            tables,
            town,
        };
        let head = serde_json::to_vec(&head)?;
        let mut all = (head.len() as u32).to_le_bytes().to_vec();
        all.extend(head);
        all.extend(body);
        let mut out = MARK.to_vec();
        out.extend((all.len() as u64).to_le_bytes());
        out.extend(zstd::bulk::compress(&all, 3)?);
        Ok(out)
    }
    /// Eine Simulation nach dieser Beschreibung, mit dem Zustand aus einem Spielstand
    pub fn load(desc: SimDesc, land: &dyn Land, bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() > 16 && &bytes[..8] == MARK, "this is not a saved simulation");
        let size = u64::from_le_bytes(bytes[8..16].try_into()?) as usize;
        let all = zstd::bulk::decompress(&bytes[16..], size.min(1 << 31)).context("the saved simulation is damaged")?;
        ensure!(all.len() > 4, "the saved simulation is damaged");
        let n = u32::from_le_bytes(all[..4].try_into()?) as usize;
        let head: Head = serde_json::from_slice(all.get(4..4 + n).context("the saved simulation is cut off")?)?;
        let mut body = &all[4 + n..];
        let mut s = Self::empty(desc, land, head.seed)?;
        for sheet in &head.tables {
            s.read_table(sheet, &mut body)?;
        }
        s.clock.restore(head.tick, head.clock);
        s.stage.now = s.clock.now();
        for (n, v) in &mut s.stage.params {
            *v = head.params.get(n).copied().unwrap_or(*v);
        }
        s.series = Series::from_parts(head.series.0, head.series.1, head.series.2, head.series.3);
        s.orders = head
            .orders
            .into_iter()
            .map(|o| o.map(|(to, many)| s.order(to.into(), many)))
            .collect::<Vec<Option<Order>>>();
        s.aim_all();
        if let (Some(t), Some(h)) = (&mut s.town, head.town) {
            let clock = s.clock.clone();
            let served = s.stage.tables[col::HOUSES].f(col::SERVED).to_vec();
            t.books = h.books.sorted(&h.goods, &t.list);
            (t.traffic, t.zones) = (h.traffic, unruns(&h.zones, s.stage.ground.cells()));
            let zone = |n: &String| t.list.zones.iter().position(|z| z.0 == *n).map_or(0, |z| z as u8 + 1);
            let new: Vec<u8> = std::iter::once(0).chain(h.zone_names.iter().map(zone)).collect();
            t.zones.iter_mut().for_each(|z| *z = new.get(*z as usize).copied().unwrap_or(0));
            let kinds = std::mem::take(&mut t.roads.kinds);
            let names = std::mem::take(&mut t.roads.names);
            t.roads = h.roads;
            (t.roads.kinds, t.roads.names) = (kinds, names);
            t.roads.sort_in(&s.stage.ground);
            t.wake_up(&mut s.stage, &clock, &h.goods);
            t.go_on_as_before(&mut s.stage, h.round, h.vacant, served);
        }
        Ok(s)
    }
    fn read_table(&mut self, sheet: &Sheet, body: &mut &[u8]) -> Result<()> {
        let n = sheet.rows;
        let turn = unshuffle(body, n)?.into_iter().map(|t| t as u16).collect();
        let (live, free) = (unshuffle(body, n)?, unshuffle(body, sheet.free)?);
        let k = self.stage.tables.iter().position(|t| t.name == sheet.name);
        // Hat sich der Boden geändert, gelten die Schichten von vorn
        let mut to: Option<&mut Table> =
            k.map(|k| &mut self.stage.tables[k]).filter(|t| t.name != "cells" || t.rows() == n);
        if let Some(t) = to.as_mut().filter(|t| t.name != "cells") {
            t.restore(turn, live, free);
        }
        let mut lost = vec![];
        for (name, words) in &sheet.columns {
            let v = unshuffle(body, n)?;
            let Some(t) = &mut to else { continue };
            let Some(c) = t.col(name) else { continue };
            let new: Option<Vec<Option<u32>>> = match &t.cols[c].kind {
                Type::Choice(now) if **now != words[..] => {
                    Some(words.iter().map(|w| now.iter().position(|n| n == w).map(|k| k as u32)).collect())
                }
                _ => None,
            };
            match &mut t.cols[c].data {
                Data::F(x) => x.iter_mut().zip(v).for_each(|(x, v)| *x = f32::from_bits(v)),
                Data::U(x) => {
                    for (r, (x, v)) in x.iter_mut().zip(v).enumerate() {
                        *x = match &new {
                            Some(m) => m.get(v as usize).copied().flatten().unwrap_or_else(|| {
                                lost.push(r);
                                0
                            }),
                            None => v,
                        };
                    }
                }
            }
        }
        // Eine Art Haus, die es nicht mehr gibt
        if let Some(t) = to.filter(|t| t.name == "buildings") {
            lost.into_iter().for_each(|r| t.remove(r));
        }
        Ok(())
    }
}
impl crate::town::Town {
    /// Was nur jede Stunde gezählt wird, gilt weiter bis zur nächsten vollen: Sonst ginge es anders aus als ohne Laden
    fn go_on_as_before(&mut self, s: &mut crate::rule::Stage, round: Round, vacant: Vec<u32>, served: Vec<f32>) {
        self.routes.resume(&self.roads, round);
        self.set_vacant(s, vacant);
        s.tables[col::HOUSES].f_mut(col::SERVED).copy_from_slice(&served);
    }
    /// Nach dem Laden: Listen, Wecker und Wege aus den Spalten
    fn wake_up(&mut self, s: &mut crate::rule::Stage, clock: &crate::Clock, goods: &[String]) {
        self.reset(s, clock);
        let new: Vec<u32> = goods.iter().map(|g| self.list.good(g).map_or(0, |g| g as u32 + 1)).collect();
        for g in s.tables[col::CARTS].u_mut(col::GOOD).iter_mut().filter(|g| **g > 0) {
            *g = new[*g as usize - 1];
        }
        let lost = |s: &crate::rule::Stage, r: usize| s.tables[col::CARTS].u(col::GOOD)[r] == 0;
        for r in s.tables[col::CARTS].each().collect::<Vec<_>>() {
            let gone = s.tables[col::HOUSES].at(Id(s.tables[col::CARTS].u(col::OWNER)[r])).is_none();
            if gone || s.tables[col::CARTS].u(col::TASK)[r] != col::IDLE && lost(s, r) {
                self.call_off(s, r);
            }
        }
    }
}
fn runs(v: &[u8]) -> Vec<(u8, u32)> {
    v.chunk_by(|a, b| a == b).map(|c| (c[0], c.len() as u32)).collect()
}
fn unruns(v: &[(u8, u32)], n: usize) -> Vec<u8> {
    let mut all: Vec<u8> = v.iter().flat_map(|(b, k)| std::iter::repeat_n(*b, *k as usize)).collect();
    all.resize(n, 0);
    all
}
