//! Befehle: alles, was von außen an einer Simulation geändert wird. Schritte und Befehle in derselben Reihenfolge
//! ergeben überall dasselbe, darum gibt es keinen anderen Weg hinein. Rechnen mehrere Programme dieselbe Stadt,
//! schreibt [`crate::together::Past`] sie mit.
mod grant;
mod parts;
mod real;

use crate::{
    Id, Sim,
    rule::CELLS,
    share::Wish,
    table::{Column, Data},
    town::col::HOUSES,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Zahlen stehen hier als ihre Bits: So kommt auch an, was keine Zahl ist
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deed {
    /// Was auch ein Gast erbitten darf
    Wish(Wish),
    /// Ein Wert eines Dings
    Set {
        table: u32,
        row: u32,
        col: u32,
        v: u32,
    },
    /// Eine ganze Spalte. Die Werte reisen neben dem Text
    Write {
        table: u32,
        col: u32,
        rows: u32,
        #[serde(skip)]
        vals: Vec<u32>,
    },
    Spawn {
        table: u32,
        at: [u32; 2],
        yaw: u32,
        vals: Vec<(u32, u32)>,
    },
    Remove {
        table: u32,
        row: u32,
    },
    /// Eine Schicht des Bodens in einem Kreis
    Paint {
        col: u32,
        at: [u32; 2],
        r: u32,
        v: u32,
    },
    Param {
        k: u32,
        v: u32,
    },
    Money(u64),
    Ignite(u32),
    Wind([u32; 2]),
    /// Alles, was erst beim nächsten Mal neu gerechnet würde, jetzt: So steht es bei jedem wie nach dem Laden
    Level,
}
/// Was daraus wurde
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Done {
    Yes,
    /// Es gab nichts zu tun
    No,
    /// Dieses Ding ist neu
    New(usize, Id),
    /// So viele Zellen oder Häuser
    Many(usize),
}
pub(crate) fn bits(p: Vec2) -> [u32; 2] {
    [p.x.to_bits(), p.y.to_bits()]
}
fn spot(b: [u32; 2]) -> Vec2 {
    Vec2::new(f32::from_bits(b[0]), f32::from_bits(b[1]))
}
/// Der wievielte so heißt. Der Name kommt von draußen und kann lang sein
pub(crate) fn named<'a>(mut all: impl Iterator<Item = &'a String>, what: &str, name: &str) -> Result<usize> {
    let k = all.position(|a| a == name);
    k.with_context(|| format!("there is no [{what}.{}]", name.chars().take(40).collect::<String>()))
}
impl Sim {
    /// Einen Befehl ausführen. Der Fehler sagt, warum es nicht geht
    pub fn obey(&mut self, d: Deed) -> Result<Done> {
        if self.same(&d) {
            return Ok(Done::Yes);
        }
        self.real(&d)?;
        let done = self.act(&d);
        // Auch was misslang: Beim Nachmachen misslingt es genauso, und manches geschah schon davor
        // Das Tempo ändert nichts daran, was geschieht, nur wann
        let counts = !matches!(d, Deed::Wish(Wish::Speed(_) | Wish::Pause(_)));
        if let Some(p) = self.past.as_mut().filter(|_| counts) {
            p.add(self.clock.tick, d);
        }
        done
    }
    /// Der Wind der Welt, in jedem Bild neu. Rechnen andere mit, zählt er erst, wenn er sich merklich ändert
    pub fn blow(&mut self, v: Vec2) {
        if self.led || !v.is_finite() {
            return;
        }
        if self.past.is_none() {
            self.wind = v;
        } else if v.distance(self.wind) > 0.03 + self.wind.length() * 0.1 {
            let _ = self.obey(Deed::Wind(bits(v)));
        }
    }
    /// Ist es längst so? Skripte setzen dasselbe gern in jedem Bild
    fn same(&self, d: &Deed) -> bool {
        match d {
            Deed::Wish(Wish::Speed(v)) => *v == self.clock.speed,
            Deed::Wish(Wish::Pause(v)) => *v == self.clock.paused,
            Deed::Param { k, v } => self.stage.params.get(*k as usize).is_some_and(|p| p.1.to_bits() == *v),
            Deed::Wind(v) => bits(self.wind) == *v,
            _ => false,
        }
    }
    pub(crate) fn act(&mut self, d: &Deed) -> Result<Done> {
        const NONE: &str = "this command speaks of something that does not exist";
        match d {
            Deed::Wish(w) => return self.grant_all(w),
            Deed::Set { table, row, col, v } => self.put_bits(*table, *col, *row, *v).context(NONE)?,
            Deed::Write { table, col, vals, .. } => {
                let c = self.open(*table, *col).context(NONE)?;
                let most = c.words();
                match &mut c.data {
                    Data::F(c) => c.iter_mut().zip(vals).for_each(|(c, v)| *c = f32::from_bits(*v)),
                    Data::U(c) => {
                        c.iter_mut().zip(vals).filter(|(_, v)| (**v as u64) < most).for_each(|(c, v)| *c = *v)
                    }
                }
            }
            Deed::Spawn { table, at, yaw, vals } => {
                ensure!(self.kinds.iter().any(|k| k.table == *table as usize), NONE);
                if self.past.is_some() || self.led {
                    // Wer eben gefragt hat, wo alle stehen, hat das Gitter schon, und die anderen nicht
                    self.stage.spotted.fill(u32::MAX);
                }
                let Some(id) = self.spawn(*table as usize, spot(*at), f32::from_bits(*yaw)) else {
                    return Ok(Done::No);
                };
                for (c, v) in vals {
                    self.put_bits(*table, *c, id.row() as u32, *v).context(NONE)?;
                }
                return Ok(Done::New(*table as usize, id));
            }
            Deed::Remove { table, row } => {
                ensure!(self.kinds.iter().any(|k| k.table == *table as usize), NONE);
                self.stage.tables[*table as usize].remove(*row as usize);
            }
            Deed::Paint { col, at, r, v } => {
                let g = self.stage.ground;
                let Data::F(to) = &mut self.open(CELLS as u32, *col).context(NONE)?.data else { bail!(NONE) };
                let r = f32::from_bits(*r).max(g.cell * 0.71);
                g.within(spot(*at), r).for_each(|(c, _)| to[c] = f32::from_bits(*v));
            }
            Deed::Param { k, v } => {
                self.stage.params.get_mut(*k as usize).context(NONE)?.1 = f32::from_bits(*v);
            }
            Deed::Money(v) => {
                if let Some(f) = &mut self.factory {
                    // Eine Fabrik, in der nichts etwas kostet, fängt damit an zu rechnen
                    f.books.money = Some(f64::from_bits(*v));
                    return Ok(Done::Yes);
                }
                let b = &mut self.town.as_mut().context(NONE)?.books;
                let more = f64::from_bits(*v) - b.money;
                b.town("script", more);
                b.flow("script", more as f32);
            }
            Deed::Ignite(row) => {
                let there = self.stage.tables.get(HOUSES).is_some_and(|t| t.is_live(*row as usize));
                let town = self.town.as_mut().filter(|_| there);
                town.context(NONE)?.ignite(&mut self.stage, *row as usize);
            }
            Deed::Wind(v) => self.wind = spot(*v),
            Deed::Level => self.level(),
        }
        Ok(Done::Yes)
    }
    fn level(&mut self) {
        if let Some(t) = &mut self.town {
            t.fresh(&mut self.stage);
        }
        if let Some(f) = &mut self.factory {
            f.spoil();
            f.fresh(&mut self.stage);
        }
        self.stage.spotted.fill(u32::MAX);
        self.aim_all();
    }
    fn open(&mut self, table: u32, col: u32) -> Option<&mut Column> {
        self.stage.tables.get_mut(table as usize)?.cols.get_mut(col as usize).filter(|c| !c.fixed)
    }
    fn put_bits(&mut self, table: u32, col: u32, row: u32, v: u32) -> Option<()> {
        let c = self.open(table, col)?;
        let most = c.words();
        match &mut c.data {
            Data::F(c) => *c.get_mut(row as usize)? = f32::from_bits(v),
            Data::U(c) if (v as u64) < most => *c.get_mut(row as usize)? = v,
            Data::U(_) => return None,
        }
        Some(())
    }
}
