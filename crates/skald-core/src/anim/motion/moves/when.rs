//! Bedingungen für Zustandswechsel: `speed > 0.3 and grounded`.
use crate::anim::motion::Drive;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

/// Was immer zur Verfügung steht
pub const KNOWN: [&str; 9] = ["speed", "want", "ahead", "side", "face", "turn", "grounded", "time", "done"];

/// Zahlen eines Bildes, auch für Mischräume
pub struct Facts<'a> {
    pub drive: &'a Drive,
    /// Sekunden in diesem Zustand
    pub time: f32,
    /// Seine Aufnahme ist zu Ende
    pub done: bool,
    pub own: &'a BTreeMap<String, f32>,
}
impl Facts<'_> {
    pub fn get(&self, n: &str) -> f32 {
        let d = self.drive;
        match n {
            "speed" => d.vel.length(),
            "want" => d.want.length(),
            "ahead" => -d.vel.z,
            "side" => d.vel.x,
            "face" => d.face.to_degrees(),
            "turn" => d.turn.to_degrees(),
            "grounded" => d.grounded as u8 as f32,
            "time" => self.time,
            "done" => self.done as u8 as f32,
            _ => self.own.get(n).copied().unwrap_or(0.0),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Term {
    name: String,
    /// `>`, `<` oder `=`
    op: char,
    x: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct When(Vec<Term>);

impl When {
    pub fn parse(s: &str, own: &BTreeMap<String, f32>) -> Result<Self> {
        let term = |t: &str| {
            let t = t.trim();
            let (t, not) = t.strip_prefix("not ").map_or((t, false), |t| (t.trim(), true));
            let at = t.find(['>', '<', '=']);
            let name = t[..at.unwrap_or(t.len())].trim().to_string();
            ensure!(
                KNOWN.contains(&name.as_str()) || own.contains_key(&name),
                "'{name}' in \"{s}\" is unknown. Allowed: {}, and the names under [param]",
                KNOWN.join(", ")
            );
            let Some(i) = at else {
                // Nur ein Name: wahr, wenn er nicht null ist
                return Ok(Term { name, op: if not { '<' } else { '>' }, x: 0.5 });
            };
            ensure!(!not, "\"{s}\": 'not' goes with a name alone, for example: not grounded");
            let x = t[i + 1..].trim();
            let x = x.parse().with_context(|| format!("\"{s}\": '{x}' is not a number. Write it like: speed > 0.3"))?;
            Ok(Term { name, op: t.as_bytes()[i] as char, x })
        };
        Ok(Self(s.split(" and ").map(term).collect::<Result<_>>()?))
    }
    pub fn holds(&self, f: &Facts) -> bool {
        self.0.iter().all(|t| {
            let v = f.get(&t.name);
            match t.op {
                '>' => v > t.x,
                '<' => v < t.x,
                _ => (v - t.x).abs() < 1e-3,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    #[test]
    fn conditions() {
        let own = [("fear".to_string(), 2.0)].into();
        let d = Drive { vel: Vec3::NEG_Z * 2.0, grounded: true, ..Default::default() };
        let f = Facts { drive: &d, time: 1.0, done: false, own: &own };
        let is = |s: &str| When::parse(s, &own).unwrap().holds(&f);
        assert!(is("speed > 1.5 and grounded") && is("fear = 2") && is("not done") && is("ahead>1"));
        assert!(!is("speed < 1.5") && !is("done") && !is("grounded and time > 3"));
        let e = |s: &str| When::parse(s, &own).unwrap_err().to_string();
        assert!(e("sped > 1").contains("speed") && e("speed > fast").contains("not a number"));
    }
}
