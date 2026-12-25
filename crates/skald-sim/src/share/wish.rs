use crate::town::Piece;
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const ASKS: [&str; 8] = ["build", "demolish", "road", "zone", "paste", "undo", "speed", "send"];
const POINTS: usize = 256;
const LONG: usize = 15 << 10;
const PART: usize = 12 << 10;
const IDS: usize = 1000;
const GROUP: usize = 1 << 16;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    Again,
    News,
    Build { kind: String, at: [f32; 2], yaw: f32 },
    Demolish { id: u64 },
    Road { kind: String, points: Vec<[f32; 2]> },
    DemolishRoad { at: [f32; 2] },
    Zone { kind: Option<String>, area: Vec<[f32; 2]> },
    Paste { piece: Piece, at: [f32; 2], yaw: f32 },
    Tune { id: u64, recipe: Option<String>, only: Option<String> },
    Undo,
    Redo,
    Speed(f32),
    Pause(bool),
    Send { ids: Vec<u64>, to: [f32; 2] },
    Halt { ids: Vec<u64> },
}
impl Wish {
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
    pub fn heavy(&self) -> usize {
        match self {
            Wish::Send { ids, .. } | Wish::Halt { ids } => 1 + ids.len() / 8192,
            Wish::Paste { piece, .. } => 1 + piece.len() / 64,
            _ => 1,
        }
    }
    fn spots(&self) -> &[[f32; 2]] {
        match self {
            Wish::Build { at, .. } | Wish::DemolishRoad { at } | Wish::Paste { at, .. } => std::slice::from_ref(at),
            Wish::Send { to, .. } => std::slice::from_ref(to),
            Wish::Road { points: all, .. } | Wish::Zone { area: all, .. } => all,
            _ => &[],
        }
    }
    pub fn is_real(&self) -> bool {
        let more = match self {
            Wish::Build { yaw: v, .. } | Wish::Paste { yaw: v, .. } | Wish::Speed(v) => *v,
            _ => 0.0,
        };
        let piece = !matches!(self, Wish::Paste { piece, .. } if !piece.is_real());
        piece && more.is_finite() && self.spots().iter().flatten().all(|v| v.is_finite())
    }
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
                *piece = piece.map(|p| p.clamp(lo - hi, hi - lo));
            }
            Wish::DemolishRoad { at } => on(at),
            Wish::Send { to, .. } => on(to),
            Wish::Road { points: all, .. } | Wish::Zone { area: all, .. } => all.iter_mut().for_each(on),
            _ => {}
        }
        w
    }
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
        let w = Wish::Send { ids: (0..5500).map(|k| 9 << 32 | k << 10 | 1).collect(), to: [1.0, 2.0] };
        let mut all = w.pack().unwrap().into_iter().map(|b| Wish::open(&b).unwrap());
        let mut first = all.next().unwrap();
        assert!(all.all(|n| first.join(&n)) && first == w);
        assert!(!first.join(&Wish::Send { ids: vec![1], to: [1.0, 2.5] }) && !first.join(&Wish::Undo));
        let house = StartBuilding { kind: "mill".into(), pos: [100.25, -7.5], yaw: Some(12.25) };
        let piece = Piece { buildings: vec![house; 900], ..Piece::default() };
        let w = Wish::Paste { piece, at: [5.0, 6.0], yaw: 90.0 };
        let mut all = w.pack().unwrap().into_iter().map(|b| Wish::open(&b).unwrap());
        let mut first = all.next().unwrap();
        assert!(all.all(|n| first.join(&n)) && first == w && !first.join(&w));
        let at = [f32::NAN, 0.0];
        assert!(Wish::Build { kind: "mill".into(), at, yaw: 0.0 }.pack().is_err());
        assert!(Wish::Build { kind: "m".repeat(20_000), at: [0.0; 2], yaw: 0.0 }.pack().is_err());
        assert_eq!(Wish::Demolish { id: 9 }.args()["id"], 9);
        assert_eq!((Wish::Undo.args(), Wish::Again.what()), (Value::Null, ""));
    }
}
