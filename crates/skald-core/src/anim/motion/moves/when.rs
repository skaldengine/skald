//! Zahlen einer Figur und Bedingungen damit: `speed > 0.3 and grounded or done`.
use crate::anim::motion::Drive;
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Eine Zahl, einmal beim Laden nachgeschlagen
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Speed,
    Want,
    Ahead,
    Side,
    Up,
    Slope,
    Face,
    Turn,
    AimSide,
    AimUp,
    Grounded,
    Time,
    Done,
    /// Aus `[param]`, der wievielte
    Own(usize),
}
const KNOWN: [(&str, Slot); 13] = [
    ("speed", Slot::Speed),
    ("want", Slot::Want),
    ("ahead", Slot::Ahead),
    ("side", Slot::Side),
    ("up", Slot::Up),
    ("slope", Slot::Slope),
    ("face", Slot::Face),
    ("turn", Slot::Turn),
    ("aim_side", Slot::AimSide),
    ("aim_up", Slot::AimUp),
    ("grounded", Slot::Grounded),
    ("time", Slot::Time),
    ("done", Slot::Done),
];
/// Namen aus `[param]`, nach dem Alphabet
pub type Names = BTreeMap<String, f32>;

impl Slot {
    /// Alle eingebauten
    pub fn all() -> impl Iterator<Item = Self> {
        KNOWN.into_iter().map(|k| k.1)
    }
    pub fn parse(n: &str, own: &Names) -> Result<Self> {
        if let Some(s) = KNOWN.iter().find(|k| k.0 == n) {
            return Ok(s.1);
        }
        if let Some(i) = own.keys().position(|k| k == n) {
            return Ok(Self::Own(i));
        }
        let known = KNOWN.map(|k| k.0).join(", ");
        bail!("'{n}' is unknown. Allowed: {known}, and the names under [param]")
    }
    pub fn name(self, own: &Names) -> String {
        match self {
            Self::Own(i) => own.keys().nth(i).cloned().unwrap_or_default(),
            s => KNOWN.iter().find(|k| k.1 == s).map_or("", |k| k.0).into(),
        }
    }
}
/// Zahlen eines Bildes, auch für Mischräume und Ebenen
pub struct Facts<'a> {
    pub drive: &'a Drive,
    /// Sekunden in diesem Zustand
    pub time: f32,
    /// Seine Aufnahme ist zu Ende
    pub done: bool,
    pub own: &'a [f32],
}
impl Facts<'_> {
    pub fn get(&self, s: Slot) -> f32 {
        let d = self.drive;
        match s {
            Slot::Speed => d.vel.length(),
            Slot::Want => d.want.length(),
            Slot::Ahead => -d.vel.z,
            Slot::Side => d.vel.x,
            Slot::Up => d.up,
            Slot::Slope => d.slope,
            Slot::Face => d.face.to_degrees(),
            Slot::Turn => d.turn.to_degrees(),
            Slot::AimSide => d.aim.x,
            Slot::AimUp => d.aim.y,
            Slot::Grounded => d.grounded as u8 as f32,
            Slot::Time => self.time,
            Slot::Done => self.done as u8 as f32,
            Slot::Own(i) => self.own.get(i).copied().unwrap_or(0.0),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Term {
    slot: Slot,
    /// `>`, `<` oder `=`
    op: char,
    x: f32,
}
impl Term {
    fn parse(t: &str, own: &Names) -> Result<Self> {
        let t = t.trim();
        let (t, not) = t.strip_prefix("not ").map_or((t, false), |t| (t.trim(), true));
        let at = t.find(['>', '<', '=']);
        let slot = Slot::parse(t[..at.unwrap_or(t.len())].trim(), own)?;
        let Some(i) = at else {
            // Nur ein Name: wahr, wenn er nicht null ist
            return Ok(Self { slot, op: if not { '<' } else { '>' }, x: 0.5 });
        };
        ensure!(!not, "'not' goes with a name alone, for example: not grounded");
        let x = t[i + 1..].trim();
        let x = x.parse().with_context(|| format!("'{x}' is not a number. Write it like: speed > 0.3"))?;
        Ok(Self { slot, op: t.as_bytes()[i] as char, x })
    }
    fn holds(&self, f: &Facts) -> bool {
        let v = f.get(self.slot);
        match self.op {
            '>' => v > self.x,
            '<' => v < self.x,
            _ => (v - self.x).abs() < 1e-3,
        }
    }
}
/// Eins davon muss ganz stimmen
#[derive(Clone, Debug, PartialEq)]
pub struct When {
    any: Vec<Vec<Term>>,
    pub text: String,
}
impl When {
    pub fn parse(s: &str, own: &Names) -> Result<Self> {
        let all = |s: &str| s.split(" and ").map(|t| Term::parse(t, own)).collect::<Result<_>>();
        let any = s.split(" or ").map(all).collect::<Result<_>>().with_context(|| format!("\"{s}\""))?;
        Ok(Self { any, text: s.into() })
    }
    pub fn holds(&self, f: &Facts) -> bool {
        self.any.iter().any(|a| a.iter().all(|t| t.holds(f)))
    }
    /// Was noch nicht stimmt, in dem Teil zwischen `or`, dem am wenigsten fehlt. Leer, wenn sie gilt
    pub fn missing(&self, f: &Facts) -> Vec<&str> {
        let parts = self.any.iter().zip(self.text.split(" or "));
        let short = parts.map(|(all, text)| {
            let terms = all.iter().zip(text.split(" and "));
            terms.filter(|(t, _)| !t.holds(f)).map(|(_, text)| text.trim()).collect::<Vec<_>>()
        });
        short.min_by_key(Vec::len).unwrap_or_default()
    }
    /// Alle Zahlen, auf die sie schaut
    pub fn slots(&self) -> impl Iterator<Item = Slot> {
        self.any.iter().flatten().map(|t| t.slot)
    }
}
/// Feste Zahl oder der Name einer veränderlichen
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum NumDesc {
    Fixed(f32),
    Named(String),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Fixed(f32),
    Slot(Slot),
}
impl Num {
    pub fn new(d: &NumDesc, own: &Names) -> Result<Self> {
        Ok(match d {
            NumDesc::Fixed(x) => Self::Fixed(*x),
            NumDesc::Named(n) => Self::Slot(Slot::parse(n, own)?),
        })
    }
    pub fn get(self, f: &Facts) -> f32 {
        match self {
            Self::Fixed(x) => x,
            Self::Slot(s) => f.get(s),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn conditions() {
        let own = [("brave".to_string(), 0.0), ("fear".to_string(), 2.0)].into();
        let d = Drive { vel: Vec3::NEG_Z * 2.0, grounded: true, ..Default::default() };
        let f = Facts { drive: &d, time: 1.0, done: false, own: &[0.0, 2.0] };
        let is = |s: &str| When::parse(s, &own).unwrap().holds(&f);
        assert!(is("speed > 1.5 and grounded") && is("fear = 2") && is("not done") && is("ahead>1"));
        assert!(!is("speed < 1.5") && !is("done") && !is("grounded and time > 3"));
        assert!(is("done or fear > 1") && is("done and brave or grounded") && !is("done or brave"));
        let e = |s: &str| format!("{:#}", When::parse(s, &own).unwrap_err());
        assert!(e("sped > 1").contains("speed") && e("speed > fast").contains("not a number"));
        let w = When::parse("done and grounded or speed > 3 and fear = 2 and time > 5", &own).unwrap();
        assert_eq!(w.missing(&f), ["done"]);
        assert!(When::parse("done or grounded", &own).unwrap().missing(&f).is_empty());
        assert_eq!(Slot::parse("fear", &own).unwrap().name(&own), "fear");
    }
}
