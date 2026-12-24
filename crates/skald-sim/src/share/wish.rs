//! Worum ein Gast bittet. Ob es geschieht, entscheidet der Server, und dort gelten dieselben Regeln wie für ihn.
use crate::town::Piece;
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Worum man bitten kann, wie es in `[share] ask` steht
pub const ASKS: [&str; 8] = ["build", "demolish", "road", "zone", "paste", "undo", "speed", "send"];
/// So viele Punkte hat eine Straße oder Fläche höchstens
const POINTS: usize = 256;
/// Bytes einer Bitte: Längere Nachrichten nimmt ein Server von niemandem an
const LONG: usize = 15 << 10;
/// So viel Text eines kopierten Stücks geht in eine davon
const PART: usize = 12 << 10;
/// Kennungen in einer Bitte. Eine größere Gruppe geht in Stücken hinaus
const IDS: usize = 1000;
/// So viele setzt der Server wieder zusammen
const GROUP: usize = 1 << 16;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    /// Alles noch einmal schicken
    Again,
    /// Nicht mitrechnen, nur hören, was sich ändert: Hier käme etwas anderes heraus, oder es dauert zu lange
    News,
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
    /// Ein kopiertes Stück Stadt. Ein großes geht in Teilen hinaus
    Paste {
        piece: Piece,
        at: [f32; 2],
        yaw: f32,
    },
    /// Rezept und Ware einer Maschine, leer = keins. Was fehlt, bleibt
    Tune {
        id: u64,
        recipe: Option<String>,
        only: Option<String>,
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
            Wish::Again | Wish::News => "",
            Wish::Build { .. } | Wish::Tune { .. } => "build",
            Wish::Demolish { .. } | Wish::DemolishRoad { .. } => "demolish",
            Wish::Road { .. } => "road",
            Wish::Zone { .. } => "zone",
            Wish::Paste { .. } => "paste",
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
            Wish::Paste { piece, at, yaw } => {
                let part = |piece| one(&Wish::Paste { piece, at: *at, yaw: *yaw });
                piece.parts(PART).into_iter().map(part).collect()
            }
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
            (Wish::Paste { piece, at, yaw }, Wish::Paste { piece: more, at: there, yaw: turn }) => {
                return (*at, *yaw) == (*there, *turn) && piece.join(more);
            }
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
            Wish::Paste { piece, .. } => 1 + piece.len() / 64,
            _ => 1,
        }
    }
    /// Alle Orte, von denen sie spricht
    fn spots(&self) -> &[[f32; 2]] {
        match self {
            Wish::Build { at, .. } | Wish::DemolishRoad { at } | Wish::Paste { at, .. } => std::slice::from_ref(at),
            Wish::Send { to, .. } => std::slice::from_ref(to),
            Wish::Road { points: all, .. } | Wish::Zone { area: all, .. } => all,
            _ => &[],
        }
    }
    /// Sind alle Zahlen darin Zahlen?
    pub fn is_real(&self) -> bool {
        let more = match self {
            Wish::Build { yaw: v, .. } | Wish::Paste { yaw: v, .. } | Wish::Speed(v) => *v,
            _ => 0.0,
        };
        let piece = !matches!(self, Wish::Paste { piece, .. } if !piece.is_real());
        piece && more.is_finite() && self.spots().iter().flatten().all(|v| v.is_finite())
    }
    /// Kann ein Gast so etwas bitten?
    pub(crate) fn check(&self) -> Result<()> {
        ensure!(self.is_real(), "this is no place");
        if matches!(self, Wish::Road { .. } | Wish::Zone { .. }) {
            ensure!((2..=POINTS).contains(&self.spots().len()), "a street or area takes 2 to {POINTS} points");
        }
        if let Wish::Tune { recipe, only, .. } = self {
            let short = [recipe, only].into_iter().flatten().all(|n| n.len() < 200);
            ensure!(short, "this name is too long");
        }
        if let Wish::Paste { piece, .. } = self {
            piece.check()?;
        }
        Ok(())
    }
    /// Dieselbe Bitte mit allen Orten in diesem Rechteck
    pub(crate) fn within(&self, lo: Vec2, hi: Vec2) -> Self {
        let mut w = self.clone();
        let on = |p: &mut [f32; 2]| *p = Vec2::from(*p).clamp(lo, hi).into();
        match &mut w {
            Wish::Build { at, yaw, .. } => {
                on(at);
                *yaw %= 360.0;
            }
            Wish::Paste { piece, at, yaw } => {
                on(at);
                *yaw %= 360.0;
                // Um die Mitte herum, und nie größer als das Ganze
                *piece = piece.map(|p| p.clamp(lo - hi, hi - lo));
            }
            Wish::DemolishRoad { at } => on(at),
            Wish::Send { to, .. } => on(to),
            Wish::Road { points: all, .. } | Wish::Zone { area: all, .. } => all.iter_mut().for_each(on),
            _ => {}
        }
        w
    }
    /// Die Angaben dazu, für Skripte
    pub fn args(&self) -> Value {
        match serde_json::to_value(self) {
            Ok(Value::Object(m)) => m.into_iter().next().map_or(Value::Null, |v| v.1),
            _ => Value::Null,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::desc::StartBuilding;
    #[test]
    fn a_wish_survives_the_line() {
        let all = [
            Wish::Undo,
            Wish::Pause(true),
            Wish::Tune { id: 3 << 32 | 9, recipe: None, only: Some("ore".into()) },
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
        // Ein ganzes Viertel auch nicht
        let house = StartBuilding { kind: "mill".into(), pos: [100.25, -7.5], yaw: Some(12.25) };
        let piece = Piece { buildings: vec![house; 900], ..Piece::default() };
        let w = Wish::Paste { piece, at: [5.0, 6.0], yaw: 90.0 };
        let mut all = w.pack().unwrap().into_iter().map(|b| Wish::open(&b).unwrap());
        let mut first = all.next().unwrap();
        assert!(all.all(|n| first.join(&n)) && first == w && !first.join(&w));
        // Was drüben niemand lesen könnte
        let at = [f32::NAN, 0.0];
        assert!(Wish::Build { kind: "mill".into(), at, yaw: 0.0 }.pack().is_err());
        assert!(Wish::Build { kind: "m".repeat(20_000), at: [0.0; 2], yaw: 0.0 }.pack().is_err());
        assert_eq!(Wish::Demolish { id: 9 }.args()["id"], 9);
        assert_eq!((Wish::Undo.args(), Wish::Again.what()), (Value::Null, ""));
    }
}
