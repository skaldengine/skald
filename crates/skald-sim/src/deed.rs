//! Befehle: alles, was von außen an einer Simulation geändert wird. Schritte und Befehle in derselben Reihenfolge
//! ergeben überall dasselbe, darum gibt es keinen anderen Weg hinein. Rechnen mehrere Programme dieselbe Stadt,
//! schreibt [`Past`] sie mit.
use crate::{Id, Sim, rule::CELLS, share::Wish, table::Data, together::Past, town::col::HOUSES};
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
                let c = self.stage.tables.get_mut(*table as usize).and_then(|t| t.cols.get_mut(*col as usize));
                match &mut c.context(NONE)?.data {
                    Data::F(c) => c.iter_mut().zip(vals).for_each(|(c, v)| *c = f32::from_bits(*v)),
                    Data::U(c) => c.iter_mut().zip(vals).for_each(|(c, v)| *c = *v),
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
                let c = self.stage.tables[CELLS].cols.get_mut(*col as usize);
                let Data::F(to) = &mut c.context(NONE)?.data else { bail!(NONE) };
                let r = f32::from_bits(*r).max(g.cell * 0.71);
                g.within(spot(*at), r).for_each(|(c, _)| to[c] = f32::from_bits(*v));
            }
            Deed::Param { k, v } => {
                self.stage.params.get_mut(*k as usize).context(NONE)?.1 = f32::from_bits(*v);
            }
            Deed::Money(v) => {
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
        self.stage.spotted.fill(u32::MAX);
        self.aim_all();
    }
    fn put_bits(&mut self, table: u32, col: u32, row: u32, v: u32) -> Option<()> {
        match &mut self.stage.tables.get_mut(table as usize)?.cols.get_mut(col as usize)?.data {
            Data::F(c) => *c.get_mut(row as usize)? = f32::from_bits(v),
            Data::U(c) => *c.get_mut(row as usize)? = v,
        }
        Some(())
    }
    /// Gibt es, wovon die Bitte spricht? Erst dann wird ein Skript gefragt: Es darf sich auf seine Namen verlassen
    pub fn knows(&self, w: &Wish) -> Result<()> {
        w.check()?;
        let town = self.town.as_ref();
        let list = || town.context("this simulation has no town");
        let found = match w {
            Wish::Build { kind, .. } => named(list()?.list.works.iter().map(|w| &w.name), "building", kind),
            Wish::Road { kind, .. } => named(list()?.roads.names.iter(), "road", kind),
            Wish::Zone { kind: Some(k), .. } => named(list()?.list.zones.iter().map(|z| &z.0), "zone", k),
            _ => Ok(0),
        };
        found.map(|_| ())
    }
    /// Tun, worum ein Gast bat. Seine Zahlen kommen von draußen: Weit außerhalb ist außerhalb
    pub fn grant(&mut self, w: &Wish) -> Result<Done> {
        self.knows(w)?;
        let g = self.stage.ground;
        let edge = Vec2::splat(g.cell * 4.0);
        let w = w.within(g.from - edge, g.to() + edge);
        if let Wish::Road { points, .. } = &w {
            let long: f32 = points.windows(2).map(|e| Vec2::from(e[0]).distance(e[1].into())).sum();
            ensure!(long < (g.to() - g.from).element_sum() * 2.0, "too long for one street");
        }
        let none = match &w {
            Wish::DemolishRoad { .. } => "there is no street here",
            Wish::Undo => "there is nothing to undo",
            Wish::Redo => "there is nothing to redo",
            _ => "nothing happened",
        };
        let done = self.obey(Deed::Wish(w))?;
        ensure!(done != Done::No, none);
        Ok(done)
    }
    fn grant_all(&mut self, w: &Wish) -> Result<Done> {
        ensure!(w.is_real(), "this is no place: something was divided by zero");
        match w {
            Wish::Again => return Ok(Done::Yes),
            Wish::Speed(v) => {
                self.clock.speed = v.clamp(0.0, 1000.0);
                return Ok(Done::Yes);
            }
            Wish::Pause(v) => {
                self.clock.paused = *v;
                return Ok(Done::Yes);
            }
            Wish::Send { ids, to } => {
                self.told(ids).into_iter().try_for_each(|(t, rows)| self.send(t, &rows, (*to).into()))?;
                return Ok(Done::Yes);
            }
            Wish::Halt { ids } => {
                self.told(ids).into_iter().for_each(|(t, rows)| self.halt(t, &rows));
                return Ok(Done::Yes);
            }
            _ => {}
        }
        let s = &mut self.stage;
        let Some(t) = &mut self.town else { bail!("this simulation has no town") };
        let line = |all: &[[f32; 2]]| all.iter().map(|p| Vec2::from(*p)).collect::<Vec<Vec2>>();
        let yes = |yes: bool| if yes { Done::Yes } else { Done::No };
        Ok(match w {
            Wish::Build { kind, at, yaw } => {
                let k = named(t.list.works.iter().map(|w| &w.name), "building", kind)?;
                Done::New(HOUSES, t.build(s, k, (*at).into(), *yaw)?)
            }
            Wish::Demolish { id } => {
                let (table, id) = ((id >> 32) as usize, Id(*id as u32));
                ensure!(table == HOUSES, "this building is gone");
                t.demolish(s, id)?;
                Done::Yes
            }
            Wish::Road { kind, points } => {
                let k = named(t.roads.names.iter(), "road", kind)?;
                t.road(s, k, &line(points))?;
                Done::Yes
            }
            Wish::DemolishRoad { at } => match t.roads.nearest((*at).into(), 8.0) {
                Some(hit) => t.demolish_road(s, hit.spot.seg).map(|_| Done::Yes)?,
                None => Done::No,
            },
            Wish::Zone { kind, area } => {
                let find = |n: &String| named(t.list.zones.iter().map(|z| &z.0), "zone", n);
                let k = kind.as_ref().map(find).transpose()?;
                Done::Many(t.mark(s, k, &line(area)))
            }
            Wish::Undo => yes(t.undo(s)?),
            Wish::Redo => yes(t.redo(s)?),
            _ => Done::Yes,
        })
    }
    /// Zeilen je Tabelle, ohne die, die es nicht mehr gibt
    fn told(&self, ids: &[u64]) -> Vec<(usize, Vec<usize>)> {
        let row = |v: &u64| {
            let t = (v >> 32) as usize;
            Some((t, self.stage.tables.get(t)?.at(Id(*v as u32))?))
        };
        let mut all: Vec<(usize, usize)> = ids.iter().filter_map(row).collect();
        all.sort_unstable();
        all.dedup();
        all.chunk_by(|a, b| a.0 == b.0).map(|c| (c[0].0, c.iter().map(|r| r.1).collect())).collect()
    }
}
