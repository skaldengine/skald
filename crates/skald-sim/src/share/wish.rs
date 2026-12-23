//! Worum ein Gast bittet. Ob es geschieht, entscheidet der Server, und dort gelten dieselben Regeln wie für ihn.
use crate::{Id, Sim, town::col::HOUSES};
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Worum man bitten kann, wie es in `[share] ask` steht
pub const ASKS: [&str; 7] = ["build", "demolish", "road", "zone", "undo", "speed", "send"];
/// So viele Punkte hat eine Straße oder Fläche höchstens
const POINTS: usize = 256;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    /// Alles noch einmal schicken
    Again,
    Build {
        kind: String,
        at: [f32; 2],
        yaw: f32,
    },
    /// Tabelle und Kennung in einer Zahl, wie bei [`Wish::Send`]
    Demolish {
        id: u64,
    },
    Road {
        kind: String,
        points: Vec<[f32; 2]>,
    },
    DemolishRoad {
        at: [f32; 2],
    },
    /// Ohne Art: Hier soll keine mehr sein
    Zone {
        kind: Option<String>,
        area: Vec<[f32; 2]>,
    },
    Undo,
    Redo,
    Speed(f32),
    Pause(bool),
    /// Tabelle und Kennung in einer Zahl
    Send {
        ids: Vec<u64>,
        to: [f32; 2],
    },
    Halt {
        ids: Vec<u64>,
    },
}
impl Wish {
    /// Eins aus [`ASKS`], leer = darum darf jeder immer bitten
    pub fn what(&self) -> &'static str {
        match self {
            Wish::Again => "",
            Wish::Build { .. } => "build",
            Wish::Demolish { .. } | Wish::DemolishRoad { .. } => "demolish",
            Wish::Road { .. } => "road",
            Wish::Zone { .. } => "zone",
            Wish::Undo | Wish::Redo => "undo",
            Wish::Speed(_) | Wish::Pause(_) => "speed",
            Wish::Send { .. } | Wish::Halt { .. } => "send",
        }
    }
    /// Die Angaben dazu, für Skripte
    pub fn args(&self) -> Value {
        match serde_json::to_value(self) {
            Ok(Value::Object(m)) => m.into_iter().next().map_or(Value::Null, |v| v.1),
            _ => Value::Null,
        }
    }
}
impl Sim {
    /// Tun, worum jemand bat. Der Fehler sagt, warum es nicht geht
    pub fn grant(&mut self, w: &Wish) -> Result<()> {
        let g = self.stage.ground;
        // Zahlen kommen von draußen: Weit außerhalb ist außerhalb, und keine Zahl ist keine
        let edge = Vec2::splat(g.cell * 4.0);
        let on = |p: &[f32; 2]| {
            let p = Vec2::from(*p);
            ensure!(p.is_finite(), "this is no place");
            Ok(p.clamp(g.from - edge, g.to() + edge))
        };
        let line = |all: &[[f32; 2]]| {
            ensure!((2..=POINTS).contains(&all.len()), "a street or area takes 2 to {POINTS} points");
            all.iter().map(on).collect::<Result<Vec<Vec2>>>()
        };
        match w {
            Wish::Again => return Ok(()),
            Wish::Speed(v) => {
                ensure!(v.is_finite(), "this is no speed");
                self.clock.speed = v.clamp(0.0, 1000.0);
                return Ok(());
            }
            Wish::Pause(v) => {
                self.clock.paused = *v;
                return Ok(());
            }
            Wish::Send { ids, to } => {
                let to = on(to)?;
                return self.told(ids).into_iter().try_for_each(|(t, rows)| self.send(t, &rows, to));
            }
            Wish::Halt { ids } => {
                self.told(ids).into_iter().for_each(|(t, rows)| self.halt(t, &rows));
                return Ok(());
            }
            _ => {}
        }
        let s = &mut self.stage;
        let Some(t) = &mut self.town else { bail!("this simulation has no town") };
        match w {
            Wish::Build { kind, at, yaw } => {
                let k = t.list.works.iter().position(|w| w.name == *kind);
                let yaw = if yaw.is_finite() { yaw % 360.0 } else { 0.0 };
                t.build(s, k.with_context(|| format!("there is no [building.{kind}]"))?, on(at)?, yaw)?;
            }
            Wish::Demolish { id } => {
                let (table, id) = ((id >> 32) as usize, Id(*id as u32));
                ensure!(table == HOUSES && s.tables[HOUSES].at(id).is_some(), "this building is gone");
                t.demolish(s, id)?;
            }
            Wish::Road { kind, points } => {
                let k = t.roads.names.iter().position(|n| n == kind);
                let k = k.with_context(|| format!("there is no [road.{kind}]"))?;
                let p = line(points)?;
                let long: f32 = p.windows(2).map(|e| e[0].distance(e[1])).sum();
                ensure!(long < (g.to() - g.from).element_sum() * 2.0, "too long for one street");
                t.road(s, k, &p)?;
            }
            Wish::DemolishRoad { at } => {
                let hit = t.roads.nearest(on(at)?, 8.0).context("there is no street here")?;
                t.demolish_road(s, hit.spot.seg)?;
            }
            Wish::Zone { kind, area } => {
                let find = |n: &String| {
                    let k = t.list.zones.iter().position(|z| z.0 == *n);
                    k.with_context(|| format!("there is no [zone.{n}]"))
                };
                let k = kind.as_ref().map(find).transpose()?;
                t.mark(s, k, &line(area)?);
            }
            Wish::Undo => ensure!(t.undo(s)?, "there is nothing to undo"),
            Wish::Redo => ensure!(t.redo(s)?, "there is nothing to redo"),
            _ => {}
        }
        Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wish_survives_the_line() {
        let all = [
            Wish::Undo,
            Wish::Pause(true),
            Wish::Build { kind: "mill".into(), at: [1.0, -2.5], yaw: 90.0 },
            Wish::Send { ids: vec![4 << 32 | 77], to: [0.0, 3.0] },
        ];
        for w in all {
            let b = serde_json::to_vec(&w).unwrap();
            assert_eq!(serde_json::from_slice::<Wish>(&b).unwrap(), w);
            assert!(ASKS.contains(&w.what()));
        }
        assert_eq!(Wish::Demolish { id: 9 }.args()["id"], 9);
        assert_eq!((Wish::Undo.args(), Wish::Again.what()), (Value::Null, ""));
    }
}
