//! Materialien als glTF. Gelesen wird `UsdPreviewSurface`, das jedes Programm schreibt. Reichere Materialien stehen
//! immer nur zusätzlich in einer Datei.
use super::{
    look_tex::{Source, Tex},
    nodes::Build,
};
use crate::fbx::mix::opaque;
use serde_json::{Value, json};

/// Woran man dasselbe Material erkennt: sein Pfad, die UV-Sätze des Netzes, ob man beide Seiten sieht
pub type Which = (String, Vec<String>, bool);

#[derive(Clone, Default)]
pub struct Look {
    /// Nummer in der Ausgabe
    pub own: Option<usize>,
    /// Name der Eckfarben, die es braucht
    pub tint: Option<String>,
}
fn one(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

impl<'a> Build<'a> {
    pub fn look(&mut self, path: &str, uvs: &[String], both: bool) -> Look {
        let which: Which = (path.into(), uvs.into(), both);
        if let Some(l) = self.looks.get(&which) {
            return l.clone();
        }
        let l = match self.all.get(path).copied() {
            Some(p) => {
                let mut l = Look::default();
                let mut j = json!({"name": p.name, "extensions": {}});
                if both {
                    j["doubleSided"] = true.into();
                }
                match self.surface(path) {
                    Some(s) => self.paint(&s, uvs, &mut j, &mut l),
                    None => {
                        let what = "These materials have no USD Preview Surface and arrive grey. Export them with it";
                        self.out.lose(what, &p.name);
                    }
                }
                l.own = Some(self.out.doc.add("materials", j));
                l
            }
            None => {
                self.out.lose("These materials do not exist in the file", path);
                Look::default()
            }
        };
        self.looks.insert(which, l.clone());
        l
    }
    /// Pfad des Knotens, der die Oberfläche beschreibt
    fn surface(&self, path: &str) -> Option<String> {
        let p = self.all.get(path)?;
        let plain = |s: &String| self.all.get(s).is_some_and(|s| s.text("info:id") == Some("UsdPreviewSurface"));
        let ends = p.props.keys().filter(|n| n.starts_with("outputs:") && n.ends_with("surface"));
        ends.filter_map(|n| self.shader(path, n)).find(plain)
    }
    fn number(&self, s: &str, name: &str, or: f64) -> f64 {
        self.value(s, name).and_then(|v| v.num()).unwrap_or(or)
    }
    fn paint(&mut self, s: &str, uvs: &[String], j: &mut Value, l: &mut Look) {
        let mut color = [0.18; 3];
        let mut base = None;
        match self.source(s, "inputs:diffuseColor", uvs) {
            Source::Value(v) => color = v.rows::<3>().first().map_or(color, |c| c.map(|x| one(x as f64))),
            Source::Picture(t) => {
                let [r, g, b, _] = t.factor().map(one);
                color = [r, g, b];
                let i = if t.single {
                    let c = Some(t.channel());
                    self.out.doc.add_mix([c, c, c])
                } else {
                    self.out.texture(t.image)
                };
                base = Some((i, t));
            }
            Source::Tint(n) => {
                color = [1.0; 3];
                l.tint = Some(n);
            }
            Source::None => {}
        }
        let (alpha, base) = self.opacity(s, uvs, base, j);
        let (mut rough, mut metal) = (0.5, 0.0);
        let mut get = |n: &str, to: &mut f64| match self.source(s, n, uvs) {
            Source::Value(v) => {
                *to = v.num().map_or(*to, one);
                None
            }
            Source::Picture(t) => {
                *to = 1.0;
                Some(t)
            }
            _ => None,
        };
        let r = get("inputs:roughness", &mut rough);
        let mut m = get("inputs:metallic", &mut metal);
        if self.number(s, "inputs:useSpecularWorkflow", 0.0) > 0.0 {
            // Glanzfarbe statt Metall: Was hell glänzt, ist Metall in dieser Farbe
            (m, metal) = (None, 0.0);
            let shine = self.value(s, "inputs:specularColor").and_then(|v| v.rows::<3>().first().copied());
            if let Some(c) = shine.filter(|c| c.iter().any(|x| *x > 0.25)) {
                metal = 1.0;
                color = if base.is_some() { color } else { c.map(|x| one(x as f64)) };
            }
        }
        j["pbrMetallicRoughness"] = json!({"baseColorFactor": [color[0], color[1], color[2], alpha],
            "roughnessFactor": rough, "metallicFactor": metal});
        if let Some((i, t)) = &base {
            j["pbrMetallicRoughness"]["baseColorTexture"] = t.link(*i);
        }
        if let Some(t) = r.as_ref().or(m.as_ref()) {
            let i = self.out.doc.add_mix([None, r.as_ref().map(Tex::channel), m.as_ref().map(Tex::channel)]);
            j["pbrMetallicRoughness"]["metallicRoughnessTexture"] = t.link(i);
        }
        if let Source::Picture(t) = self.source(s, "inputs:normal", uvs) {
            j["normalTexture"] = t.link(self.out.texture(t.image));
        }
        if let Source::Picture(t) = self.source(s, "inputs:occlusion", uvs) {
            let i = match t.from {
                0 => self.out.texture(t.image),
                _ => self.out.doc.add_mix([Some(t.channel()), None, None]),
            };
            j["occlusionTexture"] = t.link(i);
        }
        self.glow(s, uvs, j);
        let coat = one(self.number(s, "inputs:clearcoat", 0.0));
        if coat > 0.01 {
            let rough = one(self.number(s, "inputs:clearcoatRoughness", 0.01));
            j["extensions"]["KHR_materials_clearcoat"] =
                json!({"clearcoatFactor": coat, "clearcoatRoughnessFactor": rough});
        }
    }
    fn glow(&mut self, s: &str, uvs: &[String], j: &mut Value) {
        let (color, tex) = match self.source(s, "inputs:emissiveColor", uvs) {
            Source::Value(v) => (v.rows::<3>().first().map_or([0.0; 3], |c| c.map(|x| x.max(0.0) as f64)), None),
            Source::Picture(t) => {
                let [r, g, b, _] = t.factor();
                ([r, g, b], Some(t))
            }
            _ => return,
        };
        let top = color.into_iter().fold(0.0, f64::max);
        if !(top > 1e-4 && top < 1e6) {
            return;
        }
        // Über 1 steht die Stärke in einer eigenen Erweiterung
        let over = top.max(1.0);
        j["emissiveFactor"] = json!(color.map(|x| x / over));
        if over > 1.0 {
            j["extensions"]["KHR_materials_emissive_strength"] = json!({"emissiveStrength": over});
        }
        if let Some(t) = tex {
            j["emissiveTexture"] = t.link(self.out.texture(t.image));
        }
    }
    /// Deckkraft, und das Farbbild mit ihr darin
    fn opacity(
        &mut self,
        s: &str,
        uvs: &[String],
        base: Option<(usize, Tex)>,
        j: &mut Value,
    ) -> (f64, Option<(usize, Tex)>) {
        let edge = self.number(s, "inputs:opacityThreshold", 0.0);
        let cut = |j: &mut Value| {
            j["alphaMode"] = if edge > 0.0 { "MASK" } else { "BLEND" }.into();
            if edge > 0.0 {
                j["alphaCutoff"] = edge.into();
            }
        };
        match self.source(s, "inputs:opacity", uvs) {
            Source::Value(v) => {
                let a = v.num().map_or(1.0, one);
                if a < 0.01 {
                    self.out.lose("These materials are invisible in the file, they are drawn anyway", s);
                    return (1.0, base);
                }
                // Eine Schwelle macht aus einem einzelnen Wert ganz oder gar nicht
                if a > 0.99 || edge > 0.0 {
                    return (1.0, base);
                }
                cut(j);
                (a, base)
            }
            Source::Picture(t) => {
                let mask = self.out.texture(t.image);
                let same = base.as_ref().is_some_and(|b| b.0 == mask && t.from == 3);
                let img = self.pixels(mask);
                // Viele Programme verbinden die Deckkraft immer, auch wenn das Bild überall deckt
                if (same || t.from == 3) && img.pixels().all(|p| p[3] > 250) {
                    return (1.0, base);
                }
                cut(j);
                if same {
                    return (1.0, base);
                }
                let color = base.as_ref().map(|b| self.pixels(b.0));
                let both = self.made(opaque(color.as_ref(), &img));
                (1.0, Some((both, base.map_or(t, |b| b.1))))
            }
            _ => (1.0, base),
        }
    }
}
