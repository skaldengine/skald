//! Materialien als glTF. Jedes Programm schreibt andere Werte in eine FBX-Datei, `ufbx` ordnet sie nach Bedeutung, und
//! hier wird daraus Farbe, Rauheit, Metall, Deckkraft und Leuchten.
use super::{
    Build,
    mix::{is_grey, opaque, orm, relief},
    name,
    tex::{link, of},
};
use anyhow::Result;
use serde_json::{Value, json};
use ufbx::{Material, MaterialMap, ShaderType, Texture};

/// Bild in der Ausgabe und seine Lage in der Eingabe
type Look<'m> = (usize, &'m Texture);

/// Ein Wert, wenn die Datei ihn nennt
fn value(m: &MaterialMap) -> Option<f64> {
    Some(m.value_vec4.x).filter(|x| m.has_value && x.is_finite())
}
fn rgb(m: &MaterialMap, factor: f64) -> [f64; 3] {
    let v = &m.value_vec4;
    let grey = m.value_components == 1;
    [v.x, if grey { v.x } else { v.y }, if grey { v.x } else { v.z }].map(|x| (x * factor).max(0.0))
}
fn one(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
/// Beleuchtung aus der Zeit vor Metall und Rauheit
fn old(m: &Material) -> bool {
    matches!(m.shader_type, ShaderType::FbxLambert | ShaderType::FbxPhong | ShaderType::Unknown)
}

impl Build<'_> {
    pub fn looks(&mut self) -> Result<()> {
        let scene = self.scene;
        for (id, uvs) in std::mem::take(&mut self.looks) {
            // Die Nummer stammt aus der Datei selbst, trotzdem lieber ein leeres Material als ein Absturz
            let j = scene.materials.get(id as usize).map_or(json!({}), |m| self.look(m, &uvs));
            self.doc.add("materials", j);
        }
        Ok(())
    }
    fn look(&mut self, m: &Material, uvs: &[String]) -> Value {
        let own = name(&m.element);
        let p = &m.pbr;
        let mut j = json!({"name": own, "extensions": {}});
        let base = of(&p.base_color).and_then(|t| Some((self.picture(t)?, t)));
        // Mit Bild gilt das Bild. Die Farbe daneben ist ein Rest aus der Zeit davor
        let factor = value(&p.base_factor).unwrap_or(1.0);
        let color = match base {
            Some(_) => [1.0; 3],
            None if p.base_color.has_value => rgb(&p.base_color, factor).map(one),
            None => [0.8; 3],
        };
        let (alpha, base) = self.opacity(m, base, &mut j);
        let (rough, metal, parts) = self.rough(m, uvs);
        j["pbrMetallicRoughness"] = json!({"baseColorFactor": [color[0], color[1], color[2], alpha],
            "roughnessFactor": rough, "metallicFactor": metal});
        if let Some((i, t)) = base {
            j["pbrMetallicRoughness"]["baseColorTexture"] = link(i, t, uvs);
        }
        if let Some(l) = parts {
            j["pbrMetallicRoughness"]["metallicRoughnessTexture"] = l;
        }
        if let Some(t) = [&p.normal_map, &m.fbx.normal_map, &m.fbx.bump].into_iter().find_map(of)
            && let Some(mut i) = self.picture(t)
        {
            let img = self.pixels(i);
            if is_grey(&img) {
                self.note(format!("Material '{own}': its bump picture became a normal map"));
                i = self.made(relief(&img));
            }
            j["normalTexture"] = link(i, t, uvs);
        }
        if let Some((t, i)) = of(&p.ambient_occlusion).and_then(|t| Some((t, self.picture(t)?))) {
            j["occlusionTexture"] = link(i, t, uvs);
        }
        self.glow(m, uvs, &mut j);
        coats(m, &mut j);
        if m.features.double_sided.enabled {
            j["doubleSided"] = true.into();
        }
        j
    }
    fn glow(&mut self, m: &Material, uvs: &[String], j: &mut Value) {
        let (c, f) = (&m.pbr.emission_color, value(&m.pbr.emission_factor));
        let tex = of(c).filter(|_| f != Some(0.0)).and_then(|t| Some((self.picture(t)?, t)));
        let k = f.unwrap_or(1.0).max(0.0);
        let color = if tex.is_some() {
            [k; 3]
        } else if c.has_value {
            rgb(c, k)
        } else {
            [0.0; 3]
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
        if let Some((i, t)) = tex {
            j["emissiveTexture"] = link(i, t, uvs);
        }
    }
    /// Deckkraft, und das Farbbild mit ihr darin
    fn opacity<'m>(&mut self, m: &'m Material, base: Option<Look<'m>>, j: &mut Value) -> (f64, Option<Look<'m>>) {
        let (p, f) = (&m.pbr.opacity, &m.fbx);
        let past = || [&f.transparency_color, &f.transparency_factor].into_iter().find_map(of).filter(|_| old(m));
        if let Some(t) = of(p).or_else(past)
            && let Some(mask) = self.picture(t)
        {
            j["alphaMode"] = "BLEND".into();
            if base.is_some_and(|b| b.0 == mask) {
                return (1.0, base);
            }
            let color = base.map(|b| self.pixels(b.0));
            let both = self.made(opaque(color.as_ref(), &self.pixels(mask)));
            return (1.0, Some((both, base.map_or(t, |b| b.1))));
        }
        let through = &f.transparency_color;
        let alpha = match value(p) {
            Some(x) => one(x),
            // Durchsichtig ist, was Farbe und Stärke zusammen sagen. Eines allein ist nur eine Voreinstellung
            None if old(m) && through.has_value => {
                let k = value(&f.transparency_factor).unwrap_or(1.0);
                1.0 - one(rgb(through, k).iter().sum::<f64>() / 3.0)
            }
            None => 1.0,
        };
        if alpha < 0.01 {
            self.note(format!("Material '{}' is invisible in the file, it is drawn anyway", name(&m.element)));
            return (1.0, base);
        }
        if alpha < 0.99 {
            j["alphaMode"] = "BLEND".into();
        }
        (alpha, base)
    }
    /// Rauheit, Metall und das Bild für beide
    fn rough(&mut self, m: &Material, uvs: &[String]) -> (f64, f64, Option<Value>) {
        let p = &m.pbr;
        let gloss = p.glossiness.has_value || of(&p.glossiness).is_some();
        let r = if gloss { &p.glossiness } else { &p.roughness };
        let usual = if m.shader_type == ShaderType::FbxLambert { 0.9 } else { 0.6 };
        let mut rough = value(r).map_or(usual, |x| one(if gloss { 1.0 - x } else { x }));
        let mut metal = value(&p.metalness).map_or(0.0, one);
        let mut get = |x| of(x).and_then(|t| Some((self.picture(t)?, t)));
        let (a, b) = (get(r), get(&p.metalness));
        let Some((_, t)) = a.or(b) else { return (rough, metal, None) };
        // Früher stand in dem Bild der Glanz, hell war glatt
        let flip = gloss || old(m);
        let i = match (a, b) {
            (Some(a), Some(b)) if a.0 == b.0 && !flip => a.0,
            _ => {
                let [x, y] = [a, b].map(|i| i.map(|i| self.pixels(i.0)));
                self.made(orm(x.as_ref(), flip, y.as_ref()))
            }
        };
        rough = if a.is_some() { 1.0 } else { rough };
        metal = if b.is_some() { 1.0 } else { metal };
        (rough, metal, Some(link(i, t, uvs)))
    }
}
/// Durchlass, Lack und Flor, wo die Datei sie eigens nennt
fn coats(m: &Material, j: &mut Value) {
    let p = &m.pbr;
    if m.features.unlit.enabled {
        j["extensions"]["KHR_materials_unlit"] = json!({});
    }
    let has = |x: &MaterialMap| value(x).map(one).filter(|x| *x > 0.01);
    // Die Alten haben dafür nur Voreinstellungen, die niemand meint
    let modern = !old(m) && !matches!(m.shader_type, ShaderType::BlenderPhong | ShaderType::WavefrontMtl);
    if let Some(k) = has(&p.transmission_factor).filter(|_| modern) {
        j["extensions"]["KHR_materials_transmission"] = json!({"transmissionFactor": k});
        if let Some(n) = value(&p.specular_ior).filter(|n| (1.0..4.0).contains(n)) {
            j["extensions"]["KHR_materials_ior"] = json!({"ior": n});
        }
        if k > 0.5 && p.transmission_color.has_value {
            let [r, g, b] = rgb(&p.transmission_color, 1.0).map(one);
            j["pbrMetallicRoughness"]["baseColorFactor"] = json!([r, g, b, 1.0]);
        }
    }
    if let Some(k) = has(&p.coat_factor) {
        let rough = value(&p.coat_roughness).map_or(0.05, one);
        j["extensions"]["KHR_materials_clearcoat"] = json!({"clearcoatFactor": k, "clearcoatRoughnessFactor": rough});
    }
    if let Some(k) = has(&p.sheen_factor) {
        let c = if p.sheen_color.has_value { rgb(&p.sheen_color, k) } else { [k; 3] };
        j["extensions"]["KHR_materials_sheen"] = json!({"sheenColorFactor": c.map(one)});
    }
}
