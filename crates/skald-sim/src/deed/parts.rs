//! Bitten an eine Fabrik: dieselben wie an eine Stadt, nur heißt eine Straße hier Band, Rohr, Schiene oder Leitung,
//! und eine Fläche ohne Art wird leer geräumt.
use super::{Done, named};
use crate::{Factory, Id, rule::Stage, share::Wish};
use anyhow::{Result, bail, ensure};
use glam::Vec2;

fn kind(f: &Factory, n: &str) -> Result<usize> {
    named(f.list.parts.iter().map(|p| &p.name), "part", n)
}
impl Factory {
    /// Gibt es, wovon die Bitte spricht?
    pub(super) fn knows(&self, w: &Wish) -> Result<()> {
        match w {
            Wish::Build { kind: k, .. } | Wish::Road { kind: k, .. } => kind(self, k).map(drop),
            Wish::Zone { kind: Some(k), .. } => bail!("there is no [zone.{}]", k.chars().take(40).collect::<String>()),
            Wish::Paste { piece, .. } => {
                ensure!(piece.len() == piece.parts.len(), "this is a piece of a town, not of a factory");
                piece.parts.iter().try_for_each(|p| kind(self, &p.kind).map(drop))
            }
            _ => Ok(()),
        }
    }
    pub(super) fn grant(&mut self, s: &mut Stage, w: &Wish) -> Result<Done> {
        let line = |all: &[[f32; 2]]| all.iter().map(|p| Vec2::from(*p)).collect::<Vec<Vec2>>();
        let yes = |yes: bool| if yes { Done::Yes } else { Done::No };
        let part = |id: &u64| ((id >> 32) as usize, Id(*id as u32));
        Ok(match w {
            Wish::Build { kind: k, at, yaw } => {
                let k = kind(self, k)?;
                let (table, id) = self.build(s, k, (*at).into(), *yaw)?;
                Done::New(table, id)
            }
            Wish::Demolish { id } => {
                let (table, id) = part(id);
                self.demolish(s, table, id)?;
                Done::Yes
            }
            Wish::Road { kind: k, points } => {
                let k = kind(self, k)?;
                Done::Many(self.run(s, k, &line(points))?)
            }
            Wish::DemolishRoad { at } => match self.find(s, (*at).into()) {
                Some((table, r)) => {
                    let id = s.tables[table].id(r);
                    self.demolish(s, table, id)?;
                    Done::Yes
                }
                None => Done::No,
            },
            Wish::Zone { area, .. } => Done::Many(self.clear(s, &line(area))),
            Wish::Paste { piece, at, yaw } => Done::Many(self.paste(s, piece, (*at).into(), *yaw)?),
            Wish::Tune { id, recipe, only } => {
                let (table, id) = part(id);
                self.tune(s, table, id, recipe.as_deref(), only.as_deref())?;
                Done::Yes
            }
            Wish::Undo => yes(self.undo(s)?),
            Wish::Redo => yes(self.redo(s)?),
            _ => Done::Yes,
        })
    }
}
