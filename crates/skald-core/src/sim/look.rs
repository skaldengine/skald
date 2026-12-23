//! Wie die Dinge einer Simulation aussehen: Modelle und gebackene Posen je Art, einmal nachgeschlagen.
use anyhow::{Result, ensure};
use skald_sim::{Sim, desc::LookDesc};
use std::{collections::BTreeMap, sync::Arc};

/// Material des Modells → Material, das jemand stattdessen trägt
pub type Paint = Arc<BTreeMap<String, String>>;

#[derive(Clone, Debug, Default)]
pub(super) struct Look {
    pub desc: LookDesc,
    pub model: Vec<String>,
    pub walk: Vec<String>,
    pub idle: Vec<String>,
    pub load: Vec<String>,
    pub paints: Vec<Paint>,
}
#[derive(Clone, Debug, Default)]
pub(super) struct Looks {
    /// Je Art der Simulation in ihrer Reihenfolge
    pub kinds: Vec<Option<Look>>,
    pub people: Vec<Look>,
    pub children: Vec<Look>,
    pub cart: Option<Look>,
}
/// `figur_#` steht für figur_0, figur_1 … so weit es sie gibt. Gibt es keine, kommt figur_0 zurück, damit jemand
/// sagen kann, dass sie fehlt
pub(super) fn poses(name: &str, has: &dyn Fn(&str) -> bool) -> Vec<String> {
    if name.is_empty() {
        return vec![];
    }
    if !name.contains('#') {
        return vec![name.into()];
    }
    let one = |k: usize| name.replace('#', &k.to_string());
    let n = (0..64).take_while(|k| has(&one(*k))).count().max(1);
    (0..n).map(one).collect()
}
impl Look {
    /// So groß ist in dieser Entfernung noch, wer sonst ganz groß wäre: Vor der Grenze `far` wird er kleiner
    pub fn left(&self, d: f32) -> f32 {
        if self.desc.far > 0.0 { ((1.0 - d / self.desc.far) * 8.0).clamp(0.0, 1.0) } else { 1.0 }
    }
    /// Farbe für jemanden mit diesem Zufall
    pub fn tint(&self, luck: u32) -> Option<[f32; 3]> {
        let t = &self.desc.tints;
        (!t.is_empty()).then(|| t[pick(luck, t.len())])
    }
    /// Welche seiner Kleider jemand mit diesem Zufall trägt
    pub fn dress(&self, luck: u32) -> Option<usize> {
        (!self.paints.is_empty()).then(|| pick(luck.rotate_left(9), self.paints.len()))
    }
}
/// Unabhängig davon, welches Aussehen derselbe Zufall gewählt hat
fn pick(luck: u32, n: usize) -> usize {
    (luck.wrapping_mul(0x9E37_79B1) >> 16) as usize % n
}
impl Looks {
    /// Erwachsene, dahinter Kinder
    pub fn figure(&self, k: usize) -> &Look {
        self.people.get(k).unwrap_or_else(|| &self.children[k - self.people.len()])
    }
    /// `parts`: Materialien eines Modells, `None` = das Modell gibt es nicht
    pub fn new<'a>(s: &Sim, parts: &dyn Fn(&str) -> Option<&'a [String]>) -> Result<Self> {
        let has = |n: &str| parts(n).is_some();
        let all: BTreeMap<&String, Look> = s.desc.look.iter().map(|(n, d)| (n, look(d, &has))).collect();
        for (n, l) in &all {
            let models = || [&l.model, &l.walk, &l.idle, &l.load].into_iter().flatten();
            for m in models() {
                ensure!(has(m), "[look.{n}]: there is no model '{m}'");
            }
            for from in l.paints.iter().flat_map(|p| p.keys()) {
                let known = models().any(|m| parts(m).is_some_and(|p| p.contains(from)));
                ensure!(known, "[look.{n}]: paints wants to swap '{from}', but none of its models has that material");
            }
        }
        let get = |n: &str, what: &str| -> Result<Look> {
            let names = || all.keys().map(|n| &n[..]).collect::<Vec<_>>().join(", ");
            let l = all.get(&n.to_string());
            ensure!(l.is_some(), "{what}: there is no [look.{n}]. Known: {}", names());
            Ok(l.unwrap().clone())
        };
        let opt = |n: &str, what: &str| if n.is_empty() { Ok(None) } else { get(n, what).map(Some) };
        let kinds = s.kinds.iter().map(|k| opt(&k.desc.look, &format!("[kind.{}]", s.stage.tables[k.table].name)));
        let p = s.desc.people.clone().unwrap_or_default();
        let many = |v: &[String]| v.iter().map(|n| get(n, "[people]")).collect::<Result<Vec<_>>>();
        for (n, b) in &s.desc.building {
            for m in &b.looks {
                ensure!(has(m), "[building.{n}]: there is no model '{m}'");
            }
        }
        Ok(Self {
            kinds: kinds.collect::<Result<_>>()?,
            people: many(&p.look)?,
            children: many(&p.child)?,
            cart: opt(&s.desc.carts.clone().unwrap_or_default().look, "[carts]")?,
        })
    }
}
fn look(d: &LookDesc, has: &dyn Fn(&str) -> bool) -> Look {
    let p = |n: &str| poses(n, has);
    let paints = d.paints.iter().cloned().map(Arc::new).collect();
    Look { desc: d.clone(), model: p(&d.model), walk: p(&d.walk), idle: p(&d.idle), load: p(&d.load), paints }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_of_poses() {
        let has = |n: &str| ["man_0", "man_1", "man_2"].contains(&n);
        assert_eq!(poses("man_#", &has), ["man_0", "man_1", "man_2"]);
        assert_eq!((poses("tree", &has), poses("cow_#", &has)), (vec!["tree".to_string()], vec!["cow_0".to_string()]));
    }
}
