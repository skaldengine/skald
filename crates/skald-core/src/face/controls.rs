//! Die Regler eines Gesichts: 52 Namen nach ARKit, eigene Formen des Netzes und FACS-Einheiten als Kürzel dafür.
use anyhow::{Result, bail};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Reihenfolge von ARKit, `L`/`R` am Ende sind ausgeschrieben
const ARKIT: &str = "eyeBlinkLeft eyeLookDownLeft eyeLookInLeft eyeLookOutLeft eyeLookUpLeft eyeSquintLeft \
    eyeWideLeft eyeBlinkRight eyeLookDownRight eyeLookInRight eyeLookOutRight eyeLookUpRight eyeSquintRight \
    eyeWideRight jawForward jawLeft jawRight jawOpen mouthClose mouthFunnel mouthPucker mouthLeft mouthRight \
    mouthSmileLeft mouthSmileRight mouthFrownLeft mouthFrownRight mouthDimpleLeft mouthDimpleRight mouthStretchLeft \
    mouthStretchRight mouthRollLower mouthRollUpper mouthShrugLower mouthShrugUpper mouthPressLeft mouthPressRight \
    mouthLowerDownLeft mouthLowerDownRight mouthUpperUpLeft mouthUpperUpRight browDownLeft browDownRight browInnerUp \
    browOuterUpLeft browOuterUpRight cheekPuff cheekSquintLeft cheekSquintRight noseSneerLeft noseSneerRight tongueOut";

/// FACS-Einheit und was sie bei ARKit bewegt. Ohne Seite: beide.
const FACS: &[(u32, &[(&str, f32)])] = &[
    (1, &[("browInnerUp", 1.0)]),
    (2, &[("browOuterUp", 1.0)]),
    (4, &[("browDown", 1.0)]),
    (5, &[("eyeWide", 1.0)]),
    (6, &[("cheekSquint", 1.0)]),
    (7, &[("eyeSquint", 1.0)]),
    (9, &[("noseSneer", 1.0)]),
    (10, &[("mouthUpperUp", 1.0)]),
    (12, &[("mouthSmile", 1.0)]),
    (14, &[("mouthDimple", 1.0)]),
    (15, &[("mouthFrown", 1.0)]),
    (16, &[("mouthLowerDown", 1.0)]),
    (17, &[("mouthShrugLower", 1.0), ("mouthShrugUpper", 0.35)]),
    (18, &[("mouthPucker", 1.0)]),
    (20, &[("mouthStretch", 1.0)]),
    (22, &[("mouthFunnel", 1.0)]),
    (23, &[("mouthPress", 0.7), ("mouthRollLower", 0.3), ("mouthRollUpper", 0.3)]),
    (24, &[("mouthPress", 1.0)]),
    (25, &[("mouthLowerDown", 0.4), ("mouthUpperUp", 0.25), ("jawOpen", 0.05)]),
    (26, &[("jawOpen", 0.4)]),
    (27, &[("jawOpen", 1.0)]),
    (28, &[("mouthRollLower", 1.0), ("mouthRollUpper", 1.0)]),
    (29, &[("jawForward", 1.0)]),
    (34, &[("cheekPuff", 1.0)]),
    (43, &[("eyeBlink", 1.0)]),
    (45, &[("eyeBlink", 1.0)]),
];

/// Regler und wie stark, für einen Wert von 1
pub type Mix = Vec<(usize, f32)>;

/// Alle Regler eines Gesichts und welche Formziele seines Netzes daran hängen
#[derive(Clone, Debug, Default)]
pub struct Controls {
    names: Vec<String>,
    index: HashMap<String, usize>,
    /// Je Formziel: sein Regler und einer für beide Seiten gemeinsam
    targets: Vec<(usize, Option<usize>)>,
    /// Formziele, die anders heißen als der Regler, der sie bewegt: Formziel, Regler, wie stark
    links: Vec<(usize, usize, f32)>,
}

/// `browDown_L` und `browDownLeft` meinen dasselbe
fn plain(n: &str) -> String {
    match (n.strip_suffix("_L"), n.strip_suffix("_R")) {
        (Some(n), _) => format!("{n}Left"),
        (_, Some(n)) => format!("{n}Right"),
        _ => n.to_string(),
    }
}

