//! USD lesen und als glTF im Speicher ausgeben: die Textform (`.usda`), die binäre (`.usdc`), beides unter `.usd`, und
//! das Archiv mit Bildern (`.usdz`). Beide Formen ergeben denselben Baum aus Dingen ([`Prim`]). Verweise auf andere
//! Dateien, Varianten und Erbschaften löst `compose` auf, danach übersetzen die übrigen Teile ihn wie FBX.
//!
//! Eine Bibliothek dafür gibt es nur in C++, und sie ist größer als diese Engine. Gebraucht wird davon wenig.
mod binary;
mod compose;
mod cut;
mod field;
mod files;
mod lamps;
mod look;
mod look_tex;
mod mesh;
mod moves;
mod nodes;
mod place;
mod skin;
mod squeeze;
#[cfg(test)]
mod tests;
mod text;
mod token;
mod zip;

use crate::gltf::Doc;
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, path::Path, rc::Rc};

/// So viele Dinge darf eine Datei enthalten, auch nach dem Auflösen aller Verweise
const MOST: usize = 200_000;
/// So tief dürfen sie ineinanderstecken
const DEEP: usize = 100;

/// Zahlen oder Texte einer Eigenschaft. Leer steht für „kein Wert“
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Val {
    /// Zahlen je Eintrag: 3 bei einem Punkt, 16 bei einer Matrix
    wide: usize,
    nums: Vec<f64>,
    texts: Vec<String>,
}
impl Val {
    fn num(&self) -> Option<f64> {
        self.nums.first().copied().filter(|x| x.is_finite())
    }
    fn text(&self) -> Option<&str> {
        self.texts.first().map(String::as_str)
    }
    /// Einträge aus `N` Zahlen. Leer, wenn sie anders gebaut sind
    fn rows<const N: usize>(&self) -> Vec<[f32; N]> {
        if self.wide != N {
            return vec![];
        }
        let one = |r: &[f64]| std::array::from_fn(|k| if r[k].is_finite() { r[k] as f32 } else { 0.0 });
        self.nums.chunks_exact(N).map(one).collect()
    }
    /// Nummern. Was keine ist, zeigt ins Leere
    fn ids(&self) -> Vec<usize> {
        self.nums.iter().map(|x| if *x >= 0.0 && *x < 4e9 { *x as usize } else { usize::MAX }).collect()
    }
}
/// Eine Eigenschaft: ein Wert, Werte zu Zeiten oder Verweise auf anderes
#[derive(Clone, Debug, Default)]
pub struct Prop {
    /// Zum Beispiel `texCoord2f[]`
    kind: String,
    value: Option<Rc<Val>>,
    samples: Rc<Vec<(f64, Val)>>,
    /// Verbindungen und Ziele als ganze Pfade
    links: Vec<String>,
    /// Wofür ein Eintrag gilt: `vertex`, `faceVarying` …
    spread: String,
    /// Einträge je Punkt, 0 ohne Angabe
    each: usize,
}
impl Prop {
    /// Der Wert, notfalls der erste einer Bewegung
    fn now(&self) -> Option<&Val> {
        self.value.as_deref().or(self.samples.first().map(|s| &s.1))
    }
    /// Nimmt aus einer schwächeren Angabe, was hier fehlt
    fn fill(&mut self, mut weak: Prop) {
        if self.value.is_some() || !self.samples.is_empty() {
            (weak.value, weak.samples) = (None, Rc::default());
        }
        self.join(weak);
    }
    /// Zwei Zeilen derselben Datei über dieselbe Eigenschaft
    fn join(&mut self, weak: Prop) {
        self.value = self.value.take().or(weak.value);
        if self.samples.is_empty() {
            self.samples = weak.samples;
        }
        if self.links.is_empty() {
            self.links = weak.links;
        }
        if self.kind.is_empty() {
            self.kind = weak.kind;
        }
        if self.spread.is_empty() {
            self.spread = weak.spread;
        }
        self.each = self.each.max(weak.each);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Spec {
    #[default]
    Over,
    Def,
    Class,
}
/// Verweis auf ein Ding, auch in einer anderen Datei. Ohne `prim` ist das wichtigste darin gemeint
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ref {
    file: String,
    prim: String,
}
/// Ein Ding mit allem, was darunter hängt
#[derive(Clone, Debug, Default)]
pub struct Prim {
    name: String,
    kind: String,
    spec: Spec,
    /// Eingeschaltet, wenn die Datei es sagt
    on: Option<bool>,
    props: BTreeMap<String, Prop>,
    refs: Vec<Ref>,
    /// Gewählte Varianten
    chosen: BTreeMap<String, String>,
    variants: BTreeMap<String, BTreeMap<String, Prim>>,
    children: Vec<Prim>,
}
impl Prim {
    fn value(&self, n: &str) -> Option<&Val> {
        self.props.get(n)?.now()
    }
    fn num(&self, n: &str) -> Option<f64> {
        self.value(n)?.num()
    }
    fn text(&self, n: &str) -> Option<&str> {
        self.value(n)?.text()
    }
    fn link(&self, n: &str) -> Option<&str> {
        self.props.get(n)?.links.first().map(String::as_str)
    }
}
/// Eine Datei
#[derive(Clone, Debug, Default)]
pub struct Layer {
    z_up: Option<bool>,
    meters: Option<f64>,
    /// Zeitschritte je Sekunde
    rate: Option<f64>,
    /// Woher sie stammt, laut ihr selbst
    about: String,
    /// Name des wichtigsten Dings
    first: String,
    /// Dateien, die darunter liegen
    subs: Vec<String>,
    /// Das Ding, unter dem alle anderen hängen
    root: Prim,
}
/// Text oder binär, der Anfang sagt es
fn read(b: &[u8]) -> Result<Layer> {
    if b.starts_with(b"PXR-USDC") {
        return binary::read(b);
    }
    ensure!(b.starts_with(b"#usda"), "it is no USD file. Export it again, or export it as .glb");
    text::read(b)
}
/// Pfad eines Dings unter einem anderen
fn below(up: &str, name: &str) -> String {
    format!("{}/{name}", up.trim_end_matches('/'))
}

pub fn open(path: &Path) -> Result<Doc> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let all = || {
        let mut f = files::Files::open(path)?;
        let stage = compose::stage(&mut f)?;
        nodes::build(f, &stage, &stem)
    };
    all().with_context(|| path.display().to_string())
}
