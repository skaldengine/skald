//! Ohne Bild laufen lassen und Werte ausprobieren: Wo kippt es, und was ging zuerst schief?
mod stuck;
mod tip;

pub use stuck::stuck;
pub use tip::{Tip, tip};

use crate::{Ask, Land, Sim, SimDesc};
use anyhow::Result;
use rayon::prelude::*;

/// Ein Wert, der ausprobiert wird, und seine Möglichkeiten
#[derive(Clone, Debug)]
pub struct Try {
    pub key: String,
    pub values: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct Outcome {
    pub set: Vec<(String, String)>,
    pub seed: u64,
    /// Tag, an dem es kippte, und was zuerst ging
    pub tip: Option<Tip>,
    /// Anteil der Zeit, in der das Ziel erfüllt war
    pub good: f32,
    /// Letzte Werte der gewünschten Reihen
    pub last: Vec<f32>,
    pub error: Option<String>,
}
/// Alle Kombinationen
pub fn combine(tries: &[Try]) -> Vec<Vec<(String, String)>> {
    tries.iter().fold(vec![vec![]], |all, t| {
        let with = |a: &Vec<(String, String)>, v: &String| {
            let mut a = a.clone();
            a.push((t.key.clone(), v.clone()));
            a
        };
        all.iter().flat_map(|a| t.values.iter().map(move |v| with(a, v))).collect()
    })
}
/// `goal`: eine Bedingung aus Zahlenreihen und Fragen, stündlich geprüft
#[allow(clippy::too_many_arguments)]
pub fn balance(
    files: &[(String, String)],
    base: &[(String, String)],
    tries: &[Try],
    seeds: &[u64],
    days: f32,
    goal: Option<&str>,
    show: &[String],
    land: &dyn Land,
) -> Result<Vec<Outcome>> {
    // Fehler in der Beschreibung selbst gleich melden statt bei jedem Versuch
    SimDesc::read(files, base)?;
    let all: Vec<_> = combine(tries).into_iter().flat_map(|c| seeds.iter().map(move |s| (c.clone(), *s))).collect();
    Ok(all
        .into_par_iter()
        .map(|(set, seed)| {
            // Auf jedem Kern läuft schon ein Versuch, darin hilft niemand mehr
            skald_work::serial(true);
            let mut changes = base.to_vec();
            changes.extend(set.clone());
            let mut o = Outcome { set, seed, tip: None, good: 0.0, last: vec![], error: None };
            let run = || -> Result<(Sim, f32)> {
                let mut s = Sim::new(SimDesc::read(files, &changes)?, land, seed)?;
                let ask = goal.map(|g| Goal::read(&s, g)).transpose()?;
                let (mut good, mut n) = (0, 0);
                let hour = s.clock.ticks(1.0).max(1);
                for k in 0..(days * s.clock.per_day() as f32) as u32 {
                    s.step();
                    if k % hour == 0 {
                        n += 1;
                        good += ask.as_ref().is_none_or(|a| a.holds(&mut s)) as u32;
                    }
                }
                Ok((s, good as f32 / n.max(1) as f32))
            };
            match run() {
                Ok((s, good)) => {
                    o.tip = tip(&s);
                    o.good = good;
                    o.last = show.iter().map(|n| s.series.last(n).unwrap_or(f32::NAN)).collect();
                }
                Err(e) => o.error = Some(format!("{e:#}")),
            }
            // Der Thread gehört rayon und rechnet später vielleicht etwas anderes
            skald_work::serial(false);
            o
        })
        .collect())
}
/// `mean(people, mood) > 0.5` oder `price.bread < 9`
#[derive(Clone, Debug)]
pub struct Goal {
    left: Side,
    op: String,
    right: Side,
}
#[derive(Clone, Debug)]
enum Side {
    Number(f64),
    Series(String),
    Ask(Box<Ask>),
}
impl Goal {
    pub fn read(s: &Sim, text: &str) -> Result<Self> {
        let op = [">=", "<=", "==", ">", "<"].into_iter().find_map(|o| {
            let deep = |i: usize| text[..i].matches('(').count() == text[..i].matches(')').count();
            text.match_indices(o).find(|m| deep(m.0)).map(|m| (m.0, o))
        });
        let Some((i, op)) = op else { anyhow::bail!("a goal is a comparison like \"people > 500\"") };
        let side = |t: &str| -> Result<Side> {
            let t = t.trim();
            if let Ok(v) = t.parse() {
                return Ok(Side::Number(v));
            }
            if s.series.get(t).is_some() {
                return Ok(Side::Series(t.into()));
            }
            Ask::read(&s.stage, t).map(|a| Side::Ask(Box::new(a)))
        };
        Ok(Self { left: side(&text[..i])?, op: op.into(), right: side(&text[i + op.len()..])? })
    }
    pub fn holds(&self, s: &mut Sim) -> bool {
        let mut v = |x: &Side| match x {
            Side::Number(v) => *v,
            Side::Series(n) => s.series.last(n).unwrap_or(0.0) as f64,
            Side::Ask(a) => s.stage.ask(a),
        };
        let (a, b) = (v(&self.left), v(&self.right));
        match &self.op[..] {
            ">" => a > b,
            "<" => a < b,
            ">=" => a >= b,
            "<=" => a <= b,
            _ => (a - b).abs() < 1e-6,
        }
    }
}