impl Controls {
    /// `targets`: Namen der Formziele im Netz
    pub fn new<'a>(targets: impl Iterator<Item = &'a str>) -> Self {
        let mut c = Self::default();
        ARKIT.split_whitespace().for_each(|n| {
            c.add(n);
        });
        let all: Vec<String> = targets.map(plain).collect();
        let known: HashSet<&str> = all.iter().map(String::as_str).collect();
        for n in &all {
            let own = c.add(n);
            // Netze dürfen auch halbieren, was ARKit nur im Ganzen kennt. Haben sie auch das Ganze, bewegte es sich doppelt
            let whole = n.strip_suffix("Left").or(n.strip_suffix("Right")).filter(|w| !known.contains(w));
            let both = whole.and_then(|w| c.index.get(w).copied());
            c.targets.push((own, both));
        }
        c
    }
    /// `[shapes]`: `name` bewegt Formziele, die anders heißen. Ohne Seite trägt jede Seite die Hälfte bei
    pub fn link(&mut self, name: &str, to: &BTreeMap<String, f32>) -> Result<()> {
        let Some(from) = self.pair(&plain(name)) else {
            bail!(
                "the face has no shape '{name}' that could move others. Use an ARKit name such as eyeBlink or jawOpen"
            )
        };
        for (n, w) in to {
            let own = self.at(&plain(n));
            let Some(k) = self.targets.iter().position(|t| Some(t.0) == own) else {
                bail!("{name}: the model has no morph target '{n}'")
            };
            self.links.extend(from.map(|i| (k, i, w * 0.5)));
        }
        Ok(())
    }
    fn add(&mut self, n: &str) -> usize {
        if let Some(i) = self.index.get(n) {
            return *i;
        }
        self.names.push(n.into());
        self.index.insert(n.into(), self.names.len() - 1);
        self.names.len() - 1
    }
    pub fn len(&self) -> usize {
        self.names.len()
    }
    pub fn names(&self) -> &[String] {
        &self.names
    }
    /// Regler mit genau diesem Namen
    pub fn at(&self, n: &str) -> Option<usize> {
        self.index.get(n).copied()
    }
    /// Links, rechts. Ohne Seiten zweimal derselbe.
    pub fn pair(&self, n: &str) -> Option<[usize; 2]> {
        let side = |s: &str| self.at(&format!("{n}{s}"));
        side("Left").zip(side("Right")).map(<[_; 2]>::from).or_else(|| self.at(n).map(|i| [i, i]))
    }
    /// Name, `AU12`, `AU12L` oder ein Name ohne Seite, dann beide
    pub fn find(&self, n: &str) -> Result<Mix> {
        if let Some(mix) = self.facs(n) {
            return Ok(mix);
        }
        if let Some(i) = self.at(&plain(n)) {
            return Ok(vec![(i, 1.0)]);
        }
        match self.pair(n) {
            Some(p) => Ok(p.map(|i| (i, 1.0)).into()),
            // Eine Form, die nur manche Netze haben, ist kein Fehler
            None if ["tongueUp", "tongueOut"].contains(&n) => Ok(vec![]),
            None => bail!(
                "the face has no shape '{n}'. Known are ARKit names such as jawOpen or mouthSmileLeft, FACS units \
                 such as AU12 or AU12L, and the morph targets of the model"
            ),
        }
    }
    fn facs(&self, n: &str) -> Option<Mix> {
        let n = n.strip_prefix("AU")?;
        let (n, side) = match (n.strip_suffix('L'), n.strip_suffix('R')) {
            (Some(n), _) => (n, Some(0)),
            (_, Some(n)) => (n, Some(1)),
            _ => (n, None),
        };
        let n: u32 = n.parse().ok()?;
        let parts = FACS.iter().find(|f| f.0 == n)?.1;
        let mut out: Mix = vec![];
        for (name, w) in parts {
            let p = self.pair(name)?;
            for (_, i) in p.iter().enumerate().filter(|(k, _)| side.is_none_or(|s| s == *k)) {
                if !out.iter().any(|o| o.0 == *i) {
                    out.push((*i, *w));
                }
            }
        }
        Some(out)
    }
    /// Stärke jedes Formziels aus den Reglern
    pub fn morphs(&self, v: &[f32], out: &mut Vec<f32>) {
        out.clear();
        out.extend(self.targets.iter().map(|(own, both)| v[*own] + both.map_or(0.0, |b| v[b])));
        self.links.iter().for_each(|(k, i, w)| out[*k] += v[*i] * w);
        out.iter_mut().for_each(|o| *o = o.clamp(-1.0, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_units_and_sides() {
        let c = Controls::new(["browInnerUp_L", "browInnerUp_R", "jawOpen", "scar"].into_iter());
        assert_eq!(c.find("mouthSmile").unwrap().len(), 2);
        assert_eq!(c.find("AU12L").unwrap(), [(c.at("mouthSmileLeft").unwrap(), 1.0)]);
        assert_eq!(c.find("AU26").unwrap(), [(c.at("jawOpen").unwrap(), 0.4)]);
        assert_eq!(c.find("scar").unwrap().len(), 1);
        assert!(c.find("AU99").is_err() && c.find("smile").unwrap_err().to_string().contains("no shape"));
        // Ein Regler für beide Seiten bewegt beide Hälften des Netzes
        let (mut v, mut m) = (vec![0.0; c.len()], vec![]);
        v[c.at("browInnerUp").unwrap()] = 0.5;
        c.morphs(&v, &mut m);
        assert_eq!(m, [0.5, 0.5, 0.0, 0.0]);
        assert_eq!(ARKIT.split_whitespace().count(), 52);
    }
    #[test]
    fn a_model_with_names_of_its_own() {
        let mut c = Controls::new(["Shut", "Shut_L", "Shut_R", "Ah"].into_iter());
        c.link("eyeBlink", &[("Shut".to_string(), 1.0)].into()).unwrap();
        c.link("jawOpen", &[("Ah".to_string(), 0.5)].into()).unwrap();
        let (mut v, mut m) = (vec![0.0; c.len()], vec![]);
        for n in ["eyeBlinkLeft", "eyeBlinkRight", "jawOpen"] {
            v[c.at(n).unwrap()] = 1.0;
        }
        c.morphs(&v, &mut m);
        assert_eq!(m, [1.0, 0.0, 0.0, 0.5], "the halves rest while the whole moves");
        let to = [("Oh".to_string(), 1.0)].into();
        assert!(c.link("jawOpen", &to).unwrap_err().to_string().contains("'Oh'"));
        assert!(c.link("snout", &to).unwrap_err().to_string().contains("no shape 'snout'"));
    }
}
