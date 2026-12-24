//! Bitten: was Skripte, Werkzeuge und Gäste in einer Stadt tun dürfen, und die Prüfung für alles, was von einem
//! Gast kommt.
use super::{Deed, Done, named};
use crate::{Id, Sim, share::Wish, town::col::HOUSES};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;

impl Sim {
    /// Gibt es, wovon die Bitte spricht? Erst dann wird ein Skript gefragt: Es darf sich auf seine Namen verlassen
    pub fn knows(&self, w: &Wish) -> Result<()> {
        w.check()?;
        if let Some(f) = &self.factory {
            return f.knows(w);
        }
        ensure!(!matches!(w, Wish::Tune { .. }), "this simulation has no factory");
        let town = self.town.as_ref();
        let list = || town.context("this simulation has no town");
        let found = match w {
            Wish::Build { kind, .. } => named(list()?.list.works.iter().map(|w| &w.name), "building", kind),
            Wish::Road { kind, .. } => named(list()?.roads.names.iter(), "road", kind),
            Wish::Zone { kind: Some(k), .. } => named(list()?.list.zones.iter().map(|z| &z.0), "zone", k),
            _ => Ok(0),
        };
        if let Wish::Paste { piece, .. } = w {
            let t = list()?;
            piece.roads.iter().try_for_each(|r| named(t.roads.names.iter(), "road", &r.kind).map(drop))?;
            let zones = || t.list.zones.iter().map(|z| &z.0);
            piece.zones.iter().try_for_each(|z| named(zones(), "zone", &z.kind).map(drop))?;
            let works = || t.list.works.iter().map(|w| &w.name);
            piece.buildings.iter().try_for_each(|b| named(works(), "building", &b.kind).map(drop))?;
        }
        found.map(drop)
    }
    /// Tun, worum ein Gast bat. Seine Zahlen kommen von draußen: Weit außerhalb ist außerhalb
    pub fn grant(&mut self, w: &Wish) -> Result<Done> {
        self.knows(w)?;
        let g = self.stage.ground;
        let edge = Vec2::splat(g.cell * 4.0);
        let w = w.within(g.from - edge, g.to() + edge);
        let long = |p: &[[f32; 2]]| p.windows(2).map(|e| Vec2::from(e[0]).distance(e[1].into())).sum::<f32>();
        let most = (g.to() - g.from).element_sum();
        match &w {
            Wish::Road { points, .. } => ensure!(long(points) < most * 2.0, "too long for one street"),
            Wish::Paste { piece, .. } => {
                let all: f32 = piece.roads.iter().map(|r| long(&r.points)).sum();
                ensure!(all < most * 20.0, "too many streets at once");
            }
            _ => {}
        }
        let none = match &w {
            Wish::DemolishRoad { .. } => "there is nothing here",
            Wish::Undo => "there is nothing to undo",
            Wish::Redo => "there is nothing to redo",
            _ => "nothing happened",
        };
        let done = self.obey(Deed::Wish(w))?;
        ensure!(done != Done::No, none);
        Ok(done)
    }
    pub(super) fn grant_all(&mut self, w: &Wish) -> Result<Done> {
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
        if let Some(f) = &mut self.factory {
            let done = f.grant(s, w);
            self.events.append(&mut f.events);
            return done;
        }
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
            Wish::Paste { piece, at, yaw } => Done::Many(t.paste(s, piece, (*at).into(), *yaw)?),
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
