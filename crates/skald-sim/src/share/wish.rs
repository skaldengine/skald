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
/// Bytes einer Bitte: Längere Nachrichten nimmt ein Server von niemandem an
const LONG: usize = 15 << 10;
/// Kennungen in einer Bitte. Eine größere Gruppe geht in Stücken hinaus
const IDS: usize = 1000;
/// So viele setzt der Server wieder zusammen
const GROUP: usize = 1 << 16;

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
    /// Für die Leitung. Was der Server nicht lesen könnte, geht gar nicht erst hinaus
    pub fn pack(&self) -> Result<Vec<Vec<u8>>> {
        let one = |w: &Self| -> Result<Vec<u8>> {
            let b = serde_json::to_vec(w)?;
            ensure!(b.len() <= LONG, "too much at once");
            ensure!(Self::open(&b).is_ok(), "this is no place: something was divided by zero");
            Ok(b)
        };
        match self {
            Wish::Send { ids, to } => ids.chunks(IDS).map(|c| one(&Wish::Send { ids: c.into(), to: *to })).collect(),
            Wish::Halt { ids } => ids.chunks(IDS).map(|c| one(&Wish::Halt { ids: c.into() })).collect(),
            _ => Ok(vec![one(self)?]),
        }
    }
    pub fn open(b: &[u8]) -> Result<Self> {
        ensure!(b.len() <= LONG, "this request is too long");
        Ok(serde_json::from_slice(b)?)
    }
    /// Ein weiteres Stück derselben Gruppe aufnehmen. `false`: Das ist etwas anderes
    pub fn join(&mut self, next: &Self) -> bool {
        let (ids, more) = match (self, next) {
            (Wish::Send { ids, to }, Wish::Send { ids: more, to: there }) if to == there => (ids, more),
            (Wish::Halt { ids }, Wish::Halt { ids: more }) => (ids, more),
            _ => return false,
        };
        let fits = ids.len() + more.len() <= GROUP;
        if fits {
            ids.extend_from_slice(more);
        }
        fits
    }
    /// Wie viele kleine Bitten sie aufwiegt
    pub fn heavy(&self) -> usize {
        match self {
            Wish::Send { ids, .. } | Wish::Halt { ids } => 1 + ids.len() / 8192,
            _ => 1,
        }
    }
    /// Alle Orte, von denen sie spricht
    fn spots(&self) -> &[[f32; 2]] {
        match self {
            Wish::Build { at, .. } | Wish::DemolishRoad { at } => std::slice::from_ref(at),
            Wish::Send { to, .. } => std::slice::from_ref(to),
            Wish::Road { points: all, .. } | Wish::Zone { area: all, .. } => all,
            _ => &[],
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
/// Der wievielte so heißt. Der Name kommt von draußen und kann lang sein
fn named<'a>(mut all: impl Iterator<Item = &'a String>, what: &str, name: &str) -> Result<usize> {
    let k = all.position(|a| a == name);
    k.with_context(|| format!("there is no [{what}.{}]", name.chars().take(40).collect::<String>()))
}
impl Sim {
    /// Gibt es, wovon die Bitte spricht? Erst dann wird ein Skript gefragt: Es darf sich auf seine Namen verlassen
    pub fn knows(&self, w: &Wish) -> Result<()> {
        ensure!(w.spots().iter().flatten().all(|v| v.is_finite()), "this is no place");
        if matches!(w, Wish::Road { .. } | Wish::Zone { .. }) {
            let n = w.spots().len();
            ensure!((2..=POINTS).contains(&n), "a street or area takes 2 to {POINTS} points");
        }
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
    /// Tun, worum jemand bat. Der Fehler sagt, warum es nicht geht
    pub fn grant(&mut self, w: &Wish) -> Result<()> {
        self.knows(w)?;
        let g = self.stage.ground;
        // Zahlen kommen von draußen: Weit außerhalb ist außerhalb
        let edge = Vec2::splat(g.cell * 4.0);
        let on = |p: &[f32; 2]| Vec2::from(*p).clamp(g.from - edge, g.to() + edge);
        let line = |all: &[[f32; 2]]| all.iter().map(on).collect::<Vec<Vec2>>();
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
                let to = on(to);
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
                let k = named(t.list.works.iter().map(|w| &w.name), "building", kind)?;
                let yaw = if yaw.is_finite() { yaw % 360.0 } else { 0.0 };
                t.build(s, k, on(at), yaw)?;
            }
            Wish::Demolish { id } => {
                let (table, id) = ((id >> 32) as usize, Id(*id as u32));
                ensure!(table == HOUSES && s.tables[HOUSES].at(id).is_some(), "this building is gone");
                t.demolish(s, id)?;
            }
            Wish::Road { kind, points } => {
                let k = named(t.roads.names.iter(), "road", kind)?;
                let p = line(points);
                let long: f32 = p.windows(2).map(|e| e[0].distance(e[1])).sum();
                ensure!(long < (g.to() - g.from).element_sum() * 2.0, "too long for one street");
                t.road(s, k, &p)?;
            }
            Wish::DemolishRoad { at } => {
                let hit = t.roads.nearest(on(at), 8.0).context("there is no street here")?;
                t.demolish_road(s, hit.spot.seg)?;
            }
            Wish::Zone { kind, area } => {
                let find = |n: &String| named(t.list.zones.iter().map(|z| &z.0), "zone", n);
                let k = kind.as_ref().map(find).transpose()?;
                t.mark(s, k, &line(area));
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
            let b = w.pack().unwrap();
            assert_eq!((b.len(), Wish::open(&b[0]).unwrap()), (1, w.clone()));
            assert!(ASKS.contains(&w.what()));
        }
        // Ein Heer passt in keine einzelne Nachricht
        let w = Wish::Send { ids: (0..5500).map(|k| 9 << 32 | k << 10 | 1).collect(), to: [1.0, 2.0] };
        let mut all = w.pack().unwrap().into_iter().map(|b| Wish::open(&b).unwrap());
        let mut first = all.next().unwrap();
        assert!(all.all(|n| first.join(&n)) && first == w);
        assert!(!first.join(&Wish::Send { ids: vec![1], to: [1.0, 2.5] }) && !first.join(&Wish::Undo));
        // Was drüben niemand lesen könnte
        let at = [f32::NAN, 0.0];
        assert!(Wish::Build { kind: "mill".into(), at, yaw: 0.0 }.pack().is_err());
        assert!(Wish::Build { kind: "m".repeat(20_000), at: [0.0; 2], yaw: 0.0 }.pack().is_err());
        assert_eq!(Wish::Demolish { id: 9 }.args()["id"], 9);
        assert_eq!((Wish::Undo.args(), Wish::Again.what()), (Value::Null, ""));
    }
}
