//! Materialien aus Unity (`.mat`) als die von glTF. Die Namen darin wählt der Shader. Bekannt sind die von „Standard“,
//! „Lit“ aus der Universal und „Lit“ aus der High Definition Render Pipeline. Glätte ist dort das Gegenteil von
//! Rauheit und steht in der Deckkraft eines Bilds.
use super::{
    Project,
    file::read,
    yaml::{id, number, numbers},
};
use crate::{
    gltf::Channel,
    project::{linear, short, stem},
};
use serde_json::{Value, json};
use std::path::Path;

/// Klasse eines Materials
const MATERIAL: u32 = 21;

/// Eine Liste von Werten mit Namen: `- _Color: {…}`, früher `- first: {name: _Color}` und `second: {…}`
struct List<'a>(&'a Value);
impl<'a> List<'a> {
    fn get(&self, name: &str) -> Option<&'a Value> {
        self.0.as_array()?.iter().find_map(|v| match v.get("first") {
            Some(f) => (f == name || f["name"] == name).then(|| &v["second"]),
            None => v.get(name),
        })
    }
    fn number(&self, names: &[&str]) -> Option<f32> {
        names.iter().find_map(|n| number(self.get(n)?))
    }
}

impl Project {
    /// Nummer des Materials hinter einem Verweis
    pub fn look(&mut self, v: &Value) -> Option<usize> {
        let way = self.way(v)?;
        if !way.extension().is_some_and(|e| e.eq_ignore_ascii_case("mat")) {
            // Ein Material, das in einem Modell steckt
            let k = self.known(&way)?;
            return k.looks.get(&id(v)).map(|i| k.model.taken.material(*i));
        }
        if let Some(i) = self.looks.get(&way) {
            return *i;
        }
        let new = self.material(&way).map(|m| self.stage.doc.add("materials", m));
        self.looks.insert(way, new);
        new
    }
    pub fn material(&mut self, way: &Path) -> Option<Value> {
        let all = match read(way) {
            Ok(t) => t,
            Err(e) => {
                self.stage.lose("These materials cannot be read", format!("{} ({e:#})", short(way)));
                return None;
            }
        };
        let j = &all.iter().find(|t| t.class == MATERIAL)?.j;
        let p = &j["m_SavedProperties"];
        let (tex, num, col) = (List(&p["m_TexEnvs"]), List(&p["m_Floats"]), List(&p["m_Colors"]));
        let color = |names: &[&str]| {
            let c = names.iter().find_map(|n| col.get(n))?;
            Some(numbers(c, ["r", "g", "b", "a"], [1.0; 4]))
        };
        let name = j["m_Name"].as_str().filter(|n| !n.is_empty()).map_or_else(|| stem(way), String::from);
        let known = ["_BaseColor", "_Color"].iter().any(|n| col.get(n).is_some());
        if !known {
            let what = "Materials with a shader of their own may arrive wrong. Check them, see skald docs materials";
            self.stage.lose(what, name.clone());
        }
        let words = format!("{} {}", j["m_ShaderKeywords"], j["m_ValidKeywords"]);
        let mut picture = |names: &[&str]| {
            let t = names.iter().find_map(|n| tex.get(n).filter(|t| id(&t["m_Texture"]) != 0))?;
            let way = self.guids.get(t["m_Texture"]["guid"].as_str()?)?.clone();
            self.stage.picture(&way)
        };
        let base = picture(&["_BaseMap", "_BaseColorMap", "_MainTex"]);
        let (metal, mask) = (picture(&["_MetallicGlossMap"]), picture(&["_MaskMap"]));
        let shade = picture(&["_OcclusionMap"]);
        let normal = picture(&["_BumpMap", "_NormalMap"]);
        let glow = picture(&["_EmissionMap", "_EmissiveColorMap"]);
        let way = {
            let t = ["_BaseMap", "_BaseColorMap", "_MainTex"].iter().find_map(|n| tex.get(n)).unwrap_or(&Value::Null);
            let [x, y] = numbers(&t["m_Scale"], ["x", "y"], [1.0; 2]);
            let [u, v] = numbers(&t["m_Offset"], ["x", "y"], [0.0; 2]);
            // In Unity zählt v von unten
            json!({"KHR_texture_transform": {"scale": [x, y], "offset": [u, 1.0 - y - v]}})
        };
        let link = |t: usize| json!({"index": t, "extensions": way});
        let [r, g, b, a] = color(&["_BaseColor", "_Color"]).unwrap_or([1.0; 4]);
        let smooth = num.number(&["_Smoothness", "_Glossiness"]).unwrap_or(0.5).clamp(0.0, 1.0);
        let mut pbr = json!({"baseColorFactor": [linear(r), linear(g), linear(b), a.clamp(0.0, 1.0)],
            "metallicFactor": num.number(&["_Metallic"]).unwrap_or(0.0).clamp(0.0, 1.0),
            "roughnessFactor": 1.0 - smooth});
        if let Some(i) = base {
            pbr["baseColorTexture"] = link(self.stage.texture(i));
        }
        let one = |image: usize, from: usize, by: f32, flip: bool| Some(Channel { image, from, by, flip });
        let own = num.number(&["_SmoothnessTextureChannel"]) == Some(1.0);
        if let Some(i) = mask {
            let t = self.stage.doc.add_mix([one(i, 1, 1.0, false), one(i, 3, 1.0, true), one(i, 0, 1.0, false)]);
            (pbr["metallicFactor"], pbr["roughnessFactor"]) = (json!(1.0), json!(1.0));
            pbr["metallicRoughnessTexture"] = link(t);
        } else if metal.is_some() || own && base.is_some() {
            // Die Glätte steht neben dem Metall oder neben der Farbe
            let by = num.number(&["_Smoothness", "_GlossMapScale"]).unwrap_or(1.0).clamp(0.0, 1.0);
            let from = if own { base } else { metal };
            let rough = from.and_then(|i| one(i, 3, by, true));
            pbr["roughnessFactor"] = json!(if rough.is_some() { 1.0 } else { 1.0 - smooth });
            if metal.is_some() {
                pbr["metallicFactor"] = json!(1.0);
            }
            let t = self.stage.doc.add_mix([None, rough, metal.and_then(|i| one(i, 0, 1.0, false))]);
            pbr["metallicRoughnessTexture"] = link(t);
        }
        let mut m = json!({"name": name, "pbrMetallicRoughness": pbr});
        if let Some(i) = shade.or(mask) {
            m["occlusionTexture"] = link(self.stage.doc.add_mix([one(i, 1, 1.0, false), None, None]));
        }
        if let Some(i) = normal {
            m["normalTexture"] = link(self.stage.texture(i));
            m["normalTexture"]["scale"] = json!(num.number(&["_BumpScale", "_NormalScale"]).unwrap_or(1.0));
        }
        let light =
            color(&["_EmissiveColor"]).or_else(|| color(&["_EmissionColor"]).filter(|_| words.contains("_EMISSION")));
        if let Some([r, g, b, _]) = light.filter(|c| c[..3].iter().any(|x| *x > 0.0)) {
            // Heller als 1 heißt: Es leuchtet stärker, als eine Farbe sagen kann
            let most = r.max(g).max(b).max(1.0);
            m["emissiveFactor"] = json!([r / most, g / most, b / most].map(linear));
            m["extensions"]["KHR_materials_emissive_strength"] = json!({"emissiveStrength": most.min(100.0)});
            if let Some(i) = glow {
                m["emissiveTexture"] = link(self.stage.texture(i));
            }
        }
        // Standard: ausgeschnitten, verblassend, durchsichtig. Die anderen sagen es mit zwei Schaltern
        let mode = num.number(&["_Mode"]).unwrap_or(0.0) as i32;
        let on = |names: &[&str]| num.number(names) == Some(1.0);
        if mode == 1 || on(&["_AlphaClip", "_AlphaCutoffEnable"]) {
            m["alphaMode"] = json!("MASK");
            m["alphaCutoff"] = json!(num.number(&["_AlphaCutoff", "_Cutoff"]).unwrap_or(0.5));
        } else if mode > 1 || on(&["_Surface", "_SurfaceType"]) {
            m["alphaMode"] = json!("BLEND");
        }
        if num.number(&["_Cull", "_CullMode"]) == Some(0.0) || on(&["_DoubleSidedEnable"]) {
            m["doubleSided"] = json!(true);
        }
        Some(m)
    }
}
